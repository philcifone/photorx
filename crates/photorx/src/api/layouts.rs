//! The layouts' part of the API (SPEC 16): the pages themselves, the photos on
//! them with their own copies of the edits, and exporting.
//!
//! A layout's photo answers to the same requests for its edit as the photo
//! itself does, so the editor works on either and need not know which.

use std::collections::{HashMap, HashSet};

use rusqlite::{Connection, params};

use anyhow::Context as _;

use super::*;
use crate::layout::{self, Page};

/// Rendered pictures kept, the newest last, and all of their bytes.
#[derive(Default)]
pub struct Pictures(Vec<(String, Arc<Vec<u8>>)>);

impl Pictures {
    const MOST: usize = 96 << 20;

    fn get(&self, key: &str) -> Option<Arc<Vec<u8>>> {
        self.0
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, p)| p.clone())
    }

    fn put(&mut self, key: String, jpeg: Arc<Vec<u8>>) {
        self.0.retain(|(k, _)| *k != key);
        self.0.push((key, jpeg));
        let mut bytes: usize = self.0.iter().map(|(_, p)| p.len()).sum();
        while bytes > Self::MOST && self.0.len() > 1 {
            bytes -= self.0.remove(0).1.len();
        }
    }
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/layouts", get(list).post(create))
        .route("/api/layouts/{id}", get(open).put(save).delete(remove))
        .route("/api/layouts/{id}/thumb", get(thumb_of_page))
        .route("/api/layouts/{id}/photos", post(add_photo))
        .route("/api/layouts/{id}/photos/{slot}/update", post(update_photo))
        .route("/api/layouts/{id}/photos/{slot}/picture", get(picture))
        .route(
            "/api/layouts/{id}/photos/{slot}/edit",
            get(get_copy).put(put_copy).delete(delete_copy),
        )
        .route("/api/layouts/{id}/photos/{slot}/size", get(size_of))
        .route("/api/layouts/{id}/export", post(export))
        .route("/api/photos/{id}/size", get(size_of_photo))
}

/// The longest page kept.
const MAX_PAGE: usize = 512 * 1024;

/// A photo of a layout, as stored.
#[derive(Clone)]
struct Copy {
    slot: String,
    /// The photo; none for another layout, placed as a picture.
    photo: Option<i64>,
    layout: Option<i64>,
    setlist: Option<String>,
    state: Option<String>,
    at: Option<i64>,
}

/// One as the page has it.
#[derive(Serialize)]
struct CopyView {
    slot: String,
    photo_id: Option<i64>,
    /// Another layout, placed as a picture.
    layout_id: Option<i64>,
    name: String,
    /// The photo's, so that the page knows whether it can be edited here.
    kind: Option<String>,
    /// The file, or the layout, is gone.
    missing: bool,
    /// Which edit the picture shows: a new one is a new address.
    stamp: i64,
    /// The photo's edit in the library is another than the one copied.
    changed: bool,
}

#[derive(Serialize)]
struct Opened {
    id: i64,
    name: String,
    page: serde_json::Value,
    updated_at: i64,
    photos: Vec<CopyView>,
}

#[derive(Serialize)]
struct Listed {
    id: i64,
    name: String,
    w: f64,
    h: f64,
    updated_at: i64,
    /// What the small picture shows, for its address.
    stamp: i64,
    /// Exported pictures in the index.
    exports: Vec<i64>,
    /// The photos on its page, those on a layout placed there too.
    photos: Vec<i64>,
}

impl Copy {
    /// The photo, for what only a photo has.
    fn photo(&self) -> ApiResult<i64> {
        self.photo.ok_or_else(not_found)
    }
}

fn copies(conn: &Connection, id: i64) -> rusqlite::Result<Vec<Copy>> {
    conn.prepare_cached(
        "SELECT slot, photo_id, from_layout, setlist, state, updated_at FROM layout_photos
         WHERE layout_id = ?1 ORDER BY rowid",
    )?
    .query_map([id], |r| {
        Ok(Copy {
            slot: r.get(0)?,
            photo: r.get(1)?,
            layout: r.get(2)?,
            setlist: r.get(3)?,
            state: r.get(4)?,
            at: r.get(5)?,
        })
    })?
    .collect()
}

fn copy_of(st: &AppState, id: i64, slot: &str) -> ApiResult<Copy> {
    copies(&st.db(), id)?
        .into_iter()
        .find(|c| c.slot == slot)
        .ok_or_else(not_found)
}

fn views(conn: &Connection, id: i64) -> rusqlite::Result<Vec<CopyView>> {
    let mut all: Vec<CopyView> = conn
        .prepare_cached(
            "SELECT l.slot, l.photo_id, coalesce(p.name, f.name, 'Layout'),
                    CASE WHEN l.photo_id IS NULL THEN f.id IS NULL ELSE p.missing_since IS NOT NULL END,
                    coalesce(l.updated_at, 0),
                    l.photo_id IS NOT NULL AND l.library_at IS NOT e.updated_at, l.from_layout, p.kind
             FROM layout_photos l LEFT JOIN photos p ON p.id = l.photo_id
             LEFT JOIN layouts f ON f.id = l.from_layout
             LEFT JOIN edits e ON e.photo_id = l.photo_id AND e.owner_id = 1
             WHERE l.layout_id = ?1 ORDER BY l.rowid",
        )?
        .query_map([id], |r| {
            Ok(CopyView {
                slot: r.get(0)?,
                photo_id: r.get(1)?,
                name: r.get(2)?,
                missing: r.get(3)?,
                stamp: r.get(4)?,
                changed: r.get(5)?,
                layout_id: r.get(6)?,
                kind: r.get(7)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    for v in &mut all {
        if let Some(from) = v.layout_id {
            v.stamp = stamp_of(conn, from)?;
        }
    }
    Ok(all)
}

/// A layout and every one placed on it, however deep. UNION drops one met twice,
/// so this always ends.
const WITHIN: &str = "WITH RECURSIVE within(id) AS (
    SELECT ?1 UNION
    SELECT l.from_layout FROM layout_photos l JOIN within ON l.layout_id = within.id
    WHERE l.from_layout IS NOT NULL)";

/// When what a layout's picture shows last changed.
fn stamp_of(conn: &Connection, id: i64) -> rusqlite::Result<i64> {
    conn.prepare_cached(&format!(
        "{WITHIN} SELECT coalesce(max(at), 0) FROM (
             SELECT updated_at AS at FROM layouts JOIN within USING (id)
             UNION ALL
             SELECT l.updated_at FROM layout_photos l JOIN within ON l.layout_id = within.id)"
    ))?
    .query_row([id], |r| r.get(0))
}

/// Whether `inner` is `id`, or has it somewhere on it.
fn holds(conn: &Connection, inner: i64, id: i64) -> rusqlite::Result<bool> {
    conn.query_row(
        &format!("{WITHIN} SELECT EXISTS(SELECT 1 FROM within WHERE id = ?2)"),
        [inner, id],
        |r| r.get(0),
    )
}

/// A row of a layout's strip: its slot, and the photo or the layout in it.
type Placed = (String, Option<i64>, Option<i64>);

/// The photos whose place on a layout's page is taken, through the layouts on it.
/// `pages` has every page's slots.
fn photos_on(
    id: i64,
    pages: &HashMap<i64, HashSet<String>>,
    rows: &HashMap<i64, Vec<Placed>>,
    seen: &mut HashSet<i64>,
    out: &mut Vec<i64>,
) {
    if !seen.insert(id) {
        return;
    }
    let (Some(slots), Some(rows_here)) = (pages.get(&id), rows.get(&id)) else {
        return;
    };
    for (_, photo, from) in rows_here.iter().filter(|r| slots.contains(&r.0)) {
        if let Some(p) = photo.filter(|p| !out.contains(p)) {
            out.push(p);
        }
        if let Some(from) = from {
            photos_on(*from, pages, rows, seen, out);
        }
    }
}

/// A layout's name and page.
fn page_of(conn: &Connection, id: i64) -> ApiResult<(String, String, i64)> {
    conn.query_row(
        "SELECT name, page, updated_at FROM layouts WHERE id = ?1",
        [id],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )
    .optional()?
    .ok_or_else(not_found)
}

fn checked(page: &serde_json::Value) -> ApiResult<String> {
    let text = page.to_string();
    if text.len() > MAX_PAGE {
        return Err(bad("the layout is too long"));
    }
    Page::read(&text).map_err(|e| bad(format!("{e:#}")))?;
    Ok(text)
}

/// A name with something in it, no longer than a file's may be.
fn named(name: &str) -> String {
    let name: String = name.trim().chars().take(80).collect();
    if name.is_empty() {
        "Untitled layout".into()
    } else {
        name
    }
}

/// The layouts of the library that is open, the last changed first.
async fn list(State(st): State<Shared>) -> ApiResult<Json<Vec<Listed>>> {
    let conn = st.db();
    let rows: Vec<(i64, String, String, i64, bool)> = conn
        .prepare_cached(
            "SELECT id, name, page, updated_at, ?1 = '' OR library = ?1
             FROM layouts ORDER BY updated_at DESC",
        )?
        .query_map([&st.view], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })?
        .collect::<Result<_, _>>()?;
    let parsed: HashMap<i64, serde_json::Value> = rows
        .iter()
        .map(|r| (r.0, serde_json::from_str(&r.2).unwrap_or_default()))
        .collect();
    let pages: HashMap<i64, HashSet<String>> = parsed
        .iter()
        .map(|(id, page)| {
            let items = page["items"].as_array().into_iter().flatten();
            let slots = items.filter_map(|i| i["slot"].as_str().map(str::to_owned));
            (*id, slots.collect())
        })
        .collect();
    let mut placed: HashMap<i64, Vec<Placed>> = HashMap::new();
    let all: Vec<(i64, String, Option<i64>, Option<i64>)> = conn
        .prepare_cached("SELECT layout_id, slot, photo_id, from_layout FROM layout_photos")?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
        .collect::<Result<_, _>>()?;
    for (id, slot, photo, from) in all {
        placed.entry(id).or_default().push((slot, photo, from));
    }
    // Which photo of the index each exported file is.
    let mut exports: HashMap<i64, Vec<i64>> = HashMap::new();
    let files: Vec<(i64, String)> = conn
        .prepare_cached("SELECT layout_id, path FROM layout_files")?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<Result<_, _>>()?;
    let mut at = conn.prepare_cached("SELECT id FROM photos WHERE path = ?1")?;
    for (id, path) in files {
        let Ok(rel) = std::path::Path::new(&path).strip_prefix(&st.library) else {
            continue;
        };
        if let Some(photo) = at
            .query_row([rel.to_string_lossy()], |r| r.get(0))
            .optional()?
        {
            exports.entry(id).or_default().push(photo);
        }
    }
    let mut out = Vec::new();
    for (id, name, _, updated_at, here) in rows {
        if !here {
            continue;
        }
        let side = |k: &str| parsed[&id][k].as_f64().unwrap_or(1.0);
        let mut photos = Vec::new();
        photos_on(id, &pages, &placed, &mut HashSet::new(), &mut photos);
        out.push(Listed {
            id,
            name,
            w: side("w"),
            h: side("h"),
            updated_at,
            stamp: stamp_of(&conn, id)?,
            exports: exports.remove(&id).unwrap_or_default(),
            photos,
        });
    }
    Ok(Json(out))
}

#[derive(Deserialize)]
struct Create {
    #[serde(default)]
    name: String,
    page: serde_json::Value,
    /// Photos for its strip, from the index, and layouts as pictures.
    #[serde(default)]
    photos: Vec<i64>,
    #[serde(default)]
    layouts: Vec<i64>,
}

async fn create(State(st): State<Shared>, Json(req): Json<Create>) -> ApiResult<Json<Opened>> {
    let page = checked(&req.page)?;
    let now = scan::now_ms();
    let id = {
        let mut conn = st.db();
        let tx = conn.transaction()?;
        tx.execute(
            "INSERT INTO layouts (library, name, page, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?4)",
            params![st.view, named(&req.name), page, now],
        )?;
        let id = tx.last_insert_rowid();
        for photo in &req.photos {
            take(&tx, id, *photo, now)?;
        }
        for from in &req.layouts {
            take_layout(&tx, id, *from, now)?;
        }
        tx.commit()?;
        id
    };
    opened(&st, id)
}

fn opened(st: &AppState, id: i64) -> ApiResult<Json<Opened>> {
    let conn = st.db();
    let (name, page, updated_at) = page_of(&conn, id)?;
    // What a newer photoRx made is not opened, and so not written over.
    Page::read(&page).map_err(|e| bad(format!("{e:#}")))?;
    Ok(Json(Opened {
        id,
        name,
        page: serde_json::from_str(&page).map_err(anyhow::Error::from)?,
        updated_at,
        photos: views(&conn, id)?,
    }))
}

async fn open(State(st): State<Shared>, Path(id): Path<i64>) -> ApiResult<Json<Opened>> {
    opened(&st, id)
}

/// Copy a photo and its edit into a layout: its new slot.
fn take(conn: &Connection, layout: i64, photo: i64, now: i64) -> ApiResult<String> {
    let known: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM photos WHERE id = ?1)",
        [photo],
        |r| r.get(0),
    )?;
    if !known {
        return Err(not_found());
    }
    let edit = db::edit(conn, photo)?;
    let slot = next_slot(conn, layout)?;
    conn.execute(
        "INSERT INTO layout_photos (layout_id, slot, photo_id, setlist, state, updated_at, library_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            layout,
            slot,
            photo,
            edit.as_ref().map(|e| &e.setlist),
            edit.as_ref().and_then(|e| e.state.as_ref()),
            edit.as_ref().map(|_| now),
            edit.as_ref().map(|e| e.updated_at),
        ],
    )?;
    Ok(slot)
}

/// Put another layout into one, as a picture that follows it.
fn take_layout(conn: &Connection, layout: i64, from: i64, now: i64) -> ApiResult<String> {
    page_of(conn, from)?;
    if holds(conn, from, layout)? {
        return Err(bad("a layout cannot lie on itself"));
    }
    let slot = next_slot(conn, layout)?;
    conn.execute(
        "INSERT INTO layout_photos (layout_id, slot, from_layout, updated_at) VALUES (?1, ?2, ?3, ?4)",
        params![layout, slot, from, now],
    )?;
    Ok(slot)
}

fn next_slot(conn: &Connection, layout: i64) -> rusqlite::Result<String> {
    conn.query_row(
        "SELECT 'p' || (coalesce(max(CAST(substr(slot, 2) AS INTEGER)), 0) + 1)
         FROM layout_photos WHERE layout_id = ?1",
        [layout],
        |r| r.get(0),
    )
}

#[derive(Deserialize)]
struct Save {
    name: String,
    page: serde_json::Value,
    /// The `updated_at` of the layout this replaces.
    base: i64,
}

async fn save(
    State(st): State<Shared>,
    Path(id): Path<i64>,
    Json(req): Json<Save>,
) -> ApiResult<Json<serde_json::Value>> {
    let page = checked(&req.page)?;
    let name = named(&req.name);
    let conn = st.db();
    let (old_name, old_page, at) = page_of(&conn, id)?;
    // The same sent twice, its first answer lost, is fine.
    if (old_name.as_str(), old_page.as_str()) == (name.as_str(), page.as_str()) {
        return Ok(Json(serde_json::json!({ "updated_at": at })));
    }
    let now = scan::now_ms().max(at + 1);
    let n = conn.execute(
        "UPDATE layouts SET name = ?2, page = ?3, updated_at = ?4
         WHERE id = ?1 AND updated_at = ?5",
        params![id, name, page, now, req.base],
    )?;
    if n == 0 {
        return Err(ApiError(
            StatusCode::CONFLICT,
            "this layout was changed somewhere else".into(),
        ));
    }
    Ok(Json(serde_json::json!({ "updated_at": now })))
}

/// The layout goes; what was exported from it stays.
async fn remove(State(st): State<Shared>, Path(id): Path<i64>) -> ApiResult<StatusCode> {
    match st.db().execute("DELETE FROM layouts WHERE id = ?1", [id])? {
        0 => Err(not_found()),
        _ => Ok(StatusCode::NO_CONTENT),
    }
}

#[derive(Deserialize)]
struct AddPhoto {
    /// A photo of the index, with its edit as it is now;
    #[serde(default)]
    photo: Option<i64>,
    /// or another layout, as a picture.
    #[serde(default)]
    layout: Option<i64>,
}

async fn add_photo(
    State(st): State<Shared>,
    Path(id): Path<i64>,
    Json(req): Json<AddPhoto>,
) -> ApiResult<Json<CopyView>> {
    let conn = st.db();
    page_of(&conn, id)?;
    let now = scan::now_ms();
    let slot = match (req.photo, req.layout) {
        (Some(photo), None) => take(&conn, id, photo, now)?,
        (None, Some(from)) => take_layout(&conn, id, from, now)?,
        _ => return Err(bad("which photo?")),
    };
    view_of(&conn, id, &slot)
}

fn view_of(conn: &Connection, id: i64, slot: &str) -> ApiResult<Json<CopyView>> {
    views(conn, id)?
        .into_iter()
        .find(|v| v.slot == slot)
        .map(Json)
        .ok_or_else(not_found)
}

/// Take the photo's edit as it is in the library now.
async fn update_photo(
    State(st): State<Shared>,
    Path((id, slot)): Path<(i64, String)>,
) -> ApiResult<Json<CopyView>> {
    let c = copy_of(&st, id, &slot)?;
    let conn = st.db();
    let edit = db::edit(&conn, c.photo()?)?;
    let now = scan::now_ms().max(c.at.unwrap_or(0) + 1);
    conn.execute(
        "UPDATE layout_photos SET setlist = ?3, state = ?4, updated_at = ?5, library_at = ?6
         WHERE layout_id = ?1 AND slot = ?2",
        params![
            id,
            slot,
            edit.as_ref().map(|e| &e.setlist),
            edit.as_ref().and_then(|e| e.state.as_ref()),
            now,
            edit.as_ref().map(|e| e.updated_at),
        ],
    )?;
    view_of(&conn, id, &slot)
}

// ---------------------------------------------------------------------------
// The copy's edit, as a photo's own is read and saved

async fn get_copy(
    State(st): State<Shared>,
    Path((id, slot)): Path<(i64, String)>,
) -> ApiResult<Json<EditBody>> {
    let c = copy_of(&st, id, &slot)?;
    let photo = c.photo()?;
    let mut recipe = match &c.setlist {
        Some(s) => Some(crate::edit::dto_of(s)?),
        None => project_steps(&st, photo)?,
    };
    // As it is drawn on the page (`recipe_of`).
    if let Some(r) = &mut recipe {
        r.paper = None;
    }
    let mut state: Option<serde_json::Value> = c.state.and_then(|t| serde_json::from_str(&t).ok());
    if let Some(s) = state.as_mut().and_then(|s| s.as_object_mut()) {
        s.remove("paper");
    }
    Ok(Json(EditBody {
        developing: developing(&st, photo, recipe.is_some()),
        recipe,
        state,
        updated_at: c.at,
    }))
}

fn set_copy(
    st: &AppState,
    id: i64,
    c: &Copy,
    base: Option<i64>,
    new: Option<(&str, Option<&str>)>,
) -> ApiResult<Option<i64>> {
    let old = c.setlist.as_deref().map(|s| (s, c.state.as_deref()));
    if old == new {
        return Ok(c.at);
    }
    let now = scan::now_ms().max(c.at.unwrap_or(0) + 1);
    let n = st.db().execute(
        "UPDATE layout_photos SET setlist = ?3, state = ?4, updated_at = ?5
         WHERE layout_id = ?1 AND slot = ?2 AND updated_at IS ?6",
        params![
            id,
            c.slot,
            new.map(|n| n.0),
            new.and_then(|n| n.1),
            now,
            base
        ],
    )?;
    if n == 0 {
        return edit_set(db::SetEdit::Changed);
    }
    Ok(Some(now))
}

async fn put_copy(
    State(st): State<Shared>,
    Path((id, slot)): Path<(i64, String)>,
    Json(body): Json<SaveEdit>,
) -> ApiResult<Json<EditBody>> {
    let c = copy_of(&st, id, &slot)?;
    let photo = c.photo()?;
    let recipe = recipe_for(&st, photo, &body.recipe)?;
    let setlist = crate::edit::steps::write(&recipe);
    let state = body
        .state
        .as_ref()
        .filter(|v| !v.is_null())
        .map(|v| v.to_string());
    if state.as_ref().is_some_and(|t| t.len() > MAX_STATE) {
        return Err(bad("the edit is too long"));
    }
    let at = set_copy(&st, id, &c, body.base, Some((&setlist, state.as_deref())))?;
    Ok(Json(EditBody {
        recipe: Some(body.recipe),
        state: body.state,
        updated_at: at,
        developing: developing(&st, photo, true),
    }))
}

async fn delete_copy(
    State(st): State<Shared>,
    Path((id, slot)): Path<(i64, String)>,
    Query(q): Query<EditBase>,
) -> ApiResult<StatusCode> {
    let c = copy_of(&st, id, &slot)?;
    set_copy(&st, id, &c, q.base, None)?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------------------------------------------------------------------
// Pictures

/// The recipe a copy renders with; None for a photo as it is. The canvas an
/// edit lies on stays behind: here the photo lies on the page.
fn recipe_of(st: &AppState, c: &Copy) -> ApiResult<Option<glitchrx_core::Recipe>> {
    let photo = c.photo()?;
    let dto = match &c.setlist {
        Some(s) => crate::edit::dto_of(s)?,
        None => match project_steps(st, photo)? {
            Some(dto) => dto,
            None => return Ok(None),
        },
    };
    let mut recipe = recipe_for(st, photo, &dto)?;
    recipe.paper = None;
    Ok(Some(recipe))
}

/// Colors as sRGB's, so photos with different profiles can share a page.
fn in_srgb(mut img: image::RgbImage, icc: Option<&[u8]>) -> anyhow::Result<image::RgbImage> {
    let Some(icc) = icc else { return Ok(img) };
    let say = |e: &dyn std::fmt::Display| anyhow::anyhow!("the photo's color profile: {e}");
    let from = moxcms::ColorProfile::new_from_slice(icc).map_err(|e| say(&e))?;
    let t = from
        .create_transform_8bit(
            moxcms::Layout::Rgb,
            &moxcms::ColorProfile::new_srgb(),
            moxcms::Layout::Rgb,
            moxcms::TransformOptions::default(),
        )
        .map_err(|e| say(&e))?;
    let input = img.as_raw().clone();
    t.transform(&input, &mut img).map_err(|e| say(&e))?;
    Ok(img)
}

/// A copy's picture, `long` pixels on its longer side or as large as the
/// preview is, as a JPEG in sRGB.
fn preview_of(st: &AppState, c: &Copy, long: u32) -> anyhow::Result<Arc<Vec<u8>>> {
    let say = |e: ApiError| anyhow::anyhow!(e.1);
    let Some(photo) = c.photo else {
        let from = c.layout.context("the layout is gone")?;
        return small_of(st, from, long);
    };
    let (path, _, _) = photo_file(st, photo).map_err(say)?;
    let m = std::fs::metadata(&path)?;
    let edit = crate::edit::hash(c.setlist.as_deref().unwrap_or(""));
    let key = format!("{photo}|{}|{:?}|{edit}|{long}", m.len(), m.modified().ok());
    if let Some(p) = st.layout_pictures.hold().get(&key) {
        return Ok(p);
    }
    let (img, icc) = match recipe_of(st, c).map_err(say)? {
        None => preview_base(st, photo)?,
        Some(r) => {
            let (pic, icc) = edit_preview(st, photo, Some(&r))?;
            let done = crate::edit::run_picture(&r, &pic, photo_long_edge(st, photo))?;
            (crate::edit::to_rgb8(done)?, icc)
        }
    };
    let img = in_srgb(fit_within(img, long, long), icc.as_deref())?;
    let jpeg = Arc::new(media::encode(&img, None, Tier::Preview)?);
    st.layout_pictures.hold().put(key, jpeg.clone());
    Ok(jpeg)
}

/// A layout's own page as a picture, `long` pixels on its longer side.
fn small_of(st: &AppState, id: i64, long: u32) -> anyhow::Result<Arc<Vec<u8>>> {
    let (page, copies, stamp) = {
        let conn = st.db();
        let page = page_of(&conn, id).map_err(|e| anyhow::anyhow!(e.1))?.1;
        (page, copies(&conn, id)?, stamp_of(&conn, id)?)
    };
    let key = format!("layout {id}|{stamp}|{long}");
    if let Some(p) = st.layout_pictures.hold().get(&key) {
        return Ok(p);
    }
    let page = Page::read(&page)?;
    let img = layout::small(&page, f64::from(long), &mut |slot, _| {
        // One that is gone leaves its place, in gray.
        Ok(copies
            .iter()
            .find(|c| c.slot == slot)
            .and_then(|c| preview_of(st, c, long.min(1600)).ok())
            .and_then(|j| turbojpeg::decompress_image::<image::Rgb<u8>>(&j).ok()))
    })?;
    let jpeg = Arc::new(media::encode(&img, None, Tier::Preview)?);
    st.layout_pictures.hold().put(key, jpeg.clone());
    Ok(jpeg)
}

/// How large a copy's finished picture is at full size.
fn full_size_of(st: &AppState, c: &Copy) -> anyhow::Result<(u32, u32)> {
    let say = |e: ApiError| anyhow::anyhow!(e.1);
    let Some(photo) = c.photo else {
        let from = c.layout.context("the layout is gone")?;
        let page = Page::read(&page_of(&st.db(), from).map_err(say)?.1)?;
        let px = |inches: f64| (inches * page.dpi).round().max(1.0) as u32;
        return Ok((px(page.w), px(page.h)));
    };
    let of = |w: usize, h: usize| {
        let (long, stored) = (photo_long_edge(st, photo), stored_size(st, photo));
        full_size((w as u32, h as u32), long, stored)
    };
    Ok(match recipe_of(st, c).map_err(say)? {
        None => {
            let img = preview_base(st, photo)?.0;
            of(img.width() as usize, img.height() as usize)
        }
        Some(r) => {
            let (pic, _) = edit_preview(st, photo, Some(&r))?;
            let (w, h) = pic.pic.size();
            let (w, h) = of(w, h);
            let (w, h) = r.output_size(w as usize, h as usize);
            (w as u32, h as u32)
        }
    })
}

#[derive(Serialize)]
struct FullSize {
    w: u32,
    h: u32,
}

async fn size_of(
    State(st): State<Shared>,
    Path((id, slot)): Path<(i64, String)>,
) -> ApiResult<Response> {
    let c = copy_of(&st, id, &slot)?;
    size_answer(st, c).await
}

/// A photo as it would be on a new layout: with its edit as it is now.
fn as_it_is(st: &AppState, id: i64) -> ApiResult<Copy> {
    let edit = db::edit(&st.db(), id)?;
    Ok(Copy {
        slot: String::new(),
        photo: Some(id),
        layout: None,
        setlist: edit.map(|e| e.setlist),
        state: None,
        at: None,
    })
}

/// A photo with its edit, at full size, in sRGB.
pub(super) fn photo_in_full(st: &AppState, id: i64) -> anyhow::Result<image::RgbImage> {
    full_of(st, &as_it_is(st, id).map_err(|e| anyhow::anyhow!(e.1))?)
}

async fn size_of_photo(State(st): State<Shared>, Path(id): Path<i64>) -> ApiResult<Response> {
    let c = as_it_is(&st, id)?;
    size_answer(st, c).await
}

async fn size_answer(st: Shared, c: Copy) -> ApiResult<Response> {
    let _permit = st.renders.acquire().await.expect("semaphore never closes");
    let st2 = st.clone();
    let (w, h) = tokio::task::spawn_blocking(move || full_size_of(&st2, &c))
        .await
        .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map_err(|e| ApiError(StatusCode::NOT_FOUND, format!("{e:#}")))?;
    Ok(Json(FullSize { w, h }).into_response())
}

/// A copy at full size, in sRGB.
fn full_of(st: &AppState, c: &Copy) -> anyhow::Result<image::RgbImage> {
    let say = |e: ApiError| anyhow::anyhow!(e.1);
    let Some(photo) = c.photo else {
        let from = c.layout.context("the layout is gone")?;
        return Ok(drawn(st, from, None, true).map_err(say)?.2);
    };
    let (path, kind, _) = photo_file(st, photo).map_err(say)?;
    let recipe = recipe_of(st, c).map_err(say)?;
    let (pic, icc) = match &recipe {
        None => media::decode_picture(&path, &kind)?,
        Some(r) => edit_full(st, photo, &path, &kind, Some(r))?,
    };
    let pic = match &recipe {
        None => pic,
        Some(r) => crate::edit::render_picture(r, &pic, None, 1.0)?,
    };
    in_srgb(crate::edit::to_rgb8(pic)?, icc.as_deref())
}

#[derive(Deserialize)]
struct PictureQuery {
    #[serde(default)]
    long: Option<u32>,
}

const FOREVER: &str = "private, max-age=31536000, immutable";

async fn picture(
    State(st): State<Shared>,
    Path((id, slot)): Path<(i64, String)>,
    Query(q): Query<PictureQuery>,
) -> ApiResult<Response> {
    let c = copy_of(&st, id, &slot)?;
    let long = q.long.unwrap_or(1600).clamp(64, Tier::Preview.long_edge());
    let _permit = st.renders.acquire().await.expect("semaphore never closes");
    let st2 = st.clone();
    let jpeg = tokio::task::spawn_blocking(move || preview_of(&st2, &c, long))
        .await
        .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map_err(|e| ApiError(StatusCode::NOT_FOUND, format!("{e:#}")))?;
    Ok((
        [
            (header::CONTENT_TYPE, "image/jpeg"),
            // Its address has the edit's stamp in it.
            (header::CACHE_CONTROL, FOREVER),
        ],
        jpeg.to_vec(),
    )
        .into_response())
}

/// The whole page, small, for the shelf.
async fn thumb_of_page(State(st): State<Shared>, Path(id): Path<i64>) -> ApiResult<Response> {
    let _permit = st.renders.acquire().await.expect("semaphore never closes");
    let st2 = st.clone();
    page_of(&st.db(), id)?;
    let jpeg = tokio::task::spawn_blocking(move || small_of(&st2, id, 512))
        .await
        .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map_err(|e| bad(format!("{e:#}")))?;
    Ok((
        [
            (header::CONTENT_TYPE, "image/jpeg"),
            (header::CACHE_CONTROL, FOREVER),
        ],
        jpeg.to_vec(),
    )
        .into_response())
}

// ---------------------------------------------------------------------------
// Export

#[derive(Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
enum As {
    Pdf,
    Jpeg,
    Png,
    Tiff,
}

#[derive(Deserialize)]
struct Export {
    #[serde(rename = "as")]
    format: As,
    /// The PDF's pages, in order: this layout, and others. None: this one alone.
    #[serde(default)]
    pages: Vec<i64>,
    /// A JPEG beside the PDF, which the grid can show.
    #[serde(default)]
    beside: bool,
    /// At another size: how it is said in the files' names ("5x7"), and the pages
    /// laid out anew for it, by layout. Nothing of it is kept.
    #[serde(default)]
    size: Option<Sized>,
}

#[derive(Deserialize)]
struct Sized {
    name: String,
    pages: std::collections::HashMap<i64, serde_json::Value>,
}

#[derive(Serialize)]
struct Exported {
    /// The files, as the page shows them.
    files: Vec<String>,
}

/// A page drawn in full, `as_` it is saved when that is none. A photo that is not
/// there is named, and nothing made. `inside` another layout it has no bleed: that
/// is for the sheet that is printed.
fn drawn(
    st: &AppState,
    id: i64,
    as_: Option<&str>,
    inside: bool,
) -> ApiResult<(String, Page, image::RgbImage)> {
    drawn_by(st, id, as_, inside, layout::full)
}

/// A layout as a page of a PDF.
pub(super) fn leaf(st: &AppState, id: i64, as_: Option<&str>) -> ApiResult<crate::pdf::Leaf> {
    let (_, page, img) = drawn(st, id, as_, false)?;
    let px = img.dimensions();
    Ok(layout::leaf(&page, jpeg_of(img, page.dpi)?, px))
}

/// The same by either way of drawing it: `layout::full`, or `full_clear`.
fn drawn_by<T>(
    st: &AppState,
    id: i64,
    as_: Option<&str>,
    inside: bool,
    draw: impl FnOnce(&Page, &mut layout::Photos<'_>) -> anyhow::Result<T>,
) -> ApiResult<(String, Page, T)> {
    let (name, page, copies, views) = {
        let conn = st.db();
        let (name, page, _) = page_of(&conn, id)?;
        (name, page, copies(&conn, id)?, views(&conn, id)?)
    };
    let mut page = Page::read(as_.unwrap_or(&page)).map_err(|e| bad(format!("{e:#}")))?;
    page.bleed &= !inside;
    let used: Vec<&str> = page.slots().collect();
    let gone: Vec<&str> = views
        .iter()
        .filter(|v| v.missing && used.contains(&v.slot.as_str()))
        .map(|v| v.name.as_str())
        .collect();
    if !gone.is_empty() {
        return Err(bad(format!("{name} needs {}, not found", gone.join(", "))));
    }
    let img = draw(&page, &mut |slot, _| {
        let c = copies
            .iter()
            .find(|c| c.slot == slot)
            .ok_or_else(|| anyhow::anyhow!("a photo of this layout is not recorded"))?;
        full_of(st, c).map(Some)
    })
    .map_err(|e| bad(format!("{e:#}")))?;
    Ok((name, page, img))
}

/// Write one of a layout's files: over the one it wrote before, if that is
/// unchanged since, so its stars stay with it; else under a free name.
fn write_file(
    st: &AppState,
    layout: i64,
    dir: &std::path::Path,
    name: &str,
    bytes: &[u8],
) -> ApiResult<PathBuf> {
    use crate::edit::save;
    let wanted = dir.join(name);
    let fail = |e: std::io::Error| bad(format!("{}: {e}", wanted.display()));
    let known: Option<(i64, i64, i64)> = st
        .db()
        .query_row(
            "SELECT layout_id, size, mtime_ns FROM layout_files WHERE path = ?1",
            [wanted.to_string_lossy()],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;
    let ours = known.is_some_and(|(l, size, at)| {
        l == layout && save::stamp(&wanted).is_ok_and(|s| s == (size, at))
    });
    let path = if ours {
        save::replace(&wanted, bytes).map_err(fail)?;
        wanted.clone()
    } else {
        let free = save::free_name(dir, name, false);
        save::write_new(&free, bytes).map_err(fail)?;
        free
    };
    let (size, at) = save::stamp(&path).map_err(fail)?;
    st.db().execute(
        "INSERT OR REPLACE INTO layout_files (path, layout_id, size, mtime_ns, saved_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![path.to_string_lossy(), layout, size, at, now_secs()],
    )?;
    Ok(path)
}

/// A finished picture in sRGB as a file, which says how large it prints.
fn encoded(img: image::RgbImage, dpi: f64, f: glitchrx_core::codec::Format) -> ApiResult<Vec<u8>> {
    let (w, h) = (img.width() as usize, img.height() as usize);
    let r = glitchrx_core::raster::Raster::new(w, h, img.into_raw());
    let bytes = glitchrx_core::codec::encode(&r, f, None).map_err(anyhow::Error::from)?;
    Ok(glitchrx_core::dpi::set(bytes, f, dpi))
}

pub(super) fn jpeg_of(img: image::RgbImage, dpi: f64) -> ApiResult<Vec<u8>> {
    encoded(img, dpi, glitchrx_core::codec::Format::Jpeg)
}

async fn export(
    State(st): State<Shared>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(req): Json<Export>,
) -> ApiResult<Json<Exported>> {
    use glitchrx_core::codec::Format;
    if req.pages.len() > 51 {
        return Err(bad("a PDF of up to 51 pages"));
    }
    if !req.pages.is_empty() && !req.pages.contains(&id) {
        return Err(bad("a layout's PDF has its own page"));
    }
    let mut resized = std::collections::HashMap::new();
    let mut ending = String::new();
    if let Some(size) = &req.size {
        if std::iter::once(&id)
            .chain(&req.pages)
            .any(|p| !size.pages.contains_key(p))
        {
            return Err(bad("a size is for every page"));
        }
        for (id, page) in &size.pages {
            resized.insert(*id, checked(page)?);
        }
        ending = format!(" {}", size.name.trim());
    }
    let dir = save_folder(&st, &headers, None)?.join("layouts");
    let st2 = st.clone();
    let _permit = st.renders.acquire().await.expect("semaphore never closes");
    let files = tokio::task::spawn_blocking(move || -> ApiResult<Vec<PathBuf>> {
        let as_ = |id: i64| resized.get(&id).map(String::as_str);
        let stem = |name: &str| crate::edit::save::sanitize_name(&format!("{name}{ending}"));
        // A page with no fill, as a file that can be clear.
        let clear = matches!(req.format, As::Png | As::Tiff) && {
            let (_, page, _) = page_of(&st2.db(), id)?;
            Page::read(&page).is_ok_and(|p| p.fill.is_none())
        };
        // Everything is drawn before anything is written.
        let mut out: Vec<(String, Vec<u8>)> = Vec::new();
        if clear {
            let (name, page, img) = drawn_by(&st2, id, as_(id), false, layout::full_clear)?;
            let (end, f, bytes) = match req.format {
                As::Tiff => ("tif", Format::Tiff, layout::tiff(&img)?),
                _ => ("png", Format::Png, layout::png(&img)?),
            };
            let stem = stem(&name);
            out.push((
                format!("{stem}.{end}"),
                glitchrx_core::dpi::set(bytes, f, page.dpi),
            ));
        } else if req.format == As::Pdf {
            let (name, _, _) = page_of(&st2.db(), id)?;
            let stem = stem(&name);
            let pages = if req.pages.is_empty() {
                vec![id]
            } else {
                req.pages
            };
            let leaves = pages
                .iter()
                .map(|p| leaf(&st2, *p, as_(*p)))
                .collect::<ApiResult<Vec<_>>>()?;
            out.push((format!("{stem}.pdf"), crate::pdf::book(&leaves)));
            if req.beside {
                let own = pages.iter().zip(leaves).find(|(p, _)| **p == id);
                out.extend(own.map(|(_, l)| (format!("{stem}.jpg"), l.jpeg)));
            }
        } else {
            let (name, page, img) = drawn(&st2, id, as_(id), false)?;
            let stem = stem(&name);
            let (end, f) = match req.format {
                As::Png => ("png", Format::Png),
                As::Tiff => ("tif", Format::Tiff),
                _ => ("jpg", Format::Jpeg),
            };
            out.push((format!("{stem}.{end}"), encoded(img, page.dpi, f)?));
        }
        std::fs::create_dir_all(&dir).map_err(|e| bad(format!("{}: {e}", dir.display())))?;
        out.iter()
            .map(|(name, bytes)| write_file(&st2, id, &dir, name, bytes))
            .collect()
    })
    .await
    .map_err(|e| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))??;
    // Inside the library, they are in the grid at once.
    if let Some(rel) = files[0]
        .parent()
        .and_then(|d| d.strip_prefix(&st.library).ok())
    {
        request_changes(&st, vec![rel.to_string_lossy().into_owned()]);
    }
    Ok(Json(Exported {
        files: files.iter().map(|p| shown_path(&st, p)).collect(),
    }))
}
