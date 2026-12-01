<!-- Exclude a folder from the library (D-38): asked from the folder tree
     (the eye on a row on hover, or press and hold on a phone). It
     confirms first, since it hides a whole folder; Settings lists the
     excluded folders to bring them back. Wording is a draft for Phil. -->
<script lang="ts">
  import type { Folder } from '../lib/api';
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
      dialog.close();
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }
</script>

<dialog bind:this={dialog} aria-labelledby="exclude-title">
  {#if folder}
    <div class="body">
      <h2 id="exclude-title">Exclude {nameOf(folder.path)}?</h2>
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
    <div class="foot">
      <button class="button" onclick={() => dialog.close()}>Cancel</button>
      <button class="button primary" onclick={confirm} disabled={busy}>Exclude</button>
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
  h2 {
    font-size: 1.2rem;
    overflow-wrap: anywhere;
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
  .foot {
    display: flex;
    justify-content: flex-end;
    gap: 10px;
    padding: 10px var(--pad);
    border-top: var(--hairline);
  }
</style>
