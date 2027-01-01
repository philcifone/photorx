// One working mockup: the grid with its strip, the photos one by one, a photo's edit page and
// a much simplified Layout page. An option differs only by the settings it is mounted with
// (page.js), so all of them share this file.
const $ = (q, el = document) => el.querySelector(q), $$ = (q, el = document) => [...el.querySelectorAll(q)];
const icon = (n) => `<svg class="i i-${n}" viewBox="0 0 24 24" aria-hidden="true">${ICONS[n]}</svg>`;
const FOLDERS = {
  '07 Montana': ['DSCF8150', 'DSCF8129', 'DSCF8112', 'DSCF8171', 'DSCF7562', 'DSCF7604'],
  '07 Canada': ['DSCF8212', '_MG_9476', '_MG_9475', '_MG_9480'],
  '11 Birch woods': ['_MG_9956', '_MG_9877', '_MG_9766', '_MG_9752'],
};
const EDITED = new Set(['DSCF8150', 'DSCF8171', '_MG_9956']);
const COLORS = ['red', 'yellow', 'green', 'blue', 'purple'];
const src = (p) => `../layouts/photos/${p}.webp`;
const isLay = (p) => /^L\d/.test(p);

/** `how`: the option's settings. `state`: where its mockup starts. */
function mock(root, { how, state }) {
  const dev = $('.dev', root), S = {};
  const start = () => Object.assign(S, {
    screen: 'grid', folder: '07 Montana', on: false, strip: [], drawer: null, at: 0, list: [], adding: null, said: '',
    made: { edited: false, layouts: false }, marks: { DSCF8129: { stars: 4 }, DSCF8150: { flag: 1 }, DSCF8112: { color: 'blue' }, DSCF8171: { color: 'green' } },
    film: true, many: [], bin: false, chosen: [], busy: false,
    layouts: [
      { id: 'L1', name: 'Montana card', w: 7, h: 5, fill: '#f2ead6', photos: ['DSCF8150'] },
      { id: 'L2', name: 'Three from July', w: 8, h: 10, fill: '#ffffff', photos: ['DSCF8150', 'DSCF8129', 'DSCF8171'] },
    ],
  }, structuredClone(state));
  start();
  const phone = () => dev.classList.contains('phone');
  const layout = (id) => S.layouts.find((l) => l.id === id);
  const having = (p) => S.layouts.filter((l) => l.photos.includes(p));
  const nameOf = (p) => (isLay(p) ? layout(p).name : p + '.JPG');
  const cur = () => S.list[S.at];
  const mark = (p) => S.marks[p] ?? {};
  /** What the next screens work on: the strip, or else the photo in view. */
  const some = () => (S.on ? S.strip.length > 0 : S.screen !== 'grid');

  /** A page with its photos in even rows, `k` pixels to the inch. */
  const sheet = (l, k) => {
    const n = l.photos.length, cols = n <= (l.h > l.w ? 3 : 1) ? 1 : n <= 8 ? 2 : 3, rows = Math.max(1, Math.ceil(n / cols)), m = 0.4;
    const w = Math.min((l.w - m * (cols + 1)) / cols, ((l.h - m * (rows + 1)) / rows) * 1.5), h = w / 1.5;
    const x0 = (l.w - cols * w - (cols - 1) * m) / 2, y0 = (l.h - rows * h - (rows - 1) * m) / 2;
    return `<span class="sheet" style="width:${l.w * k}px;height:${l.h * k}px;background:${l.fill}">${l.photos.map((p, i) => `<img src="${src(p)}" alt="" draggable="false" style="left:${(x0 + (i % cols) * (w + m)) * k}px;top:${(y0 + Math.floor(i / cols) * (h + m)) * k}px;width:${w * k}px;height:${h * k}px">`).join('')}</span>`;
  };
  const small = (p, w, h) => { if (!isLay(p)) return `<img src="${src(p)}" alt="" draggable="false">`; const l = layout(p); return sheet(l, Math.min(w / l.w, h / l.h)); };

  // --- the top bar and its two tabs ---
  const line = (a, i, name, off, extra = '') => `<button class="line" data-a="${a}" ${off ? 'disabled' : ''} ${extra}>${icon(i)}<span>${name}</span></button>`;
  const left = () => `<div class="hang l ${S.drawer === 'left' ? 'open' : ''}"><nav class="dr">${line('grid', 'folders', 'All folders')}${how.home === 'menu' ? line('library', 'layout-template', 'Layouts') : ''}${line('asnow', 'settings', 'Settings')}</nav><div class="nm"><button data-a="grid">photoRx</button><button class="hdl" data-a="left" aria-label="Menu" aria-expanded="${S.drawer === 'left'}">${icon('chevron-down')}</button></div></div>`;
  const places = () => {
    const none = !some();
    return line('edit', 'aperture', 'Edit', none) + line('lay', 'layout-template', 'Layout', none) + (how.home === 'tab' ? `<hr>${line('library', 'folder', 'Your layouts')}` : '');
  };
  const right = () => {
    const open = S.drawer === 'right';
    // Picking for a layout: the tab is the way back to it, with them.
    if (S.adding) return `<div class="hang r"><button class="en" data-a="added" ${S.strip.length ? '' : 'disabled'}>${icon('plus')}Add${S.strip.length ? ' ' + S.strip.length : ''}</button></div>`;
    if (S.screen === 'edit' || S.screen === 'page') return `<div class="hang r"><button class="en" data-a="export1" aria-label="Export">${icon('download')}</button></div>`;
    const none = !some(), dead = none && how.home !== 'tab';
    const word = phone() ? '' : 'Edit';
    return `<div class="hang r ${open ? 'open' : ''}"><nav class="dr">${places()}</nav>${how.tab === 'whole'
      ? `<button class="en wide ${none ? 'dim' : ''}" data-a="right" ${dead ? 'disabled' : ''} aria-expanded="${open}" aria-label="Edit or Layout">${icon('aperture')}${word}${icon('chevron-down')}</button>`
      : `<div class="en wide split ${none ? 'dim' : ''}"><button data-a="edit" ${none ? 'disabled' : ''} aria-label="Edit">${icon('aperture')}${word}</button><button class="hdl" data-a="right" ${dead ? 'disabled' : ''} aria-expanded="${open}" aria-label="More places to go">${icon('chevron-down')}</button></div>`}</div>`;
  };
  const top = (mid) => `<div class="tb">${left()}<div class="mid">${mid}</div>${right()}</div>`;
  const crumb = (last) => `<div class="crumb"><button data-a="grid">${S.folder}</button> / ${last}</div>`;

  // --- the grid ---
  const head = () => {
    if (!S.on) return '';
    const n = S.strip.length, here = shown().filter((p) => !isLay(p)), whole = here.length > 0 && here.every((p) => S.strip.includes(p)), some = shown().some((p) => S.strip.includes(p));
    if (S.adding) return `<div class="sh"><button class="x" data-a="unadd" aria-label="Back to the layout">${icon('x')}</button><span class="grow">Add to <b>${layout(S.adding).name}</b></span></div>`;
    const x = `<button class="x ${!n && how.glow !== 'hint' ? 'glowing' : ''}" data-a="leave" aria-label="Stop selecting" title="Stop selecting (Escape)">${icon('x')}</button>`;
    if (how.head === 'done') return `<div class="sh three"><button class="t" data-a="leave">Done</button><b>${n} selected</b><button class="t" data-a="${whole ? 'none' : 'all'}">${whole ? 'Deselect all' : 'Select all'}</button></div>`;
    if (how.head === 'flip') return `<div class="sh three">${x}<b>${n} selected</b><button class="t" data-a="${whole ? 'none' : 'all'}">${whole ? 'Deselect all' : 'Select all'}</button></div>`;
    return `<div class="sh">${x}<b class="grow">${n} selected</b><button class="t" data-a="none" ${some ? '' : 'disabled'} title="Take the photos shown here off">None</button><button class="t" data-a="all" ${whole ? 'disabled' : ''} title="Every photo shown here">All</button></div>`;
  };
  const filters = () => {
    const k = (i, n, on, a = 'asnow', cls = 'key') => `<button class="${cls} ${on ? 'on' : ''}" data-a="${a}" aria-label="${n}" title="${n}">${icon(i)}</button>`;
    const glow = (i, n, on, a) => `<button class="raised glow ${on ? 'lit' : ''}" data-a="${a}" aria-pressed="${on}" aria-label="${n}" title="${n}">${icon(i)}</button>`;
    return `<div class="flt"><div class="g"><button class="key on w" data-a="asnow">All</button>${k('flag', 'Picks')}${k('flag-off', 'Rejects')}${k('circle-slash', 'Unflagged')}</div><div class="g">${COLORS.map((c) => `<button class="key" data-a="asnow" aria-label="${c} label"><span class="label-dot" style="--c:var(--label-${c})"></span></button>`).join('')}</div><div class="g made">${glow('aperture', 'Edited photos', S.made.edited, 'fedited')}${how.home === 'filter' ? glow('layout-template', 'Layouts', S.made.layouts, 'flayouts') : ''}</div></div>
    <div class="flt"><button class="key w" data-a="asnow">Oldest</button><div class="g">${[1, 2, 3, 4, 5].map((n) => k('star', n + ' stars or more')).join('')}</div><div class="g">${k('tag', 'Keyword')}${k('search', 'Find')}</div>${how.folderExport ? `<span class="grow"></span>${k(how.folderExport, 'Export this folder')}` : ''}</div>`;
  };
  const shown = () => {
    const { edited, layouts } = S.made, all = FOLDERS[S.folder];
    if (!edited && !layouts) return all;
    const mine = layouts ? S.layouts.filter((l) => l.fresh || l.photos.some((p) => all.includes(p))).map((l) => l.id) : [];
    return [...(edited ? all.filter((p) => EDITED.has(p)) : []), ...mine];
  };
  const cell = (p) => {
    const m = mark(p), n = isLay(p) ? 0 : having(p).length, size = phone() ? 110 : 180;
    const marks = [m.flag === 1 ? icon('flag') : m.flag === -1 ? icon('flag-off') : '', m.stars ? `<span class="str">${icon('star')}${m.stars}</span>` : '', m.color ? `<i class="cdot" style="background:var(--label-${m.color})"></i>` : '', EDITED.has(p) ? `<span class="ed">${icon('aperture')}</span>` : ''].join('');
    return `<button class="gc ${S.on && S.strip.includes(p) ? 'in' : ''}" ${m.color ? `style="--ring:var(--label-${m.color})"` : ''} data-a="cell" data-p="${p}" aria-label="${nameOf(p)}"><span class="sq">${small(p, size, size)}${n ? `<span class="kd left">${icon('layout-template')}${n > 1 ? n : ''}</span>` : ''}</span><span class="mk">${isLay(p) ? `<span class="ln1">${nameOf(p)}</span>` : marks ? `<span class="pill">${marks}</span>` : ''}</span></button>`;
  };
  const cells = () => (S.made.layouts ? `<button class="gc" data-a="fresh"><span class="sq"><span class="blank">${icon('plus')}</span></span><span class="mk">New layout</span></button>` : '') + shown().map(cell).join('');
  const strip = () => {
    if (!S.on) return '';
    const n = S.strip.length, pick = how.bin === 'pick';
    const thumbs = S.strip.map((p) => `<button class="th ${S.chosen.includes(p) ? 'on fr' : ''}" data-a="${pick ? 'choose' : 'take'}" data-p="${p}" aria-label="${pick ? 'Choose' : 'Take off'} ${nameOf(p)}">${small(p, 66, 46)}${pick ? '' : icon('x')}</button>`).join('');
    const bin = n && !S.adding ? (S.bin ? `<button class="raised binall" data-a="empty">${icon('trash-2')}Take all ${n} off</button>` : `<button class="binn ${S.chosen.length ? 'hot' : ''}" data-a="bin" aria-label="${S.chosen.length ? 'Take the chosen off' : 'Empty the strip'}">${icon('trash-2')}</button>`) : '';
    const tab = S.adding ? '' : `<button class="xtab ${n ? '' : how.glow === 'hint' ? '' : 'glowing'}" data-a="leave" aria-label="Stop selecting" title="Stop selecting. The strip keeps its photos"><svg viewBox="0 0 60 32" aria-hidden="true"><path d="M 0 32 C 12.6 32 10.4 0 23 0 L 37 0 C 49.6 0 47.4 32 60 32 Z"/></svg>${icon('x')}</button>`;
    return `<div class="deck ft">${tab}<div class="well tray wb"><div class="ths" data-keep="ths">${thumbs || `<span class="hint">${how.glow === 'hint' ? 'Tap photos, or X to leave' : 'Tap photos, in any folder'}</span>`}</div>${bin}</div>${S.adding ? '' : `<button class="raised golay" data-a="next" ${S.strip.some((p) => !isLay(p)) ? '' : 'disabled'} aria-label="Go through them one by one" title="Go through them one by one">${icon(how.next)}</button>`}</div>`;
  };
  const grid = () => {
    const held = !S.on && S.strip.length > 0;
    return top(`${held ? `<button class="raised held" data-a="bring" aria-label="Bring back the strip, ${S.strip.length} on it" title="Bring back the strip">${icon('filmstrip')}<b>${S.strip.length}</b></button>` : `<span class="num">${FOLDERS[S.folder].length} photos</span>`}<button class="lk plain" data-a="asnow" aria-label="Refresh">${icon('refresh-cw')}</button>`)
      + `<div class="rowf"><div class="fold">${Object.keys(FOLDERS).map((f) => `<button class="${f === S.folder ? 'on' : ''}" data-a="folder" data-f="${f}">${icon('folder')}${f}</button>`).join('')}</div></div><div class="deck top2">${head()}${filters()}</div><div class="gridg" data-keep="grid">${cells()}</div>${strip()}`;
  };

  // --- the photos one by one ---
  const dash = () => {
    const m = shared(), key = (a, i, n, on = false, tint = '', v = '') => `<button class="key ${on ? 'on' : ''}" data-a="${a}" data-v="${v}" aria-label="${n}" title="${n}" ${tint ? `style="--tint:${tint}"` : ''}>${icon(i)}</button>`;
    const flags = key('flag', 'flag', 'Pick', m.flag === 1, 'var(--key-pick)', 1) + key('flag', 'flag-off', 'Reject', m.flag === -1, 'var(--label-red)', -1);
    const stars = [1, 2, 3, 4, 5].map((n) => key('stars', 'star', `${n} stars`, m.stars >= n, 'var(--label-yellow)', n)).join('');
    const colors = COLORS.map((c) => `<button class="key ${m.color === c ? 'on' : ''}" data-a="color" data-v="${c}" aria-label="${c} label" style="--tint:var(--label-${c})"><span class="label-dot" style="--c:var(--label-${c})"></span></button>`).join('');
    const turn = key('turn', 'rotate-cw', 'Turn right'), undo = key('asnow', 'undo-2', 'Undo'), words = key('words', 'tag', 'Keywords'), out = key('out', 'download', 'Export');
    const g = (...a) => `<div class="g">${a.join('')}</div>`;
    const rows = how.dash === 'words'
      ? `<div class="dr1">${g(flags)}${g(stars)}</div><div class="dr1">${g(colors)}${g(turn, undo)}</div><div class="dr1 big"><button class="raised" data-a="words">${icon('tag')}Keywords</button><button class="raised" data-a="out">${icon('download')}Export</button></div>`
      : `<div class="dr1">${g(flags)}${g(stars)}${g(turn)}</div><div class="dr1">${g(colors)}${g(undo, words, out)}</div>`;
    return `<div class="deck dash"><div class="keys1">${rows}</div></div>`;
  };
  const targets = () => (S.many.length ? S.many : [cur()]);
  const shared = () => { const ms = targets().map(mark), same = (k) => (ms.every((m) => m[k] === ms[0][k]) ? ms[0][k] : undefined); return { flag: same('flag'), stars: same('stars'), color: same('color') }; };
  /** The strip under the photo: which one is in view, and which the keys work on. */
  const cullStrip = () => {
    if (!S.fromStrip || !S.film || S.list.length < 2) return '';
    const n = S.many.length, badge = { flag: 'flag', check: 'check' }[how.badge];
    const thumbs = S.list.map((p) => { const on = n ? S.many.includes(p) : p === cur(); return `<button class="th fr ${on ? 'on' : ''} ${n && p === cur() ? 'now' : ''}" data-a="frame" data-p="${p}" aria-pressed="${on}" aria-label="${nameOf(p)}">${small(p, 66, 46)}${n && on && badge ? `<b class="bd">${icon(badge)}</b>` : ''}</button>`; }).join('');
    return `<div class="deck ft cs"><div class="well tray"><div class="ths ${n ? 'many' : ''}" data-keep="cths">${thumbs}</div></div><button class="raised golay ${n ? 'on' : ''}" data-a="every" aria-label="${n ? 'Back to one photo' : 'Mark them all'}" title="${n ? 'Back to one photo' : 'Mark them all'}">${n ? `<b>${n}</b>${icon('x')}` : icon('check-check')}</button></div>`;
  };
  const view = () => top(`<span class="num">${S.at + 1} of ${S.list.length}</span>${S.fromStrip ? `<button class="raised held ${S.film ? 'on' : ''}" data-a="film" aria-pressed="${S.film}" aria-label="The strip" title="Show or hide the strip">${icon('filmstrip')}<b>${S.list.length}</b></button>` : ''}`) + crumb(nameOf(cur()))
    + `<div class="stage one" data-swipe><img src="${src(cur())}" alt="${nameOf(cur())}" draggable="false" style="rotate:${mark(cur()).turn ?? 0}deg"><button class="sd l" data-a="prev" ${S.at ? '' : 'disabled'} aria-label="Previous">${icon('chevron-left')}</button><button class="sd r" data-a="after" ${S.at < S.list.length - 1 ? '' : 'disabled'} aria-label="Next">${icon('chevron-right')}</button></div>${cullStrip()}${dash()}`;

  // --- the edit page and the Layout page ---
  const edit = () => {
    const k = (i, n, a = 'asnow') => `<button class="raised glow" data-a="${a}" aria-label="${n}" title="${n}">${icon(i)}</button>`;
    return top(`<button class="lk plain" data-a="asnow" aria-label="Undo">${icon('undo-2')}</button><button class="lk plain" data-a="asnow" aria-label="Redo">${icon('redo-2')}</button>`) + crumb(nameOf(cur())) + `<div class="wl ${S.busy ? 'on' : ''}"><u></u></div>`
      + `<div class="work row2"><div class="stage one"><img src="${src(cur())}" alt="" draggable="false"></div><div class="panel">${S.list.length > 1 ? `<div class="pos"><button class="lk plain" data-a="prev" ${S.at ? '' : 'disabled'} aria-label="Previous">${icon('chevron-left')}</button>${S.at + 1} of ${S.list.length}<button class="lk plain" data-a="after" ${S.at < S.list.length - 1 ? '' : 'disabled'} aria-label="Next">${icon('chevron-right')}</button></div>` : ''}<div class="heads"><div><h3>Raw toolbox</h3><button class="raised rawk" data-a="asnow">${icon('aperture')}As shot</button></div><div><h3>Canvas</h3><div class="ck inwell">${k('crop', 'Crop')}${k('zoom-in', 'Zoom')}${k('venetian-mask', 'Masks')}${k('layout-template', 'Layout', 'lay1')}</div></div></div><div class="stepc ${S.busy ? 'busy' : ''} ${how.gap ?? ''}"><b>Steps</b><i><u></u></i></div>${how.busy ? `<button class="button try" data-a="busy">${S.busy ? 'Stop working' : 'Pretend to work'}</button>` : ''}</div></div>`;
  };
  const page = () => {
    const l = layout(S.lay), k = Math.min((phone() ? 350 : 680) / l.w, (phone() ? 400 : 430) / l.h);
    return top(`<button class="lk plain" data-a="asnow" aria-label="Undo">${icon('undo-2')}</button><button class="lk plain" data-a="asnow" aria-label="Redo">${icon('redo-2')}</button>`) + crumb(l.name)
      + `<div class="stage one">${sheet(l, k)}</div><div class="deck ft"><div class="well tray"><div class="ths">${l.photos.map((p) => `<span class="th">${small(p, 66, 46)}</span>`).join('') || '<span class="hint">Add photos with +</span>'}</div></div><button class="raised golay" data-a="more" aria-label="Add photos">${icon('plus')}</button></div>`;
  };
  /** The sizes, and above them the layouts the photo is on already. */
  const size = () => {
    const ps = S.forLay, k = phone() ? 9 : 13, its = ps.length === 1 && how.its !== 'card' ? having(ps[0]) : [];
    return top('') + `<div class="crumb"><button data-a="unsize">Back</button> / New layout</div><div class="body">${its.length ? `<h2>Open one it is on</h2><div class="papers">${its.map((l) => `<button class="paper" data-a="cell" data-p="${l.id}">${sheet(l, k)}${l.name}</button>`).join('')}</div><h2>Or start a new one</h2>` : '<h2>Choose a size</h2>'}<div class="papers">${ps.length === 1 ? `<button class="paper" data-a="size"><span style="width:${9 * k}px;height:${6 * k}px"><img class="fitp" src="${src(ps[0])}" alt=""></span>Fit the photo</button>` : ''}${[[4, 6], [5, 7], [8, 10], [8.5, 11]].map(([w, h]) => `<button class="paper" data-a="size"><span style="width:${w * k}px;height:${h * k}px"></span>${w} x ${h}</button>`).join('')}</div></div>`;
  };
  /** The layouts there are, as today's sheet: where they live in the menus' options. */
  const library = () => (S.shelf ? `<div class="veil" data-a="noshelf"><div class="sheetb"><div class="hd"><h2>Layouts of ${nameOf(cur())}</h2><button class="lk plain" data-a="noshelf" aria-label="Close">${icon('x')}</button></div><div class="pages"><button class="pgk" data-a="another"><span class="blank2">${icon('plus')}</span><b>New layout</b></button>${S.shelf.map((l) => `<button class="pgk" data-a="cell" data-p="${l.id}"><span class="mini">${sheet(l, Math.min(100 / l.w, 100 / l.h))}</span><b>${l.name}</b></button>`).join('')}</div></div></div>` : '');

  let sayT;
  const say = (t) => { S.said = t; clearTimeout(sayT); sayT = setTimeout(() => { S.said = ''; $('.said', dev)?.remove(); }, 2600); };
  const quart = 'cubic-bezier(.25,1,.5,1)', still = matchMedia('(prefers-reduced-motion: reduce)');
  const ths = () => $('[data-keep=ths]', dev);
  /** Where each photo of the grid's strip lies, in its own pixels. */
  const places0 = () => { const t = ths(); return t && new Map($$('.th', t).map((e) => [e.dataset.p, { x: e.offsetLeft - t.scrollLeft, el: e }])); };
  /** The strip's photos go from where they were to where they are now. */
  function slide(before) {
    const t = ths(); if (!t || !before || still.matches) return;
    const lift = how.anim !== 'scan', gone = [...before].filter(([p]) => !S.strip.includes(p));
    gone.forEach(([, { x, el }], i) => {
      const g = el.cloneNode(true); g.className = 'th ghost'; g.style.left = x + t.scrollLeft + 'px'; t.append(g);
      const to = lift ? { opacity: 0, transform: 'translateY(-26px) scale(.96)' } : { opacity: 0, transform: 'scaleX(.05) scaleY(.9)' };
      g.animate([{ opacity: 1, transform: 'none' }, to], { duration: lift ? 200 : 180, delay: gone.length > 1 ? Math.min(i * 25, 200) : 0, easing: lift ? 'ease-out' : 'linear', fill: 'both' }).onfinish = () => g.remove();
    });
    let k = 0;
    $$('.th:not(.ghost)', t).forEach((e) => {
      const was = before.get(e.dataset.p), x = e.offsetLeft - t.scrollLeft;
      if (!was) e.animate([{ opacity: 0, transform: 'translateX(26px)' }, { opacity: 1, transform: 'none' }], { duration: 240, easing: quart });
      else if (Math.abs(was.x - x) > 0.5) e.animate([{ transform: `translateX(${was.x - x}px)` }, { transform: 'none' }], { duration: lift ? 360 : 200, delay: lift ? 60 + Math.min(k++, 5) * 22 : 0, easing: quart, fill: 'backwards' });
    });
  }
  function render() {
    // A desktop mockup is drawn at its full size, then shrunk to the column.
    const full = root.classList.contains('full');
    dev.style.transform = ''; root.style.height = '';
    if (!full && !phone()) { const f = Math.min(1, (root.clientWidth - 8) / 1080); dev.style.transform = `scale(${f})`; root.style.height = dev.offsetHeight * f + 8 + 'px'; }
    const kept = Object.fromEntries($$('[data-keep]', dev).map((e) => [e.dataset.keep, [e.scrollLeft, e.scrollTop]]));
    const before = places0();
    dev.innerHTML = { grid, view, edit, page, size }[S.screen]() + (S.drawer ? '<button class="behind" data-a="shut" aria-label="Close the menu"></button>' : '') + library() + (S.said ? `<div class="said" role="status">${S.said}</div>` : '');
    $$('[data-keep]', dev).forEach((e) => { const v = kept[e.dataset.keep]; if (v) [e.scrollLeft, e.scrollTop] = v; });
    slide(before);
  }

  // --- what the keys do ---
  const photos = () => S.strip.filter((p) => !isLay(p));
  const go = (screen) => {
    if (S.screen === 'grid') { S.list = photos(); S.at = 0; S.fromStrip = true; if (!S.list.length) return say('Only layouts are on the strip'); }
    Object.assign(S, { many: [], film: true, screen });
  };
  /** The next photo; with several marked, the next of those. */
  const step = (by) => { const l = S.many.length > 1 ? S.list.filter((p) => S.many.includes(p)) : S.list, i = l.indexOf(cur()) + by; if (l[i]) S.at = S.list.indexOf(l[i]); };
  const decide = (k, v) => targets().forEach((p) => { S.marks[p] = { ...mark(p), [k]: v }; });
  const newLayout = (ps) => { const id = 'L' + (S.layouts.length + 1) + 'n'; S.layouts.push({ id, name: `Layout ${S.layouts.length + 1}`, w: 8, h: 10, fill: '#ffffff', photos: [...new Set(ps)], fresh: true }); Object.assign(S, { lay: id, screen: 'page', shelf: null }); };
  const sizes = (ps) => Object.assign(S, { forLay: ps, was: S.screen, screen: 'size' });
  const act = {
    unsize: () => { S.screen = S.was; }, busy: () => { S.busy = !S.busy; },
    folder: (d) => { S.folder = d.f; },
    cell: (d) => {
      S.shelf = null;
      if (S.on && S.screen === 'grid') { S.strip = S.strip.includes(d.p) ? S.strip.filter((q) => q !== d.p) : [...S.strip, d.p]; S.toEnd = true; } else if (isLay(d.p)) Object.assign(S, { lay: d.p, screen: 'page' });
      else { const l = shown().filter((p) => !isLay(p)); Object.assign(S, { list: l, at: l.indexOf(d.p), fromStrip: false, many: [], screen: 'view' }); }
    },
    take: (d) => { S.strip = S.strip.filter((q) => q !== d.p); },
    all: () => { S.strip = [...new Set([...S.strip, ...shown()])]; }, none: () => { const s = shown(); S.strip = S.strip.filter((p) => !s.includes(p)); },
    leave: () => { S.on = S.bin = false; S.chosen = []; }, bring: () => { S.on = true; },
    next: () => go('view'), edit: () => go('edit'),
    lay: () => sizes(S.screen === 'grid' ? photos() : S.many.length ? S.many : S.fromStrip ? S.list : [cur()]), lay1: () => (how.its === 'card' && having(cur()).length ? (S.shelf = having(cur())) : sizes([cur()])), fresh: () => sizes([]),
    left: () => { S.drawer = S.drawer === 'left' ? null : 'left'; S.stay = true; }, right: () => { S.drawer = S.drawer === 'right' ? null : 'right'; S.stay = true; }, shut: () => {},
    noshelf: () => { S.shelf = null; },
    grid: () => { S.screen = 'grid'; S.adding = null; },
    more: () => { Object.assign(S, { adding: S.lay, kept: S.strip, strip: [], screen: 'grid', on: true, made: { edited: false, layouts: false } }); },
    unadd: () => { Object.assign(S, { lay: S.adding, adding: null, strip: S.kept ?? [], on: false, screen: 'page' }); },
    added: () => { const l = layout(S.adding); l.photos = [...new Set([...l.photos, ...photos()])]; act.unadd(); },
    prev: () => step(-1), after: () => step(1),
    film: () => { S.film = !S.film; S.many = []; },
    every: () => { S.many = S.many.length ? [] : [...S.list]; },
    // A tap shows the photo; once several are marked, it adds and removes, as in the grid.
    frame: (d) => {
      const p = d.p, at = S.list.indexOf(p);
      if (!S.many.length && how.marking !== 'tap') { S.at = at; return; }
      if (S.many.includes(p)) S.many = S.many.filter((q) => q !== p); else { S.many = [...S.many, p]; S.at = at; }
      if (S.many.length && !S.many.includes(cur())) S.at = S.list.indexOf(S.many[0]);
      if (S.many.length === 1 && how.marking !== 'tap') S.many = [];
    },
    bin: () => { if (S.chosen.length) { S.strip = S.strip.filter((p) => !S.chosen.includes(p)); S.chosen = []; } else S.bin = !S.bin; }, empty: () => { S.strip = []; S.bin = false; },
    choose: (d) => { S.chosen = S.chosen.includes(d.p) ? S.chosen.filter((p) => p !== d.p) : [...S.chosen, d.p]; },
    size: () => newLayout(S.forLay),
    flag: (d) => { const v = +d.v, m = shared(); decide('flag', m.flag === v ? undefined : v); },
    stars: (d) => { const v = +d.v, m = shared(); decide('stars', m.stars === v ? undefined : v); },
    color: (d) => { const m = shared(); decide('color', m.color === d.v ? undefined : d.v); },
    turn: () => targets().forEach((p) => { S.marks[p] = { ...mark(p), turn: (mark(p).turn ?? 0) + 90 }; }),
    words: () => say(S.many.length ? `Keywords for these ${S.many.length}` : 'Keywords for this photo'), out: () => say(S.many.length ? `Export these ${S.many.length}` : 'Export this photo'),
    another: () => { S.shelf = null; sizes([cur()]); }, export1: () => say('Export, as now'), asnow: () => say('Works as it does now'),
    fedited: () => { S.made.edited = !S.made.edited; }, flayouts: () => { S.made.layouts = !S.made.layouts; },
  };
  // Press and hold starts selecting, with that photo; Ctrl or Shift with a click does too.
  let hold, held = false;
  dev.addEventListener('pointerdown', (e) => {
    held = false; clearTimeout(hold);
    const sw = e.target.closest('[data-swipe]'), f = how.marking !== 'tap' && !S.many.length && e.target.closest('[data-a=frame]'), c = f || e.target.closest('.gc[data-p]'), x = e.clientX, y = e.clientY;
    if (sw && !e.target.closest('button')) addEventListener('pointerup', (u) => { const dx = u.clientX - x; if (Math.abs(dx) > 40) { act[dx < 0 ? 'after' : 'prev'](); render(); } }, { once: true });
    if (!c || (S.on && !f)) return;
    hold = setTimeout(() => { held = true; if (f) { S.many = [...new Set([cur(), f.dataset.p])]; S.at = S.list.indexOf(f.dataset.p); return render(); } S.on = true; if (!S.strip.includes(c.dataset.p)) S.strip.push(c.dataset.p); render(); }, 420);
    const off = (v) => { if (v.type === 'pointermove' && Math.hypot(v.clientX - x, v.clientY - y) < 8) return; clearTimeout(hold); ['pointermove', 'pointerup', 'pointercancel'].forEach((t) => removeEventListener(t, off)); };
    ['pointermove', 'pointerup', 'pointercancel'].forEach((t) => addEventListener(t, off));
  });
  dev.addEventListener('contextmenu', (e) => e.preventDefault());
  dev.addEventListener('click', (e) => {
    if (held) { held = false; return; }
    const b = e.target.closest('[data-a]'); if (S.bin && !b) { S.bin = false; return render(); } if (!b || b.disabled || (e.target.closest('.sheetb') && b.classList.contains('veil'))) return;
    S.said = ''; S.stay = false;
    if (b.dataset.a === 'cell' && !S.on && S.screen === 'grid' && (e.ctrlKey || e.metaKey || e.shiftKey)) S.on = true;
    if (b.dataset.a === 'frame' && !S.many.length && (e.ctrlKey || e.metaKey || e.shiftKey)) S.many = [cur()];
    if (S.bin && !['bin', 'empty'].includes(b.dataset.a)) S.bin = false;
    act[b.dataset.a](b.dataset); if (!S.stay) S.drawer = null; render();
    if (S.toEnd) { S.toEnd = false; const t = $('.ths', dev); if (t) t.scrollLeft = 1e6; }
  });
  return { dev, render, reset: () => { start(); render(); }, S };
}
