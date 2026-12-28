// The mockups of the text and canvas options page. One small editor, `mount`, drawn
// with a 2D canvas, takes a variant for each option. Lengths are in photo units: the photo is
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
const fontsReady = Promise.all(FONTS.map((f) => { const ff = new FontFace('tc ' + f.name, `url(${f.url})`); document.fonts.add(ff); return ff.load().catch(() => (f.gone = true)); }));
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

// ---- Pieces of the panels ----
const COLORS = ['#ffffff', '#f2ead6', '#161616', '#b23a2e', '#d79921', '#4f6b4a', '#3f6f8f'];
const swatches = (key, v) => `<div class="sw" data-key="${key}">${COLORS.map((c) => `<button data-c="${c}" style="background:${c}" aria-label="${c}" aria-pressed="${c === v}"></button>`).join('')}<input type="color" value="${v}" aria-label="Any color"><button class="pip" data-pip="${key}" aria-label="Pick a color from the photo" title="Pick from the photo">${icon('pip')}</button></div>`;
const slider = (name, key, v, min, max, step, say) => `<label class="sl"><span>${name}</span><input type="range" data-key="${key}" min="${min}" max="${max}" step="${step}" value="${v}" style="--p:${((v - min) / (max - min)) * 100}%"><output>${say}</output></label>`;
const seg = (key, list, v) => `<div class="seg" data-key="${key}">${list.map(([k, l]) => `<button data-v="${k}" aria-pressed="${k === String(v)}">${l}</button>`).join('')}</div>`;
const SAY = { size: (v) => Math.round(v / 10), lh: (v) => (+v).toFixed(2), bw: (v) => Math.round(v), border: (v) => Math.round(v), foot: (v) => '+' + Math.round(v) };

function faces(it, how) {
  const show = FONTS.filter((f) => !f.gone && START.includes(f.name)), word = (it.text.replace(/[#*>\-]/g, '').trim().split(/\s+/)[0] || 'Text').slice(0, 9);
  if (how === 'list') return `<select class="box" data-key="font" aria-label="Font">${show.map((f) => `<option ${f.name === it.font ? 'selected' : ''}>${f.name}</option>`).join('')}</select>`;
  return `<div class="faces" role="group" aria-label="Font">${show.map((f) => `<button data-font="${f.name}" aria-pressed="${f.name === it.font}"><b style="font-family:${css(f.name)}">${esc(word)}</b><small>${f.name}</small></button>`).join('')}</div>`;
}
const textBody = (it, o) => `<textarea class="box" data-key="text" aria-label="Text" spellcheck="false">${esc(it.text)}</textarea>
  ${faces(it, o.fonts)}${slider('Size', 'size', it.size, 20, 420, 2, SAY.size(it.size))}${slider('Spacing', 'lh', it.lh, 0.8, 2.2, 0.05, SAY.lh(it.lh))}
  ${seg('align', ['left', 'center', 'right', 'full'].map((a) => [a, `<span style="display:grid;place-items:center" aria-label="${a}">${icon(a)}</span>`]), it.align)}
  ${o.fills ? seg('fill', [['color', 'Color'], ['invert', 'Invert'], ['dark', 'Darken']], it.fill) : ''}${!o.fills || it.fill === 'color' ? swatches('c', it.c) : ''}`;
const shapeBody = (it) => `${seg('fill', [['none', 'No fill'], ['color', 'Color'], ['gradient', 'Gradient']], it.fill)}
  ${it.fill !== 'none' ? swatches('c', it.c) : ''}${it.fill === 'gradient' ? swatches('c2', it.c2) : ''}${slider('Border', 'bw', it.bw, 0, 60, 1, SAY.bw(it.bw))}${it.bw ? swatches('bc', it.bc) : ''}`;

// ---- The editor ----
let uid = 1;
const text = (o) => ({ id: uid++, kind: 'text', x: 200, y: 300, w: 1100, text: 'Text', font: 'Young Serif', size: 110, lh: 1.2, align: 'left', fill: 'color', c: '#ffffff', ...o });
const PAPERS = [['photo', 'Photo'], ['6x4', '6x4'], ['7x5', '7x5'], ['10x8', '10x8'], ['14x11', '14x11'], ['10x10', '10x10']];
const RATIOS = [['free', 'Free'], ['even', 'Even'], ['1:1', '1:1'], ['5:4', '5:4'], ['4:3', '4:3'], ['3:2', '3:2'], ['7:5', '7:5']];
const mounted = new Set();

function mount(el, o) {
  const canvas = o.kind === 'canvas';
  const st = canvas
    ? { cv: { l: 110, t: 110, r: 110, b: 250 }, bg: '#f2ead6', dpi: 600, unit: 'in', ratio: 'free', border: 110, foot: 140, paper: '10x8', open: null, arm: null,
        items: [text({ x: 0, y: 1040, w: 1500, text: o.cap ?? 'Lake Koocanusa, July 2022', font: 'Courier Prime', size: 54, c: '#161616', align: 'center' }), { id: uid++, kind: 'photo' }, { id: uid++, kind: 'rect', x: -45, y: -45, w: 1590, h: 1090, fill: 'none', c: '#d79921', c2: '#b23a2e', bw: 5, bc: '#161616' }] }
    : { cv: { l: 0, t: 0, r: 0, b: 0 }, bg: '#000', items: [], bw: !!o.through };
  if (!canvas) {
    const t = text({ x: 90, y: 90, w: 1320, text: o.text ?? '# Slow water\nThe lake, *late July*, before anyone was up.', size: 88 });
    if (o.through) { st.cut = Object.assign(t, { text: 'KEEP', font: 'Anton', size: 560, lh: 1, align: 'center', y: 250 }); st.items = [{ id: uid++, kind: 'photo' }]; }
    else st.items = [t, { id: uid++, kind: 'photo' }];
    if (o.invert) Object.assign(t, { text: 'ADRIFT', font: 'Anton', size: 420, lh: 1, align: 'center', y: 330, fill: 'invert' });
    st.open = t.id;
  }
  el.innerHTML = `<div class="stage ${canvas ? '' : 'edit'}" tabindex="-1"><canvas></canvas><div class="say" hidden></div></div><div class="panel"></div>${device === 'desk' ? '<div class="side"></div>' : ''}`;
  const stage = $('.stage', el), cv = $('canvas', el), ctx = cv.getContext('2d'), panel = $('.panel', el), side = $('.side', el), say = $('.say', el);
  let view = { s: 1, x: 0, y: 0 }, guide = [];
  const find = (id) => (st.cut?.id === id ? st.cut : st.items.find((i) => i.id === id));
  const open = () => find(st.open);

  function fit() {
    const [w, h] = sized(cv), r = paperOf(st.cv), pad = canvas ? 34 : 14;
    const s = Math.min((w - 2 * pad) / r.w, (h - 2 * pad) / r.h);
    view = { s, x: (w - r.w * s) / 2 - r.x * s, y: (h - r.h * s) / 2 - r.y * s };
  }
  function show(refit) {
    if (refit) fit(); else sized(cv);
    paint(ctx, st, view);
    const d = devicePixelRatio || 1; ctx.setTransform(d, 0, 0, d, 0, 0);
    const X = (x) => view.x + x * view.s, Y = (y) => view.y + y * view.s;
    if (canvas) { // The frame, with the crop screen's corners and edges.
      const r = paperOf(st.cv), [a, b, c, e] = [X(r.x), Y(r.y), X(r.x + r.w), Y(r.y + r.h)];
      ctx.strokeStyle = '#fff'; ctx.lineWidth = 1; ctx.strokeRect(a, b, c - a, e - b);
      ctx.lineWidth = 4; ctx.beginPath(); const L = 16;
      for (const [x, y, dx, dy] of [[a, b, 1, 1], [c, b, -1, 1], [a, e, 1, -1], [c, e, -1, -1]]) { ctx.moveTo(x + dx * L, y); ctx.lineTo(x, y); ctx.lineTo(x, y + dy * L); }
      const [mx, my] = [(a + c) / 2, (b + e) / 2]; ctx.moveTo(mx - 11, b); ctx.lineTo(mx + 11, b); ctx.moveTo(mx - 11, e); ctx.lineTo(mx + 11, e); ctx.moveTo(a, my - 11); ctx.lineTo(a, my + 11); ctx.moveTo(c, my - 11); ctx.lineTo(c, my + 11); ctx.stroke();
    }
    const it = open();
    if (it && it.kind !== 'photo' && !it.hid) {
      const r = box(it), g = getComputedStyle(document.documentElement).getPropertyValue('--accent');
      for (const [col, wd, dash] of [['rgb(0 0 0/.6)', 3, []], ['#fff', 1.2, [5, 4]]]) { ctx.strokeStyle = col; ctx.lineWidth = wd; ctx.setLineDash(dash); ctx.strokeRect(X(r.x), Y(r.y), r.w * view.s, r.h * view.s); }
      ctx.setLineDash([]); ctx.fillStyle = '#fff'; ctx.strokeStyle = g; ctx.lineWidth = 2.5;
      ctx.beginPath(); ctx.arc(X(r.x + r.w), Y(it.kind === 'text' ? r.y + r.h / 2 : r.y + r.h), 8, 0, 7); ctx.fill(); ctx.stroke();
    }
    if (guide.length) { ctx.strokeStyle = '#d79921'; ctx.lineWidth = 1.5; ctx.beginPath(); const r = paperOf(st.cv); if (guide.includes('x')) { ctx.moveTo(X(r.x + r.w / 2), Y(r.y)); ctx.lineTo(X(r.x + r.w / 2), Y(r.y + r.h)); } if (guide.includes('y')) { ctx.moveTo(X(r.x), Y(r.y + r.h / 2)); ctx.lineTo(X(r.x + r.w), Y(r.y + r.h / 2)); } ctx.stroke(); }
    const S = sizes(); for (const [q, v] of [['w', S.w], ['h', S.h], ['dpi', Math.round(st.dpi)]]) { const i = $(`.size [data-size=${q}]`, el); if (i && i !== document.activeElement) i.value = v; }
  }
  const per = () => (st.unit === 'cm' ? 2.54 : 1);
  const sizes = () => { const r = paperOf(st.cv), f = (n) => String(+(((n * K) / st.dpi) * per()).toFixed(2)); return { w: f(r.w), h: f(r.h) }; };

  /** The border that makes the canvas `R` wide for 1 high, at least `m` all round. */
  function shape(R, m, foot = 0) {
    const w = Math.max(PW + 2 * m, (PH + 2 * m + foot) * R), h = w / R, up = (h - PH - foot) / 2;
    st.cv = { l: (w - PW) / 2, r: (w - PW) / 2, t: up, b: up + foot };
  }
  function paperSet() {
    if (st.paper === 'photo') { const m = st.border; st.cv = { l: m, r: m, t: m, b: m + st.foot }; return; }
    const [a, b] = st.paper.split('x').map(Number); shape(a / b, st.border, st.foot); st.dpi = (paperOf(st.cv).w * K) / a;
  }
  function ratioSet() { if (st.ratio === 'free') return; const c = st.cv, m = Math.max(0, Math.min(c.l, c.r, c.t, c.b)); if (st.ratio === 'even') st.cv = { l: m, r: m, t: m, b: m }; else { const [a, b] = st.ratio.split(':'); shape(a / b, m); } }
  if (canvas && o.sizes === 'B') paperSet();

  // ---- Panels ----
  const NAME = { rect: 'Rectangle', ellipse: 'Ellipse', loop: 'Loop', photo: 'Photo' };
  const name = (it) => (it.kind === 'text' ? it.text.replace(/[#*>]/g, '').trim().split('\n')[0] || 'Text' : NAME[it.kind]);
  const pic = (it) => icon(it.kind === 'text' ? 'type' : it.kind === 'photo' ? 'image' : it.kind);
  const adds = () => `<div class="row adds"><span class="lab grow">Add</span>${[['rect', 'Rectangle'], ['ellipse', 'Ellipse'], ['loop', 'Loop'], ['text', 'Text']].map(([k, l]) => `<button class="key" data-add="${k}" aria-label="${l}" title="${l}" aria-pressed="${st.arm === k}">${icon(k === 'text' ? 'type' : k)}</button>`).join('')}</div>`;
  const body = (it) => `<div class="body" data-item="${it.id}">${it.kind === 'text' ? textBody(it, o) : shapeBody(it)}</div>`;
  const trash = (it) => (it.kind === 'photo' ? '' : `<button class="plain red" data-del="${it.id}" aria-label="Delete ${esc(name(it))}">${icon('trash')}</button>`);
  const eye = (it) => `<button class="plain ${it.hid ? 'off' : ''}" data-eye="${it.id}" aria-label="${it.hid ? 'Show' : 'Hide'} ${esc(name(it))}">${icon(it.hid ? 'off' : 'eye')}</button>`;
  function rows() {
    return st.items.map((it) => `<div class="item ${it.id === st.open && it.kind !== 'photo' ? 'open' : ''} ${it.hid ? 'hid' : ''} ${it.kind === 'photo' ? 'low' : ''}" data-row="${it.id}"><div class="head"><span class="grip" data-grip="${it.id}" title="Drag over or under">${icon('grip')}</span><button class="name" data-open="${it.id}">${pic(it)}<span>${esc(name(it))}</span></button>${it.id === st.open ? trash(it) : ''}${eye(it)}</div>${it.id === st.open && it.kind !== 'photo' ? body(it) : ''}</div>`).join('')
      + `<div class="item low"><div class="head"><span class="grip none"></span><button class="name" data-open="bg">${icon('paper')}<span>Background</span></button><span class="row" style="padding-right:12px"><span style="width:24px;height:24px;border-radius:50%;background:${st.bg};box-shadow:inset 0 0 0 1px rgb(128 128 128/.5)"></span></span></div>${st.open === 'bg' ? `<div class="body">${swatches('bg', st.bg)}</div>` : ''}</div>`;
  }
  function tiles() {
    const it = open(), at = st.items.findIndex((i) => i.kind === 'photo'), ph = st.items[at];
    return `<div class="tiles"><button data-open="bg" aria-pressed="${st.open === 'bg'}">${icon('paper')}Back</button>${[...st.items].reverse().filter((i) => i.kind !== 'photo').map((i) => `<button data-open="${i.id}" aria-pressed="${i.id === st.open}">${pic(i)}${st.items.indexOf(i) > at ? 'Under' : 'Over'}</button>`).join('')}</div>
      <label class="line"><span>Hide the photo, to draw under it</span><input type="checkbox" class="switch" data-hide ${ph.hid ? 'checked' : ''}></label>
      ${st.open === 'bg' ? swatches('bg', st.bg) : it && it.kind !== 'photo' ? `<div class="item open"><div class="head" style="padding-left:12px"><span class="name">${pic(it)}<span>${esc(name(it))}</span></span>${trash(it)}</div><div class="body" style="padding-bottom:0"><label class="line"><span>Under the photo</span><input type="checkbox" class="switch" data-under ${st.items.indexOf(it) > at ? 'checked' : ''}></label></div>${body(it)}</div>` : ''}`;
  }
  const tray = () => adds() + (o.tray === 'tiles' ? tiles() : rows());
  function sizeLine() {
    const S = sizes();
    return `<div class="size"><input data-size="w" inputmode="decimal" value="${S.w}" aria-label="Width"><span>x</span><input data-size="h" inputmode="decimal" value="${S.h}" aria-label="Height"><button class="unit" data-unit title="Inches or centimeters">${st.unit}</button><span class="grow"></span><input data-size="dpi" inputmode="numeric" value="${Math.round(st.dpi)}" aria-label="Dots per inch"><span>dpi</span></div>`;
  }
  const sizing = () => o.sizes === 'B'
    ? `<div class="slide">${seg('paper', PAPERS, st.paper)}</div>${slider('Border', 'border', st.border, 0, 400, 5, SAY.border(st.border))}${slider('Bottom', 'foot', st.foot, 0, 400, 5, SAY.foot(st.foot))}`
    : `<div class="slide">${seg('ratio', RATIOS, st.ratio)}</div>`;
  function build() {
    const keepAt = $$('.scroll,.side', el).map((e) => e.scrollTop);
    const facesAt = $('.faces', el)?.scrollLeft ?? 0;
    if (canvas) {
      panel.innerHTML = `${sizeLine()}${sizing()}${side ? '' : `<div class="scroll">${tray()}</div>`}
        <div class="seg"><button disabled aria-pressed="false">Crop</button><button disabled aria-pressed="false">Perspective</button><button aria-pressed="true">Canvas</button></div>
        <div class="row"><button class="plain" aria-label="Cancel" disabled>${icon('x')}</button><button class="plain" data-reset>Reset</button><span class="grow"></span><button class="go" disabled style="opacity:1">Done</button></div>`;
      if (side) side.innerHTML = tray();
    } else {
      const it = open() ?? st.items[0];
      const card = o.through
        ? `<div class="item open"><div class="head" style="padding-left:12px"><span class="name">${icon('bw')}<span>Black and white</span></span></div><div class="body"><div class="row"><span style="color:var(--accent)">${icon('mask')}</span><b class="grow">Mask: Text</b></div>${seg('flip', [['out', 'Outside the letters'], ['in', 'Inside them']], st.cutFlip ? 'in' : 'out')}</div><div class="body" data-item="${it.id}">${textBody(it, { ...o, fills: false }).replace(/<div class="sw"[\s\S]*$/, '')}</div></div>`
        : `<div class="item open"><div class="head" style="padding-left:12px"><span class="name">${icon('type')}<span>Text</span></span></div>${body(it)}</div>`;
      const h = `<div class="scroll">${card}</div>`;
      if (side) { side.innerHTML = card; panel.innerHTML = '<span class="lab">The film strip</span>'; } else panel.innerHTML = h;
    }
    $$('.scroll,.side', el).forEach((e, i) => (e.scrollTop = keepAt[i] ?? 0));
    const strip = $('.faces', el); if (strip) strip.scrollLeft = facesAt;
  }

  // ---- Changes from the panels ----
  const target = (e) => { const i = e.closest('[data-item]'); return i ? find(+i.dataset.item) : st; };
  function set(e, key, v) {
    if (key === 'bg') st.bg = v; else if (key === 'flip') st.cutFlip = v === 'in';
    else if (['ratio', 'paper', 'border', 'foot'].includes(key)) { st[key] = v; o.sizes === 'B' ? paperSet() : ratioSet(); return show(true); }
    else target(e)[key] = v;
    show();
  }
  el.oninput = (e) => {
    const t = e.target, k = t.dataset.key ?? t.closest('.sw')?.dataset.key; if (!k) return;
    if (t.type === 'range') { t.style.setProperty('--p', ((t.value - t.min) / (t.max - t.min)) * 100 + '%'); $('output', t.parentNode).textContent = SAY[k](t.value); }
    set(t, k, t.type === 'range' ? +t.value : t.value);
    if (k === 'text') { const n = $(`[data-row="${target(t).id}"] .name span`, el); if (n) n.textContent = name(target(t)); }
  };
  el.onchange = (e) => {
    const t = e.target;
    if (t.dataset.hide !== undefined) { st.items.find((i) => i.kind === 'photo').hid = t.checked; show(); }
    if (t.dataset.under !== undefined) { const it = open(); st.items = st.items.filter((i) => i !== it); const at = st.items.findIndex((i) => i.kind === 'photo'); st.items.splice(t.checked ? at + 1 : at, 0, it); build(); show(); }
    if (t.dataset.size) {
      const v = parseFloat(t.value);
      if (v > 0) {
        if (t.dataset.size === 'dpi') st.dpi = clamp(v, 30, 2400);
        else { const px = (v / per()) * st.dpi / K, r = paperOf(st.cv); st.ratio = 'free'; if (t.dataset.size === 'w') { const d = (Math.max(PW, px) - r.w) / 2; st.cv.l += d; st.cv.r += d; } else { const d = (Math.max(PH, px) - r.h) / 2; st.cv.t += d; st.cv.b += d; } }
      }
      t.blur(); build(); show(true);
    }
    if (t.type === 'range' && ['bw'].includes(t.dataset.key)) build();
  };
  el.onclick = (e) => {
    const b = e.target.closest('button'); if (!b || b.disabled) return; const d = b.dataset;
    if (d.v !== undefined) { set(b, b.closest('[data-key]').dataset.key, d.v); return build(); }
    if (d.c) { set(b, b.parentNode.dataset.key, d.c); return build(); }
    if (d.font) { set(b, 'font', d.font); return build(); }
    if (d.pip) { st.pip = { key: d.pip, at: d.pip === 'bg' ? st : target(b) }; say.hidden = false; say.textContent = 'Tap the photo to take its color'; return; }
    if (d.unit !== undefined) { st.unit = st.unit === 'in' ? 'cm' : 'in'; build(); return show(); }
    if (d.reset !== undefined) { mount(el, o); return; }
    if (d.open) { const id = d.open === 'bg' ? 'bg' : +d.open; st.open = st.open === id && o.tray !== 'tiles' ? null : id; build(); return show(); }
    if (d.eye) { const it = find(+d.eye); it.hid = !it.hid; build(); return show(); }
    if (d.del) { st.items = st.items.filter((i) => i.id !== +d.del); st.open = null; build(); return show(); }
    if (d.add) {
      if (d.add === 'text') { const r = paperOf(st.cv); const t = text({ text: 'New text', x: r.x + r.w / 2 - 400, y: PH / 2 - 60, w: 800, align: 'center', size: 100 }); st.items.unshift(t); st.open = t.id; st.arm = null; }
      else st.arm = st.arm === d.add ? null : d.add;
      say.hidden = !st.arm; say.textContent = 'Drag to draw it'; build(); show();
    }
  };
  // Dragging a row over or under another.
  el.onpointerdown = (e) => {
    const g = e.target.closest('[data-grip]'); if (!g) return; e.preventDefault();
    const id = +g.dataset.grip; $(`[data-row="${id}"]`, el).classList.add('held');
    const move = (ev) => {
      const over = $$('[data-row]', el).find((r) => { const b = r.getBoundingClientRect(); return ev.clientY > b.top && ev.clientY < b.bottom; });
      if (!over || +over.dataset.row === id) return;
      const from = st.items.findIndex((i) => i.id === id), to = st.items.findIndex((i) => i.id === +over.dataset.row), b = over.getBoundingClientRect();
      if (to > from ? ev.clientY < b.top + b.height / 2 : ev.clientY > b.top + b.height / 2) return;
      st.items.splice(to, 0, st.items.splice(from, 1)[0]); build(); $(`[data-row="${id}"]`, el).classList.add('held'); show();
    };
    const up = () => { removeEventListener('pointermove', move); removeEventListener('pointerup', up); removeEventListener('pointercancel', up); build(); };
    addEventListener('pointermove', move); addEventListener('pointerup', up); addEventListener('pointercancel', up);
  };

  // ---- The picture under the finger ----
  let drag = null;
  const at = (e) => { const r = cv.getBoundingClientRect(), k = r.width / cv.clientWidth || 1, x = (e.clientX - r.left) / k, y = (e.clientY - r.top) / k; return { x, y, px: (x - view.x) / view.s, py: (y - view.y) / view.s }; };
  stage.onpointerdown = (e) => {
    const p = at(e), near = 22 / view.s; stage.setPointerCapture(e.pointerId);
    if (st.pip) { const d = devicePixelRatio || 1; paint(ctx, st, view); const c = ctx.getImageData(Math.round(p.x * d), Math.round(p.y * d), 1, 1).data; st.pip.at[st.pip.key] = '#' + [0, 1, 2].map((i) => c[i].toString(16).padStart(2, '0')).join(''); st.pip = null; say.hidden = true; build(); return show(); }
    if (st.arm) { const it = { id: uid++, kind: st.arm, x: p.px, y: p.py, w: 1, h: 1, fill: 'color', c: '#d79921', c2: '#b23a2e', bw: 0, bc: '#161616', raw: [[p.px, p.py]] }; if (st.arm === 'loop') it.pts = [[0, 0]]; st.items.unshift(it); st.open = it.id; drag = { draw: it, x: p.px, y: p.py }; return; }
    const it = open();
    if (it && it.kind !== 'photo' && !it.hid) { const r = box(it), hy = it.kind === 'text' ? r.y + r.h / 2 : r.y + r.h; if (Math.hypot(p.px - r.x - r.w, p.py - hy) < near) { drag = { size: it, ...p, w: it.w, h: it.h }; return; } }
    if (canvas) {
      const r = paperOf(st.cv), dx = [Math.abs(p.px - r.x), Math.abs(p.px - r.x - r.w)], dy = [Math.abs(p.py - r.y), Math.abs(p.py - r.y - r.h)];
      const inX = p.px > r.x - near && p.px < r.x + r.w + near, inY = p.py > r.y - near && p.py < r.y + r.h + near, s = [];
      if (inY && dx[0] < near) s.push('l'); else if (inY && dx[1] < near) s.push('r'); if (inX && dy[0] < near) s.push('t'); else if (inX && dy[1] < near) s.push('b');
      if (s.length) { drag = { side: s, ...p, was: { ...st.cv }, border: st.border }; return; }
    }
    const hit = (st.cut ? [st.cut] : st.items).find((i) => { if (i.hid || i.kind === 'photo') return false; const r = box(i), m = i.fill === 'none' ? 16 : 0; const inside = p.px > r.x - m && p.px < r.x + r.w + m && p.py > r.y - m && p.py < r.y + r.h + m; return inside && !(i.fill === 'none' && p.px > r.x + 30 && p.px < r.x + r.w - 30 && p.py > r.y + 30 && p.py < r.y + r.h - 30); });
    if (hit) { if (st.open !== hit.id) { st.open = hit.id; build(); } drag = { move: hit, ...p, ox: hit.x, oy: hit.y }; } else if (canvas && st.open) { st.open = null; build(); }
    show();
  };
  stage.onpointermove = (e) => {
    if (!drag) return; const p = at(e), dx = p.px - (drag.px ?? drag.x), dy = p.py - (drag.py ?? drag.y);
    if (drag.draw) {
      const it = drag.draw;
      if (it.kind === 'loop') { it.raw.push([p.px, p.py]); const xs = it.raw.map((q) => q[0]), ys = it.raw.map((q) => q[1]); it.x = Math.min(...xs); it.y = Math.min(...ys); it.w = Math.max(1, Math.max(...xs) - it.x); it.h = Math.max(1, Math.max(...ys) - it.y); it.pts = it.raw.map(([a, b]) => [(a - it.x) / it.w, (b - it.y) / it.h]); }
      else { it.x = Math.min(drag.x, p.px); it.y = Math.min(drag.y, p.py); it.w = Math.max(1, Math.abs(p.px - drag.x)); it.h = Math.max(1, Math.abs(p.py - drag.y)); }
    } else if (drag.size) { drag.size.w = Math.max(60, drag.w + dx); if (drag.h) drag.size.h = Math.max(20, drag.h + dy); }
    else if (drag.move) {
      const it = drag.move, r = paperOf(st.cv), b = box(it), snap = 10 / view.s; it.x = drag.ox + dx; it.y = drag.oy + dy; guide = [];
      if (Math.abs(it.x + b.w / 2 - r.x - r.w / 2) < snap) { it.x = r.x + r.w / 2 - b.w / 2; guide.push('x'); }
      if (Math.abs(it.y + b.h / 2 - r.y - r.h / 2) < snap) { it.y = r.y + r.h / 2 - b.h / 2; guide.push('y'); }
    } else {
      const c = { ...drag.was }, out = { l: -dx, r: dx, t: -dy, b: dy }, snap = (v) => (v < 12 / view.s ? 0 : v);
      if (o.sizes === 'B') { const d = Math.max(...drag.side.map((s) => out[s])); st.border = Math.round(clamp(drag.border + d, 0, 400)); paperSet(); const i = $('[data-key=border]', el); if (i) { i.value = st.border; i.style.setProperty('--p', st.border / 4 + '%'); $('output', i.parentNode).textContent = st.border; } }
      else if (st.ratio === 'free') { for (const s of drag.side) c[s] = snap(c[s] + out[s]); st.cv = c; }
      else { const m = snap(Math.min(c.l, c.r, c.t, c.b) + Math.max(...drag.side.map((s) => out[s]))); st.cv = { l: m, r: m, t: m, b: m }; ratioSet(); }
      const S = sizes(); say.hidden = false; say.textContent = `${S.w} x ${S.h} ${st.unit}, ${Math.round(st.dpi)} dpi`;
    }
    show();
  };
  stage.onpointerup = stage.onpointercancel = () => {
    if (!drag) return; const d = drag; drag = null; guide = [];
    if (d.draw) { st.arm = null; if (d.draw.w < 25 && d.draw.h < 25) { st.items = st.items.filter((i) => i !== d.draw); st.open = null; } }
    if (!st.pip) say.hidden = true;
    if (d.draw || d.side) build();
    show(!!d.side);
  };
  build(); show(true);
  const me = { el, redraw: () => { if (el.isConnected) show(true); } }; mounted.add(me); return me;
}

// ---- The questions ----
const app = (id, title, words, opt, rec) => ({ id, title, words, opt, rec });
const QS = [
  { n: 'Where do text and shapes live?', why: 'This one shapes the saved file, so it is the one to be sure of. The photo has a word on it; the border has a caption. Try the keys: a black and white step, and a look at what it reaches.', demo: true, opts: [
    { id: 'A', rec: 1, title: 'Two places', words: 'Text from the tool list is a step in the photo: later steps change it, it can be masked, and it stops at the photo\u2019s edge. The Canvas tab\u2019s border, shapes and text come after every step. Where you add it decides. One text card for both.' },
    { id: 'B', title: 'All on the canvas', words: 'Simplest to explain: nothing you add is ever touched by a step. But grain, a look or a mask can never reach the words, so they always sit on top of the photo.' },
    { id: 'C', title: 'All in the steps', words: 'The border is a step too, and later steps work on it. Most freedom, but a look or a vignette added later tints your white border, and every mask has to know where the photo is.' }] },
  { n: 'Setting the canvas size', why: 'Drag the frame\u2019s corners and edges. The size follows, and can be typed; tap in for cm. Straighten has moved into Crop.', opts: [
    app('A', 'Pull the frame out', 'The crop frame goes past the photo, each side on its own. The row of ratios is Crop\u2019s, with Even for the same border all round. Snaps to the photo\u2019s edge. For an exact paper size you type it.', { kind: 'canvas', sizes: 'A', tray: 'rows' }, 1),
    app('B', 'Pick a paper', 'Paper sizes, then Border and extra room at the bottom, with the photo centered. Quick for prints. The dpi changes to suit the paper, and an off-center photo is not possible.', { kind: 'canvas', sizes: 'B', tray: 'rows' })] },
  { n: 'The tray of shapes', why: 'Pick a tool under Add and drag on the picture; tap a shape to change it. Hide the photo to draw under it. On the desktop the tray fills the column that is empty in Crop today.', opts: [
    app('A', 'A list, with the photo in it', 'Drag a row above or below Photo to put it over or under. The eye on Photo hides it. Works the way Steps does; takes more height on a phone.', { kind: 'canvas', sizes: 'A', tray: 'rows' }, 1),
    app('B', 'A row of tiles', 'Shorter, and the options are always in the same place. Over or under is a switch on each shape, and hiding the photo is another. Order among shapes needs one more control.', { kind: 'canvas', sizes: 'A', tray: 'tiles' })] },
  { n: 'The text card', why: 'Type in the card; drag the words on the photo; the dot at the right changes the width. The same card serves the canvas.', opts: [
    app('A', 'Fonts as tiles', 'Your own first word in each font, side by side. You choose by looking. One more row on the card.', { kind: 'text', fonts: 'tiles', fills: true }, 1),
    app('B', 'Fonts in a list', 'One line high, and fine with thirty fonts. You choose by name, and see the font only once it is on the photo.', { kind: 'text', fonts: 'list', fills: true })] },
  { n: 'The photo through the letters', why: 'Two ways to do it, and they answer different needs.', opts: [
    app('A', 'On the text card', 'Color, Invert or Darken, one tap. Only these three.', { kind: 'text', fonts: 'tiles', fills: true, invert: true }),
    app('B', 'Letters as a mask', 'Text becomes a kind of mask part, beside Brush and Ellipse, so any step, group or look works through it. Here: black and white, except in the letters. More taps for a plain invert.', { kind: 'text', fonts: 'tiles', through: true }),
    { id: 'C', rec: 1, title: 'Both', words: 'The card for the quick ones, the mask part for the rest. The two share one text engine, so the second costs little once the first is built. The mask part starts in glitchRx\u2019s engine, so glitchRx is built first either way.' }] },
  { n: 'How much Markdown?', md: true, opts: [
    { id: 'A', rec: 1, title: 'The basics', words: 'Bold, italic, three sizes of heading, bulleted and numbered lists.', table: [['**bold**', 'Bold'], ['*italic*', 'Italic'], ['# Title', 'Heading; ## and ### are smaller'], ['- item', 'Bulleted list'], ['1. item', 'Numbered list']] },
    { id: 'B', title: 'And quotes and lines', words: 'The basics, plus a bar beside a quote and a line across. Both can also be drawn as shapes.', more: true, table: [['> quote', 'A bar down the side'], ['---', 'A line across']] }] },
  { n: 'Which fonts?', faces: true, why: 'Tap the ones to keep. photoRx has the first ten already, for the contact sheet; the ones marked new would be added. All are free and open. Bold and italic would need their own files; here the browser fakes them.' },
];
let picks = store('picks') ?? {};
let kept = picks.fonts ?? START.slice();
const MD = '# Field notes\nThe water was **cold** and *very* still.\n\n- one heron\n- two boats\n\n1. coffee\n2. swim\n\n> No hurry.\n---\nKoocanusa';

function render() {
  mounted.clear(); document.documentElement.dataset.device = device;
  $('#qs').innerHTML = QS.map((q, i) => `<section><h2>${i + 1}. ${q.n}</h2>${q.why ? `<p>${q.why}</p>` : ''}
    ${q.demo ? '<div class="cmd"><button class="key" data-demo="bw" aria-pressed="true">Black and white step</button><button class="key" data-demo="frame" aria-pressed="true">Border</button></div>' : ''}
    ${q.md ? `<p>Type here; both change.</p><textarea class="box" id="md" rows="11" spellcheck="false" aria-label="Markdown to try">${esc(MD)}</textarea>` : ''}
    ${q.faces ? `<input class="box" id="sample" value="Slow water" aria-label="Words to try the fonts with" style="width:100%;max-width:420px"><div class="faceGrid"></div>` : ''}
    <div class="opts ${q.opts?.some((o) => o.opt) ? 'apps' : ''}">${(q.opts ?? []).map((o) => `<div class="opt ${o.rec ? 'rec' : ''}" data-q="${i}" data-o="${o.id}"><h3>${o.id}. ${o.title}${o.rec ? '<span class="tag">Recommended</span>' : ''}</h3><p>${o.words}</p>
      ${o.table ? `<table>${o.table.map(([a, b]) => `<tr><td>${esc(a)}</td><td>${b}</td></tr>`).join('')}</table>` : ''}
      ${o.opt ? `<div class="fit"><div class="dev ${device}"></div></div>` : q.demo || q.md ? '<div class="demo"><canvas></canvas></div>' : ''}
      <button class="pick" aria-pressed="${picks[i] === o.id}">${picks[i] === o.id ? 'Picked' : 'Pick'} ${o.id}</button></div>`).join('')}</div>
    <input class="box note" data-note="${i}" placeholder="Anything to change?" aria-label="Note on question ${i + 1}" value="${esc(picks['n' + i] ?? '')}"></section>`).join('');
  $$('.opt .dev').forEach((d) => { const w = d.closest('.opt'); mount(d, QS[w.dataset.q].opts.find((o) => o.id === w.dataset.o).opt); });
  $$('.cmd .key').forEach((k) => (k.onclick = () => { k.setAttribute('aria-pressed', k.getAttribute('aria-pressed') !== 'true'); demos(); }));
  $('#md').oninput = marks; $('#sample').oninput = faceGrid;
  fitAll(); demos(); marks(); faceGrid(); count();
}
const on = (k) => $(`[data-demo=${k}]`).getAttribute('aria-pressed') === 'true';
/** Question 1: the same picture, with a step that reaches different things. */
function demos() {
  $$('.opt[data-q="0"]').forEach((el) => {
    const id = el.dataset.o, m = on('frame') ? 130 : 0, cv = $('canvas', el), ctx = cv.getContext('2d'), [w, h] = sized(cv);
    const st = { cv: { l: m, r: m, t: m, b: m && 270 }, bg: '#e9cf9c', bw: on('bw') && id !== 'C', bwAll: on('bw') && id === 'C',
      items: [...(m ? [text({ x: 0, y: 1075, w: 1500, text: 'Postcard no. 4', font: 'Special Elite', size: 84, c: '#b23a2e', align: 'center' })] : []), text({ x: 80, y: 60, w: 1340, text: 'GONE\nSWIMMING', font: 'Anton', size: 190, lh: 1.1, c: '#f0b429', inside: id === 'A' }), { id: 0, kind: 'photo' }] };
    const r = paperOf(st.cv), s = Math.min((w - 28) / r.w, (h - 28) / r.h);
    paint(ctx, st, { s, x: (w - r.w * s) / 2 - r.x * s, y: (h - r.h * s) / 2 - r.y * s });
  });
}
function marks() {
  $$('.opt[data-q="5"]').forEach((el) => {
    const cv = $('canvas', el), ctx = cv.getContext('2d'), [w, h] = sized(cv), more = el.dataset.o === 'B';
    const st = { cv: { l: 0, r: 0, t: 0, b: 125 }, bg: '#f2ead6', items: [text({ x: 90, y: 60, w: 1320, text: $('#md').value, font: 'EB Garamond', size: 74, lh: 1.12, c: '#161616', more })] };
    const s = Math.min(w / PW, h / 1125); paint(ctx, st, { s, x: (w - PW * s) / 2, y: 0 });
  });
}
function faceGrid() {
  const s = $('#sample').value || 'Slow water', kinds = [...new Set(FONTS.map((f) => f.kind))];
  $('.faceGrid').innerHTML = kinds.flatMap((k) => FONTS.filter((f) => f.kind === k && !f.gone)).map((f) => `<button class="face" data-f="${f.name}" aria-pressed="${kept.includes(f.name)}"><b style="font-family:${css(f.name)}">${esc(s)}</b><small>${f.name} \u00b7 ${f.kind}${f.fresh ? ' \u00b7 <i>new</i>' : ''}</small></button>`).join('');
}
/** A desktop is drawn at its own size and scaled to the column. */
function fitAll() { $$('.fit').forEach((f) => { const d = $('.dev', f), desk = d.classList.contains('desk'), k = desk ? Math.min(1, (f.clientWidth - 8) / 1240) : 1; d.style.transform = k < 1 ? `scale(${k})` : ''; f.style.height = desk ? 740 * k + 8 + 'px' : ''; }); }
const asked = QS.filter((q) => q.opts).length;
function count() { $('#count').textContent = `${QS.filter((q, i) => q.opts && picks[i]).length} of ${asked} picked, ${kept.length} fonts`; }
document.addEventListener('click', (e) => {
  const p = e.target.closest('.pick'), f = e.target.closest('.face');
  if (p) { const { q, o } = p.closest('.opt').dataset; picks[q] = picks[q] === o ? undefined : o; $$(`.opt[data-q="${q}"] .pick`).forEach((b) => { const id = b.closest('.opt').dataset.o, is = picks[q] === id; b.setAttribute('aria-pressed', is); b.textContent = `${is ? 'Picked' : 'Pick'} ${id}`; }); }
  else if (f) { const n = f.dataset.f; kept = kept.includes(n) ? kept.filter((x) => x !== n) : [...kept, n]; picks.fonts = kept; f.setAttribute('aria-pressed', kept.includes(n)); }
  else return;
  store('picks', picks); count();
});
document.addEventListener('input', (e) => { const n = e.target.dataset.note; if (n) { picks['n' + n] = e.target.value; store('picks', picks); } });
$('#copy').onclick = async () => {
  const t = 'Text and canvas:\n' + QS.map((q, i) => `${i + 1}. ${q.n} ${q.faces ? kept.join(', ') : picks[i] ?? 'not picked'}${picks['n' + i] ? ` (${picks['n' + i]})` : ''}`).join('\n');
  // Plain HTTP on the LAN has no clipboard API: the old way then.
  let ok = false; try { await navigator.clipboard.writeText(t); ok = true; } catch { const a = Object.assign(document.createElement('textarea'), { value: t }); document.body.append(a); a.select(); ok = document.execCommand('copy'); a.remove(); }
  $('#copy').textContent = ok ? 'Copied' : 'Copy failed'; setTimeout(() => ($('#copy').textContent = 'Copy my picks'), 1800);
};
const press = (box, v) => $$('button', box).forEach((b) => b.setAttribute('aria-pressed', b.dataset.v === v));
$('#photos').innerHTML = PHOTOS.map(([n, l]) => `<button data-v="${n}" aria-label="${l}" title="${l}"><img src="img/${n}.webp" alt=""></button>`).join('');
$('#device').onclick = (e) => { const v = e.target.dataset.v; if (v) { device = v; store('device', v); press($('#device'), v); render(); } };
$('#theme').onclick = (e) => { const v = e.target.dataset.v; if (v) { document.documentElement.dataset.theme = v; press($('#theme'), v); try { localStorage.setItem('photorx-tc-theme', v); } catch {} mounted.forEach((m) => m.redraw()); } };
$('#photos').onclick = (e) => { const b = e.target.closest('button'); if (b) { photo = b.dataset.v; press($('#photos'), photo); mounted.forEach((m) => m.redraw()); demos(); } };
press($('#device'), device); press($('#theme'), document.documentElement.dataset.theme); press($('#photos'), photo);
let wide = innerWidth;
addEventListener('resize', () => { if (innerWidth === wide) return; wide = innerWidth; fitAll(); mounted.forEach((m) => m.redraw()); demos(); marks(); });
document.addEventListener('touchstart', () => {}, { passive: true }); // iOS shows :active only then
Promise.all([picsReady, fontsReady]).then(render);
