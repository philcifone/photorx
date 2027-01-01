// The questions, and the page around the mockups (mock.js).
const HOW = { next: 'arrow-right', tab: 'split', head: 'both', away: 'film', dash: 'eight', scope: true, home: 'filter', folderExport: null };
const three = ['DSCF8150', 'DSCF8112', 'DSCF8171'];
const picked = { on: true, strip: three };
const culling = { ...picked, screen: 'view', list: three, at: 1, fromStrip: true };
const QS = [
  { title: 'Play it through', p: 'My picks in one. <b>Press and hold</b> a photo (or Ctrl+click), tap a few more, change folders. The <b>arrow</b> at the end of the strip takes you to them one by one. The <b>green tab</b> goes to Edit; its small arrow has Layout. The X puts the strip away.', opts: [
    { id: 'OK', rec: 1, title: 'The whole thing', words: 'The drawer of tools, the wrench key and the check on the photos are gone.' }] },
  { title: '1. From the strip to the photos one by one', p: 'This key sits where the wrench was, without the glow. It is gray until there is a photo on the strip.', short: 1, opts: [
    { id: 'A', rec: 1, title: 'An arrow', words: 'It says "next" and nothing more, which is all it does.', state: picked },
    { id: 'B', title: 'A flag', words: 'Names what you go there to do. But everywhere else a flag marks a photo as a pick, so it looks as if it would flag them all.', how: { next: 'flag' }, state: picked },
    { id: 'C', title: 'An eye', words: 'Clear enough, but it says "look", and you go there to decide.', how: { next: 'eye' }, state: picked }] },
  { title: '2. The green tab', p: 'It leads to where you make something: Edit and Layout. A collection could be a third line one day.', short: 1, opts: [
    { id: 'A', rec: 1, title: 'Like the photoRx tab', words: 'The icon goes to Edit, the small arrow opens the drawer. The photoRx tab already works this way, and Edit stays one tap.', state: { ...picked, drawer: 'right' } },
    { id: 'B', title: 'The whole tab opens it', words: 'One large target and nothing to learn. But Edit, the one you use most, takes two taps every time.', how: { tab: 'whole' }, state: { ...picked, drawer: 'right' } }] },
  { title: '3. Leaving, and selecting all or none', p: 'You are right about the check: it promises to confirm something, and there is nothing to confirm. An X only leaves. None empties the whole strip, including photos from other folders, so Clear is not needed.', short: 1, opts: [
    { id: 'A', rec: 1, title: 'X, None and All', words: 'Both are always there. All adds the photos shown here, None takes everything off.', state: picked },
    { id: 'B', title: 'X, and one key that changes', words: 'Quieter. But to deselect three photos you must first select all of them.', how: { head: 'flip' }, state: picked },
    { id: 'C', title: 'The word Done', words: 'Today\'s header without the check. Plain, though it still sounds a little like saving.', how: { head: 'done' }, state: picked }] },
  { title: '4. After the X', p: 'The film key is no longer a way in. The question is whether X keeps what you gathered.', short: 1, opts: [
    { id: 'A', rec: 1, title: 'The strip waits in the top bar', words: 'The wider key you described, with the number inside. It is there only while the strip is put away with something on it, and it brings it back. A slip on the X loses nothing.', state: { strip: three } },
    { id: 'B', title: 'X empties it', words: 'Nothing in the top bar, ever, and nothing to remember. But a slip on the X loses what you gathered. Hold a photo, then press X to see.', how: { away: 'empty' }, state: picked }] },
  { title: '5. The dash', p: 'Export and Keywords join the culling keys here. One thing would be lost with the drawer: rating or exporting several photos at once. The <b>This photo / All</b> switch keeps that. It shows only for photos from the strip.', opts: [
    { id: 'A', rec: 1, title: 'Two rows of eight, and the switch', words: 'As tall as today, plus the switch. Export and Keywords are icons.', state: culling },
    { id: 'B', title: 'A third row, with words', words: 'Easier to read, but about 50 px less photo on a phone, for every photo.', how: { dash: 'words' }, state: culling },
    { id: 'C', title: 'No switch', words: 'The simplest. Everything works on the photo in view, so ten photos for export are ten exports.', how: { scope: false }, state: culling }] },
  { title: '6. Where your layouts are', p: 'All your layouts, and New layout. This is apart from the label on a photo, which stays.', short: 1, opts: [
    { id: 'A', rec: 1, title: 'A key beside the aperture', words: 'It shows only layouts, in the grid itself, with New layout first. Light the aperture too and you see both: all you have made. It replaces the separate layouts window. In a folder you see that folder\'s layouts; in All photos, all of them.', state: { made: { edited: false, layouts: true } } },
    { id: 'B', title: 'In the photoRx tab', words: 'Easy to find from any screen, on phone and desktop alike. It opens the window there is now, and does not mix with the filters.', how: { home: 'menu' }, state: { drawer: 'left' } },
    { id: 'C', title: 'In the green tab', words: 'Next to Layout, so everything about layouts is in one place. But the tab must then work with nothing selected, and "Layout" and "Your layouts" are easy to mix up.', how: { home: 'tab' }, state: { drawer: 'right' } }] },
  { title: '7. Exporting a whole folder', p: 'Today\'s export key at the end of the sort row exports every photo shown.', short: 1, opts: [
    { id: 'A', rec: 1, title: 'Take it out', words: 'All, the arrow, then Export with the switch on All does the same. A few taps more, for something rare.' },
    { id: 'B', title: 'Keep it, with a folder on it', words: 'One tap, and the icon says what it takes. One more key in a full row.', how: { folderExport: 'folder-output' } }] },
];

const store = (k, v) => { try { return v === undefined ? JSON.parse(localStorage.getItem('photorx-flow-' + k) ?? '{}') : localStorage.setItem('photorx-strip-' + k, JSON.stringify(v)); } catch { return {}; } };
const picks = store('picks'), notes = store('notes'), mounted = [];
let device = matchMedia('(min-width:900px)').matches ? 'desk' : 'phone';


$('#qs').innerHTML = QS.map((q, i) => `<section class="q"><h2>${q.title}</h2><p>${q.p}</p><div class="opts">${q.opts.map((o) => `<div class="opt ${o.rec ? 'rec' : ''}" data-q="${i}" data-o="${o.id}"><h3>${o.id === 'OK' ? '' : o.id + '. '}${o.title}${o.rec ? '<span class="tag">Recommended</span>' : ''}</h3><p>${o.words}</p><div class="fit"><button class="exit">Back to the options</button><div class="dev ${q.short ? 'short' : ''} "></div></div><div class="under">${i ? `<button class="button pick">Pick ${o.id}</button>` : ''}<button class="button fulls">${icon('maximize-2')}Full screen</button><button class="button again">Start over</button></div></div>`).join('')}</div><textarea class="note" rows="2" data-q="${i}" aria-label="Notes on ${q.title}" placeholder="Notes"></textarea></section>`).join('');

/** An option's settings, and where its mockup starts. */
const begin = (o) => ({ how: { ...HOW, ...(o.how ?? {}) }, state: o.state ?? {} });
const shape2 = (m, full) => { const d = full ? (innerWidth < 760 ? 'phone' : 'desk') : device; m.dev.classList.toggle('phone', d === 'phone'); m.dev.classList.toggle('desk', d === 'desk'); m.render(); };
$$('.opt').forEach((el) => {
  const o = QS[el.dataset.q].opts.find((x) => x.id === el.dataset.o), fitEl = $('.fit', el); if (!fitEl) return;
  $('.dev', el).classList.add(device);
  const m = mock(fitEl, begin(o)); m.render(); mounted.push(m);
  const full = (on) => { fitEl.classList.toggle('full', on); document.documentElement.classList.toggle('held', on); shape2(m, on); if (!on) el.scrollIntoView({ block: 'nearest' }); };
  $('.fulls', el).onclick = () => full(true); $('.exit', el).onclick = () => full(false); $('.again', el).onclick = m.reset;
});
const showPicks = () => {
  $$('.pick').forEach((b) => { const { q, o } = b.closest('.opt').dataset, on = picks[q] === o; b.setAttribute('aria-pressed', on); b.textContent = on ? 'Picked' : `Pick ${o}`; });
  $('#count').textContent = `${QS.slice(1).filter((_, i) => picks[i + 1]).length} of ${QS.length - 1} picked`;
};
const press = (el, v) => $$('button', el).forEach((b) => { const on = b.dataset.v === v; b.classList.toggle('on', on); b.setAttribute('aria-pressed', on); });
document.documentElement.dataset.device = device;
$$('.note').forEach((n) => { n.value = notes[n.dataset.q] ?? ''; n.oninput = () => { notes[n.dataset.q] = n.value; store('notes', notes); }; });
$('#qs').addEventListener('click', (e) => { const b = e.target.closest('.pick'); if (!b) return; const { q, o } = b.closest('.opt').dataset; picks[q] = picks[q] === o ? undefined : o; store('picks', picks); showPicks(); });
$('#device').onclick = (e) => { const v = e.target.dataset.v; if (!v) return; device = v; document.documentElement.dataset.device = v; press($('#device'), v); mounted.forEach((m) => shape2(m)); };
$('#theme').onclick = (e) => { const v = e.target.dataset.v; if (!v) return; document.documentElement.dataset.theme = v; press($('#theme'), v); try { localStorage.setItem('photorx-lay-theme', v); } catch {} };
$('#copy').onclick = async () => {
  const t = 'Gather, cull, make:\n' + QS.map((q, i) => (i || notes[0]?.trim() ? `${i || 'All'}: ${i ? (picks[i] ?? 'no pick') : ''}${notes[i]?.trim() ? ' - ' + notes[i].trim() : ''}` : '')).filter(Boolean).join('\n');
  // Plain HTTP on the LAN has no clipboard API: the old way then.
  let ok = false; try { await navigator.clipboard.writeText(t); ok = true; } catch { const a = Object.assign(document.createElement('textarea'), { value: t }); document.body.append(a); a.select(); ok = document.execCommand('copy'); a.remove(); }
  $('#copy').textContent = ok ? 'Copied' : 'Copy failed'; setTimeout(() => ($('#copy').textContent = 'Copy my picks'), 1800);
};
addEventListener('resize', () => mounted.forEach((m) => { m.render(); }));
document.addEventListener('touchstart', () => {}, { passive: true }); // iOS shows :active only so
document.fonts?.ready.then(() => mounted.forEach((m) => m.render()));
press($('#device'), device); press($('#theme'), document.documentElement.dataset.theme); showPicks();
