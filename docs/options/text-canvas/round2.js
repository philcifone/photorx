// Round two's mockups and questions, drawn with draw.js: sizing the canvas as a mode, the
// fonts in categories, and a step through letters.

// ---- The fonts, by category ----
const TECH = [['Audiowide', 'Audiowide-Regular.ttf'], ['VT323', 'VT323-Regular.ttf'], ['Share Tech Mono', 'ShareTechMono-Regular.ttf'], ['Orbitron', 'Orbitron.ttf'], ['Major Mono', 'MajorMonoDisplay-Regular.ttf'], ['Silkscreen', 'Silkscreen-Regular.ttf']]
  .map(([name, f]) => ({ name, url: NEW + f }));
const CATS = [
  ['Serif', ['Young Serif', 'EB Garamond', 'Libre Baskerville', 'Source Serif', 'Fraunces']],
  ['Sans', ['Outfit', 'Inter', 'Work Sans']],
  ['Poster', ['Anton', 'Bebas Neue', 'Archivo Black', 'Abril Fatface', 'Monoton']],
  ['Hand', ['Permanent Marker', 'Caveat Brush']],
  ['Typed', ['Courier Prime', 'Special Elite']],
  ['Tech', TECH.map((f) => f.name)],
];
const catOf = (font) => CATS.find(([, l]) => l.includes(font))?.[0] ?? 'Serif';

let picks = store('r2') ?? {};
let kept = picks.tech ?? TECH.map((f) => f.name);
/** A category's fonts, less the techy ones not kept. */
const inCat = (cat) => CATS.find(([c]) => c === cat)[1].filter((n) => cat !== 'Tech' || kept.includes(n));

// ---- Pieces of the panels, in the app's classes ----
const COLORS = ['#ffffff', '#f2ead6', '#161616', '#b23a2e', '#d79921', '#4f6b4a', '#3f6f8f'];
const swatches = (key, v) => `<div class="sw" data-key="${key}">${COLORS.map((c) => `<button data-c="${c}" style="background:${c}" aria-label="${c}" aria-pressed="${c === v}"></button>`).join('')}<input type="color" value="${v}" aria-label="Any color"></div>`;
const slider = (name, key, v, min, max, step) => `<label class="sl"><span>${name}</span><input type="range" data-key="${key}" min="${min}" max="${max}" step="${step}" value="${v}" style="--pct:${((v - min) / (max - min)) * 100}%"><output>${SAY[key](v)}</output></label>`;
const seg = (key, list, v, off) => `<div class="segmented" data-key="${key}">${list.map(([k, l, say]) => `<button data-v="${k}" class="${k === v ? 'on' : ''}" aria-pressed="${k === v}" ${say ? `aria-label="${say}"` : ''} ${off ? 'disabled' : ''}>${l}</button>`).join('')}</div>`;
const led = (attr, on, label) => `<button class="raised hk ${on ? 'lit' : ''}" role="switch" aria-checked="${on}" aria-label="${esc(label)}" ${attr}><i class="led"></i></button>`;
const SAY = { size: (v) => Math.round(v / 10), lh: (v) => (+v).toFixed(2), bw: (v) => Math.round(v), ev: (v) => (v > 0 ? '+' : '') + (+v).toFixed(1) };
const ALIGN = ['left', 'center', 'right', 'full'].map((a) => [a, icon(a), a]);
const RATIOS = [['free', 'Free'], ['even', 'Even'], ['1:1', '1:1'], ['5:4', '5:4'], ['4:3', '4:3'], ['3:2', '3:2'], ['7:5', '7:5']];
const STEPS = { bw: 'Black and white', ev: 'Exposure', flip: 'Curves' };

/** The fonts: `two` rows (categories over their fonts), or one that goes in and out. */
function faces(it, how, cat) {
  const word = (it.text.replace(/[#*>\-]/g, '').trim().split(/\s+/)[0] || 'Text').slice(0, 9);
  const cards = (big) => `<div class="faces cats ${big ? 'big' : ''}" role="group" aria-label="Kinds of font">${CATS.filter(([c]) => inCat(c).length).map(([c]) => { const own = catOf(it.font) === c, f = own ? it.font : inCat(c)[0]; return `<button class="raised ${c === cat || (big && own) ? 'on' : ''}" data-cat="${c}" aria-pressed="${c === cat}"><b style="font-family:${css(f)}">${c}</b>${big ? `<small>${own ? it.font : inCat(c).length + ' fonts'}</small>` : ''}</button>`; }).join('')}</div>`;
  const tiles = (back) => `<div class="faces list" role="group" aria-label="Font">${back ? `<button class="raised back" data-cat="" aria-label="All kinds">${icon('chev')}</button>` : ''}${inCat(cat).map((n) => `<button class="raised ${n === it.font ? 'on' : ''}" data-font="${n}" aria-pressed="${n === it.font}"><b style="font-family:${css(n)}">${esc(word)}</b><small>${n}</small></button>`).join('')}</div>`;
  if (how === 'one') return cat ? tiles(true) : cards(true);
  return cards(false) + tiles(false);
}

// ---- The editor ----
let uid = 1;
const text = (o) => ({ id: uid++, kind: 'text', x: 200, y: 300, w: 1100, text: 'Text', font: 'Young Serif', size: 110, lh: 1.2, align: 'left', fill: 'color', c: '#ffffff', ...o });
const mounted = new Set();
const lay = document.createElement('canvas').getContext('2d'), words2 = document.createElement('canvas').getContext('2d');

/** A step on the photo, through the letters or everywhere but them. Blend modes only: Safari's canvas has no filters. */
function through(ctx, st) {
  for (const c of [lay, words2]) { c.canvas.width = PW; c.canvas.height = PH; }
  const p = pics[photo]; if (!p) return;
  lay.drawImage(p, 0, 0, PW, PH);
  if (st.step === 'bw') gray(lay, { x: 0, y: 0, w: PW, h: PH });
  if (st.step === 'flip') { lay.globalCompositeOperation = 'difference'; lay.fillStyle = '#fff'; lay.fillRect(0, 0, PW, PH); }
  if (st.step === 'ev') {
    let more = 2 ** (st.ev / 2.2); // near enough to stops, on values as displayed
    if (more < 1) { lay.globalCompositeOperation = 'multiply'; lay.fillStyle = `rgb(${[1, 1, 1].map(() => Math.round(more * 255)).join(' ')})`; lay.fillRect(0, 0, PW, PH); }
    else { lay.globalCompositeOperation = 'lighter'; for (more -= 1; more > 0; more -= 1) { lay.globalAlpha = Math.min(1, more); lay.drawImage(p, 0, 0, PW, PH); } lay.globalAlpha = 1; }
  }
  letters(words2, st.cut);
  lay.globalCompositeOperation = st.side === 'in' ? 'destination-in' : 'destination-out';
  lay.drawImage(words2.canvas, 0, 0); lay.globalCompositeOperation = 'source-over';
  ctx.drawImage(lay.canvas, 0, 0);
}

function mount(el, o) {
  const canvas = o.kind === 'canvas', ph = { id: uid++, kind: 'photo' };
  const st = canvas
    ? { cv: { l: 110, t: 110, r: 110, b: 250 }, bg: '#f2ead6', dpi: 600, unit: 'in', ratio: 'free', sizing: false, open: null, arm: null,
        items: [text({ x: 0, y: 1040, w: 1500, text: 'Lake Koocanusa, July 2022', font: 'Courier Prime', size: 54, c: '#161616', align: 'center' }), ph, { id: uid++, kind: 'rect', x: -45, y: -45, w: 1590, h: 1090, fill: 'none', c: '#d79921', c2: '#b23a2e', bw: 5, bc: '#161616' }] }
    : { cv: { l: 0, t: 0, r: 0, b: 0 }, bg: '#000', items: [ph] };
  if (!canvas) {
    const t = o.kind === 'mask' ? text({ x: 90, y: 270, w: 1320, text: 'KEEP', font: 'Anton', size: 520, lh: 1, align: 'center' }) : text({ x: 90, y: 90, w: 1320, text: '# Slow water\nThe lake, *late July*, before anyone was up.', size: 88 });
    if (o.kind === 'mask') { Object.assign(st, { cut: t, step: 'bw', side: 'out', ev: -2, on: true }); st.through = (c) => st.on && through(c, st); } else st.items.unshift(t);
    st.open = t.id; st.cat = o.faces === 'one' ? '' : catOf(t.font);
  }
  el.innerHTML = `<div class="stage"><canvas></canvas><div class="say" hidden></div></div><div class="panel"></div>${device === 'desk' ? '<div class="side"></div>' : ''}`;
  const stage = $('.stage', el), cv = $('canvas', el), ctx = cv.getContext('2d'), panel = $('.panel', el), side = $('.side', el), say = $('.say', el);
  let view = { s: 1, x: 0, y: 0 }, base = 1, guide = [];
  const find = (id) => (st.cut?.id === id ? st.cut : st.items.find((i) => i.id === id)), open = () => find(st.open);

  function fit() {
    const [w, h] = sized(cv), r = paperOf(st.cv), pad = canvas ? 34 : 14, s = Math.min((w - 2 * pad) / r.w, (h - 2 * pad) / r.h);
    base = s; view = { s, x: (w - r.w * s) / 2 - r.x * s, y: (h - r.h * s) / 2 - r.y * s };
  }
  function show(refit) {
    if (refit) fit(); else sized(cv);
    paint(ctx, st, view);
    const d = devicePixelRatio || 1; ctx.setTransform(d, 0, 0, d, 0, 0);
    const X = (x) => view.x + x * view.s, Y = (y) => view.y + y * view.s, r = paperOf(st.cv);
    if (st.sizing) { // The crop frame, only while the size is being set.
      const [a, b, c, e] = [X(r.x), Y(r.y), X(r.x + r.w), Y(r.y + r.h)], [mx, my] = [(a + c) / 2, (b + e) / 2], L = 18;
      const lines = () => { ctx.beginPath(); for (const [x, y, dx, dy] of [[a, b, 1, 1], [c, b, -1, 1], [a, e, 1, -1], [c, e, -1, -1]]) { ctx.moveTo(x + dx * L, y); ctx.lineTo(x, y); ctx.lineTo(x, y + dy * L); } for (const y of [b, e]) { ctx.moveTo(mx - 12, y); ctx.lineTo(mx + 12, y); } for (const x of [a, c]) { ctx.moveTo(x, my - 12); ctx.lineTo(x, my + 12); } ctx.stroke(); };
      ctx.strokeStyle = 'rgb(0 0 0/.45)'; ctx.lineWidth = 6; lines(); ctx.strokeStyle = '#fff'; ctx.lineWidth = 1; ctx.strokeRect(a, b, c - a, e - b); ctx.lineWidth = 4; lines();
    }
    const it = open();
    if (it && it.kind !== 'photo' && !it.hid && !st.sizing) {
      const q = box(it);
      for (const [col, wd, dash] of [['rgb(0 0 0/.6)', 3, []], ['#fff', 1.2, [5, 4]]]) { ctx.strokeStyle = col; ctx.lineWidth = wd; ctx.setLineDash(dash); ctx.strokeRect(X(q.x), Y(q.y), q.w * view.s, q.h * view.s); }
      ctx.setLineDash([]); ctx.fillStyle = '#fff'; ctx.strokeStyle = getComputedStyle(document.documentElement).getPropertyValue('--accent'); ctx.lineWidth = 2.5;
      ctx.beginPath(); ctx.arc(X(q.x + q.w), Y(it.kind === 'text' ? q.y + q.h / 2 : q.y + q.h), 8, 0, 7); ctx.fill(); ctx.stroke();
    }
    if (guide.length) { ctx.strokeStyle = '#d79921'; ctx.lineWidth = 1.5; ctx.beginPath(); if (guide.includes('x')) { ctx.moveTo(X(r.x + r.w / 2), Y(r.y)); ctx.lineTo(X(r.x + r.w / 2), Y(r.y + r.h)); } if (guide.includes('y')) { ctx.moveTo(X(r.x), Y(r.y + r.h / 2)); ctx.lineTo(X(r.x + r.w), Y(r.y + r.h / 2)); } ctx.stroke(); }
    if (canvas) { const S = sizes(); for (const [q, v] of [['w', S.w], ['h', S.h], ['dpi', Math.round(st.dpi)]]) { const i = $(`[data-size=${q}]`, el); if (i && i !== document.activeElement) i.value = v; } }
  }
  const tell = (t) => { say.hidden = !t; say.textContent = t; };
  const per = () => (st.unit === 'cm' ? 2.54 : 1);
  const sizes = () => { const r = paperOf(st.cv), f = (n) => String(+(((n * K) / st.dpi) * per()).toFixed(2)); return { w: f(r.w), h: f(r.h) }; };
  const tellSize = () => { const S = sizes(); tell(`${S.w} x ${S.h} ${st.unit}, ${Math.round(st.dpi)} dpi`); };
  function ratioSet() {
    if (st.ratio === 'free') return; const c = st.cv, m = Math.max(0, Math.min(c.l, c.r, c.t, c.b));
    if (st.ratio === 'even') { st.cv = { l: m, r: m, t: m, b: m }; return; }
    const [a, b] = st.ratio.split(':').map(Number), R = a / b, w = Math.max(PW + 2 * m, (PH + 2 * m) * R), h = w / R;
    st.cv = { l: (w - PW) / 2, r: (w - PW) / 2, t: (h - PH) / 2, b: (h - PH) / 2 };
  }
  /** The photo on the paper: `k` times as big, and moved by a share of the paper. The printed size holds, so the dpi gives. */
  function place(was, k, mx, my) {
    const c = was.cv, W = PW + c.l + c.r, H = PH + c.t + c.b, z = clamp(k, 0.1 * (W / PW), Math.min(W / PW, H / PH)), w = W / z, h = H / z;
    const put = (lead, len, full, now, move) => { let f = (lead + len / 2) / full + move; if (Math.abs(f - 0.5) < 0.012) f = 0.5; const v = clamp(f * now - len / 2, 0, now - len); return [v, now - len - v]; };
    const [l, r] = put(c.l, PW, W, w, mx), [t, b] = put(c.t, PH, H, h, my);
    st.cv = { l, r, t, b }; st.dpi = (was.dpi * w) / W; if (st.ratio === 'even') st.ratio = 'free';
    guide = [Math.abs(l - r) < 1 && 'x', Math.abs(t - b) < 1 && 'y'].filter(Boolean);
  }

  // ---- Panels ----
  const NAME = { rect: 'Rectangle', ellipse: 'Ellipse', loop: 'Loop', photo: 'Photo' };
  const name = (it) => (it.kind === 'text' ? it.text.replace(/[#*>]/g, '').trim().split('\n')[0] || 'Text' : NAME[it.kind]);
  const pic = (it) => icon(it.kind === 'text' ? 'type' : it.kind === 'photo' ? 'image' : it.kind);
  const textBody = (it, color) => `<textarea data-key="text" aria-label="Text" spellcheck="false">${esc(it.text)}</textarea>${faces(it, o.faces ?? 'two', st.cat ?? catOf(it.font))}${slider('Size', 'size', it.size, 20, 700, 2)}${slider('Spacing', 'lh', it.lh, 0.8, 2.2, 0.05)}${seg('align', ALIGN, it.align)}${color ? swatches('c', it.c) : ''}`;
  const shapeBody = (it) => `${seg('fill', [['none', 'No fill'], ['color', 'Color'], ['gradient', 'Gradient']], it.fill)}${it.fill !== 'none' ? swatches('c', it.c) : ''}${it.fill === 'gradient' ? swatches('c2', it.c2) : ''}${slider('Border', 'bw', it.bw, 0, 60, 1)}${it.bw ? swatches('bc', it.bc) : ''}`;
  const body = (it) => `<div class="body" data-item="${it.id}">${it.kind === 'text' ? textBody(it, true) : shapeBody(it)}</div>`;
  const tray = () => `<div class="row adds"><span class="lab grow">Add</span>${[['rect', 'Rectangle'], ['ellipse', 'Ellipse'], ['loop', 'Loop'], ['text', 'Text']].map(([k, l]) => `<button class="raised glow ${st.arm === k ? 'lit' : ''}" data-add="${k}" aria-label="${l}" title="${l}" aria-pressed="${st.arm === k}">${icon(k === 'text' ? 'type' : k)}</button>`).join('')}</div>`
    + st.items.map((it) => { const mine = it.id === st.open && it.kind !== 'photo'; return `<div class="item ${it.hid ? 'hid' : ''}" data-row="${it.id}"><div class="head"><span class="grip" data-grip="${it.id}" title="Drag over or under">${icon('grip')}</span><button class="name" data-open="${it.id}">${pic(it)}<span>${esc(name(it))}</span></button>${mine ? `<button class="bare red" data-del="${it.id}" aria-label="Delete ${esc(name(it))}">${icon('trash')}</button>` : ''}${led(`data-eye="${it.id}"`, !it.hid, 'Show ' + name(it))}</div>${mine ? body(it) : ''}</div>`; }).join('')
    + `<div class="item"><div class="head"><span class="grip none"></span><button class="name" data-open="bg">${icon('paper')}<span>Background</span></button><span class="dot" style="background:${st.bg}"></span></div>${st.open === 'bg' ? `<div class="body">${swatches('bg', st.bg)}</div>` : ''}</div>`;
  const fields = (off) => { const S = sizes(), d = off ? 'disabled' : ''; return `<input type="text" data-size="w" inputmode="decimal" value="${S.w}" aria-label="Width" ${d}><span>x</span><input type="text" data-size="h" inputmode="decimal" value="${S.h}" aria-label="Height" ${d}><button class="unit" data-unit title="Inches or centimeters">${st.unit}</button><span class="grow"></span><input type="text" data-size="dpi" inputmode="numeric" value="${Math.round(st.dpi)}" aria-label="Dots per inch" ${d}><span>dpi</span>`; };
  const ratios = (off) => `<div class="slide">${seg('ratio', RATIOS, st.ratio, off)}</div>`;
  const tabs = '<div class="segmented"><button disabled>Crop</button><button disabled>Perspective</button><button class="on" aria-pressed="true">Canvas</button></div>';
  const done = `<div class="row"><button class="bare" aria-label="Cancel" disabled>${icon('x')}</button><button class="bare" data-reset style="padding:0 6px">Reset</button><span class="grow"></span><button class="button primary" disabled style="opacity:1">Done</button></div>`;
  const trayBox = () => (side ? '' : `<div class="scroll">${tray()}</div>`);

  function build() {
    const tops = $$('.scroll,.side', el).map((e) => e.scrollTop), lefts = Object.fromEntries($$('.faces', el).map((e) => [e.classList.contains('cats') ? 'c' : 'l' + st.wasCat, e.scrollLeft]));
    if (canvas) {
      if (o.size === 'A') panel.innerHTML = `<div class="size"><button class="raised sizeKey ${st.sizing ? 'lit' : ''}" data-sizing role="switch" aria-checked="${st.sizing}"><i class="led"></i>Size</button><span class="grow"></span>${fields(!st.sizing)}</div>${ratios(!st.sizing)}${trayBox()}${tabs}${done}`;
      else if (st.sizing) panel.innerHTML = `<div class="size">${fields()}</div>${ratios()}<div class="row"><button class="bare" data-back aria-label="Put the size back">${icon('x')}</button><span class="grow" style="text-align:center;font-size:.85rem;color:var(--fg-dim)">Canvas size</span><button class="button primary" data-sizing>Set</button></div>`;
      else { const S = sizes(); panel.innerHTML = `<button class="raised sizeKey wide" data-sizing><i class="led"></i><b>Size</b><span class="grow"></span><span class="num">${S.w} x ${S.h} ${st.unit}, ${Math.round(st.dpi)} dpi</span></button>${trayBox()}${tabs}${done}`; }
      if (side) { side.innerHTML = tray(); side.classList.toggle('rest', st.sizing && o.size === 'B'); }
    } else {
      const it = open(), mask = o.kind === 'mask';
      const card = mask
        ? `<div class="item"><div class="head" style="padding-left:14px"><span class="name">${icon('bw')}<span>${STEPS[st.step]}</span></span>${led('data-on', st.on, 'Enabled')}</div>
          <div class="body">${st.step === 'ev' ? slider('Exposure', 'ev', st.ev, -4, 3, 0.1) : ''}<div class="row"><span style="color:var(--accent)">${icon('mask')}</span><span class="grow">Mask</span></div>
          <div class="maskKeys">${[['pip', 'Brush'], ['ellipse', 'Ellipse'], ['rect', 'Gradient'], ['loop', 'Loop'], ['type', 'Letters']].map(([k, l]) => `<button class="raised glow ${k === 'type' ? 'lit' : ''}" aria-label="${l}" title="${l}" ${k === 'type' ? '' : 'disabled'}>${icon(k)}</button>`).join('')}</div>${seg('side', [['in', 'In the letters'], ['out', 'Around them']], st.side)}</div>
          <div class="body" data-item="${it.id}">${textBody(it, false)}</div></div>`
        : `<div class="item"><div class="head" style="padding-left:14px"><span class="name">${icon('type')}<span>Text</span></span>${led(`data-eye="${it.id}"`, !it.hid, 'Enabled')}</div>${body(it)}</div>`;
      if (side) { side.innerHTML = card; panel.innerHTML = '<span class="lab">The film strip</span>'; } else panel.innerHTML = `<div class="scroll">${card}</div>`;
    }
    $$('.scroll,.side', el).forEach((e, i) => (e.scrollTop = tops[i] ?? 0));
    st.wasCat = st.cat ?? (open()?.font && catOf(open().font));
    $$('.faces', el).forEach((e) => (e.scrollLeft = lefts[e.classList.contains('cats') ? 'c' : 'l' + st.wasCat] ?? 0));
  }

  // ---- Changes from the panels ----
  const target = (e) => { const i = e.closest('[data-item]'); return i ? find(+i.dataset.item) : st; };
  function set(e, key, v) { target(e)[key] = v; if (key === 'ratio') { ratioSet(); return show(true); } show(); }
  function sizing(on) { st.sizing = on; st.arm = null; if (on) { st.open = null; st.was = { cv: { ...st.cv }, dpi: st.dpi, ratio: st.ratio }; } tell(''); build(); show(true); }
  el.oninput = (e) => {
    const t = e.target, k = t.dataset.key ?? t.closest('.sw')?.dataset.key; if (!k) return;
    if (t.type === 'range') { t.style.setProperty('--pct', ((t.value - t.min) / (t.max - t.min)) * 100 + '%'); $('output', t.parentNode).textContent = SAY[k](+t.value); }
    set(t, k, t.type === 'range' ? +t.value : t.value);
    if (k === 'text') { const n = $(`[data-row="${target(t).id}"] .name span`, el); if (n) n.textContent = name(target(t)); }
  };
  el.onchange = (e) => {
    const t = e.target, q = t.dataset.size;
    if (q) {
      const v = parseFloat(t.value);
      if (v > 0 && q === 'dpi') st.dpi = clamp(v, 30, 2400);
      else if (v > 0) { const px = ((v / per()) * st.dpi) / K, r = paperOf(st.cv), [a, b, now, min] = q === 'w' ? ['l', 'r', r.w, PW] : ['t', 'b', r.h, PH]; st.ratio = 'free'; const d = Math.max(min, px) - now, all = st.cv[a] + st.cv[b], share = all ? st.cv[a] / all : 0.5; st.cv[a] += d * share; st.cv[b] += d * (1 - share); }
      t.blur(); build(); show(true);
    }
    if (t.dataset.key === 'bw') build();
  };
  el.onclick = (e) => {
    const b = e.target.closest('button'); if (!b || b.disabled) return; const d = b.dataset;
    if (d.v !== undefined) { set(b, b.closest('[data-key]').dataset.key, d.v); return build(); }
    if (d.c) { set(b, b.parentNode.dataset.key, d.c); return build(); }
    if (d.cat !== undefined) { st.cat = d.cat; return build(); }
    if (d.font) { set(b, 'font', d.font); return build(); }
    if (d.unit !== undefined) { st.unit = st.unit === 'in' ? 'cm' : 'in'; build(); return show(); }
    if (d.sizing !== undefined) return sizing(!st.sizing);
    if (d.back !== undefined) { Object.assign(st, st.was); return sizing(false); }
    // With no border there is nothing else to do yet: sizing starts lit.
    if (d.reset !== undefined) { st.cv = { l: 0, t: 0, r: 0, b: 0 }; st.dpi = 600; st.ratio = 'free'; st.items = [st.items.find((i) => i.kind === 'photo')]; st.items[0].hid = false; return sizing(true); }
    if (d.on !== undefined) { st.on = !st.on; build(); return show(); }
    if (d.open) { const id = d.open === 'bg' ? 'bg' : +d.open; st.open = st.open === id ? null : id; delete st.cat; if (st.sizing) { const now = st.open; sizing(false); st.open = now; } build(); return show(); }
    if (d.eye) { const it = find(+d.eye); it.hid = !it.hid; build(); return show(); }
    if (d.del) { st.items = st.items.filter((i) => i.id !== +d.del); st.open = null; build(); return show(); }
    if (d.add) {
      if (st.sizing) sizing(false);
      delete st.cat;
      if (d.add === 'text') { const r = paperOf(st.cv), t = text({ text: 'New text', x: r.x + r.w / 2 - 400, y: PH / 2 - 60, w: 800, align: 'center', size: 100 }); st.items.unshift(t); st.open = t.id; st.arm = null; }
      else st.arm = st.arm === d.add ? null : d.add;
      tell(st.arm ? 'Drag to draw it' : ''); build(); show();
    }
  };
  // Dragging a row over or under another.
  el.onpointerdown = (e) => {
    const g = e.target.closest('[data-grip]'); if (!g) return; e.preventDefault();
    const id = +g.dataset.grip, hold = () => $(`[data-row="${id}"]`, el).classList.add('held'); hold();
    const move = (ev) => {
      const over = $$('[data-row]', el).find((r) => { const b = r.getBoundingClientRect(); return ev.clientY > b.top && ev.clientY < b.bottom; });
      if (!over || +over.dataset.row === id) return;
      const from = st.items.findIndex((i) => i.id === id), to = st.items.findIndex((i) => i.id === +over.dataset.row), b = over.getBoundingClientRect();
      if (to > from ? ev.clientY < b.top + b.height / 2 : ev.clientY > b.top + b.height / 2) return;
      st.items.splice(to, 0, st.items.splice(from, 1)[0]); build(); hold(); show();
    };
    const up = () => { removeEventListener('pointermove', move); removeEventListener('pointerup', up); removeEventListener('pointercancel', up); build(); };
    addEventListener('pointermove', move); addEventListener('pointerup', up); addEventListener('pointercancel', up);
  };

  // ---- The picture under the fingers ----
  const down = new Map(); let drag = null, pinch = null, tapped = 0;
  const at = (e) => { const r = cv.getBoundingClientRect(), k = r.width / cv.clientWidth || 1, x = (e.clientX - r.left) / k, y = (e.clientY - r.top) / k; return { x, y, px: (x - view.x) / view.s, py: (y - view.y) / view.s }; };
  const two = () => { const [a, b] = [...down.values()]; return { d: Math.max(8, Math.hypot(a.x - b.x, a.y - b.y)), x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 }; };
  /** Look closer, about a point, no farther out than the whole paper. */
  function zoom(was, k, x, y, dx = 0, dy = 0) { const s = clamp(was.s * k, base, base * 8), q = s / was.s; if (s === base) return fit(); view = { s, x: x + dx - (x - was.x) * q, y: y + dy - (y - was.y) * q }; }
  function undoDrag() { // A second finger: what the first began was not meant.
    if (drag?.draw) { st.items = st.items.filter((i) => i !== drag.draw); st.open = null; } else if (drag?.it) Object.assign(drag.it, drag.had); else if (drag?.cv) st.cv = drag.cv;
    drag = null; guide = [];
  }
  stage.onpointerdown = (e) => {
    const p = at(e), near = 22 / view.s; stage.setPointerCapture(e.pointerId); down.set(e.pointerId, p);
    if (down.size === 2) { undoDrag(); pinch = { ...two(), was: { cv: { ...st.cv }, dpi: st.dpi }, view: { ...view } }; return; }
    if (down.size > 2) return;
    if (st.sizing) {
      const r = paperOf(st.cv), dx = [Math.abs(p.px - r.x), Math.abs(p.px - r.x - r.w)], dy = [Math.abs(p.py - r.y), Math.abs(p.py - r.y - r.h)], s = [];
      const inX = p.px > r.x - near && p.px < r.x + r.w + near, inY = p.py > r.y - near && p.py < r.y + r.h + near;
      if (inY && dx[0] < near) s.push('l'); else if (inY && dx[1] < near) s.push('r'); if (inX && dy[0] < near) s.push('t'); else if (inX && dy[1] < near) s.push('b');
      drag = { ...p, cv: { ...st.cv }, dpi: st.dpi, [s.length ? 'side' : 'slide']: s.length ? s : true }; return;
    }
    if (st.arm) { const it = { id: uid++, kind: st.arm, x: p.px, y: p.py, w: 1, h: 1, fill: 'color', c: '#d79921', c2: '#b23a2e', bw: 0, bc: '#161616', raw: [[p.px, p.py]] }; if (st.arm === 'loop') it.pts = [[0, 0]]; st.items.unshift(it); st.open = it.id; drag = { draw: it, ...p }; return; }
    const it = open();
    if (it && it.kind !== 'photo' && !it.hid) { const r = box(it), hy = it.kind === 'text' ? r.y + r.h / 2 : r.y + r.h; if (Math.hypot(p.px - r.x - r.w, p.py - hy) < near) { drag = { size: true, it, ...p, had: { w: it.w, h: it.h } }; return; } }
    const hit = (st.cut ? [st.cut] : st.items).find((i) => { if (i.hid || i.kind === 'photo') return false; const r = box(i), m = i.fill === 'none' ? 16 : 0, inside = p.px > r.x - m && p.px < r.x + r.w + m && p.py > r.y - m && p.py < r.y + r.h + m; return inside && !(i.fill === 'none' && p.px > r.x + 30 && p.px < r.x + r.w - 30 && p.py > r.y + 30 && p.py < r.y + r.h - 30); });
    const again = e.timeStamp - tapped < 320; tapped = e.timeStamp;
    if (again && !hit) { fit(); return show(); }
    if (hit) { if (st.open !== hit.id) { st.open = hit.id; delete st.cat; build(); } drag = { move: true, it: hit, ...p, had: { x: hit.x, y: hit.y } }; }
    else { if (canvas && st.open) { st.open = null; build(); } if (view.s > base) drag = { pan: { ...view }, ...p }; }
    show();
  };
  stage.onpointermove = (e) => {
    if (!down.has(e.pointerId)) return; const p = at(e); down.set(e.pointerId, p);
    if (pinch) {
      if (down.size < 2) return; const n = two(), k = n.d / pinch.d, r = paperOf(pinch.was.cv);
      if (st.sizing) { place(pinch.was, k, (n.x - pinch.x) / (r.w * pinch.view.s), (n.y - pinch.y) / (r.h * pinch.view.s)); tellSize(); return show(true); }
      zoom(pinch.view, k, pinch.x, pinch.y, n.x - pinch.x, n.y - pinch.y); return show();
    }
    if (!drag) return; const dx = p.px - drag.px, dy = p.py - drag.py;
    if (drag.pan) { view = { ...drag.pan, x: drag.pan.x + p.x - drag.x, y: drag.pan.y + p.y - drag.y }; return show(); }
    if (drag.slide) { const r = paperOf(drag.cv); if (Math.hypot(p.x - drag.x, p.y - drag.y) < 4) return; place(drag, 1, (p.x - drag.x) / (r.w * view.s), (p.y - drag.y) / (r.h * view.s)); return show(true); }
    if (drag.draw) {
      const it = drag.draw;
      if (it.kind === 'loop') { it.raw.push([p.px, p.py]); const xs = it.raw.map((q) => q[0]), ys = it.raw.map((q) => q[1]); it.x = Math.min(...xs); it.y = Math.min(...ys); it.w = Math.max(1, Math.max(...xs) - it.x); it.h = Math.max(1, Math.max(...ys) - it.y); it.pts = it.raw.map(([a, b]) => [(a - it.x) / it.w, (b - it.y) / it.h]); }
      else { it.x = Math.min(drag.px, p.px); it.y = Math.min(drag.py, p.py); it.w = Math.max(1, Math.abs(dx)); it.h = Math.max(1, Math.abs(dy)); }
    } else if (drag.size) { drag.it.w = Math.max(60, drag.had.w + dx); if (drag.had.h) drag.it.h = Math.max(20, drag.had.h + dy); }
    else if (drag.move) {
      const it = drag.it, r = paperOf(st.cv), b = box(it), snap = 10 / view.s; it.x = drag.had.x + dx; it.y = drag.had.y + dy; guide = [];
      if (Math.abs(it.x + b.w / 2 - r.x - r.w / 2) < snap) { it.x = r.x + r.w / 2 - b.w / 2; guide.push('x'); }
      if (Math.abs(it.y + b.h / 2 - r.y - r.h / 2) < snap) { it.y = r.y + r.h / 2 - b.h / 2; guide.push('y'); }
    } else if (drag.side) {
      const c = { ...drag.cv }, out = { l: -dx, r: dx, t: -dy, b: dy }, snap = (v) => (v < 12 / view.s ? 0 : v);
      if (st.ratio === 'free') { for (const s of drag.side) c[s] = snap(c[s] + out[s]); st.cv = c; }
      else { const m = snap(Math.min(c.l, c.r, c.t, c.b) + Math.max(...drag.side.map((s) => out[s]))); st.cv = { l: m, r: m, t: m, b: m }; ratioSet(); }
      tellSize();
    }
    show();
  };
  stage.onpointerup = stage.onpointercancel = (e) => {
    down.delete(e.pointerId);
    if (pinch) { if (!down.size) { pinch = null; guide = []; tell(''); build(); show(); } return; }
    if (!drag) return; const d = drag; drag = null; guide = [];
    if (d.draw) { st.arm = null; if (d.draw.w < 25 && d.draw.h < 25) { st.items = st.items.filter((i) => i !== d.draw); st.open = null; } }
    tell(''); if (d.draw || d.side || d.slide) build();
    show(!!(d.side || d.slide));
  };
  // A trackpad's pinch comes as a wheel with Ctrl. The plain wheel works only while sizing, or the page could not scroll.
  stage.addEventListener('wheel', (e) => {
    if (!e.ctrlKey && !st.sizing) return; e.preventDefault(); const p = at(e), k = Math.exp(-e.deltaY * (e.ctrlKey ? 0.01 : 0.0012));
    if (st.sizing) { place({ cv: st.cv, dpi: st.dpi }, k, 0, 0); guide = []; show(true); } else { zoom({ ...view }, k, p.x, p.y); show(); }
  }, { passive: false });
  build(); show(true);
  mounted.add({ el, redraw: () => { if (el.isConnected) show(true); }, rebuild: () => { build(); show(); }, st, show });
}

// ---- The questions ----
const QS = [
  { n: 'Sizing the canvas, as a mode', why: 'Off, the frame has no handles and cannot be moved by accident: touches reach only shapes and words, and a pinch looks closer (double-tap to see it all). On, pull the frame, drag the photo around on the paper, and pinch the photo bigger or smaller. A pinch keeps the paper\u2019s size, so the dpi changes. Shapes and words go with the photo. Reset shows how it starts, with no border yet.', opts: [
    { id: 'A', title: 'A light on the Size key', words: 'Tap Size and the light comes on, tap again and it is off. Nothing on the panel moves. The numbers and ratios take their two lines all the time.', opt: { kind: 'canvas', size: 'A' } },
    { id: 'B', rec: 1, title: 'Size, then Set', words: 'Size opens on its own: only the numbers and ratios, with X to put it back and Set to keep it. Off, it is one line that says the size, so the list has more room.', opt: { kind: 'canvas', size: 'B' } }] },
  { n: 'Fonts by category', why: 'Each category is written in one of its fonts. The names (Serif, Sans, Poster, Hand, Typed, Tech) are yours to change.', opts: [
    { id: 'A', rec: 1, title: 'Categories over their fonts', words: 'Two rows, always there. One tap to look at another category, and you see where you are. Takes about 50 px more on a phone.', opt: { kind: 'text', faces: 'two' } },
    { id: 'B', title: 'One row that opens', words: 'Category cards; tap one and its fonts take the row\u2019s place, with a key to go back. Shorter, but another category is two taps away.', opt: { kind: 'text', faces: 'one' } }] },
  { n: 'The techy fonts', tech: true, why: 'Lit ones are kept, in Tech above and everywhere else on this page. All are free and open.' },
  { n: 'Letters as a mask', why: 'Nothing to pick: is this what you meant? Letters is a key beside Brush and Ellipse when a step gets a mask, and the step works in the letters or around them. Try a step here:', steps: true, opts: [
    { id: '', title: '', words: '', opt: { kind: 'mask' } }] },
];

function render() {
  mounted.clear(); document.documentElement.dataset.device = device;
  $('#qs').innerHTML = QS.map((q, i) => `<section><h2>${i + 1}. ${q.n}</h2><p>${q.why}</p>
    ${q.steps ? `<div class="segmented" id="steps" style="max-width:420px">${[['bw', 'Black and white'], ['ev', 'Exposure'], ['flip', 'Curves, flipped']].map(([k, l], n) => `<button data-v="${k}" class="${n ? '' : 'on'}">${l}</button>`).join('')}</div>` : ''}
    ${q.tech ? '<input type="text" id="sample" value="Slow water 2022" aria-label="Words to try the fonts with" style="width:100%;max-width:420px"><div class="faceGrid"></div>' : ''}
    <div class="opts">${(q.opts ?? []).map((o) => `<div class="opt ${o.rec ? 'rec' : ''}" data-q="${i}" data-o="${o.id}">${o.id ? `<h3>${o.id}. ${o.title}${o.rec ? '<span class="tag">Recommended</span>' : ''}</h3><p>${o.words}</p>` : ''}
      <div class="fit"><div class="dev ${device}"></div></div>${o.id ? `<button class="raised pick"></button>` : ''}</div>`).join('')}</div>
    <input type="text" class="note" data-note="${i}" placeholder="Anything to change?" aria-label="Note on question ${i + 1}" value="${esc(picks['n' + i] ?? '')}"></section>`).join('');
  $$('.opt').forEach((w) => mount($('.dev', w), QS[w.dataset.q].opts.find((o) => o.id === w.dataset.o).opt));
  $('#sample').oninput = faceGrid;
  $('#steps').onclick = (e) => { const v = e.target.dataset.v; if (!v) return; $$('#steps button').forEach((b) => b.classList.toggle('on', b.dataset.v === v)); mounted.forEach((m) => { if (m.st.cut) { m.st.step = v; m.st.side = v === 'bw' ? 'out' : 'in'; m.rebuild(); } }); };
  fitAll(); faceGrid(); marks();
}
function faceGrid() {
  $('.faceGrid').innerHTML = TECH.filter((f) => !f.gone).map((f) => { const is = kept.includes(f.name); return `<button class="raised face ${is ? 'lit' : ''}" role="switch" aria-checked="${is}" data-f="${f.name}"><span class="top"><small>${f.name}</small><i class="led"></i></span><b style="font-family:${css(f.name)}">${esc($('#sample').value || 'Slow water')}</b></button>`; }).join('');
  $$('.face .led').forEach((l) => l.parentNode.classList.toggle('lit', l.closest('.face').classList.contains('lit')));
}
function marks() {
  $$('.pick').forEach((b) => { const { q, o } = b.closest('.opt').dataset, is = picks[q] === o; b.classList.toggle('on', is); b.setAttribute('aria-pressed', is); b.textContent = `${is ? 'Picked' : 'Pick'} ${o}`; });
  $('#count').textContent = `${[0, 1].filter((i) => picks[i]).length} of 2 picked, ${kept.length} techy fonts`;
}
/** A desktop is drawn at its own size and scaled to the column. */
function fitAll() { $$('.fit').forEach((f) => { const d = $('.dev', f), desk = d.classList.contains('desk'), k = desk ? Math.min(1, (f.clientWidth - 8) / 1240) : 1; d.style.transform = k < 1 ? `scale(${k})` : ''; f.style.height = desk ? 740 * k + 8 + 'px' : ''; }); }
document.addEventListener('click', (e) => {
  const p = e.target.closest('.pick'), f = e.target.closest('.face');
  if (p) { const { q, o } = p.closest('.opt').dataset; picks[q] = picks[q] === o ? undefined : o; }
  else if (f) { const n = f.dataset.f; kept = kept.includes(n) ? kept.filter((x) => x !== n) : TECH.map((t) => t.name).filter((x) => x === n || kept.includes(x)); picks.tech = kept; faceGrid(); mounted.forEach((m) => m.rebuild()); }
  else return;
  store('r2', picks); marks();
});
document.addEventListener('input', (e) => { const n = e.target.dataset.note; if (n) { picks['n' + n] = e.target.value; store('r2', picks); } });
$('#copy').onclick = async () => {
  const t = 'Text and canvas, round two:\n' + QS.map((q, i) => `${i + 1}. ${q.n}: ${q.tech ? kept.join(', ') || 'none' : q.steps ? 'seen' : picks[i] ?? 'not picked'}${picks['n' + i] ? ` (${picks['n' + i]})` : ''}`).join('\n');
  // Plain HTTP on the LAN has no clipboard API: the old way then.
  let ok = false; try { await navigator.clipboard.writeText(t); ok = true; } catch { const a = Object.assign(document.createElement('textarea'), { value: t }); document.body.append(a); a.select(); ok = document.execCommand('copy'); a.remove(); }
  $('#copy').textContent = ok ? 'Copied' : 'Copy failed'; setTimeout(() => ($('#copy').textContent = 'Copy my picks'), 1800);
};
const press = (box, v) => $$('button', box).forEach((b) => { b.classList.toggle('on', b.dataset.v === v); b.setAttribute('aria-pressed', b.dataset.v === v); });
$('#photos').innerHTML = PHOTOS.map(([n, l]) => `<button data-v="${n}" aria-label="${l}" title="${l}"><img src="img/${n}.webp" alt=""></button>`).join('');
$('#device').onclick = (e) => { const v = e.target.dataset.v; if (v) { device = v; store('device', v); press($('#device'), v); render(); } };
$('#theme').onclick = (e) => { const v = e.target.dataset.v; if (v) { document.documentElement.dataset.theme = v; press($('#theme'), v); try { localStorage.setItem('photorx-tc-theme', v); } catch {} mounted.forEach((m) => m.redraw()); } };
$('#photos').onclick = (e) => { const b = e.target.closest('button'); if (b) { photo = b.dataset.v; press($('#photos'), photo); mounted.forEach((m) => m.redraw()); } };
press($('#device'), device); press($('#theme'), document.documentElement.dataset.theme); press($('#photos'), photo);
let wide = innerWidth;
addEventListener('resize', () => { if (innerWidth === wide) return; wide = innerWidth; fitAll(); mounted.forEach((m) => m.redraw()); });
document.addEventListener('touchstart', () => {}, { passive: true }); // iOS shows :active only then
Promise.all([picsReady, fontsReady, loadFonts(TECH)]).then(render);
