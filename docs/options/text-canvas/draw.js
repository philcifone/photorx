// What both rounds of the text and canvas options draw with: fonts, photos, Markdown, and the
// paper with its shapes and words, on a 2D canvas. Lengths are in photo units: the photo is
// 1500 x 1000 of them, and 4 of its pixels to one.
const PW = 1500, PH = 1000, K = 4;
const $ = (q, e = document) => e.querySelector(q), $$ = (q, e = document) => [...e.querySelectorAll(q)];
const icon = (n) => `<svg class="i" viewBox="0 0 24 24" aria-hidden="true">${ICONS[n] ?? ''}</svg>`;
const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);
const clamp = (v, a, b) => Math.min(b, Math.max(a, v));
const store = (k, v) => { try { if (v === undefined) return JSON.parse(localStorage.getItem('photorx-tc-' + k)); localStorage.setItem('photorx-tc-' + k, JSON.stringify(v)); } catch { return null; } };

// ---- Fonts: ten the app has, eight it could take ----
const HAVE = '../fonts/', NEW = 'fonts/';
const FONTS = [
  ['Young Serif', HAVE + 'YoungSerif-Regular.ttf', 'Yours'], ['Outfit', HAVE + 'Outfit-Regular.ttf', 'Yours'], ['Courier Prime', HAVE + 'CourierPrime-Regular.ttf', 'Yours'],
  ['EB Garamond', HAVE + 'EBGaramond-Regular.ttf', 'Classic'], ['Libre Baskerville', HAVE + 'LibreBaskerville-Regular.ttf', 'Classic'], ['Source Serif', HAVE + 'SourceSerif4-Regular.ttf', 'Classic'],
  ['Inter', HAVE + 'Inter-Regular.ttf', 'Professional'], ['Work Sans', HAVE + 'WorkSans-Regular.ttf', 'Professional'], ['IBM Plex Sans', HAVE + 'IBMPlexSans-Regular.ttf', 'Professional'],
  ['Fraunces', HAVE + 'Fraunces72pt-Regular.ttf', 'Graphic'],
  ['Anton', NEW + 'Anton-Regular.ttf', 'Graphic', 1], ['Bebas Neue', NEW + 'BebasNeue-Regular.ttf', 'Graphic', 1], ['Archivo Black', NEW + 'ArchivoBlack-Regular.ttf', 'Graphic', 1], ['Abril Fatface', NEW + 'AbrilFatface-Regular.ttf', 'Graphic', 1],
  ['Permanent Marker', NEW + 'PermanentMarker-Regular.ttf', 'Creative', 1], ['Caveat Brush', NEW + 'CaveatBrush-Regular.ttf', 'Creative', 1], ['Special Elite', NEW + 'SpecialElite-Regular.ttf', 'Creative', 1], ['Monoton', NEW + 'Monoton-Regular.ttf', 'Creative', 1],
].map(([name, url, kind, fresh]) => ({ name, url, kind, fresh: !!fresh }));
const START = ['Young Serif', 'Outfit', 'Courier Prime', 'EB Garamond', 'Inter', 'Anton', 'Abril Fatface', 'Permanent Marker', 'Special Elite'];
const loadFonts = (list) => Promise.all(list.map((f) => { const ff = new FontFace('tc ' + f.name, `url(${f.url})`); document.fonts.add(ff); return ff.load().catch(() => (f.gone = true)); }));
const fontsReady = loadFonts(FONTS);
const css = (n) => `'tc ${n}', Outfit, sans-serif`;

// ---- Photos ----
const PHOTOS = [['lake', 'Lake'], ['hoop', 'Hoop'], ['moon', 'Moon door'], ['bikes', 'Bikes']];
const pics = {};
let photo = 'lake', device = store('device') ?? (innerWidth < 760 ? 'phone' : 'phone');
const picsReady = Promise.all(PHOTOS.map(([n]) => new Promise((ok) => { const i = new Image(); i.onload = () => { pics[n] = i; ok(); }; i.onerror = ok; i.src = `img/${n}.webp`; })));

// ---- Markdown to lines of words ----
function blocks(text, more) {
  let n = 0;
  return text.split('\n').map((l) => {
    let m;
    if ((m = l.match(/^(#{1,3})\s+(.*)/))) return (n = 0), { size: [2, 1.5, 1.2][m[1].length - 1], text: m[2] };
    if ((m = l.match(/^[-*]\s+(.*)/))) return (n = 0), { mark: '\u2022', text: m[1] };
    if ((m = l.match(/^\d+\.\s+(.*)/))) return { mark: ++n + '.', text: m[1] };
    n = 0;
    if (more && /^---+$/.test(l)) return { rule: true, text: '' };
    if (more && (m = l.match(/^>\s?(.*)/))) return { quote: true, text: m[1] };
    return { text: l };
  });
}
const words = (s) => s.split(/(\*\*[^*]+\*\*|\*[^*]+\*)/).flatMap((p) => {
  const b = /^\*\*.+\*\*$/.test(p), i = !b && /^\*.+\*$/.test(p);
  return (b ? p.slice(2, -2) : i ? p.slice(1, -1) : p).split(/(\s+)/).filter(Boolean).map((t) => ({ t, b, i }));
});
/** Every piece of the text with its place in the box, and the box's height. */
function layout(ctx, it) {
  const out = []; let y = 0;
  const set = (size, w) => { ctx.font = `${w.i ? 'italic ' : ''}${w.b ? '700 ' : '400 '}${size}px ${css(it.font)}`; return ctx.font; };
  for (const bl of blocks(it.text, it.more)) {
    const size = it.size * (bl.size ?? 1), lh = size * it.lh;
    if (bl.rule) { out.push({ rule: true, x: 0, y: y + lh / 2, w: it.w, h: Math.max(2, size * 0.05) }); y += lh; continue; }
    if (!bl.text.trim()) { y += lh * (bl.mark ? 1 : 0.6); continue; }
    const indent = bl.mark ? size * 1.15 : bl.quote ? size * 0.8 : 0, wide = Math.max(size, it.w - indent), top = y;
    let line = [], len = 0; const lines = [];
    for (const w of words(bl.text)) {
      const font = set(size, w), wd = ctx.measureText(w.t).width, gap = /^\s+$/.test(w.t);
      if (!gap && len + wd > wide && line.length) { lines.push(line); line = []; len = 0; }
      if (gap && !line.length) continue;
      line.push({ ...w, font, wd, gap }); len += wd;
    }
    lines.push(line);
    lines.forEach((l, k) => {
      while (l.at(-1)?.gap) l.pop();
      const total = l.reduce((a, w) => a + w.wd, 0), gaps = l.filter((w) => w.gap).length, last = k === lines.length - 1;
      const spare = wide - total, base = y + lh * 0.5 + size * 0.34;
      let x = indent + (it.align === 'center' ? spare / 2 : it.align === 'right' ? spare : 0);
      if (bl.mark && !k) { const font = set(size, {}); out.push({ t: bl.mark, font, x: x - size * (it.align === 'left' || it.align === 'full' ? 0.95 : 0.8), y: base }); }
      const add = it.align === 'full' && !last && gaps ? spare / gaps : 0;
      for (const w of l) { if (!w.gap) out.push({ t: w.t, font: w.font, x, y: base }); x += w.wd + (w.gap ? add : 0); }
      y += lh;
    });
    if (bl.quote) out.push({ rule: true, x: 0, y: (top + y) / 2, w: size * 0.12, h: y - top });
  }
  return { out, h: Math.max(y, it.size) };
}
function letters(ctx, it) { for (const p of layout(ctx, it).out) { if (p.rule) ctx.fillRect(it.x + p.x, it.y + p.y - p.h / 2, p.w, p.h); else { ctx.font = p.font; ctx.fillText(p.t, it.x + p.x, it.y + p.y); } } }

// ---- Drawing ----
const measure = document.createElement('canvas').getContext('2d');
const box = (it) => it.kind === 'text' ? { x: it.x, y: it.y, w: it.w, h: layout(measure, it).h } : it.kind === 'photo' ? { x: 0, y: 0, w: PW, h: PH } : { x: it.x, y: it.y, w: it.w, h: it.h };
const paperOf = (c) => ({ x: -c.l, y: -c.t, w: PW + c.l + c.r, h: PH + c.t + c.b });
function outline(ctx, it) {
  ctx.beginPath();
  if (it.kind === 'rect') ctx.rect(it.x, it.y, it.w, it.h);
  else if (it.kind === 'ellipse') ctx.ellipse(it.x + it.w / 2, it.y + it.h / 2, Math.abs(it.w / 2), Math.abs(it.h / 2), 0, 0, 7);
  else { it.pts.forEach(([a, b], k) => ctx[k ? 'lineTo' : 'moveTo'](it.x + a * it.w, it.y + b * it.h)); ctx.closePath(); }
}
/** Gray, whatever is there: a black and white step, near enough. */
function gray(ctx, r) { ctx.save(); ctx.globalCompositeOperation = 'saturation'; ctx.fillStyle = '#777'; ctx.fillRect(r.x, r.y, r.w, r.h); ctx.restore(); }
function item(ctx, it, st) {
  if (it.hid) return;
  if (it.kind === 'photo') {
    ctx.save(); ctx.beginPath(); ctx.rect(0, 0, PW, PH); ctx.clip();
    const p = pics[photo]; if (p) ctx.drawImage(p, 0, 0, PW, PH); else { ctx.fillStyle = '#7a8a90'; ctx.fillRect(0, 0, PW, PH); }
    for (const t of st.items) if (t.inside) item(ctx, { ...t, kind: 'text' }, st);
    if (st.bw) gray(ctx, { x: 0, y: 0, w: PW, h: PH });
    if (st.bw && st.cut) keep(ctx, st);
    st.through?.(ctx); // round two: a step, through letters
    ctx.restore(); return;
  }
  ctx.save();
  if (it.kind === 'text') {
    if (it.fill === 'invert') { ctx.globalCompositeOperation = 'difference'; ctx.fillStyle = '#fff'; }
    else if (it.fill === 'dark') { ctx.globalCompositeOperation = 'multiply'; ctx.fillStyle = '#4a4a4a'; }
    else ctx.fillStyle = it.c;
    letters(ctx, it);
  } else {
    outline(ctx, it);
    if (it.fill === 'gradient') { const g = ctx.createLinearGradient(0, it.y, 0, it.y + it.h); g.addColorStop(0, it.c); g.addColorStop(1, it.c2); ctx.fillStyle = g; ctx.fill(); }
    else if (it.fill === 'color') { ctx.fillStyle = it.c; ctx.fill(); }
    if (it.bw) { ctx.lineWidth = it.bw; ctx.strokeStyle = it.bc; ctx.lineJoin = 'round'; ctx.stroke(); }
  }
  ctx.restore();
}
/** The photo's own color, through the letters (or all but the letters). */
const off = document.createElement('canvas').getContext('2d');
function keep(ctx, st) {
  const c = off.canvas; c.width = PW; c.height = PH;
  off.fillStyle = '#000'; letters(off, st.cut);
  off.globalCompositeOperation = st.cutFlip ? 'source-out' : 'source-in';
  if (pics[photo]) off.drawImage(pics[photo], 0, 0, PW, PH);
  off.globalCompositeOperation = 'source-over'; ctx.drawImage(c, 0, 0);
}
function paint(ctx, st, v) {
  const d = devicePixelRatio || 1; ctx.setTransform(1, 0, 0, 1, 0, 0); ctx.clearRect(0, 0, ctx.canvas.width, ctx.canvas.height);
  ctx.setTransform(v.s * d, 0, 0, v.s * d, v.x * d, v.y * d);
  const r = paperOf(st.cv);
  ctx.save(); ctx.beginPath(); ctx.rect(r.x, r.y, r.w, r.h); ctx.clip();
  ctx.fillStyle = st.bg; ctx.fillRect(r.x, r.y, r.w, r.h);
  for (const it of [...st.items].reverse()) if (!it.inside) item(ctx, it, st);
  if (st.bwAll) gray(ctx, r);
  ctx.restore();
}
/** Fit a canvas to its box, at the screen's own pixels. */
function sized(cv) { const d = devicePixelRatio || 1, w = cv.clientWidth, h = cv.clientHeight; if (cv.width !== Math.round(w * d) || cv.height !== Math.round(h * d)) { cv.width = Math.round(w * d); cv.height = Math.round(h * d); } return [w, h]; }

