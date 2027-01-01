// The questions, and the page around the mockups (mock.js).
const base0 = { strip: 'drawer', icon: 'filmstrip', mark: 'label', tag: 'sel', count: 'page' };
const QS = [
  { title: 'Play it through', p: 'My picks in one. <b>Several photos:</b> press the strip key in the top bar, tap photos in two folders, press the wrench, then Layout. <b>One photo:</b> tap it, then press the last key under Canvas. In the grid, tap the label on the first photo to unfold its layouts; with the strip out, you can put a layout in the strip too.', opts: [
    { id: 'OK', rec: 1, title: 'The whole thing', words: 'Taps select, the strip holds them, and each tool takes them from there.', set: {} }] },
  { title: '1. The strip and its tools', p: 'The strip replaces select mode. Change folders and it keeps what you picked. Clear empties it; the strip key only puts it away.', short: 1, opts: [
    { id: 'A', rec: 1, title: 'A drawer of tools', words: 'Your idea. One key opens the tools over the strip. It takes the least room while you pick, and has space for collections later. One more tap to reach a tool.', set: { on: true, strip: ['DSCF8150', 'DSCF8171'] , tools: true } },
    { id: 'B', title: 'Tools always out', words: 'Everything is one tap away. On a phone it covers about a quarter of the screen the whole time, and a sixth tool would not fit.', set: { on: true, stripKind: 'keys', strip: ['DSCF8150', 'DSCF8171'] } },
    { id: 'C', title: 'Tools out, photos tucked away', words: 'Closest to today\'s bar. A count shows how many you have, and opens the strip. But you can\'t see what you picked without opening it.', set: { on: true, stripKind: 'count', strip: ['DSCF8150', 'DSCF8171'] } }] },
  { title: '2. The strip key\'s icon', p: 'In the top bar, where the Layouts key is now. Shown large, then as a key that is off and on. Lucide only has film standing up.', icons: 1, opts: [
    { id: 'A', rec: 1, title: 'A film strip, drawn for us', words: 'Three frames, lying down. It says what it is, though it is a little dense at key size.', icon: 'filmstrip' },
    { id: 'B', title: 'Lucide\'s film, on its side', words: 'Matches the other icons exactly, but has two frames and reads as a movie.', icon: 'film-side' },
    { id: 'C', title: 'Lucide\'s gallery', words: 'Photos passing by. Simple, and less clearly a strip.', icon: 'gallery-horizontal-end' }] },
  { title: '3. Layouts in the grid', p: 'The photo always shows as itself. Unfold it to see its layouts. A layout with three photos is under each of the three.', short: 1, opts: [
    { id: 'A', rec: 1, title: 'On the label that is there', words: 'The RAF+JPG label gains the layout icon, with a count from two up. One tap unfolds everything. Nothing new to learn.', set: { open: ['DSCF8150'] } },
    { id: 'B', title: 'A badge of its own', words: 'Beside the edited badge, below the photo. It unfolds only the layouts. But those badges have never been something you tap.', set: { mark: 'badge', open: ['DSCF8150/l'] } }] },
  { title: '4. The key on the edit page', p: 'It is lit when the photo has layouts, and then shows them with New. Otherwise it goes straight to the sizes, with <b>Fit the photo</b> first.', opts: [
    { id: 'A', rec: 1, title: 'Four keys, still 50/50', words: 'Your idea. On your phone each key is about 39 px wide instead of 53, and still as tall. It looks right to me.', set: { screen: 'edit' } },
    { id: 'B', title: 'Four keys, wider', words: 'Raw toolbox gives up some room: 40/60. Easier to hit, but a long raw summary is cut off sooner.', set: { screen: 'edit', narrow: 1 } },
    { id: 'C', title: 'In the top bar', words: 'The same place as in the grid, and Canvas stays as it is. But it is away from the tools it belongs with.', set: { screen: 'edit', keys: 'bar' } }] },
  { title: '5. How much a photo was scaled', p: '100% means one pixel of the photo to each printed dot. Tap a photo and pull its corner. Past 100% the number turns yellow, and the list says what DPI it really prints at.', opts: [
    { id: 'A', rec: 1, title: 'On the photo you tap', words: 'It follows your finger as you pull. The list has every photo\'s number, so the page stays clean.', set: { screen: 'page', lay: 'L2', selFirst: 1 } },
    { id: 'B', title: 'On every photo, always', words: 'Nothing is hidden, but the numbers sit on your layout while you judge it.', set: { screen: 'page', lay: 'L2', tag: 'all' } },
    { id: 'C', title: 'In the list only', words: 'The cleanest page. On a phone you may have to scroll to see it change.', set: { screen: 'page', lay: 'L2', tag: 'row', selFirst: 1 } }] },
  { title: '6. The same photo more than once', p: 'The first photo is on this page three times. Tap it in the strip: each tap goes to the next copy, on the page and in the list.', opts: [
    { id: 'A', rec: 1, title: 'On the page', words: 'Your lean. The tag says 2 of 3 beside the percentage, and so does the list. In the strip a check marks what is on the page.', set: { screen: 'page', lay: 'L2', dupes: 1, selFirst: 1 } },
    { id: 'B', title: 'A number in the strip', words: 'Shows how many without tapping anything. It doesn\'t say which copy you have in hand; the list does.', set: { screen: 'page', lay: 'L2', dupes: 1, selFirst: 1, count: 'strip' } }] },
];

const store = (k, v) => { try { return v === undefined ? JSON.parse(localStorage.getItem('photorx-strip-' + k) ?? '{}') : localStorage.setItem('photorx-strip-' + k, JSON.stringify(v)); } catch { return {}; } };
const picks = store('picks'), notes = store('notes'), mounted = [];
let device = matchMedia('(min-width:900px)').matches ? 'desk' : 'phone';

const iconRow = (n) => `<div class="icq">${icon(n)}<button class="raised glow" aria-label="Off">${icon(n)}</button><button class="raised glow lit" aria-label="On">${icon(n)}</button></div>`;
$('#qs').innerHTML = QS.map((q, i) => `<section class="q"><h2>${q.title}</h2><p>${q.p}</p><div class="opts">${q.opts.map((o) => `<div class="opt ${o.rec ? 'rec' : ''}" data-q="${i}" data-o="${o.id}"><h3>${o.id === 'OK' ? '' : o.id + '. '}${o.title}${o.rec ? '<span class="tag">Recommended</span>' : ''}</h3><p>${o.words}</p>${q.icons ? iconRow(o.icon) : `<div class="fit"><button class="exit">Back to the options</button><div class="dev ${q.short ? 'short' : ''} ${o.set.narrow ? 'narrow' : ''}"></div></div>`}<div class="under">${i ? `<button class="button pick">Pick ${o.id}</button>` : ''}${q.icons ? '' : `<button class="button fulls">${icon('maximize-2')}Full screen</button><button class="button again">Start over</button>`}</div></div>`).join('')}</div><textarea class="note" rows="2" data-q="${i}" aria-label="Notes on ${q.title}" placeholder="Notes"></textarea></section>`).join('');

/** An option's settings, and where its mockup starts. */
function begin(o) {
  const { stripKind, strip, open, selFirst, dupes, ...rest } = o.set, layouts = firstLayouts();
  if (dupes) { const l = layouts[1], a = l.items[0]; l.items = [{ ...a, x: 0.5, y: 0.5, w: 4.5, h: 3 }, { ...a, id: ++ids, x: 3, y: 3.8, w: 4.5, h: 3 }, { ...a, id: ++ids, x: 0.5, y: 7.1, w: 3.3, h: 2.2 }, { ...l.items[2], x: 4.2, y: 7.1, w: 3.3, h: 2.2 }]; }
  return { how: { ...base0, ...rest, strip: stripKind ?? base0.strip }, state: { ...rest, layouts, ...(strip ? { strip } : {}), ...(open ? { open: new Set(open) } : {}), ...(selFirst ? { sel: layouts[1].items[0].id } : {}) } };
}
const shape2 = (m, full) => { const d = full ? (innerWidth < 760 ? 'phone' : 'desk') : device; m.dev.classList.toggle('phone', d === 'phone'); m.dev.classList.toggle('desk', d === 'desk'); m.S.box = null; m.render(); };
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
  const t = 'The strip and Layout:\n' + QS.map((q, i) => (i || notes[0]?.trim() ? `${i || 'All'}: ${i ? (picks[i] ?? 'no pick') : ''}${notes[i]?.trim() ? ' - ' + notes[i].trim() : ''}` : '')).filter(Boolean).join('\n');
  // Plain HTTP on the LAN has no clipboard API: the old way then.
  let ok = false; try { await navigator.clipboard.writeText(t); ok = true; } catch { const a = Object.assign(document.createElement('textarea'), { value: t }); document.body.append(a); a.select(); ok = document.execCommand('copy'); a.remove(); }
  $('#copy').textContent = ok ? 'Copied' : 'Copy failed'; setTimeout(() => ($('#copy').textContent = 'Copy my picks'), 1800);
};
addEventListener('resize', () => mounted.forEach((m) => { m.S.box = null; m.render(); }));
document.addEventListener('touchstart', () => {}, { passive: true }); // iOS shows :active only so
document.fonts?.ready.then(() => mounted.forEach((m) => m.render()));
press($('#device'), device); press($('#theme'), document.documentElement.dataset.theme); showPicks();
