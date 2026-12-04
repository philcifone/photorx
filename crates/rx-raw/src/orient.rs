//! Turning a developed picture upright, by the EXIF orientation the camera
//! recorded (1 to 8). Cameras store the sensor's pixels as they lay and
//! write which way up the camera was held.

use rawler::Orientation;

/// Whether the orientation swaps width and height (the 90-degree ones).
pub fn swaps(o: Orientation) -> bool {
    matches!(
        o,
        Orientation::Transpose
            | Orientation::Rotate90
            | Orientation::Transverse
            | Orientation::Rotate270
    )
}

/// `data` (pixels of `N` samples, `w` by `h`) turned upright; returns the
/// new pixels and the new width and height.
pub fn upright<T: Copy + Default + Send + Sync, const N: usize>(
    data: Vec<T>,
    w: usize,
    h: usize,
    o: Orientation,
) -> (Vec<T>, usize, usize) {
    // For each pixel of the result at (x, y), where it comes from.
    let from: fn(usize, usize, usize, usize) -> (usize, usize) = match o {
        Orientation::Normal | Orientation::Unknown => return (data, w, h),
        Orientation::HorizontalFlip => |x, y, w, _h| (w - 1 - x, y),
        Orientation::Rotate180 => |x, y, w, h| (w - 1 - x, h - 1 - y),
        Orientation::VerticalFlip => |x, y, _w, h| (x, h - 1 - y),
        // EXIF 5: mirrored along the top-left to bottom-right diagonal.
        Orientation::Transpose => |x, y, _w, _h| (y, x),
        // EXIF 6: the camera was turned clockwise; turn the picture back.
        Orientation::Rotate90 => |x, y, _w, h| (y, h - 1 - x),
        // EXIF 7.
        Orientation::Transverse => |x, y, w, h| (w - 1 - y, h - 1 - x),
        // EXIF 8: the camera was turned counterclockwise.
        Orientation::Rotate270 => |x, y, w, _h| (w - 1 - y, x),
    };
    let (ow, oh) = if swaps(o) { (h, w) } else { (w, h) };
    let mut out = vec![T::default(); ow * oh * N];
    for (y, row) in out.chunks_exact_mut(ow * N).enumerate() {
        for x in 0..ow {
            let (sx, sy) = from(x, y, w, h);
            let s = (sy * w + sx) * N;
            row[x * N..x * N + N].copy_from_slice(&data[s..s + N]);
        }
    }
    (out, ow, oh)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 3 by 2 picture of one sample per pixel:
    /// ```text
    /// 1 2 3
    /// 4 5 6
    /// ```
    fn turned(o: Orientation) -> (Vec<u8>, usize, usize) {
        upright::<u8, 1>(vec![1, 2, 3, 4, 5, 6], 3, 2, o)
    }

    #[test]
    fn every_orientation_lands_upright() {
        assert_eq!(turned(Orientation::Normal), (vec![1, 2, 3, 4, 5, 6], 3, 2));
        assert_eq!(
            turned(Orientation::HorizontalFlip),
            (vec![3, 2, 1, 6, 5, 4], 3, 2)
        );
        assert_eq!(
            turned(Orientation::Rotate180),
            (vec![6, 5, 4, 3, 2, 1], 3, 2)
        );
        assert_eq!(
            turned(Orientation::VerticalFlip),
            (vec![4, 5, 6, 1, 2, 3], 3, 2)
        );
        assert_eq!(
            turned(Orientation::Transpose),
            (vec![1, 4, 2, 5, 3, 6], 2, 3)
        );
        // Clockwise: the left column, read bottom to top, becomes the top row.
        assert_eq!(
            turned(Orientation::Rotate90),
            (vec![4, 1, 5, 2, 6, 3], 2, 3)
        );
        assert_eq!(
            turned(Orientation::Transverse),
            (vec![6, 3, 5, 2, 4, 1], 2, 3)
        );
        assert_eq!(
            turned(Orientation::Rotate270),
            (vec![3, 6, 2, 5, 1, 4], 2, 3)
        );
    }
}
