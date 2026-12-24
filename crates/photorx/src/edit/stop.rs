//! A render nobody waits for any more stops.
//!
//! The page drops a request it has no use for: a zoom tile the view has
//! left, or one from before a change. The handler's future is then dropped,
//! and its [`Waiter`] with it, which the render sees between its steps (and
//! inside the engine's own), so the next picture does not queue behind it.
//!
//! The render runs on one thread of its own (`spawn_blocking`), deep under
//! the handler, so what it should watch is kept beside that thread rather
//! than passed through every call. Steps that share their work out to other
//! threads get a [`Stop`] of their own, from [`now`].

use std::cell::RefCell;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Held by a handler while it waits for its render: dropped, the render
/// stops.
pub struct Waiter(Arc<AtomicBool>);

impl Waiter {
    pub fn new() -> Self {
        Waiter(Arc::new(AtomicBool::new(false)))
    }

    /// What the render watches: give it to [`Stop::during`].
    pub fn stop(&self) -> Stop {
        Stop(Some(self.0.clone()))
    }
}

impl Drop for Waiter {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

/// Whether to stop; one that watches nothing never does.
#[derive(Clone, Default)]
pub struct Stop(Option<Arc<AtomicBool>>);

thread_local! {
    static NOW: RefCell<Stop> = const { RefCell::new(Stop(None)) };
}

/// What the render on this thread watches.
pub fn now() -> Stop {
    NOW.with_borrow(Stop::clone)
}

impl Stop {
    pub fn asked(&self) -> bool {
        self.0.as_ref().is_some_and(|s| s.load(Ordering::Relaxed))
    }

    /// Run `f` with renders on this thread watching this.
    pub fn during<T>(self, f: impl FnOnce() -> T) -> T {
        /// Puts back what was watched before, also after a panic: the
        /// thread goes back to the pool.
        struct Before(Stop);
        impl Drop for Before {
            fn drop(&mut self) {
                NOW.set(std::mem::take(&mut self.0));
            }
        }
        let _before = Before(NOW.replace(self));
        f()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dropped_request_stops_its_render_and_no_other() {
        assert!(!now().asked());
        let waiter = Waiter::new();
        waiter.stop().during(|| {
            assert!(!now().asked());
            drop(waiter);
            assert!(now().asked());
        });
        assert!(!now().asked(), "the next render on this thread");
    }
}
