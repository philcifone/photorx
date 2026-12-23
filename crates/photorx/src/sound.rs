//! Staying up after a panic: one file that breaks a reader must not take
//! the server's background work, or every later request, down with it.
//!
//! Three small tools:
//!
//! - [`Hold`]: take a lock even if a thread panicked while holding it. The
//!   standard library "poisons" such a lock, and every `unwrap` after that
//!   panics too, for as long as the server runs. What these locks guard
//!   stays sound: SQLite rolls a half-done transaction back as it is
//!   dropped, and the rest are caches and lists changed in one step.
//! - [`survive`]: run something that reads a file from anywhere, and turn a
//!   panic into a line in the log and `None`.
//! - [`Finally`]: do something on the way out, panic or not, so a "running"
//!   flag never stays set for a thread that is gone.
//!
//! These need panics to unwind: never set `panic = "abort"` in a profile.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Mutex, MutexGuard, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

/// Take a lock, poisoned or not.
pub trait Hold<T: ?Sized> {
    fn hold(&self) -> MutexGuard<'_, T>;
}

impl<T: ?Sized> Hold<T> for Mutex<T> {
    fn hold(&self) -> MutexGuard<'_, T> {
        self.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The same for a lock with many readers.
pub trait HoldRw<T: ?Sized> {
    fn hold_read(&self) -> RwLockReadGuard<'_, T>;
    fn hold_write(&self) -> RwLockWriteGuard<'_, T>;
}

impl<T: ?Sized> HoldRw<T> for RwLock<T> {
    fn hold_read(&self) -> RwLockReadGuard<'_, T> {
        self.read().unwrap_or_else(PoisonError::into_inner)
    }
    fn hold_write(&self) -> RwLockWriteGuard<'_, T> {
        self.write().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Run `f`; if it panics, log `what` it was doing and give `None`.
pub fn survive<R>(what: &str, f: impl FnOnce() -> R) -> Option<R> {
    // AssertUnwindSafe: callers pass work whose half-done state is thrown
    // away with it (a file being read, a transaction rolled back).
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(r) => Some(r),
        Err(p) => {
            eprintln!("photorx: {what}: panicked: {}", reason(&*p));
            None
        }
    }
}

/// What a panic said.
pub fn reason(p: &(dyn std::any::Any + Send)) -> &str {
    p.downcast_ref::<&str>()
        .copied()
        .or_else(|| p.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("no message")
}

/// Runs its function when dropped, so on every way out of a scope.
pub struct Finally<F: FnMut()>(pub F);

impl<F: FnMut()> Drop for Finally<F> {
    fn drop(&mut self) {
        (self.0)()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_poisoned_database_lock_still_answers_and_the_half_done_write_is_gone() {
        let db = Mutex::new(crate::db::open_in_memory().unwrap());
        let put = "INSERT INTO settings (key, value) VALUES (?1, '1')";
        db.hold().execute(put, ["kept"]).unwrap();
        let broke = survive("a test", || {
            let mut c = db.hold();
            let tx = c.transaction().unwrap();
            tx.execute(put, ["half done"]).unwrap();
            panic!("mid-write");
        });
        assert!(broke.is_none());
        assert!(db.is_poisoned());
        let c = db.hold();
        let n: i64 = c
            .query_row("SELECT count(*) FROM settings", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 1);
        c.execute(put, ["after"]).unwrap();
    }

    #[test]
    fn a_flag_is_reset_on_the_way_out_of_a_panic() {
        let running = std::sync::atomic::AtomicBool::new(true);
        let off = || running.store(false, std::sync::atomic::Ordering::SeqCst);
        survive("a test", || {
            let _done = Finally(off);
            panic!("{}", String::from("gone"));
        });
        assert!(!running.load(std::sync::atomic::Ordering::SeqCst));
    }
}
