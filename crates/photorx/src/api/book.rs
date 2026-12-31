//! A PDF of photos and layouts, one to a page, in the order asked for (SPEC 9). A
//! layout's own export makes its pages here too, so there is one way to a page.
//!
//! Many raws take minutes, longer than a phone waits for an answer: a book is asked
//! for, then asked after, and its download link comes with the last answer.

use std::sync::atomic::AtomicUsize;

use super::*;
use crate::pdf::{Leaf, Paper};

/// The most pages, and the most they may come to: all of it is held in memory.
const MOST_PAGES: usize = 200;
const MOST_BYTES: usize = 600 << 20;

/// What a page shows. A new kind of thing with pages is one more here.
#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub(super) enum Of {
    /// By its id, with its edit.
    Photo(i64),
    /// At its own size, whatever the paper.
    Layout(i64),
}

/// One page, drawn in full.
pub(super) fn leaf(st: &AppState, of: Of, paper: &Paper) -> ApiResult<Leaf> {
    match of {
        Of::Layout(id) => {
            let (_, page, img) = layouts::drawn(st, id, false)?;
            let px = img.dimensions();
            Ok(crate::layout::leaf(
                &page,
                layouts::jpeg_of(img, page.dpi)?,
                px,
            ))
        }
        Of::Photo(id) => {
            let name: Option<String> = st
                .db()
                .query_row("SELECT name FROM photos WHERE id = ?1", [id], |r| r.get(0))
                .optional()?;
            let name = name.ok_or_else(|| bad("one of these photos is no longer here"))?;
            let img = layouts::photo_in_full(st, id).map_err(|e| bad(format!("{name}: {e:#}")))?;
            let (page, at, k) = paper.place(img.width(), img.height());
            let less = |v: u32| ((f64::from(v) * k).round() as u32).max(1);
            let img = if k < 1.0 {
                media::shrink_exact(&img, less(img.width()), less(img.height()))
            } else {
                img
            };
            Ok(Leaf {
                px: img.dimensions(),
                jpeg: layouts::jpeg_of(img, 300.0)?,
                page,
                at,
                cut: None,
            })
        }
    }
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/book", post(start))
        .route("/api/book/{id}", get(ask).delete(stop))
}

/// Books being made, and the last few made, the newest last.
#[derive(Default)]
pub struct Books(Mutex<Vec<(String, Arc<Book>)>>);

struct Book {
    pages: usize,
    done: AtomicUsize,
    stop: AtomicBool,
    end: Mutex<Option<Result<Link, String>>>,
}

impl Books {
    const KEPT: usize = 4;

    fn add(&self, id: String, book: Arc<Book>) {
        let mut all = self.0.hold();
        all.push((id, book));
        // Nobody asks after the oldest any more.
        while all.len() > Self::KEPT {
            all.remove(0).1.stop.store(true, Ordering::Relaxed);
        }
    }
    fn get(&self, id: &str) -> ApiResult<Arc<Book>> {
        let all = self.0.hold();
        all.iter()
            .find(|(i, _)| i == id)
            .map(|(_, b)| b.clone())
            .ok_or_else(|| ApiError(StatusCode::NOT_FOUND, "no such PDF; export again".into()))
    }
}

#[derive(Deserialize)]
struct Start {
    pages: Vec<Of>,
    /// `photo` (a page as large as the photo), `letter` or `a4`.
    paper: String,
    /// Lying down or standing; as each photo is when not given.
    landscape: Option<bool>,
    /// The file name to download as, ending in `.pdf`.
    name: String,
}

/// How far one is.
#[derive(Serialize)]
struct Far {
    id: String,
    pages: usize,
    done: usize,
    /// When it is done.
    link: Option<Link>,
    error: Option<String>,
}

fn far(id: String, b: &Book) -> Json<Far> {
    let end = b.end.hold().clone();
    let (link, error) = match end {
        Some(Ok(l)) => (Some(l), None),
        Some(Err(e)) => (None, Some(e)),
        None => (None, None),
    };
    Json(Far {
        id,
        pages: b.pages,
        done: b.done.load(Ordering::Relaxed),
        link,
        error,
    })
}

async fn start(State(st): State<Shared>, Json(req): Json<Start>) -> ApiResult<Json<Far>> {
    if req.pages.is_empty() {
        return Err(bad("no pages for a PDF"));
    }
    if req.pages.len() > MOST_PAGES {
        return Err(bad(format!("a PDF takes up to {MOST_PAGES} pages")));
    }
    let size = match req.paper.as_str() {
        "photo" => None,
        "letter" => Some(crate::sheet::Paper::Letter.size()),
        "a4" => Some(crate::sheet::Paper::A4.size()),
        _ => return Err(bad("the paper is photo, letter or a4")),
    };
    let name = pdf_name(&req.name)?;
    let paper = Paper {
        size,
        landscape: req.landscape,
    };
    let id = crate::random_hex(16)?;
    let book = Arc::new(Book {
        pages: req.pages.len(),
        done: AtomicUsize::new(0),
        stop: AtomicBool::new(false),
        end: Mutex::new(None),
    });
    st.books.add(id.clone(), book.clone());
    let b = book.clone();
    tokio::spawn(async move {
        let made = make(&st, req.pages, paper, &b).await;
        let end = made.map(|bytes| link_to(&st, name, "application/pdf".into(), bytes));
        *b.end.hold() = Some(end.map_err(|e| e.1));
    });
    Ok(far(id, &book))
}

async fn make(st: &Shared, pages: Vec<Of>, paper: Paper, b: &Book) -> ApiResult<Vec<u8>> {
    let died =
        |e: tokio::task::JoinError| ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string());
    let mut leaves: Vec<Leaf> = Vec::with_capacity(pages.len());
    for of in pages {
        // Its turn page by page, so the grid's thumbnails get theirs.
        let _permit = st.renders.acquire().await.expect("semaphore never closes");
        if b.stop.load(Ordering::Relaxed) {
            return Err(bad("stopped"));
        }
        let st = st.clone();
        let one = tokio::task::spawn_blocking(move || leaf(&st, of, &paper));
        leaves.push(one.await.map_err(died)??);
        b.done.fetch_add(1, Ordering::Relaxed);
        if leaves.iter().map(|l| l.jpeg.len()).sum::<usize>() > MOST_BYTES {
            return Err(bad(format!(
                "over {} MB by page {}: take fewer pages, or put photos on Letter or A4, where they are smaller",
                MOST_BYTES >> 20,
                leaves.len()
            )));
        }
    }
    tokio::task::spawn_blocking(move || crate::pdf::book(&leaves))
        .await
        .map_err(died)
}

async fn ask(State(st): State<Shared>, Path(id): Path<String>) -> ApiResult<Json<Far>> {
    let book = st.books.get(&id)?;
    Ok(far(id, &book))
}

/// Make no more of it. The page in hand is finished first.
async fn stop(State(st): State<Shared>, Path(id): Path<String>) -> ApiResult<StatusCode> {
    st.books.get(&id)?.stop.store(true, Ordering::Relaxed);
    Ok(StatusCode::NO_CONTENT)
}
