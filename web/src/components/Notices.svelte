<!-- Everything photoRx has to say, on cards above the bottom bar (rx-ui's
     NoticeCard; docs/options/messages/). What failed, and what you should know,
     stays until OK; news goes by itself. On a page with no path, what you wait for
     is a card here too. -->
<script lang="ts">
  import { CircleCheck, Download, FolderOpen, FolderPen, Save, Star, Trash2, Unplug } from '@lucide/svelte';
  import ConfirmKeys from 'rx-ui/ConfirmKeys.svelte';
  import NoticeCard from 'rx-ui/NoticeCard.svelte';
  import NoticeDock from 'rx-ui/NoticeDock.svelte';
  import { app as editor } from '../editor/lib/app.svelte';
  import { layouts } from '../layouts/layouts.svelte';
  import { newName } from '../lib/adding';
  import { renamedRead, restoredRead, type Away, type Renamed, type Restoring } from '../lib/api';
  import { delivery, headline } from '../lib/saved.svelte';
  import { waits } from '../lib/waits.svelte';

  interface Props {
    away: Away | null;
    renamed: Renamed[];
    restoring: Restoring | null;
    /** On the folders and the grid: what is about the library is said there. */
    browsing: boolean;
    /** The editor is open: what it ran into is its photo's. */
    editing: boolean;
    /** The page has a path, which says what you are waiting for. */
    path: boolean;
    onread: () => void;
    /** The library's folder is somewhere else now. */
    onmoved: (a: Away) => void;
  }
  let { away, renamed, restoring, browsing, editing, path, onread, onmoved }: Props = $props();

  /** Pressed OK on this; the next time it is said again. */
  let heard = $state(false);
  $effect(() => {
    if (!away) heard = false;
  });
  let layoutHeard = $state('');
  $effect(() => {
    if (!layouts.error) layoutHeard = '';
  });

  let listed = $state(false);
  const SHOWN = 3;
  const n = (x: number) => x.toLocaleString();
  const photos = (x: number) => `${n(x)} ${x === 1 ? 'photo' : 'photos'}`;
  /** A home path shortened as a file manager shows it. */
  const tilde = (p: string) => p.replace(/^\/home\/[^/]+/, '~');

  function ok(read: () => Promise<unknown>) {
    listed = false;
    read().then(onread, () => {});
  }

  const editorWhy = $derived(editing && editor.error ? headline(editor.error) : null);
  const layoutWhy = $derived(layouts.open && layouts.error && layouts.error !== layoutHeard ? headline(layouts.error) : null);
  const ready = $derived(editing && !editor.viewing ? editor.ready : null);
  const wait = $derived(path ? null : waits.said);
  // Something new to say is drawn over a window opened since.
  const raise = $derived([delivery.notice?.n, delivery.troubles.length, editorWhy?.title, layoutWhy?.title, ready?.name].join());
</script>

<NoticeDock over="[data-foot]" {raise}>
  {#if browsing}
    {#if away && !heard}
      {@render missing(away)}
    {:else if renamed.length}
      <NoticeCard kind="read" Icon={FolderPen} onok={() => ok(renamedRead)}>
        {#each renamed.slice(0, SHOWN) as r (r.from)}
          {@render moved(r, newName(r))}
        {/each}
        {#if renamed.length > SHOWN}<span class="small">And {n(renamed.length - SHOWN)} more folders.</span>{/if}
      </NoticeCard>
    {:else if restoring}
      {@render marks(restoring, restoring.missing)}
    {/if}
  {/if}
  {#if layoutWhy}
    <NoticeCard kind="bad" {...layoutWhy} onok={() => (layoutHeard = layouts.error)} />
  {/if}
  {#if editorWhy}
    <NoticeCard kind="bad" {...editorWhy} onok={() => editor.dismissError()} />
  {/if}
  {#each delivery.troubles as t (t.n)}
    <NoticeCard kind="bad" title={t.name} detail={t.detail} onok={() => delivery.heard(t.n)} />
  {/each}
  {#if ready}
    <NoticeCard kind="read" Icon={CircleCheck} title="{ready.name} is ready">
      {#snippet keys()}
        <ConfirmKeys title="Discard" Icon={Trash2} choices={[{ name: 'Discard', title: 'Let the finished file go', act: () => (editor.ready = null) }]} />
        <button class="button primary" onclick={() => editor.share()}><Save size={18} strokeWidth={2} />Save</button>
      {/snippet}
    </NoticeCard>
  {/if}
  {#if delivery.notice}
    {@render news(delivery.notice)}
  {/if}
  {#if wait}<NoticeCard kind="wait" title={wait.words} part={wait.part} />{/if}
</NoticeDock>

{#snippet news(s: NonNullable<typeof delivery.notice>)}
  <NoticeCard
    Icon={s.kind === 'downloading' ? Download : CircleCheck}
    title={s.name}
    detail={s.path ? tilde(s.detail) : s.detail}
    action={s.path ? { name: 'Show in folder', Icon: FolderOpen, act: () => s.path && delivery.showInFolder(s.path) } : undefined}
    ongone={() => delivery.dismiss(s.n)}
  />
{/snippet}

{#snippet missing(a: Away)}
  <NoticeCard kind="read" Icon={Unplug} onok={() => (heard = true)}>
    <span>{a.drive ? 'External drive' : 'Library'} <b>{a.drive ?? a.name}</b> not found.</span>
    <span class="small">Ensure your disk is plugged in and mounted.</span>
    {#if !a.pinned}
      <span class="small">Did you move it? <button class="link" onclick={() => onmoved(a)}>Find it</button></span>
    {/if}
  </NoticeCard>
{/snippet}

{#snippet moved(r: Renamed, [from, to]: [string, string])}
  <span><b>{from}</b> is now <b>{to}</b>. {r.photos === 1 ? 'Its photo' : `Its ${photos(r.photos)}`} kept their stars and edits.</span>
{/snippet}

{#snippet marks(r: Restoring, lost: string[] | null)}
  {#if lost === null}
    <NoticeCard
      kind="wait"
      Icon={Star}
      title="Bringing back stars and edits"
      detail="{n(r.found)} of {photos(r.photos)} so far"
      part={r.photos ? r.found / r.photos : null}
    />
  {:else}
    <NoticeCard kind="read" Icon={Star} onok={() => ok(restoredRead)}>
      <span>{photos(r.found)} got their stars and edits back.</span>
      {#if lost.length}
        <span class="small">
          {n(lost.length)} not found. Their stars and edits are still in the file.
          <button class="link" aria-expanded={listed} onclick={() => (listed = !listed)}>{listed ? 'Hide' : 'Which'}</button>
        </span>
        {#if listed}<ul class="small">{#each lost as p (p)}<li>{p}</li>{/each}</ul>{/if}
      {/if}
    </NoticeCard>
  {/if}
{/snippet}

<style>
  b {
    font-weight: 600;
  }
  .small {
    font-size: 0.85rem;
  }
  .link {
    color: var(--accent);
    font-weight: 600;
    padding: 4px;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    font-family: var(--font-mono);
  }
</style>
