const $ = (q, el = document) => el.querySelector(q), $$ = (q, el = document) => [...el.querySelectorAll(q)];
const icon = (n) => `<svg class="i" viewBox="0 0 24 24" aria-hidden="true">${ICONS[n]}</svg>`;
const btn = (t, c = '') => `<button class="button ${c}">${t}</button>`;
const scr = (html, cls = '') => `<div class="scr ${cls}">${html}</div>`;
const win = (h, body, verb, cls = 'primary') => `<div class="t-win"><div class="window-head"><button class="icon-btn flat" aria-label="Cancel">${icon('x')}</button><h2>${h}</h2>${btn(verb, cls)}</div><div class="body">${body}</div></div>`;
const lib = (ic, text, ok = 1) => `<div class="t-lib"><span class="icon">${icon(ic)}</span><span class="text">${text}</span>${ok ? btn('OK') : ''}</div>`;
const sav = (ic, a, b, more = '', bad) => `<div class="t-sav ${bad ? 'failed' : ''}"><span class="icon">${icon(ic)}</span><span class="text"><span>${a}</span><span class="dim small">${b}</span></span>${more}<button class="icon-btn flat close" aria-label="Close">${icon('x')}</button></div>`;
const card = (ic, a, b, more = '', cls = '') => `<div class="n-card ${cls}">${icon(ic)}<div class="text"><b style="font-weight:600">${a}</b>${b ? `<span class="muted">${b}</span>` : ''}</div>${more}</div>`;

// t: the looks there are today [html, name, where]; all: the rest of the words; opts: the choices.
const QS = [
  { title: '1. Passing news', p: 'Something went fine. It shows for a moment and goes by itself.', t: [
    [scr('<div class="bottom-card">This folder is already in your library.</div>'), 'A card along the bottom edge', 'Add a library. 4 seconds, or a tap.'],
    [scr(sav('circle-check', 'Saved <b class="name">DSCF8112-edit.jpg</b>', '~/Downloads', `<button class="action">${icon('folder-open')}Show in folder</button>`)), 'A floating card with an icon and an X', 'A download, in the desktop app. 6 seconds.'],
    [scr('<div class="t-status"><span class="ok">Smushed 3 steps into one picture</span></div>'), 'Green words in the editor\'s bottom line', 'In place of the file\'s name. 5 seconds.'],
    [scr(`<div class="t-pill export">${icon('check')}<span class="what">Saved DSCF8112-edit.jpg</span></div>`), 'A dark pill over the photo', 'An export finished, in the editor. 4 seconds.'],
    [scr('<p>Saved as Winter. It is under Looks, first in the row.</p>', 'form'), 'Plain words where you are', 'Save as a look.']],
    all: ['Downloading NAME. Your browser saves it to its downloads.', 'This is a glitchRx project. Open it in glitchRx to edit it.', 'Left out 2 glitchRx projects. Open them in glitchRx to edit them.', 'Those steps are switched off: nothing to smush', 'Unsmushed: 3 steps are back', 'It has a mask of its own now: NAME', 'Nothing random to re-roll in these steps', 'New seeds for 3 steps', 'NAME: its steps moved together', 'An export is already running', 'Loaded NAME', 'Downloaded NAME'],
    opts: [
      { id: 'A', rec: 1, title: 'One floating card', words: 'The saved-file card for all of it, without the X: it goes by itself, or at a tap. An icon says what kind of news it is. It sits above the editor\'s bars.', html: scr(card('circle-check', 'Smushed 3 steps into one picture', '', '', 'in')) },
      { id: 'B', title: 'The card along the edge', words: 'What Add a library has. Calm, and wide: it covers the keys at the bottom of a phone while it is there.', html: scr('<div class="bottom-card">Smushed 3 steps into one picture</div>', 'today') },
      { id: 'C', title: 'The dark pill, at the top', words: 'Smallest, and the same over a photo as anywhere. No room for a second line or a key.', html: scr(`<div class="t-pill">${icon('check')}Smushed 3 steps into one picture</div>`) }] },
  { title: '2. Please wait', p: 'photoRx is busy with something you asked for.', t: [
    [scr('<div class="t-line"><i></i></div>'), 'The green line under the top bar', 'Anywhere, for short waits. No words.'],
    [scr('<div class="bottom-card">Opening <b style="font-weight:600">uploads</b></div>'), 'A card along the bottom edge', 'Another library is opening. The page waits.'],
    [scr('<div class="t-pill">Developing DSCF8112.RAF</div>'), 'A dark pill', 'Opening a photo in the editor.'],
    [scr(`<div class="t-pill export"><span class="what">Step 2 of 3</span><button class="icon-btn flat" aria-label="Cancel" style="min-height:30px;color:#fff">${icon('x')}</button><span class="track"><span class="fill"></span></span></div>`), 'The pill with a progress line', 'An export in the editor.'],
    [scr('<p>Copying 120 of 340 photos...</p><progress max="340" value="120"></progress><p class="dim small">To <span class="mono">~/exports</span>. You can close this; the copy carries on.</p>', 'form'), 'A bar in its window', 'Export and Import.'],
    [scr('<p class="t-note soft">Loading...</p>'), 'Gray words', 'A folder, the card, Settings.'],
    [`<div class="scr"><div class="t-load"><h2>photoRx</h2><p>Opening your library</p></div></div>`, 'The desktop app\'s start', 'The aperture turns above it.']],
    all: ['Opening NAME', 'Reading the raw', 'Opening the card...', 'Reading the card, 40 of 312', 'Indexing the library...', 'Bringing back stars and edits. 1,204 of 5,310 photos so far', 'Opening to other devices...', 'Closing to other devices...', 'Writing...', 'Packing the project', 'NAME is ready (a phone\'s export, with Save)'],
    opts: [
      { id: 'A', rec: 1, title: 'The line, then the pill', words: 'Short waits get the green line alone. Anything longer than a second adds the pill, saying what it is, with progress and an X where there are any. Windows keep their bar inside.', html: scr(`<div class="t-line"><i></i></div><div class="t-pill export"><span class="what">Opening uploads</span><span class="track"><span class="fill"></span></span></div>`) },
      { id: 'B', title: 'The line, then the floating card', words: 'The same card as news and OK, so one look for all. Heavier, and it sits lower on the photo.', html: scr(`<div class="t-line"><i></i></div>${card('refresh-cw', 'Opening uploads', '')}`) }] },
  { title: '3. Something you should know', p: 'It stays until you have read it.', t: [
    [scr(lib('unplug', '<span>External drive <b>T7</b> not found.</span><span class="dim small">Ensure your disk is plugged in and mounted.</span>')), 'A floating card with OK', 'The library\'s drive is away.'],
    [scr(lib('folder-pen', '<span><b>ALL UPLOADS</b> is now <b>uploads</b>. Its 123,541 photos kept their stars and edits.</span>')), 'The same', 'A folder was renamed on the disk.'],
    [scr(sav('triangle-alert', 'Not undone', 'The photo was edited since the turn. That edit is kept.', '', 1)), 'The saved-file card, with a red icon', 'Goes by itself after 12 seconds, so it can be missed.'],
    [scr(`<div class="t-status"><span class="err">Not saved yet: the server did not answer. Trying again. ${btn('ok')}</span></div>`), 'Red words in the editor\'s bottom line', 'With a small key that says ok, in small letters.'],
    [scr('<div class="t-status"><span>DSCF8112.RAF</span><span class="err kept">Not saved</span></div>'), 'Two red words, lasting', 'Why is only in a tooltip, which a phone never shows.']],
    all: ['5,310 photos got their stars and edits back.', '12 not found. Their stars and edits are still in the file.', 'Could not save NAME', 'NAME did not open', 'This photo\'s edit could not be read (reason). Changes here are not saved, so it is kept as it was.', 'And whatever reason the server gives'],
    opts: [
      { id: 'A', rec: 1, title: 'The floating card, with OK', words: 'The same card as news, but it waits. A red icon when something failed. The editor\'s red lines become this, and Not saved can be tapped to read why.', html: scr(card('triangle-alert', 'Not saved yet', 'The server did not answer. Trying again.', btn('OK'), 'bad')) },
      { id: 'B', title: 'A window in the middle', words: 'Impossible to miss, and it stops your work for things that rarely need it.', html: scr(`<div class="n-win"><h2>Not saved yet</h2><p>The server did not answer. Trying again.</p><div class="end">${btn('OK', 'primary')}</div></div>`, 'mid dimmed') }] },
  { title: '4. A question', p: 'It needs an answer before anything happens.', t: [
    [scr(win('Remove Photography?', '<p class="mono dim small">/mnt/photos/Photography</p><p>It leaves your list. Your photos stay where they are, and photoRx keeps their stars, flags and edits.</p>', 'Remove'), 'mid dimmed'), 'A window, its key in the head', 'Remove, Forget (red) and Exclude.'],
    [scr(`<div class="t-win taken"><div class="body"><h2>DSCF8112.jpg already exists</h2><p>Replace it with this export, or keep both under the next free name.</p><div class="three">${btn('Cancel')}${btn('Keep both')}${btn('Replace', 'primary')}</div></div></div>`, 'mid dimmed'), 'A smaller window, its keys at the foot', 'An export\'s name is taken.'],
    [scr(`<div class="row"><span>travel/dc</span><button class="raised glow lit t-ask">${icon('trash-2')}Delete keyword</button></div>`, 'form'), 'The key itself asks', 'First a trash can; a tap turns it into this for 5 seconds.']],
    all: ['Forget NAME? (red)', 'Exclude FOLDER?', 'Cancel export', 'Discard', 'Stop importing', 'Stop exporting', 'New token', 'Take off, or Delete mask', 'You have a look named NAME. Replace it?', 'The browser\'s own question when you leave with an edit unsaved: its look can\'t be changed'],
    opts: [
      { id: 'A', rec: 1, title: 'One window, keys at the foot', words: 'The question as its title, what happens in a sentence or two, and the keys where your thumb is. Red only for what can\'t be undone. The key that asks in place stays for small things.', html: scr(`<div class="n-win"><h2>Remove Photography?</h2><p>It leaves your list. Your photos, stars and edits all stay.</p><div class="end">${btn('Cancel')}${btn('Remove', 'primary')}</div></div>`, 'mid dimmed') },
      { id: 'B', title: 'One window, keys in the head', words: 'As Remove and Exclude are now, and like the large sheets. The answer is far from the thumb, and three answers don\'t fit.', html: scr(win('Remove Photography?', '<p>It leaves your list. Your photos, stars and edits all stay.</p>', 'Remove'), 'mid dimmed') }] },
  { title: '5. It didn\'t work, in a window', p: 'You pressed a key in a form, and it was refused; or something in it must be fixed first.', t: [
    [scr('<p class="t-err small">Not enough room: 4.2 GB more is needed.</p>', 'form'), 'Small red words', 'Import, Export, Exclude, Remove, Keywords, folders. Sizes differ a little in each: 0.8, 0.82 and 0.85.'],
    [scr('<p class="t-err small" style="margin:-16px -16px 0;padding:8px 16px;border-bottom:var(--hairline)">photoRx did not come back. Check its log.</p><p>Settings</p>', 'form'), 'Red words in a strip at the top', 'Settings. Out of sight if you have scrolled down.'],
    [scr('<p class="t-err">That folder cannot be read.</p>', 'form'), 'Red words, full size', 'The folder picker.'],
    [scr('<p class="t-note">The card could not be read. <button class="link">Try again</button></p>'), 'Plain words with a link', 'A memory card.'],
    [scr('<p class="dim" style="font-size:.85rem">That spot is too gray to have a hue. Pick a color, or use Neutrals EQ.</p>', 'form'), 'Gray words under a tool', 'The color pickers and the Raw toolbox.']],
    all: ['Each folder needs a date or a name.', 'Two folders have the same name.', 'FILE: reason. It is still on the card.', '3 files could not be copied', 'Too many columns or rows for the page and margin.', 'A margin of 0 to 2 in.', 'Not saved: reason (captions and notes)', 'Could not load the keywords: reason', 'AVIF cannot carry this photo\'s color profile, so colors may shift. (red, but only a warning)', 'photoRx did not come back. Check its log; the change applies at the next start.', 'Give it a name first.', 'That is one of photoRx\'s own. Pick another name.', 'This browser can\'t show it here: too large, or a format it does not draw.', 'This file is no longer on the server. Export it again.', 'Unknown effect NAME.', 'The desktop app could not start (its own page)', 'The sign-in page, when the token is wrong: it says nothing about that today'],
    opts: [
      { id: 'A', rec: 1, title: 'A red line with an icon, by the key', words: 'Always just above the key you pressed, or right under the field to fix. One size. The icon means it doesn\'t rest on color alone. Try again is a key when there is a point.', html: scr(`<div class="row"><span>Copy to</span><span class="muted">uploads/2026</span></div><p class="n-bad">${icon('triangle-alert')}Not enough room: 4.2 GB more is needed.</p><div class="end">${btn('Cancel')}${btn('Import', 'primary')}</div>`, 'form') },
      { id: 'B', title: 'A red box, by the key', words: 'Harder to miss, better for long reasons and lists of files. Louder for small things such as a missing name.', html: scr(`<div class="row"><span>Copy to</span><span class="muted">uploads/2026</span></div><div class="n-box">${icon('triangle-alert')}<span>Not enough room: 4.2 GB more is needed.</span></div><div class="end">${btn('Cancel')}${btn('Import', 'primary')}</div>`, 'form') }] },
  { title: '6. Nothing to show', p: 'Not an error. A place is empty, and says so.', t: [
    [scr('<p class="t-note soft">No photos here match this filter. <button class="link">Search all photos</button></p>'), 'A line at the top left', 'The grid.'],
    [scr('<p class="t-note">No photos on this card.</p>'), 'The same, darker', 'A memory card.'],
    [scr('<p class="dim small">No folders inside this one.</p>', 'form'), 'Small gray words', 'Lists and panels.']],
    all: ['No photos found.', 'No photos in this folder.', 'No loose photos in this folder.', 'Nothing new: every photo here is in the library. To import some again, choose All.', 'The library is read-only on this computer, so nothing can be imported.', 'Choose a photo to see its details.', 'No camera data in this file.', 'Could not load the details.'],
    opts: [
      { id: 'A', rec: 1, title: 'In the middle, with an icon and a key', words: 'For a whole empty screen. Lists and panels keep one line of small gray words.', html: scr(`<div class="n-empty">${icon('image')}<span>No photos here match this filter.</span>${btn('Search all photos')}</div>`, 'mid') },
      { id: 'B', title: 'A line at the top, as now', words: 'All made one size and one gray. Least change, easy to overlook on a large screen.', html: scr('<p class="t-note soft">No photos here match this filter. <button class="link">Search all photos</button></p>') }] },
];
const store = (k, v) => { try { return v === undefined ? JSON.parse(localStorage.getItem('photorx-msg-' + k) ?? '{}') : localStorage.setItem('photorx-msg-' + k, JSON.stringify(v)); } catch { return {}; } };
const picks = store('picks'), notes = store('notes');
$('#qs').innerHTML = QS.map((q, i) => `<section class="q"><h2>${q.title}</h2><p>${q.p}</p><h4>Today: ${q.t.length} looks</h4><div class="grid today">${q.t.map(([h, n, w]) => `<figure>${h}<figcaption><b>${n}.</b> ${w}</figcaption></figure>`).join('')}</div><details><summary>What else is said this way</summary><ul>${q.all.map((x) => `<li>${x}</li>`).join('')}</ul></details><h4>Choose one</h4><div class="opts">${q.opts.map((o) => `<div class="opt ${o.rec ? 'rec' : ''}" data-q="${i}" data-o="${o.id}"><h3>${o.id}. ${o.title}${o.rec ? '<span class="tag">Recommended</span>' : ''}</h3><p>${o.words}</p>${o.html}<button class="button pick">Pick ${o.id}</button></div>`).join('')}</div><textarea class="note" rows="2" data-q="${i}" aria-label="Notes on ${q.title}" placeholder="Notes"></textarea></section>`).join('');
const show = () => { $$('.pick').forEach((b) => { const { q, o } = b.closest('.opt').dataset, on = picks[q] === o; b.setAttribute('aria-pressed', on); b.textContent = on ? 'Picked' : `Pick ${o}`; }); $('#count').textContent = `${QS.filter((_, i) => picks[i]).length} of ${QS.length} picked`; };
const press = (v) => $$('#theme button').forEach((b) => { b.classList.toggle('on', b.dataset.v === v); b.setAttribute('aria-pressed', b.dataset.v === v); });
$$('.note').forEach((n) => { n.value = notes[n.dataset.q] ?? ''; n.oninput = () => { notes[n.dataset.q] = n.value; store('notes', notes); }; });
$('#qs').addEventListener('click', (e) => { const b = e.target.closest('.pick'); if (!b) return; const { q, o } = b.closest('.opt').dataset; picks[q] = picks[q] === o ? undefined : o; store('picks', picks); show(); });
$('#theme').onclick = (e) => { const v = e.target.dataset.v; if (!v) return; document.documentElement.dataset.theme = v; press(v); try { localStorage.setItem('photorx-lay-theme', v); } catch {} };
$('#copy').onclick = async () => {
  const t = 'Messages:\n' + QS.map((q, i) => `${i + 1}: ${picks[i] ?? 'no pick'}${notes[i]?.trim() ? ' - ' + notes[i].trim() : ''}`).join('\n');
  // Plain HTTP on the LAN has no clipboard API: the old way then.
  let ok = false; try { await navigator.clipboard.writeText(t); ok = true; } catch { const a = Object.assign(document.createElement('textarea'), { value: t }); document.body.append(a); a.select(); ok = document.execCommand('copy'); a.remove(); }
  $('#copy').textContent = ok ? 'Copied' : 'Copy failed'; setTimeout(() => ($('#copy').textContent = 'Copy my picks'), 1800);
};
document.addEventListener('touchstart', () => {}, { passive: true });
press(document.documentElement.dataset.theme); show();
