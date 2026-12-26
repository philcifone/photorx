//! Channel mixer: each of red, green and blue made anew from a mix of all
//! three, in linear light.
//!
//! Nine numbers, a share in percent of each channel going into each: the
//! red made of 100 red, 0 green and 0 blue is the photo as it is. Trading
//! some of the blue for green, say, turns skies teal and moves every other
//! color along with them, which no tool that changes one hue at a time
//! does, so the result holds together. It is how many film looks are built.
//!
//! **Grays** (`grays`):
//!
//! - **keep:** whatever a channel's three shares lack of 100 (or have too
//!   much) is made up with the pixel's own brightness. A gray has the same
//!   value in all three and as its brightness, so it comes out as it went
//!   in, and only colors change.
//! - **free:** the shares alone, as written. A channel whose shares add up
//!   to more or less than 100 tints the whole photo.
//!
//! **Out of range.** Shares below 0 or above 100 can push a channel below
//! black or past white. Such a pixel is eased toward a gray of its own
//! brightness until it fits, rather than cut off channel by channel, which
//! would shift its hue.

use crate::hue::to_srgb;
use crate::light::to_linear;
use crate::{ChoiceInfo, ParamInfo, Prepared, Sample, ToolInfo};

/// One of the nine shares.
const fn share(name: &'static str, default: f64, help: &'static str) -> ParamInfo {
    ParamInfo {
        name,
        int: true,
        // A span of 300: a wider one and the slider turns logarithmic
        // (rx-ui's `sliderScale`), which squeezes everything past 100.
        min: -150.0,
        max: 150.0,
        default,
        help,
    }
}

pub static CHANNEL_MIXER: ToolInfo = ToolInfo {
    id: "channelmixer",
    version: 1,
    name: "Channel mixer",
    group: "color",
    summary: "Make red, green and blue anew, each from a mix of all three.",
    details: "Each tab is a channel being made, and its sliders say how much of the photo's red, \
              green and blue go into it, in percent. Red made of 100 red and nothing else is the \
              photo as it is. Every color moves together, so strong changes still look of a \
              piece: in Blue, trade some of the blue for green to turn blue skies teal; in Red, \
              add green for warmer foliage. With Grays on keep, whites, grays and blacks stay as they are; on free, \
              shares that do not add up to 100 tint the whole photo.",
    // The names are the tab and the slider: what is made, then what goes in.
    params: &[
        share("red_red", 100.0, "red: how much of the photo's red goes in"),
        share(
            "red_green",
            0.0,
            "red: how much of the photo's green goes in",
        ),
        share("red_blue", 0.0, "red: how much of the photo's blue goes in"),
        share(
            "green_red",
            0.0,
            "green: how much of the photo's red goes in",
        ),
        share(
            "green_green",
            100.0,
            "green: how much of the photo's green goes in",
        ),
        share(
            "green_blue",
            0.0,
            "green: how much of the photo's blue goes in",
        ),
        share("blue_red", 0.0, "blue: how much of the photo's red goes in"),
        share(
            "blue_green",
            0.0,
            "blue: how much of the photo's green goes in",
        ),
        share(
            "blue_blue",
            100.0,
            "blue: how much of the photo's blue goes in",
        ),
    ],
    choices: &[ChoiceInfo {
        name: "grays",
        choices: &["keep", "free"],
        help: "keep: grays stay gray; free: shares that do not add up to 100 tint the photo",
    }],
    texts: &[],
    curves: &[],
};

/// Rec. 709 weights: how much each channel adds to brightness.
const LUMA: [f32; 3] = [0.2126, 0.7152, 0.0722];

/// The mixer, ready to run: a row per channel made, the shares going in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mixer {
    rows: [[f32; 3]; 3],
}

/// The step from its settings: nine shares in percent, and whether grays
/// are kept.
pub(crate) fn mixer(v: &[f64], keep_grays: bool) -> Prepared {
    let rows = std::array::from_fn(|to| {
        let shares: [f32; 3] = std::array::from_fn(|from| (v[to * 3 + from] / 100.0) as f32);
        // The brightness that makes the row add up to 1, as shares.
        let lack = if keep_grays {
            1.0 - shares.iter().sum::<f32>()
        } else {
            0.0
        };
        std::array::from_fn(|from| shares[from] + lack * LUMA[from])
    });
    Prepared::Mixer(Mixer { rows })
}

impl Mixer {
    pub fn is_identity(&self) -> bool {
        self.rows == [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
    }

    /// One pixel in linear light, 0 to 1 in and out.
    pub fn pixel(&self, rgb: [f32; 3]) -> [f32; 3] {
        let dot = |w: [f32; 3], p: [f32; 3]| w[0] * p[0] + w[1] * p[1] + w[2] * p[2];
        let out = self.rows.map(|row| dot(row, rgb));
        // The gray it is eased toward, and how much of its color fits:
        // every channel is `y + k (v - y)`, so each limit gives a `k`.
        let y = dot(LUMA, out).clamp(0.0, 1.0);
        let k = out.iter().fold(1.0f32, |k, &v| {
            if v < 0.0 {
                k.min(y / (y - v))
            } else if v > 1.0 {
                k.min((1.0 - y) / (v - y))
            } else {
                k
            }
        });
        if k < 1.0 {
            out.map(|v| y + k * (v - y))
        } else {
            out
        }
    }

    /// Run it on a finished RGB picture: values as stored are sRGB.
    pub(crate) fn apply<S: Sample>(&self, rgb: &mut [S]) {
        let max = S::MAX as f32;
        let linear: Vec<f32> = (0..=S::MAX)
            .map(|i| to_linear(i as f64 / S::MAX as f64) as f32)
            .collect();
        crate::bands(rgb, |band| {
            for px in band.chunks_exact_mut(3) {
                let out = self.pixel([
                    linear[px[0].index()],
                    linear[px[1].index()],
                    linear[px[2].index()],
                ]);
                for (v, o) in px.iter_mut().zip(out) {
                    *v = S::put(to_srgb(o.clamp(0.0, 1.0)) * max);
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN: [f64; 9] = [100.0, 0.0, 0.0, 0.0, 100.0, 0.0, 0.0, 0.0, 100.0];

    fn made(changes: &[(usize, f64)], keep: bool) -> Mixer {
        let mut v = PLAIN;
        for &(i, x) in changes {
            v[i] = x;
        }
        match mixer(&v, keep) {
            Prepared::Mixer(m) => m,
            _ => unreachable!(),
        }
    }

    #[test]
    fn untouched_it_changes_nothing_either_way() {
        for keep in [true, false] {
            let m = made(&[], keep);
            assert!(m.is_identity());
            let mut px: Vec<u8> = (0..=255).flat_map(|v| [v, 255 - v, v / 2]).collect();
            let before = px.clone();
            m.apply(&mut px);
            assert_eq!(px, before);
        }
    }

    #[test]
    fn a_share_moves_light_from_one_channel_to_another() {
        // Half of the green into the blue, the shares alone.
        let out = made(&[(7, 50.0)], false).pixel([0.2, 0.4, 0.1]);
        assert!((out[2] - 0.3).abs() < 1e-6, "{out:?}");
        assert_eq!(out[..2], [0.2, 0.4]);
        // Red and blue swapped.
        let swap = made(&[(0, 0.0), (2, 100.0), (6, 100.0), (8, 0.0)], false);
        assert_eq!(swap.pixel([0.7, 0.3, 0.1]), [0.1, 0.3, 0.7]);
    }

    #[test]
    fn more_info_s_two_examples_do_what_they_say() {
        // A blue sky, some of its blue traded for green: less blue against
        // the same green, so nearer teal.
        let sky = made(&[(7, 60.0), (8, 40.0)], true).pixel([0.3, 0.5, 0.8]);
        assert!(
            sky[2] < 0.7 && sky[2] > sky[1] && sky[1] > sky[0],
            "{sky:?}"
        );
        // Foliage, green added to its red: redder, so warmer.
        let leaf = made(&[(1, 50.0)], true).pixel([0.1, 0.2, 0.04]);
        assert!(leaf[0] > 0.11 && leaf[0] < leaf[1], "{leaf:?}");
    }

    #[test]
    fn grays_stay_gray_unless_set_free() {
        let changes = [(1, 60.0), (3, -40.0), (7, 150.0), (8, 20.0)];
        for g in [0.0, 0.02, 0.18, 0.6, 1.0] {
            let out = made(&changes, true).pixel([g; 3]);
            assert!(out.iter().all(|v| (v - g).abs() < 1e-5), "{g}: {out:?}");
        }
        let out = made(&changes, false).pixel([0.18; 3]);
        assert!(out[0] > out[1], "free, the shares tint a gray: {out:?}");
    }

    #[test]
    fn a_color_pushed_out_of_range_is_eased_back_toward_its_gray() {
        // Far more red than fits, and green taken below black.
        let m = made(&[(0, 150.0), (3, -150.0)], false);
        for rgb in [[0.9, 0.3, 0.2], [0.8, 0.9, 0.7], [1.0, 0.0, 0.0]] {
            let out = m.pixel(rgb);
            assert!(
                out.iter().all(|v| (-1e-5..=1.0 + 1e-5).contains(v)),
                "{rgb:?}: {out:?}"
            );
            // Still the reddest channel, not three clipped ones.
            assert!(out[0] >= out[1] && out[0] >= out[2], "{out:?}");
        }
    }
}
