//! Restart in place, after the library is switched (D-41).
//!
//! Everything photoRx holds is built around one library: its database
//! connections, the scanner, the watcher's thousands of watches, the
//! folder index, the header pass. Rather than swap all of that under
//! running requests, photoRx starts again: `exec` replaces the running
//! program with a fresh copy of itself, with the same arguments, so it
//! keeps its process id (systemd sees no restart) and comes back on the
//! same port, reading the newly chosen library from `config.toml`.
//!
//! The interesting part is `/proc/self/exe`: it names the program that is
//! running, even when a rebuild has since replaced the file on disk (the
//! old file lives on until its last user goes). So a restart runs the same
//! build, never a half-written one.
//!
//! What is cut short is safe to cut: SQLite drops an unfinished
//! transaction (WAL keeps only committed ones), a scan resumes from the
//! start, and a half-made thumbnail is only in the cache, which is
//! disposable. Every file photoRx opens is closed on exec (Rust and SQLite
//! open them close-on-exec), the listening socket included.

//!
//! One thing does not carry over by itself: the desktop app asks Linux to
//! stop its server when the app dies (`PR_SET_PDEATHSIG`). That request
//! belongs to a thread, the one the app started, and the exec comes from a
//! tokio worker, which the kernel makes the new main thread; threads start
//! without it. So photoRx notes it at start ([`note_parent_death`]) and
//! sets it again on the thread that runs the exec. Before 0.15.0 a library
//! switch in the desktop app lost it, and the server outlived the app.

use std::os::unix::process::CommandExt;
use std::process::Command;
#[cfg(target_os = "linux")]
use std::sync::atomic::{AtomicI32, Ordering};

/// The signal asked for when the parent dies (0: none), as found at start.
/// Linux only, as is the whole idea (elsewhere, `watch_parent` in main.rs).
#[cfg(target_os = "linux")]
static PARENT_DEATH: AtomicI32 = AtomicI32::new(0);

/// Note the parent-death signal, from the main thread before any other
/// starts (only it has it). Linux only; elsewhere there is none.
pub fn note_parent_death() {
    #[cfg(target_os = "linux")]
    {
        let mut sig: libc::c_int = 0;
        // SAFETY: PR_GET_PDEATHSIG writes one int through the pointer.
        if unsafe { libc::prctl(libc::PR_GET_PDEATHSIG, &mut sig as *mut libc::c_int) } == 0 {
            PARENT_DEATH.store(sig, Ordering::Relaxed);
        }
    }
}

/// Ask for it again on this thread, the one about to exec.
fn keep_parent_death() {
    #[cfg(target_os = "linux")]
    {
        let sig = PARENT_DEATH.load(Ordering::Relaxed);
        if sig != 0 {
            // SAFETY: plain prctl call with an integer argument.
            unsafe { libc::prctl(libc::PR_SET_PDEATHSIG, sig as libc::c_ulong) };
        }
    }
}

/// Replace this process with a fresh photoRx, same arguments. The token
/// travels in the environment, so a generated one (`--token` alone) stays
/// the same and every signed-in browser stays signed in. Returns only if
/// exec failed.
pub fn exec_self(token: Option<&str>) -> std::io::Error {
    let mut args = std::env::args_os();
    let mut cmd = Command::new("/proc/self/exe");
    if let Some(name) = args.next() {
        cmd.arg0(name);
    }
    cmd.args(args);
    if let Some(t) = token {
        cmd.env(crate::TOKEN_ENV, t);
    }
    keep_parent_death();
    cmd.exec()
}
