//! Layouts (SPEC 16): a page of a fixed size with photos, words and shapes on
//! it, and how it is drawn.
//!
//! Places are shares of the page's width and height, and lengths shares of its
//! longer side, as they are on an edit's canvas: the same figures and texts, so
//! the web page draws them with the same code. A thing is turned about the
//! middle of its own box, its gradient with it.
//!
//! The engine draws every figure in white on black, which is then a stencil the
//! fill is poured through. So one kind of fill serves for all of them, and the
//! engine need not know of it.

use anyhow::{Context, Result, bail, ensure};
use glitchrx_core::fill;
use glitchrx_core::mask::{Area, Frame, Shape};
use glitchrx_core::shape::Drawn;
use glitchrx_core::text::{Rgb, Text};
use image::{ImageBuffer, Pixel, RgbImage, RgbaImage};
use serde::Deserialize;

/// The version of a page as it is stored. A field added later has a default, so
/// an older page still reads; a change of meaning raises this.
pub const VERSION: u32 = 1;
const MAX_ITEMS: usize = 300;
/// A page's sides, in inches.
const SIDES: std::ops::RangeInclusive<f64> = 1.0..=60.0;
/// The largest page drawn: 200 million pixels, 600 MB in memory.
const MAX_PIXELS: f64 = 200e6;
/// How far the picture goes past the cut, for a print shop.
pub const BLEED: f64 = 0.125;
/// The paper outside the bleed, for the crop marks.
const MARKS: f64 = 0.25;
/// A photo this near the page's edge is meant to touch it, in inches.
const TOUCHES: f64 = 0.02;

type Pt = (f64, f64);

#[derive(Debug, Clone, Deserialize)]
pub struct Page {
    pub v: u32,
    /// In inches.
    pub w: f64,
    pub h: f64,
    pub dpi: f64,
    #[serde(default)]
    pub bleed: bool,
    /// None is a clear page: white in what cannot be clear.
    #[serde(default)]
    pub fill: Option<Fill>,
    // The web page also keeps `away` here, the slots taken off its strip: nothing
    // that is drawn.
    /// From the bottom up.
    #[serde(default)]
    pub items: Vec<Item>,
}

/// Whatever has a color: one, or two running into each other.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Fill {
    Color(Rgb),
    Gradient {
        from: Rgb,
        to: Rgb,
        /// Which way it runs, in degrees: 0 is down, 90 to the left.
        #[serde(default)]
        turn: f64,
        /// How far the change takes, and where its middle is: shares of the
        /// way across the thing.
        #[serde(default = "one")]
        len: f64,
        #[serde(default = "half")]
        mid: f64,
    },
}

fn one() -> f64 {
    1.0
}
fn half() -> f64 {
    0.5
}

#[derive(Debug, Clone, Deserialize)]
pub struct Item {
    #[serde(default)]
    pub off: bool,
    /// Clockwise, in degrees, about its middle.
    #[serde(default)]
    pub angle: f64,
    #[serde(flatten)]
    pub what: What,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum What {
    Photo(Placed),
    Text {
        #[serde(flatten)]
        text: Text,
        color: Fill,
    },
    Shape {
        #[serde(flatten)]
        shape: Shape,
        #[serde(default)]
        fill: Option<Fill>,
        /// Its border's width.
        #[serde(default)]
        line: f64,
        #[serde(default)]
        line_color: Option<Fill>,
    },
}

/// A photo in its frame.
#[derive(Debug, Clone, Deserialize)]
pub struct Placed {
    /// Which of the layout's photos (`layout_photos.slot`).
    pub slot: String,
    pub center: [f64; 2],
    pub size: [f64; 2],
    /// The part of the photo that fills the frame: x, y, w, h, shares of it.
    #[serde(default = "whole")]
    pub crop: [f64; 4],
    #[serde(default)]
    pub flip: bool,
    /// Only what is inside this outline shows, its points shares of the photo.
    #[serde(default)]
    pub cut: Option<Shape>,
}

fn whole() -> [f64; 4] {
    [0.0, 0.0, 1.0, 1.0]
}

fn drawn(shape: &Shape, fill: bool, line: f64) -> Drawn {
    let white = Rgb([255; 3]);
    Drawn {
        shape: shape.clone(),
        fill: fill.then_some(white),
        fill_to: None,
        turn: 0.0,
        line,
        line_color: (line > 0.0).then_some(white),
        off: false,
    }
}

impl Page {
    /// Read and checked: what is stored can always be drawn.
    pub fn read(json: &str) -> Result<Page> {
        let page: Page = serde_json::from_str(json).context("the layout's page")?;
        ensure!(
            page.v <= VERSION,
            "this layout was made by a newer photoRx; update to open it"
        );
        ensure!(
            SIDES.contains(&page.w) && SIDES.contains(&page.h),
            "a page is 1 to 60 inches each way"
        );
        ensure!(
            (36.0..=1200.0).contains(&page.dpi),
            "DPI must be 36 to 1200"
        );
        ensure!(
            page.items.len() <= MAX_ITEMS,
            "a layout holds up to {MAX_ITEMS} things"
        );
        page.fill.iter().try_for_each(check)?;
        for item in &page.items {
            near(&[item.angle], 360.0)?;
            match &item.what {
                What::Photo(p) => {
                    near(&p.center, 10.0)?;
                    let [x, y, w, h] = p.crop;
                    ensure!(
                        p.size.iter().all(|v| (1e-4..=10.0).contains(v))
                            && x >= -1e-6
                            && y >= -1e-6
                            && w > 1e-4
                            && h > 1e-4
                            && x + w <= 1.0 + 1e-6
                            && y + h <= 1.0 + 1e-6,
                        "a photo's frame does not fit it"
                    );
                    if let Some(cut) = &p.cut {
                        ensure!(matches!(cut, Shape::Path { .. }), "a cutout is an outline");
                        drawn(cut, true, 0.0).validate()?;
                    }
                }
                What::Text { text, color } => {
                    text.validate()?;
                    check(color)?;
                }
                What::Shape {
                    shape,
                    fill,
                    line,
                    line_color,
                } => {
                    drawn(shape, fill.is_some(), *line).validate()?;
                    fill.iter().chain(line_color).try_for_each(check)?;
                }
            }
        }
        Ok(page)
    }

    /// The photos on it that show, by slot.
    pub fn slots(&self) -> impl Iterator<Item = &str> {
        self.items
            .iter()
            .filter(|i| !i.off)
            .filter_map(|i| match &i.what {
                What::Photo(p) => Some(p.slot.as_str()),
                _ => None,
            })
    }
}

fn near(v: &[f64], most: f64) -> Result<()> {
    ensure!(
        v.iter().all(|v| v.is_finite() && v.abs() <= most),
        "something lies too far off the page"
    );
    Ok(())
}

fn check(f: &Fill) -> Result<()> {
    if let Fill::Gradient { turn, len, mid, .. } = f {
        ensure!(
            turn.abs() <= 360.0 && (0.0..=10.0).contains(len) && mid.abs() <= 10.0,
            "a gradient's settings are out of range"
        );
    }
    Ok(())
}

/// The box a thing is turned about, in pixels, and by how much.
#[derive(Clone, Copy)]
struct Turned {
    mid: Pt,
    size: Pt,
    sin: f64,
    cos: f64,
}

impl Turned {
    fn new(mid: Pt, size: Pt, degrees: f64) -> Turned {
        let (sin, cos) = if degrees == 0.0 {
            (0.0, 1.0)
        } else {
            degrees.to_radians().sin_cos()
        };
        Turned {
            mid,
            size,
            sin,
            cos,
        }
    }

    /// From where it lies upright to where it lies turned.
    fn out(&self, (x, y): Pt) -> Pt {
        let (x, y) = (x - self.mid.0, y - self.mid.1);
        (
            self.mid.0 + x * self.cos - y * self.sin,
            self.mid.1 + x * self.sin + y * self.cos,
        )
    }

    /// And back, from the middle.
    fn back(&self, (x, y): Pt) -> Pt {
        let (x, y) = (x - self.mid.0, y - self.mid.1);
        (x * self.cos + y * self.sin, -x * self.sin + y * self.cos)
    }

    fn corners(&self) -> Vec<Pt> {
        let (w, h) = (self.size.0 / 2.0, self.size.1 / 2.0);
        [(-w, -h), (w, -h), (w, h), (-w, h)]
            .map(|(x, y)| self.out((self.mid.0 + x, self.mid.1 + y)))
            .to_vec()
    }
}

/// The sheet being drawn, in pixels: the page, and the bleed round it.
struct Sheet {
    w: usize,
    h: usize,
    rgb: Vec<u8>,
    /// How solid each pixel is, for a page that is clear where nothing lies.
    solid: Option<Vec<u8>>,
}

impl Sheet {
    /// The part of it that holds all of `points`, `more` pixels wider.
    fn part(&self, points: &[Pt], more: f64) -> Area {
        let side = |v: &dyn Fn(&Pt) -> f64, most: usize| {
            let lo = points.iter().map(v).fold(f64::INFINITY, f64::min) - more - 1.0;
            let hi = points.iter().map(v).fold(f64::NEG_INFINITY, f64::max) + more + 1.0;
            let lo = lo.floor().clamp(0.0, most as f64) as usize;
            (
                lo,
                (hi.ceil().clamp(0.0, most as f64) as usize).max(lo) - lo,
            )
        };
        let ((x, w), (y, h)) = (side(&|p| p.0, self.w), side(&|p| p.1, self.h));
        Area::part((self.w, self.h), (x, y, w, h))
    }

    /// Lay colors over a part of it, as much as `cover` says.
    fn lay(&mut self, area: &Area, cover: &[f32], color: impl Fn(Pt) -> [f64; 3]) {
        for (row, cover) in cover.chunks_exact(area.w.max(1)).enumerate() {
            let y = area.y + row;
            let start = y * self.w + area.x;
            let line = &mut self.rgb[start * 3..][..area.w * 3];
            let mut solid = self.solid.as_mut().map(|s| &mut s[start..][..area.w]);
            for (i, (px, &c)) in line.chunks_exact_mut(3).zip(cover).enumerate() {
                if c <= 0.0 {
                    continue;
                }
                let c = f64::from(c.min(1.0));
                let to = color(((area.x + i) as f64 + 0.5, y as f64 + 0.5));
                // Over what is partly clear, the new color counts for more than it
                // covers: what was there is thin.
                let c = match &mut solid {
                    Some(s) => {
                        let was = f64::from(s[i]) / 255.0;
                        let now = c + was * (1.0 - c);
                        s[i] = (now * 255.0 + 0.5) as u8;
                        c / now
                    }
                    None => c,
                };
                for (v, to) in px.iter_mut().zip(to) {
                    let was = f64::from(*v);
                    *v = (was + (to - was) * c + 0.5) as u8;
                }
            }
        }
    }

    fn pour(&mut self, area: &Area, cover: &[f32], fill: &Fill, on: &Turned) {
        let rgb = |c: Rgb| c.0.map(f64::from);
        match *fill {
            Fill::Color(c) => {
                let c = rgb(c);
                self.lay(area, cover, |_| c);
            }
            Fill::Gradient {
                from,
                to,
                turn,
                len,
                mid,
            } => {
                let (from, to) = (rgb(from), rgb(to));
                let (sin, cos) = turn.to_radians().sin_cos();
                let (dx, dy) = (-sin, cos);
                // How far the box reaches that way, so its corners get the ends.
                let reach = (on.size.0 * dx.abs() + on.size.1 * dy.abs()).max(1e-9);
                self.lay(area, cover, |p| {
                    let (x, y) = on.back(p);
                    let at = (x * dx + y * dy) / reach + 0.5;
                    let t = ((at - mid) / len.max(1e-6) + 0.5).clamp(0.0, 1.0);
                    [0, 1, 2].map(|k| from[k] + (to[k] - from[k]) * t)
                });
            }
        }
    }
}

/// How much of each pixel the engine's drawing covers.
fn stencil(d: &Drawn, area: &Area) -> Vec<f32> {
    let mut white = vec![0u16; area.len() * 3];
    d.draw(&mut white, area);
    white
        .chunks_exact(3)
        .map(|p| f32::from(p[0]) / 65535.0)
        .collect()
}

/// The same for outlines given in the sheet's pixels.
fn filled(area: &Area, outlines: Vec<Vec<Pt>>) -> Vec<f32> {
    let mut cover = vec![0f32; area.len()];
    let moved: Vec<Vec<Pt>> = outlines
        .into_iter()
        .map(|l| {
            l.into_iter()
                .map(|(x, y)| (x - area.x as f64, y - area.y as f64))
                .collect()
        })
        .collect();
    fill::fill(&mut cover, area.w, area.h, &moved);
    cover
}

/// A path's points, each pair moved by `f`.
fn remap(shape: &Shape, f: impl Fn(Pt) -> Pt) -> Shape {
    let mut shape = shape.clone();
    if let Shape::Path { points, .. } = &mut shape {
        for p in points.iter_mut() {
            for pair in p.chunks_exact_mut(2) {
                (pair[0], pair[1]) = f((pair[0], pair[1]));
            }
        }
    }
    shape
}

/// The box round a figure lying upright, in the page's pixels.
fn box_of(shape: &Shape, w: f64, h: f64) -> Option<(Pt, Pt)> {
    let long = w.max(h);
    match shape {
        Shape::Rect { center, size, .. } | Shape::Ellipse { center, size, .. } => Some((
            (center[0] * w, center[1] * h),
            (size[0] * long, size[1] * long),
        )),
        Shape::Path { points, .. } => {
            let side = |i: usize, n: f64| {
                let v = points.iter().map(|p| p[i] * n);
                (
                    v.clone().fold(f64::INFINITY, f64::min),
                    v.fold(f64::NEG_INFINITY, f64::max),
                )
            };
            let ((x0, x1), (y0, y1)) = (side(0, w), side(1, h));
            Some((((x0 + x1) / 2.0, (y0 + y1) / 2.0), (x1 - x0, y1 - y0)))
        }
        _ => None,
    }
}

/// Where a photo comes from: the slot, and how many pixels its longer side
/// should have at least, for the size it is drawn at.
pub type Photos<'a> = dyn FnMut(&str, f64) -> Result<Option<RgbImage>> + 'a;

/// Draw a page `long` pixels on its longer side, without bleed: for the shelf.
pub fn small(page: &Page, long: f64, photos: &mut Photos<'_>) -> Result<RgbImage> {
    let ppi = long / page.w.max(page.h);
    Ok(draw(page, ppi, 0.0, false, photos)?.0)
}

/// The page at its full size, as it is printed: with its bleed and crop marks
/// if it has them.
pub fn full(page: &Page, photos: &mut Photos<'_>) -> Result<RgbImage> {
    let bleed = if page.bleed { BLEED } else { 0.0 };
    let (img, _) = draw(page, page.dpi, bleed, false, photos)?;
    Ok(marked(page, img, image::Rgb([255; 3]), image::Rgb([0; 3])))
}

/// The same, clear where nothing lies on it, if the page has no fill.
pub fn full_clear(page: &Page, photos: &mut Photos<'_>) -> Result<RgbaImage> {
    let bleed = if page.bleed { BLEED } else { 0.0 };
    let (rgb, solid) = draw(page, page.dpi, bleed, true, photos)?;
    let (w, h) = rgb.dimensions();
    let solid = solid.unwrap_or_else(|| vec![255; w as usize * h as usize]);
    let mut all = Vec::with_capacity(solid.len() * 4);
    for (p, a) in rgb.as_raw().chunks_exact(3).zip(solid) {
        all.extend_from_slice(&[p[0], p[1], p[2], a]);
    }
    drop(rgb);
    let img = RgbaImage::from_raw(w, h, all).context("the page's size")?;
    let (paper, ink) = (image::Rgba([255, 255, 255, 0]), image::Rgba([0, 0, 0, 255]));
    Ok(marked(page, img, paper, ink))
}

type Picture<P> = ImageBuffer<P, Vec<u8>>;

/// The page on a larger sheet with its crop marks, if it has bleed.
fn marked<P: Pixel<Subpixel = u8>>(page: &Page, bled: Picture<P>, paper: P, ink: P) -> Picture<P> {
    if !page.bleed {
        return bled;
    }
    let px = |inches: f64| (inches * page.dpi).round() as u32;
    let edge = px(MARKS);
    let (w, h) = (bled.width() + 2 * edge, bled.height() + 2 * edge);
    let mut out = Picture::from_pixel(w, h, paper);
    image::imageops::replace(&mut out, &bled, i64::from(edge), i64::from(edge));
    // Where the page is cut, from the sheet's edge.
    let cut = edge + px(BLEED);
    let thick = px(1.0 / 144.0).max(1);
    let mut rect = |x: u32, y: u32, rw: u32, rh: u32| {
        for y in y..(y + rh).min(h) {
            for x in x..(x + rw).min(w) {
                out.put_pixel(x, y, ink);
            }
        }
    };
    let long = edge * 4 / 5;
    for x in [cut, w - cut - thick] {
        rect(x, 0, thick, long);
        rect(x, h - long, thick, long);
    }
    for y in [cut, h - cut - thick] {
        rect(0, y, long, thick);
        rect(w - long, y, long, thick);
    }
    out
}

/// The page in pixels, and with `clear` how solid each is, if it has no fill.
fn draw(
    page: &Page,
    ppi: f64,
    bleed: f64,
    clear: bool,
    photos: &mut Photos<'_>,
) -> Result<(RgbImage, Option<Vec<u8>>)> {
    let px = |inches: f64| (inches * ppi).round().max(1.0);
    let (w, h) = (px(page.w), px(page.h));
    let b = (bleed * ppi).round();
    let (sw, sh) = (w + 2.0 * b, h + 2.0 * b);
    if sw * sh > MAX_PIXELS {
        bail!(
            "{} x {} inches at {} DPI is too large to make; lower the DPI",
            page.w,
            page.h,
            page.dpi
        );
    }
    let mut sheet = Sheet {
        w: sw as usize,
        h: sh as usize,
        rgb: vec![255; sw as usize * sh as usize * 3],
        solid: (clear && page.fill.is_none()).then(|| vec![0; sw as usize * sh as usize]),
    };
    // From shares of the page to shares of the sheet, bleed and all.
    let frame = Frame {
        x: -b / w,
        y: -b / h,
        sx: w / sw,
        sy: h / sh,
        sl: w.max(h) / sw.max(sh),
    };
    let long = w.max(h);
    if let Some(fill) = &page.fill {
        let all = Area::whole(sheet.w, sheet.h);
        let ground = Turned::new((b + w / 2.0, b + h / 2.0), (w, h), 0.0);
        sheet.pour(&all, &vec![1.0; all.len()], fill, &ground);
    }
    for item in page.items.iter().filter(|i| !i.off) {
        match &item.what {
            What::Photo(p) => {
                let near = TOUCHES * ppi;
                let (mut fw, mut fh) = (p.size[0] * long, p.size[1] * long);
                let (mut x, mut y) = (p.center[0] * w - fw / 2.0, p.center[1] * h - fh / 2.0);
                if b > 0.0 && item.angle == 0.0 && p.cut.is_none() {
                    let (right, below) = (x + fw >= w - near, y + fh >= h - near);
                    if x <= near {
                        (x, fw) = (x - b, fw + b);
                    }
                    if y <= near {
                        (y, fh) = (y - b, fh + b);
                    }
                    fw += if right { b } else { 0.0 };
                    fh += if below { b } else { 0.0 };
                }
                place(&mut sheet, p, item.angle, (x + b, y + b, fw, fh), photos)?;
            }
            What::Text { text, color } => {
                let (tw, th) = (text.width * long, text.height() * long);
                let at = (text.at[0] * w + b + tw / 2.0, text.at[1] * h + b + th / 2.0);
                let on = Turned::new(at, (tw, th), item.angle);
                let lines: Vec<Vec<Pt>> = text
                    .outlines(w as usize, h as usize)
                    .into_iter()
                    .map(|l| l.into_iter().map(|(x, y)| on.out((x + b, y + b))).collect())
                    .collect();
                let points: Vec<Pt> = lines.iter().flatten().copied().collect();
                if points.is_empty() {
                    continue;
                }
                let area = sheet.part(&points, 0.0);
                if !area.is_empty() {
                    let cover = filled(&area, lines);
                    sheet.pour(&area, &cover, color, &on);
                }
            }
            What::Shape {
                shape,
                fill,
                line,
                line_color,
            } => {
                let Some((mid, size)) = box_of(shape, w, h) else {
                    continue;
                };
                let on = Turned::new((mid.0 + b, mid.1 + b), size, item.angle);
                let turned = match shape {
                    Shape::Path { .. } => {
                        let still = Turned::new(mid, size, item.angle);
                        remap(shape, |(x, y)| {
                            let (x, y) = still.out((x * w, y * h));
                            (x / w, y / h)
                        })
                    }
                    other => {
                        let mut s = other.clone();
                        if let Shape::Rect { angle, .. } | Shape::Ellipse { angle, .. } = &mut s {
                            *angle = item.angle;
                        }
                        s
                    }
                };
                let area = sheet.part(&on.corners(), line * long);
                if area.is_empty() {
                    continue;
                }
                if let Some(fill) = fill {
                    let d = drawn(&turned, true, 0.0).reframed(&frame);
                    sheet.pour(&area, &stencil(&d, &area), fill, &on);
                }
                if let Some(color) = line_color.as_ref().filter(|_| *line > 0.0) {
                    let d = drawn(&turned, false, *line).reframed(&frame);
                    // Its gradient runs over the border's own box.
                    let wide = Turned {
                        size: (size.0 + line * long, size.1 + line * long),
                        ..on
                    };
                    sheet.pour(&area, &stencil(&d, &area), color, &wide);
                }
            }
        }
    }
    let img = RgbImage::from_raw(sheet.w as u32, sheet.h as u32, sheet.rgb);
    Ok((img.context("the page's size")?, sheet.solid))
}

/// A photo in its frame at `(x, y, w, h)`, in the sheet's pixels.
fn place(
    sheet: &mut Sheet,
    p: &Placed,
    angle: f64,
    (x, y, w, h): (f64, f64, f64, f64),
    photos: &mut Photos<'_>,
) -> Result<()> {
    let [cx, cy, cw, ch] = p.crop;
    // Upright on whole pixels, so its edges and its detail stay sharp.
    let (x, y, w, h) = if angle == 0.0 {
        let (l, t) = (x.round(), y.round());
        (
            l,
            t,
            ((x + w).round() - l).max(1.0),
            ((y + h).round() - t).max(1.0),
        )
    } else {
        (x, y, w, h)
    };
    let on = Turned::new((x + w / 2.0, y + h / 2.0), (w, h), angle);
    let area = sheet.part(&on.corners(), 0.0);
    if area.is_empty() {
        return Ok(());
    }
    let Some(photo) = photos(&p.slot, (w / cw).max(h / ch))? else {
        // Its file is not there: its place, in gray.
        let cover = filled(&area, vec![on.corners()]);
        sheet.lay(&area, &cover, |_| [128.0; 3]);
        return Ok(());
    };
    let (pw, ph) = (f64::from(photo.width()), f64::from(photo.height()));
    // The frame may have grown into the bleed: the crop keeps its middle and
    // takes the frame's shape, so nothing is stretched.
    let (mut kw, mut kh) = (cw * pw, ch * ph);
    if kw * h > kh * w {
        kw = kh * w / h;
    } else {
        kh = kw * h / w;
    }
    let (kx, ky) = (
        (cx + cw / 2.0) * pw - kw / 2.0,
        (cy + ch / 2.0) * ph - kh / 2.0,
    );
    let side = |v: f64, len: f64, most: f64| {
        let a = v.round().clamp(0.0, most - 1.0);
        (
            a as u32,
            ((v + len).round().clamp(a + 1.0, most) - a) as u32,
        )
    };
    let ((sx, sw), (sy, sh)) = (side(kx, kw, pw), side(ky, kh, ph));
    let part = image::imageops::crop_imm(&photo, sx, sy, sw, sh).to_image();
    drop(photo);
    let (tw, th) = (w.round().max(1.0) as u32, h.round().max(1.0) as u32);
    let mut part = if tw <= sw && th <= sh {
        crate::media::shrink_exact(&part, tw, th)
    } else {
        image::imageops::resize(&part, tw, th, image::imageops::FilterType::CatmullRom)
    };
    if p.flip {
        image::imageops::flip_horizontal_in_place(&mut part);
    }
    let mut cover = filled(&area, vec![on.corners()]);
    if let Some(cut) = &p.cut {
        let (full_w, full_h) = (sheet.w as f64, sheet.h as f64);
        let line = remap(cut, |(u, v)| {
            let (mut u, v) = ((u * pw - kx) / kw, (v * ph - ky) / kh);
            if p.flip {
                u = 1.0 - u;
            }
            let (px, py) = on.out((x + u * w, y + v * h));
            (px / full_w, py / full_h)
        });
        let inside = stencil(&drawn(&line, true, 0.0), &area);
        cover.iter_mut().zip(inside).for_each(|(c, i)| *c *= i);
    }
    let (mw, mh) = (part.width() as usize, part.height() as usize);
    let raw = part.as_raw();
    let at = |x: usize, y: usize| {
        let i = (y * mw + x) * 3;
        [raw[i], raw[i + 1], raw[i + 2]].map(f64::from)
    };
    if angle == 0.0 {
        let (x0, y0) = (x, y);
        sheet.lay(&area, &cover, |(px, py)| {
            at(
                ((px - x0) as usize).min(mw - 1),
                ((py - y0) as usize).min(mh - 1),
            )
        });
    } else {
        let (kx, ky) = (mw as f64 / w, mh as f64 / h);
        sheet.lay(&area, &cover, |p| {
            // Between the four pixels round the point.
            let (u, v) = on.back(p);
            let u = ((u + w / 2.0) * kx - 0.5).clamp(0.0, (mw - 1) as f64);
            let v = ((v + h / 2.0) * ky - 0.5).clamp(0.0, (mh - 1) as f64);
            let (x0, y0) = (u as usize, v as usize);
            let (x1, y1) = ((x0 + 1).min(mw - 1), (y0 + 1).min(mh - 1));
            let (fu, fv) = (u - x0 as f64, v - y0 as f64);
            let (a, b, c, d) = (at(x0, y0), at(x1, y0), at(x0, y1), at(x1, y1));
            [0, 1, 2].map(|k| {
                let top = a[k] + (b[k] - a[k]) * fu;
                let low = c[k] + (d[k] - c[k]) * fu;
                top + (low - top) * fv
            })
        });
    }
    Ok(())
}

/// A PDF of finished pages, each a JPEG with its size in pixels and its page:
/// one picture a page, as scanRx's `pdf.rs` writes them. A page with bleed says
/// where it is cut (TrimBox), as print shops expect.
pub fn pdf(pages: &[(Vec<u8>, (u32, u32), &Page)]) -> Vec<u8> {
    let mut out: Vec<u8> = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut starts = Vec::new();
    let mut object = |out: &mut Vec<u8>, parts: &[&[u8]]| {
        starts.push(out.len());
        out.extend(format!("{} 0 obj\n", starts.len()).as_bytes());
        parts.iter().for_each(|p| out.extend(*p));
        out.extend(b"\nendobj\n");
    };
    object(&mut out, &[b"<< /Type /Catalog /Pages 2 0 R >>"]);
    let kids: Vec<String> = (0..pages.len())
        .map(|i| format!("{} 0 R", 3 + 3 * i))
        .collect();
    let tree = format!(
        "<< /Type /Pages /Kids [{}] /Count {} >>",
        kids.join(" "),
        pages.len()
    );
    object(&mut out, &[tree.as_bytes()]);
    for (i, (jpeg, (pw, ph), page)) in pages.iter().enumerate() {
        let (img, draw) = (4 + 3 * i, 5 + 3 * i);
        let margin = if page.bleed { BLEED + MARKS } else { 0.0 };
        // Points, 72 to the inch.
        let (w, h) = (
            (page.w + 2.0 * margin) * 72.0,
            (page.h + 2.0 * margin) * 72.0,
        );
        let inset = |by: f64| {
            let by = by * 72.0;
            format!("[{by:.2} {by:.2} {:.2} {:.2}]", w - by, h - by)
        };
        let boxes = if page.bleed {
            format!(" /BleedBox {} /TrimBox {}", inset(MARKS), inset(margin))
        } else {
            String::new()
        };
        let leaf = format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {w:.2} {h:.2}]{boxes} \
             /Resources << /XObject << /Im0 {img} 0 R >> >> /Contents {draw} 0 R >>"
        );
        object(&mut out, &[leaf.as_bytes()]);
        let head = format!(
            "<< /Type /XObject /Subtype /Image /Width {pw} /Height {ph} /ColorSpace /DeviceRGB \
             /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n",
            jpeg.len()
        );
        object(&mut out, &[head.as_bytes(), jpeg, b"\nendstream"]);
        let ops = format!("q {w:.2} 0 0 {h:.2} 0 0 cm /Im0 Do Q");
        let body = format!("<< /Length {} >>\nstream\n{ops}\nendstream", ops.len());
        object(&mut out, &[body.as_bytes()]);
    }
    let at = out.len();
    let n = starts.len() + 1;
    out.extend(format!("xref\n0 {n}\n0000000000 65535 f \n").as_bytes());
    for s in &starts {
        out.extend(format!("{s:010} 00000 n \n").as_bytes());
    }
    out.extend(
        format!("trailer\n<< /Size {n} /Root 1 0 R >>\nstartxref\n{at}\n%%EOF\n").as_bytes(),
    );
    out
}

/// A clear picture as a PNG.
pub fn png(img: &RgbaImage) -> Result<Vec<u8>> {
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png)?;
    Ok(out.into_inner())
}

/// And as a TIFF, which has to say that its fourth channel is how solid it is:
/// the `image` crate's does not.
pub fn tiff(img: &RgbaImage) -> Result<Vec<u8>> {
    use tiff::{encoder, tags::ExtraSamples};
    let mut out = std::io::Cursor::new(Vec::new());
    let mut file = encoder::TiffEncoder::new(&mut out)?;
    let mut page = file.new_image::<encoder::colortype::RGB8>(img.width(), img.height())?;
    page.extra_samples(&[ExtraSamples::UnassociatedAlpha])?;
    page.write_data(img.as_raw())?;
    Ok(out.into_inner())
}

#[cfg(test)]
mod tests;
