//! Deterministic `exp`, `ln` and `pow`, from basic operations only.
//!
//! The platform's `powf` and `exp` may differ in the last bit between
//! operating systems and processors, which would change a developed raw's
//! bytes; IEEE `+ - * /` never do. Copied from glitchRx's `dsp.rs` (the
//! same author, the same license), which holds glitchRx's rule that the
//! same input gives the same bytes everywhere (its SPEC D-25).

/// `e^x`: split `x = n*ln2 + r` with `|r| <= ln2/2`, sum the Taylor series
/// for `e^r` (converged well below f64 precision by 20 terms at that
/// size), and scale by `2^n` by building the exponent bits.
pub fn exp(x: f64) -> f64 {
    const LN2: f64 = std::f64::consts::LN_2;
    if x.is_nan() {
        return x;
    }
    let x = x.clamp(-700.0, 700.0);
    let n = (x / LN2).round();
    let r = x - n * LN2;
    let mut term = 1.0;
    let mut sum = 1.0;
    for k in 1..=20 {
        term = term * r / k as f64;
        sum += term;
    }
    // 2^n as an exact f64: biased exponent n + 1023, zero mantissa.
    let n = n as i64;
    let two_n = f64::from_bits(((n + 1023) as u64) << 52);
    sum * two_n
}

/// Natural logarithm, for `x > 0` (0 and below give negative infinity).
/// Split `x = m * 2^e` with `m` in [1, 2) by reading the float's bits, then
/// `ln m = 2 atanh(z)` with `z = (m - 1) / (m + 1)`, at most 1/3, whose odd
/// series is below f64 precision after 30 terms.
pub fn ln(x: f64) -> f64 {
    const LN2: f64 = std::f64::consts::LN_2;
    if x.is_nan() {
        return x;
    }
    if x <= 0.0 {
        return f64::NEG_INFINITY;
    }
    if x.is_infinite() {
        return x;
    }
    // Subnormals: scale into the normal range first (exactly, by 2^54).
    let (x, extra) = if x < f64::MIN_POSITIVE {
        (x * 18014398509481984.0, -54i64)
    } else {
        (x, 0)
    };
    let bits = x.to_bits();
    let e = ((bits >> 52) & 0x7ff) as i64 - 1023 + extra;
    let m = f64::from_bits((bits & 0x000f_ffff_ffff_ffff) | (1023u64 << 52));
    let z = (m - 1.0) / (m + 1.0);
    let z2 = z * z;
    let mut term = z;
    let mut sum = 0.0;
    for k in 0..30 {
        sum += term / (2 * k + 1) as f64;
        term *= z2;
    }
    e as f64 * LN2 + 2.0 * sum
}

/// `x^y` for `x >= 0`, as `exp(y ln x)`; `0^y` is 0 for `y > 0` and 1 for
/// `y = 0`.
pub fn pow(x: f64, y: f64) -> f64 {
    if y == 0.0 {
        return 1.0;
    }
    if y == 1.0 {
        return x;
    }
    if x <= 0.0 {
        return 0.0;
    }
    exp(y * ln(x))
}

/// The smooth step from 0 at `a` to 1 at `b` (Hermite, `3t^2 - 2t^3`).
pub fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agree_with_the_platform_to_many_places() {
        for &(x, y) in &[(2.0, 0.5), (0.18, 1.0 / 2.4), (10.0, -1.5), (2.0, 3.0)] {
            let (a, b) = (pow(x, y), f64::powf(x, y));
            assert!((a - b).abs() <= b.abs() * 1e-14, "{x}^{y}: {a} vs {b}");
        }
        assert_eq!(pow(2.0, 1.0), 2.0);
        assert_eq!(pow(0.0, 2.0), 0.0);
        assert!((exp(1.0) - std::f64::consts::E).abs() < 1e-15);
    }

    #[test]
    fn smoothstep_runs_from_zero_to_one() {
        assert_eq!(smoothstep(0.9, 1.0, 0.5), 0.0);
        assert_eq!(smoothstep(0.9, 1.0, 1.2), 1.0);
        assert!((smoothstep(0.0, 1.0, 0.5) - 0.5).abs() < 1e-7);
    }
}
