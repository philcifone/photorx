//! Tools on light and color that change each value on its own: lookup
//! tables, built in linear light.

use crate::{ParamInfo, Prepared, Sample, ToolInfo};

pub static EXPOSURE: ToolInfo = ToolInfo {
    id: "exposure",
    version: 1,
    name: "Exposure",
    group: "light",
    summary: "Brighten or darken the whole photo, in stops.",
    details: "Works on the light itself, as a camera's exposure does: +1 doubles it and -1 halves it, \
              so shadows and highlights keep their relation. Highlights pushed past white are clipped; \
              bring them back with levels or curves after.",
    params: &[ParamInfo {
        name: "exposure",
        int: false,
        min: -5.0,
        max: 5.0,
        default: 0.0,
        help: "stops of light: +1 doubles it, -1 halves it",
    }],
    choices: &[],
    texts: &[],
    curves: &[],
};

pub static WHITE_BALANCE: ToolInfo = ToolInfo {
    id: "whitebalance",
    version: 1,
    name: "White balance",
    group: "color",
    summary: "Make the light warmer or cooler, greener or more magenta.",
    details: "Shifts the color of the light, as a camera's white balance does: temperature runs from \
              blue to amber, tint from green to magenta. The overall brightness stays where it was. \
              On a JPEG this corrects a cast; a raw file, from 0.7.0, has more to give.",
    params: &[
        ParamInfo {
            name: "temperature",
            int: true,
            min: -100.0,
            max: 100.0,
            default: 0.0,
            help: "blue (-) to amber (+)",
        },
        ParamInfo {
            name: "tint",
            int: true,
            min: -100.0,
            max: 100.0,
            default: 0.0,
            help: "green (-) to magenta (+)",
        },
    ],
    choices: &[],
    texts: &[],
    curves: &[],
};

/// How far white balance reaches at either end, in stops: at 100, red and
/// blue are pulled this far apart each way, green this far for tint.
const TEMPERATURE_REACH: f64 = 0.75;
const TINT_REACH: f64 = 0.5;

/// An sRGB value (0..1) as linear light.
pub(crate) fn to_linear(v: f64) -> f64 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

/// Linear light (0..1) as an sRGB value.
pub(crate) fn to_srgb(v: f64) -> f64 {
    if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

/// The lookup table for one channel at depth `S`: each stored value to
/// linear light, times `gain`, divided by `divide`, clipped to white and
/// back to a stored value. At 8 bits this is the table rx-develop has
/// always built, to the byte.
pub(crate) fn table<S: Sample>(gain: f64, divide: f64) -> Vec<S> {
    let max = S::MAX as f64;
    (0..=S::MAX)
        .map(|i| {
            let light = to_linear(i as f64 / max) * gain / divide;
            S::put64(to_srgb(light.clamp(0.0, 1.0)) * max)
        })
        .collect()
}

/// Exposure: the light times 2 to the power of the stops.
pub(crate) fn exposure(stops: f64) -> Prepared {
    let gain = stops.exp2();
    Prepared::Gains {
        gain: [gain; 3],
        divide: 1.0,
    }
}

/// White balance: a gain on each of red, green and blue in linear light,
/// scaled together so a gray keeps its brightness (Rec. 709 weights).
pub(crate) fn white_balance(temperature: f64, tint: f64) -> Prepared {
    let t = temperature / 100.0 * TEMPERATURE_REACH;
    let m = tint / 100.0 * TINT_REACH;
    let gains = [t.exp2(), (-m).exp2(), (-t).exp2()];
    let luma = 0.2126 * gains[0] + 0.7152 * gains[1] + 0.0722 * gains[2];
    Prepared::Gains {
        gain: gains,
        divide: luma,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(p: &Prepared, v: u8) -> u8 {
        let mut px = [v, v, v];
        p.apply(&mut px, 1, 1, 1.0);
        px[0]
    }

    #[test]
    fn the_srgb_curve_round_trips() {
        for i in 0..=255u8 {
            let back = (to_srgb(to_linear(i as f64 / 255.0)) * 255.0).round() as u8;
            assert_eq!(back, i);
        }
    }

    fn run_rgb(p: &Prepared, px: [u8; 3]) -> [u8; 3] {
        let mut px = px;
        p.apply(&mut px, 1, 1, 1.0);
        px
    }

    #[test]
    fn warmer_is_redder_and_magenta_is_less_green() {
        let [r, g, b] = run_rgb(&white_balance(60.0, 0.0), [128, 128, 128]);
        assert!(r > g && g > b, "{r} {g} {b}");
        let [r, g, b] = run_rgb(&white_balance(-60.0, 0.0), [128, 128, 128]);
        assert!(r < g && g < b, "{r} {g} {b}");
        let [r, g, b] = run_rgb(&white_balance(0.0, 60.0), [128, 128, 128]);
        assert!(g < r && r == b, "{r} {g} {b}");
    }

    #[test]
    fn a_gray_keeps_its_brightness() {
        let [r, g, b] = run_rgb(&white_balance(40.0, -30.0), [100, 100, 100]);
        let light = |v: u8| to_linear(v as f64 / 255.0);
        let y = 0.2126 * light(r) + 0.7152 * light(g) + 0.0722 * light(b);
        assert!((y / light(100) - 1.0).abs() < 0.02, "{r} {g} {b}");
    }

    #[test]
    fn one_stop_doubles_the_light() {
        let up = exposure(1.0);
        // The light out is twice the light in, to within what 8 bits can hold (dark values are coarsest).
        for v in [40u8, 60, 118, 150] {
            let (light_in, light_out) = (
                to_linear(v as f64 / 255.0),
                to_linear(run(&up, v) as f64 / 255.0),
            );
            assert!(
                (light_out / light_in - 2.0).abs() < 0.04,
                "{v}: {light_in} -> {light_out}"
            );
        }
        assert_eq!(run(&up, 0), 0);
        assert_eq!(run(&up, 200), 255, "clipped");
        // And a stop down brings it back.
        assert_eq!(run(&exposure(-1.0), run(&up, 118)), 118);
    }
}
