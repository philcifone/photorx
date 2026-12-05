//! The two sample depths a picture can have: 8 bits (`u8`, 0 to 255) and
//! 16 bits (`u16`, 0 to 65535). Every tool is written once, generic over
//! [`Sample`]; at 8 bits the arithmetic is exactly what it was before 16
//! bits came (0.7.0), so 8-bit results are unchanged to the byte.
//!
//! glitchRx's engine has a trait of the same name for its rasters; this
//! one is rx-develop's own, so the crate depends on neither app (D-48).

/// A color sample: `u8` or `u16`.
pub trait Sample: Copy + Default + Send + Sync + PartialEq + std::fmt::Debug + 'static {
    /// White: 255 or 65535.
    const MAX: u32;
    /// The value as a float, unscaled (0 to `MAX`).
    fn get(self) -> f32;
    /// A float (0 to `MAX`), rounded to the nearest sample and clipped.
    fn put(v: f32) -> Self;
    /// `put` from a double.
    fn put64(v: f64) -> Self;
    /// The value as an index into a table of `MAX + 1` entries.
    fn index(self) -> usize;
}

impl Sample for u8 {
    const MAX: u32 = 255;
    #[inline]
    fn get(self) -> f32 {
        self as f32
    }
    #[inline]
    fn put(v: f32) -> u8 {
        v.round().clamp(0.0, 255.0) as u8
    }
    #[inline]
    fn put64(v: f64) -> u8 {
        v.round().clamp(0.0, 255.0) as u8
    }
    #[inline]
    fn index(self) -> usize {
        self as usize
    }
}

impl Sample for u16 {
    const MAX: u32 = 65535;
    #[inline]
    fn get(self) -> f32 {
        self as f32
    }
    #[inline]
    fn put(v: f32) -> u16 {
        v.round().clamp(0.0, 65535.0) as u16
    }
    #[inline]
    fn put64(v: f64) -> u16 {
        v.round().clamp(0.0, 65535.0) as u16
    }
    #[inline]
    fn index(self) -> usize {
        self as usize
    }
}
