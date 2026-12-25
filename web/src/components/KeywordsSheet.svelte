<!-- Keywords for a selection (D-66, option A): select mode's Keywords
     action opens it for every selected photo. Keywords on all of them are
     ordinary chips (x takes it off all); those on only some are dashed
     chips saying how many ("3/7"), and a tap puts it on all. A keyword
     typed here goes on all. Save sends the changes, each one undo step
     (Ctrl+Z, or the undo key); X leaves them behind. -->
<script lang="ts">
  import { keywordsOf, updatePhotos, type KeywordHolders } from '../lib/api';
  import { keywords as library, sameKeyword } from '../lib/keywords.svelte';
  import KeywordField from './KeywordField.svelte';
  import XMark from 'rx-ui/XMark.svelte';

  interface Props {
    /** A keyword went on (`added`) or came off these photos: for undo. */
    onchanged: (change: { path: string; added: boolean; ids: number[] }) => void;
  }
  let { onchanged }: Props = $props();

  let dialog: HTMLDialogElement;
  let field = $state<ReturnType<typeof KeywordField>>();
  /** The selected photos. */
  let ids = $state<number[]>([]);
  let holders = $state<KeywordHolders[]>([]);
  let loading = $state(false);
  let error = $state('');
  let saving = $state(false);
  /** What Save will send, in the order it was done. */
  let changes = $state<{ path: string; added: boolean; ids: number[] }[]>([]);

  const onAll = $derived(holders.filter((h) => h.ids.length >= ids.length).map((h) => h.path));
  const onSome = $derived(
    holders.filter((h) => h.ids.length < ids.length).map((h) => ({ path: h.path, n: h.ids.length })),
  );

  /** Open for these photos. */
  export async function show(selection: number[]): Promise<void> {
    if (dialog.open) return;
    ids = selection;
    holders = [];
    error = '';
    changes = [];
    loading = true;
    dialog.showModal();
    library.want();
    await reload();
    loading = false;
  }

  async function reload() {
    try {
      holders = await keywordsOf(ids);
    } catch (e) {
      error = `Could not load the keywords: ${e instanceof Error ? e.message : e}`;
    }
  }

  const holderOf = (path: string) => holders.find((h) => sameKeyword(h.path, path));

  /** Put `path` on every selected photo that lacks it. */
  function putOnAll(path: string) {
    const have = new Set(holderOf(path)?.ids ?? []);
    const to = ids.filter((id) => !have.has(id));
    if (!to.length) return;
    const h = holderOf(path);
    if (h) h.ids = [...ids];
    else holders = [...holders, { path, ids: [...ids] }];
    changes.push({ path, added: true, ids: to });
  }

  /** Take `path` off every selected photo that has it. */
  function takeOff(path: string) {
    const h = holderOf(path);
    if (!h) return;
    holders = holders.filter((x) => x !== h);
    changes.push({ path: h.path, added: false, ids: [...h.ids] });
  }

  /** Send the changes one after another, each its own undo step. One that
   *  fails stays, with those after it, for another Save. */
  async function save() {
    field?.commit(); // a keyword typed but not entered yet
    saving = true;
    error = '';
    try {
      while (changes.length) {
        const c = $state.snapshot(changes[0]);
        await updatePhotos(
          c.ids.map((id) => ({ id, ...(c.added ? { keywords_add: [c.path] } : { keywords_remove: [c.path] }) })),
        );
        changes.shift();
        onchanged(c);
      }
      dialog.close();
    } catch (e) {
      error = `Not saved: ${e instanceof Error ? e.message : e}`;
    } finally {
      saving = false;
      void library.refresh();
    }
  }
</script>

<dialog bind:this={dialog} aria-labelledby="keywords-title">
  <!-- A press here leaves the cursor in the field: losing it closes the
       suggestions, and the sheet, shrinking from the top, would take the
       buttons out from under the finger. -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="window-head" onmousedown={(e) => e.preventDefault()}>
    <button class="icon-btn flat" onclick={() => dialog.close()} title="Cancel" aria-label="Cancel"><XMark /></button>
    <h2 id="keywords-title">
      Keywords for {ids.length.toLocaleString()}
      {ids.length === 1 ? 'photo' : 'photos'}
    </h2>
    <button class="button primary" onclick={save} disabled={loading || saving}>Save</button>
  </div>
  <div class="body">
    {#if loading}
      <p class="dim small">Loading...</p>
    {:else}
      <KeywordField
        bind:this={field}
        keywords={onAll}
        some={onSome}
        of={ids.length}
        onadd={putOnAll}
        onall={putOnAll}
        onremove={takeOff}
      />
      {#if onSome.length}
        <p class="dim small">Dashed keywords are on some of them; tap one to put it on all.</p>
      {/if}
    {/if}
    {#if error}<p class="error small" role="alert">{error}</p>{/if}
  </div>
</dialog>

<style>
  .body {
    padding: var(--pad);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  p {
    margin: 0;
  }
  .dim {
    color: var(--fg-dim);
  }
  .small {
    font-size: 0.8rem;
  }
  .error {
    color: var(--danger);
  }
</style>
