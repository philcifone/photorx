<!-- RX-UI: a step's card, also in glitchRx, drifted. -->
<script lang="ts">
  // One step of the recipe: header (icon, name, on/off, shake, re-roll)
  // and, when open, its parameters, sample settings, placement (always
  // shown: it is where most of the variety comes from), seed and
  // arrangement buttons.
  //
  // photoRx: copied from glitchRx (ec60229). Cut, each marked below: the
  // sample settings, placement and seed (glitch tools), the pull section
  // and the mask switch (masks come in 0.8.0). Steps, not jams, and the
  // tools' plain names.
  import CollageCard from 'rx-ui/CollageCard.svelte';
  import ShapeCard from 'rx-ui/ShapeCard.svelte';
  import TextCard from 'rx-ui/TextCard.svelte';
  import ShakeRow from 'rx-ui/ShakeRow.svelte';
  import ChevronUp from '@lucide/svelte/icons/chevron-up';
  import ChevronDown from '@lucide/svelte/icons/chevron-down';
  import Copy from '@lucide/svelte/icons/copy';
  import Trash2 from '@lucide/svelte/icons/trash-2';
  import { tick } from 'svelte';
  import { app } from '../lib/app.svelte';
  import { iconFor } from '../lib/icons';
  import { tip } from 'rx-ui/hold';
  import { liftInto } from 'rx-ui/dragrows';
  import { thingName } from 'rx-ui/layers';
  import { keepStill, toTop } from 'rx-ui/scroll';
  import { paramShown, shakes } from '../lib/palette';
  import type { StepState } from '../lib/types';
  import ParamField from './ParamField.svelte';
  import TabbedFields from './TabbedFields.svelte';
  import { tabbedNames } from '../lib/tabs';
  import HueCurvesField from './HueCurvesField.svelte';
  import ZoneEqField from './ZoneEqField.svelte';
  import ToningField from './ToningField.svelte';
  import GrayMixField from './GrayMixField.svelte';
  import PrintField from './PrintField.svelte';
  import DetailEqField from './DetailEqField.svelte';
  import BlendSection from './BlendSection.svelte';
  import MaskToggle from 'rx-ui/MaskToggle.svelte';
  import MoreInfo from './MoreInfo.svelte';
  import StairsUp from './StairsUp.svelte';
  import { closeGap } from 'rx-ui/closegap';
  import { ticks } from '../lib/ticks';
  import { showsInfo } from '../lib/plain';

  let { step, index }: { step: StepState; index: number } = $props();

  const info = $derived(app.effect(step.effect));
  const own = $derived(info?.params.filter((p) => !p.placement) ?? []);
  // Tabs that keep their own settings (Color balance, Hue and saturation,
  // Curves, Levels; glitchRx 0.11.0): their settings show a tab at a time,
  // in TabbedFields; the rest (Color balance's luminosity) stay ordinary
  // fields.
  const tabbed = $derived(info?.tabs ? tabbedNames(info.tabs) : null);
  // photoRx: Hue EQ's and Neutrals EQ's curves share one editor, with tabs (D-67).
  const isCurveOfHue = (p: { kind: string }) => p.kind === 'hue-curve' || p.kind === 'brightness-curve';
  const hueCurves = $derived(own.filter(isCurveOfHue));
  // photoRx: Zone EQ's curve has its own editor, with the map key (D-67).
  const zoneCurve = $derived(own.find((p) => p.kind === 'zone-curve'));
  // And Detail EQ's (D-67, option B).
  const detailCurve = $derived(own.find((p) => p.kind === 'detail-curve'));
  // Print's: eleven dots that stay put, grade first (0.19.0).
  const printCurve = $derived(own.find((p) => p.kind === 'print-curve'));
  // Settings that apply in the step's current mode only (invert's channel
  // and threshold, D-84) hide in the others.
  const fields = $derived(
    own.filter((p) => !tabbed?.has(p.name)).filter(
      (p) => !isCurveOfHue(p) && p.kind !== 'zone-curve' && p.kind !== 'print-curve' && p.kind !== 'detail-curve' && paramShown(info!, p.name, step.params),
    ),
  );
  /** The notes for the values picked (invert: its mode's), for More info. */
  const picked = $derived(
    (info?.notes ?? []).filter(
      (n) => (step.params[n.param] ?? info?.params.find((p) => p.name === n.param)?.default) === n.value,
    ),
  );
  // photoRx: no sample settings, placement or seed (glitchRx's, cut).
  const Icon = $derived(iconFor(step.effect));
  const opacity = $derived(app.opacity(step));
  // Open when first added, one card at a time. Not part of history; the app
  // keeps it, so it survives the cards being rebuilt (Edit mode).
  const open = $derived(!!app.opened[step.uid]);
  /** photoRx: a color tool below the b&w step, where it does nothing. */
  const stuck = $derived(app.belowGray(step.uid));

  let card: HTMLElement;
  /** Fold this card, or open it: the others fold, and it goes to the top. */
  function fold() {
    keepStill(card, () => app.toggleOpen(step.uid));
    if (open) toTop(card);
  }

  /** Up to where it has color to change, still in view. */
  async function moveAbove() {
    const list = card.closest('.stack');
    app.moveAboveGray(step.uid);
    await tick();
    toTop(list?.querySelector(`[data-uid="${step.uid}"]`));
  }

  /** Delete this step, its card slipping away as the list closes its gap. */
  function remove() {
    const li = card.closest<HTMLElement>('li');
    closeGap(li ? [li] : [], card.closest<HTMLElement>('.stack'), () => app.removeStep(step.uid));
  }

</script>

<!-- Text with `backticked` names set as code (the effects' write-ups). -->
{#snippet coded(text: string)}{#each ticks(text) as piece, i (i)}{#if piece.code}<code>{piece.text}</code>{:else}{piece.text}{/if}{/each}{/snippet}

<article bind:this={card} class:off={!step.enabled}>
  <!-- Held (not on a switch): Edit mode for the whole list, this step already
       lifted there. -->
  <header {@attach liftInto({ kind: 'step', id: step.uid }, () => app.startEditingSteps(), '.toggle, .mask-toggle')}>
    <span class="n">{index + 1}</span>
    <button class="name" onclick={fold} aria-expanded={open} title={info?.summary}>
      <span class="glyph"><Icon size={18} strokeWidth={1.75} /></span>
      <!-- The number in Outfit: Young Serif's old-style 1 reads as "i". -->
      {#if step.name}
        <!-- A name of its own (D-82), with the effect's in grey. -->
        <span class="label serif">{step.name}</span><span class="effect">{app.effectLabel(step)}</span>
      {:else}
        <!-- photoRx: the plain name, where glitchRx shows the id. -->
        <span class="label serif">{thingName(step) ?? app.effectName(step.effect)}{#if app.stepNumber(step)}<span class="num">-{app.stepNumber(step)}</span>{/if}</span>
      {/if}
    </button>
    <!-- The badge is the mask's switch (glitchRx D-75). -->
    {#if step.mask}
      <MaskToggle off={!!step.mask.off} what="this step's mask" onclick={() => app.toggleMaskOff(step.uid)} />
    {/if}
    {#if opacity < 1}<span class="enc">{Math.round(opacity * 100)}%</span>{/if}
    <span class="grow"></span>
    <label class="toggle" title={step.enabled ? 'Turn this step off' : 'Turn this step on'}>
      <!-- A hardware key lying on its side, the switch's own size: the LED is
           lit while the step is on (~/.claude/patterns/keys.md). -->
      <button class="raised hk" class:lit={step.enabled} role="switch" aria-checked={step.enabled} aria-label="Enabled" onclick={() => app.toggleStep(step.uid)}>
        <i class="led"></i>
      </button>
    </label>
  </header>

  {#if stuck}
    <!-- Never in the way: the step can stay here. -->
    <div class="above">
      <button class="raised glow lit" onclick={moveAbove} title="It has no color left to change here">
        <StairsUp size={17} />
        Move above b&w step
      </button>
    </div>
  {/if}

  {#if open}
    <div class="body">
      {#if info}
        <section class="group">
          <!-- Inside the card, not on its header, where it was easy to bump.
               No "Settings" heading (Phil, 2026-12-05: "it's obvious what
               these are"); Shake sits alone at the right. -->
          {#if own.length && shakes(info)}<ShakeRow title="Random settings for this step" onclick={() => app.shake(step.uid)} />{/if}
          {#if zoneCurve}
            <!-- Zone EQ: the curve first, Size under it (layout C). -->
            <ZoneEqField uid={step.uid} spec={zoneCurve} params={step.params} />
          {/if}
          {#if detailCurve}
            <DetailEqField uid={step.uid} spec={detailCurve} params={step.params} />
          {/if}
          {#if step.effect === 'collage'}
            <CollageCard host={app} id={step.uid} disabled={!!app.cropping || !!app.rawing} />
          {/if}
          {#if step.text}
            <!-- Its words, which can be moved on the photo too. -->
            <TextCard text={step.text} color={step.text.color} onchange={(patch, done) => app.setText(step.uid, patch, done)} disabled={!!app.cropping || !!app.rawing} />
          {/if}
          {#if step.shape}
            <!-- And its shape. -->
            <ShapeCard shape={{ kind: 'shape', ...step.shape }} onchange={(it, done) => app.setThing(step.uid, it, done)} disabled={!!app.cropping || !!app.rawing} />
          {/if}
          {#if info.tabs}<TabbedFields {step} {info} />{/if}
          {#if step.effect === 'toning'}
            <ToningField uid={step.uid} specs={own} params={step.params} />
          {:else}
          {#each fields as spec (spec.name)}
            <ParamField uid={step.uid} {spec} value={step.params[spec.name]} />
          {/each}
          {/if}
          {#if printCurve}
            <PrintField uid={step.uid} spec={printCurve} params={step.params} />
          {/if}
          {#if step.effect === 'graymix'}
            <GrayMixField uid={step.uid} spec={hueCurves[0]} params={step.params} />
          {:else if hueCurves.length}
            <HueCurvesField uid={step.uid} specs={hueCurves} params={step.params} />
          {/if}
          <!-- What the effect does and how its settings play (2026-11-27):
               the same write-up as docs/effects.md, folded away. -->
          {#if showsInfo(step.effect)}
          <MoreInfo>
            {@render coded(`${info.summary} ${info.details}`)}
            <!-- The picked mode's own note, on its own line (Phil, 2026-11-27). -->
            {#each picked as n (n.param)}<span class="picked">{@render coded(`\`${n.value}\`: ${n.text}`)}</span>{/each}
          </MoreInfo>
          {/if}
        </section>
        <!-- photoRx: glitchRx's sample settings, placement and seed, cut. -->
        <BlendSection {step} />
      {:else}
        <p class="err">Unknown effect `{step.effect}`.</p>
      {/if}

      <!-- What to do with the step itself, apart from its settings: icons
           only (Phil, 2026-11-24); hold one for its name. -->
      <div class="foot" role="group" aria-label="Step">
        <button class="icon" {@attach tip} onclick={() => app.moveStep(step.uid, -1)} disabled={!app.canMoveStep(step.uid, -1)} title="Move up" aria-label="Move up">
          <ChevronUp size={20} strokeWidth={1.75} />
        </button>
        <button class="icon" {@attach tip} onclick={() => app.moveStep(step.uid, 1)} disabled={!app.canMoveStep(step.uid, 1)} title="Move down" aria-label="Move down">
          <ChevronDown size={20} strokeWidth={1.75} />
        </button>
        <button class="icon" {@attach tip} onclick={() => app.duplicateStep(step.uid)} title="Duplicate" aria-label="Duplicate">
          <Copy size={18} strokeWidth={1.75} />
        </button>
        <span class="grow"></span>
        <button class="icon danger" {@attach tip} onclick={remove} title="Remove this step" aria-label="Remove step">
          <Trash2 size={18} strokeWidth={1.75} />
        </button>
      </div>
    </div>
  {/if}
</article>

<style>
  .num {
    font-family: var(--font);
    font-variant-numeric: lining-nums tabular-nums;
    font-size: 0.9em;
  }

  /* A grouped card, as in iOS Settings. */
  article {
    --under: var(--card);
    background: var(--card);
    box-shadow: var(--raised-low);
    border-radius: var(--radius-lg);
    overflow: hidden;
    transition:
      opacity 0.2s,
      transform 0.15s;
  }

  article.off {
    opacity: 0.5;
  }

  header {
    display: flex;
    align-items: center;
    gap: 2px;
    padding: 6px 6px 6px 12px;
  }

  .n {
    min-width: 1.6em;
    font-size: 0.8rem;
    font-weight: 600;
    color: var(--fg-dim);
    font-variant-numeric: tabular-nums;
  }

  /* The name folds the card, and so does the rest of the header: its
     ::after stretches over the header, under the mask switch and the
     on/off switch (a "stretched link"; a button cannot hold buttons). */
  header {
    position: relative;
  }

  .name {
    flex: 0 1 auto;
    min-width: 0;
    justify-content: flex-start;
    gap: 8px;
    background: none;
    padding: 4px 2px;
    font-size: 1.05rem;
  }

  .label {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .effect {
    flex: none;
    font-size: 0.8rem;
    color: var(--fg-dim);
    font-variant-numeric: lining-nums tabular-nums;
  }

  .name:hover:not(:disabled) {
    background: none;
  }

  .name::after {
    content: '';
    position: absolute;
    inset: 0;
  }

  header :global(.mask-toggle),
  .toggle {
    position: relative;
    z-index: 1;
  }

  .grow {
    flex: 1;
  }

  .glyph {
    display: inline-flex;
    color: var(--accent);
  }

  /* An opacity below 100%, as a small tag. */
  .enc {
    font-size: 0.72rem;
    font-weight: 500;
    color: var(--fg-dim);
    background: var(--fill);
    padding: 1px 6px;
    border-radius: 5px;
  }

  .toggle {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    padding: 0 6px;
    min-height: 36px;
    cursor: pointer;
  }

  .hk {
    display: grid;
    place-items: center;
    width: 44px;
    height: 26px;
    min-width: 0;
    min-height: 0;
    padding: 0;
  }

  .led {
    width: 20px;
    height: 4px;
    border-radius: 2px;
    background: color-mix(in srgb, var(--fg) 24%, transparent);
    transition:
      background 0.1s,
      box-shadow 0.1s;
  }

  .lit .led {
    background: var(--accent);
    box-shadow: 0 0 6px 1px var(--accent);
  }

  .above {
    padding: 0 14px 12px;
  }

  .above button {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 34px;
    padding: 4px 12px;
    font-size: 0.85rem;
    font-weight: 400;
  }

  .body {
    padding: 0 14px 4px;
    display: flex;
    flex-direction: column;
  }

  /* Sections inside the card, divided by hairlines. */
  .group,
  .foot {
    border-top: var(--hairline);
    padding: 12px 0;
  }

  .group {
    display: flex;
    flex-direction: column;
    --row-gap: 12px;
    gap: var(--row-gap);
  }

  .foot {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 0;
  }

  .foot .grow {
    flex: 1;
  }

  /* Holding the header is a gesture (Edit mode): no text selection or
     system menu, and the card sinks a little while held, as on iOS. */
  header {
    -webkit-user-select: none;
    user-select: none;
    -webkit-touch-callout: none;
  }

  article:has(> header:global(.pressing)) {
    transform: scale(0.98);
    transition:
      opacity 0.2s,
      transform 0.45s ease-in;
  }

  .err {
    color: var(--danger);
    margin: 0;
    padding: 12px 0;
  }

  @media (pointer: coarse) {
    .toggle {
      min-height: var(--touch);
    }
  }
</style>
