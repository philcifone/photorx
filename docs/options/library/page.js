// The mockups for adding a library. One small model of made-up folders; each option is
// a function that draws it from its own state `s`, and is drawn again on every change.
const $ = (q, el = document) => el.querySelector(q), $$ = (q, el = document) => [...el.querySelectorAll(q)];
const icon = (n) => `<svg class="i" viewBox="0 0 24 24" aria-hidden="true">${ICONS[n]}</svg>`;

// ---- The folders ---- (path, does it look like an app's own files)
const TREE = [
  ['clients', ['clients/2025', 'clients/2026']],
  ['exports', []],
  ['film-scans', ['film-scans/contact-sheets', 'film-scans/negatives']],
  ['lightroom-catalogs', []],
  ['personal', ['personal/family', 'personal/travel']],
  ['phone', ['phone/camera', 'phone/thumbs']],
  ['uploads', ['uploads/2024', 'uploads/2025', 'uploads/2026']],
];
const APPS = ['lightroom-catalogs', 'phone/thumbs'];
const nameOf = (p) => p.split('/').pop();
const under = (s, p) => [...s.out].some((o) => p.startsWith(o + '/'));

// ---- Pieces ----
const key = (label, act, arg = '', cls = '') => `<button class="button ${cls}" data-act="${act}" data-arg="${arg}">${label}</button>`;

/** One folder's row: excluded ones gray and struck through, with Include. */
function folderRow(s, p, kids, depth = 0) {
  const out = s.out.has(p), below = under(s, p), hint = s.hint !== 'none' && APPS.includes(p);
  const sub = out ? (s.hint === 'auto' && hint ? 'Excluded for you: looks like app files' : 'Excluded') : below ? 'Excluded with its folder'
    : hint ? '' : kids.length ? `${kids.length} folders` : '';
  return `<div class="row ${out || below ? 'out' : ''} ${below ? 'under' : ''}" style="padding-left:${6 + depth * 26}px">
    <button class="twist ${kids.length ? '' : 'none'}" data-act="open" data-arg="${p}" aria-expanded="${s.open.has(p)}" aria-label="Show the folders in ${nameOf(p)}">${icon('chevron-right')}</button>
    ${icon(out || below ? 'folder-x' : 'folder')}
    <span class="name"><span>${nameOf(p)}</span>${sub ? `<span class="small muted">${sub}</span>` : ''}${hint && !out && !below ? `<span class="flag">${icon('info').replace('class="i"', 'class="i" style="width:14px;height:14px;color:inherit"')}Looks like app files</span>` : ''}</span>
    ${key(out ? 'Include' : 'Exclude', 'toggle', p)}</div>`;
}
const list = (s) => `<div class="card">${TREE.map(([p, kids]) => folderRow(s, p, kids) + (s.open.has(p) ? kids.map((k) => folderRow(s, k, [], 1)).join('') : '')).join('')}</div>`;
const chosen = (name = 'Photography', path = '/mnt/photos/Photography') => `<div class="card"><div class="row">${icon('folder-open')}<span class="name"><span>${name}</span><span class="small muted mono">${path}</span></span>${key('Change', 'none')}</div></div>`;
// A folder inside an excluded one is covered by it, so it is not counted.
const said = (s) => { const n = [...s.out].filter((p) => !under(s, p)).length; return n ? `${n} folder${n > 1 ? 's' : ''} excluded` : 'Everything in it'; };
const bar = (s, label = 'Add and scan', cls = '') => `<div class="bar ${cls}"><div><span class="lefts small muted">${said(s)}</span>${key(label, 'add', '', 'primary')}</div></div>`;

// ---- The words at the top (question 2) ----
const LEAD = 'Pick your main photography folder, the one that holds all the others. Exclude what you don\'t want, then add it. photoRx only reads it: no photo is moved, copied or changed.';
const words = {
  A: (s) => `<p class="lead">${LEAD}</p>
    <button class="more" data-act="more" aria-expanded="${!!s.more}">${icon('chevron-down')}How libraries work</button>
    ${s.more ? `<div class="moretext small"><p>A library is a folder photoRx knows. It scans the whole folder once, then only looks for what changed.</p><p>Later, any folder inside can be a library of its own, for clients or one project. It opens at once, with the same stars and edits, because it was already scanned.</p><p>Excluded folders can come back any time, in Settings.</p></div>` : ''}`,
  B: () => `<p class="lead">Pick the folder that holds all the others. photoRx only reads it.</p>
    <div class="pic"><b>Photography <span class="small muted">scanned once</span></b><div class="in"><span class="lib">uploads</span><span class="lib">clients</span><span>personal</span><span class="no">exports</span></div><span class="small muted">Green: a library of its own too, no second scan. Struck out: excluded.</span></div>`,
  C: () => `<div class="tips"><div class="card"><b>Start at the top</b><p class="small muted">Add the one folder that holds all your photos.</p></div><div class="card"><b>Exclude the clutter</b><p class="small muted">App files, old exports, thumbnails.</p></div><div class="card"><b>Split it later</b><p class="small muted">Folders inside can be libraries too, with no second scan.</p></div></div>`,
};
const TITLE = '<h2>Add a library</h2>';

// ---- 1: the page ----
const page = {
  A: (s) => s.added ? after.A(s) : `<div class="scroll">${TITLE}${words[s.words ?? 'A'](s)}<h3 class="section-label">Folder</h3>${chosen()}<h3 class="section-label">What's in it</h3>${list(s)}</div>${bar(s)}`,
  B: (s) => {
    if (s.added) return after.A(s);
    const row = (p) => `<div class="row" data-drag="${p}"><span class="grip" aria-hidden="true">${icon('grip-vertical')}</span>${icon(s.out.has(p) ? 'folder-x' : 'folder')}<span class="name"><span>${nameOf(p)}</span></span>${key(s.out.has(p) ? 'Include' : 'Exclude', 'toggle', p)}</div>`;
    const tops = TREE.map(([p]) => p), ins = tops.filter((p) => !s.out.has(p)), outs = tops.filter((p) => s.out.has(p));
    return `<div class="scroll wide">${TITLE}${words.A(s)}${chosen()}<div class="cols"><div class="card col" data-col="in"><div class="colhead">In the library</div>${ins.map(row).join('')}</div><div class="card col" data-col="out"><div class="colhead">Excluded</div>${outs.map(row).join('') || '<p class="drop muted">Drag folders here</p>'}</div></div></div>${bar(s, undefined, 'wide')}`;
  },
  C: (s) => {
    if (s.added) return after.A(s);
    const n = s.step ?? 0, dots = `<div class="steps" aria-label="Step ${n + 1} of 3">${[0, 1, 2].map((i) => `<i class="${i <= n ? 'on' : ''}"></i>`).join('')}</div>`;
    const body = [
      `<h2>Where are your photos?</h2>${words.A(s)}${chosen()}`,
      `<h2>Anything to exclude?</h2><p class="lead">These won't be scanned or shown.</p>${list(s)}`,
      `<h2>Ready to scan</h2>${chosen()}<p class="lead">${said(s)}. ${[...s.out].map(nameOf).join(', ')}</p><p class="muted">You can start looking at photos while the scan runs.</p>`,
    ][n];
    return `<div class="scroll">${dots}${body}</div><div class="bar"><div>${n ? key('Back', 'step', n - 1) : '<span></span>'}${n < 2 ? key('Next', 'step', n + 1, 'primary') : key('Add and scan', 'add', '', 'primary')}</div></div>`;
  },
};

// ---- 4: after Add ----
const tops = (s) => TREE.filter(([p]) => !s.out.has(p));
const scanning = `<div class="card" style="padding:12px"><div class="switchrow"><b>Scanning Photography</b><span class="small muted">41,200 photos</span></div><div class="prog" style="margin-top:9px"><i></i></div></div>`;
const after = {
  A: (s) => `<div class="scroll"><h2>Photography is added</h2>${scanning}
    <h3 class="section-label">Libraries inside it</h3>
    <p class="lead">Want a folder on its own, like clients or one project? Make it a library too. It opens at once, with the same stars and edits. No second scan.</p>
    <div class="card">${tops(s).map(([p]) => `<div class="row">${icon(s.libs.has(p) ? 'library' : 'folder')}<span class="name"><span>${p}</span>${s.libs.has(p) ? '<span class="small muted">A library too</span>' : ''}</span>${key(s.libs.has(p) ? 'Undo' : 'Make a library', 'lib', p)}</div>`).join('')}</div></div>
    <div class="bar"><div><span class="lefts small muted">Or do this later, in Settings</span>${key('Open photoRx', 'back', '', 'primary')}</div></div>`,
  B: (s) => `<div class="fakebar">Photography</div><div class="photos">${'<i></i>'.repeat(60)}</div>
    ${s.closed ? '' : `<div class="notice">${icon('lightbulb')}<span class="name small">Any folder here can be a library of its own, with no second scan. Press and hold it in the folder list.</span>${key('OK', 'close')}</div>`}`,
  C: (s) => `<div class="scroll">${TITLE}<p class="lead">${LEAD}</p>${chosen()}<p class="lead">Turn on Library for a folder you want to open on its own too.</p>
    <div class="card">${TREE.map(([p]) => { const o = s.out.has(p); return `<div class="row ${o ? 'out' : ''}">${icon(o ? 'folder-x' : s.libs.has(p) ? 'library' : 'folder')}<span class="name"><span>${p}</span>${o ? '<span class="small muted">Excluded</span>' : ''}</span>${o ? '' : `<label class="small muted" style="display:flex;gap:6px;align-items:center">Library<input type="checkbox" class="switch" data-act="lib" data-arg="${p}" ${s.libs.has(p) ? 'checked' : ''}></label>`}${key(o ? 'Include' : 'Exclude', 'toggle', p)}</div>`; }).join('')}</div></div>${bar(s)}`,
};

// ---- 5: an inner folder picked first ----
const small = (s) => `<h3 class="section-label">What's in it</h3><div class="card">${['2024', '2025', '2026'].map((y) => folderRow(s, y, [])).join('')}</div>`;
const inner = {
  A: (s) => `<div class="scroll">${TITLE}${s.top ? chosen() + list(s) : chosen('uploads', '/mnt/photos/Photography/uploads') + `<div class="tip">${icon('lightbulb')}<div class="name"><b>Photography</b> holds this folder and 6 more. Add that one, and uploads can be a library inside it.<br>${key('Use Photography', 'top')}</div></div>` + small(s)}</div>${bar(s)}`,
  B: (s) => inner.C(s) + (s.closed || s.top ? '' : `<div class="veil"><div class="win"><div class="in"><h2>Add Photography instead?</h2><p>It holds uploads and 6 more folders. Scan it once, and uploads can be a library inside it.</p><div class="keys">${key('Keep uploads', 'close')}${key('Use Photography', 'top', '', 'primary')}</div></div></div></div>`),
  C: (s) => `<div class="scroll">${TITLE}${s.top ? chosen() + list(s) : chosen('uploads', '/mnt/photos/Photography/uploads') + small(s)}</div>${bar(s)}`,
};

// ---- 6: a folder renamed on disk ----
const grid = (name) => `<div class="fakebar">${name}</div><div class="photos">${'<i></i>'.repeat(48)}</div>`;
const renamed = {
  A: (s) => grid('all-uploads') + (s.closed ? '' : `<div class="notice">${icon('folder-pen')}<span class="name small"><b>ALL UPLOADS</b> is now <b>all-uploads</b>. Its 123,541 photos kept their stars and edits.</span>${key('OK', 'close')}</div>`),
  B: (s) => grid(s.closed ? 'all-uploads' : 'ALL UPLOADS') + (s.closed ? '' : `<div class="veil"><div class="win"><div class="in"><h2>Was this folder renamed?</h2><p><b>ALL UPLOADS</b> is gone, and <b>all-uploads</b> holds the same 123,541 photos.</p><div class="keys">${key('No, a new folder', 'close')}${key('Yes, renamed', 'close', '', 'primary')}</div></div></div></div>`),
  C: () => grid('all-uploads'),
};
// ---- 7: removing, then forgetting ---- (Photography: in, removed, forgotten; uploads: in or gone)
const removing = (s) => {
  const top = s.top7 ?? 'in', up = s.up7 ?? 'in', w = s.win;
  const lib = (name, sub) => `<div class="row">${icon('library')}<span class="name"><span>${name}</span><span class="small muted">${sub}</span></span>${key('Remove', 'win', name)}</div>`;
  const listed = (top === 'in' ? lib('Photography', '/mnt/photos/Photography') : '') + (up === 'in' ? lib('uploads', top === 'in' ? 'Inside Photography' : '/mnt/photos/Photography/uploads') : '');
  const win = (h, text, keys) => `<div class="veil"><div class="win"><div class="in"><h2>${h}</h2>${text}<div class="keys">${keys}</div></div></div></div>`;
  return `<div class="scroll"><h2>Settings</h2><h3 class="section-label">Library</h3><div class="card">${listed || '<div class="row muted">No library yet</div>'}</div>
    ${top === 'in' ? '' : `<button class="more" data-act="fold" aria-expanded="${!!s.fold}">${icon('chevron-down')}Removed libraries</button>`}
    ${s.fold && top === 'removed' ? `<div class="card"><div class="row">${icon('folder')}<span class="name"><span>Photography</span><span class="small muted">${up === 'in' ? 'uploads still uses its stars and edits' : 'Stars and edits kept'}</span></span>${key('Put back', 'put')}</div><div class="row"><span class="name small muted">${up === 'in' ? 'Remove uploads too, to forget them' : 'Delete what photoRx knows about it'}</span><button class="button" data-act="win" data-arg="forget" ${up === 'in' ? 'disabled' : ''}>Forget...</button></div></div>` : ''}
    ${s.fold && top === 'forgotten' ? `<div class="card"><div class="row">${icon('folder-x')}<span class="name"><span>Photography, forgotten</span><span class="small muted mono">photography-marks-2026-12-29.json</span></span></div><div class="row" style="justify-content:flex-end">${key('Download', 'none')}${key('Restore', 'put', '', 'primary')}</div></div>` : ''}
    ${s.fold ? `<p class="small muted">Have a marks file from before? ${'<button class="more" data-act="none">Restore from a file</button>'}</p>` : ''}${top !== 'in' || up !== 'in' ? `<p>${key('Start over', 'back')}</p>` : ''}</div>
    ${w === 'Photography' || w === 'uploads' ? win(`Remove ${w}?`, `<p>It leaves your list. Your photos stay where they are, and photoRx keeps its stars, flags and edits. Add the folder again and they're back.</p>`, key('Cancel', 'win') + key('Remove', 'gone', w, 'primary')) : ''}
    ${w === 'forget' ? win('Forget Photography?', `<p>photoRx deletes its stars, flags, keywords and edits. Your photos are not touched.</p><p>First it saves them all in one small file. Give that file back to photoRx, and they return.</p>`, key('Cancel', 'win') + key('Forget', 'forget', '', 'danger')) : ''}`;
};

// ---- The questions ----
const QS = [
  { title: '1. The page', p: 'Choose a folder, exclude what you don\'t want, press Add. Which way round?', opts: [
    { id: 'A', rec: 1, title: 'One page, one list', words: 'Everything in one view. A folder opens to show the ones inside, so you can exclude phone/thumbs and keep the rest of phone.', draw: page.A },
    { id: 'B', title: 'Two lists, drag between', words: 'Drag a folder by its grip, or press the key. Clear, and more fun; but a folder inside a folder is hard to show in two lists, and on a phone the second list is below the first.', draw: page.B },
    { id: 'C', title: 'Three steps', words: 'One question at a time, the least to read at once. More presses, and you go back to change something.', draw: page.C }] },
  { title: '2. How much it says', p: 'Every version nudges toward the top folder. How much more should be on the page?', short: 1, opts: [
    { id: 'A', rec: 1, title: 'Three short sentences, the rest folded', words: 'What to do, and the promise that photos are not touched. How libraries work opens if you want it.', draw: (s) => page.A({ ...s, words: 'A' }) },
    { id: 'B', title: 'A small picture', words: 'Shows the idea instead of telling it: one big folder, libraries inside, something excluded. Takes more room.', draw: (s) => page.A({ ...s, words: 'B' }) },
    { id: 'C', title: 'Three tips', words: 'Reads like advice from us. The heaviest on a phone, and people skip tip cards.', draw: (s) => page.A({ ...s, words: 'C' }) }] },
  { title: '3. Spotting clutter', p: 'photoRx can guess from the name that a folder belongs to another app: Lightroom catalogs, thumbnails. Look at lightroom-catalogs, and thumbs inside phone.', short: 1, opts: [
    { id: 'A', rec: 1, title: 'Point it out', words: 'A small note on the row. You decide.', draw: page.A, set: { hint: 'tag', open: ['phone'], scroll: 1 } },
    { id: 'B', title: 'Exclude it already', words: 'Fewer presses, and Include brings it back. But a wrong guess hides photos from someone who doesn\'t look.', draw: page.A, set: { hint: 'auto', open: ['phone'], out: APPS, scroll: 1 } },
    { id: 'C', title: 'Say nothing', words: 'The plainest. People find the clutter after the scan.', draw: page.A, set: { hint: 'none', open: ['phone'], scroll: 1 } }] },
  { title: '4. Libraries inside it', p: 'The top folder is scanned once, with everything under it. A library inside is only a second door to the same photos, so it costs nothing. Where do we say so?', opts: [
    { id: 'A', rec: 1, title: 'The next page, while it scans', words: 'There is a wait anyway, so it fills it. One press per folder, or skip it.', draw: after.A },
    { id: 'B', title: 'One notice, later', words: 'Straight to the photos, with a single tip. The quickest start; easy to miss.', draw: after.B },
    { id: 'C', title: 'On the first page', words: 'A switch on each row. No second page, but two choices per folder before you have seen a photo.', draw: after.C }] },
  { title: '5. Someone picks an inside folder first', p: 'What you did: uploads first, the top folder later. It works either way now, since the top folder starts from what uploads already has. Should photoRx nudge?', short: 1, opts: [
    { id: 'A', rec: 1, title: 'A line with a key', words: 'Shows only when the folder above has more folders with photos in them. Ignore it and carry on.', draw: inner.A, set: { out: [] } },
    { id: 'B', title: 'Ask', words: 'Nobody misses it. But it stops people who meant what they picked.', draw: inner.B, set: { out: [] } },
    { id: 'C', title: 'Nothing', words: 'No nudge. They find out later, as you did, but now nothing is lost by it.', draw: inner.C, set: { out: [] } }] },
  { title: '6. A folder renamed on disk', p: 'You rename ALL UPLOADS to all-uploads. photoRx sees the same photos under a new name, and moves everything it knows across.', short: 1, opts: [
    { id: 'A', rec: 1, title: 'Follow it, and say so', words: 'Nothing to do. One notice, so you know it noticed.', draw: renamed.A },
    { id: 'B', title: 'Ask first', words: 'You confirm each rename. Safe, but there is only one sensible answer, and twenty renames ask twenty times.', draw: renamed.B },
    { id: 'C', title: 'Follow it quietly', words: 'Only the log says so.', draw: renamed.C }] },
  { title: '7. Removing and forgetting', p: 'Your idea, built out. Remove never loses anything. Forget is out of the way, and leaves a file that brings it all back. Try it: remove both libraries, open Removed libraries, then Forget and Restore.', short: 1, opts: [
    { id: 'OK', rec: 1, title: 'Remove, then Forget, four presses down', words: 'Forget is only in Removed libraries, which shows once you have removed one. The file stays with photoRx, and you can download it too.', draw: removing }] },
];

// ---- The page itself ----
const picks = {}, notes = {}, mounted = [];
let device = matchMedia('(min-width:900px)').matches ? 'desk' : 'phone';
try { Object.assign(picks, JSON.parse(localStorage.getItem('photorx-lib-picks') ?? '{}')); Object.assign(notes, JSON.parse(localStorage.getItem('photorx-lib-notes') ?? '{}')); } catch {}
const keep = () => { try { localStorage.setItem('photorx-lib-picks', JSON.stringify(picks)); localStorage.setItem('photorx-lib-notes', JSON.stringify(notes)); } catch {} };

$('#qs').innerHTML = QS.map((q, i) => `<section class="q"><h2>${q.title}</h2><p>${q.p}</p><div class="opts">${q.opts.map((o) => `<div class="opt ${o.rec ? 'rec' : ''}" data-q="${i}" data-o="${o.id}"><h3>${o.id === 'OK' ? '' : o.id + '. '}${o.title}${o.rec ? `<span class="tag">${o.id === 'OK' ? 'My choice' : 'Recommended'}</span>` : ''}</h3><p>${o.words}</p><div class="fit"><div class="dev ${q.short ? 'short' : ''}"></div></div><button class="button pick">Pick ${o.id}</button></div>`).join('')}</div><textarea class="note" rows="2" data-q="${i}" aria-label="Notes on question ${i + 1}" placeholder="Notes"></textarea></section>`).join('');

/** One mockup: its state, drawn into its .dev, its keys handled here. */
function mount(el, o) {
  const fresh = () => ({ hint: 'tag', ...o.set, out: new Set(o.set?.out ?? ['exports']), open: new Set(o.set?.open ?? []), libs: new Set() });
  let s = fresh();
  const dev = $('.dev', el);
  const draw = (keepScroll = true) => {
    const y = $('.scroll', dev)?.scrollTop ?? 0;
    dev.classList.toggle('phone', device === 'phone'); dev.classList.toggle('desk', device === 'desk');
    dev.innerHTML = o.draw(s);
    const sc = $('.scroll', dev); if (sc) sc.scrollTop = keepScroll ? y : 0;
    fit();
  };
  const fit = () => { // The desktop is drawn full size, then scaled to the column.
    const f = $('.fit', el), k = device === 'desk' ? Math.min(1, (f.clientWidth - 8) / 1080) : 1;
    dev.style.transform = k < 1 ? `scale(${k})` : ''; f.style.height = device === 'desk' ? dev.offsetHeight * k + 8 + 'px' : '';
  };
  const ACT = {
    toggle: (p) => { s.out.has(p) ? s.out.delete(p) : s.out.add(p); s.libs.delete(p); },
    open: (p) => (s.open.has(p) ? s.open.delete(p) : s.open.add(p)),
    lib: (p) => (s.libs.has(p) ? s.libs.delete(p) : s.libs.add(p)),
    more: () => (s.more = !s.more), step: (n) => (s.step = +n), top: () => { s.top = true; s.out.clear(); }, close: () => (s.closed = true),
    win: (w) => (s.win = w), fold: () => (s.fold = !s.fold), forget: () => { s.top7 = 'forgotten'; s.win = ''; }, put: () => { s.top7 = 'in'; s.fold = false; },
    gone: (w) => { w === 'uploads' ? (s.up7 = 'gone') : (s.top7 = 'removed'); s.win = ''; }, add: () => (s.added = true), back: () => (s = fresh()), none: () => {},
  };
  dev.addEventListener('click', (e) => {
    const b = e.target.closest('[data-act]'); if (!b) return;
    const act = b.dataset.act, arg = b.dataset.arg;
    ACT[act](arg); draw(!['step', 'add', 'back', 'top'].includes(act));
    $(`[data-act="${act}"][data-arg="${CSS.escape(arg ?? '')}"]`, dev)?.focus({ preventScroll: true });
  });
  // Option 1B: a folder dragged by its grip, by mouse or finger.
  dev.addEventListener('pointerdown', (e) => {
    const g = e.target.closest('.grip'); if (!g) return;
    e.preventDefault();
    const p = g.closest('[data-drag]').dataset.drag, ghost = Object.assign(document.createElement('div'), { className: 'ghost', innerHTML: icon('folder') + p });
    document.body.append(ghost);
    const at = (ev) => document.elementFromPoint(ev.clientX, ev.clientY)?.closest('.col');
    const move = (ev) => { ghost.style.left = ev.clientX + 'px'; ghost.style.top = ev.clientY + 'px'; const c = at(ev); $$('.col', dev).forEach((x) => x.classList.toggle('over', x === c)); };
    const end = (ev) => {
      removeEventListener('pointermove', move); removeEventListener('pointerup', end); removeEventListener('pointercancel', end); ghost.remove();
      const c = ev.type === 'pointerup' ? at(ev) : null;
      if (c && dev.contains(c)) c.dataset.col === 'out' ? s.out.add(p) : s.out.delete(p);
      draw();
    };
    move(e); addEventListener('pointermove', move); addEventListener('pointerup', end); addEventListener('pointercancel', end);
  });
  draw();
  if (o.set?.scroll) $('.scroll', dev).scrollTop = 9999; // Question 3 is about the rows.
  mounted.push({ draw, fit });
}
const showPicks = () => {
  $$('.pick').forEach((b) => { const { q, o } = b.closest('.opt').dataset, on = picks[q] === o; b.setAttribute('aria-pressed', on); b.textContent = on ? 'Picked' : o === 'OK' ? 'Fine by me' : `Pick ${o}`; });
  $('#count').textContent = `${Object.values(picks).filter(Boolean).length} of ${QS.length} picked`;
};
const press = (el, v) => $$('button', el).forEach((b) => { const on = b.dataset.v === v; b.classList.toggle('on', on); b.setAttribute('aria-pressed', on); });

document.documentElement.dataset.device = device;
$$('.opt').forEach((el) => mount(el, QS[el.dataset.q].opts.find((o) => o.id === el.dataset.o)));
$$('.note').forEach((n) => { n.value = notes[n.dataset.q] ?? ''; n.oninput = () => { notes[n.dataset.q] = n.value; keep(); }; });
$('#qs').addEventListener('click', (e) => { const b = e.target.closest('.pick'); if (!b) return; const { q, o } = b.closest('.opt').dataset; picks[q] = picks[q] === o ? undefined : o; keep(); showPicks(); });
$('#device').onclick = (e) => { const v = e.target.dataset.v; if (!v) return; device = v; document.documentElement.dataset.device = v; press($('#device'), v); mounted.forEach((m) => m.draw()); };
$('#theme').onclick = (e) => { const v = e.target.dataset.v; if (!v) return; document.documentElement.dataset.theme = v; press($('#theme'), v); try { localStorage.setItem('photorx-lib-theme', v); } catch {} };
$('#copy').onclick = async () => {
  const t = 'Adding a library:\n' + QS.map((q, i) => `${i + 1}: ${picks[i] ?? 'no pick'}${notes[i]?.trim() ? ' - ' + notes[i].trim() : ''}`).join('\n');
  // Plain HTTP on the LAN has no clipboard API: the old way then.
  let ok = false; try { await navigator.clipboard.writeText(t); ok = true; } catch { const a = Object.assign(document.createElement('textarea'), { value: t }); document.body.append(a); a.select(); ok = document.execCommand('copy'); a.remove(); }
  $('#copy').textContent = ok ? 'Copied' : 'Copy failed'; setTimeout(() => ($('#copy').textContent = 'Copy my picks'), 1800);
};
addEventListener('resize', () => mounted.forEach((m) => m.fit()));
press($('#device'), device); press($('#theme'), document.documentElement.dataset.theme); showPicks();
