<!-- A layout's Canvas keys, the edit page's (PhotoTools) for the whole page: Crop, and
     the magnifier, which goes to 100% and back and, held, brings the lens. -->
<script lang="ts">
  import CropIcon from '@lucide/svelte/icons/crop';
  import ZoomIn from '@lucide/svelte/icons/zoom-in';
  import { hold } from 'rx-ui/hold';
  import CanvasKeys from '../editor/components/CanvasKeys.svelte';

  let { far, lens, oncrop, onzoom, onlens }: {
    /** How far it is zoomed in, in percent; null while the whole page shows. */
    far: number | null;
    /** The lens is out. */
    lens: boolean;
    oncrop: () => void;
    onzoom: () => void;
    /** Bring the lens, or put it away. */
    onlens: (on: boolean) => void;
  } = $props();
</script>

<CanvasKeys wide {far}>
  <button class="tool raised glow opens" onclick={oncrop} title="Crop: keep part of the page, with all that is on it" aria-label="Crop the page"><CropIcon size={18} strokeWidth={1.75} /></button>
  <button
    class={['tool raised glow', { lit: far !== null || lens }]}
    onclick={() => (lens ? onlens(false) : onzoom())}
    {@attach hold(() => onlens(true))}
    title={lens ? 'Put the magnifier away' : far !== null ? 'Back to the whole page (Z, or double tap beside everything)' : 'Zoom to 100%, a dot of the page to a pixel (Z; pinch to zoom). Hold this key for a magnifier.'}
    aria-label={lens ? 'Put the magnifier away' : 'Zoom to 100%'}
    aria-pressed={far !== null}><ZoomIn size={18} strokeWidth={1.75} /></button>
</CanvasKeys>
