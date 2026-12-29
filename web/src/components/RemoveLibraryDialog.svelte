<!-- Take a library off the list, or forget one that was taken off (SPEC
     3.7). Neither touches its photos. Asked from the Library card in
     Settings; the wording is a draft for Phil. -->
<script lang="ts">
  import XMark from 'rx-ui/XMark.svelte';

  type Library = { path: string; name: string };
  type Kind = 'remove' | 'forget';

  let { onconfirm }: { onconfirm: (kind: Kind, library: Library) => Promise<unknown> } = $props();

  let dialog: HTMLDialogElement;
  let library = $state<Library | null>(null);
  let kind = $state<Kind>('remove');
  let busy = $state(false);
  let error = $state('');
  const verb = $derived(kind === 'forget' ? 'Forget' : 'Remove');

  /** Ask about this library. */
  export function show(what: Kind, l: Library): void {
    if (dialog.open) return;
    kind = what;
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
      await onconfirm(kind, library);
      dialog.close();
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }
</script>

<dialog bind:this={dialog} aria-labelledby="remove-library-title">
  {#if library}
    <div class="window-head">
      <button class="icon-btn flat" onclick={() => dialog.close()} title="Cancel" aria-label="Cancel"><XMark /></button>
      <h2 id="remove-library-title">{verb} {library.name}?</h2>
      <button class={['button', kind === 'forget' ? 'danger' : 'primary']} onclick={confirm} disabled={busy}
        >{verb}</button
      >
    </div>
    <div class="body">
      <p class="mono dim small">{library.path}</p>
      {#if kind === 'remove'}
        <p>
          It leaves your list. Your photos stay where they are, and photoRx keeps their stars, flags and edits. Add the
          folder again and they are back.
        </p>
      {:else}
        <p>photoRx deletes its stars, flags, keywords and edits. <strong>Your photos are not touched.</strong></p>
        <p>First it saves them all in one small file. Give that file back to photoRx, and they return.</p>
      {/if}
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
</style>
