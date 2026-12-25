<!-- RX-UI: the list of steps, also in glitchRx, drifted. -->
<script lang="ts">
  // The step stack: the recipe-wide sample settings (Audacity's Import Raw
  // Data choices) and the steps in order. Steps are added from the add tab
  // on the panel's right edge (EdgeTab, D-86), on a phone and a desktop
  // alike (photoRx, 2026-12-19: glitchRx's desktop rail, D-87, is cut).
  //
  // photoRx: copied from glitchRx (ec60229), without the sample settings
  // above the list (glitch settings). The Canvas card holds crop alone
  // (D-56). Steps, not jams; tools, not effects.
  import MaskList from 'rx-ui/MaskList.svelte';
  import ChevronUp from '@lucide/svelte/icons/chevron-up';
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import ChevronsDownUp from '@lucide/svelte/icons/chevrons-down-up';
  import ChevronsUpDown from '@lucide/svelte/icons/chevrons-up-down';
  import Pencil from '@lucide/svelte/icons/pencil';
  import { tip } from 'rx-ui/hold';
  import { blocksOf, isPreset } from '../lib/groups';
  import JamGroupPanel from './JamGroupPanel.svelte';
  import { tick } from 'svelte';
  import { app } from '../lib/app.svelte';
  import PhotoTools from './PhotoTools.svelte';
  import RawCard from './RawCard.svelte';
  import { revealIn } from 'rx-ui/scroll';
  import EdgeTab from './EdgeTab.svelte';
  import { edgeTab } from '../lib/edgetab.svelte';
  import StepCard from './StepCard.svelte';
  import StepEditList from './StepEditList.svelte';
  import SmushedCard from './SmushedCard.svelte';
  import SmushLine from './SmushLine.svelte';

  // photoRx: the opened bottom bar lies over the steps and the add tab.
  let { covered = false }: { covered?: boolean } = $props();

  let list = $state<HTMLOListElement>();
  /** Edit mode (held on a step): one line per step, select several, drag to reorder. */
  const editing = $derived(app.editingSteps);

  // Nothing left to edit: back to the cards.
  $effect(() => {
    if (editing && app.recipe.steps.length === 0) app.stopEditingSteps();
  });
  /** The panel's area: the add tab sits at its foot. */
  let wrap = $state<HTMLDivElement>();
  /** The list's heading and its keys, the last thing above the steps. */
  let top = $state<HTMLDivElement>();

  /** Add a step and bring its card into view. */
  export async function add(effect: string) {
    app.addStep(effect);
    await tick();
    revealIn(list?.lastElementChild);
  }

  // The stack as blocks: loose steps, and preset groups holding theirs.
  const blocks = $derived(blocksOf(app.recipe.steps, app.recipe.groups));

</script>

<!-- The list is a well (depth.css): its shade comes from the edges here, or
     in Edit mode at the foot from the bar there. -->
<div class="wrap well-frame" bind:this={wrap}>
<!-- The cards make room for the add tab as it comes out. -->
<div
  class="stack scroll-well"
  class:editing
  class:tab-drag={edgeTab.drag !== null}
  class:tab-gentle={edgeTab.gentle}
  style:--room={edgeTab.room}
>
  <!-- photoRx: glitchRx's Encoding card is cut; its Canvas card keeps
       the crop button (D-56). -->
  {#if app.doc}
    <!-- photoRx: on a raw, the Raw card (D-62) where glitchRx has its
         Encoding card, left of Canvas. -->
    <div class="top" class:two={app.isRaw} class:clear={!edgeTab.tight}>
      {#if app.isRaw}<RawCard />{/if}
      <PhotoTools wide={!app.isRaw} />
    </div>
  {/if}
  <!-- The list's title bar: one card as wide as the panel, its keys in line
       with the Canvas card's above. Everything here stays where it is in Edit mode, whose key
       lights and ends it again; the row stays pinned as the list scrolls. -->
  <div class="head" class:lip={editing} class:clear={!edgeTab.tight} bind:this={top}>
    <div class="bar-card">
    <h2 class="serif">
      Steps{#if editing && app.pickedLive.length}<span class="count">&nbsp;· {app.pickedLive.length} selected</span>{/if}
    </h2>
    <!-- Fold every card shut or open them all, and Edit mode, which
         holding a step also starts (Phil, 2026-11-25). Keys whose icon is
         the light: lit while every card is folded, and in Edit mode. -->
    <div class="keys" role="group" aria-label="The list of steps">
      <button
        class="raised glow"
        class:lit={app.allCollapsed}
        {@attach tip}
        onclick={() => app.setAllCollapsed(!app.allCollapsed)}
        disabled={editing || !app.recipe.steps.length}
        title={app.allCollapsed ? 'Expand all steps' : 'Collapse all steps'}
        aria-label={app.allCollapsed ? 'Expand all steps' : 'Collapse all steps'}
      >
        <!-- Carets pointing apart open everything; pointing together fold it. -->
        {#if app.allCollapsed}<ChevronsUpDown size={20} strokeWidth={1.75} />{:else}<ChevronsDownUp size={20} strokeWidth={1.75} />{/if}
      </button>
      <button
        class="raised glow"
        class:lit={editing}
        {@attach tip}
        onclick={() => (editing ? app.stopEditingSteps() : app.startEditingSteps())}
        disabled={!app.recipe.steps.length}
        aria-pressed={editing}
        title={editing ? 'Done: back to the cards (or hold a step)' : 'Edit the list: select, reorder, duplicate, remove (or hold a step)'}
        aria-label="Edit the list of steps"
      >
        <Pencil size={19} strokeWidth={1.75} />
      </button>
    </div>
    </div>
  </div>

  {#if editing}
    <StepEditList />
  {:else}

  <MaskList host={app} usable={!!app.doc} />
  {#if app.recipe.smush}<SmushedCard />{/if}
  <!-- The smush line (0.16.0): drag it down past steps to smush them. -->
  <SmushLine {list} />
  <ol class="steps" bind:this={list}>
    {#each blocks as b (b.kind === 'step' ? b.step.uid : b.group.id)}
      {#if b.kind === 'step'}
        <li><StepCard step={b.step} index={b.i} /></li>
      {:else if !isPreset(b.group)}
        <JamGroupPanel group={b.group} steps={b.steps} />
      {:else}
        {@const id = b.group.id}
        {@const preset = b.group.preset}
        {@const modified = app.groupModified(id)}
        <li class="group" aria-label="From setlist {preset}">
          <div class="ghead">
            <span class="gname">
              <span class="from">From setlist</span>
              <span class="serif pname">{preset}</span>
            </span>
            {#if modified}<span class="badge">Modified</span>{/if}
            <button class="icon" onclick={() => app.moveGroup(id, -1)} disabled={!app.canMoveGroup(id, -1)} title="Move the group up" aria-label="Move the group up">
              <ChevronUp size={18} strokeWidth={1.75} />
            </button>
            <button class="icon" onclick={() => app.moveGroup(id, 1)} disabled={!app.canMoveGroup(id, 1)} title="Move the group down" aria-label="Move the group down">
              <ChevronDown size={18} strokeWidth={1.75} />
            </button>
          </div>
          <ol class="steps inner">
            {#each b.steps as s (s.step.uid)}
              <li><StepCard step={s.step} index={s.i} /></li>
            {/each}
          </ol>
          <div class="gfoot">
            <button class="plain" onclick={() => app.revertGroup(id)} disabled={!modified} title="Back to the setlist's settings">Revert</button>
            <button
              class="plain"
              onclick={() => app.updatePreset(id)}
              disabled={!modified || !app.config?.presets}
              title="Save these steps as the setlist {preset}"
            >
              Update setlist
            </button>
            <span class="grow"></span>
            <button class="plain" onclick={() => app.ungroup(id)} title="Keep the steps, drop the group">Ungroup</button>
          </div>
        </li>
      {/if}
    {:else}
      <li class="dim none">
        No steps yet. <span class="wide-only">Click + on the right edge to add a tool</span><span class="phone-only">Tap + on the right edge to add a tool</span>;
        steps run top to bottom.
      </li>
    {/each}
  </ol>
  {/if}
</div>

<!-- Away in Edit mode, and while painting a mask or a pull: it would sit
     on the painting tools. Away in the Raw screen, and while the photo
     fills the window (cropping, full view; as glitchRx 0.11.0): the cards
     are hidden then, so a step added would land out of sight. -->
<EdgeTab anchor={wrap} {top} under={covered} away={editing || app.drawing || !!app.rawing || !!app.cropping || app.fullView} onpick={add} />
</div>

<style>
  /* Edit mode's selection bar is sticky, which honours padding: none at
     the bottom, so the bar sits on the edge. */
  .stack.editing {
    padding-bottom: 0;
  }

  .stack {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    overscroll-behavior: contain;
    scrollbar-width: thin;
    scrollbar-color: var(--fill-strong) transparent;
    padding: 12px var(--pad);
    padding-bottom: calc(var(--pad) + env(safe-area-inset-bottom));
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  /* The wrapper: the add tab is measured against it. */
  .wrap {
    flex: 1;
    min-height: 0;
    position: relative;
    display: flex;
    flex-direction: column;
  }

  .phone-only {
    display: none;
  }

  @media (max-width: 760px) {
    .wide-only {
      display: none;
    }

    .phone-only {
      display: inline;
    }
  }

  /* Room for the add tab (D-86), on a phone and a desktop, left-justified:
     a narrow margin while it is tucked away (its sliver and chevron sit in
     it), its width (34px) and a gap while it is out. The cards follow the tab a moment
     behind it; slower and even when it goes back on its own; under a
     finger they follow the finger. */
  .stack {
    padding-right: calc(24px + var(--room, 0) * 20px);
    transition: padding-right 0.38s cubic-bezier(0.32, 0.72, 0, 1) 0.04s;
  }

  .stack.tab-gentle {
    transition: padding-right 0.5s cubic-bezier(0.37, 0, 0.63, 1) 0.07s;
  }

  /* photoRx: the top cards stand above the tab, so they keep their width:
     they take back the room the list gives up, in step with it. */
  .stack .clear {
    margin-right: calc(var(--room, 0) * -20px);
    transition: margin-right 0.38s cubic-bezier(0.32, 0.72, 0, 1) 0.04s;
  }

  .stack.tab-gentle .clear {
    transition: margin-right 0.5s cubic-bezier(0.37, 0, 0.63, 1) 0.07s;
  }

  .stack.tab-drag .clear {
    transition: none;
  }

  .stack.tab-drag {
    transition: none;
  }

  @media (prefers-reduced-motion: reduce) {
    .stack:not(.editing),
    .stack .clear {
      transition: none;
    }
  }

  /* photoRx: glitchRx's top cards. On a raw, the Raw toolbox's beside
     Canvas; else Canvas alone, laid out as the Steps card. */
  .top {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 8px;
  }

  .top.two {
    grid-template-columns: minmax(0, 1fr) auto;
  }

  /* A heading over each card. */
  .top :global(.col) {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }

  .top :global(.col > .section-label) {
    margin: 0 4px;
  }

  .head {
    flex: none; /* or a long list squashes it */
    margin-top: -4px; /* as close to the card above as two cards in a row */
  }

  .bar-card {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 10px 10px 10px 14px;
    --under: var(--card);
    background: var(--card);
    box-shadow: var(--raised-low);
    border-radius: var(--radius-lg);
  }

  /* A title, in the font of the steps' names and as big. */
  .head h2 {
    margin: 0;
    font-size: 1.05rem;
    font-weight: 400;
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .head .count {
    font-family: var(--font);
    font-size: 0.85rem;
    color: var(--accent);
  }

  /* As the Canvas card's (PhotoTools): the same keys and gaps. */
  .keys {
    flex: none;
    display: flex;
    gap: 8px;
  }

  .keys button {
    display: grid;
    place-items: center;
    width: 40px;
    min-height: 36px;
    padding: 0;
  }

  .keys button:disabled {
    opacity: 0.45;
  }

  /* In Edit mode the row stays in reach, at the top of the panel, while the
     list scrolls under it; the selection bar does the same at the foot. Its
     plate reaches past the row to the panel's edges, and moves nothing. */
  .stack.editing .head {
    position: sticky;
    top: -12px; /* the panel's top padding: flush with its edge */
    z-index: 2;
    margin: -10px -24px -6px calc(-1 * var(--pad));
    padding: 6px 24px 6px var(--pad);
    --under: var(--pane, var(--bg));
    background: var(--under);
  }

  /* The bar at the foot runs to the panel's right edge too, past the
     margin the add tab sits in. */
  .stack.editing :global(.bar) {
    margin-right: calc(var(--pad) - 24px);
  }

  .steps {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .none {
    padding: 4px;
    font-size: 0.9rem;
  }

  /* A preset group: its cards on a tinted panel, a label above them and
     its actions below. */
  .group {
    background: var(--fill);
    border-radius: calc(var(--radius-lg) + 4px);
    padding: 4px 6px 2px;
  }

  .ghead {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 2px 0 6px 8px;
    margin-bottom: 8px;
    border-bottom: var(--hairline);
    min-width: 0;
  }

  .gname {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: baseline;
    gap: 6px;
  }

  .from {
    flex: none;
    font-size: 0.72rem;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--fg-dim);
  }

  .pname {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .badge {
    flex: none;
    font-size: 0.72rem;
    padding: 2px 8px;
    border-radius: 999px;
    background: var(--accent-soft);
    color: var(--accent);
  }

  .gfoot {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    padding: 2px 0;
  }

  .gfoot .plain {
    font-size: 0.9rem;
  }

  .grow {
    flex: 1;
  }
</style>
