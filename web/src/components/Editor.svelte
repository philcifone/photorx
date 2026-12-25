<!-- Edit mode (SPEC section 15, D-47): glitchRx's editor, laid out as
     glitchRx lays it out (its App.svelte, commit ec60229). On a desktop:
     the photo and the steps panel beside it, with the add tab on the
     panel's right edge (Phil, 2026-12-19: one way to add a step, on both;
     glitchRx's tool rail is gone). On a phone: the photo above, the steps
     as a bottom sheet with a grabber (drag it up to expand, down to see
     only the photo), and the add tab on the right edge. A status line runs along the foot.

     photoRx's parts: the photo comes from the open folder, the stage
     around it is neutral gray in both themes (D-20), and under the photo
     is a strip of the folder's photos, with the previous and next arrows
     at its ends, off the photo (Phil, 2026-12-04). On a phone the strip
     is a row with the arrows and the photo's place in the list.

     The steps, their history, the preview and saving live in the editor's
     store (editor/lib/app.svelte.ts), as glitchRx's do in its App; the
     components are glitchRx's, copied (editor/components). The library's
     file is never written (SPEC section 2): an edit is saved as a list of
     steps, replayed on the original.

     Crop (in the Geometry group) covers the photo with glitchRx's crop
     screen until Crop or Cancel.

     The bottom bar opens (its chevron, a tap on it, or I) to the photo's
     details, with its title, caption, keywords and notes to edit: the
     loupe's info panel. The bar's line rides up over the steps and draws the
     details behind it, square and plain, so it never reads as the steps'
     own panel.

     Keys: Escape back to the photos (or out of full view, or closes the bar); Left and Right,
     the previous and next photo; Ctrl+Z and Ctrl+Shift+Z (or Ctrl+Y), undo
     and redo; hold \ (or press and hold the photo) to see the original;
     Z, or a double tap, zooms to 100% and back (pinch, ctrl + wheel and a
     trackpad pinch zoom too; zoomed in, drag or scroll to pan). -->
<script lang="ts">
  import { clampWidth, DEFAULT_WIDTH, MAX_WIDTH, MIN_WIDTH, saveWidth, savedWidth } from '../lib/panelwidth';
  import { work } from '../lib/work.svelte';
  import { RAW_KINDS } from '../lib/filter';
  import { Check, ChevronDown, ChevronLeft, ChevronRight, Save, Trash2, X } from '@lucide/svelte';
  import { getPhoto, thumbUrl, type Photo, type PhotoDetail } from '../lib/api';
  import { formatLabel, formatSize, type InfoRow } from '../lib/exif';
  import { tick } from 'svelte';
  import { sineInOut } from 'svelte/easing';
  import BarLine from './BarLine.svelte';
  import ExifPanel from './ExifPanel.svelte';
  import FileName from './FileName.svelte';
  import { describeDevelop } from '../editor/lib/develop';
  import { app } from '../editor/lib/app.svelte';
  import { edgeTab } from '../editor/lib/edgetab.svelte';
  import StepStack from '../editor/components/StepStack.svelte';
  import ExportDialog from '../editor/components/ExportDialog.svelte';
  import GeometryTool from '../editor/components/GeometryTool.svelte';
  import RawTool from '../editor/components/RawTool.svelte';
  import { removeCopy } from 'rx-ui/collage';
  import CollageScreen from 'rx-ui/CollageScreen.svelte';
  import MaskScreen from 'rx-ui/MaskScreen.svelte';
  import Handle from 'rx-ui/Handle.svelte';
  import type { Place } from 'rx-ui/pane';
  import Histogram from '../editor/components/Histogram.svelte';
  import { noClipping } from '../editor/lib/clipping.svelte';
  import Loupe from '../editor/components/Loupe.svelte';
  import ZoomStage from '../editor/components/ZoomStage.svelte';
  import SaveViewer from '../editor/components/SaveViewer.svelte';
  import TakenDialog from '../editor/components/TakenDialog.svelte';
  import { storageGet, storageSet } from '../editor/lib/storage';
  import '../editor/editor.css';

  let {
    photos,
    index,
    onmove,
    onclose,
    onsaved,
    version = '',
  }: {
    photos: Photo[];
    index: number;
    /** Go to another photo of the list, staying in edit mode. */
    onmove: (i: number) => void;
    onclose: () => void;
    /** An edit was saved (or removed: null), for the grid's thumbnail. */
    onsaved: (id: number, edited: number | null) => void;
    /** The running server's version, shown in the bottom bar as glitchRx does. */
    version?: string;
  } = $props();

  const photo = $derived(photos[index]);

  // Export (D-53): the green tab in the top bar opens glitchRx's sheet.
  let exportDialog = $state<ExportDialog>();
  export function showExport() {
    void exportDialog?.show();
  }

  // The store edits one photo at a time: this one. Leaving saves what is
  // waiting and lets the pictures go.
  $effect(() => {
    app.onsaved = onsaved;
    return () => {
      app.close();
      app.onsaved = null;
    };
  });
  $effect(() => {
    void app.open({ id: photo.id, name: photo.name, raw: RAW_KINDS.has(photo.kind), preview: thumbUrl(photo, 'p'), small: thumbUrl(photo, 'g') });
  });

  // The bottom bar's file facts (glitchRx's StatusBar): the format, depth,
  // whether it was turned upright, and the file's size. Asked for once a
  // photo; a later photo's answer wins.
  let facts = $state<PhotoDetail | null>(null);
  $effect(() => {
    const id = photo.id;
    facts = null;
    getPhoto(id, true)
      .then((d) => {
        if (photo.id === id) facts = d;
      })
      .catch(() => {}); // the bar does without
  });

  // --- the opened bottom bar ------------------------------------------------

  let info = $state(false);
  /** A phone: a text field in it has the cursor, so it stands taller, clear
   *  of the keyboard. */
  let writing = $state(false);

  function toggleInfo() {
    if (edgeTab.open) return; // the add tab's palette is up
    // It takes the steps' room, which full view gives to the photo.
    if (!info) app.fullView = false;
    const held = document.activeElement?.closest('.opener');
    info = !info;
    writing = false;
    // The chevron rides on the drawer: the keyboard's focus goes along.
    if (held) void tick().then(() => (info ? drawerEl : footEl)?.querySelector<HTMLElement>('.opener')?.focus());
  }

  /** The drawer is on screen, on its way shut included. */
  let drawn = $state(false);

  let drawerEl = $state<HTMLElement>();
  let footEl = $state<HTMLElement>();
  /** The closed bar's height: how much of the drawer shows as it sets off. */
  let footH = $state(0);

  /** The drawer starts with its line exactly on the closed bar's, and rises
   *  by the rest of its height. `--lift` (0 to 1) flips the chevron
   *  along the way. */
  function drawer(_: Element) {
    return {
      // A desktop's has about twice as far to go.
      duration: calm ? 0 : phone ? 300 : 375,
      easing: sineInOut,
      css: (t: number, u: number) => `transform: translateY(calc((100% - ${footH}px) * ${u})); --lift: ${t}`,
    };
  }

  // The photo filling the screen (full view, cropping) closes it.
  $effect(() => {
    if (full) {
      info = false;
      writing = false;
    }
  });

  const isField = (t: EventTarget | null) => t instanceof HTMLElement && t.matches('input, textarea');

  /** What the closed bar has no room for on a phone. */
  const barRows = $derived.by(() => {
    const rows: InfoRow[] = [];
    const p = app.photoSize;
    const c = app.canvasSize;
    if (p && c && (c.w !== p.w || c.h !== p.h)) rows.push({ label: 'Cropped to', value: `${c.w} × ${c.h}` });
    if (app.renderMs !== null) rows.push({ label: 'Preview', value: `${app.renderMs} ms, ${app.exact ? 'exact' : 'approximate'}` });
    if (version && phone) rows.push({ label: 'Version', value: `photoRx ${version}` });
    return rows;
  });

  const calm = typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;

  let editorEl = $state<HTMLElement>();
  let photoEl = $state<HTMLElement>();



  // --- the bottom sheet (phones), as glitchRx's ----------------------------
  //
  // The panel follows the finger, and the photo grows or shrinks with it;
  // let go, it settles expanded, normal, or down to just its grabber (full
  // view). The grabber and its rules are rx-ui's Handle; the rows are here.

  let sheetExpanded = $state(false);
  // A phone's layout (the sheet), as the CSS below decides it.
  const PHONE = '(max-width: 760px)';
  let phone = $state(typeof matchMedia === 'function' && matchMedia(PHONE).matches);
  $effect(() => {
    const m = matchMedia(PHONE);
    const on = () => (phone = m.matches);
    m.addEventListener('change', on);
    return () => m.removeEventListener('change', on);
  });
  // The histogram: under the photo on a phone, always; on a desktop on top of
  // the panel, where a chevron puts it away.
  const HISTOGRAM_KEY = 'photorx.histogramHidden';
  let histogramHidden = $state(storageGet(HISTOGRAM_KEY) === '1');
  function toggleHistogram() {
    histogramHidden = !histogramHidden;
    storageSet(HISTOGRAM_KEY, histogramHidden ? '1' : '0');
    if (histogramHidden) noClipping();
  }
  const histogramOf = $derived(app.imageUrl ?? app.stored?.url ?? thumbUrl(photo, 'p'));
  $effect(() => noClipping);
  // photoRx: the Raw toolbox takes the steps' place in the panel. On a
  // phone that is the sheet (Phil, 2026-12-05: "drag up/down the raw
  // sensor pane with that handle like I can the step pane"), so the
  // grabber drags it up, down, or away for the photo full screen; on a
  // desktop it is the step pane, in cards (0.14.0 slice 9; it was a bar
  // under the stage, D-62), and the photo keeps the whole stage.
  /** The Collage step whose copies are being placed, by name. */
  const placed = $derived.by(() => {
    const s = app.placing ? app.step(app.placing) : undefined;
    return s ? app.stepName(s) : '';
  });
  const rawInSheet = $derived(!!app.rawing && phone);
  // The photo fills the screen in full view, and always while cropping,
  // as in glitchRx (its App.svelte), so the frame has room on a phone.
  const full = $derived(!!app.cropping || app.fullView);
  // The app's working line (D-80) shows while a photo opens and while a
  // render or a zoomed patch is under way, by its own timing rules, as in
  // glitchRx (its Preview.svelte).
  $effect(() => {
    if (app.busy || app.working) return work.begin();
  });

  // The steps panel's width on a desktop: drag its left edge (or use the
  // arrow keys on it), double-click to reset. From glitchRx (its D-103).
  let panelW = $state(clampWidth(savedWidth(), innerWidth));
  let resizing = $state<{ x: number; w: number } | null>(null);

  function setPanel(w: number) {
    panelW = clampWidth(w, innerWidth);
  }

  function resizeDown(e: PointerEvent) {
    if (e.button !== 0) return;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    resizing = { x: e.clientX, w: panelW };
  }

  function resizeMove(e: PointerEvent) {
    // Dragging left widens the panel.
    if (resizing) setPanel(resizing.w + resizing.x - e.clientX);
  }

  function resizeUp() {
    if (!resizing) return;
    resizing = null;
    saveWidth(panelW);
  }

  function resizeKey(e: KeyboardEvent) {
    const step = e.shiftKey ? 64 : 16;
    if (e.key === 'ArrowLeft') setPanel(panelW + step);
    else if (e.key === 'ArrowRight') setPanel(panelW - step);
    else if (e.key === 'Home') setPanel(DEFAULT_WIDTH);
    else return;
    e.preventDefault();
    saveWidth(panelW);
  }
  /** The stage's share while a finger drags the panel. */
  let dragShare = $state<number | null>(null);
  let sheetEl = $state<HTMLElement>();

  const place = $derived<Place>(full ? 'down' : sheetExpanded ? 'expanded' : 'normal');

  function goTo(p: Place) {
    if (p === 'down') {
      app.fullView = true;
      return;
    }
    app.fullView = false;
    sheetExpanded = p === 'expanded';
  }

  /** Rows while dragging; otherwise the classes below decide. */
  const dragRows = $derived(
    dragShare === null ? undefined : `minmax(0, ${dragShare}fr) minmax(var(--peek), ${100 - dragShare}fr) auto`,
  );

  // --- keys -------------------------------------------------------------------
  //
  // Read in the capture phase, before the components' own handlers: the
  // add tab's palette closes on Escape itself, so Escape
  // leaves edit mode only when neither was open as the key went down.

  function onkey(e: KeyboardEvent) {
    if (document.querySelector('dialog[open]')) return;
    // The crop and Raw screens have their own keys (Enter keeps, Escape cancels).
    if (app.cropping || app.rawing) return;
    const t = e.target as HTMLElement | null;
    // Typing in a field (a step's name, a number): its keys are its own.
    if (t?.closest('input[type="text"], input[type="number"], textarea, select')) return;
    const mod = e.ctrlKey || e.metaKey;
    if (mod && e.key.toLowerCase() === 'z') {
      e.preventDefault();
      if (e.shiftKey) app.redo();
      else app.undo();
      return;
    }
    if (mod && e.key.toLowerCase() === 'y') {
      e.preventDefault();
      app.redo();
      return;
    }
    if (mod || e.altKey) return;
    if (app.masking && maskKey(e)) {
      e.preventDefault();
      return;
    }
    if (app.placing && copyKey(e)) {
      e.preventDefault();
      return;
    }
    if (app.retouching && spotKey(e)) {
      e.preventDefault();
      return;
    }
    if (e.key === 'Escape') {
      if (edgeTab.open) return;
      e.preventDefault();
      if (app.editingSteps) app.stopEditingSteps();
      else if (app.fullView) app.fullView = false;
      else if (info) toggleInfo();
      else onclose();
    } else if ((e.key === 'i' || e.key === 'I') && !e.repeat) {
      // As in the photo view.
      e.preventDefault();
      toggleInfo();
    } else if ((e.key === 'z' || e.key === 'Z') && !e.repeat) {
      // Fit to 100% and back, as in glitchRx.
      e.preventDefault();
      app.toggleZoom();
    } else if (e.key === '\\' && !e.repeat) {
      e.preventDefault();
      app.compare(true);
    } else if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') {
      // Not while a control has the keys (a slider, a levels handle).
      if (t && t !== document.body && !t.closest('.picture, .strip')) return;
      const to = index + (e.key === 'ArrowLeft' ? -1 : 1);
      if (to < 0 || to >= photos.length) return;
      e.preventDefault();
      onmove(to);
    }
  }

  /**
   * photoRx (0.13.0): while Retouch's spots are placed, Delete or Backspace
   * removes the picked spot, and Enter or Escape finish. True when the key
   * was one of them.
   */
  function spotKey(e: KeyboardEvent): boolean {
    const uid = app.retouching!;
    const t = e.target as HTMLElement | null;
    // Keys typed into a field, or Enter on a button, are theirs.
    if (t?.closest('input, textarea, select')) return false;
    if ((e.key === 'Delete' || e.key === 'Backspace') && app.activeSpot !== null) {
      app.removeSpot(uid, app.activeSpot);
    } else if (e.key === 'Escape' || (e.key === 'Enter' && !t?.closest('button'))) {
      app.stopRetouching();
    } else return false;
    return true;
  }

  /** While a Collage's copies are placed: Delete or Backspace removes the one
   *  in hand, and Enter or Escape finish. True when the key was one of them. */
  function copyKey(e: KeyboardEvent): boolean {
    const t = e.target as HTMLElement | null;
    if (t?.closest('input, textarea, select')) return false;
    if (e.key === 'Delete' || e.key === 'Backspace') removeCopy(app);
    else if (e.key === 'Escape' || (e.key === 'Enter' && !t?.closest('button'))) app.stopPlacing();
    else return false;
    return true;
  }

  /**
   * Mask editing keys (glitchRx's, Photoshop style): B and E paint and
   * erase with a brush (the active one, else the last, else a new one),
   * [ and ] size it, Enter or Escape finish (a pen path being drawn first,
   * then editing), Delete removes the picked pen point. True when the key
   * was one of them.
   */
  function maskKey(e: KeyboardEvent): boolean {
    const uid = app.masking!;
    const k = e.key.toLowerCase();
    // Enter on a focused button is that button's.
    const onButton = !!(e.target as HTMLElement | null)?.closest('button');
    if (k === 'b' || k === 'e') {
      const ops = app.maskTarget?.mask?.op ?? [];
      if (app.activeOp === null || ops[app.activeOp]?.shape !== 'brush') {
        let last = ops.length - 1;
        while (last >= 0 && ops[last].shape !== 'brush') last--;
        if (last >= 0) app.selectComponent(uid, last);
        else app.addComponent(uid, 'brush');
      }
      app.setTool({ tool: k === 'e' ? 'erase' : 'paint' });
    } else if (e.key === '[') app.setTool({ size: Math.max(0.005, Math.round(app.tool.size * 0.85 * 10000) / 10000) });
    else if (e.key === ']') app.setTool({ size: Math.min(0.3, Math.round(app.tool.size * 1.18 * 10000) / 10000) });
    else if (e.key === 'Enter' && onButton) return false;
    else if ((e.key === 'Escape' || e.key === 'Enter') && app.penPlacing) app.finishPen();
    else if (e.key === 'Escape' || e.key === 'Enter') app.stopMasking();
    else if ((e.key === 'Delete' || e.key === 'Backspace') && app.penPoint !== null) app.removePenPoint();
    else return false;
    return true;
  }

  function onkeyup(e: KeyboardEvent) {
    if (e.key === '\\') app.compare(false);
  }

  // --- the strip -------------------------------------------------------------

  /** The photos around this one: enough to scroll through, not a folder of
   *  thousands at once. */
  const STRIP = 40;
  const stripFrom = $derived(Math.max(0, index - STRIP));
  const strip = $derived(photos.slice(stripFrom, index + STRIP + 1));
  let stripEl = $state<HTMLElement>();

  $effect(() => {
    void index;
    stripEl?.querySelector('.current')?.scrollIntoView({ block: 'nearest', inline: 'center' });
  });

  // Desktops: the handle on the strip's top edge hides it, for more room
  // for the photo, and shows it again (Phil, 2026-12-19). Remembered on
  // this device. Phones have no strip, only the arrows, so no handle.
  const STRIP_KEY = 'photorx.stripHidden';
  let stripHidden = $state(storageGet(STRIP_KEY) === '1');
  function toggleStrip() {
    stripHidden = !stripHidden;
    storageSet(STRIP_KEY, stripHidden ? '1' : '0');
  }
</script>

<!-- A smaller window keeps the panel inside its limits. -->
<svelte:window onkeydowncapture={onkey} {onkeyup} onresize={() => setPanel(panelW)} />

<section
  class="editor"
  class:expanded={sheetExpanded || writing}
  class:full
  class:cropping={!!app.cropping}
  class:grabbing={dragShare !== null || resizing !== null}
  style:--panel-w={`${panelW}px`}
  style:grid-template-rows={dragRows}
  aria-label="Edit {photo.name}"
  bind:this={editorEl}
>
  <div class="stage">
    <div class="picture" bind:this={photoEl}>
      <!-- glitchRx's zoom and gestures (D-56), a margin in from the stage. -->
      <div class="zoom-area">
        {#key photo.id}
          <ZoomStage fallback={thumbUrl(photo, 'p')} alt={app.comparing ? 'The original' : `${photo.name}, edited`} />
        {/key}
      </div>
      {#if app.comparing}<span class="chip">Original</span>{/if}
      <!-- photoRx: the gray-point picker's loupe (D-62), over the picture. -->
      {#if app.rawing?.picking && photoEl}<Loupe host={photoEl} onpick={(x, y) => void app.pickNeutral(x, y)} />{/if}
      <!-- photoRx: the Hue EQ and Neutrals EQ color picker (D-67), the same loupe. -->
      {#if app.colorPick && !app.colorPick.note && photoEl}
        <Loupe
          host={photoEl}
          onpick={(x, y) => void app.pickColor(x, y)}
          oncancel={() => (app.colorPick = null)}
          label="Color: drag onto the color to change, then press the check"
          use="Use this color"
        />
      {/if}
    </div>

    <!-- photoRx: the crop screen over the photo (D-56), glitchRx's. -->
    {#if app.cropping}<GeometryTool />{/if}

    <!-- The export bar (glitchRx's D-85, copied from its Preview.svelte):
         the step, a progress line along the bottom and an X to cancel;
         then, on a phone, the file ready to save; then how it ended, for a
         moment. Over the photo, outside it, so a tap is not a compare.
         Like glitchRx's, the pills step aside while a mask is painted. -->
    {#if app.exportRun && !app.drawing}
      {@const r = app.exportRun}
      {@const known = r.stage === 'render' && r.total > 0}
      <div class="working export" role="status">
        <span class="what">{app.exportLabel()}</span>
        <button class="icon" onclick={() => app.cancelExport()} title="Cancel" aria-label="Cancel the export">
          <X size={18} strokeWidth={1.75} />
        </button>
        <span class="track" aria-hidden="true">
          <span class="fill" class:sliding={!known} style:width={known ? `${(100 * r.done) / r.total}%` : null}></span>
        </span>
      </div>
    {:else if app.ready && !app.drawing}
      <div class="working export" role="status">
        <span class="what">{app.ready.name} is ready</span>
        <button class="button primary save" onclick={() => app.share()} title="Save" aria-label="Save">
          <Save size={18} strokeWidth={2} />
        </button>
        <button class="icon danger" onclick={() => (app.ready = null)} title="Discard" aria-label="Discard">
          <Trash2 size={18} strokeWidth={1.75} />
        </button>
      </div>
    {:else if app.exportNote && !app.drawing}
      <div class="working export" role="status">
        <Check size={16} strokeWidth={2} />
        <span class="what">{app.exportNote}</span>
      </div>
    {:else if app.working && !app.drawing}
      <!-- Opening a photo (glitchRx's loading screen): what it is waiting
           on. photoRx: the moving line is the app's working line (D-80). -->
      <div class="working" role="status">{app.working}</div>
    {/if}

    <!-- The strip's handle: a tab on its top edge, centered (desktops). -->
    <button
      class="strip-handle"
      class:down={stripHidden}
      onclick={toggleStrip}
      aria-expanded={!stripHidden}
      aria-label={stripHidden ? 'Show the film strip' : 'Hide the film strip'}
      title={stripHidden ? 'Show the film strip' : 'Hide the film strip'}
    >
      <ChevronDown size={16} strokeWidth={1.75} />
    </button>

    <!-- Previous and next at the strip's ends, off the photo. -->
    <nav class="strip-row" class:hidden={stripHidden} aria-label="Photos">
      <button class="icon-btn flat" aria-label="Previous photo" title="Previous photo (Left)" disabled={index === 0} onclick={() => onmove(index - 1)}>
        <ChevronLeft size={22} strokeWidth={1.75} />
      </button>
      <div class="strip" bind:this={stripEl}>
        {#each strip as p, k (p.id)}
          {@const i = stripFrom + k}
          <button class="thumb" class:current={i === index} aria-label={p.name} aria-current={i === index} onclick={() => onmove(i)}>
            <img src={thumbUrl(p, 'g')} alt="" loading="lazy" draggable="false" />
          </button>
        {/each}
      </div>
      <!-- Phones: the photo's place in the list, in the strip's room. -->
      {#if phone}
        <div class="count">
          <div class="behind"><Histogram src={histogramOf} /></div>
          <span class="place">{index + 1} of {photos.length}</span>
        </div>
      {/if}
      <button
        class="icon-btn flat"
        aria-label="Next photo"
        title="Next photo (Right)"
        disabled={index === photos.length - 1}
        onclick={() => onmove(index + 1)}
      >
        <ChevronRight size={22} strokeWidth={1.75} />
      </button>
    </nav>
  </div>

  <!-- One color from its handle down (rx-ui's depth.css). -->
  <aside class="sheet one-pane" bind:this={sheetEl} aria-label="Steps">
    <!-- Desktops: drag to make the panel wider or narrower. A focusable
         separator with a value is ARIA's resizable splitter, which the
         checker does not count as interactive. -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
    <div
      class="resizer"
      class:on={resizing !== null}
      role="separator"
      aria-orientation="vertical"
      aria-label="Panel width"
      aria-valuenow={panelW}
      aria-valuemin={MIN_WIDTH}
      aria-valuemax={MAX_WIDTH}
      tabindex="0"
      title="Drag to resize; double-click to reset"
      onpointerdown={resizeDown}
      onpointermove={resizeMove}
      onpointerup={resizeUp}
      onpointercancel={resizeUp}
      ondblclick={() => {
        setPanel(DEFAULT_WIDTH);
        saveWidth(panelW);
      }}
      onkeydown={resizeKey}
    ></div>
    <!-- Phones: the sheet's grabber (hidden on wider screens). -->
    <div class="grabber" inert={info}>
      <Handle
        {place}
        onplace={goTo}
        ondrag={(share) => (dragShare = share)}
        picture={photoEl}
        pane={sheetEl}
        labels={{
          down: rawInSheet ? 'Show the raw settings' : app.masking ? 'Show the mask' : app.placing ? 'Show the copies' : 'Show the steps',
          expanded: 'Shrink the panel',
          normal: 'Expand the panel',
        }}
      />
    </div>
    <!-- Fades while the panel is down to its grabber. -->
    <div class="sheet-body" inert={info}>
      {#if !phone}
        <div class={['histogram-top', { away: histogramHidden }]}>
          {#if !histogramHidden}<div class="graph"><Histogram src={histogramOf} /></div>{/if}
          <button
            class="fold"
            onclick={toggleHistogram}
            aria-expanded={!histogramHidden}
            aria-label={histogramHidden ? 'Show the histogram' : 'Hide the histogram'}
            title={histogramHidden ? 'Show the histogram' : 'Hide the histogram'}
          >
            <ChevronDown size={14} strokeWidth={1.75} />
          </button>
        </div>
      {/if}
      {#if app.rawing}<RawTool />{:else if app.maskTarget}<MaskScreen host={app} sheet={phone} />{:else if app.placing}<CollageScreen
          host={app}
          name={placed}
          sheet={phone}
        />{/if}
      <!-- Kept while a screen has its place, so it comes back as it was. -->
      <div class="steps" class:away={!!app.rawing || !!app.maskTarget || !!app.placing}>
        <StepStack covered={info || drawn} />
      </div>
    </div>
  </aside>

  <!-- The line's own parts: on the closed bar, and riding on the opened one. -->
  {#snippet lineFacts()}
    {#if app.error}
      <span class="err message" role="alert">
        {app.error}
        <button class="button dismiss" onclick={() => app.dismissError()} aria-label="Dismiss">ok</button>
      </span>
    {:else if app.notice}
      <span class="ok message" role="status">{app.notice}</span>
    {:else}
      <FileName name={photo.name} />
      <!-- The photo's size, upright, and the picture's after the crop when
           that differs: glitchRx's StatusBar. -->
      {#if app.photoSize}
        {@const p = app.photoSize}
        {@const c = app.canvasSize}
        <span class="wide" title={c && (c.w !== p.w || c.h !== p.h) ? 'The photo, and the picture after the crop' : undefined}>
          {p.w}x{p.h}{#if c && (c.w !== p.w || c.h !== p.h)}<span class="dim">{` at ${c.w}x${c.h}`}</span>{/if}
        </span>
      {/if}
      {#if facts}
        <!-- A phone has the format and the file's size only. -->
        <span>
          {formatLabel(facts.kind)}<span class="wide">{facts.depth === 16 ? ', 16-bit' : ''}{facts.orientation && facts.orientation !== 1 ? ', turned upright' : ''}{app.hasIcc ? ', ICC' : ''}</span>,
          {formatSize(facts.size)}
        </span>
      {/if}
      {#if RAW_KINDS.has(photo.kind) && app.recipe.develop}
        <span class="wide" title="How this raw is developed: the Raw card's settings">Raw: {describeDevelop(app.recipe.develop)}</span>
      {/if}
      {#if app.renderMs !== null}<span class="dim wide">{app.renderMs} ms, {app.exact ? 'exact' : 'approximate'}</span>{/if}
      {#if app.notSaving}
        <!-- Lasting, unlike the error it came with: a preview that works
             clears that, but changes here are still not saved. -->
        <span class="err kept" title="The edit saved for this photo is kept as it is: it could not be read, or was changed somewhere else">Not saved</span>
      {:else if app.saving}
        <span class="kept">{app.saving === 'saved' ? 'Saved' : 'Saving'}</span>
      {/if}
    {/if}
  {/snippet}
  <!-- The version tag, glitchRx's: the running server's, not the installed
       package's. -->
  {#snippet versionTag()}
    {#if version}<span class="dim wide version">photorx {version}</span>{/if}
  {/snippet}

  {#if info}
    <!-- The bar, opened: a drawer whose front is the bar's own line. -->
    <div class="drawer" id="photo-details" bind:this={drawerEl} transition:drawer onintrostart={() => (drawn = true)} onoutroend={() => (drawn = false)}>
      <div class="front">
        <BarLine open={info} ontoggle={toggleInfo} controls="photo-details">
          {#if phone}
            {@render lineFacts()}
          {:else}
            <!-- A desktop's bar is wider than the drawer: its facts stay. -->
            <FileName name={photo.name} />
            {@render versionTag()}
          {/if}
        </BarLine>
      </div>
      <div
        class="inside"
        onfocusin={(e) => (writing = phone && isField(e.target))}
        onfocusout={(e) => {
          if (!isField(e.relatedTarget)) writing = false;
        }}
      >
        <ExifPanel
          id={photo.id}
          near={[photos[index + 1]?.id, photos[index - 1]?.id].filter((n) => n !== undefined)}
          onnext={(dir) => {
            if (photos[index + dir]) onmove(index + dir);
          }}
          extra={barRows}
        />
      </div>
    </div>
  {/if}

  <!-- The foot line, as glitchRx's status bar: the photo, how the edit is
       kept, and how long the last preview took; messages take its place.
       On a phone the opened bar covers it. On a desktop its chevron stands
       under the steps, whose place the opened bar takes. -->
  <footer
    class="status"
    class:error={!!app.error}
    class:open={info}
    inert={info && phone}
    bind:this={footEl}
    bind:offsetHeight={footH}
  >
    {#if phone}
      <BarLine open={info} ontoggle={toggleInfo} controls={info ? 'photo-details' : undefined}>
        {@render lineFacts()}
      </BarLine>
    {:else}
      <BarLine open={info} ontoggle={toggleInfo} controls={info ? 'photo-details' : undefined} lead={lineFacts}>
        {@render versionTag()}
      </BarLine>
    {/if}
  </footer>
  <!-- Inside the editor, so glitchRx's control styles (editor.css) reach
       them; shown modally, they cover the page all the same. -->
  <ExportDialog bind:this={exportDialog} />
  <SaveViewer />
  <TakenDialog />
</section>

<style>
  /* Under photoRx's top bar, whose green tab and back arrow serve edit
     mode. The rest is glitchRx's grid: the photo and the steps panel, over
     the status line (glitchRx's tool rail column is cut: the add tab sits
     on the panel's edge on a desktop too). */
  .editor {
    --ease: cubic-bezier(0.32, 0.72, 0, 1); /* an iOS sheet's settle */
    position: fixed;
    inset: calc(var(--bar-h) + env(safe-area-inset-top)) 0 0 0;
    z-index: 1;
    display: grid;
    grid-template-columns: minmax(0, 1fr) var(--panel-w, 380px);
    grid-template-rows: minmax(0, 1fr) auto;
    grid-template-areas:
      'stage sheet'
      'status status';
    background: var(--bg);
    transition:
      grid-template-rows 0.38s var(--ease),
      grid-template-columns 0.38s var(--ease);
  }

  /* The finger leads while dragging. */
  .editor.grabbing {
    transition: none;
  }

  @media (prefers-reduced-motion: reduce) {
    .editor {
      transition: none;
    }
  }

  /* The neutral gray behind the photo, as in the grid and photo view. */
  .stage {
    grid-area: stage;
    min-height: 0;
    display: flex;
    flex-direction: column;
    background: var(--stage);
    position: relative;
  }

  /* The top bar's shadow falls on the stage, under the photo: photos are never
     shaded. (The bar draws none of its own meanwhile: TopBar's `over-photo`.) */
  .stage::before,
  .sheet::before {
    content: '';
    position: absolute;
    inset: auto 0 100%;
    height: var(--bar-h);
    box-shadow: var(--cast);
    pointer-events: none;
  }
  /* The panel's is over what it holds; a phone's panel is not at the bar. */
  .sheet::before {
    z-index: 3;
  }
  .picture {
    flex: 1;
    min-height: 0;
    position: relative;
    overflow: hidden;
    user-select: none;
    -webkit-user-select: none;
    -webkit-touch-callout: none;
    touch-action: manipulation;
  }

  .zoom-area {
    position: absolute;
    inset: 16px;
  }

  .chip {
    position: absolute;
    top: 12px;
    left: 50%;
    translate: -50% 0;
    padding: 4px 12px;
    border-radius: 999px;
    background: rgb(0 0 0 / 0.55);
    color: #fff;
    font-size: 0.85rem;
  }

  /* The strip, with the arrows at its ends. Photo-view colors: it sits on
     the neutral stage. */
  .strip-row {
    /* A well (depth.css), as ScanRx's page strip. */
    --under: color-mix(in srgb, #000 calc(var(--well-floor) * 30%), var(--stage));
    background: var(--under);
    box-shadow: var(--well);
    flex: none;
    display: flex;
    align-items: center;
    gap: 4px;
    height: 84px;
    padding: 0 4px;
    color: var(--stage-fg);
  }

  /* Hidden (desktops): the row folds away and the photo takes its room. */
  .strip-row.hidden {
    display: none;
  }

  /* The handle: a small tab standing on the strip's top edge, in the
     stage's colors, its chevron pointing the way the strip will go. With
     the strip hidden it stands on the status line instead. */
  .strip-handle {
    position: absolute;
    left: 50%;
    bottom: 84px;
    translate: -50% 0;
    z-index: 2;
    width: 44px;
    height: 16px;
    min-height: 0;
    padding: 0;
    display: grid;
    place-items: center;
    border: 1px solid color-mix(in srgb, var(--stage-fg) 12%, transparent);
    border-bottom: none;
    border-radius: 8px 8px 0 0;
    background: var(--stage);
    color: var(--stage-fg);
    opacity: 0.75;
    transition: opacity 0.15s ease;
  }
  .strip-handle:hover,
  .strip-handle:focus-visible {
    opacity: 1;
  }
  .strip-handle.down {
    bottom: 0;
  }
  .strip-handle :global(svg) {
    transition: rotate 0.2s ease;
  }
  .strip-handle.down :global(svg) {
    rotate: 180deg;
  }
  @media (prefers-reduced-motion: reduce) {
    .strip-handle :global(svg) {
      transition: none;
    }
  }

  .strip-row .icon-btn {
    flex: none;
    color: var(--stage-fg);
    background: none;
    padding: 0;
  }

  .strip {
    flex: 1;
    min-width: 0;
    height: 100%;
    display: flex;
    gap: 6px;
    padding: 8px 2px;
    overflow-x: auto;
    scrollbar-width: thin;
  }

  .thumb {
    flex: none;
    height: 100%;
    aspect-ratio: 1;
    min-height: 0;
    padding: 0;
    border-radius: 6px;
    overflow: hidden;
    background: none;
    box-shadow: var(--cast);
    opacity: 0.7;
  }

  .thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .thumb.current {
    opacity: 1;
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }

  /* Phones: the count, over the histogram. */
  .count {
    flex: 1;
    min-width: 0;
    height: 40px;
    position: relative;
    display: grid;
    place-items: center;
  }
  .behind {
    position: absolute;
    inset: 4px 0 0;
    --histogram-gray: color-mix(in srgb, var(--stage-fg) 45%, var(--stage));
    --histogram-strength: 0.72;
  }
  .place {
    position: relative;
    pointer-events: none;
    font-size: 0.85rem;
    font-variant-numeric: tabular-nums;
    /* Clear of the shape behind it, whatever that is. */
    text-shadow:
      0 0 2px var(--stage),
      0 0 4px var(--stage),
      0 0 8px var(--stage);
  }

  /* Desktops: on top of the panel, cut into it, its handle under it. */
  .histogram-top {
    flex: none;
    padding: 12px 16px 0;
  }
  .graph {
    height: 88px;
    border-radius: 10px;
    overflow: hidden;
    background: color-mix(in srgb, var(--track) var(--track-ink), transparent);
    box-shadow: var(--field);
  }
  .histogram-top .fold {
    display: grid;
    place-items: center;
    width: 44px;
    height: 16px;
    min-height: 0;
    padding: 0;
    border: none;
    background: none;
    box-shadow: none;
    margin: 0 auto -6px;
    position: relative; /* over the steps' shade */
    z-index: 3;
    color: var(--fg-dim);
  }
  .fold :global(svg) {
    rotate: 180deg;
    transition: rotate 0.2s ease;
  }
  .fold:hover {
    color: var(--fg);
  }
  .away {
    padding-top: 0;
  }
  .histogram-top.away .fold {
    margin-bottom: -10px;
  }
  .away .fold :global(svg) {
    rotate: 0deg;
  }

  .sheet {
    grid-area: sheet;
    position: relative;
    min-height: 0;
    min-width: 0;
    overflow: hidden;
    border-left: var(--hairline);
    display: flex;
    flex-direction: column;
  }

  .grabber {
    display: none;
  }

  /* The panel's left edge: a wide grab area over the hairline, a green
     line while held or focused. */
  .resizer {
    position: absolute;
    top: 0;
    bottom: 0;
    left: 0;
    width: 7px;
    z-index: 5;
    cursor: col-resize;
    touch-action: none;
  }

  .resizer::after {
    content: '';
    position: absolute;
    top: 0;
    bottom: 0;
    left: 0;
    width: 2px;
    background: var(--accent);
    opacity: 0;
    transition: opacity 0.15s ease;
  }

  .resizer.on::after,
  .resizer:focus-visible::after {
    opacity: 1;
  }

  @media (hover: hover) {
    .resizer:hover::after {
      opacity: 0.5;
    }
  }

  @media (max-width: 760px) {
    .resizer {
      display: none;
    }
  }

  .sheet-body {
    /* Its own layers (the smush line's) stay under the opened bar. */
    isolation: isolate;
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    transition: opacity 0.25s var(--ease);
  }

  .steps {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }

  .steps.away {
    display: none;
  }

  .editor.full .sheet-body {
    opacity: 0;
    pointer-events: none;
  }

  .status {
    grid-area: status;
    background: var(--bar);
    position: relative;
    z-index: 2;
  }

  /* A desktop's chevron has gone up with the drawer. */
  .status.open :global(.opener),
  .status.open .version {
    visibility: hidden;
  }

  .version {
    margin-left: auto;
  }

  /* The opened bar: over the steps and the bar's own row, in the bar's
     surface with square corners, so it does not read as the steps' panel.
     The window's foot hides what has not risen yet. */
  .drawer {
    --lift: 1;
    grid-row: sheet-start / status-end;
    grid-column: sheet;
    z-index: 51; /* the add tab is 50 */
    min-height: 0;
    display: flex;
    flex-direction: column;
    background: linear-gradient(var(--bar), var(--bar)) var(--bg);
    will-change: transform;
  }

  .front {
    --line-foot: 6px;
    flex: none;
  }

  .inside {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    overscroll-behavior: contain;
    padding-bottom: env(safe-area-inset-bottom);
    border-top: var(--hairline);
  }

  .err {
    color: var(--danger);
    white-space: normal;
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .ok {
    color: var(--accent);
    white-space: normal;
  }

  .dismiss {
    min-height: 24px;
    padding: 0 10px;
  }

  /* Phone: the steps become a bottom sheet under the photo. Its row never
     goes below the peek, the grabber's height: in full view the panel
     stays as just its grabber, to pull it back up by. The strip gives way
     to a row with the arrows and the photo's place. */
  @media (max-width: 760px) {
    .editor {
      --peek: calc(22px + env(safe-area-inset-bottom));
      grid-template-columns: minmax(0, 1fr);
      grid-template-rows: minmax(0, 52fr) minmax(var(--peek), 48fr) auto;
      grid-template-areas: 'stage' 'sheet' 'status';
    }

    .editor.expanded {
      grid-template-rows: minmax(0, 22fr) minmax(var(--peek), 78fr) auto;
    }

    .editor.full {
      grid-template-rows: minmax(0, 100fr) minmax(var(--peek), 0fr) auto;
    }

    /* Cropping: the crop screen takes the whole phone, as glitchRx's: over
       the top bar, whose keys wait for Crop or Cancel, and down over the
       panel's grabber and the status line. The crop screen keeps its
       handles and buttons clear of the phone's own status and home bars. */
    .editor.cropping {
      --peek: 0px;
      --crop-head: env(safe-area-inset-top);
      --crop-foot: max(10px, env(safe-area-inset-bottom));
      inset: 0;
      z-index: 3; /* the top bar is 2 */
    }

    .editor.cropping .stage {
      padding-bottom: 0;
    }

    .editor.cropping .sheet {
      margin-top: 0;
      box-shadow: none;
    }

    /* Errors are shown there, so it comes back for one. */
    .editor.cropping .status:not(.error) {
      display: none;
    }

    /* The sheet's rounded top overlaps the stage by its radius: the
       stage keeps that much room free at its foot. */
    .stage {
      padding-bottom: var(--radius-lg);
    }

    .zoom-area {
      inset: 4px;
    }

    .strip-row,
    .strip-row.hidden {
      display: flex;
      /* It runs on under the sheet, into the room the stage keeps there, so
         it shows behind the rounded corners and the sheet floats over it: a
         well with no lower lip, which drew a line across. */
      height: calc(40px + var(--radius-lg));
      padding-bottom: var(--radius-lg);
      margin-bottom: calc(-1 * var(--radius-lg));
      box-shadow: inset calc(var(--light-x) * var(--well-y)) var(--well-y) var(--well-blur)
        rgb(0 0 0 / var(--well-shade));
      border-top: none;
      justify-content: space-between;
    }

    .strip-handle {
      display: none;
    }

    .strip {
      display: none;
    }

    .wide {
      display: none;
    }

    .kept {
      margin-left: auto;
    }

    /* Over the steps sheet's rounded top too. */
    .drawer {
      margin-top: calc(-1 * var(--radius-lg));
    }

    /* A bottom sheet: rounded top corners over the stage, with a grabber. */
    .sheet::before {
      content: none;
    }
    .sheet {
      border-left: none;
      border-radius: var(--radius-lg) var(--radius-lg) 0 0;
      margin-top: calc(-1 * var(--radius-lg));
      /* Raised, its shadow falling up, over the photo. */
      box-shadow: var(--rims), 0 -4px 20px rgb(0 0 0 / var(--raised-shadow));
      position: relative;
      z-index: 1;
    }

    .grabber {
      display: block;
      flex: none;
    }
  }

  /* ---- The export bar: glitchRx's (Preview.svelte), copied ---------- */

  /* A floating "glass" pill over the photo. photoRx: its glass is dark in
     both themes (the photo sits on neutral gray), so the words are white,
     as on the Original chip. */
  .working {
    background: var(--glass);
    backdrop-filter: saturate(180%) blur(16px);
    box-shadow:
      0 1px 2px rgb(0 0 0 / 0.3),
      0 4px 16px rgb(0 0 0 / 0.25);
    border-radius: 999px;
    position: absolute;
    top: 12px;
    left: 50%;
    transform: translateX(-50%);
    padding: 6px 14px;
    font-size: 0.9rem;
    white-space: nowrap;
    color: #fff;
    z-index: 2;
  }

  /* Room for its buttons, the text giving way first, and a thin progress
     line inside the bottom edge. */
  .working.export {
    display: flex;
    align-items: center;
    gap: 6px;
    max-width: calc(100% - 24px);
    padding: 3px 4px 5px 14px;
    overflow: hidden;
  }

  .export .what {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    font-variant-numeric: tabular-nums;
  }

  .export :global(svg) {
    flex: none;
  }

  .export > :global(svg) {
    color: var(--accent);
  }

  .export button {
    flex: none;
    min-height: 32px;
    min-width: 32px;
    padding: 0 6px;
  }

  .export .save {
    --under: #282828; /* the dark glass, in both themes */
    border-radius: 999px;
    padding: 0 10px;
  }

  .track {
    position: absolute;
    left: 14px;
    right: 14px;
    bottom: 3px;
    height: 2px;
    border-radius: 1px;
    overflow: hidden;
    background: var(--fill);
  }

  .fill {
    display: block;
    height: 100%;
    width: 0;
    background: var(--accent);
    transition: width 0.25s linear;
  }

  /* Encoding (or before the first answer): no telling how long. A soft
     band sweeps across, easing in and out, and leaves the track entirely
     before the next pass starts. */
  .fill.sliding {
    width: 45%;
    transition: none;
    border-radius: 1px;
    background: linear-gradient(90deg, transparent, var(--accent) 30%, var(--accent) 70%, transparent);
    animation: sweep 1.6s cubic-bezier(0.45, 0, 0.55, 1) infinite;
  }

  /* From just off the left to just off the right: the band is 45% of the
     track, so 100 / 45 of its own width carries it clear. */
  @keyframes sweep {
    from {
      transform: translateX(-100%);
    }
    to {
      transform: translateX(223%);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .fill.sliding {
      animation: none;
      width: 100%;
      opacity: 0.6;
    }
  }
</style>
