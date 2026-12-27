// Take the site's screenshots of photoRx (docs/briefs/site.md, decision 2):
// photoRx running on the demo library (scripts/demo-library.py), a choice of
// Phil's own photos, driven by a headless browser. `just site-shots` does it.
//
//   1. python3 site/scripts/demo-library.py ~/Pictures/phrx-demo site/demo/photos
//   2. photorx serve --root site/demo/photos --data site/demo/data \
//        --host 127.0.0.1 --port 7981            (with PHOTORX_TOKEN set)
//   3. PHOTORX_TOKEN=... CHROME=/path/to/chrome node site/scripts/screenshots.mjs
//
// It marks some photos first (picks, rejects, stars, colors, keywords,
// titles), as a library in use would have, then saves WebP screenshots in
// docs/images/ (shared with the README, as in glitchRx). Run it against a
// fresh data folder: the marks are written to it. `--no-marks` leaves them out
// on another run, and names (app-grid phone-loupe ...) take only those.

import { chromium } from 'playwright-core';
import sharp from 'sharp';
import { existsSync, mkdirSync, readFileSync } from 'node:fs';

const BASE = process.env.PHOTORX_URL ?? 'http://127.0.0.1:7981';
const TOKEN = process.env.PHOTORX_TOKEN;
const CHROME = process.env.CHROME;
const OUT = new URL('../../docs/images/', import.meta.url).pathname;
if (!TOKEN || !CHROME) {
  console.error('Set PHOTORX_TOKEN (the demo server\'s token) and CHROME (a Chromium to drive).');
  process.exit(1);
}
mkdirSync(OUT, { recursive: true });

const api = (path, init = {}) =>
  fetch(BASE + path, { ...init, headers: { cookie: `photorx_token=${TOKEN}`, 'content-type': 'application/json' } });

// The photos the pictures are of.
const LOUPE = 'DSCF8268';
const RAW = '_MG_6148';
const LAKE = 'DSCF8112';
const EDIT = '_MG_4050-edit';
// Edits made for three of them, in the manner of Phil's finished ones.
const EDITS = new URL('./edits/', import.meta.url).pathname;
const COLLAGE = '_MG_1073-edit';
// Its Collage came after the project was saved: the edit, beside the library.
const COLLAGE_EDIT = new URL('../demo/collage.json', import.meta.url).pathname;
const PHONE = 'MC1021-2-1-edit';

const names = process.argv.slice(2).filter((a) => !a.startsWith('--'));
const wanted = (name) => !names.length || names.includes(name);

// ---- The marks ------------------------------------------------------------

/** Every photo, as the grid streams them: [id, name, ..., folder, ...]. */
async function photos() {
  const text = await (await api('/api/folders/1/below')).text();
  const out = [];
  for (const line of text.split('\n').filter(Boolean)) {
    const chunk = JSON.parse(line);
    for (const r of chunk.photos ?? []) out.push({ id: r[0], name: r[1], folder: chunk.folders?.[r[6]] ?? r[6] });
  }
  return out;
}

async function mark() {
  const all = await photos();
  const by = (folder) => all.filter((p) => String(p.folder).includes(folder));
  const changes = [];
  const set = (list, patch) => list.forEach((p) => changes.push({ id: p.id, ...patch }));
  // Each shoot: a few picks, a few rejects, some stars
  // and colors, a keyword for the place.
  const shoots = [
    ['After dark', 'night', 'yellow'],
    ['Birch woods', 'woods', null],
    ['Central Park', 'city', null],
    ['Concrete', 'night', 'blue'],
    ['Water towers', 'industry', null],
    ['Movie cameras', 'museum', 'red'],
    ['Pulpit Rock', 'mountains', 'green'],
    ['Montana', 'mountains', 'blue'],
    ['Canada', 'mountains', 'green'],
    ['Finished', 'finished', null],
  ];
  for (const [folder, keyword, color] of shoots) {
    const s = by(folder);
    set(s, { keywords_add: [keyword] });
    set(s.filter((_, i) => i % 4 === 0), { flag: 1, rating: 3 });
    set(s.filter((_, i) => i % 4 === 0).slice(0, 1), { rating: 5, ...(color ? { color } : {}) });
    if (folder !== 'Finished') set(s.filter((_, i) => i % 3 === 2 && i % 4), { flag: -1 });
  }
  const one = (name, patch) => set(all.filter((p) => p.name.startsWith(name)), patch);
  one(PHONE, { flag: 1, rating: 5 });
  one(LOUPE, { title: 'Sun on the river', caption: 'Looking up the valley.', flag: 1, rating: 5, color: 'blue', keywords_add: ['water'] });
  // One request per change keeps them simple (a few dozen, once).
  for (const c of changes) {
    const { id, ...patch } = c;
    const r = await api(`/api/photos/${id}`, { method: 'PATCH', body: JSON.stringify(patch) });
    if (!r.ok) throw new Error(`marking ${id}: ${r.status} ${await r.text()}`);
  }
  console.log(`marked ${changes.length} changes on ${all.length} photos`);
}

// ---- The screenshots -------------------------------------------------------

async function shoot(page, name, clip) {
  if (!wanted(name)) return;
  const png = await page.screenshot(clip ? { clip } : {});
  await sharp(png).webp({ quality: 86 }).toFile(OUT + name + '.webp');
  console.log('saved', name);
}

async function context(browser, phone) {
  const ctx = await browser.newContext(
    phone
      ? { viewport: { width: 390, height: 844 }, deviceScaleFactor: 3, isMobile: true, hasTouch: true }
      : { viewport: { width: 1440, height: 900 }, deviceScaleFactor: 2 },
  );
  await ctx.addCookies([{ name: 'photorx_token', value: TOKEN, url: BASE }]);
  // The dark theme: the app's own setting (lib/theme.svelte.ts).
  await ctx.addInitScript(() => localStorage.setItem('photorx.theme', 'dark'));
  const page = await ctx.newPage();
  page.setDefaultTimeout(8000);
  page.on('pageerror', (e) => console.error('page error:', e.message));
  return page;
}

async function grid(page) {
  // A fresh load: a hash change alone would keep the filter set before.
  await page.goto(BASE + '/#/f/1/all');
  await page.reload();
  await page.waitForSelector('.cell img');
  // Every thumbnail drawn before the picture is taken.
  await page.waitForFunction(() => [...document.querySelectorAll('.cell img')].every((i) => i.complete && i.naturalWidth));
  await page.waitForTimeout(400);
}

/** One photo's page, by the start of its name. */
async function openPhoto(page, name) {
  const p = (await photos()).find((x) => x.name.startsWith(name));
  if (!p) throw new Error(`no ${name} in the demo library`);
  await page.goto(`${BASE}/#/f/1/all/p/${p.id}`);
  await page.reload();
  await page.waitForTimeout(2500);
  return p;
}

/** Edit mode on a photo, any edit of an earlier run gone: fresh, or with the
 *  edit in `file`, as `GET /api/photos/ID/edit` gives one. */
async function edit(page, name, file) {
  await putEdit(await openPhoto(page, name), file);
  await page.reload();
  await page.waitForTimeout(2500);
  await page.getByRole('button', { name: /^Edit/ }).first().click();
  await page.waitForTimeout(3500);
}

async function putEdit(p, file) {
  await api(`/api/photos/${p.id}/edit`, { method: 'DELETE' });
  if (!file) return;
  const { recipe, state } = JSON.parse(readFileSync(file, 'utf8'));
  const res = await api(`/api/photos/${p.id}/edit`, { method: 'PUT', body: JSON.stringify({ recipe, state, base: null }) });
  if (!res.ok) throw new Error(`${file}: ${res.status} ${await res.text()}`);
}

/** Drag across cells a..b, as a person selecting a run would. */
async function sweep(page, a, b) {
  const ra = await page.locator(`[data-i="${a}"]`).boundingBox();
  const rb = await page.locator(`[data-i="${b}"]`).boundingBox();
  await page.mouse.move(ra.x + ra.width / 2, ra.y + ra.height / 2);
  await page.mouse.down();
  await page.mouse.move(rb.x + rb.width / 2, rb.y + rb.height / 2, { steps: 12 });
  await page.mouse.up();
}

async function desktop(browser) {
  const page = await context(browser, false);

  // The grid: the whole library, a run selected by dragging.
  await grid(page);
  await sweep(page, 9, 13);
  await page.waitForTimeout(300);
  await shoot(page, 'app-grid');
  await page.keyboard.press('Escape');

  // Find: a word and a camera.
  if (wanted('app-find')) {
    await page.keyboard.press('/');
    await page.keyboard.type('mountains');
    await page.waitForTimeout(700);
    await page.getByRole('group', { name: 'Camera' }).getByRole('button', { name: /X100V/ }).click();
    await page.waitForTimeout(700);
    // Just the sheet and a margin of the grid around it, so it reads at a
    // phone's width too.
    const box = await page.locator('dialog[open]').boundingBox();
    const m = 90;
    await shoot(page, 'app-find', {
      x: Math.max(box.x - m * 2, 0),
      y: Math.max(box.y - m, 0),
      width: Math.min(box.width + m * 4, 1440),
      height: Math.min(box.height + m * 2, 900),
    });
  }

  // The loupe with the photo's info.
  if (wanted('app-loupe')) {
    await putEdit(await openPhoto(page, LOUPE), `${EDITS}${LOUPE}.json`);
    await openPhoto(page, LOUPE);
    await page.waitForTimeout(3000);
    await page.keyboard.press('i');
    await page.waitForTimeout(700);
    await shoot(page, 'app-loupe');
    await page.keyboard.press('i');
  }

  // The Raw toolbox, on a raw with its settings made.
  if (wanted('app-raw')) {
    await edit(page, RAW, `${EDITS}${RAW}.json`);
    await page.getByRole('button', { name: /^Raw toolbox/ }).click();
    await page.waitForTimeout(3000);
    await page.evaluate(() => document.activeElement?.blur());
    await shoot(page, 'app-raw');
  }

  // Edit mode: a finished edit of Phil's, one of its steps open.
  if (wanted('app-edit')) {
    await edit(page, EDIT);
    await page.locator('article header .name', { hasText: 'Detail EQ' }).click();
    await page.evaluate(() => document.activeElement?.blur());
    await page.mouse.move(300, 880);
    await page.waitForTimeout(2500);
    await shoot(page, 'app-edit');
  }

  // The lake, for the foot of the front page: its edit, Color balance open.
  if (wanted('app-lake')) {
    await edit(page, LAKE, `${EDITS}${LAKE}.json`);
    await page.locator('article header .name', { hasText: 'Color balance' }).click();
    await page.evaluate(() => document.activeElement?.blur());
    await page.mouse.move(300, 880);
    await page.waitForTimeout(2500);
    await shoot(page, 'app-lake');
  }

  // A finished edit: masks and a Collage.
  if (wanted('app-collage') && existsSync(COLLAGE_EDIT)) {
    await edit(page, COLLAGE, COLLAGE_EDIT);
    await page.locator('article header .name', { hasText: 'Collage' }).click();
    await page.waitForTimeout(1500);
    await page.locator('article', { hasText: 'Collage' }).last().locator('.tile').first().click();
    await page.waitForTimeout(2000);
    await page.mouse.move(300, 880);
    await page.waitForTimeout(1500);
    await shoot(page, 'app-collage');
  }
  await page.context().close();
}

async function phone(browser) {
  const page = await context(browser, true);
  await openPhoto(page, PHONE);
  // Its large picture, made on the first look, in place of the small one.
  await page.waitForTimeout(3500);
  await shoot(page, 'phone-loupe');
  // The same photo being edited, the add tab out: the groups, and a group's
  // tools in the row beside it.
  if (wanted('phone-edit')) {
    await page.getByRole('button', { name: /^Edit/ }).first().tap();
    await page.waitForTimeout(5000);
    await page.getByRole('button', { name: 'Show the add tab' }).tap();
    await page.waitForTimeout(800);
    await page.getByRole('button', { name: 'Add a step' }).tap();
    await page.waitForTimeout(1000);
    await page.getByRole('button', { name: 'Color', exact: true }).tap();
    await page.waitForTimeout(1500);
    await shoot(page, 'phone-edit');
  }
  await page.context().close();
}

const browser = await chromium.launch({ executablePath: CHROME });
try {
  if (!process.argv.includes('--no-marks')) await mark();
  await desktop(browser);
  await phone(browser);
} finally {
  await browser.close();
}
