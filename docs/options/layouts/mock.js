// One working mockup of Layouts: grid, tray, page. Everything is measured in inches of
// the page, as the real one would be. An option differs only by the settings it is
// mounted with (page.js), so all of them share this file.
const $ = (q, el = document) => el.querySelector(q), $$ = (q, el = document) => [...el.querySelectorAll(q)];
const icon = (n) => `<svg class="i" viewBox="0 0 24 24" aria-hidden="true">${ICONS[n]}</svg>`;
const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);
const clamp = (v, a, b) => Math.min(b, Math.max(a, v));

const FOLDERS = {
  '07 Montana': ['DSCF8129', 'DSCF8150', 'DSCF8112', 'DSCF8171'],
  '07 Canada': ['DSCF8212', '_MG_9476', '_MG_9475', '_MG_9480'],
  '11 Birch woods': ['_MG_9956', '_MG_9877', '_MG_9766', '_MG_9752'],
  '09 Water towers': ['_MG_6136', '_MG_5912', '_MG_6100'],
  '10 Movie cameras': ['DSCF7562', 'DSCF7604'],
};
const CUT = { _MG_9956: 325 / 395 }; // the one with a cutout, and its proportions
const src = (p, cut) => `photos/${p}${cut ? '-cut' : ''}.webp`;
const SIZES = [[4, 6], [5, 7], [8, 8], [8, 10], [8.5, 11]];
const FONTS = ['Young Serif', 'EB Garamond', 'Outfit Variable', 'Courier Prime'];
const COLORS = ['#ffffff', '#f2ead6', '#161616', '#b23a2e', '#d79921', '#4f6b4a', '#3f6f8f'];
let ids = 0;
/** A fill is a color, or a gradient: two colors, its direction, how long the change takes (len, a share of
 *  the thing) and where its middle is (mid). The one tool below makes it, for whatever takes a color. */
const isGrad = (f) => !!f && typeof f === 'object';
const css = (f) => (isGrad(f) ? `linear-gradient(${180 + f.turn}deg,${f.c[0]} ${f.mid - f.len / 2}%,${f.c[1]} ${f.mid + f.len / 2}%)` : f);
const grad = (a, b, more) => ({ c: [a, b], turn: 0, len: 100, mid: 50, ...more });
const photo = (p, x, y, w, h, more) => ({ id: ++ids, t: 'photo', p, x, y, w, h, z: 1, ox: 0, oy: 0, r: 0, ...more });
const text = (words, x, y, w, size, more) => ({ id: ++ids, t: 'text', words, x, y, w, h: size * 1.25, size, font: 0, color: '#161616', r: 0, ...more });
const shape = (x, y, w, h, more) => ({ id: ++ids, t: 'shape', x, y, w, h, r: 0, ...more });

/** The two real pages of the brainstorm. */
const CARDS = {
  birth: () => ({ name: 'Birth announcement', W: 5, H: 7, bg: grad('#fffdf6', '#ead9bd'), items: [
    photo('DSCF8112', .35, .35, 4.3, 4.3, { ox: .2 }), shape(.2, .2, 4.6, 6.6, { line: '#b99a62' }),
    text('Wren Adair', .35, 4.85, 4.3, .62), text('October 3, 2026', .35, 5.65, 4.3, .24, { font: 1 }), text('7 lb 4 oz, 20 inches', .35, 5.98, 4.3, .24, { font: 1 })] }),
  five: () => ({ name: 'North, 2022', W: 8, H: 10, bg: '#ffffff', items: [
    photo('DSCF8212', .4, .4, 7.2, 4.6), photo('DSCF8129', .4, 5.15, 3.53, 2), photo('_MG_9476', 4.07, 5.15, 3.53, 2), photo('DSCF8171', .4, 7.3, 3.53, 2), photo('_MG_9480', 4.07, 7.3, 3.53, 2),
    text('Montana and Alberta, July', .4, 9.42, 7.2, .24, { font: 1 })] }),
  wallets: () => ({ name: 'Two wallets', W: 4, H: 6, bg: '#ffffff', items: [photo('DSCF7604', .25, .4, 3.5, 2.5), photo('DSCF7604', .25, 3.1, 3.5, 2.5)] }),
};

/** A page drawn `k` pixels to the inch. `live` adds what can be taken hold of. */
function draw(L, k, live) {
  const px = (v) => (v * k).toFixed(2) + 'px';
  const b = L.bleed ? .125 : 0; // picture past the cut, on each side
  const out = L.items.filter((i) => !i.off).map((i) => {
    let { x, y, w, h } = i;
    if (b && i.t === 'photo' && !i.cut && !i.r) { // one that touches the edge goes past it
      if (x <= .02) { w += b; x -= b; } if (y <= .02) { h += b; y -= b; }
      if (i.x + i.w >= L.W - .02) w += b; if (i.y + i.h >= L.H - .02) h += b;
    }
    const at = `left:${px(x)};top:${px(y)};width:${px(w)};height:${px(h)};transform:rotate(${i.r}deg)`;
    let inner = '';
    if (i.t === 'photo') {
      const a = i.cut ? CUT[i.p] : 1.5, s = Math.max(w / a, h) * i.z, iw = a * s, f = i.fx;
      inner = `<span class="win-in"><img src="${src(i.p, i.cut)}" alt="" draggable="false" style="width:${px(iw)};height:${px(s)};left:${px((w - iw) / 2 * (1 - i.ox))};top:${px((h - s) / 2 * (1 - i.oy))};transform:scaleX(${i.flip ? -1 : 1});${f ? `filter:brightness(${1 + f.b / 100}) saturate(${1 + f.s / 100})` : ''}"></span>`;
    } else if (i.t === 'text') inner = `<span class="words" style="font:400 ${px(i.size)}/1.25 '${FONTS[i.font]}',serif;${isGrad(i.color) ? `background:${css(i.color)};-webkit-background-clip:text;background-clip:text;color:transparent` : `color:${i.color}`}">${esc(i.words) || '&nbsp;'}</span>`;
    else { const rad = i.round ? 'border-radius:50%;' : '';
      inner = `${i.fill ? `<span class="shp" style="${rad}background:${css(i.fill)}"></span>` : ''}${i.line ? `<span class="shp rim" style="${rad}padding:${px(i.lw ?? .02)};background:${css(i.line)}"></span>` : ''}`; }
    return `<div class="it i-${i.t}" ${live ? `data-id="${i.id}"` : ''} style="${at}">${inner}</div>`;
  }).join('');
  const back = css(L.bg);
  const marks = L.bleed ? [[0, 0], [1, 0], [0, 1], [1, 1]].map(([a, c]) => `<i class="cm" style="left:${px(a * L.W + (a ? .16 : -.36))};top:${px(c * L.H)};width:${px(.2)};height:1px"></i><i class="cm" style="top:${px(c * L.H + (c ? .16 : -.36))};left:${px(a * L.W)};height:${px(.2)};width:1px"></i>`).join('') : '';
  return `<div class="pg" style="width:${px(L.W)};height:${px(L.H)}"><div class="sheetp" style="inset:${px(-b)};background:${back}"><div class="onp" style="left:${px(b)};top:${px(b)}">${out}</div></div>${marks}${L.bleed ? '<i class="cut"></i>' : ''}${live ? '<div class="over"></div>' : ''}</div>`;
}

/** Ways to fill the page with these photos, even gaps: rows of 1 to 3, the best first. */
function arrangements(L) {
  const ph = L.items.filter((i) => i.t === 'photo' && !i.cut), n = ph.length;
  if (!n) return [];
  const low = L.items.filter((i) => i.t === 'text' && i.y > L.H * .45).map((i) => i.y), m = L.W * .06, gap = L.W * .02;
  const area = { x: m, y: m, w: L.W - 2 * m, h: (low.length ? Math.min(...low) - gap * 1.5 : L.H - m) - m }, all = [];
  const go = (left, rows) => { if (!left) all.push(rows); else for (let c = 1; c <= Math.min(3, left); c++) go(left - c, [...rows, c]); };
  go(n, []);
  return all.map((rows) => {
    const want = rows.map((c) => (area.w - gap * (c - 1)) / c / 1.5), sum = want.reduce((a, b) => a + b, 0), k = (area.h - gap * (rows.length - 1)) / sum;
    let y = area.y; const boxes = [];
    rows.forEach((c, r) => { const h = want[r] * k, w = (area.w - gap * (c - 1)) / c; for (let j = 0; j < c; j++) boxes.push({ x: area.x + j * (w + gap), y, w, h }); y += h + gap; });
    return { rows, boxes, cost: Math.abs(Math.log(k)) };
  }).sort((a, b) => a.cost - b.cost).slice(0, 6);
}

/** Mount one mockup in `el` (a .fit). `o`: start, pick, size, work, arrange, find, changed, card, tray. */
function mock(el, o) {
  const dev = $('.dev', el);
  const fresh = () => ({ screen: o.start ?? 'grid', folder: '07 Montana', picking: !!o.picking, tray: [...(o.tray ?? [])], open: false, land: false, dpi: 300, chosen: 1, sel: null, crop: false, panel: '', L: o.card ? CARDS[o.card]() : null, undo: [], arr: 0, changed: new Set(o.changed ?? []), saved: [{ ...CARDS.five(), out: true, stars: 4 }, CARDS.wallets()], beside: true, on: null, exp: { keep: false, fmt: 'PDF', more: false }, say: '' });
  let s = fresh(), timer;
  const strip = () => [...new Set([...s.tray, ...(s.L?.items.filter((i) => i.t === 'photo').map((i) => i.p) ?? [])])];
  const sel = () => s.L?.items.find((i) => i.id === s.sel);
  const keep = () => { s.undo.push(JSON.stringify(s.L)); if (s.undo.length > 60) s.undo.shift(); };
  const say = (t) => { s.say = t; clearTimeout(timer); timer = setTimeout(() => { s.say = ''; $('.said', dev)?.remove(); }, 3200); };
  const desk = () => dev.classList.contains('desk');

  // ---- Pieces ----
  const k = (ic, label, act, arg = '', cls = '') => `<button class="raised tk ${cls}" data-act="${act}" data-arg="${arg}">${icon(ic)}<span>${label}</span></button>`;
  const b = (label, act, arg = '', cls = '') => `<button class="button ${cls}" data-act="${act}" data-arg="${arg}">${label}</button>`;
  const seg = (act, now, list) => `<div class="segmented">${list.map(([v, t]) => `<button class="${String(v) === String(now) ? 'on' : ''}" data-act="${act}" data-arg="${v}" aria-pressed="${String(v) === String(now)}">${t}</button>`).join('')}</div>`;
  const top = (mid, end, act, back) => `<div class="tb"><${back ? 'button' : 'span'} class="nm" ${back ? `data-act="${back}" aria-label="Back to the photos"` : ''}>${back ? icon('chevron-left') : ''}photoRx</${back ? 'button' : 'span'}><span class="mid">${mid}</span><button class="en" data-act="${act}">${end}</button></div>`;
  /** The fill tool: the same for the page, words, a shape and its border. `t` says whose fill it is. */
  const fillTool = (t, f, none) => { const g = isGrad(f), sl = (n, key, min, max, v) => `<label class="ln">${n}<input type="range" min="${min}" max="${max}" value="${v}" data-in="fill" data-t="${t}" data-k="${key}"></label>`;
    return `<div class="fillt">${seg('fk:' + t, !f ? 'n' : g ? 'g' : 'c', [...(none ? [['n', none]] : []), ['c', 'Color'], ['g', 'Gradient']])}${f ? swatches('f0:' + t, g ? f.c[0] : f) : ''}${g ? swatches('f1:' + t, f.c[1]) + sl('Direction', 'turn', -180, 180, f.turn) + sl('Length', 'len', 2, 200, f.len) + sl('Middle', 'mid', 0, 100, f.mid) : ''}</div>`; };
  const getFill = (t) => (t === 'bg' ? s.L.bg : sel()?.[t]), setFill = (t, f) => (t === 'bg' ? (s.L.bg = f) : (sel()[t] = f));
  const swatches = (act, now) => `<div class="sw">${COLORS.map((c) => `<button data-act="${act}" data-arg="${c}" class="${c === now ? 'on' : ''}" style="--c:${c}" aria-label="Color ${c}"></button>`).join('')}</div>`;

  // ---- The grid, and what is picked ----
  function trayOf() {
    const thumbs = s.tray.map((p) => `<button class="th" data-act="drop" data-arg="${p}" aria-label="Take ${p} out"><img src="${src(p)}" alt="">${icon('x')}</button>`).join('');
    const go = `<button class="raised glow golay ${s.tray.length ? 'lit' : ''}" data-act="${s.L ? 'topage' : 'next'}" ${s.tray.length ? '' : 'disabled'} aria-label="Lay them out">${icon('layout-template')}</button>`;
    const inner = `<div class="well tray" data-tray><div class="ths">${thumbs || '<span class="hint">Tap photos, in any folder</span>'}</div></div>${go}`;
    if (o.pick === 'tab') return `<div class="bag ${s.open ? 'open' : ''}"><button class="bagtab" data-act="bag" data-tray>${s.tray.slice(-3).map((p, i) => `<img src="${src(p)}" alt="" style="--i:${i}">`).join('') || icon('layout-template')}<b>${s.tray.length}</b>${icon(s.open ? 'chevron-down' : 'chevron-right')}</button>${s.open ? `<div class="deck dk">${inner}</div>` : ''}</div>`;
    return `<div class="deck dk"><button class="icon-btn flat" data-act="stop" aria-label="Stop picking">${icon('x')}</button>${inner}</div>`;
  }
  const bar = () => `<div class="deck dk acts">${[['eye', 'View'], ['aperture', 'Edit'], ['download', 'Export'], ['tag', 'Keywords']].map(([i, t]) => `<button class="raised tk" data-act="asnow">${icon(i)}<span>${t}</span></button>`).join('')}<button class="raised tk glow lit" data-act="next" ${s.tray.length ? '' : 'disabled'}>${icon('layout-template')}<span>Layout</span></button></div>`;
  function grid() {
    const mode = s.picking || o.pick === 'select';
    const inOut = s.folder === 'layouts', outs = s.saved.filter((L) => L.out), files = inOut ? outs : FOLDERS[s.folder];
    const cells = inOut ? outs.map((L) => `<button class="cell lcell ${s.on === L.name ? 'on' : ''}" data-act="lay" data-arg="${esc(L.name)}" aria-label="${esc(L.name)}">${draw(L, 120 / Math.max(L.W, L.H))}<span class="small">${esc(L.name)}.jpg</span></button>`).join('') : FOLDERS[s.folder].map((p) => `<button class="photo cell ${s.tray.includes(p) ? 'on' : ''}" data-act="tap" data-arg="${p}" aria-pressed="${s.tray.includes(p)}" aria-label="${p}"><img src="${src(p)}" alt="">${s.tray.includes(p) ? `<i class="tick">${icon('check')}</i>` : ''}</button>`).join('');
    const layoutKey = o.pick === 'select' ? '' : `<button class="raised glow ${s.picking ? 'lit' : ''} lk" data-act="layouts" aria-label="Layouts" title="Layouts">${icon('layout-template')}</button>`;
    return `${top(`${files.length} photo${files.length === 1 ? '' : 's'}`, `${icon('aperture')}Edit`, 'asnow')}<div class="rowf">${layoutKey}<div class="fold">${Object.keys(FOLDERS).map((f) => `<button class="${f === s.folder ? 'on' : ''}" data-act="folder" data-arg="${f}">${icon(f === s.folder ? 'folder-open' : 'folder')}${f}</button>`).join('')}${o.find === 'both' ? `<button class="${inOut ? 'on' : ''}" data-act="folder" data-arg="layouts">${icon(inOut ? 'folder-open' : 'folder')}layouts</button>` : ''}${o.find === 'folder' ? `<button class="${s.folder === 'x' ? 'on' : ''}" data-act="shelf">${icon('layout-template')}Layouts</button>` : ''}</div></div>
      <div class="gridp">${cells}</div>${inOut && !mode && s.on ? layBar() : ''}${mode ? (o.pick === 'select' ? (s.tray.length ? bar() : '') : trayOf()) : ''}${s.panel === 'shelf' ? shelf() : ''}`;
  }
  const layBar = () => { const L = s.saved.find((x) => x.name === s.on); return `<div class="deck dk acts">${[1, 2, 3, 4, 5].map((n) => `<button class="icon-btn flat str ${n <= (L.stars ?? 0) ? 'lit' : ''}" data-act="star" data-arg="${n}" aria-label="${n} stars">${icon('star')}</button>`).join('')}<button class="raised tk glow lit" data-act="reopen" data-arg="${s.saved.indexOf(L)}">${icon('layout-template')}<span>Edit layout</span></button></div>`; };
  const shelf = () => `<div class="veil" data-act="unpanel"><div class="sheetb" data-act="none"><div class="hd"><h2>Layouts</h2><button class="icon-btn flat" data-act="unpanel" aria-label="Close">${icon('x')}</button></div><div class="pages"><button class="pgk new" data-act="new"><span class="blank">${icon('plus')}</span><b>New</b><span class="small muted">Pick photos</span></button>${s.saved.map((L, i) => `<button class="pgk" data-act="reopen" data-arg="${i}"><span class="mini">${draw(L, 104 / Math.max(L.W, L.H))}</span><b>${L.name}</b><span class="small muted">${L.W} x ${L.H} in</span></button>`).join('')}</div></div></div>`;

  // ---- The page's size ----
  function size() {
    const kpx = desk() ? 21 : 12.5;
    const turn = ([w, h]) => (s.land ? [h, w] : [w, h]);
    const body = o.size === 'fields' || s.custom
      ? `<div class="card form"><label>Width<input type="text" inputmode="decimal" value="${turn(SIZES[s.chosen])[0]}"></label><label>Height<input type="text" inputmode="decimal" value="${turn(SIZES[s.chosen])[1]}"></label><label>Unit<select><option>inches</option><option>cm</option></select></label></div><div class="chips">${SIZES.map((z, i) => `<button class="raised ${i === s.chosen ? 'on' : ''}" data-act="choose" data-arg="${i}">${z.join(' x ')}</button>`).join('')}</div><div class="end">${s.custom ? b('Back to the sheets', 'own') : ''}${b('Make the page', 'makeown', '', 'primary')}</div>`
      : `<div class="papers">${SIZES.map((z, i) => { const [w, h] = turn(z); return `<button class="paper" data-act="make" data-arg="${i}"><span style="width:${w * kpx}px;height:${h * kpx}px"></span><b>${w} x ${h}</b></button>`; }).join('')}<button class="paper own" data-act="own"><span style="width:${5 * kpx}px;height:${7 * kpx}px">${icon('ruler')}</span><b>Custom</b></button></div>`;
    return `${top('', `${icon('x')}Cancel`, 'cancel')}<div class="body"><h2>What size is the page?</h2><p class="muted">It can be changed later.</p>${o.size === 'fields' || s.custom ? '' : seg('land', s.land, [[false, 'Portrait'], [true, 'Landscape']])}${body}<div class="card form"><label>Dots per inch<input type="text" inputmode="numeric" value="${s.dpi}" data-in="dpi" aria-label="Dots per inch"></label></div><p class="small muted">300 for prints. A new layout starts with the number in Settings.</p></div>`;
  }

  // ---- The page ----
  function tools() {
    const i = sel();
    if (s.panel === 'bg') return `<div class="pan"><div class="ln"><b>Background</b>${b('Done', 'unpanel', '', 'primary')}</div>${fillTool('bg', s.L.bg)}</div>`;
    if (s.panel === 'page') return `<div class="pan"><div class="ln"><div class="chips">${SIZES.map((z) => `<button class="raised ${z[0] === s.L.W && z[1] === s.L.H ? 'on' : ''}" data-act="resize" data-arg="${z}">${z.join(' x ')}</button>`).join('')}</div>${b('Done', 'unpanel', '', 'primary')}</div><label class="ln">Bleed and crop marks, for a print shop<input type="checkbox" class="switch" data-act="bleed" ${s.L.bleed ? 'checked' : ''}></label></div>`;
    if (s.panel === 'arr') return `<div class="pan"><div class="ln"><b>Arrange</b>${b('Done', 'unpanel', '', 'primary')}</div><div class="chips arrs">${arrangements(s.L).map((a, n) => `<button class="raised" data-act="useArr" data-arg="${n}" aria-label="Rows of ${a.rows.join(', ')}">${a.rows.map((c) => `<span>${'<i></i>'.repeat(c)}</span>`).join('')}</button>`).join('')}</div></div>`;
    if (!i) return `<div class="tks">${k('type', 'Text', 'addText')}${k('shapes', 'Shape', 'addShape')}${k('palette', 'Background', 'panel', 'bg')}${o.arrange === 'key' ? k('layout-grid', 'Arrange', 'arrange') : o.arrange === 'tiles' ? k('layout-grid', 'Arrange', 'panel', 'arr') : ''}${k('ruler', 'Page', 'panel', 'page')}</div>`;
    const end = `${k('bring-to-front', 'To front', 'front')}${k('trash-2', 'Remove', 'remove', '', 'red')}`;
    if (i.t === 'photo' && s.crop) return `<div class="pan"><div class="ln"><span class="small">Drag the photo in its frame, or the corner to change the frame.</span>${b('Done', 'crop', '', 'primary')}</div><label class="ln">Zoom<input type="range" min="100" max="400" value="${i.z * 100}" data-in="zoom"></label></div>`;
    if (i.t === 'photo') return `<div class="tks">${s.changed.has(i.p) ? k('refresh-cw', 'Update', 'update', i.p, 'glow lit') : ''}${k('aperture', 'Edit', 'edit')}${k('crop', 'Crop', 'crop')}${k('scissors', i.cut ? 'Whole' : 'Cut out', 'cut')}${k('flip', 'Flip', 'flip')}${end}</div>`;
    if (i.t === 'text') return `<div class="pan"><div class="ln"><input type="text" value="${esc(i.words)}" data-in="words" aria-label="Words">${b('Done', 'unsel', '', 'primary')}</div>${fillTool('color', i.color)}<div class="tks">${FONTS.map((f, n) => `<button class="raised fnt ${n === i.font ? 'on' : ''}" data-act="font" data-arg="${n}" style="font-family:'${f}'" aria-label="${f}">Ag</button>`).join('')}${end}</div></div>`;
    const pt = s.part ?? 'fill'; // which of its two colors the tool is on
    return `<div class="pan"><div class="ln">${seg('round', !!i.round, [[false, 'Rectangle'], [true, 'Ellipse']])}${b('Done', 'unsel', '', 'primary')}</div>${seg('part', pt, [['fill', 'Inside'], ['line', 'Border']])}${fillTool(pt, i[pt], 'None')}${pt === 'line' && i.line ? `<label class="ln">Width<input type="range" min="1" max="30" value="${(i.lw ?? .02) * 100}" data-in="lw"></label>` : ''}<div class="tks">${end}</div></div>`;
  }
  function stripOf() {
    const on = new Set(s.L.items.filter((i) => i.t === 'photo').map((i) => i.p));
    return `<div class="stripw"><div class="well tray"><div class="ths">${strip().map((p) => `<button class="th st ${on.has(p) ? 'used' : ''} ${sel()?.p === p ? 'cur' : ''}" data-thumb="${p}" aria-label="${p}${on.has(p) ? ', on the page' : ''}"><img src="${src(p)}" alt="" draggable="false">${s.changed.has(p) ? `<i class="chg">${icon('refresh-cw')}</i>` : on.has(p) ? '<i class="led"></i>' : ''}</button>`).join('')}</div></div><button class="raised glow lit golay" data-act="more" aria-label="Add photos">${icon('plus')}</button></div>`;
  }
  const nameOf = (i) => (i.t === 'photo' ? i.p : i.t === 'text' ? i.words : i.round ? 'Ellipse' : i.fill ? 'Rectangle' : 'Border');
  const list = () => `<div class="lay">${[...s.L.items].reverse().map((i) => `<div class="lrow ${i.id === s.sel ? 'cur' : ''}" data-row="${i.id}"><button class="ledk ${i.off ? '' : 'lit'}" data-act="off" data-arg="${i.id}" aria-label="Show or hide"><i class="led"></i></button><button class="lnm" data-act="pickRow" data-arg="${i.id}">${i.t === 'photo' ? `<img src="${src(i.p, i.cut)}" alt="">` : icon(i.t === 'text' ? 'type' : 'shapes')}<span>${esc(nameOf(i))}</span></button><span class="grip" data-grip="${i.id}">${icon('grip-vertical')}</span></div>${i.id === s.sel ? `<div class="lopen">${tools()}</div>` : ''}`).join('')}</div>`;
  function pageScreen() {
    const upd = s.changed.size ? `<div class="chgbar"><span>${s.changed.size === 1 ? '1 photo has' : `${s.changed.size} photos have`} changed in the library</span>${b(s.changed.size === 1 ? 'Update' : 'Update all', 'updateAll')}</div>` : '';
    const head = top(`<button class="icon-btn flat" data-act="undo" aria-label="Undo" ${s.undo.length ? '' : 'disabled'}>${icon('undo-2')}</button><span class="ttl">${esc(s.L.name)}</span>`, `${icon('download')}Export`, 'export', 'leave');
    const stage = `<div class="stage" data-stage></div>`;
    const tab = `<button class="atab" data-act="atab" aria-label="Add">${icon(s.open ? 'x' : 'plus')}</button>${s.open ? `<div class="deck acol">${k('images', 'Photos', 'panel', 'strip')}${k('type', 'Text', 'addText')}${k('shapes', 'Shape', 'addShape')}${k('palette', 'Background', 'panel', 'bg')}${o.arrange ? k('layout-grid', 'Arrange', 'arrange') : ''}${k('ruler', 'Page', 'panel', 'page')}</div>` : ''}${sel() || s.panel ? `<div class="deck flo">${s.panel === 'strip' ? stripOf() : tools()}</div>` : ''}`;
    const low = o.work === 'list' ? `<div class="side">${stripOf()}${sel() ? `<div class="tks thin">${b(`${icon('plus')}Text`, 'addText')}${b(`${icon('plus')}Shape`, 'addShape')}</div>` : tools()}${s.panel ? '' : list()}</div>` : o.work === 'tab' ? '' : `<div class="side">${tools()}${stripOf()}</div>`;
    return `${head}${upd && o.upd !== 'ask' ? upd : ''}<div class="work ${o.work}">${stage}${o.work === 'tab' ? tab : ''}${low}</div>${s.panel === 'export' ? exporting() : ''}${o.upd === 'ask' && s.changed.size && !s.asked ? `<div class="veil mid"><div class="win"><h2>Update ${s.changed.size} photos?</h2><p>They were edited in the library since you made this layout.</p><div class="end">${b('Keep them', 'asked')}${b('Update', 'updateAll', '', 'primary')}</div></div></div>` : ''}`;
  }
  function exporting() {
    const n = strip().length;
    return `<div class="veil" data-act="unpanel"><div class="sheetb" data-act="none"><div class="hd"><h2>Export</h2><button class="icon-btn flat" data-act="unpanel" aria-label="Close">${icon('x')}</button></div>
      <div class="pages">${[s.L, ...(s.exp.more ? [s.saved[1]] : [])].map((L, i) => `<span class="pgk"><span class="mini">${draw(L, 104 / Math.max(L.W, L.H))}</span><span class="small muted">Page ${i + 1}</span></span>`).join('')}<button class="pgk new" data-act="morepage"><span class="blank">${icon(s.exp.more ? 'x' : 'plus')}</span><span class="small muted">${s.exp.more ? 'Take it out' : 'Add a layout'}</span></button></div>
      <div class="ln">${seg('fmt', s.exp.fmt, [['PDF', 'PDF'], ['JPEG', 'JPEG'], ['PNG', 'PNG'], ['TIFF', 'TIFF']])}</div>
      ${s.exp.fmt === 'PDF' ? `<label class="ln"><span>A JPEG beside it<br><span class="small muted">So it shows among your photos, to star and mark. A PDF can't.</span></span><input type="checkbox" class="switch" data-act="beside" ${s.beside ? 'checked' : ''}></label>` : ''}
      <label class="ln"><span>Save the photos as projects too<br><span class="small muted">${n} .phrx file${n > 1 ? 's' : ''}, about ${n * 32} MB. If an original goes missing, the layout still has it.</span></span><input type="checkbox" class="switch" data-act="keepf" ${s.exp.keep ? 'checked' : ''}></label>
      <p class="small muted mono">exports/layouts/${esc(s.L.name)}${s.exp.keep ? '/' : '.' + s.exp.fmt.toLowerCase()}</p><div class="end">${b('Save', 'saved', '', 'primary')}</div></div></div>`;
  }
  function editor() {
    const i = sel(), f = i.fx ?? { b: 0, s: 0 };
    const sl = (n, key) => `<label class="ln">${n}<input type="range" min="-60" max="60" value="${f[key]}" data-in="fx" data-k="${key}"></label>`;
    return `${top(`<span class="ttl">${i.p}</span>`, `${icon('check')}Done`, 'editdone')}<div class="chgbar"><span>Editing this layout's copy. The photo in your library stays as it is.</span></div><div class="stage ed"><img src="${src(i.p)}" alt="" style="filter:brightness(${1 + f.b / 100}) saturate(${1 + f.s / 100})"></div><div class="side"><p class="small muted">The editor you know, with every tool. Two sliders stand in for it here.</p>${sl('Exposure', 'b')}${sl('Vibrance', 's')}</div>`;
  }

  // ---- Drawing it ----
  function render() {
    const y = $('.lay', dev)?.scrollTop, x = $$('.ths', dev).map((e) => e.scrollLeft);
    dev.innerHTML = { grid, size, page: pageScreen, edit: editor }[s.screen]() + (s.say ? `<div class="said" role="status">${esc(s.say)}</div>` : '');
    if (y) $('.lay', dev).scrollTop = y;
    $$('.ths', dev).forEach((e, i) => (e.scrollLeft = s.screen === 'grid' ? 1e4 : (x[i] ?? 0)));
    if (s.screen === 'page') paint();
    fit();
  }
  let scale = 60;
  /** The page alone, as a finger moves something. */
  function paint(guides = []) {
    const st = $('[data-stage]', dev); if (!st) return;
    const pad = s.L.bleed ? .9 : .3;
    scale = Math.min((st.clientWidth - 24) / (s.L.W + pad), (st.clientHeight - 24) / (s.L.H + pad));
    st.innerHTML = draw(s.L, scale, true);
    const i = sel(), over = $('.over', st);
    if (i && !i.off) over.innerHTML = `<div class="box ${s.crop ? 'crop' : ''}" data-id="${i.id}" style="left:${i.x * scale}px;top:${i.y * scale}px;width:${i.w * scale}px;height:${i.h * scale}px;transform:rotate(${i.r}deg)"><b class="h rs" data-h="size"></b>${s.crop ? '' : '<b class="h rt" data-h="turn"></b>'}</div>`;
    over.innerHTML += guides.map(([d, v]) => `<i class="gd" style="${d === 'x' ? `left:${v * scale}px;top:-12px;bottom:-12px;width:1px` : `top:${v * scale}px;left:-12px;right:-12px;height:1px`}"></i>`).join('');
  }
  const fit = () => { // The desktop is drawn full size, then scaled to the column.
    const full = el.classList.contains('full'), z = desk() && !full ? Math.min(1, (el.clientWidth - 8) / 1080) : 1;
    dev.style.transform = z < 1 ? `scale(${z})` : ''; el.style.height = desk() && !full ? dev.offsetHeight * z + 8 + 'px' : '';
  };

  // ---- What the keys do ----
  const put = (p, x, y) => {
    keep(); const w = Math.min(s.L.W * .62, 4.5), h = w / 1.5, n = s.L.items.filter((i) => i.t === 'photo').length;
    const i = photo(p, (x ?? s.L.W * (.5 + (n % 3 - 1) * .08)) - w / 2, (y ?? s.L.H * (.3 + (n % 4) * .13)) - h / 2, w, h);
    s.L.items.push(i); s.sel = i.id; s.crop = false;
  };
  const arrange = (n) => { const a = arrangements(s.L); if (!a.length) return say('Put photos on the page first'); keep(); const box = a[n % a.length].boxes; s.L.items.filter((i) => i.t === 'photo' && !i.cut).forEach((i, j) => Object.assign(i, box[j], { r: 0, z: 1, ox: 0, oy: 0 })); s.sel = null; };
  const ACT = {
    none() {}, asnow: () => say('As today. Nothing changes here.'),
    folder: (f) => { s.folder = f; if (o.pick === 'select' && s.tray.length) { s.tray = []; say('Another folder: the selection starts again'); } },
    layouts: () => { if (s.picking) s.picking = false; else if (o.find !== 'folder') s.panel = 'shelf'; else s.picking = true; },
    lay: (n) => { if (s.picking) return say('A layout can go on another layout, like any photo. Not in this mockup.'); s.on = s.on === n ? null : n; }, star: (n) => { const L = s.saved.find((x) => x.name === s.on); L.stars = L.stars === +n ? 0 : +n; },
    beside: () => (s.beside = !s.beside),
    shelf: () => (s.panel = 'shelf'), new: () => { s.panel = ''; s.picking = true; s.L = null; s.tray = []; }, reopen: (i) => { s.panel = ''; s.L = structuredClone(s.saved[i]); s.tray = []; s.screen = 'page'; s.undo = []; },
    stop: () => { s.picking = false; if (s.L) s.screen = 'page'; }, bag: () => (s.open = !s.open), unpanel: () => (s.panel = ''),
    tap: (p) => { if (!s.picking && o.pick !== 'select') return say('Opens the photo, as today. Press the Layouts key first.'); s.tray.includes(p) ? (s.tray = s.tray.filter((q) => q !== p)) : (s.tray.push(p), fly(p)); },
    drop: (p) => (s.tray = s.tray.filter((q) => q !== p)),
    next: () => { s.open = false; if (o.size === 'skip') ACT.make(1); else s.screen = 'size'; }, cancel: () => (s.screen = 'grid'),
    land: (v) => (s.land = v === 'true'), choose: (i) => (s.chosen = +i), own: () => (s.custom = !s.custom),
    makeown: () => { const v = $$('.form input', dev).map((e) => parseFloat(e.value)); if (!(v[0] >= 1 && v[0] <= 60 && v[1] >= 1 && v[1] <= 60)) return say('A page is 1 to 60 inches each way'); ACT.make([v[0], v[1]]); },
    make: (z) => { const [w, h] = Array.isArray(z) ? z : SIZES[z]; if (Array.isArray(z)) s.land = false; s.custom = false; s.L = { name: 'Untitled layout', W: s.land ? h : w, H: s.land ? w : h, bg: '#ffffff', items: [] }; s.screen = 'page'; s.undo = []; s.sel = null; if (o.place) { [...s.tray].forEach((p) => put(p)); arrange(0); s.undo = []; } },
    topage: () => { s.screen = 'page'; s.picking = false; }, more: () => { s.tray = strip(); s.screen = 'grid'; s.picking = true; }, leave: () => { s.screen = 'grid'; s.picking = false; s.sel = null; s.panel = ''; s.tray = []; say('Saved by itself. The Layouts key finds it again.'); const at = s.saved.findIndex((L) => L.name === s.L.name), c = structuredClone(s.L); at < 0 ? s.saved.unshift(c) : (s.saved[at] = c); },
    undo: () => { if (s.undo.length) s.L = JSON.parse(s.undo.pop()); s.sel = null; s.crop = false; },
    panel: (p) => { s.panel = p; s.open = false; if (p !== 'strip') s.sel = null; }, atab: () => (s.open = !s.open), unsel: () => (s.sel = null),
    addText: () => { keep(); const i = text('Your words', s.L.W * .1, s.L.H * .45, s.L.W * .8, s.L.W * .08); s.L.items.push(i); s.sel = i.id; s.panel = ''; s.open = false; },
    addShape: () => { keep(); const i = shape(s.L.W * .2, s.L.H * .35, s.L.W * .6, s.L.W * .4, { fill: '#d79921' }); s.L.items.push(i); s.sel = i.id; s.panel = ''; s.open = false; },
    arrange: () => { arrange(s.arr++); s.open = false; }, useArr: (n) => arrange(+n),
    part: (v) => (s.part = v),
    bleed: () => { keep(); s.L.bleed = !s.L.bleed; },
    resize: (z) => { keep(); const [W, H] = z.split(',').map(Number), q = Math.min(W / s.L.W, H / s.L.H), dx = (W - s.L.W * q) / 2, dy = (H - s.L.H * q) / 2; s.L.items.forEach((i) => { i.x = i.x * q + dx; i.y = i.y * q + dy; i.w *= q; i.h *= q; if (i.size) i.size *= q; }); s.L.W = W; s.L.H = H; },
    front: () => { keep(); const i = sel(); s.L.items = [...s.L.items.filter((j) => j !== i), i]; }, remove: () => { keep(); s.L.items = s.L.items.filter((i) => i.id !== s.sel); s.sel = null; },
    flip: () => { keep(); sel().flip = !sel().flip; }, crop: () => { if (sel().cut) return say('A cutout has no frame to crop'); s.crop = !s.crop; if (s.crop) keep(); },
    cut: () => { const i = sel(); if (!CUT[i.p]) return say('Opens the mask tools. In this mockup only the maple leaves (Birch woods, first photo) have a cutout.'); keep(); i.cut = !i.cut; const c = i.x + i.w / 2; i.w = i.h * (i.cut ? CUT[i.p] : 1.5); i.x = c - i.w / 2; i.z = 1; i.ox = i.oy = 0; },
    font: (n) => { keep(); sel().font = +n; }, round: (v) => { keep(); sel().round = v === 'true'; },

    off: (id) => { keep(); const i = s.L.items.find((j) => j.id === +id); i.off = !i.off; }, pickRow: (id) => { s.sel = s.sel === +id ? null : +id; s.crop = false; s.panel = ''; },
    edit: () => (s.screen = 'edit'), editdone: () => (s.screen = 'page'),
    update: (p) => { s.changed.delete(p); s.L.items.filter((i) => i.p === p).forEach((i) => (i.fx = { b: 8, s: 35 })); say('Updated from the library'); }, updateAll: () => [...s.changed].forEach(ACT.update), asked: () => (s.asked = true),
    export: () => (s.panel = 'export'), morepage: () => (s.exp.more = !s.exp.more), fmt: (f) => (s.exp.fmt = f), keepf: () => (s.exp.keep = !s.exp.keep), saved: () => { s.panel = ''; s.L.out = s.exp.fmt !== 'PDF' || s.beside; const at = s.saved.findIndex((L) => L.name === s.L.name), c = structuredClone(s.L); at < 0 ? s.saved.unshift(c) : (s.saved[at] = { ...c, stars: s.saved[at].stars }); say(s.L.out ? 'Saved. It is in the layouts folder, with the photos' : 'Saved to the layouts folder'); },
  };
  /** A picked photo flies into the tray. */
  function fly(p) {
    if (matchMedia('(prefers-reduced-motion:reduce)').matches) return;
    const from = $(`[data-arg="${p}"] img`, dev)?.getBoundingClientRect();
    requestAnimationFrame(() => {
      const last = $$('.tray .th img', dev).at(-1), to = (last ?? $('[data-tray]', dev))?.getBoundingClientRect(); if (!from || !to) return;
      const g = Object.assign(document.createElement('img'), { src: src(p), className: 'fly' });
      Object.assign(g.style, { left: from.left + 'px', top: from.top + 'px', width: from.width + 'px', height: from.height + 'px' }); document.body.append(g);
      if (last) last.style.opacity = 0;
      g.animate([{ transform: 'none' }, { transform: `translate(${to.left - from.left}px,${to.top - from.top}px) scale(${to.width / from.width},${to.height / from.height})` }], { duration: 300, easing: 'cubic-bezier(.32,.72,0,1)' }).onfinish = () => { g.remove(); if (last) last.style.opacity = ''; };
    });
  }
  dev.addEventListener('click', (e) => {
    const a = e.target.closest('[data-act]'); if (!a || a.disabled) return;
    if (a.dataset.act === 'unpanel' && a.classList.contains('veil') && e.target !== a) return;
    const [act, t] = a.dataset.act.split(':'); // fk, f0, f1: the fill tool's keys, and whose fill
    if (t) { keep(); const f = getFill(t), v = a.dataset.arg, one = isGrad(f) ? f.c[0] : f || '#d79921';
      if (act === 'fk') setFill(t, v === 'n' ? undefined : v === 'c' ? one : isGrad(f) ? f : grad(one, one === '#b23a2e' ? '#d79921' : '#b23a2e'));
      else if (act === 'f1') f.c = [f.c[0], v]; else if (isGrad(f)) f.c = [v, f.c[1]]; else setFill(t, v);
      if (t !== 'bg' && !sel().fill && !sel().line && sel().t === 'shape') setFill(t === 'fill' ? 'line' : 'fill', '#161616'); // never nothing at all
    } else ACT[act](a.dataset.arg);
    render();
  });
  dev.addEventListener('input', (e) => {
    const t = e.target, i = sel(); 
    if (t.dataset.in === 'dpi') { s.dpi = t.value; return; }
    if (t.dataset.in === 'fill') { if (!t.dataset.held) { keep(); t.dataset.held = 1; } getFill(t.dataset.t)[t.dataset.k] = +t.value; return paint(); }
    if (!t.dataset.in || !i) return;
    if (t.dataset.in === 'lw') { i.lw = t.value / 100; paint(); }
    if (t.dataset.in === 'zoom') { i.z = t.value / 100; paint(); }
    if (t.dataset.in === 'words') { i.words = t.value; paint(); }
    if (t.dataset.in === 'fx') { i.fx = { b: 0, s: 0, ...i.fx, [t.dataset.k]: +t.value }; $('.stage.ed img', dev).style.filter = `brightness(${1 + i.fx.b / 100}) saturate(${1 + i.fx.s / 100})`; }
  });

  dev.addEventListener('change', (e) => { delete e.target.dataset.held; }); // one Undo for each slide

  // ---- Taking hold of things ----
  const follow = (move, end) => {
    const up = (e) => { removeEventListener('pointermove', move); removeEventListener('pointerup', up); removeEventListener('pointercancel', up); end(e); };
    addEventListener('pointermove', move); addEventListener('pointerup', up); addEventListener('pointercancel', up);
  };
  const inch = (e) => { const r = $('.pg', dev).getBoundingClientRect(); return [(e.clientX - r.left) / r.width * s.L.W, (e.clientY - r.top) / r.height * s.L.H]; };
  const rot = ([x, y], d) => { const a = d * Math.PI / 180; return [x * Math.cos(a) - y * Math.sin(a), x * Math.sin(a) + y * Math.cos(a)]; };
  /** What lies under the finger. A border with no fill is held by its line alone, so it never covers what is inside it. */
  const under = (e) => document.elementsFromPoint(e.clientX, e.clientY).map((x) => x.closest('[data-stage] [data-id]')).find((x) => {
    const i = x && s.L.items.find((j) => j.id === +x.dataset.id); if (!i) return false;
    if (i.t !== 'shape' || i.fill) return true;
    const r = x.getBoundingClientRect(); return Math.min(e.clientX - r.left, r.right - e.clientX, e.clientY - r.top, r.bottom - e.clientY) < 10;
  });
  dev.addEventListener('pointerdown', (e) => {
    const thumb = e.target.closest('[data-thumb]'), grip = e.target.closest('[data-grip]'), stage = e.target.closest('[data-stage]');
    if (thumb) return fromStrip(e, thumb.dataset.thumb);
    if (grip) return reorder(e, +grip.dataset.grip);
    if (!stage || e.button) return;
    const h = e.target.dataset.h, on = h ? e.target.closest('[data-id]') : under(e);
    if (!on) { if (s.sel || s.panel || s.open) { s.sel = null; s.crop = false; s.panel = ''; s.open = false; render(); } return; }
    e.preventDefault();
    const id = +on.dataset.id, news = id !== s.sel; if (news) { s.sel = id; s.crop = false; s.panel = ''; }
    const i = sel(), i0 = { ...i }, p0 = inch(e), before = JSON.stringify(s.L); let moved = false;
    const c0 = [i0.x + i0.w / 2, i0.y + i0.h / 2];
    const move = (ev) => {
      const p = inch(ev), dx = p[0] - p0[0], dy = p[1] - p0[1]; if (!moved && Math.hypot(dx, dy) * scale < 4) return; moved = true;
      let guides = [];
      if (h === 'turn') { let a = Math.atan2(p[1] - c0[1], p[0] - c0[0]) * 180 / Math.PI + 90; const q = Math.round(a / 90) * 90; i.r = Math.abs(a - q) < 4 ? q : Math.round(a); }
      else if (h === 'size') {
        const o0 = rot([-i0.w / 2, -i0.h / 2], i0.r).map((v, n) => v + c0[n]), v = rot([p[0] - o0[0], p[1] - o0[1]], -i0.r);
        if (s.crop || i.t === 'shape') { i.w = Math.max(.3, v[0]); i.h = Math.max(.3, v[1]); } else if (i.t === 'text') i.w = Math.max(.5, v[0]);
        else { const q = Math.max(.12, (v[0] * i0.w + v[1] * i0.h) / (i0.w ** 2 + i0.h ** 2)); i.w = i0.w * q; i.h = i0.h * q; }
        if (i.t === 'text') i.size = clamp(i0.size * Math.max(.3, v[1] / i0.h), .1, 2), i.h = i.size * 1.25;
        const c = rot([i.w / 2, i.h / 2], i0.r).map((w, n) => w + o0[n]); i.x = c[0] - i.w / 2; i.y = c[1] - i.h / 2;
      } else if (s.crop && i.t === 'photo') {
        const g = Math.max(i.w / 1.5, i.h) * i.z, rx = (g * 1.5 - i.w) / 2, ry = (g - i.h) / 2; // half of what is hidden, each way
        i.ox = rx > .001 ? clamp(i0.ox + dx / rx, -1, 1) : 0; i.oy = ry > .001 ? clamp(i0.oy + dy / ry, -1, 1) : 0;
      } else {
        i.x = i0.x + dx; i.y = i0.y + dy;
        // Snap to the page's middle, its edges and margin, and to what else is on it.
        const near = 7 / scale, m = s.L.W * .06, others = s.L.items.filter((j) => j !== i && !j.off && !j.r);
        const snap = (at, len, lines) => { let best = null; for (const l of lines) for (const f of [0, .5, 1]) { const d = l - (at + len * f); if (Math.abs(d) < Math.min(near, best ? Math.abs(best[0]) : 9)) best = [d, l]; } return best; };
        const sx = snap(i.x, i.w, [0, m, s.L.W / 2, s.L.W - m, s.L.W, ...others.flatMap((j) => [j.x, j.x + j.w / 2, j.x + j.w])]), sy = snap(i.y, i.h, [0, m, s.L.H / 2, s.L.H - m, s.L.H, ...others.flatMap((j) => [j.y, j.y + j.h / 2, j.y + j.h])]);
        if (sx) { i.x += sx[0]; guides.push(['x', sx[1]]); } if (sy) { i.y += sy[0]; guides.push(['y', sy[1]]); }
      }
      paint(guides);
    };
    follow(move, () => { if (moved && !s.crop) s.undo.push(before); render(); });
    if (news) paint();
  });
  /** A thumbnail: a tap puts it on the page (or finds it there), a drag up drops it where it lands. */
  function fromStrip(e, p) {
    const x0 = e.clientX, y0 = e.clientY; let g = null;
    follow((ev) => {
      if (!g && y0 - ev.clientY > 10) { g = Object.assign(document.createElement('img'), { src: src(p), className: 'fly', draggable: false }); g.style.width = '110px'; document.body.append(g); }
      if (g) { g.style.left = ev.clientX - 55 + 'px'; g.style.top = ev.clientY - 60 + 'px'; }
    }, (ev) => {
      g?.remove(); if (ev.type === 'pointercancel') return;
      if (g) { const r = $('.pg', dev).getBoundingClientRect(); if (ev.clientX > r.left - 20 && ev.clientX < r.right + 20 && ev.clientY > r.top - 20 && ev.clientY < r.bottom + 20) { const [x, y] = inch(ev); put(p, x, y); render(); } return; }
      if (Math.abs(ev.clientX - x0) > 8) return;
      const there = s.L.items.filter((i) => i.p === p); if (!there.length) put(p); else { s.sel = there[(there.findIndex((i) => i.id === s.sel) + 1) % there.length].id; s.panel = s.panel === 'strip' ? '' : s.panel; } s.crop = false; render();
    });
  }
  function reorder(e, id) {
    e.preventDefault(); keep();
    follow((ev) => {
      const over = document.elementFromPoint(ev.clientX, ev.clientY)?.closest('[data-row]'); if (!over || +over.dataset.row === id || !dev.contains(over)) return;
      const a = s.L.items.findIndex((i) => i.id === id), z = s.L.items.findIndex((i) => i.id === +over.dataset.row); s.L.items.splice(z, 0, ...s.L.items.splice(a, 1)); render();
    }, () => render());
  }
  return { render, fit, reset: () => { s = fresh(); render(); }, dev, state: () => s };
}
