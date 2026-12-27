<!-- The library's keywords (D-66, question 3): opened from the filter
     row's Keyword key. A tap on one shows only the photos with it, or with
     one under it (`travel` shows `travel/dc` too). Each row can also be
     renamed (onto a keyword that exists: a merge, said before it is done)
     or deleted (asked first; it comes off every photo). A keyword is
     listed under its parents, indented, as the tree its `/`s make. -->
<script lang="ts">
  import ConfirmKeys from 'rx-ui/ConfirmKeys.svelte';
  import { Pencil, Trash2 } from '@lucide/svelte';
  import { deleteKeyword, renameKeyword } from '../lib/api';
  import { cleanKeyword, fold, keywords as library, sameKeyword } from '../lib/keywords.svelte';

  import XMark from 'rx-ui/XMark.svelte';

  interface Props {
    /** The keyword the filter shows, if any. */
    current?: string;
    /** Filter by this keyword, or by none. */
    onpick: (path: string | null) => void;
    /** Renamed (or merged): the filter may need to follow. */
    onrenamed: (from: string, to: string) => void;
    ondeleted: (path: string) => void;
  }
  let { current, onpick, onrenamed, ondeleted }: Props = $props();

  let dialog: HTMLDialogElement;
  let search = $state('');
  /** The row being renamed, and what is typed for it. */
  let renaming = $state<string | null>(null);
  let newName = $state('');
  /** The row asking whether to delete. */
  let deleting = $state<string | null>(null);
  let busy = $state(false);
  let error = $state('');

  export function show(): void {
    if (dialog.open) return;
    search = '';
    renaming = deleting = null;
    error = '';
    dialog.showModal();
    void library.refresh();
  }

  interface Row {
    path: string;
    leaf: string;
    depth: number;
    /** Photos with this keyword itself; null for a parent only implied by
     *  its children's paths. */
    count: number | null;
  }

  /** Every keyword with its implied parents, sorted as a tree. */
  const rows = $derived.by((): Row[] => {
    const by = new Map<string, Row>();
    for (const k of library.list) {
      const levels = k.path.split('/');
      for (let i = 1; i <= levels.length; i++) {
        const path = levels.slice(0, i).join('/');
        const key = fold(path);
        const own = i === levels.length;
        const have = by.get(key);
        if (!have) by.set(key, { path, leaf: levels[i - 1], depth: i - 1, count: own ? k.count : null });
        else if (own) have.count = k.count;
      }
    }
    // Sorting on the folded path with `/` as the lowest character keeps
    // each keyword's children right after it.
    const sortKey = (p: string) => fold(p).replaceAll('/', '\u0001');
    return [...by.values()].sort((a, b) => (sortKey(a.path) < sortKey(b.path) ? -1 : 1));
  });

  const shown = $derived.by(() => {
    const t = fold(search.trim());
    return t ? rows.filter((r) => fold(r.path).includes(t)) : rows;
  });

  function pick(path: string | null) {
    onpick(path);
    dialog.close();
  }

  function startRename(path: string) {
    deleting = null;
    renaming = path;
    newName = path;
    error = '';
  }

  /** What a rename would do: null if nothing, else whether it merges. */
  const renameTo = $derived.by(() => {
    if (renaming === null) return null;
    const to = cleanKeyword(newName);
    if (!to || to === renaming) return null;
    const merges = !sameKeyword(to, renaming) && rows.some((r) => r.count !== null && sameKeyword(r.path, to));
    return { to, merges };
  });

  async function rename() {
    if (renaming === null || !renameTo) return;
    const from = renaming;
    busy = true;
    error = '';
    try {
      await renameKeyword(from, renameTo.to);
      onrenamed(from, renameTo.to);
      renaming = null;
      await library.refresh();
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }

  async function remove(path: string) {
    busy = true;
    error = '';
    try {
      await deleteKeyword(path);
      ondeleted(path);
      deleting = null;
      await library.refresh();
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }

  /** Keys in the rename field: Enter renames, Escape leaves it (not the sheet). */
  function renameKey(e: KeyboardEvent) {
    if (e.key === 'Enter') {
      e.preventDefault();
      void rename();
    } else if (e.key === 'Escape') {
      e.preventDefault();
      renaming = null;
    }
  }
</script>

<dialog bind:this={dialog} aria-labelledby="keywordlist-title">
  <div class="window-head closes">
    <h2 id="keywordlist-title">Keywords</h2>
    <button class="icon-btn flat" onclick={() => dialog.close()} title="Close" aria-label="Close"><XMark /></button>
  </div>
  <div class="head lip">
    <input
      class="search"
      type="search"
      bind:value={search}
      placeholder="Find a keyword"
      aria-label="Find a keyword"
      autocomplete="off"
      autocapitalize="off"
      spellcheck="false"
    />
  </div>
  <ul class="list scroll-well">
    {#if !search}
      <li>
        <button class="row-pick" class:on={!current} onclick={() => pick(null)}>
          <span class="name any">Any keyword</span>
        </button>
      </li>
    {/if}
    {#each shown as r (fold(r.path))}
      <li style:--depth={search ? 0 : r.depth}>
        {#if renaming === r.path}
          <div class="edit">
            <!-- svelte-ignore a11y_autofocus -->
            <input
              type="text"
              bind:value={newName}
              aria-label="New name for {r.path}"
              autocomplete="off"
              autocapitalize="off"
              spellcheck="false"
              autofocus
              onkeydown={renameKey}
            />
            <p class="dim small">
              {#if renameTo?.merges}
                Merges into {renameTo.to}: its photos and {r.path}'s become one keyword.
              {:else}
                Its photos{r.count === null ? '' : ` (${r.count})`} and the keywords under it follow. Use / for a level.
              {/if}
            </p>
            <div class="actions">
              <button class="button" onclick={() => (renaming = null)}>Cancel</button>
              <button class="button primary" disabled={!renameTo || busy} onclick={rename}>
                {renameTo?.merges ? 'Merge' : 'Rename'}
              </button>
            </div>
          </div>
        {:else}
          <div class="row">
            <button
              class="row-pick"
              class:on={!!current && sameKeyword(current, r.path)}
              onclick={() => pick(r.path)}
              title="Show photos with {r.path}{r.depth || rows.some((x) => x.depth > 0) ? ' or under it' : ''}"
            >
              <span class="name">{search ? r.path : r.leaf}</span>
              {#if r.count !== null}<span class="count">{r.count.toLocaleString()}</span>{/if}
            </button>
            {#if deleting !== r.path}
              <button class="icon" onclick={() => startRename(r.path)} aria-label="Rename {r.path}" title="Rename">
                <Pencil size={15} strokeWidth={1.75} />
              </button>
            {/if}
            <ConfirmKeys
              bind:asking={() => deleting === r.path, (on) => (deleting = on ? r.path : deleting === r.path ? null : deleting)}
              title="Delete {r.path}"
              Icon={Trash2}
              choices={[{ name: 'Delete keyword', title: 'It and the keywords under it come off every photo', act: () => remove(r.path) }]}
            >
              {#snippet key(ask)}
                <button
                  class="icon"
                  disabled={busy}
                  onclick={() => {
                    renaming = null;
                    ask();
                  }}
                  aria-label="Delete {r.path}"
                  title="Delete"
                >
                  <Trash2 size={15} strokeWidth={1.75} />
                </button>
              {/snippet}
            </ConfirmKeys>
          </div>
          {#if deleting === r.path}
            <p class="dim small">It and the keywords under it come off every photo. The photos' files are not touched.</p>
          {/if}
        {/if}
      </li>
    {:else}
      <li class="dim small empty">
        {search ? 'No keyword matches.' : 'No keywords yet. Add them in the info panel (K) or in select mode.'}
      </li>
    {/each}
  </ul>
  {#if error}<p class="error small" role="alert">{error}</p>{/if}
</dialog>

<style>
  dialog {
    display: none;
    flex-direction: column;
  }
  dialog[open] {
    display: flex;
  }
  .head {
    padding: var(--pad) var(--pad) 10px;
    position: relative; /* its shade falls over the body (depth.css's .lip) */
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .search {
    width: 100%;
    padding: 7px 10px;
    border-radius: 8px;
    border: none;
    color: var(--fg);
    font: inherit;
  }
  .list {
    list-style: none;
    margin: 0;
    padding: 8px;
    overflow-y: auto;
    min-height: 0;
    flex: 1;
  }
  li {
    padding-left: calc(var(--depth, 0) * 16px);
  }
  .row {
    display: flex;
    align-items: center;
  }
  .row-pick {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: baseline;
    gap: 8px;
    padding: 8px;
    border-radius: 8px;
    text-align: left;
  }
  .row-pick:hover {
    background: var(--fill-strong);
  }
  .row-pick.on {
    background: var(--accent-soft);
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .any {
    color: var(--fg-dim);
  }
  .count {
    margin-left: auto;
    color: var(--fg-dim);
    font-size: 0.8rem;
    font-variant-numeric: tabular-nums;
  }
  .icon {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border-radius: 8px;
    color: var(--fg-dim);
  }
  .icon:hover {
    color: var(--fg);
    background: var(--fill-strong);
  }
  .edit {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px;
    border-radius: 8px;
    background: var(--fill);
  }
  .edit input {
    width: 100%;
    padding: 6px 8px;
    border-radius: 8px;
    border: none;
    color: var(--fg);
    font: inherit;
  }
  .edit p {
    margin: 0;
  }
  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
  .dim {
    color: var(--fg-dim);
  }
  .small {
    font-size: 0.8rem;
  }
  .empty {
    padding: 12px 8px;
  }
  .error {
    margin: 0 var(--pad) 8px;
    color: var(--danger);
  }
  /* iPhones zoom into fields under 16px (see MetaFields). */
  @media (pointer: coarse) {
    .search,
    .edit input {
      font-size: 16px;
    }
    .icon {
      width: 40px;
      height: 40px;
    }
  }
</style>
