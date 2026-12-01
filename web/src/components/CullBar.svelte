<!-- Flag, stars and color label for the photo in the loupe, for touch and
     mouse; the keyboard does the same through lib/cull.ts. Provisional:
     where these sit, and the phone gestures, are settled in the phase 2
     options round (SPEC 7). Each control shows its state and changes it
     (design.md rule 1): tapping the lit pick flag clears it. -->
<script lang="ts">
  import { Flag, FlagOff, Star } from '@lucide/svelte';
  import type { Decision, DecisionPatch } from '../lib/api';
  import { COLORS } from '../lib/cull';

  let { decision, ondecide }: { decision: Decision; ondecide: (p: DecisionPatch) => void } =
    $props();
</script>

<div class="bar" role="toolbar" aria-label="Cull">
  <div class="group">
    <button
      class="btn"
      class:pick={decision.flag === 1}
      aria-pressed={decision.flag === 1}
      aria-label="Pick (P)"
      title="Pick (P)"
      onclick={() => ondecide({ flag: decision.flag === 1 ? 0 : 1 })}
    >
      <Flag size={20} strokeWidth={1.75} fill={decision.flag === 1 ? 'currentColor' : 'none'} />
    </button>
    <button
      class="btn"
      class:reject={decision.flag === -1}
      aria-pressed={decision.flag === -1}
      aria-label="Reject (X)"
      title="Reject (X)"
      onclick={() => ondecide({ flag: decision.flag === -1 ? 0 : -1 })}
    >
      <FlagOff size={20} strokeWidth={1.75} />
    </button>
  </div>

  <div class="group" role="radiogroup" aria-label="Stars">
    {#each [1, 2, 3, 4, 5] as n (n)}
      <button
        class="btn star"
        class:lit={decision.rating >= n}
        role="radio"
        aria-checked={decision.rating === n}
        aria-label={`${n} star${n > 1 ? 's' : ''} (${n})`}
        title={`${n} (${n})`}
        onclick={() => ondecide({ rating: decision.rating === n ? 0 : n })}
      >
        <Star size={18} strokeWidth={1.75} fill={decision.rating >= n ? 'currentColor' : 'none'} />
      </button>
    {/each}
  </div>

  <div class="group" role="radiogroup" aria-label="Color label">
    {#each COLORS as c, i (c)}
      <button
        class="btn"
        role="radio"
        aria-checked={decision.color === c}
        aria-label={`${c} label (${i < 4 ? i + 6 : 'Shift+6'})`}
        title={`${c} (${i < 4 ? i + 6 : 'Shift+6'})`}
        onclick={() => ondecide({ color: decision.color === c ? null : c })}
      >
        <span class="dot" class:on={decision.color === c} style:--c={`var(--label-${c})`}></span>
      </button>
    {/each}
  </div>
</div>

<style>
  .bar {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 4px 14px;
    padding: 4px 10px;
    border-radius: 22px;
    background: var(--glass);
    backdrop-filter: blur(12px);
    color: #eee;
  }
  .group {
    display: flex;
  }
  .btn {
    display: grid;
    place-items: center;
    width: 36px;
    height: 40px;
    border-radius: 10px;
    color: rgb(238 238 238 / 0.7);
  }
  /* A pick is a white, filled flag, as on the grid (Phil, 2026-12-01). */
  .pick {
    color: #fff;
  }
  .reject {
    color: var(--label-red);
  }
  .star.lit {
    color: var(--label-yellow);
  }
  .dot {
    width: 16px;
    height: 16px;
    border-radius: 50%;
    border: 2px solid var(--c);
  }
  .dot.on {
    background: var(--c);
    box-shadow: 0 0 0 2px rgb(238 238 238 / 0.85);
  }
  @media (hover: hover) {
    .btn:hover {
      background: rgb(255 255 255 / 0.1);
    }
  }
</style>
