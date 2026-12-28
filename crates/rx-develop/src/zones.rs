//! Zone EQ (D-67; Phil's name, 2026-12-05, after Ansel Adams' Zone
//! System; darktable calls its own the tone equalizer): brighten or darken
//! the photo zone by zone, keeping the detail inside each.
//!
//! **The map.** Each pixel's brightness is measured in stops below white
//! (linear light, Rec. 709 weights), from 8 stops under white (and
//! anything darker) to white, and smoothed with an edge-aware blur
//! (Detail EQ's guided filter, `local.rs`): regions get one zone
//! each, and the borders between them stay sharp. **Size** sets how far
//! the blur reaches, as a share of the picture, so the preview and the
//! export agree.
//!
//! **The curve** runs across the zones, black's end to white, as the
//! Curves step's text; 128 (the middle) changes nothing, the top brightens
//! that zone by 2 stops and the bottom darkens it by 2 (a stop doubles or
//! halves the light). It is Neutrals EQ's curves' line (Fritsch-Carlson),
//! so it never overshoots between points.
//!
//! **Applying it.** Each pixel's light is multiplied by its zone's gain,
//! red, green and blue alike, so hue holds; the texture inside a region
//! rides along, since the whole region shares one zone. A plain curve
//! moves each pixel by its own brightness instead, and flattens texture
//! where it is steep.

use std::collections::BTreeMap;

use crate::hue::{Tone, lookup_along, to_srgb};
use crate::light::to_linear;
use crate::local::base_layer;
use crate::{Across, CurveInfo, Error, ParamInfo, Prepared, Sample, ToolInfo};

pub static ZONE_EQ: ToolInfo = ToolInfo {
    id: "zoneeq",
    version: 1,
    name: "Zone EQ",
    group: "light",
    summary: "Brighten or darken by zone, keeping the detail in each.",
    details: "A curve across the zones, from deep shadow (8 stops under white) to white: \
              up brightens that zone, down darkens it, up to 2 stops. Each region of the \
              photo moves as one, measured on an edge-aware blur, so texture inside it is \
              kept and borders stay sharp. Size sets how large a region is, as a share of \
              the picture. After Ansel Adams' Zone System; darktable's tone equalizer.",
    params: &[ParamInfo {
        name: "size",
        int: true,
        min: 1.0,
        max: 100.0,
        default: 30.0,
        help: "how large an area moves as one: small follows detail, large moves whole regions",
    }],
    choices: &[],
    texts: &[],
    curves: &[CurveInfo {
        name: "zones",
        across: Across::Zones,
        help: "across, the zones from deep shadow to white; up brightens a zone, down darkens it",
    }],
};

/// Stops across the curve, from its left end to white.
pub const STOPS: f64 = 8.0;
/// The most a zone moves, in stops, at the top or bottom of the curve.
const SPAN: f64 = 2.0;
/// The blur's reach at Size 1 and 100, as shares of the long side.
const REACH_MIN: f64 = 0.005;
const REACH_MAX: f64 = 0.1;
/// What counts as a border in the map, in shares of the 8 stops: about
/// half a stop.
const EDGE: f32 = 0.06;
/// Entries in the gain table across the zones.
const BINS: usize = 1024;

/// Zone EQ, ready to run.
#[derive(Debug, Clone)]
pub struct ZoneEq {
    /// The gain (a factor on the light) at each of `BINS + 1` places
    /// across the zones.
    gain: Vec<f32>,
    reach: f64,
    flat: bool,
}

/// Size (1 to 100) as a share of the long side.
fn reach(size: f64) -> f64 {
    REACH_MIN + (REACH_MAX - REACH_MIN) * (size - 1.0) / 99.0
}

/// Zone EQ from its curve (curve units both ways) and Size.
pub(crate) fn zone_eq(curve: &[(f64, f64)], size: f64) -> Prepared {
    let tone = Tone::new(curve);
    let gain = (0..=BINS)
        .map(|i| {
            let y = tone.at(i as f64 / BINS as f64 * 255.0);
            let stops = ((y - 128.0) / 127.0 * SPAN).clamp(-SPAN, SPAN);
            2f64.powf(stops) as f32
        })
        .collect();
    Prepared::Zones(Box::new(ZoneEq {
        gain,
        reach: reach(size),
        flat: curve.iter().all(|&(_, y)| y == 128.0),
    }))
}

/// Where each pixel sits, 0 (8 stops under white or darker) to 1 (white),
/// before smoothing, from linear light.
fn zone_of([r, g, b]: [f32; 3]) -> f32 {
    let y = (0.2126 * r + 0.7152 * g + 0.0722 * b).max(1e-6);
    ((y.log2() + STOPS as f32) / STOPS as f32).clamp(0.0, 1.0)
}

/// The smoothed map of a picture (see the module comment), with the
/// linear light it was measured on.
fn map_of<S: Sample>(rgb: &[S], w: usize, h: usize, reach: f64) -> (Vec<f32>, Vec<[f32; 3]>) {
    area_map(rgb, w, h, reach, EDGE, zone_of)
}

/// A map of the picture's areas, for any scale of brightness (Zone EQ's
/// stops, Print's lightness): each pixel `measure`d from its linear light,
/// then smoothed over `reach` of the long side, borders of `edge` or more
/// kept. With the linear light it was measured on.
pub(crate) fn area_map<S: Sample>(
    rgb: &[S],
    w: usize,
    h: usize,
    reach: f64,
    edge: f32,
    measure: impl Fn([f32; 3]) -> f32 + Sync,
) -> (Vec<f32>, Vec<[f32; 3]>) {
    let linear: Vec<f32> = (0..=S::MAX)
        .map(|i| to_linear(i as f64 / S::MAX as f64) as f32)
        .collect();
    let mut lin = vec![[0.0f32; 3]; w * h];
    crate::rows(&mut lin, w, |y, row| {
        for (o, p) in row.iter_mut().zip(rgb[y * w * 3..].chunks_exact(3)) {
            *o = [
                linear[p[0].index()],
                linear[p[1].index()],
                linear[p[2].index()],
            ];
        }
    });
    let mut map = vec![0.0f32; w * h];
    crate::rows(&mut map, w, |y, row| {
        for (o, &p) in row.iter_mut().zip(&lin[y * w..]) {
            *o = measure(p);
        }
    });
    let radius = (reach * w.max(h) as f64).max(1.0);
    (base_layer(&map, w, h, radius, edge), lin)
}

/// The map of an 8-bit picture with a Zone EQ step's settings, 0 to 1
/// across the zones: for the page's map view, the photo's zones behind the
/// curve and the pipette (photoRx).
pub fn zone_map(
    rgb: &[u8],
    w: usize,
    h: usize,
    given: &BTreeMap<String, String>,
) -> Result<Vec<f32>, Error> {
    let size = crate::settings(&ZONE_EQ, given)?[0];
    if w == 0 || h == 0 {
        return Ok(Vec::new());
    }
    Ok(map_of(rgb, w, h, reach(size)).0)
}

impl ZoneEq {
    pub(crate) fn is_identity(&self) -> bool {
        self.flat
    }

    pub(crate) fn apply<S: Sample>(&self, rgb: &mut [S], w: usize, h: usize) {
        if self.flat || w == 0 || h == 0 {
            return;
        }
        let (map, lin) = map_of(rgb, w, h, self.reach);
        let max = S::MAX as f32;
        // On the threads, a band of pixels each, the map and the light
        // beside them.
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
        let per = (w * h).div_ceil(threads).max(1 << 16);
        std::thread::scope(|s| {
            for ((band, zones), light) in rgb
                .chunks_mut(per * 3)
                .zip(map.chunks(per))
                .zip(lin.chunks(per))
            {
                s.spawn(move || {
                    for ((px, &z), l) in band.chunks_exact_mut(3).zip(zones).zip(light) {
                        let g = lookup_along(&self.gain, z.clamp(0.0, 1.0) * BINS as f32);
                        if g == 1.0 {
                            continue;
                        }
                        for (v, &c) in px.iter_mut().zip(l) {
                            *v = S::put(to_srgb((c * g).clamp(0.0, 1.0)) * max);
                        }
                    }
                });
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A gray picture: a dark left half and a light right half, each with
    /// a fine ripple (texture).
    fn two_zones(w: usize, h: usize) -> Vec<u8> {
        (0..w * h)
            .flat_map(|i| {
                let (x, y) = (i % w, i / w);
                let base = if x < w / 2 { 40.0 } else { 200.0 };
                let v = (base + 6.0 * ((x + y) as f64 * 0.8).sin()).round() as u8;
                [v, v, v]
            })
            .collect()
    }

    fn run(rgb: &mut [u8], w: usize, h: usize, curve: &[(f64, f64)], size: f64) {
        if let Prepared::Zones(z) = zone_eq(curve, size) {
            z.apply(rgb, w, h);
        }
    }

    fn mean_and_range(rgb: &[u8], w: usize, x0: usize, x1: usize) -> (f64, i32) {
        let v: Vec<i32> = rgb
            .chunks_exact(3)
            .enumerate()
            .filter(|(i, _)| (x0..x1).contains(&(i % w)))
            .map(|(_, p)| p[0] as i32)
            .collect();
        let mean = v.iter().sum::<i32>() as f64 / v.len() as f64;
        (mean, v.iter().max().unwrap() - v.iter().min().unwrap())
    }

    #[test]
    fn a_flat_curve_changes_nothing() {
        let (w, h) = (100, 20);
        let before = two_zones(w, h);
        let mut after = before.clone();
        run(&mut after, w, h, &[(0.0, 128.0), (255.0, 128.0)], 30.0);
        assert_eq!(before, after);
        assert!(zone_eq(&[(0.0, 128.0), (255.0, 128.0)], 30.0).is_identity());
    }

    #[test]
    fn the_shadows_zone_lifts_and_keeps_its_texture_and_the_highlights_stay() {
        let (w, h) = (200, 40);
        let before = two_zones(w, h);
        let mut after = before.clone();
        // Up a stop and a half at the dark half's zone (40 of 255 is
        // about 5.5 stops under white: 78 across), back to no change by
        // the light half's (200 is under a stop: 230 across).
        run(
            &mut after,
            w,
            h,
            &[(0.0, 128.0), (78.0, 224.0), (200.0, 128.0), (255.0, 128.0)],
            30.0,
        );
        let (dark0, ripple0) = mean_and_range(&before, w, 10, 80);
        let (dark1, ripple1) = mean_and_range(&after, w, 10, 80);
        assert!(dark1 > dark0 + 20.0, "lifted: {dark0} -> {dark1}");
        // The ripple is lifted with it rather than flattened: as large or
        // larger (the same factor on brighter values).
        assert!(ripple1 >= ripple0, "texture: {ripple0} -> {ripple1}");
        let (light0, _) = mean_and_range(&before, w, 120, 190);
        let (light1, _) = mean_and_range(&after, w, 120, 190);
        assert!(
            (light1 - light0).abs() < 3.0,
            "highlights: {light0} -> {light1}"
        );
    }

    #[test]
    fn the_map_runs_from_shadow_to_white() {
        let (w, h) = (100, 20);
        let m = zone_map(&two_zones(w, h), w, h, &BTreeMap::new()).unwrap();
        let (dark, light) = (m[10 * w + 20], m[10 * w + 80]);
        // 40 of 255 is about 0.02 linear, 5.6 stops under; 200 about 0.58,
        // 0.8 under.
        assert!((dark - (8.0 - 5.6) / 8.0).abs() < 0.04, "{dark}");
        assert!((light - (8.0 - 0.8) / 8.0).abs() < 0.04, "{light}");
    }
}
