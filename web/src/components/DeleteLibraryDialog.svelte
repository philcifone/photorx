<!-- Delete a library from photoRx (D-42): its database and backups, never
     its photos. Asked from the Library card in Settings, for any library
     but the one in use. Wording Phil's (2026-12-01), lightly edited. -->
<script lang="ts">
  import type { SettingsView } from '../lib/api';

  type Library = { path: string; name: string };

  let { onconfirm }: { onconfirm: (library: Library) => Promise<SettingsView | void> } = $props();

  let dialog: HTMLDialogElement;
  let library = $state<Library | null>(null);
  let busy = $state(false);
  let error = $state('');

  /** Ask about this library. */
  export function show(l: Library): void {
    if (dialog.open) return;
    library = l;
    error = '';
    busy = false;
    dialog.showModal();
  }

  async function confirm() {
    if (!library) return;
    busy = true;
    error = '';
    try {
      await onconfirm(library);
      dialog.close();
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }
</script>

<dialog bind:this={dialog} aria-labelledby="delete-library-title">
  {#if library}
    <div class="body">
      <h2 id="delete-library-title">Delete {library.name}?</h2>
      <p class="mono dim small">{library.path}</p>
      <p>
        <strong>This does not delete your images.</strong> It deletes the database that holds all of your
        flags, stars, color labels and excluded folders for the images in this folder, and its backups.
      </p>
      <p>Are you sure you wish to delete it? This cannot be undone.</p>
      {#if error}
        <p class="error small" role="alert">{error}</p>
      {/if}
    </div>
    <div class="foot">
      <button class="button" onclick={() => dialog.close()}>Cancel</button>
      <button class="button danger" onclick={confirm} disabled={busy}>
        {busy ? 'Deleting...' : 'Delete'}
      </button>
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
  strong {
    font-weight: 600;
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
