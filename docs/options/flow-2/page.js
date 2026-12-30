// The questions, and the page around the mockups (mock.js).
const HOW = { next: 'arrow-right', tab: 'split', head: 'both', away: 'film', dash: 'eight', home: 'filter', folderExport: null, marking: 'hold', badge: null, glow: 'tab', bin: 'end', anim: 'lift', its: 'page' };
const five = ['DSCF8150', 'DSCF8112', 'DSCF8171', 'DSCF8212', '_MG_9956'], seven = [...five, '_MG_9877', '_MG_9476'];
const picked = { on: true, strip: five };
const culling = { ...picked, screen: 'view', list: five, at: 1, fromStrip: true };
const editing = { screen: 'edit', list: ['DSCF8150'], at: 0 };
const QS = [
  { title: 'Play it through', p: 'Your picks, with the new ideas in. <b>Hold</b> a photo (or Ctrl+click), tap a few, change folders, press the <b>arrow</b>. In the next screen, hold a photo in the strip to mark several, give them stars, then go through them.', opts: [
    { id: 'OK', rec: 1, title: 'The whole thing', words: 'None now takes off only what you see here. Selected photos wear their label\'s color again, light gray without one.' }] },
  { title: '1. Marking several at once', p: 'The strip stays in view, and the film key in the top bar hides it. The green outline is what the dash works on. The key at the end marks all; with several marked, it says how many and goes back to one.', opts: [
    { id: 'A', rec: 1, title: 'Tap shows, hold marks', words: 'The same as in the grid. A tap shows that photo. Hold one, then tap others to add them. Swiping then goes through the marked ones only.', state: culling },
    { id: 'B', title: 'Every tap marks', words: 'No hold to know about. But you can no longer tap a photo to just look at it; you swipe to it.', how: { marking: 'tap' }, state: culling }] },
  { title: '2. How a marked photo looks', p: 'Three of the five are marked here.', short: 1, opts: [
    { id: 'A', rec: 1, title: 'The outline, the rest dimmed', words: 'As you said about the check in the grid: the outline already tells you.', state: { ...culling, many: five.slice(0, 3) } },
    { id: 'B', title: 'With a flag', words: 'Your idea. In the grid a flag on a photo means it is a pick, so these look picked before you have done anything.', how: { badge: 'flag' }, state: { ...culling, many: five.slice(0, 3) } },
    { id: 'C', title: 'With a check', words: 'Clearer than a flag, and the check you just took out of the grid.', how: { badge: 'check' }, state: { ...culling, many: five.slice(0, 3) } }] },
  { title: '3. The green X, and an empty strip', p: 'The add tab\'s shape, small, on the strip\'s top left. It gives a little under your finger. With nothing selected you stay in select mode: you often empty the strip to start again.', short: 1, opts: [
    { id: 'A', rec: 1, title: 'Both X\'s glow when it is empty', words: 'Three slow pulses, then a steady glow. Tap a photo and it stops.', state: { on: true } },
    { id: 'B', title: 'The strip says so', words: 'No glow. The words in the empty strip point to the X.', how: { glow: 'hint' }, state: { on: true } },
    { id: 'C', title: 'With photos on it', words: 'Not a choice, just how the tab looks the rest of the time.', state: picked }] },
  { title: '4. Emptying the strip', p: 'None is for the photos shown here. This is for the whole strip, from every folder. It never touches the files.', short: 1, opts: [
    { id: 'A', rec: 1, title: 'A trash can for all, X for one', words: 'It opens into one key that says what it will do; tap anywhere else to back out. One photo is still one tap.', state: { on: true, strip: seven } },
    { id: 'B', title: 'Choose, then trash', words: 'No X\'s, so a cleaner strip. Tap one or more, then the trash can. With none chosen it offers all. One photo takes two taps.', how: { bin: 'pick' }, state: { on: true, strip: seven } }] },
  { title: '5. When a photo leaves the strip', p: 'Tap a photo in the middle of the strip and watch the right side.', short: 1, opts: [
    { id: 'A', rec: 1, title: 'It lifts out, the rest slide in', words: 'The photo goes up and fades. Those on the right follow one after another, so you see where they come from.', state: { on: true, strip: seven } },
    { id: 'B', title: 'scanRx\'s', words: 'What its page strip does: the photo shrinks in place and the gap closes, quicker and all together.', how: { anim: 'scan' }, state: { on: true, strip: seven } }] },
  { title: '6. The Steps line at work', p: 'The line at the top is as it is now. The Steps line is its opposite: solid, with a gap running through. Both start and stop together.', short: 1, opts: [
    { id: 'A', rec: 1, title: 'The same way', words: 'Both move left to right, in step. One thing is happening, said twice.', how: { busy: 1 }, state: { ...editing, busy: true } },
    { id: 'B', title: 'The other way', words: 'The gap runs right to left. More playful, a little more to look at.', how: { busy: 1, gap: 'back' }, state: { ...editing, busy: true } }] },
  { title: '7. The last of the slide-up card', p: 'One place would still raise it: the Layout key on the edit page, when the photo is on layouts already. Press that key here, the last one under Canvas.', short: 1, opts: [
    { id: 'A', rec: 1, title: 'On the size page', words: 'Its layouts come first, the sizes under them. The card is gone from the app.', state: editing },
    { id: 'B', title: 'Keep the card there', words: 'As today: its layouts slide up, with New layout.', how: { its: 'card' }, state: editing }] },
];

const store = (k, v) => { try { return v === undefined ? JSON.parse(localStorage.getItem('photorx-flow2-' + k) ?? '{}') : localStorage.setItem('photorx-strip-' + k, JSON.stringify(v)); } catch { return {}; } };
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
  const t = 'The strip, second look:\n' + QS.map((q, i) => (i || notes[0]?.trim() ? `${i || 'All'}: ${i ? (picks[i] ?? 'no pick') : ''}${notes[i]?.trim() ? ' - ' + notes[i].trim() : ''}` : '')).filter(Boolean).join('\n');
  // Plain HTTP on the LAN has no clipboard API: the old way then.
  let ok = false; try { await navigator.clipboard.writeText(t); ok = true; } catch { const a = Object.assign(document.createElement('textarea'), { value: t }); document.body.append(a); a.select(); ok = document.execCommand('copy'); a.remove(); }
  $('#copy').textContent = ok ? 'Copied' : 'Copy failed'; setTimeout(() => ($('#copy').textContent = 'Copy my picks'), 1800);
};
addEventListener('resize', () => mounted.forEach((m) => { m.render(); }));
document.addEventListener('touchstart', () => {}, { passive: true }); // iOS shows :active only so
document.fonts?.ready.then(() => mounted.forEach((m) => m.render()));
press($('#device'), device); press($('#theme'), document.documentElement.dataset.theme); showPicks();
