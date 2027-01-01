// Edit's Export page: what is in it, the ways to lay it out, and the questions (page.js draws the page).
const KEY = 'exp', NAME = 'Export';
const base = { key: 'head', over: 'card', more: 'fold' };
const start = () => ({ to: 'device', fmt: 'jpeg', tips: {}, more1: 0, loc: 0, lossless: 0 });

const sw = (s, k, label) => `<button class="raised hk ${s[k] ? 'lit' : ''}" role="switch" aria-checked="${!!s[k]}" aria-label="${label}" data-flip="${k}"><i class="led"></i></button>`;
const sel = (k, v, list) => `<select data-pick="${k}" aria-label="${k}">${list.map(([id, n]) => `<option value="${id}" ${id === v ? 'selected' : ''}>${n}</option>`).join('')}</select>`;
const row = (name, sub, end = '') => `<div class="row"><span class="text"><span>${name}</span>${sub ? `<span class="dim small">${sub}</span>` : ''}</span><span class="ends">${end}</span></div>`;
const tip = (s, id) => `<button class="tip ${s.tips[id] ? 'open' : ''}" data-tip="${id}" aria-expanded="${!!s.tips[id]}" aria-label="More about this">${icon('info')}</button>`;
const why = (s, id, t) => (s.tips[id] ? `<p class="dim small why in">${t}</p>` : '');
const head = (ic, t) => `<h3>${icon(ic)}${t}</h3>`;
const small = (t, ic = '', c = '') => `<button class="button small-key ${c}">${ic ? icon(ic) : ''}${t}</button>`;

const FORMATS = [['phrx', 'Project (.phrx)'], ['jpeg', 'JPEG'], ['png', 'PNG'], ['tiff', 'TIFF'], ['webp', 'WebP'], ['avif', 'AVIF'], ['dng', 'DNG']];
const SAYS = { phrx: 'The original photo, every step and a preview in one file, to open again and carry on.', jpeg: 'Small and readable everywhere. Lossy: fine detail is smoothed a little.', png: 'Lossless and smaller than TIFF; 16 bits where TIFF has them.', tiff: 'Uncompressed, 16 bits from a raw: ready for Photoshop. Large.', webp: 'Smaller than JPEG at the same look.', avif: 'The smallest files. Slow to make.', dng: 'For another raw editor.' };
const EXT = { jpeg: 'jpg', tiff: 'tif' };

const file = (s) => `<section class="cat">${head('file-image', 'The file')}<div class="group">
  <div class="row"><span>Name</span><input type="text" value="DSCF8112-edit" aria-label="Name" autocomplete="off" spellcheck="false"><span class="dim">.${EXT[s.fmt] ?? s.fmt}</span></div>
  <div class="row"><span class="text"><span class="tipped">Format ${tip(s, 'fmt')}</span></span>${sel('fmt', s.fmt, FORMATS)}</div>${why(s, 'fmt', SAYS[s.fmt])}
  ${['jpeg', 'webp', 'avif'].includes(s.fmt) ? `<div class="row"><span>Quality</span><input type="range" min="1" max="100" value="95" aria-label="Quality"><output>95</output></div>` : ''}
  ${s.fmt === 'phrx' ? '' : row('Size', '5152 x 7728 pixels', '<select aria-label="Size"><option>Full size</option><option>For the web</option><option>8 x 10 in</option></select>')}
  ${['webp', 'avif'].includes(s.fmt) ? '' : `<label class="row"><span class="tipped">Include location ${tip(s, 'loc')}</span>${sw(s, 'loc', 'Include location')}</label>${why(s, 'loc', 'GPS from the camera or phone. Off for photos you post. The camera, lens, date and exposure always go in.')}`}
</div></section>`;
const folder = (s) => `<div class="row"><span class="tipped">Folder ${tip(s, 'dir')}</span><button class="button small-key">${icon('folder')}~/exports</button></div>${why(s, 'dir', 'On the computer running photoRx. If the name is taken, you choose: replace it or keep both. Your photos are never written.')}`;
const beside = (s) => (s.fmt === 'phrx' ? '' : `<label class="row"><span>Setlist beside it</span>${sw(s, 'beside', 'Setlist beside it')}</label>`);

const over = (s) => `<button class="group over">${icon('save')}<span class="text"><b>Save over</b><span>DSCF8112-edit.jpg</span><span class="dim small">~/exports, JPEG as before</span></span></button>`;
const places = (s) => [['device', 'This device'], ['server', 'The server'], ...(s.over === 'place' ? [['over', 'Same file']] : [])];
function where(s) {
  const inside = s.to === 'server' ? folder(s) + beside(s) : s.to === 'over' ? row('DSCF8112-edit.jpg', '~/exports, JPEG as before') : '<div class="row"><span class="dim small">A download, to the phone or computer you are holding.</span></div>';
  return `<section class="cat">${head('folder-down', 'Save to')}<div class="group"><div class="row seg"><div class="segmented" role="radiogroup" aria-label="Save to">${places(s).map(([id, n]) => `<button role="radio" aria-checked="${s.to === id}" class="${s.to === id ? 'on' : ''}" data-set="to:${id}">${n}</button>`).join('')}</div></div>${inside}</div></section>`;
}
function also(s) {
  const dupe = row('Dupe', 'A second entry for this photo, from this edit', small('Create', 'copy'));
  const set = row('Setlist', 'Every step and setting, to use on another photo', small('Load') + small('Download'));
  if (s.more === 'fold') return `<section class="cat"><div class="group"><button class="row fold" data-flip="more1" aria-expanded="${!!s.more1}"><span class="text"><span>Dupe and setlist</span><span class="dim small">Copies this edit without making a picture</span></span>${icon('chevron-right')}</button>${s.more1 ? dupe + set : ''}</div></section>`;
  if (s.more === 'part') return `<section class="cat">${head('copy', 'Reuse this edit')}<div class="group">${dupe}${set}</div></section>`;
  return '';
}

function draw(s, device) {
  const desk = device === 'desk', close = `<button class="icon-btn flat" aria-label="Close">${icon('x')}</button>`;
  const top = s.key === 'head' ? `<div class="window-head lip">${close}<h2>Export</h2><button class="button primary">${s.to === 'over' ? 'Save over' : 'Save'}</button></div>` : `<div class="window-head lip closes"><h2>Export</h2>${close}</div>`;
  const first = s.over === 'card' ? over(s) : '';
  let body, foot = '';
  if (s.key === 'head') body = s.to === 'over' ? where(s) + also(s) : (s.over === 'place' ? where(s) + file(s) : file(s) + where(s)) + also(s);
  else if (s.key === 'foot') {
    body = file(s) + `<section class="cat">${head('hard-drive', 'On the server')}<div class="group">${folder(s)}${beside(s)}</div></section>` + also(s);
    foot = `<div class="feet lip-up"><button class="button primary">${icon('download')}This device</button><button class="button primary">${icon('save')}The server</button></div>`;
  } else body = file(s) + `<section class="cat">${head('download', 'This device')}<div class="group"><div class="row"><span class="dim small">A download, to the phone or computer you are holding.</span><button class="button primary">Save</button></div></div></section><section class="cat">${head('hard-drive', 'The server')}<div class="group">${folder(s)}${beside(s)}<div class="row"><span></span><button class="button primary">Save</button></div></div></section>` + also(s);
  return win(desk, 0, `${top}<div class="body scroll-well">${first}${body}</div>${foot}`);
}

const QS = [
  { title: 'Your picks, together', p: 'It starts as my picks and follows yours. Full screen gives it the whole phone.', opts: [{ id: 'OK', title: 'The whole window', words: '', set: {} }] },
  { title: '1. Where it goes, and the green key', p: 'This is the order of the whole page: first the file, then where it is saved.', opts: [
    { id: 'A', rec: 1, title: 'Choose the place, one key at the top', words: 'Like Import, and a layout\'s Export: X at the left, the green key at the right, always in sight. The place is remembered on each device, so most exports are open, then Save. Going back and forth costs a tap.', set: { key: 'head' } },
    { id: 'B', title: 'Two keys at the foot', words: 'Both places, always one tap and under your thumb, with nothing to remember. But two green keys, and a window unlike the others.', set: { key: 'foot' } },
    { id: 'C', title: 'A part for each place', words: 'Today\'s, tidied: each place has its own settings and key. Nothing new to learn; you still scroll to the key.', set: { key: 'parts' } }] },
  { title: '2. Save over', p: 'It is there once a photo has been exported before.', short: 1, opts: [
    { id: 'A', rec: 1, title: 'A card at the top, as now', words: 'One tap after opening, for the commonest second export.', set: { over: 'card' } },
    { id: 'B', title: 'One of the places', words: 'Same file, beside This device and The server. One key does everything, and the file\'s settings step aside because it is saved as before. Needs 1A.', set: { over: 'place', s: { to: 'over' } } }] },
  { title: '3. Dupe and setlist', p: 'They copy the edit, not the picture.', short: 1, opts: [
    { id: 'A', rec: 1, title: 'One row at the end that opens', words: 'Still here, out of the way of exporting.', set: { more: 'fold', end: 1, s: { more1: 1 } } },
    { id: 'B', title: 'A part of their own', words: 'Under a heading, always open. Two rows more on a page that is mostly for saving.', set: { more: 'part', end: 1 } },
    { id: 'C', title: 'Out of Export', words: 'The cleanest. A dupe already has its key under the photo; the setlist would need a new home in the editor, which we would have to find.', set: { more: 'none', end: 1 } }] },
];
const PICKED = { 1: { A: { key: 'head' }, B: { key: 'foot' }, C: { key: 'parts' } }, 2: { A: { over: 'card' }, B: { over: 'place', s: { to: 'over' } } }, 3: { A: { more: 'fold' }, B: { more: 'part' }, C: { more: 'none' } } };
