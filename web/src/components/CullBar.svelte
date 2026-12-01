<!-- Flag, stars and color label for the photo in the loupe, for touch and
     mouse; the keyboard does the same through lib/cull.ts. Each control
     shows its state and changes it (design.md rule 1): tapping the lit pick
     flag clears it.

     Soft keys on a deck (style B, Phil, 2026-12-01; D-31): a key goes down
     when pressed, by finger, mouse or keyboard (`press`), and a key that is
     on stays half down, tinted with its own color. -->
<script lang="ts">
  import { Flag, FlagOff, Star } from '@lucide/svelte';
  import type { Decision, DecisionPatch } from '../lib/api';
  import { COLORS } from '../lib/cull';

  let { decision, ondecide }: { decision: Decision; ondecide: (p: DecisionPatch) => void } =
    $props();

  // The key that shows pressed: held by a pointer, or briefly after a key
  // on the keyboard. A tap shows pressed for at least MIN_MS, so a quick
  // tap still visibly goes down.
  const MIN_MS = 90;
  let pressing = $state<string | null>(null);
  let downAt = 0;

  /** Show `id` pressed for a moment (the keyboard did it). */
  export function press(id: string | null) {
    if (!id) return;
    pressing = id;
    downAt = performance.now();
    setTimeout(() => {
      if (pressing === id && performance.now() - downAt >= MIN_MS) pressing = null;
    }, MIN_MS + 20);
  }

  function release(id: string) {
    const wait = Math.max(0, MIN_MS - (performance.now() - downAt));
    setTimeout(() => {
      if (pressing === id) pressing = null;
    }, wait);
  }

  /** Pointer handlers for one key. */
  const hold = (id: string) => ({
    onpointerdown: () => {
      pressing = id;
      downAt = performance.now();
    },
    onpointerup: () => release(id),
    onpointerleave: () => release(id),
    onpointercancel: () => release(id),
  });
</script>

<div class="bar deck" role="toolbar" aria-label="Cull">
  <div class="group">
    <button
      class="key pick"
      class:on={decision.flag === 1}
      class:pressing={pressing === 'pick'}
      aria-pressed={decision.flag === 1}
      aria-label="Pick (P)"
      title="Pick (P)"
      {...hold('pick')}
      onclick={() => ondecide({ flag: decision.flag === 1 ? 0 : 1 })}
    >
      <Flag size={20} strokeWidth={1.75} fill={decision.flag === 1 ? 'currentColor' : 'none'} />
    </button>
    <button
      class="key reject"
      class:on={decision.flag === -1}
      class:pressing={pressing === 'reject'}
      aria-pressed={decision.flag === -1}
      aria-label="Reject (X)"
      title="Reject (X)"
      {...hold('reject')}
      onclick={() => ondecide({ flag: decision.flag === -1 ? 0 : -1 })}
    >
      <FlagOff size={20} strokeWidth={1.75} />
    </button>
  </div>

  <div class="group" role="radiogroup" aria-label="Stars">
    {#each [1, 2, 3, 4, 5] as n (n)}
      <button
        class="key star"
        class:on={decision.rating >= n}
        class:pressing={pressing === `star${n}`}
        role="radio"
        aria-checked={decision.rating === n}
        aria-label={`${n} star${n > 1 ? 's' : ''} (${n})`}
        title={`${n} (${n})`}
        {...hold(`star${n}`)}
        onclick={() => ondecide({ rating: decision.rating === n ? 0 : n })}
      >
        <Star size={18} strokeWidth={1.75} fill={decision.rating >= n ? 'currentColor' : 'none'} />
      </button>
    {/each}
  </div>

  <div class="group" role="radiogroup" aria-label="Color label">
    {#each COLORS as c, i (c)}
      <button
        class="key"
        class:on={decision.color === c}
        class:pressing={pressing === `color-${c}`}
        style:--tint={`var(--label-${c})`}
        role="radio"
        aria-checked={decision.color === c}
        aria-label={`${c} label (${i < 4 ? i + 6 : 'Shift+6'})`}
        title={`${c} (${i < 4 ? i + 6 : 'Shift+6'})`}
        {...hold(`color-${c}`)}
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
    gap: 10px 20px;
    padding: 10px 16px 12px;
    border-radius: 18px;
  }
  .group {
    display: flex;
    gap: 7px;
  }
  /* A pick is the accent on a light key, white on a dark one. */
  .pick {
    --tint: var(--key-pick);
  }
  .pick.on {
    color: var(--key-pick);
  }
  .reject {
    --tint: var(--label-red);
  }
  .reject.on {
    color: var(--label-red);
  }
  .star {
    --tint: var(--label-yellow);
  }
  .star.on {
    color: #d79921; /* Gruvbox's darker yellow: readable on a light key */
  }
  :global(:root[data-theme='dark']) .star.on {
    color: var(--label-yellow);
  }
  @media (prefers-color-scheme: dark) {
    :global(:root:not([data-theme='light'])) .star.on {
      color: var(--label-yellow);
    }
  }
  .dot {
    width: 16px;
    height: 16px;
    border-radius: 50%;
    border: 2px solid var(--c);
  }
  .dot.on {
    background: var(--c);
  }
  /* Phones: slightly smaller keys, so each group stays on one line. */
  @media (max-width: 430px) {
    .bar {
      gap: 8px 14px;
      padding: 8px 10px 10px;
    }
    .group {
      gap: 5px;
    }
    .key {
      width: 36px;
      height: 38px;
    }
  }
</style>
