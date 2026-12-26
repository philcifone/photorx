<!-- Select mode's bar (D-51, option B of the brief, Phil, 2026-12-04):
     along the bottom, under the thumb. A row of actions on the selection
     (View, Edit, Export, Keywords), then the loupe's own cull bar, which here sets
     flag, stars and color on every selected photo, so its keys always mean
     "set" (the filter row above means "show only").

     The cull bar shows what the selected photos share: a flag lit only if
     all have it, so a tap on a lit key clears it from all, and a tap on an
     unlit one gives it to all. -->
<script lang="ts">
  import { Aperture, Download, Eye, Tag } from '@lucide/svelte';
  import type { Decision, DecisionPatch } from '../lib/api';
  import CullBar from './CullBar.svelte';

  let {
    decision,
    ondecide,
    canUndo,
    onundo,
    onview,
    onedit,
    onexport,
    onkeywords,
    onturn,
  }: {
    /** What every selected photo shares (see above). */
    decision: Decision;
    ondecide: (p: DecisionPatch) => void;
    canUndo: boolean;
    onundo: () => void;
    onview: () => void;
    onedit: () => void;
    onexport: () => void;
    onkeywords: () => void;
    /** photoRx: turn the selected photos a quarter turn clockwise. */
    onturn?: () => void;
  } = $props();
</script>

<div class="selectbar">
  <div class="actions deck" role="toolbar" aria-label="Selected photos">
    <button class="key wide" onclick={onview} title="View the selected photos one by one">
      <Eye size={19} strokeWidth={1.75} /> View
    </button>
    <button class="key wide" onclick={onedit} title="Edit the selected photos one by one">
      <Aperture size={19} strokeWidth={1.75} /> Edit
    </button>
    <button class="key wide" onclick={onexport} title="Export the selected photos">
      <Download size={19} strokeWidth={1.75} /> Export
    </button>
    <button class="key wide" onclick={onkeywords} title="Keywords for the selected photos">
      <Tag size={19} strokeWidth={1.75} /> Keywords
    </button>
  </div>
  <CullBar {decision} {ondecide} {canUndo} {onundo} {onturn} />
</div>

<style>
  /* Stuck to the bottom of the grid's scroll area, so it sits over the
     grid's column on a desktop and over the screen on a phone. */
  .selectbar {
    position: sticky;
    bottom: 0;
    z-index: 3;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    padding: 8px 8px 10px; /* the bottom bar is below it */
    pointer-events: none; /* the grid stays tappable between the bars */
  }
  .selectbar > :global(*) {
    pointer-events: auto;
  }
  .actions {
    display: flex;
    gap: 10px;
    padding: 10px 16px;
    border-radius: var(--radius-window);
  }
  .wide {
    width: auto;
    display: flex;
    gap: 6px;
    padding: 0 14px;
    font-weight: 500;
    font-size: 0.9rem;
  }
  /* Four actions on a narrow phone: tighter, so they keep to one row. */
  @media (max-width: 420px) {
    .actions {
      gap: 6px;
      padding: 10px;
    }
    .wide {
      gap: 4px;
      padding: 0 9px;
    }
  }
</style>
