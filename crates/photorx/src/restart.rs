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

use std::os::unix::process::CommandExt;
use std::process::Command;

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
    cmd.exec()
}
