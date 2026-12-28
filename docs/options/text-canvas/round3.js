// One list for the canvas and the photo. The rows are from the top down, as things
// lie; a thing is in one place, `in` the photo or on the canvas. Drawn with draw.js.
const RED = { fill: 'color', c2: '#b23a2e', bw: 0 };
let uid = 1, st, view = { s: 1, x: 0, y: 0 }, tellT;
const CHEV = '<svg class="i" viewBox="0 0 24 24"><path d="m6 9 6 6 6-6"/></svg>';
const heading = (o) => ({ id: uid++, kind: 'text', text: '# This is a heading', font: 'Young Serif', size: 112, lh: 1.2, align: 'center', c: '#ffffff', x: 150, y: 420, w: 1200, ...o });
const rect = (o) => ({ id: uid++, kind: 'rect', c: '#d79921', x: 445, y: 180, w: 580, h: 640, ...RED, ...o });
const step = (what, name) => ({ id: uid++, kind: 'step', what, name });
const steps = () => [step('glitch', 'Glitch'), step('bw', 'Black and white')];
const SCENES = {
  start: () => [[rect()], [steps()[0], heading(), steps()[1]], 'The heading is glitched, since the Glitch step is over it. The rectangle is on the canvas, so it covers it, and no step touches it.'],
  over: () => [[heading(), rect()], steps(), 'The heading is out of Photo and over the rectangle. No step changes it now.'],
  half: () => [[rect({ x: -330, y: 300, w: 660, h: 400 })], [steps()[0], heading(), steps()[1]], 'On the canvas it stays whole, over the photo and the border alike. No step changes any of it.'],
  cut: () => [[], [steps()[0], heading(), rect({ x: -330, y: 300, w: 660, h: 400 }), steps()[1]], 'In the photo it is part of the picture: the steps over it change it, and it ends where the photo ends. The rest of its outline shows while it is picked.'],
  both: () => [[], [steps()[0], heading(), rect({ x: -330, y: 300, w: 660, h: 400 }), steps()[1]], 'If you do want both, copy it: one in the photo, changed by the steps, and one on the canvas under the photo, whole. Move them apart to see.'],
};
function scene(k) {
  const [canvas, photoItems, what] = SCENES[k]();
  st = { canvas, photoItems, under: [], cv: { l: 210, r: 210, t: 160, b: 160 }, bg: '#ffffff', open: null, fold: false, items: [] };
  if (k === 'both') st.under = [rect({ x: -330, y: 300, w: 660, h: 400 })];
  if (k === 'cut' || k === 'half') st.open = (k === 'cut' ? st.photoItems : st.canvas).find((i) => i.kind === 'rect').id;
  $('#what').textContent = what;
}
const LISTS = ['canvas', 'photoItems', 'under'];
const listOf = (id) => LISTS.find((l) => st[l].some((i) => i.id === id));
const find = (id) => LISTS.flatMap((l) => st[l]).find((i) => i.id === id);
const nameOf = (it) => (it.kind === 'text' ? it.text.replace(/[#*>]/g, '').trim().split('\n')[0] || 'Text' : { rect: 'Rectangle', ellipse: 'Ellipse' }[it.kind]);

// ---- The picture ----
const inner = document.createElement('canvas'), ix = inner.getContext('2d');
const copy = document.createElement('canvas'), cx = copy.getContext('2d');
inner.width = copy.width = PW; inner.height = copy.height = PH;
/** The photo with what is in it, each step changing what is under it. */
function drawPhoto() {
  ix.setTransform(1, 0, 0, 1, 0, 0);
  if (pics[photo]) ix.drawImage(pics[photo], 0, 0, PW, PH); else { ix.fillStyle = '#7a8a90'; ix.fillRect(0, 0, PW, PH); }
  for (const it of [...st.photoItems].reverse()) {
    if (it.hid) continue;
    if (it.what === 'bw') gray(ix, { x: 0, y: 0, w: PW, h: PH });
    else if (it.what === 'glitch') {
      cx.drawImage(inner, 0, 0);
      for (let y = 0, k = 7; y < PH; k = (k * 73 + 41) % 997) { const h = 14 + (k % 46), dx = k % 3 ? 0 : (k % 121) - 60; if (dx) { ix.drawImage(copy, 0, y, PW, h, dx, y, PW, h); } y += h; }
    } else item(ix, it, st);
  }
}
function show() {
  const cv = $('#mock canvas'), ctx = cv.getContext('2d'), [w, h] = sized(cv), r = paperOf(st.cv), d = devicePixelRatio || 1, pad = 18;
  const s = Math.min((w - 2 * pad) / r.w, (h - 2 * pad) / r.h);
  view = { s, x: (w - r.w * s) / 2 - r.x * s, y: (h - r.h * s) / 2 - r.y * s };
  ctx.setTransform(1, 0, 0, 1, 0, 0); ctx.clearRect(0, 0, cv.width, cv.height); ctx.setTransform(s * d, 0, 0, s * d, view.x * d, view.y * d);
  ctx.save(); ctx.beginPath(); ctx.rect(r.x, r.y, r.w, r.h); ctx.clip(); ctx.fillStyle = st.bg; ctx.fillRect(r.x, r.y, r.w, r.h);
  for (const it of [...st.under].reverse()) item(ctx, it, st);
  drawPhoto(); ctx.drawImage(inner, 0, 0);
  for (const it of [...st.canvas].reverse()) item(ctx, it, st);
  ctx.restore();
  const it = find(st.open); if (!it || it.hid) return;
  const b = box(it), px = 1 / s;
  for (const [c, wd, dash] of [['rgb(0 0 0/.6)', 3, []], ['#fff', 1.3, [5, 4]]]) { ctx.strokeStyle = c; ctx.lineWidth = wd * px; ctx.setLineDash(dash.map((v) => v * px)); ctx.strokeRect(b.x, b.y, b.w, b.h); }
  ctx.setLineDash([]); ctx.beginPath(); ctx.arc(b.x + b.w, b.y + b.h, 8 * px, 0, 7); ctx.fillStyle = '#fff'; ctx.fill(); ctx.strokeStyle = '#8a8d1b'; ctx.lineWidth = 2.5 * px; ctx.stroke();
}
function tell(t) { const e = $('.say'); e.hidden = !t; e.textContent = t; clearTimeout(tellT); if (t) tellT = setTimeout(() => (e.hidden = true), 3200); }
const hangs = (it) => { const b = box(it); return b.x < -2 || b.y < -2 || b.x + b.w > PW + 2 || b.y + b.h > PH + 2; };

// ---- The list ----
const COLORS = ['#ffffff', '#f2ead6', '#161616', '#b23a2e', '#d79921', '#4f6b4a', '#3f6f8f'];
function row(it) {
  const inP = listOf(it.id) === 'photoItems', open = st.open === it.id;
  if (it.kind === 'step') return `<div class="steprow ${it.hid ? 'no' : ''}" data-row="${it.id}"><button data-eye="${it.id}" title="A step: changes what is under it. Tap to switch it.">${it.name}</button></div>`;
  return `<div class="item ${it.hid ? 'hid' : ''}" data-row="${it.id}"><div class="head"><span class="grip" data-grip="${it.id}">${icon('grip')}</span><button class="name" data-open="${it.id}" aria-expanded="${open}">${icon(it.kind === 'text' ? 'type' : it.kind)}<span>${esc(nameOf(it))}</span></button><button class="raised hk ${it.hid ? '' : 'lit'}" data-eye="${it.id}" role="switch" aria-checked="${!it.hid}" aria-label="${esc(nameOf(it))}"><i class="led"></i></button></div>`
    + (open ? `<div class="body">${it.kind === 'text' ? `<textarea data-text="${it.id}" aria-label="Text" rows="2">${esc(it.text)}</textarea>` : ''}<div class="sw">${COLORS.map((c) => `<button data-color="${c}" style="background:${c}" aria-label="${c}" aria-pressed="${c === it.c}"></button>`).join('')}</div>
      <div class="where"><div class="segmented" role="group" aria-label="Where it lies"><button data-where="photoItems" class="${inP ? 'on' : ''}" aria-pressed="${inP}">In the photo</button><button data-where="canvas" class="${inP ? '' : 'on'}" aria-pressed="${!inP}">On the canvas</button></div><p>${inP ? 'Steps change it, and it ends at the photo\'s edge.' : 'Stays clean, and can lie over the border.'}</p></div>
      <div class="row"><button class="raised" data-copy="${it.id}">Duplicate</button><span class="grow"></span><button class="bare red" data-del="${it.id}" aria-label="Delete">${icon('trash')}</button></div></div>` : '') + '</div>';
}
function build() {
  const things = st.photoItems.filter((i) => i.kind !== 'step').length;
  const html = `<div class="row adds"><span class="lab grow">Add</span>${[['rect', 'Rectangle'], ['ellipse', 'Ellipse'], ['text', 'Text']].map(([k, n]) => `<button class="raised" data-add="${k}" aria-label="${n}" title="${n}">${icon(k === 'text' ? 'type' : k)}</button>`).join('')}</div>`
    + st.canvas.map(row).join('')
    + `<div class="item holder" data-photo><div class="head"><span class="grip none"></span><button class="name" data-fold aria-expanded="${!st.fold}">${icon('image')}<span>Photo</span><span class="count">${things ? `${things} inside` : ''}</span></button><button class="fold" data-fold aria-label="What is in the photo" aria-expanded="${!st.fold}">${CHEV}</button></div>${st.fold ? '' : `<div class="inside">${st.photoItems.map(row).join('') || '<p class="none">Drag text or a shape in here.</p>'}</div>`}</div>`
    + st.under.map(row).join('')
    + `<div class="item"><div class="head"><span class="grip none"></span><span class="name">${icon('paper')}<span>Background</span></span><span class="dot" style="background:${st.bg}"></span></div></div>`;
  const e = $('#list'), top = e.scrollTop; e.innerHTML = html; e.scrollTop = top; show();
}
/** The app's shell round it: a phone, or a desktop with the list at the side. */
function shell() {
  const desk = device === 'desk', foot = `<div class="segmented"><button disabled>Crop</button><button disabled>Perspective</button><button class="on">Canvas</button></div><div class="row"><button class="bare" disabled aria-label="Cancel">${icon('x')}</button><span class="grow"></span><button class="button primary" disabled>Done</button></div>`;
  $('#mock').innerHTML = `<div class="fit"><div class="dev ${device}"><div class="stage"><canvas></canvas><span class="say" hidden></span></div>${desk ? '<div class="side" id="list"></div>' : ''}<div class="panel">${desk ? '' : '<div class="scroll" id="list"></div>'}${foot}</div></div></div>`;
  scale(); build();
}
function scale() {
  const fit = $('.fit'), dev = $('.dev'); if (device !== 'desk') return;
  const k = Math.min(1, (fit.parentElement.clientWidth - 8) / 1240); dev.style.scale = k; fit.style.height = 740 * k + 8 + 'px';
}
/** Move a thing to another place in the lists; it stays where it is on the picture. */
function put(id, to, at) {
  const from = listOf(id), i = st[from].findIndex((x) => x.id === id), it = st[from][i];
  if (from === to && (at === i || at === i + 1)) return false;
  st[from].splice(i, 1); st[to].splice(from === to && at > i ? at - 1 : at, 0, it);
  if ((from === 'photoItems') !== (to === 'photoItems')) tell(to === 'photoItems' ? (hangs(it) ? 'In the photo: cut at its edge, and steps over it change it' : 'In the photo: steps over it change it') : 'On the canvas: whole, and no step changes it');
  return true;
}
const root = $('#mock');
root.addEventListener('click', (e) => {
  const b = e.target.closest('button'); if (!b) return; const d = b.dataset;
  if (d.open) st.open = st.open === +d.open ? null : +d.open;
  else if (d.eye) { const it = find(+d.eye); it.hid = !it.hid; }
  else if ('fold' in d) st.fold = !st.fold;
  else if (d.color) find(st.open).c = d.color;
  else if (d.where) { if ((listOf(st.open) === 'photoItems') !== (d.where === 'photoItems')) { put(st.open, d.where, d.where === 'canvas' ? st.canvas.length : 0); st.fold = false; } }
  else if (d.copy) { const l = listOf(+d.copy), it = find(+d.copy), c = { ...it, id: uid++, x: it.x + 50, y: it.y + 50 }; st[l].splice(st[l].indexOf(it), 0, c); st.open = c.id; }
  else if (d.del) { const l = listOf(+d.del); st[l] = st[l].filter((i) => i.id !== +d.del); st.open = null; }
  else if (d.add) { const it = d.add === 'text' ? heading({ text: 'New text', y: 80, c: '#161616' }) : rect({ kind: d.add, x: 60, y: 620, w: 420, h: 300, c: '#3f6f8f' }); st.canvas.unshift(it); st.open = it.id; }
  else return;
  build();
});
root.addEventListener('input', (e) => { const id = +e.target.dataset.text; if (!id) return; find(id).text = e.target.value; $(`[data-row="${id}"] .name span`).textContent = nameOf(find(id)); show(); });

// Rows, dragged by their dots: over a row's upper half it goes before it, over its lower half after.
root.addEventListener('pointerdown', (e) => {
  const g = e.target.closest('[data-grip]'); if (!g) return; e.preventDefault();
  const id = +g.dataset.grip; st.open = null; build();
  const mark = () => { $(`[data-row="${id}"]`)?.classList.add('held'); $('[data-photo]').classList.toggle('into', listOf(id) === 'photoItems'); }; mark();
  const move = (ev) => {
    const y = ev.clientY, list = $('#list'), lb = list.getBoundingClientRect();
    if (y > lb.bottom - 26) list.scrollTop += 9; else if (y < lb.top + 26) list.scrollTop -= 9;
    const P = $('[data-photo]'), pb = P.getBoundingClientRect(), head = P.firstElementChild.getBoundingClientRect(), mid = (r) => (r.top + r.bottom) / 2;
    const spot = (key, y) => { const rows = st[key].map((i) => $(`[data-row="${i.id}"]`)?.getBoundingClientRect()); const n = rows.findIndex((r) => r && y < mid(r)); return n < 0 ? rows.length : n; };
    const to = y < mid(head) ? 'canvas' : y > pb.bottom - 4 ? 'under' : 'photoItems';
    if (to === 'photoItems' && st.fold) { st.fold = false; build(); mark(); return; }
    if (put(id, to, spot(to, y))) { build(); mark(); }
  };
  const up = () => { removeEventListener('pointermove', move); removeEventListener('pointerup', up); removeEventListener('pointercancel', up); build(); };
  addEventListener('pointermove', move); addEventListener('pointerup', up); addEventListener('pointercancel', up);
});
// Things, on the picture: a tap picks the topmost, a drag moves it, the dot at its corner sizes it.
root.addEventListener('pointerdown', (e) => {
  const cv = $('#mock canvas'); if (!e.target.closest('.stage')) return;
  const at = (ev) => { const r = cv.getBoundingClientRect(), k = r.width / cv.clientWidth; return [((ev.clientX - r.left) / k - view.x) / view.s, ((ev.clientY - r.top) / k - view.y) / view.s]; };
  const [x, y] = at(e), near = 22 / view.s, was = find(st.open), wb = was && box(was);
  const size = !!wb && Math.hypot(x - wb.x - wb.w, y - wb.y - wb.h) < near;
  const over = (it, clip) => { if (it.kind === 'step' || it.hid) return false; const b = box(it); return x > b.x && x < b.x + b.w && y > b.y && y < b.y + b.h && (!clip || (x > 0 && y > 0 && x < PW && y < PH) || it === was); };
  const inWas = wb && x > wb.x && x < wb.x + wb.w && y > wb.y && y < wb.y + wb.h;
  const it = size || inWas ? was : st.canvas.find((i) => over(i)) ?? st.photoItems.find((i) => over(i, true)) ?? (x > 0 && y > 0 && x < PW && y < PH ? null : st.under.find((i) => over(i)));
  if ((it?.id ?? null) !== st.open) { st.open = it?.id ?? null; build(); }
  if (!it) return;
  const o = { ...it }, inP = listOf(it.id) === 'photoItems'; let out = hangs(it);
  const move = (ev) => {
    const [a, b] = at(ev);
    if (size) { const k = Math.max(0.15, (o.w + a - x) / o.w); it.w = o.w * k; if (it.kind === 'text') it.size = o.size * k; else it.h = Math.max(40, o.h + b - y); } else { it.x = o.x + a - x; it.y = o.y + b - y; }
    if (inP && !out && hangs(it)) tell('Cut at the photo\'s edge. Put it on the canvas to keep it whole.');
    out = hangs(it); show();
  };
  const up = () => { removeEventListener('pointermove', move); removeEventListener('pointerup', up); removeEventListener('pointercancel', up); };
  addEventListener('pointermove', move); addEventListener('pointerup', up); addEventListener('pointercancel', up);
});

// ---- The page ----
const press = (id, v) => $$(`#${id} button`).forEach((b) => { const on = b.dataset.v === v; b.classList.toggle('on', on); b.setAttribute('aria-pressed', on); });
$('#device').onclick = (e) => { const v = e.target.dataset.v; if (v) { store('device', (device = v)); press('device', v); shell(); } };
$('#theme').onclick = (e) => { const v = e.target.dataset.v; if (v) { document.documentElement.dataset.theme = v; try { localStorage.setItem('photorx-tc-theme', v); } catch {} press('theme', v); show(); } };
$('#photos').innerHTML = PHOTOS.map(([n, l]) => `<button data-v="${n}" aria-label="${l}"><img src="img/${n}.webp" alt=""></button>`).join('');
$('#photos').onclick = (e) => { const v = e.target.closest('button')?.dataset.v; if (v) { photo = v; press('photos', v); show(); } };
$('.tries').onclick = (e) => { const k = e.target.dataset.try; if (k) { scene(k); build(); if (innerWidth < 860) $('#mock').scrollIntoView({ block: 'start' }); } };
scene('start'); press('device', device); press('theme', document.documentElement.dataset.theme); press('photos', photo); shell();
addEventListener('resize', () => { scale(); show(); });
void Promise.all([picsReady, fontsReady]).then(show);
