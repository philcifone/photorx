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
  import ListBar from 'rx-ui/ListBar.svelte';
  import StairsMark from 'rx-ui/StairsMark.svelte';
  import MaskList from 'rx-ui/MaskList.svelte';
  import { STEPS } from 'rx-ui/words';
  import ChevronUp from '@lucide/svelte/icons/chevron-up';
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import { blocksOf, isPreset } from '../lib/groups';
  import JamGroupPanel from './JamGroupPanel.svelte';
  import { tick } from 'svelte';
  import { app } from '../lib/app.svelte';
  import { work } from '../../lib/work.svelte';
  import { iconFor } from '../lib/icons';
  import PhotoTools from './PhotoTools.svelte';
  import RawCard from './RawCard.svelte';
  import { toTop } from 'rx-ui/scroll';
  import EdgeTab from './EdgeTab.svelte';
  import { edgeTab } from '../lib/edgetab.svelte';
  import StepCard from './StepCard.svelte';
  import StepEditList from './StepEditList.svelte';
  import type { Look } from '../lib/looks';
  import SmushLine from 'rx-ui/SmushLine.svelte';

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

  /** Add a step and bring its card to the top. */
  export async function add(effect: string) {
    const uid = app.addStep(effect);
    await tick();
    // At the end of the list, or its top (Lens corrections).
    toTop(list?.querySelector(`[data-uid="${uid}"]`));
  }

  /** Put a look on, and bring its group to the top. */
  async function look(l: Look) {
    const uid = app.applyLook(l);
    if (!uid) return;
    await tick();
    toTop(list?.querySelector(`[data-uid="${uid}"]`)?.closest('.panel'));
  }

  // Picked on the photo: its card comes to the top.
  $effect(() => {
    const p = app.pickedThing;
    if (p) void tick().then(() => toTop(list?.querySelector(`[data-uid="${p.uid}"]`)));
  });

  /** The smushed steps (0.16.0), said in the list's title bar. */
  const smushed = $derived.by(() => {
    const m = app.recipe.smush;
    if (!m) return undefined;
    const kept = (m.jams ?? []).map((s) => ({ id: s.uid, name: app.stepName(s), Icon: iconFor(s.effect), off: !s.enabled }));
    return { count: m.count, bytes: m.bytes, kept, saved: m.keep !== false };
  });

  // The stack as blocks: loose steps, and preset groups holding theirs.
  const blocks = $derived(blocksOf(app.recipe.steps, app.recipe.groups));


  // The gap that runs through the heading's line at work goes in time with the
  // working line, which may have begun before this was here.
  $effect(() => {
    if (!work.shown) return;
    const next = requestAnimationFrame(() => {
      const at = document.querySelector('.line.on .seg')?.getAnimations()[0]?.currentTime;
      const [gap] = top?.querySelector('.line-shine')?.getAnimations() ?? [];
      if (gap && typeof at === 'number') gap.currentTime = at % 1400;
    });
    return () => cancelAnimationFrame(next);
  });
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
  {#if !editing}<div class:clear={!edgeTab.tight} class:gone={!app.maskListOpen}><MaskList host={app} usable={!!app.doc} /></div>{/if}
  <!-- The list's title bar, its keys in line with the Canvas card's above. In
       Edit mode it stays pinned as the list scrolls. -->
  <div class="head" class:lip={editing} class:clear={!edgeTab.tight} bind:this={top}>
    <ListBar
      name="Steps"
      Icon={StairsMark}
      working={work.shown}
      words={STEPS}
      any={app.recipe.steps.length > 0}
      {editing}
      selected={app.pickedLive.length}
      folded={app.allCollapsed}
      smush={smushed}
      onfold={() => app.setAllCollapsed(!app.allCollapsed)}
      onedit={() => (editing ? app.stopEditingSteps() : app.startEditingSteps())}
      onunsmush={() => app.unsmush()}
    />
  </div>

  {#if editing}
    <StepEditList />
  {:else}

  <!-- The smush line (0.16.0): drag it down past steps to smush them. -->
  <SmushLine host={app} words={STEPS} {list} {blocks} />
  <ol class="steps" bind:this={list}>
    {#each blocks as b (b.kind === 'step' ? b.step.uid : b.group.id)}
      {#if b.kind === 'step'}
        <li data-uid={b.step.uid}><StepCard step={b.step} index={b.i} /></li>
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
              <li data-uid={s.step.uid}><StepCard step={s.step} index={s.i} /></li>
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
<EdgeTab anchor={wrap} {top} under={covered} away={editing || app.drawing || !!app.rawing || !!app.cropping || app.fullView} onpick={add} onlook={look} />
</div>

<style>
  /* At work, the heading's line has a gap running through it, in place of
     rx-ui's glow: the working line's own segment the other way round, in time
     with it (WorkingLine.svelte), a little shorter. */
  @media (prefers-reduced-motion: no-preference) {
    .head :global(.list-bar.running .title-line) {
      overflow: hidden;
    }
    .head :global(.list-bar.running .shine) {
      animation: none;
    }
    .head :global(.list-bar.running .line-shine) {
      inset: -1px auto -1px 0;
      width: 15%;
      background: var(--card);
      box-shadow: none;
      opacity: 1;
      animation: gap 1.4s cubic-bezier(0.45, 0, 0.55, 1) infinite;
    }
  }
  /* From off one end to off the other (100 / 15 of its own width). */
  @keyframes -global-gap {
    from {
      transform: translateX(-100%);
    }
    to {
      transform: translateX(667%);
    }
  }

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
     they take back the room the list gives up, in step with it. Edit mode's
     title bar reaches to the panel's edge, its padding making up for it, so
     the two move together too and its keys stand still. */
  .stack .clear {
    margin-right: calc(var(--room, 0) * -20px);
    --glide: 0.38s cubic-bezier(0.32, 0.72, 0, 1) 0.04s;
    transition:
      margin-right var(--glide),
      padding-right var(--glide);
  }

  .stack.tab-gentle .clear {
    --glide: 0.5s cubic-bezier(0.37, 0, 0.63, 1) 0.07s;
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

  /* Three keys' width each. */
  .top.two {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  /* Empty, it leaves no gap. */
  .gone {
    display: none;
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
