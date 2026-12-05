<!-- Keywords for a selection (D-66, option A): select mode's Keywords
     action opens it for every selected photo. Keywords on all of them are
     ordinary chips (x takes it off all); those on only some are dashed
     chips saying how many ("3/7"), and a tap puts it on all. A keyword
     typed here goes on all. Each change saves at once and is one undo
     step (Ctrl+Z, or the undo key, once the sheet is closed). -->
<script lang="ts">
  import { keywordsOf, updatePhotos, type KeywordHolders } from '../lib/api';
  import { keywords as library, sameKeyword } from '../lib/keywords.svelte';
  import KeywordField from './KeywordField.svelte';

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
  async function putOnAll(path: string) {
    const have = new Set(holderOf(path)?.ids ?? []);
    const to = ids.filter((id) => !have.has(id));
    if (!to.length) return;
    // On screen at once; the server's answer replaces it.
    const h = holderOf(path);
    if (h) h.ids = [...ids];
    else holders = [...holders, { path, ids: [...ids] }];
    await save(path, true, to);
  }

  /** Take `path` off every selected photo that has it. */
  async function takeOff(path: string) {
    const h = holderOf(path);
    if (!h) return;
    holders = holders.filter((x) => x !== h);
    await save(h.path, false, h.ids);
  }

  async function save(path: string, added: boolean, to: number[]) {
    error = '';
    try {
      await updatePhotos(to.map((id) => ({ id, ...(added ? { keywords_add: [path] } : { keywords_remove: [path] }) })));
      onchanged({ path, added, ids: to });
      void library.refresh();
    } catch (e) {
      error = `Not saved: ${e instanceof Error ? e.message : e}`;
    }
    await reload();
  }
</script>

<dialog bind:this={dialog} aria-labelledby="keywords-title">
  <div class="body">
    <h2 id="keywords-title">
      Keywords for {ids.length.toLocaleString()}
      {ids.length === 1 ? 'photo' : 'photos'}
    </h2>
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
  <div class="foot">
    <button class="button primary" onclick={() => dialog.close()}>Done</button>
  </div>
</dialog>

<style>
  .body {
    padding: var(--pad);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  h2 {
    font-size: 1.2rem;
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
  .foot {
    display: flex;
    justify-content: flex-end;
    padding: 10px var(--pad);
    border-top: var(--hairline);
  }
</style>
