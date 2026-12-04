//! Tools on light and color that change each value on its own: lookup
//! tables, built in linear light.

use crate::{ParamInfo, Prepared, ToolInfo};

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
};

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

/// A table for each channel from a change to linear light, given the
/// channel (0 red, 1 green, 2 blue) and the light. Clipped to 0..255.
pub(crate) fn tables(f: impl Fn(usize, f64) -> f64) -> Prepared {
    let mut t = Box::new([[0u8; 256]; 3]);
    for (c, table) in t.iter_mut().enumerate() {
        for (i, out) in table.iter_mut().enumerate() {
            let light = f(c, to_linear(i as f64 / 255.0));
            *out = (to_srgb(light.clamp(0.0, 1.0)) * 255.0).round() as u8;
        }
    }
    Prepared::Tables(t)
}

/// Exposure: the light times 2 to the power of the stops.
pub(crate) fn exposure(stops: f64) -> Prepared {
    let gain = stops.exp2();
    tables(|_, light| light * gain)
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
