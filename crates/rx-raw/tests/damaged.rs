//! Damaged files, found by fuzzing (`fuzz/`): each must be refused, or read
//! as far as it goes, without taking the program down.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

/// The system's allocator, noting the largest single request: a machine
/// with room to spare may grant 32 GB, which would hide the asking.
struct Noting;
static LARGEST: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call goes to the system's allocator as it came.
unsafe impl GlobalAlloc for Noting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        LARGEST.fetch_max(l.size(), Ordering::Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        LARGEST.fetch_max(l.size(), Ordering::Relaxed);
        unsafe { System.alloc_zeroed(l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, size: usize) -> *mut u8 {
        LARGEST.fetch_max(size, Ordering::Relaxed);
        unsafe { System.realloc(p, l, size) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}

#[global_allocator]
static ALLOCATOR: Noting = Noting;

/// A little-endian TIFF: its first IFD at 8, with these 12-byte entries
/// (tag, type, count, value or offset) and the offset of the next IFD.
fn tiff(entries: &[(u16, u16, u32, u32)], next: u32) -> Vec<u8> {
    let mut b = b"II*\0\x08\0\0\0".to_vec();
    b.extend((entries.len() as u16).to_le_bytes());
    for (tag, kind, count, value) in entries {
        b.extend(tag.to_le_bytes());
        b.extend(kind.to_le_bytes());
        b.extend(count.to_le_bytes());
        b.extend(value.to_le_bytes());
    }
    b.extend(next.to_le_bytes());
    b
}

fn refused(bytes: &[u8]) {
    assert!(rx_raw::preview(bytes).is_err());
    assert!(rx_raw::probe(bytes).is_err());
    assert!(rx_raw::develop(bytes, &rx_raw::Develop::default()).is_err());
    let largest = LARGEST.load(Ordering::Relaxed);
    assert!(largest < 64 << 20, "asked for {largest} bytes at once");
}

/// 0x0100 as four billion doubles, 32 GB: rawler 0.8.0 asked for the memory
/// before looking whether the file is that long, and a refusal of memory
/// ends the program, past any panic guard (vendor/rawler/PHOTORX.md).
#[test]
fn a_header_claiming_32_gigabytes_is_refused() {
    refused(&tiff(&[(0x0100, 12, u32::MAX, 8)], 0));
}

/// The next IFD is this one again: rawler 0.8.0 read it until memory ran out.
#[test]
fn a_header_pointing_at_itself_ends() {
    refused(&tiff(&[(0x0100, 3, 1, 1)], 8));
}
