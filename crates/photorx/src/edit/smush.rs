//! Smush (0.16.0, from glitchRx 0.10.0; glitchrx_core's `smush` module):
//! the steps at the top of an edit pressed into one picture, so only the
//! steps below run. A step works on what the steps above handed it, so a
//! smush is always "everything through here".
//!
//! **The picture is disposable.** photoRx keeps a saved edit's smush with
//! its steps (the page always keeps them), so the picture can always be
//! made again: rendering the steps gives the same picture, which is what
//! a render does when it is not held ([`super::render`]). The pictures are
//! held here, in memory, a few at a time, by fingerprint; nothing goes to
//! disk except inside a `.phrx` saved with a smush. A one-way smush (a
//! project saved without its steps, then opened) has its picture only in
//! that project, and it is read from there again when needed (`api.rs`).
//!
//! **The canvas.** The picture is the canvas at full size, as the steps
//! above left it: on the photo turned the right way up (quarter turns,
//! edit::frame), before the angle, the tilts and the crop of the result,
//! which run after the steps, and with the raw settings that developed it
//! (fixed while smushed). A quarter turn while smushed turns the picture
//! as it is read (edit::frame's `smush_turns`). A render at another size (a
//! preview, a thumbnail) starts from the picture scaled to the canvas it
//! has; those scaled copies are kept here too.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard};

use anyhow::Result;
use glitchrx_core::raster::{Picture, Raster};
use glitchrx_core::recipe::Recipe;
use glitchrx_core::smush::{self, Loaded, Smush};

use super::Bits;

/// How many full-size pictures are held: the one in use, the one before it
/// (for undo), and one more. A 16-bit 26 MP picture is about 150 MB.
const KEEP: usize = 3;
/// How many scaled copies are held (a preview size and a thumbnail size,
/// for a picture or two).
const SCALED: usize = 4;

struct Held {
    id: String,
    picture: Arc<Picture>,
    /// Its PNG, once encoded (on making it, or when a project is saved).
    png: Option<Arc<Vec<u8>>>,
}

struct Scaled {
    id: String,
    size: (usize, usize),
    picture: Arc<Picture>,
}

/// Held pictures and their scaled copies. One for the process ([`STORE`]):
/// the pictures are found by fingerprint, so it does not matter which
/// request made them.
pub struct Store {
    lists: Mutex<Lists>,
}

struct Lists {
    held: VecDeque<Held>,
    scaled: VecDeque<Scaled>,
}

pub static STORE: Store = Store::new();

impl Store {
    pub const fn new() -> Store {
        Store {
            lists: Mutex::new(Lists {
                held: VecDeque::new(),
                scaled: VecDeque::new(),
            }),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Lists> {
        // A panic while holding it leaves at worst a stale list; recover it.
        self.lists.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Hold a picture (and its PNG, if encoded already), most recent
    /// first; returns its fingerprint.
    pub fn hold(&self, picture: Arc<Picture>, png: Option<Arc<Vec<u8>>>) -> String {
        let id = smush::fingerprint(&picture);
        let mut s = self.lock();
        let png = match s.held.iter().position(|h| h.id == id) {
            Some(i) => s.held.remove(i).and_then(|h| h.png).or(png),
            None => png,
        };
        s.held.push_front(Held {
            id: id.clone(),
            picture,
            png,
        });
        s.held.truncate(KEEP);
        id
    }

    /// The picture `id`, if held; it becomes the most recent.
    pub fn get(&self, id: &str) -> Option<Arc<Picture>> {
        let mut s = self.lock();
        let i = s.held.iter().position(|h| h.id == id)?;
        let h = s.held.remove(i)?;
        let picture = h.picture.clone();
        s.held.push_front(h);
        Some(picture)
    }

    /// Fill `recipe`'s smush with its picture, when held.
    pub fn load(&self, recipe: &mut Recipe) {
        if let Some(s) = &mut recipe.smush
            && s.loaded.0.is_none()
        {
            s.loaded = Loaded(self.get(&s.picture));
        }
    }

    /// The PNG of the picture `id` for a project, encoded once and kept;
    /// None if the picture is not held.
    pub fn png(&self, id: &str) -> Option<Result<Arc<Vec<u8>>>> {
        let picture = {
            let s = self.lock();
            let h = s.held.iter().find(|h| h.id == id)?;
            if let Some(png) = &h.png {
                return Some(Ok(png.clone()));
            }
            h.picture.clone()
        };
        // Encoded outside the lock: a large picture takes a few seconds.
        Some(smush::encode(&picture).map_err(Into::into).map(|png| {
            let png = Arc::new(png);
            if let Some(h) = self.lock().held.iter_mut().find(|h| h.id == id) {
                h.png = Some(png.clone());
            }
            png
        }))
    }

    /// The smush's picture scaled to `size`, made once and kept.
    fn scaled(&self, id: &str, full: &Picture, size: (usize, usize)) -> Arc<Picture> {
        if let Some(c) = self
            .lock()
            .scaled
            .iter()
            .find(|c| c.id == id && c.size == size)
        {
            return c.picture.clone();
        }
        // Scaled outside the lock: a large picture takes a moment.
        let p = Arc::new(match full {
            Picture::Eight(r) => Picture::Eight(r.resize(size.0, size.1)),
            Picture::Sixteen(r) => Picture::Sixteen(r.resize(size.0, size.1)),
        });
        let mut s = self.lock();
        s.scaled.push_front(Scaled {
            id: id.to_string(),
            size,
            picture: p.clone(),
        });
        s.scaled.truncate(SCALED);
        p
    }
}

/// The recipe whose render is the picture of a smush through `through`
/// steps of `recipe`: those steps, with the raw settings that shape what
/// they start from, but without the frame and the crop of the result,
/// which come after them. On the photo turned the way up a smush's picture
/// is made (edit::frame): the photo's own turn for a new smush, or the one
/// recorded for a smush made again from its kept steps. Smushing on top of
/// a smush, that one's picture is read as it is in `recipe`. `size` is the
/// photo's as `recipe` turns it.
pub fn top_through(recipe: &Recipe, through: usize, size: (usize, usize)) -> Result<Recipe> {
    let mut top = recipe.upto(through);
    if let Some(d) = super::develop::take(&mut recipe.clone())? {
        super::develop::put(&mut top, &d);
    }
    if recipe.smush.is_some() {
        super::frame::keep_turn(recipe, &mut top);
    } else {
        // The named masks and pieces turned with the photo: back they go.
        let back = (4 - super::frame::after_smush(recipe)) % 4;
        super::frame::turn_lists(&mut top, back, size);
        super::frame::set_turns(&mut top, super::frame::smush_turns_of(recipe));
    }
    if top.crop_result {
        top.crop = None;
        top.crop_result = false;
    }
    Ok(top)
}

/// [`top_through`] of a smushed recipe: its kept steps, as they made its
/// picture.
pub fn top(recipe: &Recipe, size: (usize, usize)) -> Result<Recipe> {
    let kept = recipe.smush.as_ref().map_or(0, |s| s.jams.len());
    top_through(&recipe.unsmushed(), kept, size)
}

/// The picture the steps below start from, for a canvas of `size` at
/// depth `S`: the smush's picture, scaled down to it when the render is
/// smaller than the photo. None when the picture is not loaded.
pub fn canvas<S: Bits>(s: &Smush, size: (usize, usize)) -> Result<Option<Raster<S>>> {
    let Some(full) = &s.loaded.0 else {
        return Ok(None);
    };
    if full.size() == size {
        return Ok(Some(s.start(size)?));
    }
    // At the depth asked for, through the core's own conversion.
    let at = Smush {
        loaded: Loaded(Some(STORE.scaled(&s.picture, full, size))),
        ..s.clone()
    };
    Ok(Some(at.start(size)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(v: u8) -> Arc<Picture> {
        Arc::new(Picture::Eight(Raster::new(4, 2, vec![v; 24])))
    }

    #[test]
    fn keeps_the_latest_and_encodes_once() {
        let store = Store::new();
        let ids: Vec<String> = (100..104).map(|v| store.hold(picture(v), None)).collect();
        assert!(store.get(&ids[0]).is_none(), "the oldest went");
        let png = store.png(&ids[3]).unwrap().unwrap();
        assert!(Arc::ptr_eq(&png, &store.png(&ids[3]).unwrap().unwrap()));
        let (id, back) = smush::decode(&png).unwrap();
        assert_eq!((id, &back), (ids[3].clone(), picture(103).as_ref()));
    }

    #[test]
    fn a_smaller_canvas_gets_the_picture_scaled_at_its_depth() {
        let p = picture(90);
        let s = Smush::new(p, 1, Vec::new());
        let small: Raster<u16> = canvas(&s, (2, 1)).unwrap().unwrap();
        assert_eq!((small.width, small.height), (2, 1));
        assert!(small.bytes.iter().all(|&v| v == 90 * 257));
        let none = Smush {
            loaded: Loaded(None),
            ..s
        };
        assert!(canvas::<u8>(&none, (2, 1)).unwrap().is_none());
    }
}
