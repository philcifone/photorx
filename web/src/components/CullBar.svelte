<!-- Flag, stars and color label for the photo in the loupe, for touch and
     mouse; the keyboard does the same through lib/cull.ts. Each control
     shows its state and changes it (design.md rule 1): tapping the lit pick
     flag clears it.

     Keys on a deck (rx-ui's depth.css): a key goes down when pressed, by
     finger, mouse or keyboard (`press`), and one that is on is tinted with
     its own color. A color label's circle also lights (app.css .label-dot).

     Undo (D-32) is the last key: it reverses the last change and goes back
     to that photo. Dimmed when there is nothing to undo.

     photoRx, where a view gives them: Turn, a quarter turn clockwise saved in
     the photo's edit (lib/cullturn.ts), Duplicate, Keywords and Export. Two rows
     on a phone, one on a desktop. -->
<script lang="ts">
  import { Copy, Download, Flag, FlagOff, RotateCw, Star, Tag, Undo2 } from '@lucide/svelte';
  import type { Decision, DecisionPatch } from '../lib/api';
  import { COLORS } from '../lib/cull';
  import { Presser } from '../lib/press.svelte';

  let {
    decision,
    ondecide,
    canUndo,
    onundo,
    onturn,
    onkeywords,
    ondupe,
    onexport,
  }: {
    decision: Decision;
    ondecide: (p: DecisionPatch) => void;
    canUndo: boolean;
    onundo: () => void;
    /** photoRx: turn the photo (or the selection) a quarter turn clockwise. */
    onturn?: () => void;
    onkeywords?: () => void;
    /** Make a dupe of the photo (or of each): one more entry, with its own edit. */
    ondupe?: () => void;
    onexport?: () => void;
  } = $props();

  // The pressed look and touch handling live in lib/press.svelte.ts,
  // shared with the loupe's header keys.
  const presser = new Presser();
  const key = (id: string, act: () => void) => presser.key(id, act);

  /** Show `id` pressed for a moment (the keyboard did it). */
  export function press(id: string | null) {
    presser.press(id);
  }
</script>

<div class="bar deck" data-foot role="toolbar" aria-label="Cull">
  <div class="line">
  <div class="group" style:--n={2}>
    <button
      class="key pick"
      class:on={decision.flag === 1}
      class:pressing={presser.pressing === 'pick'}
      aria-pressed={decision.flag === 1}
      aria-label="Pick (P)"
      title="Pick (P)"
      {...key('pick', () => ondecide({ flag: decision.flag === 1 ? 0 : 1 }))}
    >
      <Flag size={20} strokeWidth={1.75} fill={decision.flag === 1 ? 'currentColor' : 'none'} />
    </button>
    <button
      class="key reject"
      class:on={decision.flag === -1}
      class:pressing={presser.pressing === 'reject'}
      aria-pressed={decision.flag === -1}
      aria-label="Reject (X)"
      title="Reject (X)"
      {...key('reject', () => ondecide({ flag: decision.flag === -1 ? 0 : -1 }))}
    >
      <FlagOff size={20} strokeWidth={1.75} />
    </button>
  </div>

  <div class="group" style:--n={5} role="radiogroup" aria-label="Stars">
    {#each [1, 2, 3, 4, 5] as n (n)}
      <button
        class="key star"
        class:on={decision.rating >= n}
        class:pressing={presser.pressing === `star${n}`}
        role="radio"
        aria-checked={decision.rating === n}
        aria-label={`${n} star${n > 1 ? 's' : ''} (${n})`}
        title={`${n} (${n})`}
        {...key(`star${n}`, () => ondecide({ rating: decision.rating === n ? 0 : n }))}
      >
        <Star size={18} strokeWidth={1.75} fill={decision.rating >= n ? 'currentColor' : 'none'} />
      </button>
    {/each}
  </div>

  {#if onturn || ondupe}
  <div class="group" style:--n={Number(!!onturn) + Number(!!ondupe)}>
    {#if onturn}
      <button
        class="key"
        class:pressing={presser.pressing === 'turn'}
        aria-label="Turn right (])"
        title="Turn right (]); [ turns left"
        {...key('turn', onturn)}
      >
        <RotateCw size={19} strokeWidth={1.75} />
      </button>
    {/if}
    {#if ondupe}
      <button class="key" class:pressing={presser.pressing === 'dupe'} aria-label="Duplicate (Ctrl+D)" title="Duplicate, to edit it another way (Ctrl+D)" {...key('dupe', ondupe)}><Copy size={18} strokeWidth={1.75} /></button>
    {/if}
  </div>
  {/if}
  </div>

  <div class="line">
  <div class="group" style:--n={5} role="radiogroup" aria-label="Color label">
    {#each COLORS as c, i (c)}
      <button
        class="key"
        class:on={decision.color === c}
        class:pressing={presser.pressing === `color-${c}`}
        style:--tint={`var(--label-${c})`}
        role="radio"
        aria-checked={decision.color === c}
        aria-label={`${c} label (${i < 4 ? i + 6 : 'Shift+6'})`}
        title={`${c} (${i < 4 ? i + 6 : 'Shift+6'})`}
        {...key(`color-${c}`, () => ondecide({ color: decision.color === c ? null : c }))}
      >
        <span class="label-dot" style:--c={`var(--label-${c})`}></span>
      </button>
    {/each}
  </div>

  <div class="group" style:--n={1 + Number(!!onkeywords) + Number(!!onexport)}>
    <button
      class="key undo"
      class:pressing={presser.pressing === 'undo'}
      disabled={!canUndo}
      aria-label="Undo (Ctrl+Z)"
      title="Undo the last change (Ctrl+Z)"
      {...key('undo', onundo)}
    >
      <Undo2 size={19} strokeWidth={1.75} />
    </button>
    {#if onkeywords}
      <button class="key" class:pressing={presser.pressing === 'keywords'} aria-label="Keywords" title="Keywords" {...key('keywords', onkeywords)}><Tag size={18} strokeWidth={1.75} /></button>
    {/if}
    {#if onexport}
      <button class="key" class:pressing={presser.pressing === 'export'} aria-label="Export" title="Export" {...key('export', onexport)}><Download size={18} strokeWidth={1.75} /></button>
    {/if}
  </div>
  </div>
</div>

<style>
  .bar {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 8px 14px;
    padding: 10px 16px 12px;
    border-radius: var(--radius-window);
  }
  .line {
    display: flex;
    justify-content: center;
    gap: 14px;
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
  /* Off looks off (design.md rule 8): nothing to undo, dimmed. */
  .undo:disabled {
    opacity: 0.4;
    cursor: default;
  }
  /* Two rows: both as wide as the deck, each group taking the room of its keys, so
     the rows begin and end together however many keys each has. */
  @media (max-width: 720px) {
    .bar {
      --gap: 5px;
      flex-wrap: nowrap;
      flex-direction: column;
      width: 100%;
      padding: 10px 10px 12px;
    }
    .line {
      gap: 10px;
    }
    .group {
      flex: var(--n) 1 calc((var(--n) - 1) * var(--gap));
      min-width: 0;
      gap: var(--gap);
    }
    .key {
      flex: 1 1 0;
      width: 0;
      min-width: 0;
      height: 38px;
      padding: 0;
    }
  }
  @media (max-width: 359px) {
    .bar {
      --gap: 4px;
      padding-inline: 8px;
    }
    .line {
      gap: 8px;
    }
  }
</style>
