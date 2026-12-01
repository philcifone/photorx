#!/usr/bin/env python3
"""Generate a big test library for photoRx: about 168,000 folders and
570,000 photos, shaped like a real one (Phil's photography dataset as the
first prod scan found it, 2026-12-01), for timing scans and the GUI at scale.

It costs little disk: every photo is a hard link to one of a few tiny real
images (a link is another name for the same file, so it takes no space of
its own). What does cost is the folders, about 4 KB each: roughly 1 GB at
full size. ext4 allows at most 65,000 links to one file, so the links are
spread over several copies of each image, kept beside the library in
DEST.seeds/ (outside it, so photoRx never scans them).

Standard library only. Usage:

    scripts/big-library.py [DEST] [--scale 0.1] [--force]

DEST defaults to target/big-library (git ignores target/). --scale shrinks
every count, for a quick run. --force replaces an existing DEST.
"""

import argparse
import base64
import os
import random
import shutil
import struct
import sys
import time
import zlib

# A 96x64 gray gradient, as a JPEG and a WebP (made with vips, metadata
# stripped). The PNG is drawn below.
JPEG = base64.b64decode("/9j/2wBDAA0JCgsKCA0LCgsODg0PEyAVExISEyccHhcgLikxMC4pLSwzOko+MzZGNywtQFdBRkxOUlNSMj5aYVpQYEpRUk//2wBDAQ4ODhMREyYVFSZPNS01T09PT09PT09PT09PT09PT09PT09PT09PT09PT09PT09PT09PT09PT09PT09PT09PT0//wAARCABAAGADASIAAhEBAxEB/8QAHwAAAQUBAQEBAQEAAAAAAAAAAAECAwQFBgcICQoL/8QAtRAAAgEDAwIEAwUFBAQAAAF9AQIDAAQRBRIhMUEGE1FhByJxFDKBkaEII0KxwRVS0fAkM2JyggkKFhcYGRolJicoKSo0NTY3ODk6Q0RFRkdISUpTVFVWV1hZWmNkZWZnaGlqc3R1dnd4eXqDhIWGh4iJipKTlJWWl5iZmqKjpKWmp6ipqrKztLW2t7i5usLDxMXGx8jJytLT1NXW19jZ2uHi4+Tl5ufo6erx8vP09fb3+Pn6/8QAHwEAAwEBAQEBAQEBAQAAAAAAAAECAwQFBgcICQoL/8QAtREAAgECBAQDBAcFBAQAAQJ3AAECAxEEBSExBhJBUQdhcRMiMoEIFEKRobHBCSMzUvAVYnLRChYkNOEl8RcYGRomJygpKjU2Nzg5OkNERUZHSElKU1RVVldYWVpjZGVmZ2hpanN0dXZ3eHl6goOEhYaHiImKkpOUlZaXmJmaoqOkpaanqKmqsrO0tba3uLm6wsPExcbHyMnK0tPU1dbX2Nna4uPk5ebn6Onq8vP09fb3+Pn6/9oADAMBAAIRAxEAPwDzCilxS4oASjFLilxQMbijFPxRtp2CwzFGKk20badh2GYo21Jto20WHyke2jbUu2l20+UOUjxS4pwWnBayTMkxmKXbTwtKFqkykyPbS7al20oWqRSIttLtqULTglMpEO2l21MEpwSqRSRBtpdlThKUJVJFpFULTgtSBacFriTPOUiILTgtShKcEq0zRMiC04JUoSnBKtM0TIQlOCVOEpwSrTNEyAJTglThKcI6tFogCUoSrAjpwjq0aIzwlOCVKEp4SvKUjxFMiCU4JUwSniOtFI1UiEJTglTiOniOtEzaMiAR04R1YEdPEdaJmqZXEdPEdWBHTxHWiZqmVhHTxHVkRU8RVomaxZ//2Q==")
WEBP = base64.b64decode("UklGRvwAAABXRUJQVlA4WAoAAAAQAAAAXwAAPwAAQUxQSCEAAAABuYzof0BN2wZMB3/meatGTADBJE21HaNCN/DUfN79PwEAVlA4ILQAAACwBgCdASpgAEAAPtFoqk81pq0iJWoCsBoJYwZ8LoBGs6hwd8zuv2BQsUUCieU7////8/Q7//1VVw/////6YAD+8RBdK5fNEd6aufli2qI/4TVMuVHYG/tjFh4ZlzWQbx7OMmoDH88tcnjv3wcdiIAdzm3Q0xAwTdXjYuUIac9XpEMgWqdheA5ahwdNLCKom5YBNIEnIdCDAYgxWy4Ee5rre3Tg4Q1fHNafFBKIVVGF3HeAAAA=")

# Links per seed file, under ext4's limit of 65,000.
LINKS_PER_SEED = 50_000

# The shape: top-level folder, folders in it, photos in it, how deep its
# folders nest, and the mix of formats. Counts from the prod scan;
# 'big-flat' is extra, one folder of 20,000 photos for the grid.
PROFILE = [
    # name, folders, photos, depth, {ext: share}
    ("iphone", 148_935, 250_166, 2, {"jpg": 0.7, "png": 0.2, "webp": 0.1}),
    ("PhotosLibrary", 368, 127_186, 1, {"jpg": 0.4, "webp": 0.6}),
    ("ALL UPLOADS", 566, 119_136, 1, {"jpg": 0.9, "png": 0.1}),
    ("working-folder", 1_461, 42_140, 2, {"jpg": 1.0}),
    ("photoprism", 3_183, 17_094, 2, {"webp": 0.8, "jpg": 0.2}),
    ("Capture One", 12_928, 0, 2, {}),
    ("analog", 150, 4_437, 1, {"jpg": 1.0}),
    ("finals", 99, 3_707, 1, {"jpg": 1.0}),
    ("Clients", 101, 3_477, 2, {"jpg": 1.0}),
    ("personal", 11, 653, 1, {"jpg": 1.0}),
    ("Projects", 26, 375, 1, {"jpg": 1.0}),
    ("big-flat", 1, 20_000, 0, {"jpg": 1.0}),
]


def png_bytes(w=96, h=64):
    """A gray gradient PNG, from the standard library."""
    rows = b"".join(b"\x00" + bytes(x * 255 // (w - 1) for x in range(w)) for _ in range(h))

    def chunk(kind, data):
        body = kind + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body) & 0xFFFFFFFF)

    head = struct.pack(">IIBBBBB", w, h, 8, 0, 0, 0, 0)  # 8-bit grayscale
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", head) + chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b"")


class Seeds:
    """Hands out paths to link to, a new copy of the image every
    LINKS_PER_SEED links."""

    def __init__(self, folder):
        self.folder = folder
        self.data = {"jpg": JPEG, "webp": WEBP, "png": png_bytes(), "cos": b""}
        self.used = {}
        self.current = {}

    def next(self, ext):
        n = self.used.get(ext, 0)
        if n % LINKS_PER_SEED == 0:
            path = os.path.join(self.folder, f"seed-{n // LINKS_PER_SEED}.{ext}")
            with open(path, "wb") as f:
                f.write(self.data[ext])
            self.current[ext] = path
        self.used[ext] = n + 1
        return self.current[ext]


def folders_for(top, count, depth):
    """`count` folder paths under `top`, nested `depth` levels (the
    intermediate levels count toward the total)."""
    if depth == 0 or count <= 1:
        return [top]
    if depth == 1:
        return [top] + [os.path.join(top, f"{2000 + i // 12}-{i % 12 + 1:02d} set {i:04d}") for i in range(count - 1)]
    # Two levels: about sqrt(count) parents, the rest as children.
    parents = max(1, int((count - 1) ** 0.5))
    out = [top] + [os.path.join(top, f"{p:03d}") for p in range(parents)]
    left = count - len(out)
    for i in range(left):
        out.append(os.path.join(top, f"{i % parents:03d}", f"{i // parents:04d}APPLE"))
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("dest", nargs="?", default="target/big-library")
    ap.add_argument("--scale", type=float, default=1.0)
    ap.add_argument("--force", action="store_true")
    args = ap.parse_args()

    dest = os.path.abspath(args.dest)
    seeds_dir = dest + ".seeds"
    if os.path.exists(dest):
        if not args.force:
            sys.exit(f"{dest} exists; --force replaces it")
        shutil.rmtree(dest)
    shutil.rmtree(seeds_dir, ignore_errors=True)
    os.makedirs(seeds_dir)
    os.makedirs(dest)

    rng = random.Random(42)  # the same library every time
    seeds = Seeds(seeds_dir)
    started = time.monotonic()
    total_folders = total_photos = 0
    for name, nfolders, nphotos, depth, mix in PROFILE:
        nfolders = max(1, round(nfolders * args.scale))
        nphotos = round(nphotos * args.scale)
        folders = folders_for(os.path.join(dest, name), nfolders, depth)
        for f in folders:
            os.makedirs(f, exist_ok=True)
        # Photos go into the folders below the top one, at random.
        leaves = folders[1:] if len(folders) > 1 else folders
        exts = list(mix)
        weights = [mix[e] for e in exts]
        counters = {}
        for _ in range(nphotos):
            folder = rng.choice(leaves)
            ext = rng.choices(exts, weights)[0]
            n = counters.get(folder, 0) + 1
            counters[folder] = n
            os.link(seeds.next(ext), os.path.join(folder, f"IMG_{n:05d}.{ext.upper()}"))
        if name == "Capture One":
            # Cache files photoRx does not list, one per folder.
            for f in folders:
                os.link(seeds.next("cos"), os.path.join(f, "settings.cos"))
        total_folders += len(folders)
        total_photos += nphotos
        print(f"  {name:16} {len(folders):>8,} folders {nphotos:>9,} photos", flush=True)

    took = time.monotonic() - started
    print(f"{total_folders:,} folders, {total_photos:,} photos in {dest} ({took:.0f} s)")


if __name__ == "__main__":
    main()
