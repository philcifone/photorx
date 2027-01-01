// The options page: its questions, the working windows in them, and the picks.
// Settings' round and Export's each give KEY, NAME, base, start(), draw(), QS and PICKED.
const $ = (q, el = document) => el.querySelector(q), $$ = (q, el = document) => [...el.querySelectorAll(q)];
function icon(n) { return `<svg class="i" viewBox="0 0 24 24" aria-hidden="true">${ICONS[n]}</svg>`; }
/** The window over the dimmed app: a sheet on a phone, in the middle on a desktop. */
function win(desk, wide, html) { return `<div class="dim-app"><div class="sheet ${desk ? 'mid' : ''} ${desk && wide ? 'wide' : ''}">${html}</div></div>`; }
const store = (k, v) => { try { return v === undefined ? JSON.parse(localStorage.getItem(`photorx-${KEY}-${k}`) ?? '{}') : localStorage.setItem(`photorx-${KEY}-${k}`, JSON.stringify(v)); } catch { return {}; } };
const picks = store('picks'), notes = store('notes'), all = [];
let device = matchMedia('(min-width:900px)').matches ? 'desk' : 'phone';

/** One working window: its state, drawn again at each press, where it was scrolled to. */
function mock(fit, set) {
  const dev = $('.dev', fit), m = { set, s: null, dev };
  const jump = (id, smooth) => { const b = $('.body', dev), c = id && $(`[data-cat="${id}"]`, dev); if (b && c) b.scrollTo({ top: c.offsetTop - 4, behavior: smooth ? 'smooth' : 'instant' }); };
  const light = (id) => $$('.segmented [data-go],.side [data-go]', dev).forEach((b) => { b.classList.toggle(b.closest('.side') ? 'here' : 'on', b.dataset.go === id); });
  m.render = (keep = 1) => {
    const top = keep ? $('.body', dev)?.scrollTop : 0;
    dev.innerHTML = draw({ ...base, ...m.set, ...m.s }, dev.classList.contains('desk') ? 'desk' : 'phone');
    const b = $('.body', dev);
    if (b && top) b.scrollTop = top;
    $$('input[type=range]', dev).forEach((r) => r.style.setProperty('--pct', `${((r.value - r.min) / (r.max - r.min)) * 100}%`));
    const spy = $('[data-spy]', dev);
    if (spy) spy.onscroll = () => {
      if (m.going) return;
      // At the end, the last one, which may be too short to reach the top.
      const end = spy.scrollTop + spy.clientHeight >= spy.scrollHeight - 2;
      const seen = $$('[data-cat]', spy).filter((c) => end || c.offsetTop <= spy.scrollTop + 60).pop();
      if (seen && seen.dataset.cat !== m.s.at) { m.s.at = seen.dataset.cat; light(m.s.at); }
    };
  };
  m.reset = () => { m.s = { ...start(), ...(m.set.at ? { at: m.set.at } : {}), ...(m.set.folded ? { folded: { ...m.set.folded } } : {}), ...(m.set.s ?? {}) }; m.render(0); jump(m.s.at); if (m.set.end) $('.body', dev).scrollTop = 9999; };
  dev.addEventListener('click', (e) => {
    const b = e.target.closest('button,label.row'); if (!b) return;
    const d = b.dataset;
    if (b.matches('label.row')) { if (e.target.closest('select,button')) return; e.preventDefault(); $('[data-flip]', b)?.click(); return; }
    if (d.flip) { m.s[d.flip] = m.s[d.flip] ? 0 : 1; m.render(); }
    else if (d.set) { const [k, v] = d.set.split(':'); m.s[k] = v; m.render(); }
    else if (d.tip) { m.s.tips = { ...m.s.tips, [d.tip]: !m.s.tips[d.tip] }; m.render(); }
    else if (d.open) { m.s.folded = { ...m.s.folded, [d.open]: !m.s.folded[d.open] }; m.render(); }
    else if (d.go !== undefined) {
      m.s.at = d.go || null;
      if (!$('[data-spy]', dev)) return m.render(0);
      light(d.go); m.going = 1; clearTimeout(m.timer); m.timer = setTimeout(() => (m.going = 0), 600); jump(d.go, !matchMedia('(prefers-reduced-motion:reduce)').matches);
    }
  });
  dev.addEventListener('input', (e) => { const r = e.target; if (r.type !== 'range') return; r.style.setProperty('--pct', `${((r.value - r.min) / (r.max - r.min)) * 100}%`); const o = r.parentElement.querySelector('output'); if (o) o.textContent = r.value; });
  dev.addEventListener('change', (e) => { const k = e.target.dataset.pick; if (k) { m.s[k] = e.target.value; m.render(); } });
  return m;
}

$('#qs').innerHTML = QS.map((q, i) => `<section class="q"><h2>${q.title}</h2><p>${q.p}</p><div class="opts">${q.opts.map((o) => `<div class="opt ${o.rec ? 'rec' : ''}" data-q="${i}" data-o="${o.id}">${i ? `<h3>${o.id}. ${o.title}${o.rec ? '<span class="tag">Recommended</span>' : ''}</h3><p>${o.words}</p>` : ''}<div class="fit"><button class="exit">Back to the options</button><div class="dev ${q.short ? 'short' : ''}"></div></div><div class="under">${i ? `<button class="button pick">Pick ${o.id}</button>` : ''}<button class="button fulls">${icon('maximize-2')}Full screen</button><button class="button again">Start over</button></div></div>`).join('')}</div><textarea class="note" rows="2" data-q="${i}" aria-label="Notes on ${q.title}" placeholder="Notes"></textarea></section>`).join('');

/** The frame is drawn at its own size and shrunk to the room there is. */
const size = (m, full) => {
  const d = full ? (innerWidth < 760 ? 'phone' : 'desk') : device;
  m.dev.classList.toggle('phone', d === 'phone'); m.dev.classList.toggle('desk', d === 'desk');
  const fit = m.dev.parentElement, room = fit.clientWidth - 8, k = !full && d === 'desk' ? Math.min(1, room / 1080) : 1;
  m.dev.style.transform = k < 1 ? `scale(${k})` : ''; fit.style.height = k < 1 ? `${m.dev.offsetHeight * k + 8}px` : '';
  m.reset();
};
const together = () => Object.assign({}, ...Object.entries(PICKED).map(([q, by]) => by[picks[q] ?? QS[q].opts.find((o) => o.rec).id]));
$$('.opt').forEach((el) => {
  const q = +el.dataset.q, o = QS[q].opts.find((x) => x.id === el.dataset.o), fit = $('.fit', el), m = mock(fit, q ? { ...o.set } : together());
  all.push(m);
  const full = (on) => { fit.classList.toggle('full', on); document.documentElement.classList.toggle('held', on); size(m, on); if (!on) el.scrollIntoView({ block: 'nearest' }); };
  $('.fulls', el).onclick = () => full(true); $('.exit', el).onclick = () => full(false); $('.again', el).onclick = m.reset;
});
const press = (el, v) => $$('button', el).forEach((b) => { const on = b.dataset.v === v; b.classList.toggle('on', on); b.setAttribute('aria-pressed', on); });
const show = () => {
  $$('.pick').forEach((b) => { const { q, o } = b.closest('.opt').dataset, on = picks[q] === o; b.setAttribute('aria-pressed', on); b.textContent = on ? 'Picked' : `Pick ${o}`; });
  $('#count').textContent = `${QS.slice(1).filter((_, i) => picks[i + 1]).length} of ${QS.length - 1} picked`;
};
const resize = () => { document.documentElement.dataset.device = device; press($('#device'), device); all.forEach((m) => size(m, m.dev.parentElement.classList.contains('full'))); };
$$('.note').forEach((n) => { n.value = notes[n.dataset.q] ?? ''; n.oninput = () => { notes[n.dataset.q] = n.value; store('notes', notes); }; });
$('#qs').addEventListener('click', (e) => { const b = e.target.closest('.pick'); if (!b) return; const { q, o } = b.closest('.opt').dataset; picks[q] = picks[q] === o ? undefined : o; store('picks', picks); all[0].set = together(); all[0].reset(); show(); });
$('#device').onclick = (e) => { const v = e.target.dataset.v; if (!v) return; device = v; resize(); };
$('#theme').onclick = (e) => { const v = e.target.dataset.v; if (!v) return; document.documentElement.dataset.theme = v; press($('#theme'), v); try { localStorage.setItem('photorx-lay-theme', v); } catch {} };
$('#copy').onclick = async () => {
  const t = `${NAME}:\n` + QS.map((q, i) => (i || notes[0]?.trim() ? `${i || 'All'}: ${i ? (picks[i] ?? 'no pick') : ''}${notes[i]?.trim() ? ' - ' + notes[i].trim() : ''}` : '')).filter(Boolean).join('\n');
  // Plain HTTP on the LAN has no clipboard API: the old way then.
  let ok = false; try { await navigator.clipboard.writeText(t); ok = true; } catch { const a = Object.assign(document.createElement('textarea'), { value: t }); document.body.append(a); a.select(); ok = document.execCommand('copy'); a.remove(); }
  $('#copy').textContent = ok ? 'Copied' : 'Copy failed'; setTimeout(() => ($('#copy').textContent = 'Copy my picks'), 1800);
};
document.addEventListener('touchstart', () => {}, { passive: true }); // iOS: :active on what is touched
press($('#theme'), document.documentElement.dataset.theme); resize(); show();
// Only the width: a phone's bars coming and going change the height all the time.
let width = innerWidth; addEventListener('resize', () => { if (innerWidth !== width) { width = innerWidth; resize(); } });
