<!-- Exclude a folder from the library (D-38): asked from the folder tree
     (a right click on a row, or press and hold on a phone). It
     confirms first, since it hides a whole folder; Settings lists the
     excluded folders to bring them back. Wording is a draft for Phil. -->
<script lang="ts">
  import type { Folder } from '../lib/api';
  import XMark from 'rx-ui/XMark.svelte';
  import { lower } from '../lib/rise';
  import { nameOf } from '../lib/tree';

  let { onconfirm }: { onconfirm: (folder: Folder) => Promise<void> } = $props();

  let dialog: HTMLDialogElement;
  let folder = $state<Folder | null>(null);
  let busy = $state(false);
  let error = $state('');

  /** Ask about this folder. A second call while open is ignored (a long
   *  press and the context menu it raises can both ask). */
  export function show(f: Folder): void {
    if (dialog.open) return;
    folder = f;
    error = '';
    busy = false;
    dialog.showModal();
  }

  async function confirm() {
    if (!folder) return;
    busy = true;
    error = '';
    try {
      await onconfirm(folder);
      void lower(dialog);
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }
</script>

<dialog
  bind:this={dialog}
  class="rises"
  aria-labelledby="exclude-title"
  oncancel={(e) => {
    e.preventDefault(); // Escape, and Android's Back: down first
    void lower(dialog);
  }}
>
  {#if folder}
    <div class="window-head">
      <button class="icon-btn flat" onclick={() => lower(dialog)} title="Cancel" aria-label="Cancel"><XMark /></button>
      <h2 id="exclude-title">Exclude {nameOf(folder.path)}?</h2>
      <button class="button primary" onclick={confirm} disabled={busy}>Exclude</button>
    </div>
    <div class="body">
      <p class="mono dim small">{folder.path}</p>
      <p>
        Its {folder.total.toLocaleString()}
        {folder.total === 1 ? 'photo is' : 'photos are'} hidden, and photoRx stops reading it. Flags,
        stars and labels in it are kept. Include it again in Settings.
      </p>
      {#if error}
        <p class="error small" role="alert">{error}</p>
      {/if}
    </div>
  {/if}
</dialog>

<style>
  .body {
    padding: var(--pad);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  p {
    margin: 0;
    line-height: 1.4;
  }
  .mono {
    font-family: var(--font-mono);
    overflow-wrap: anywhere;
  }
  .small {
    font-size: 0.8rem;
  }
  .error {
    color: var(--danger);
  }
</style>
