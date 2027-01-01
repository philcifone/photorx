<!-- Take a library off the list, or forget one that was taken off (SPEC
     3.7). Neither touches its photos. Asked from the Library card in
     Settings. -->
<script lang="ts">
  import AskWindow from 'rx-ui/AskWindow.svelte';

  type Library = { path: string; name: string };
  type Kind = 'remove' | 'forget';

  let { onconfirm }: { onconfirm: (kind: Kind, library: Library) => Promise<unknown> } = $props();

  let ask: AskWindow;
  let library = $state<Library | null>(null);
  let kind = $state<Kind>('remove');
  const verb = $derived(kind === 'forget' ? 'Forget' : 'Remove');

  /** Ask about this library. */
  export function show(what: Kind, l: Library): void {
    kind = what;
    library = l;
    ask.show();
  }
</script>

<AskWindow
  bind:this={ask}
  title={`${verb} ${library?.name ?? ''}?`}
  keys={[{ name: verb, kind: kind === 'forget' ? 'danger' : 'primary', act: () => library && onconfirm(kind, library) }]}
>
  {#if library}
    <p class="path dim">{library.path}</p>
    {#if kind === 'remove'}
      <p>
        It leaves your list. Your photos stay where they are, and photoRx keeps their stars, flags and edits. Add the
        folder again and they are back.
      </p>
    {:else}
      <p>photoRx deletes its stars, flags, keywords and edits. <strong>Your photos are not touched.</strong></p>
      <p>First it saves them all in one small file. Give that file back to photoRx, and they return.</p>
    {/if}
  {/if}
</AskWindow>

<style>
  strong {
    font-weight: 600;
  }
  .path {
    font-family: var(--font-mono);
    font-size: 0.8rem;
    overflow-wrap: anywhere;
  }
</style>
