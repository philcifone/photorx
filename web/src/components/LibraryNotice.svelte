<!-- What photoRx did with the library's marks by itself, said once, until OK
     (SPEC 3.4, 3.7): a folder has a new name, and everything went along; or a
     marks file is being put back, and how that went. Before those: its drive
     is not there (SPEC 3.9), for as long as that is so, or until OK. -->
<script lang="ts">
  import { FolderPen, Star, Unplug } from '@lucide/svelte';
  import { renamedRead, restoredRead, type Away, type Renamed, type Restoring } from '../lib/api';
  import { newName } from '../lib/adding';

  let {
    away,
    renamed,
    restoring,
    onread,
    onmoved,
  }: {
    away: Away | null;
    renamed: Renamed[];
    restoring: Restoring | null;
    onread: () => void;
    /** The library's folder is somewhere else now. */
    onmoved: (a: Away) => void;
  } = $props();

  /** Pressed OK on this; the next time it is said again. */
  let heard = $state<Away['why'] | null>(null);
  $effect(() => {
    if (!away) heard = null;
  });

  let listed = $state(false);
  const SHOWN = 3;
  const n = (x: number) => x.toLocaleString();
  const photos = (x: number) => `${n(x)} ${x === 1 ? 'photo' : 'photos'}`;

  function ok(read: () => Promise<unknown>) {
    listed = false;
    read().then(onread, () => {});
  }
</script>

{#if away && away.why !== heard}
  {@const a = away}
  <div class="notice" role="status">
    <span class="icon" aria-hidden="true"><Unplug size={20} strokeWidth={1.75} /></span>
    <span class="text">
      <span><b>{a.name}</b> is {a.why === 'silent' ? 'not answering' : 'not connected'}. Your stars and edits are safe.</span>
      <span class="dim small">Check that its drive is plugged in, or that the NAS is on.</span>
      {#if a.why !== 'silent' && !a.pinned}
        <span class="small">Did you move it? <button class="link" onclick={() => onmoved(a)}>Find it</button></span>
      {/if}
    </span>
    <button class="button" onclick={() => (heard = a.why)}>OK</button>
  </div>
{:else if renamed.length}
  <div class="notice" role="status">
    <span class="icon" aria-hidden="true"><FolderPen size={20} strokeWidth={1.75} /></span>
    <span class="text">
      {#each renamed.slice(0, SHOWN) as r (r.from)}
        {@const [from, to] = newName(r)}
        <span
          ><b>{from}</b> is now <b>{to}</b>. {r.photos === 1 ? 'Its photo' : `Its ${photos(r.photos)}`} kept their stars and
          edits.</span
        >
      {/each}
      {#if renamed.length > SHOWN}<span class="dim small">And {n(renamed.length - SHOWN)} more folders.</span>{/if}
    </span>
    <button class="button" onclick={() => ok(renamedRead)}>OK</button>
  </div>
{:else if restoring}
  {@const lost = restoring.missing}
  <div class="notice" role="status">
    <span class="icon" aria-hidden="true"><Star size={20} strokeWidth={1.75} /></span>
    <span class="text">
      {#if lost === null}
        <span>Bringing back stars and edits</span>
        <span class="dim small">{n(restoring.found)} of {photos(restoring.photos)} so far</span>
      {:else}
        <span>{photos(restoring.found)} got their stars and edits back.</span>
        {#if lost.length}
          <span class="dim small"
            >{n(lost.length)} not found. Their stars and edits are still in the file.
            <button class="link" aria-expanded={listed} onclick={() => (listed = !listed)}
              >{listed ? 'Hide' : 'Which'}</button
            ></span
          >
          {#if listed}<ul class="lost small">{#each lost as p (p)}<li>{p}</li>{/each}</ul>{/if}
        {/if}
      {/if}
    </span>
    {#if lost !== null}<button class="button" onclick={() => ok(restoredRead)}>OK</button>{/if}
  </div>
{/if}

<style>
  .notice {
    position: fixed;
    left: 50%;
    bottom: calc(16px + env(safe-area-inset-bottom));
    transform: translateX(-50%);
    z-index: 59; /* under the saved-file notice, which goes by itself */
    width: min(480px, calc(100vw - 24px));
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 14px;
    border-radius: var(--radius-window);
    background: var(--card);
    --under: var(--card);
    color: var(--fg);
    box-shadow: var(--raised);
  }
  .icon {
    flex: none;
    display: grid;
    color: var(--accent);
  }
  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
    line-height: 1.35;
    overflow-wrap: anywhere;
  }
  b {
    font-weight: 600;
  }
  .small {
    font-size: 0.8rem;
  }
  .button {
    flex: none;
  }
  .link {
    color: var(--accent);
    font-weight: 600;
    padding: 4px;
  }
  .lost {
    margin: 0;
    padding: 0;
    list-style: none;
    max-height: 30dvh;
    overflow-y: auto;
    font-family: var(--font-mono);
  }
</style>
