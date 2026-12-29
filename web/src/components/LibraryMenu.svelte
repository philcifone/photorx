<!-- The libraries, to go from one to another: in the phone's pull-down menu
     (PullTab), and behind a key in the bar on a desktop (LibraryKey). It
     is a card of rows, as the folder list (.listcard, depth-photorx.css), in
     the color of what it is in: --menu. -->
<script lang="ts">
  import { Check } from '@lucide/svelte';
  import { libraries } from '../lib/libraries.svelte';
  import { delivery } from '../lib/saved.svelte';

  let { onpick }: { onpick: () => void } = $props();

  function pick(l: { path: string; name: string; open: boolean }) {
    onpick();
    if (l.open) return;
    libraries
      .open({ known: l.path })
      .catch((e) => delivery.say(`${l.name} did not open`, e instanceof Error ? e.message : String(e)));
  }
</script>

<ul class="listcard">
  {#each libraries.listed as l (l.path)}
    <li>
      <button
        title={l.missing ? `${l.path}: folder not found` : l.path}
        aria-current={l.open ? 'true' : undefined}
        disabled={l.missing}
        onclick={() => pick(l)}
      >
        <span class="tick">{#if l.open}<Check size={16} strokeWidth={2} />{/if}</span>
        <span class="its">{l.name}</span>
      </button>
    </li>
  {/each}
</ul>

<style>
  .listcard {
    --plate: var(--menu, var(--deck));
  }
  li {
    box-shadow: var(--groove);
  }
  button {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    min-height: 44px;
    padding: 6px 14px 6px 10px;
    color: inherit;
    text-align: left;
    border-radius: 0;
  }
  button:disabled {
    opacity: 0.45;
  }
  button:not(:disabled):active {
    background: color-mix(in srgb, var(--track) var(--track-ink), var(--plate));
    box-shadow: var(--pressed-in);
  }
  @media (hover: hover) {
    button:not(:disabled):hover {
      background: rgb(128 128 128 / 0.12);
    }
  }
  .tick {
    flex: none;
    width: 16px;
    display: grid;
    color: var(--tick, var(--accent));
  }
  .its {
    min-width: 0;
    line-height: 1.25;
    overflow-wrap: anywhere;
  }
</style>
