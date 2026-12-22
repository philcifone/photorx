// Take the site's screenshots of photoRx (docs/briefs/site.md, decision 2):
// photoRx running on the demo library (scripts/demo-library.py), never on
// anyone's real photos, driven by a headless browser.
//
//   1. python3 site/scripts/demo-library.py site/demo/library
//   2. photorx serve --root site/demo/library --data site/demo/data \
//        --host 127.0.0.1 --port 7981            (with PHOTORX_TOKEN set)
//   3. PHOTORX_TOKEN=... CHROME=/path/to/chrome node site/scripts/screenshots.mjs
//
// It marks some photos first (picks, rejects, stars, colors, keywords,
// titles), as a library in use would have, then saves WebP screenshots in
// docs/images/ (shared with the README, as in glitchRx). Run it against a
// fresh data folder: the marks are written to it.

import { chromium } from 'playwright-core';
import sharp from 'sharp';
import { mkdirSync } from 'node:fs';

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
  // Each shoot: a few picks, the misfires of a burst rejected, some stars
  // and colors, a keyword for the place.
  const shoots = [
    ['Lake at dawn', 'places/lake', 'green'],
    ['Ridge walk', 'places/ridge', null],
    ['Harbor town', 'places/harbor', 'yellow'],
    ['Night drive', 'night', 'blue'],
    ['Coast', 'places/coast', 'green'],
    ['Hills', 'places/hills', null],
  ];
  for (const [folder, keyword, color] of shoots) {
    const s = by(folder);
    set(s, { keywords_add: [keyword] });
    set(s.filter((_, i) => i % 4 === 0), { flag: 1, rating: 3 });
    set(s.filter((_, i) => i % 4 === 0).slice(0, 1), { rating: 5, ...(color ? { color } : {}) });
    set(s.filter((_, i) => i % 3 === 2), { flag: -1 });
  }
  const first = by('Coast')[0];
  changes.push({ id: first.id, title: 'Last light on the coast', caption: 'The evening before the storm.' });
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

/** Drag across cells a..b, as a person selecting a run would. */
async function sweep(page, a, b) {
  const ra = await page.locator(`[data-i="${a}"]`).boundingBox();
  const rb = await page.locator(`[data-i="${b}"]`).boundingBox();
  await page.mouse.move(ra.x + ra.width / 2, ra.y + ra.height / 2);
  await page.mouse.down();
  await page.mouse.move(rb.x + rb.width / 2, rb.y + rb.height / 2, { steps: 12 });
  await page.mouse.up();
}

/** Nudge an editor slider by a number of key presses. */
async function nudge(page, label, presses) {
  const slider = page.getByRole('slider', { name: label }).first();
  await slider.focus();
  for (let i = 0; i < Math.abs(presses); i++) await page.keyboard.press(presses > 0 ? 'ArrowRight' : 'ArrowLeft');
}

async function addStep(page, group, tool) {
  // The groups are on the add tab, tucked into the panel's right edge.
  // The mouse moves off first, so the tab of the step before has gone back;
  // resting on the edge brings it out.
  await page.mouse.move(300, 500);
  await page.waitForTimeout(1500);
  const plus = page.locator('button.tab[aria-expanded]');
  if ((await plus.getAttribute('tabindex')) !== '0') {
    await page.getByRole('button', { name: 'Show the add tab' }).hover();
    await page.locator('button.tab[aria-expanded][tabindex="0"]').waitFor();
    await page.waitForTimeout(400);
  }
  await plus.click();
  await page.waitForTimeout(400);
  await page.getByRole('button', { name: group, exact: true }).click();
  await page.waitForTimeout(300);
  // The group's tools slide out in a row beside it; picking one shuts the tab.
  await page.getByRole('navigation', { name: group + ' tools' }).getByRole('button', { name: tool, exact: true }).click();
  await page.waitForTimeout(500);
}

async function desktop(browser) {
  const page = await context(browser, false);

  // The grid: the whole library, a run selected by dragging.
  await grid(page);
  await sweep(page, 9, 13);
  await page.waitForTimeout(300);
  await shoot(page, 'app-grid');
  await page.keyboard.press('Escape');

  // Find: words and a camera.
  await page.keyboard.press('/');
  await page.keyboard.type('places');
  await page.waitForTimeout(700);
  await page.getByRole('group', { name: 'Camera' }).getByRole('button', { name: /X-T5/ }).click();
  await page.waitForTimeout(500);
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
  await page.getByRole('button', { name: 'Done' }).click();

  // The loupe with the photo's info.
  await grid(page);
  await page.locator('[data-i="20"]').dblclick();
  await page.waitForTimeout(900);
  await page.keyboard.press('i');
  await page.waitForTimeout(700);
  await shoot(page, 'app-loupe');
  await page.keyboard.press('i');

  // Edit mode: a few steps, on a fresh edit (an earlier run's is removed,
  // or its steps would be added twice).
  const name = await page.locator('.loupe').getAttribute('aria-label');
  const shown = (await photos()).find((p) => p.name === name);
  if (shown) await api(`/api/photos/${shown.id}/edit`, { method: 'DELETE' });
  await page.locator('.loupe').getByRole('button', { name: /Edit/ }).first().click();
  await page.waitForTimeout(1500);
  await addStep(page, 'Light', 'Exposure');
  await addStep(page, 'Color', 'Vibrance');
  await addStep(page, 'EQ', 'Zone EQ');
  // Off the add tab, so it goes back before the picture.
  await page.mouse.move(300, 500);
  await page.waitForTimeout(1800);
  await shoot(page, 'app-edit');
  await page.context().close();
}

async function phone(browser) {
  const page = await context(browser, true);
  await grid(page);
  // Select mode, by a long press and a slide (here: the same as a tap run).
  const cell = page.locator('[data-i="2"]');
  const box = await cell.boundingBox();
  const cdp = await page.context().newCDPSession(page);
  const touch = (type, x, y) =>
    cdp.send('Input.dispatchTouchEvent', { type, touchPoints: type === 'touchEnd' ? [] : [{ x, y }] });
  await touch('touchStart', box.x + 20, box.y + 20);
  await page.waitForTimeout(700);
  const end = await page.locator('[data-i="7"]').boundingBox();
  for (let k = 1; k <= 10; k++) {
    await touch('touchMove', box.x + 20 + ((end.x - box.x) * k) / 10, box.y + 20 + ((end.y - box.y) * k) / 10);
    await page.waitForTimeout(30);
  }
  await touch('touchEnd');
  await page.waitForTimeout(400);
  await shoot(page, 'phone-select');
  await grid(page);
  await page.locator('[data-i="20"]').tap();
  await page.waitForTimeout(1200);
  await shoot(page, 'phone-loupe');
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
