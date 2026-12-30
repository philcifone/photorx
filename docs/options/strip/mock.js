// One working mockup: the grid with its strip, a photo's edit page, the sizes and the Layout
// page. Pages are measured in inches. An option differs only by the settings it is mounted
// with (page.js), so all of them share this file.
const $ = (q, el = document) => el.querySelector(q), $$ = (q, el = document) => [...el.querySelectorAll(q)];
const icon = (n) => `<svg class="i" viewBox="0 0 24 24" aria-hidden="true">${ICONS[n]}</svg>`;
const clamp = (v, a, b) => Math.min(b, Math.max(a, v));
const FOLDERS = {
  '07 Montana': ['DSCF8150', 'DSCF8129', 'DSCF8112', 'DSCF8171'],
  '07 Canada': ['DSCF8212', '_MG_9476', '_MG_9475', '_MG_9480'],
  '11 Birch woods': ['_MG_9956', '_MG_9877', '_MG_9766', '_MG_9752'],
};
const RAW = new Set(['DSCF8150', '_MG_9956', 'DSCF8129']); // a RAF and a JPEG of each
const PX = 6240, RATIO = 1.5; // every photo here: 6240 x 4160
const SHEETS = [[4, 6], [5, 7], [8, 8], [8, 10], [8.5, 11]];
const COLORS = ['#ffffff', '#f2ead6', '#161616', '#b23a2e', '#d79921', '#4f6b4a'];
const src = (p) => `../layouts/photos/${p}.webp`;
let ids = 0;
const pic = (p, x, y, w, ratio = RATIO) => ({ id: ++ids, t: 'photo', p, x, y, w, h: w / ratio });
const words = (s, x, y, size, color = '#161616') => ({ id: ++ids, t: 'text', s, x, y, size, color });
const firstLayouts = () => [
  { id: 'L1', name: 'Montana card', w: 7, h: 5, dpi: 300, fill: '#f2ead6', strip: ['DSCF8150'], items: [pic('DSCF8150', 0.9, 0.4, 5.2), words('Montana, July', 3.5, 4.4, 0.42)] },
  { id: 'L2', name: 'Three from July', w: 8, h: 10, dpi: 300, fill: '#ffffff', strip: ['DSCF8150', 'DSCF8129', 'DSCF8171'], items: [pic('DSCF8150', 1.6, 0.45, 4.8), pic('DSCF8129', 1.6, 3.85, 4.8), pic('DSCF8171', 1.6, 7.25, 3.6)] },
];

function mock(root, { how: set, state }) {
  const dev = $('.dev', root), S = {};
  const start = () => Object.assign(S, { screen: 'grid', folder: '07 Montana', strip: [], on: false, tools: false, open: new Set(), cur: 'DSCF8150', layouts: firstLayouts(), lay: null, sel: null, said: '', dragging: false }, structuredClone(state));
  start();
  const phone = () => dev.classList.contains('phone');
  const layout = (id) => S.layouts.find((l) => l.id === id);
  const isLay = (p) => /^L\d/.test(p);
  const having = (p) => S.layouts.filter((l) => l.strip.includes(p) && l.items.some((i) => i.p === p));
  const L = () => layout(S.lay);
  const nameOf = (p) => (isLay(p) ? layout(p).name : p + (RAW.has(p) ? '.RAF' : '.JPG'));
  const pxOf = (p) => (isLay(p) ? layout(p).w * layout(p).dpi : PX);
  /** The photo's scale on the page: 100% is one of its pixels to a printed dot. */
  const scale = (it, l) => (it.w * l.dpi) / pxOf(it.p) * 100;
  const pct = (v) => (v < 9.95 ? v.toFixed(1) : Math.round(v)) + '%';
  const inch = (v) => String(+v.toFixed(1));

  /** A page drawn at `k` pixels to the inch. */
  const sheet = (l, k, live) => `<div class="sheet" style="width:${l.w * k}px;height:${l.h * k}px;background:${l.fill}">${l.items.map((i) => (i.t === 'photo'
    ? `<div class="pi" ${live ? `data-item="${i.id}"` : ''} style="left:${i.x * k}px;top:${i.y * k}px;width:${i.w * k}px;height:${i.h * k}px">${isLay(i.p) ? `<div class="inner">${sheet(layout(i.p), (i.w * k) / layout(i.p).w)}</div>` : `<img src="${src(i.p)}" alt="" draggable="false">`}</div>`
    : `<div class="wi" ${live ? `data-item="${i.id}"` : ''} style="left:${i.x * k}px;top:${i.y * k}px;font-size:${i.size * k}px;color:${i.color}">${i.s}</div>`)).join('')}</div>`;
  const small = (p, w, h) => { if (!isLay(p)) return `<img src="${src(p)}" alt="" draggable="false">`; const l = layout(p); return `<span class="smallpg">${sheet(l, Math.min(w / l.w, h / l.h))}</span>`; };

  // --- the grid ---
  const top = (mid, end, act) => `<div class="tb"><div class="nm">photoRx ${icon('chevron-down')}</div><div class="mid">${mid}</div><button class="en" data-a="${act}">${end}</button></div>`;
  const label = (p) => {
    const n = having(p).length, open = S.open.has(p), many = RAW.has(p) || (n && set.mark !== 'corner');
    if (!many) return '';
    const kinds = RAW.has(p) ? 'RAF+JPG' : 'JPG';
    if (set.mark === 'badge') return (RAW.has(p) ? `<button class="kd ${open ? 'open' : ''}" data-a="fold" data-p="${p}">${open ? 'RAF' : kinds}</button>` : '');
    return `<button class="kd ${open ? 'open' : ''}" data-a="fold" data-p="${p}" aria-label="Show what is in it">${RAW.has(p) ? (open ? 'RAF' : kinds) : ''}${n && set.mark !== 'corner' ? `${icon('layout-template')}${n > 1 ? n : ''}` : ''}</button>`;
  };
  const cell = (p, kind, own) => {
    const n = own ? having(p).length : 0, key = p + (!own && kind === 'JPG' ? ':jpg' : ''), at = S.on ? S.strip.indexOf(key) : -1;
    const marks = [set.tall === p ? `<span>${icon('flag')}</span>` : '', p === 'DSCF8129' ? `<span class="str">${icon('star')}4</span>` : '', own && ['DSCF8150', 'DSCF8212', set.tall].includes(p) ? `<span class="ed">${icon('aperture')}</span>` : '', set.mark === 'badge' && n ? `<button class="lb ${S.open.has(p + '/l') ? 'open' : ''}" data-a="foldl" data-p="${p}">${icon('layout-template')}${n > 1 ? n : ''}</button>` : ''].join('');
    return `<div class="gc ${at >= 0 ? 'in' : ''} ${own ? '' : 'part'}" data-a="cell" data-p="${key}"><div class="sq ${set.tall === p ? 'tall' : ''}">${small(p, phone() ? 104 : 190, phone() ? 104 : 190)}${own && n && set.mark === 'corner' ? `<button class="kd left ${S.open.has(p + '/l') ? 'open' : ''}" data-a="foldl" data-p="${p}" aria-label="Its layouts">${icon('layout-template')}${n > 1 ? n : ''}</button>` : ''}${own ? label(p) : `<span class="kd open ${isLay(p) && set.mark === 'corner' ? 'left' : ''}">${isLay(p) ? icon('layout-template') : kind}</span>`}</div><div class="mk">${isLay(p) ? `<span class="ln1">${layout(p).name}</span>` : marks ? `<span class="pill">${marks}</span>` : ''}</div>${at >= 0 ? `<span class="tick">${icon('check')}</span>` : ''}</div>`;
  };
  const cells = () => FOLDERS[S.folder].flatMap((p) => [cell(p, RAW.has(p) ? 'RAF' : 'JPG', true), ...(S.open.has(p) && RAW.has(p) ? [cell(p, 'JPG')] : []), ...((['badge', 'corner'].includes(set.mark) ? S.open.has(p + '/l') : S.open.has(p)) ? having(p).map((l) => cell(l.id)) : [])]).join('');
  const TOOLS = [['view', 'eye', 'View'], ['edit', 'aperture', 'Edit'], ['layout', 'layout-template', 'Layout'], ['export', 'download', 'Export'], ['keywords', 'tag', 'Keywords']];
  const toolKeys = (cls) => `<div class="tk5 ${cls ?? ''}">${TOOLS.map(([a, i, n]) => `<button class="raised tkk" data-a="${a}" ${S.strip.length ? '' : 'disabled'}>${icon(i)}<span>${n}</span></button>`).join('')}</div>`;
  const cull = () => `<div class="cullr"><button class="raised" data-a="cull">${icon('flag')}</button>${[1, 2, 3, 4, 5].map(() => `<button class="flat2" data-a="cull">${icon('star')}</button>`).join('')}<span class="gap"></span><button class="raised clr" data-a="clear" ${S.strip.length ? '' : 'disabled'}>${icon('eraser')}Clear</button></div>`;
  const base = (k) => k.split(':')[0];
  const well = (thumbs) => `<div class="well tray"><div class="ths" data-keep="ths">${thumbs || '<span class="hint">Tap photos, in any folder</span>'}</div></div>`;
  const gridThumbs = () => S.strip.map((k) => `<button class="th fit2" data-a="take" data-p="${k}" title="Take ${nameOf(base(k))} out">${small(base(k), 66, 46)}${icon('x')}</button>`).join('');
  const strip = () => {
    if (!S.on) return '';
    const n = S.strip.length;
    if (set.strip === 'keys') return `<div class="deck foot2"><div class="fr">${well(gridThumbs())}</div>${toolKeys()}${cull()}</div>`;
    if (set.strip === 'count') return `<div class="deck foot2">${S.tools ? `<div class="fr">${well(gridThumbs())}</div>` : ''}<div class="fr between"><button class="raised cnt" data-a="tools">${icon('filmstrip')}<b>${n}</b> ${n === 1 ? 'photo' : 'photos'}${icon(S.tools ? 'chevron-down' : 'chevron-up')}</button><button class="raised clr" data-a="clear" ${n ? '' : 'disabled'}>${icon('eraser')}Clear</button></div>${toolKeys()}</div>`;
    return `<div class="deck foot2 ${S.tools ? 'out' : ''}">${S.tools ? `<div class="drawer">${toolKeys()}${cull()}</div>` : ''}<div class="fr">${well(gridThumbs())}<button class="raised glow golay ${S.tools ? 'lit' : ''}" data-a="tools" ${n || S.tools ? '' : 'disabled'} aria-expanded="${S.tools}" aria-label="What to do with them">${icon(S.tools ? 'chevron-down' : 'wrench')}</button></div></div>`;
  };
  const grid = () => top(`<span class="num">${FOLDERS[S.folder].length}</span><button class="lk ${S.on ? 'raised glow lit' : 'raised glow'}" data-a="strip" aria-label="The strip" aria-pressed="${S.on}">${icon(set.icon ?? 'filmstrip')}</button><button class="lk plain">${icon('refresh-cw')}</button>`, icon('aperture'), 'editcur')
    + `<div class="rowf"><div class="fold">${Object.keys(FOLDERS).map((f) => `<button class="${f === S.folder ? 'on' : ''}" data-a="folder" data-f="${f}">${icon('folder')}${f}</button>`).join('')}</div></div><div class="gridg" data-keep="grid">${cells()}</div>${strip()}`;

  // --- the edit page ---
  const canvasKeys = () => {
    const has = having(S.cur).length;
    const k = (i, n, lit, a = 'asnow') => `<button class="raised glow ${lit ? 'lit' : ''}" data-a="${a}" aria-label="${n}" title="${n}">${icon(i)}</button>`;
    return k('crop', 'Crop') + k('zoom-in', 'Zoom') + k('venetian-mask', 'Masks') + (set.keys === 'bar' ? '' : k('layout-template', has ? 'Its layouts' : 'Lay it out', has, 'lay1'));
  };
  const editPage = () => top(`<button class="lk plain" data-a="asnow">${icon('undo-2')}</button><button class="lk plain" data-a="asnow">${icon('redo-2')}</button>${set.keys === 'bar' ? `<button class="lk raised glow ${having(S.cur).length ? 'lit' : ''}" data-a="lay1" aria-label="Layout">${icon('layout-template')}</button>` : ''}`, icon('check'), 'grid')
    + `<div class="crumb"><button data-a="grid">${S.folder}</button> / ${nameOf(S.cur)}</div><div class="work row2"><div class="stage ed"><img src="${src(S.cur)}" alt=""></div><div class="panel"><div class="heads"><div><h3>Raw toolbox</h3><button class="raised rawk" data-a="asnow">${icon('aperture')}As shot</button></div><div><h3>Canvas</h3><div class="ck ${set.well ? 'inwell' : ''}">${canvasKeys()}</div></div></div><div class="stepc"><b>Steps</b><i></i></div><div class="stepc"><span class="num">1</span><b>Levels</b><span class="hkm"><i></i></span></div><div class="stepc"><span class="num">2</span><b>Grain</b><span class="hkm"><i></i></span></div></div></div>`;

  // --- the size ---
  const sizes = () => {
    const one = S.strip.length === 1 && !isLay(base(S.strip[0])), k = phone() ? 9 : 13;
    return top('<span class="ttl">New layout</span>', icon('x'), 'back') + `<div class="body"><h2>Choose a size</h2><p class="muted small">300 DPI. ${S.strip.length} ${S.strip.length === 1 ? 'photo' : 'photos'} in the strip.</p><div class="papers">${one ? `<button class="paper" data-a="size" data-s="fit"><span class="fitp" style="width:${11 * k}px;height:${(11 * k) / RATIO}px"><img src="${src(base(S.strip[0]))}" alt=""></span>Fit the photo<small>as large as it is</small></button>` : ''}${SHEETS.map(([w, h]) => `<button class="paper" data-a="size" data-s="${w}x${h}"><span style="width:${w * k}px;height:${h * k}px"></span>${w} x ${h}</button>`).join('')}<button class="paper own" data-a="asnow"><span style="width:${6 * k}px;height:${6 * k}px">${icon('plus')}</span>Custom</button></div></div>`;
  };

  // --- the Layout page ---
  const copiesOf = (p) => L().items.filter((i) => i.p === p);
  const detail = (it) => { const l = L(), v = scale(it, l); return { v, txt: `${pct(v)} of full size`, size: `${inch(it.w)} x ${inch(it.h)} in` }; };
  const pageScreen = () => {
    const l = L();
    const [bw, bh] = S.box ?? [phone() ? 370 : 690, phone() ? 290 : 470];
    const k = Math.min(bw / l.w, bh / l.h); S.k = k;
    const sel = l.items.find((i) => i.id === S.sel);
    const tag = (i) => {
      if (i.t !== 'photo' || set.tag === 'row' || (set.tag !== 'all' && i.id !== S.sel)) return '';
      const c = copiesOf(i.p), d = detail(i);
      return `<span class="ptag ${d.v > 100 ? 'big' : ''}" style="left:${i.x * k + 5}px;top:${i.y * k + 5}px">${pct(d.v)}${c.length > 1 && set.count !== 'strip' ? `<i></i>${c.indexOf(i) + 1} of ${c.length}` : ''}</span>`;
    };
    const over = sel ? (sel.t === 'photo' ? `<div class="sb" data-item="${sel.id}" style="left:${sel.x * k}px;top:${sel.y * k}px;width:${sel.w * k}px;height:${sel.h * k}px"><i class="h rs" data-pull="${sel.id}"></i></div>` : '') : '';
    const thumbs = l.strip.map((p) => { const n = copiesOf(p).length; return `<button class="th st fit2 ${sel?.p === p ? 'cur' : ''}" data-a="put" data-p="${p}">${small(p, 66, 46)}${n ? (set.count === 'strip' ? `<b class="nb">${n}</b>` : `<b class="nb ok ${set.page ? 'page' : ''}">${icon(set.page ? 'file' : 'check')}</b>`) : ''}</button>`; }).join('');
    const rows = l.items.map((i) => {
      const cur = i.id === S.sel, c = i.t === 'photo' ? copiesOf(i.p) : [], d = i.t === 'photo' ? detail(i) : null;
      return `<div class="lcard ${cur ? 'cur' : ''}" data-row="${i.id}"><div class="lh"><span class="grip2">${icon('grip-vertical')}</span><button class="lname" data-a="pick" data-id="${i.id}">${icon(i.t === 'text' ? 'type' : isLay(i.p) ? 'layout-template' : 'image')}<span>${i.t === 'text' ? i.s : nameOf(i.p)}${c.length > 1 ? `<em>${c.indexOf(i) + 1} of ${c.length}</em>` : ''}</span></button>${d ? `<span class="pc ${d.v > 100 ? 'big' : ''}">${pct(d.v)}</span>` : ''}<span class="hkm"><i></i></span></div>${cur ? `<div class="lb2">${d ? `<div class="g4"><button class="raised" data-a="asnow">${icon('aperture')}Edit</button><button class="raised" data-a="asnow">${icon('crop')}Crop</button><button class="raised" data-a="asnow">${icon('scissors')}Cut out</button><button class="raised" data-a="asnow">${icon('flip-horizontal-2')}Flip</button></div><div class="szl"><span>Size</span><span>${d.size}</span></div><div class="szl"><span>Scale</span><span class="${d.v > 100 ? 'big' : ''}">${d.txt}</span></div>${d.v > 100 ? `<p class="warnl">Larger than its pixels: it prints at ${Math.round(l.dpi / (d.v / 100))} DPI.</p>` : ''}` : `<div class="sw">${COLORS.map((c2) => `<button style="--c:${c2}" class="${c2 === i.color ? 'on' : ''}" data-a="tint" data-c="${c2}" aria-label="${c2}"></button>`).join('')}</div>`}<div class="lend"><button class="raised sq2" data-a="dup" aria-label="Duplicate" title="Duplicate">${icon('copy')}</button><button class="raised sq2 red" data-a="del" aria-label="Delete" title="Delete">${icon('trash-2')}</button></div></div>` : ''}</div>`;
    }).join('');
    return top(`<button class="lk plain" data-a="asnow">${icon('undo-2')}</button><button class="lk plain" data-a="asnow">${icon('redo-2')}</button>`, icon('download'), 'export')
      + `<div class="crumb"><button data-a="${S.from === 'edit' ? 'editback' : 'grid'}">${S.from === 'edit' ? nameOf(S.cur) : S.folder}</button> / ${l.name}</div><div class="work row2"><div class="lcol"><div class="stage" data-a="none"><div class="onpage">${sheet(l, k, true)}${over}${l.items.map(tag).join('')}</div></div><div class="deck lst"><div class="fr">${well(thumbs)}<button class="raised golay" data-a="more" aria-label="Add photos">${icon('plus')}</button></div></div></div><div class="panel" data-keep="panel"><div class="lcard"><div class="lh pad"><span class="lname">${icon('file')}<span>${l.name}</span></span><span class="pc">${inch(l.w)} x ${inch(l.h)} in, ${l.dpi} DPI</span></div></div><div class="addr"><span>Add</span>${['square', 'circle'].map((s) => `<button class="raised" data-a="asnow">${icon(s)}</button>`).join('')}<button class="raised" data-a="text" aria-label="Text">${icon('type')}</button></div><div class="lcard"><div class="lh pad"><span class="lname">${icon('file')}<span>Background</span></span><button class="dot" style="background:${l.fill}" data-a="bg" aria-label="Its color"></button></div></div>${rows}</div></div>`;
  };

  const chooser = () => (S.pickLay ? `<div class="veil" data-a="nolay"><div class="sheetb"><div class="hd"><h2>Layouts with this photo</h2><button class="lk plain" data-a="nolay">${icon('x')}</button></div><div class="pages"><button class="pgk" data-a="newlay"><span class="blank">${icon('plus')}</span><b>New</b></button>${having(S.cur).map((l) => `<button class="pgk" data-a="openlay" data-id="${l.id}"><span class="mini">${small(l.id, 96, 96)}</span><b>${l.name}</b><span class="muted small">${inch(l.w)} x ${inch(l.h)}</span></button>`).join('')}</div></div></div>` : '');
  let sayT;
  const say = (t) => { S.said = t; clearTimeout(sayT); sayT = setTimeout(() => { S.said = ''; $('.said', dev)?.remove(); }, 2600); };
  function render() {
    // A desktop mockup is drawn at its full size, then shrunk to the column.
    const full = root.classList.contains('full');
    dev.style.transform = ''; root.style.height = '';
    if (!full && !phone()) { const f = Math.min(1, (root.clientWidth - 8) / 1080); dev.style.transform = `scale(${f})`; root.style.height = dev.offsetHeight * f + 8 + 'px'; }
    const kept = Object.fromEntries($$('[data-keep]', dev).map((e) => [e.dataset.keep, [e.scrollLeft, e.scrollTop]]));
    const draw = () => (dev.innerHTML = { grid, edit: editPage, size: sizes, page: pageScreen }[S.screen]() + chooser() + (S.said ? `<div class="said">${S.said}</div>` : ''));
    draw();
    if (S.screen === 'page') { const s = $('.stage', dev), box = [s.clientWidth - 40, s.clientHeight - 40]; if (!S.box || Math.abs(box[0] - S.box[0]) + Math.abs(box[1] - S.box[1]) > 1) { S.box = box; draw(); } }
    $$('[data-keep]', dev).forEach((e) => { const v = kept[e.dataset.keep]; if (v) [e.scrollLeft, e.scrollTop] = v; });
  }

  // --- what the keys do ---
  const newLayout = (w, h) => {
    const id = 'L' + ++ids + 9, p = S.strip.map(base);
    S.layouts.push({ id, name: `Layout ${S.layouts.length + 1}`, w, h, dpi: 300, fill: '#ffffff', strip: [...new Set(p)], items: [] });
    Object.assign(S, { lay: id, sel: null, screen: 'page', box: null });
  };
  const put = (p) => {
    const l = L(), n = l.items.filter((i) => i.t === 'photo').length, r = isLay(p) ? layout(p).w / layout(p).h : RATIO;
    const w = Math.min(l.w * (n ? 0.5 : 0.8), l.h * (n ? 0.4 : 0.6) * r), off = n ? ((n % 5) - 2) * 0.05 * l.w : 0;
    const it = pic(p, (l.w - w) / 2 + off, (l.h - w / r) / 2 + off, w, r); l.items.push(it); S.sel = it.id;
  };
  const toRow = () => requestAnimationFrame(() => { const p = $('.panel', dev), r = $(`[data-row="${S.sel}"]`, dev); if (p && r) p.scrollTo({ top: r.offsetTop - p.offsetTop - 8, behavior: 'smooth' }); });
  const act = {
    strip: () => { S.on = !S.on; S.tools = false; },
    folder: (d) => { S.folder = d.f; },
    fold: (d) => { S.open.has(d.p) ? S.open.delete(d.p) : S.open.add(d.p); },
    foldl: (d) => { const k = d.p + '/l'; S.open.has(k) ? S.open.delete(k) : S.open.add(k); },
    cell: (d) => {
      const p = base(d.p);
      if (S.on) { S.strip = S.strip.includes(d.p) ? S.strip.filter((q) => q !== d.p) : [...S.strip, d.p]; S.toEnd = true; } else if (isLay(p)) Object.assign(S, { lay: p, screen: 'page', sel: null, box: null, from: 'grid' });
      else Object.assign(S, { cur: p, screen: 'edit' });
    },
    take: (d) => { S.strip = S.strip.filter((q) => q !== d.p); if (!S.strip.length) S.tools = set.strip === 'count' && S.tools; },
    tools: () => { S.tools = !S.tools; }, clear: () => { S.strip = []; S.tools = false; },
    view: () => say('View: the strip\'s photos one by one, as today'),
    edit: () => { S.cur = base(S.strip.find((k) => !isLay(k)) ?? 'DSCF8150'); S.screen = 'edit'; },
    editcur: () => { S.screen = 'edit'; }, editback: () => { S.screen = 'edit'; },
    export: () => say(S.screen === 'page' ? 'PDF, JPEG, PNG or TIFF, as today' : 'Export: files or a contact sheet, as today'),
    keywords: () => say('Keywords for all of them, as today'), cull: () => say('Sets every photo in the strip, as today'), asnow: () => say('Works as it does now'),
    layout: () => { if (S.adding) { const l = layout(S.adding); l.strip = [...new Set([...l.strip, ...S.strip.map(base).filter((p) => p !== l.id)])]; Object.assign(S, { lay: S.adding, adding: null, screen: 'page', box: null, sel: null }); } else Object.assign(S, { screen: 'size', from: 'grid' }); },
    lay1: () => { S.from = 'edit'; if (having(S.cur).length) S.pickLay = true; else act.newlay(); },
    newlay: () => { S.strip = [S.cur]; Object.assign(S, { pickLay: false, screen: 'size', from: 'edit' }); },
    openlay: (d) => Object.assign(S, { lay: d.id, pickLay: false, screen: 'page', sel: null, box: null }), nolay: () => { S.pickLay = false; },
    back: () => { S.screen = S.from === 'edit' ? 'edit' : 'grid'; },
    grid: () => { S.screen = 'grid'; },
    size: (d) => { if (d.s === 'fit') { const w = PX / 300; newLayout(w, w / RATIO); L().items.push(pic(base(S.strip[0]), 0, 0, w)); S.sel = L().items[0].id; } else { const [w, h] = d.s.split('x').map(Number); newLayout(w, h); } },
    more: () => { S.adding = S.lay; S.strip = [...L().strip]; Object.assign(S, { screen: 'grid', on: true, tools: true }); say('Tap more photos, then Layout'); },
    // The first tap adds it. After that each tap goes to its next copy.
    put: (d) => { const c = copiesOf(d.p); if (!c.length) put(d.p); else S.sel = c[(c.findIndex((i) => i.id === S.sel) + 1) % c.length].id; toRow(); },
    pick: (d) => { S.sel = S.sel === +d.id ? null : +d.id; }, none: () => { S.sel = null; },
    dup: () => { const l = L(), i = l.items.find((x) => x.id === S.sel), c = { ...i, id: ++ids, x: i.x + l.w * 0.06, y: i.y + l.h * 0.06 }; l.items.push(c); S.sel = c.id; toRow(); },
    del: () => { const l = L(); l.items = l.items.filter((x) => x.id !== S.sel); S.sel = null; },
    text: () => { const l = L(), t = words('Your words', l.w / 2, l.h * 0.88, l.w * 0.07); l.items.push(t); S.sel = t.id; toRow(); },
    tint: (d) => { L().items.find((x) => x.id === S.sel).color = d.c; },
    bg: () => { const l = L(); l.fill = COLORS[(COLORS.indexOf(l.fill) + 1) % COLORS.length]; },
  };
  let moved = false;
  dev.addEventListener('click', (e) => {
    if (moved) { moved = false; return; }
    const b = e.target.closest('[data-a]'); if (!b || b.disabled || (e.target.closest('.sheetb') && b.classList.contains('veil'))) return;
    S.said = ''; act[b.dataset.a](b.dataset); render();
    if (S.toEnd) { S.toEnd = false; const t = $('.ths', dev); if (t) t.scrollLeft = 1e6; }
  });
  dev.addEventListener('pointerdown', (e) => {
    moved = false;
    const pull = e.target.closest('[data-pull]'), el = pull ?? e.target.closest('[data-item]'); if (!el || S.screen !== 'page') return;
    e.preventDefault();
    const it = L().items.find((i) => i.id === +(el.dataset.pull ?? el.dataset.item)), z = dev.getBoundingClientRect().width / dev.offsetWidth, was = { ...it }, r = it.w / it.h;
    const [x, y] = [e.clientX, e.clientY];
    moved = true; S.sel = it.id; render(); if (!pull) toRow();
    const move = (v) => { const dx = (v.clientX - x) / z / S.k, dy = (v.clientY - y) / z / S.k; if (pull) { it.w = clamp(was.w + Math.max(dx, dy * r), 0.4, L().w * 2); it.h = it.w / r; } else { it.x = was.x + dx; it.y = was.y + dy; } render(); };
    const end = () => { removeEventListener('pointermove', move); removeEventListener('pointerup', end); removeEventListener('pointercancel', end); setTimeout(() => (moved = false), 0); };
    addEventListener('pointermove', move); addEventListener('pointerup', end); addEventListener('pointercancel', end);
  });
  return { dev, render, reset: () => { start(); render(); }, S };
}
