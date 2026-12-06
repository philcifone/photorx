#!/usr/bin/env python3
"""Make the demo library: generated landscape pictures for the site's
screenshots (docs/briefs/site.md, decision 2: no real photos are
published).

Each picture is painted from gradients and noise: a sky at some hour, a sun
or moon with its glow, ridges of hills fading into haze, sometimes water
reflecting it all, sometimes a town's lights at the foot. They are saved as
JPEGs with camera data in their EXIF (make, model, lens, date taken), so
photoRx's Find sheet has cameras, lenses and years to list, and with burst
runs (a few frames a moment apart) as a shoot would have.

    python3 site/scripts/demo-library.py site/demo/library
    python3 site/scripts/demo-library.py --band site/src/assets

Needs numpy and Pillow. Seeded, so every run makes the same library.
"""

import math
import sys
from datetime import datetime, timedelta
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

W, H = 1800, 1200  # 3:2, as most cameras

# The hours of the day: sky top, sky at the horizon, the sun's color, the
# light on the land, and whether the town's lights are on.
HOURS = {
    'dawn': dict(top=(52, 62, 104), low=(238, 168, 132), sun=(255, 214, 170), land=(70, 58, 80), lights=False),
    'day': dict(top=(70, 128, 196), low=(198, 222, 236), sun=(255, 252, 238), land=(64, 96, 78), lights=False),
    'golden': dict(top=(88, 104, 150), low=(250, 186, 96), sun=(255, 226, 150), land=(96, 70, 52), lights=False),
    'dusk': dict(top=(30, 30, 72), low=(214, 96, 92), sun=(255, 150, 110), land=(48, 34, 56), lights=True),
    'night': dict(top=(8, 12, 30), low=(40, 52, 92), sun=(236, 236, 220), land=(14, 16, 26), lights=True),
}

# Cameras and their lenses (made-up names would look odd in Find; these are
# common ones, as any library would hold).
KITS = [
    ('FUJIFILM', 'X100V', None),
    ('FUJIFILM', 'X-T5', 'XF23mmF1.4 R LM WR'),
    ('FUJIFILM', 'X-T5', 'XF70-300mmF4-5.6 R LM OIS WR'),
    ('Canon', 'Canon EOS R6', 'RF35mm F1.8 MACRO IS STM'),
    ('Apple', 'iPhone 15 Pro', 'iPhone 15 Pro back camera 6.86mm f/1.78'),
]


def noise1d(rng, n, octaves=6, rough=0.55):
    """Fractal noise along a line: a ridge's outline."""
    out = np.zeros(n)
    amp, total = 1.0, 0.0
    for o in range(octaves):
        k = 2 ** (o + 2)
        pts = rng.standard_normal(k + 2)
        x = np.linspace(0, k, n)
        out += amp * np.interp(x, np.arange(k + 2), pts)
        total += amp
        amp *= rough
    return out / total


def noise2d(rng, h, w, scale, stretch=3):
    """Smooth 2-D noise: a small random field enlarged and blurred, drawn
    out sideways (`stretch`) as clouds lie. Blurring after the enlarging
    hides the grid an enlarged field otherwise shows."""
    small = rng.standard_normal((max(2, h // scale), max(2, w // (scale * stretch))))
    img = Image.fromarray(((small - small.min()) / np.ptp(small) * 255).astype(np.uint8))
    img = img.resize((w, h), Image.BICUBIC).filter(ImageFilter.GaussianBlur(scale * 0.6))
    a = np.asarray(img, dtype=np.float32) / 255.0
    return (a - a.min()) / max(np.ptp(a), 1e-6)


def mix(a, b, t):
    """Blend two colors (or color fields) by t in 0..1."""
    return np.asarray(a, np.float32) * (1 - t) + np.asarray(b, np.float32) * t


def paint(seed, hour, water, town, w=W, h=H):
    rng = np.random.default_rng(seed)
    p = HOURS[hour]
    y = np.linspace(0, 1, h)[:, None, None]
    x = np.linspace(0, 1, w)[None, :, None]

    horizon = rng.uniform(0.48, 0.66) if water else rng.uniform(0.6, 0.78)
    # The sky: top color to horizon color, eased, with soft cloud bands.
    t = np.clip(y / horizon, 0, 1) ** 1.6
    sky = mix(p['top'], p['low'], t)
    clouds = noise2d(rng, h, w, 90) * noise2d(rng, h, w, 30)
    band = np.exp(-((y - horizon * rng.uniform(0.35, 0.8)) ** 2) / 0.02)
    sky = sky + (clouds[..., None] * band * 60 - 18) * (1 if hour != 'night' else 0.25)

    # The sun (or moon) and its glow.
    sx, sy = rng.uniform(0.2, 0.8), horizon * rng.uniform(0.55, 0.95)
    d = np.sqrt(((x - sx) * w / h) ** 2 + (y - sy) ** 2)
    r = 0.025 if hour == 'night' else 0.04
    glow = np.exp(-d / (0.08 if hour == 'night' else 0.22))
    sky = mix(sky, p['sun'], np.clip(glow * (0.35 if hour == 'night' else 0.75), 0, 1))
    sky = mix(sky, p['sun'], np.clip((r - d) / 0.004, 0, 1))
    if hour == 'night':  # stars
        stars = (rng.random((h, w)) > 0.9993) * (y[..., 0] < horizon)
        sky += stars[..., None] * rng.uniform(120, 255)

    img = sky
    # Ridges, far to near: each darker and sharper, the far ones lost in haze.
    n = rng.integers(3, 6)
    land = np.asarray(p['land'], np.float32)
    for i in range(n):
        depth = (i + 1) / n
        base = horizon - 0.02 + (0.16 if not water else 0.0) * depth * (0 if water else 1)
        if water:
            base = horizon - 0.005 * (n - i)
        height = rng.uniform(0.05, 0.22) * (1.2 - depth * 0.5)
        line = base - (noise1d(rng, w) * 0.5 + 0.5) * height
        mask = (y[..., 0] > line[None, :]) & (y[..., 0] < (horizon if water else 2))
        col = mix(p['low'], land * (0.55 + 0.3 * (1 - depth)), 0.35 + 0.65 * depth)
        img = np.where(mask[..., None], col, img)

    if town and p['lights']:
        # Lights along the foot of the nearest ridge: small warm dots.
        k = rng.integers(140, 320)
        lx = rng.integers(0, w, k)
        ly = (horizon * h - rng.integers(2, 40, k)).astype(int)
        for cx, cy in zip(lx, ly):
            rad = rng.integers(1, 3)
            c = mix((255, 196, 120), (255, 240, 210), rng.random())
            img[max(cy - rad, 0):cy + rad, max(cx - rad, 0):cx + rad] = c

    if water:
        # The water: the scene above, flipped and darkened, broken by ripples.
        top = int(horizon * h)
        rows = h - top
        src = np.clip(top - 1 - np.arange(rows), 0, h - 1)
        ripple = (noise1d(rng, rows, 5) * 9).astype(int)
        refl = np.stack([np.roll(img[r], ripple[i] + int(6 * math.sin(i * 0.4)), axis=0) for i, r in enumerate(src)])
        fade = np.linspace(0.82, 0.5, rows)[:, None, None]
        tint = np.asarray(p['top'], np.float32) * 0.5
        img[top:] = refl * fade + tint * (1 - fade)
        # Glints on the water under the sun.
        gl = (rng.random((rows, w)) > 0.985) * np.exp(-np.abs(np.linspace(0, 1, w) - sx)[None, :] / 0.06)
        img[top:] += gl[..., None] * np.asarray(p['sun'], np.float32) * 0.8

    # A touch of vignette and grain, as a lens and sensor would.
    vig = 1 - 0.28 * (((x - 0.5) * 1.4) ** 2 + ((y - 0.5) * 1.4) ** 2)
    img = img * vig + rng.normal(0, 3.2, (h, w, 1))
    return Image.fromarray(np.clip(img, 0, 255).astype(np.uint8))


def exif(make, model, lens, when, iso, f, shutter):
    """EXIF with the camera, lens, date taken and exposure."""
    e = Image.Exif()
    e[0x010F] = make
    e[0x0110] = model
    e[0x0131] = 'photoRx demo library'
    sub = e.get_ifd(0x8769)
    sub[0x9003] = when.strftime('%Y:%m:%d %H:%M:%S')  # DateTimeOriginal
    sub[0x8827] = iso
    sub[0x829D] = f
    sub[0x829A] = shutter
    if lens:
        sub[0xA434] = lens  # LensModel
    return e


# The shoots: folder, hour, water, town, camera kit, when, how many frames,
# and whether they come as bursts. Names as cameras give them.
SHOOTS = [
    ('2025/03 Lake at dawn', 'dawn', True, False, 1, datetime(2025, 3, 14, 6, 41), 8, True),
    ('2025/07 Ridge walk', 'day', False, False, 2, datetime(2025, 7, 5, 13, 10), 9, False),
    ('2025/07 Ridge walk', 'golden', False, False, 1, datetime(2025, 7, 5, 19, 52), 5, True),
    ('2025/10 Harbor town', 'dusk', True, True, 0, datetime(2025, 10, 18, 18, 30), 10, True),
    ('2026/01 Night drive', 'night', False, True, 3, datetime(2026, 1, 9, 22, 4), 7, False),
    ('2026/04 Coast', 'golden', True, False, 0, datetime(2026, 4, 22, 19, 15), 9, True),
    ('2026/04 Coast', 'day', True, False, 4, datetime(2026, 4, 23, 11, 2), 6, False),
    ('2026/08 Hills', 'dawn', False, False, 2, datetime(2026, 8, 30, 6, 12), 8, False),
]


def main(out: Path):
    seed = 7
    counters = {'FUJIFILM': 1201, 'Canon': 4410, 'Apple': 2301}
    for folder, hour, water, town, kit, when, frames, burst in SHOOTS:
        make, model, lens = KITS[kit]
        d = out / folder
        d.mkdir(parents=True, exist_ok=True)
        scene = seed
        for i in range(frames):
            # A burst repeats one scene a moment apart; otherwise each frame
            # is a scene of its own.
            if not burst or i % 3 == 0:
                seed += 1
                scene = seed
            pic = paint(scene, hour, water, town)
            if burst and i % 3:
                # The next frame of the burst: a little to the side.
                # Zoomed in a touch (0.98) so the shift never shows an edge.
                pic = pic.transform(pic.size, Image.AFFINE, (0.98, 0, (i % 3) * 14, 0, 0.98, (i % 3) * 3), Image.BICUBIC)
            n = counters[make]
            counters[make] += 1
            name = {'FUJIFILM': f'DSCF{n:04d}.JPG', 'Canon': f'IMG_{n:04d}.JPG', 'Apple': f'IMG_{n:04d}.JPG'}[make]
            t = when + timedelta(seconds=(i * 0.2 if burst else i * 95))
            iso = int(np.random.default_rng(scene).choice([125, 200, 400, 800, 3200 if hour == 'night' else 640]))
            pic.save(d / name, quality=90, exif=exif(make, model, lens, t, iso, (28, 10), (1, 250)))
        print(f'{folder}: {frames} frames ({model})')


def band(out: Path):
    """The site's own wide pictures: behind the name, and behind "Host it
    yourself". Painted like the library's, wider, and kept in the repo
    (site/src/assets), so the site builds without running this."""
    out.mkdir(parents=True, exist_ok=True)
    paint(31, 'golden', True, False, w=2400, h=1000).save(out / 'band.jpg', quality=88)
    paint(58, 'dusk', True, True, w=2400, h=1000).save(out / 'end.jpg', quality=88)
    print('band.jpg, end.jpg')


if __name__ == '__main__':
    # `--band DIR`: the site's two wide pictures; otherwise the library.
    if sys.argv[1:2] == ['--band']:
        band(Path(sys.argv[2] if len(sys.argv) > 2 else 'site/src/assets'))
    else:
        main(Path(sys.argv[1] if len(sys.argv) > 1 else 'site/demo/library'))
