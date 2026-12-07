<!-- The aperture in motion (D-80, M2): the app icon's aperture (D-79),
     its blades turning as the opening grows and shrinks, looping. Shown
     where photoRx must wait before a tool can be used (the Raw toolbox
     while the raw is read); the desktop app's opening page draws the
     same, once. Theme colors, no fill but the accent. With reduced
     motion it stands open. -->
<script lang="ts">
  let { size = 56, label = 'Working' }: { size?: number; label?: string } = $props();

  /** A hexagon of radius 4.62k turned `rot` degrees, and its blade edges
   *  run from each vertex along the side to the rim (Lucide's aperture). */
  function shape(k: number, rot: number): { pts: string; d: string } {
    const r = 4.6188 * k;
    const V: [number, number][] = [];
    for (let i = 0; i < 6; i++) {
      const a = ((60 * i - 60 + rot) * Math.PI) / 180;
      V.push([12 + r * Math.cos(a), 12 + r * Math.sin(a)]);
    }
    let d = '';
    for (let i = 0; i < 6; i++) {
      const [ax, ay] = V[i];
      const [bx, by] = V[(i + 1) % 6];
      const L = Math.hypot(bx - ax, by - ay);
      const dx = (bx - ax) / L;
      const dy = (by - ay) / L;
      const px = ax - 12;
      const py = ay - 12;
      const b = px * dx + py * dy;
      const t = -b + Math.sqrt(b * b - (px * px + py * py - 100));
      d += `M${ax.toFixed(2)} ${ay.toFixed(2)}L${(ax + t * dx).toFixed(2)} ${(ay + t * dy).toFixed(2)}`;
    }
    return { pts: V.map((v) => v.map((n) => n.toFixed(2)).join(',')).join(' '), d };
  }

  /** 0 nearly shut, 1 as drawn; shut is turned back 30 degrees (M2). */
  const at = (o: number) => shape(0.12 + 0.88 * o, -30 * (1 - o));
  const ease = (t: number) => (t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2);

  let now = $state(at(1));

  $effect(() => {
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    const start = performance.now();
    let raf = 0;
    // 2.4 s a loop: open, hold, close, hold shut a moment.
    const frame = (t: number) => {
      const p = ((t - start) % 2400) / 1000;
      const o = p < 0.9 ? ease(p / 0.9) : p < 1.4 ? 1 : p < 2.2 ? 1 - ease((p - 1.4) / 0.8) : 0;
      now = at(o);
      raf = requestAnimationFrame(frame);
    };
    raf = requestAnimationFrame(frame);
    return () => cancelAnimationFrame(raf);
  });
</script>

<svg width={size} height={size} viewBox="0 0 24 24" role="img" aria-label={label}>
  <g fill="none" stroke="currentColor" stroke-width="1.35" stroke-linecap="round" stroke-linejoin="round">
    <circle cx="12" cy="12" r="10" fill="var(--accent)" />
    <polygon points={now.pts} fill="var(--bg)" />
    <path d={now.d} />
    <circle cx="12" cy="12" r="10" />
  </g>
</svg>
