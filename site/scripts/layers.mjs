// Whether the top bar is over every page: `just layers`, with a server running
// on a library that may be marked (it makes a layout in its data folder).
//
//   PHOTORX_URL=... PHOTORX_TOKEN=... CHROME=/path/to/chrome node site/scripts/layers.mjs
//
// A tab hangs a few pixels below the bar, and its drawer far more, so a page
// with a higher z-index cuts them off while the bar still looks right. On each
// page, on a phone and on a desktop, this asks the browser what is on top at
// points all over the tabs' faces and the open drawers.

import { chromium } from 'playwright-core';

const { PHOTORX_URL: BASE = 'http://127.0.0.1:7981', PHOTORX_TOKEN: TOKEN, CHROME } = process.env;
if (!TOKEN || !CHROME) {
  console.error("Set PHOTORX_TOKEN (the server's token) and CHROME (a Chromium to drive).");
  process.exit(1);
}
const browser = await chromium.launch({ executablePath: CHROME });
let bad = 0;

async function walk(kind, width, height) {
  const phone = kind === 'phone';
  const page = await (await browser.newContext({ viewport: { width, height }, hasTouch: phone, isMobile: phone })).newPage();
  page.setDefaultTimeout(5000);
  const wait = (ms) => page.waitForTimeout(ms);
  const press = (l) => (phone ? l.tap() : l.click());

  /** Points of `what` that something outside the top bar covers. */
  const hidden = (what) =>
    page.evaluate((q) => {
      const bar = document.querySelector('#top-bar');
      const out = [];
      for (const el of bar.querySelectorAll(q)) {
        const r = el.getBoundingClientRect();
        if (r.width < 2 || r.bottom < 2) continue;
        for (const x of [0.4, 0.5, 0.6])
          for (const up of [2, 4, 8, r.height / 2]) {
            const y = r.bottom - up;
            const top = document.elementFromPoint(r.left + r.width * x, y);
            if (y > 0 && !bar.contains(top)) out.push(`${el.className.split(' svelte')[0]} ${up} px up: ${top?.className || top?.tagName}`);
          }
      }
      return out;
    }, what);

  async function look(name) {
    const found = await hidden('.tab');
    // The drawers: the name's on a phone, the green one where it has more ways.
    for (const [handle, drawer] of [
      ['#top-bar .tab.name [aria-expanded]', '.drawer'],
      ['#top-bar .tab.end [aria-expanded]', '.drawer'],
    ]) {
      const h = page.locator(handle).first();
      if (!(await h.count()) || (await h.isDisabled()) || (handle.includes('.name') && !phone)) continue;
      await press(h);
      await wait(450);
      found.push(...(await hidden(`${drawer}:not(.shut)`)), ...(await hidden('.tab')));
      await page.keyboard.press('Escape');
      await wait(400);
    }
    if (found.length) bad++;
    console.log(found.length ? 'FAIL' : 'ok  ', kind, name, found.slice(0, 3).join('; '));
  }

  await page.goto(`${BASE}/?token=${TOKEN}`);
  await wait(500);
  await look('folders');
  await page.evaluate(() => (location.hash = '#/f/1/all'));
  const cell = page.locator('.grid .cell[data-i]').first();
  await cell.waitFor();
  await wait(400);
  await look('grid');
  await page.getByRole('button', { name: 'Layouts', exact: true }).first().click();
  await wait(400);
  await page.getByText('New layout').first().click();
  await wait(500);
  await look('new layout, from the grid');
  await page.getByRole('button', { name: 'Create', exact: true }).click();
  await wait(900);
  await look('layout');
  await page.evaluate(() => (location.hash = '#/f/1/all'));
  await wait(600);
  await cell.focus();
  await page.keyboard.press('Enter');
  await wait(900);
  await look('photo');
  await page.keyboard.press('e');
  await wait(1800);
  await look('edit');
  await page.getByRole('button', { name: 'Layout', exact: true }).first().click();
  await wait(600);
  await look('layouts, from edit');
}

await Promise.all([walk('phone', 393, 800), walk('desktop', 1300, 850)]);
await browser.close();
process.exit(bad ? 1 : 0);
