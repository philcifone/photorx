// The questions, and the page around the mockups (mock.js).
const base = { pick: 'tray', size: 'tiles', work: 'keys', arrange: 'key', find: 'both' };
const five = ['DSCF8212', 'DSCF8129', '_MG_9476', 'DSCF8171', '_MG_9480'];
const QS = [
  { title: 'Play it through', p: 'Your picks and notes, in one. Press the <b>Layouts</b> key at the left of the folders, then New. Pick photos from two folders, press the lit key, choose a size, and try Arrange, Crop, Text and Background. Anything with a color now has the same tool: Color or Gradient, with Direction, Length and Middle. From the page, + goes back for more photos.', opts: [
    { id: 'OK', rec: 1, title: 'The whole thing', words: 'Your tray, your strip, your blank page.', set: {} }] },
  { title: '1. Picking photos', p: 'You press Layouts, and taps now collect photos. Change folders and see what happens to the ones you have.', short: 1, opts: [
    { id: 'A', rec: 1, title: 'A tray along the bottom', words: 'Your idea. Always in sight, and photos fly into it. It takes about 80 px of the grid while you pick.', set: { picking: 1, tray: ['DSCF8129'] } },
    { id: 'B', title: 'A small tab that opens', words: 'The most room for photos. You see how many you have, but not which, until you open it.', set: { pick: 'tab', picking: 1, tray: ['DSCF8129', 'DSCF8171'] } },
    { id: 'C', title: 'Select mode, as it is today', words: 'A Layout key on the bar you know, and nothing new to build. But another folder starts the selection again, which is what you wanted to avoid.', set: { pick: 'select', tray: ['DSCF8129'] } }] },
  { title: '2. The page\'s size', p: 'After the tray\'s key, before the page.', short: 1, opts: [
    { id: 'A', rec: 1, title: 'Sheets of paper, to scale', words: 'You see how large each is beside the others. One tap and you are on the page.', set: { start: 'size', tray: five } },
    { id: 'B', title: 'Fields, as in Photoshop', words: 'Exact, and slower. In A the same fields are behind Custom.', set: { start: 'size', size: 'fields', tray: five } },
    { id: 'C', title: 'Don\'t ask', words: 'Straight to a page of the last size used, changed with the Page key. Fastest; the wrong size is easy to miss until you export.', set: { size: 'skip', picking: 1, tray: five.slice(0, 3) } }] },
  { title: '3. The page itself', p: 'The birth announcement. Tap the photo, the words or the border: move, resize by the corner, turn by the round handle. Try Edit, Crop, and Page for bleed. <b>Background</b>, words, shapes and borders all take the one color tool, gradient included.', opts: [
    { id: 'A', rec: 1, title: 'Keys that follow what you tap', words: 'One row of keys, for the page or for the thing you tapped. The strip stays. What lies over what is changed with To front only.', set: { start: 'page', card: 'birth', tray: ['DSCF8150', '_MG_9956'] } },
    { id: 'B', title: 'The Canvas list', words: 'The list you know from the Canvas tab: a light to hide a thing, a grip to reorder. The clearest with many things; the page is much smaller on a phone.', set: { start: 'page', card: 'birth', work: 'list', tray: ['DSCF8150', '_MG_9956'] } },
    { id: 'C', title: 'All page, a green + tab', words: 'Your first sketch. The largest page. Everything is one press further away, and the strip covers the page when it is open.', set: { start: 'page', card: 'birth', work: 'tab', tray: ['DSCF8150', '_MG_9956'] } }] },
  { title: '4. Lining photos up', p: 'Dragging always snaps to the page\'s middle, its margin and the other photos. This is about help beyond that. Make a mess of the five photos first, then press Arrange.', opts: [
    { id: 'A', rec: 1, title: 'Arrange, and again for another', words: 'One key tidies the photos into rows with even gaps. Each press gives the next way. Words stay where they are.', set: { start: 'page', card: 'five' } },
    { id: 'B', title: 'Choose from small diagrams', words: 'The same arrangements, shown first. One more press, no surprises.', set: { start: 'page', card: 'five', arrange: 'tiles' } },
    { id: 'C', title: 'By hand only', words: 'Snapping and nothing else. The least to build; five even photos take a while.', set: { start: 'page', card: 'five', arrange: '' } }] },
  { title: '5. Finding a layout again', p: 'It saves by itself, like an edit.', short: 1, opts: [
    { id: 'A', rec: 1, title: 'Both: the key, and a folder', words: 'The Layouts key has every layout, to edit. The layouts folder, last in the row, has the exported ones as ordinary photos, to star and mark; Edit layout opens one.', set: { } },
    { id: 'B', title: 'Only with the folders', words: 'Easy to find while browsing. But it looks like a folder on your disk, and it isn\'t one.', set: { find: 'folder' } }] },
  { title: '6. A photo changed in the library', p: 'You edited two of these photos after laying them out.', short: 1, opts: [
    { id: 'A', rec: 1, title: 'A mark, and a line that waits', words: 'Update all from the line, or tap one photo and press its Update key. Ignore it and nothing changes.', set: { start: 'page', card: 'five', changed: ['DSCF8212', 'DSCF8171'] } },
    { id: 'B', title: 'Ask when it opens', words: 'Can\'t be missed. It asks every time, and all or nothing.', set: { start: 'page', card: 'five', changed: ['DSCF8212', 'DSCF8171'], upd: 'ask' } }] },
];

const store = (k, v) => { try { return v === undefined ? JSON.parse(localStorage.getItem('photorx-lay-' + k) ?? '{}') : localStorage.setItem('photorx-lay-' + k, JSON.stringify(v)); } catch { return {}; } };
const picks = store('picks'), notes = store('notes'), mounted = [];
let device = matchMedia('(min-width:900px)').matches ? 'desk' : 'phone';

$('#qs').innerHTML = QS.map((q, i) => `<section class="q"><h2>${q.title}</h2><p>${q.p}</p><div class="opts">${q.opts.map((o) => `<div class="opt ${o.rec ? 'rec' : ''}" data-q="${i}" data-o="${o.id}"><h3>${o.id === 'OK' ? '' : o.id + '. '}${o.title}${o.rec ? '<span class="tag">Recommended</span>' : ''}</h3><p>${o.words}</p><div class="fit"><button class="exit">Back to the options</button><div class="dev ${q.short ? 'short' : ''}"></div></div><div class="under">${i ? `<button class="button pick">Pick ${o.id}</button>` : ''}<button class="button fulls">${icon('maximize-2')}Full screen</button><button class="button again">Start over</button></div></div>`).join('')}</div><textarea class="note" rows="2" data-q="${i}" aria-label="Notes on ${q.title}" placeholder="Notes"></textarea></section>`).join('');

const shape2 = (m, full) => { const d = full ? (innerWidth < 760 ? 'phone' : 'desk') : device; m.dev.classList.toggle('phone', d === 'phone'); m.dev.classList.toggle('desk', d === 'desk'); m.render(); };
$$('.opt').forEach((el) => {
  const o = QS[el.dataset.q].opts.find((x) => x.id === el.dataset.o), fitEl = $('.fit', el);
  $('.dev', el).classList.add(device);
  const m = mock(fitEl, { ...base, ...o.set }); m.render(); mounted.push(m);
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
  const t = 'Layouts:\n' + QS.map((q, i) => (i || notes[0]?.trim() ? `${i || 'All'}: ${i ? (picks[i] ?? 'no pick') : ''}${notes[i]?.trim() ? ' - ' + notes[i].trim() : ''}` : '')).filter(Boolean).join('\n');
  // Plain HTTP on the LAN has no clipboard API: the old way then.
  let ok = false; try { await navigator.clipboard.writeText(t); ok = true; } catch { const a = Object.assign(document.createElement('textarea'), { value: t }); document.body.append(a); a.select(); ok = document.execCommand('copy'); a.remove(); }
  $('#copy').textContent = ok ? 'Copied' : 'Copy failed'; setTimeout(() => ($('#copy').textContent = 'Copy my picks'), 1800);
};
addEventListener('resize', () => mounted.forEach((m) => m.render()));
document.addEventListener('touchstart', () => {}, { passive: true }); // iOS shows :active only so
document.fonts?.ready.then(() => mounted.forEach((m) => m.render()));
press($('#device'), device); press($('#theme'), document.documentElement.dataset.theme); showPicks();
