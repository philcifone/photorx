// Settings: what is in it, the ways to lay it out, and the questions (page.js draws the page).
const KEY = 'set', NAME = 'Settings';
const base = { nav: 'jump', head: 'over', group: 'six', info: 'i', act: 'keys' };

// --- the rows -------------------------------------------------------------
const sw = (s, k, label) => `<button class="raised hk ${s[k] ? 'lit' : ''}" role="switch" aria-checked="${!!s[k]}" aria-label="${label}" data-flip="${k}"><i class="led"></i></button>`;
const act = (s, t, c = '') => `<button class="${s.act === 'keys' ? 'button small-key' : 'word'} ${c}">${t}</button>`;
const row = (name, sub, end = '', cls = '') => `<div class="row ${cls}"><span class="text"><span>${name}</span>${sub ? `<span class="dim small">${sub}</span>` : ''}</span>${end ? `<span class="ends">${end}</span>` : ''}</div>`;
const on = (s, k, name, sub) => `<label class="row"><span class="text"><span>${name}</span><span class="dim small">${sub}</span></span>${sw(s, k, name)}</label>`;
const fold = (s, k, name, sub, inside) => `<button class="row fold" data-flip="${k}" aria-expanded="${!!s[k]}"><span class="text"><span>${name}</span>${sub ? `<span class="dim small">${sub}</span>` : ''}</span>${icon('chevron-right')}</button>${s[k] ? inside : ''}`;
const mono = (t) => `<span class="mono">${t}</span>`;

/** Each block of rows: its small label, its explanation, and the rows. */
const BLOCKS = {
  theme: { label: 'Theme', rows: (s) => `<div class="row seg"><div class="segmented" role="radiogroup" aria-label="Theme">${['Light', 'Dark', 'System'].map((t) => `<button role="radio" aria-checked="${s.theme === t}" class="${s.theme === t ? 'on' : ''}" data-set="theme:${t}">${t}</button>`).join('')}</div></div>` },
  photo: { label: 'Editing on the photo', rows: (s) => on(s, 'magnifier', 'Magnifier', 'Shows what your finger covers, for fine work') + on(s, 'pen', 'Pen pressure', 'A brush asks what pressing harder with a pen does') },
  libs: { label: 'Libraries', why: 'A library inside another shares its stars, edits and excluded folders. Switching restarts photoRx, which takes a moment.', rows: (s) => row('Photography', mono('/mnt/photos/Photography'), act(s, 'Remove')) + row('uploads', 'Inside Photography', act(s, 'Switch') + act(s, 'Remove')) + `<div class="row"><span></span><span class="ends">${act(s, s.act === 'keys' ? `${icon('plus')}Add a library` : 'Add a library')}</span></div>` + fold(s, 'removed', 'Removed libraries', '1, its stars and edits kept', row('analog', 'Stars and edits kept', act(s, 'Put back') + act(s, 'Forget...', 'red'), 'sub')) },
  excluded: { label: 'Excluded folders', why: 'Never read, photos hidden, decisions kept. To exclude a folder, right-click it in the folder list, or press and hold it on a phone.', rows: (s) => row(mono('Photography/clients'), '', act(s, 'Include')) },
  grid: { label: 'Grid', why: 'File labels name a thumbnail\'s format, in its top right.', rows: (s) => on(s, 'stacks', 'Stacks', 'A RAW and its JPEG as one photo, decided together') + on(s, 'bursts', 'Bursts', 'Frames shot in a quick run as one photo, opened to compare') + fold(s, 'labels', 'File labels', 'PHRX, GLRX, SNRX', ['PHRX', 'GLRX', 'SNRX', 'RAW', 'JPEG'].map((f, i) => `<label class="row sub"><span>${f}</span>${sw(s, 'l' + i, f)}</label>`).join('')) },
  cull: { label: 'Culling', why: 'Shift with a flag or star key always moves on, once.', rows: (s) => on(s, 'advance', 'Auto-advance', 'Next photo after a flag, star or color') + row('Double tap', 'On a photo, by touch. Again to clear', '<select aria-label="Double tap"><option>Pick</option><option>Reject</option><option>3 stars</option></select>') },
  out: { label: 'Export', why: 'Any folder in the server\'s home folder. Inside the library, copies show up as photos of their own, unless you exclude the folder. A download whose name is taken gets -2.', rows: (s) => row('Save as', 'What Export opens on, on every device', '<select aria-label="Save as"><option>JPEG</option><option>TIFF</option><option>Project</option></select>') + row('Export folder', mono('~/exports'), act(s, 'Change')) + row('Downloads folder', mono('~/Downloads'), act(s, 'Change')) },
  serve: { label: 'This network', rows: (s) => on(s, 'keep', 'Keep running', 'Serves with the window closed, and from login') + on(s, 'open', 'Open to other devices', 'Phones and browsers on this network') + (s.open ? `<div class="row"><span class="qr" aria-hidden="true"></span><span class="text grow"><span class="mono">http://192.168.1.20:4242</span><span class="dim small">Scan, or type it, then the token</span></span></div>` + row('Token', mono('\u2022'.repeat(12)), act(s, 'Copy') + act(s, 'New')) : '') },
  look: { label: 'Where they can look', why: 'For choosing a library or an export folder from a phone or browser. Here in the app you can choose any folder.', rows: (s) => row('Home folder', 'Always') + on(s, 'drives', 'Connected drives', 'NAS shares and USB disks') + `<div class="row"><span></span><span class="ends">${act(s, s.act === 'keys' ? `${icon('plus')}Add folder` : 'Add folder')}</span></div>` },
  backup: { label: 'Database', why: 'These copies only help if the database itself gets damaged. They sit on the same disk, so include their folder in your own backups.', rows: (s) => on(s, 'daily', 'Daily backups', 'The newest 14 are kept') + row('Last backup', 'Today, 1:11 AM, 3.1 MB', act(s, 'Back up now')) + row('Folder', mono('~/.local/share/photorx/backups')) },
};
const GROUPS = {
  six: [['device', 'This device', 'tablet-smartphone', ['theme', 'photo'], 'System theme, magnifier on'], ['library', 'Library', 'book-image', ['libs', 'excluded'], 'Photography and 1 more'], ['grid', 'Grid and culling', 'grid-2x2', ['grid', 'cull'], 'Stacks, auto-advance'], ['export', 'Export', 'download', ['out'], 'JPEG, to ~/exports'], ['others', 'Other devices', 'wifi', ['serve', 'look'], 'Open at 192.168.1.20'], ['backups', 'Backups', 'database-backup', ['backup'], 'Today, 1:11 AM']],
  eight: [['look', 'Appearance', 'swatch-book', ['theme'], 'System'], ['library', 'Library', 'book-image', ['libs', 'excluded'], 'Photography and 1 more'], ['grid', 'Grid', 'grid-2x2', ['grid'], 'Stacks'], ['cull', 'Culling', 'flag', ['cull'], 'Auto-advance, double tap picks'], ['edit', 'Editing', 'pencil', ['photo'], 'Magnifier'], ['export', 'Export', 'download', ['out'], 'JPEG, to ~/exports'], ['others', 'Other devices', 'wifi', ['serve', 'look'], 'Open at 192.168.1.20'], ['backups', 'Backups', 'database-backup', ['backup'], 'Today, 1:11 AM']],
};

// --- the window -----------------------------------------------------------
const start = () => ({ theme: 'System', magnifier: 1, stacks: 1, advance: 1, l0: 1, l1: 1, l2: 1, keep: 1, open: 1, drives: 1, daily: 1, at: null, folded: {}, tips: {} });

/** A category's cards: one each, its blocks told apart by a small label. */
function cards(s, c, inFold) {
  const many = c[3].length > 1;
  return c[3].map((id) => {
    const b = BLOCKS[id], i = b.why && s.info === 'i';
    const label = many || i ? `<div class="sub-head"><span class="section-label">${b.label}</span>${i ? `<button class="tip ${s.tips[id] ? 'open' : ''}" data-tip="${id}" aria-expanded="${!!s.tips[id]}" aria-label="About ${b.label}">${icon('info')}</button>` : ''}</div>` : '';
    const why = b.why && (s.info === 'text' || s.tips[id]) ? `<p class="dim small why">${b.why}</p>` : '';
    return s.head === 'card' || inFold ? `${label}${s.tips[id] ? why : ''}<div class="rows">${b.rows(s)}</div>${s.tips[id] ? '' : why}` : `${label}${s.tips[id] ? why : ''}<div class="group">${b.rows(s)}</div>${s.tips[id] ? '' : why}`;
  }).join('');
}
const section = (s, c) => s.head === 'card'
  ? `<section class="cat group whole" data-cat="${c[0]}"><h3>${icon(c[2])}${c[1]}</h3>${cards(s, c)}</section>`
  : `<section class="cat ${s.head}" data-cat="${c[0]}"><h3>${s.head === 'tile' ? `<span class="tile">${icon(c[2])}</span>` : icon(c[2])}${c[1]}</h3>${cards(s, c)}</section>`;

function draw(s, device) {
  const cats = GROUPS[s.group], desk = device === 'desk', cur = cats.find((c) => c[0] === s.at);
  const head = (left, title) => `<div class="window-head lip">${left}<h2>${title}</h2><button class="button primary">Save</button></div>`;
  const close = `<button class="icon-btn flat" aria-label="Cancel">${icon('x')}</button>`;
  const side = (pick) => `<nav class="side">${cats.map((c) => `<button class="item ${c[0] === pick ? 'here' : ''}" data-go="${c[0]}">${icon(c[2])}<span class="serif">${c[1]}</span></button>`).join('')}</nav>`;
  if (s.nav === 'jump') {
    const here = cur?.[0] ?? cats[0][0];
    const jump = `<div class="jump"><div class="segmented" role="group" aria-label="Categories">${cats.map((c) => `<button class="${c[0] === here ? 'on' : ''}" data-go="${c[0]}" aria-label="${c[1]}" title="${c[1]}">${icon(c[2])}</button>`).join('')}</div></div>`;
    const body = `<div class="body scroll-well" data-spy>${cats.map((c) => section(s, c)).join('')}<div class="tail"></div></div>`;
    return win(desk, 1, head(close, 'Settings') + (desk ? `<div class="two">${side(here)}${body}</div>` : jump + body));
  }
  if (s.nav === 'list') {
    if (desk) return win(1, 1, head(close, 'Settings') + `<div class="two">${side((cur ?? cats[0])[0])}<div class="body scroll-well">${section(s, cur ?? cats[0])}</div></div>`);
    if (cur) return win(0, 0, head(`<button class="icon-btn flat" data-go="" aria-label="All settings">${icon('chevron-left')}</button>`, cur[1]) + `<div class="body scroll-well in">${cards({ ...s, head: 'over' }, cur)}</div>`);
    return win(0, 0, head(close, 'Settings') + `<div class="body scroll-well"><div class="group list">${cats.map((c) => `<button class="row big" data-go="${c[0]}">${icon(c[2])}<span class="text grow"><span class="serif">${c[1]}</span><span class="dim small">${c[4]}</span></span>${icon('chevron-right')}</button>`).join('')}</div></div>`);
  }
  return win(desk, 0, head(close, 'Settings') + `<div class="body scroll-well">${cats.map((c) => `<section class="group whole" data-cat="${c[0]}"><button class="row big" data-open="${c[0]}" aria-expanded="${!!s.folded[c[0]]}">${icon(c[2])}<span class="text grow"><span class="serif">${c[1]}</span><span class="dim small">${s.folded[c[0]] ? '' : c[4]}</span></span>${icon('chevron-right')}</button>${s.folded[c[0]] ? cards(s, c, 1) : ''}</section>`).join('')}</div>`);
}

const QS = [
  { title: 'Your picks, together', p: 'It starts as my picks and follows yours. Full screen gives it the whole phone.', opts: [{ id: 'OK', title: 'The whole window', words: '', set: {} }] },
  { title: '1. Getting around', p: 'Today it is one long page with ten small headings. ScanRx\'s are easier to see, but there is no way to jump to one.', opts: [
    { id: 'A', rec: 1, title: 'One page, and a row of its icons', words: 'Everything stays on one page to scroll. A tap on an icon goes there, and the row shows where you are. On a desktop the row is a list at the left, with names.', set: { nav: 'jump' } },
    { id: 'B', title: 'A list first, then its page', words: 'As a phone\'s own settings. Short pages and the clearest start. One more tap each way, and you can\'t look through everything.', set: { nav: 'list', at: null } },
    { id: 'C', title: 'Cards that open', words: 'The whole list fits one screen and says how things are set. But everything is hidden until you open it, and it jumps about as you do.', set: { nav: 'fold', folded: { library: 1 } } }] },
  { title: '2. The heading', p: 'Young Serif, with its icon.', short: 1, opts: [
    { id: 'A', rec: 1, title: 'Over its cards', words: 'ScanRx\'s, larger, with more room above it, so a new category reads as a new start.', set: { head: 'over', at: 'library' } },
    { id: 'B', title: 'In the card', words: 'One card for each category, with everything in it. Fewer pieces; the cards get long.', set: { head: 'card', at: 'library' } },
    { id: 'C', title: 'The icon on a green tile', words: 'As an iPhone\'s settings. The most color, and the tile looks a little like a key.', set: { head: 'tile', at: 'library' } }] },
  { title: '3. What goes together', p: 'The names and icons are drafts: write over them in the notes.', short: 1, opts: [
    { id: 'A', rec: 1, title: 'Six', words: '<b>This device</b> (theme, magnifier, pen), <b>Library</b> (and excluded folders), <b>Grid and culling</b>, <b>Export</b> (and the Downloads folder), <b>Other devices</b>, <b>Backups</b>. What only changes the phone in your hand is in one place, so it needs no note saying so.', set: { group: 'six' } },
    { id: 'B', title: 'Eight, by subject', words: 'Appearance, Library, Grid, Culling, Editing, Export, Other devices, Backups. Nearer today\'s. Three of them hold one or two rows, and the flag would mean two things.', set: { group: 'eight' } }] },
  { title: '4. The explanations', p: 'The gray paragraphs under the cards.', short: 1, opts: [
    { id: 'A', rec: 1, title: 'Behind an (i)', words: 'The one the editor\'s sliders have. The short line under each name stays. About a tenth less to scroll, and a quieter page.', set: { info: 'i', at: 'library' } },
    { id: 'B', title: 'Always there, as now', words: 'Nothing to find. Most of them you have read once.', set: { info: 'text', at: 'library' } }] },
  { title: '5. Remove, Switch, Change', p: 'What you press inside a row.', short: 1, opts: [
    { id: 'A', rec: 1, title: 'Small keys', words: 'Everything you press is a key everywhere else in the app.', set: { act: 'keys', at: 'library' } },
    { id: 'B', title: 'Green words, as now', words: 'Quieter with many rows, and easier to take for plain text.', set: { act: 'words', at: 'library' } }] },
];
/** Which part of the window each question's picks set, for the one at the top. */
const PICKED = { 1: { A: { nav: 'jump' }, B: { nav: 'list' }, C: { nav: 'fold' } }, 2: { A: { head: 'over' }, B: { head: 'card' }, C: { head: 'tile' } }, 3: { A: { group: 'six' }, B: { group: 'eight' } }, 4: { A: { info: 'i' }, B: { info: 'text' } }, 5: { A: { act: 'keys' }, B: { act: 'words' } } };
