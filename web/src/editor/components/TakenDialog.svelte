<!-- Saving onto a name that is taken (D-93): Replace, Keep both or Cancel.
     Replace writes over the file (and the setlist beside it), and is offered only
     where the file is photoRx's own export, unchanged since (D-54); Keep both saves
     under the next free -1, -2, ...; Cancel saves nothing. -->
<script lang="ts">
  import AskWindow from 'rx-ui/AskWindow.svelte';
  import { app } from '../lib/app.svelte';

  let question: AskWindow;
  const ask = $derived(app.askTaken);

  $effect(() => {
    if (ask) question.show();
  });
</script>

<AskWindow
  bind:this={question}
  title={`${ask?.file || 'That name'} already exists`}
  oncancel={() => ask?.answer(null)}
  keys={[
    { name: 'Keep both', kind: ask?.replaceable ? 'plain' : 'primary', act: () => ask?.answer('keep_both') },
    ...(ask?.replaceable ? [{ name: 'Replace', kind: 'primary' as const, act: () => ask.answer('replace') }] : []),
  ]}
>
  {#if !ask?.replaceable}
    <p>photoRx writes over only files it exported itself, unchanged since. Keep both saves under the next free name.</p>
  {:else if ask.project}
    <p>Replace it with these jams, or keep both under the next free name. The photo inside the project stays as it is.</p>
  {:else}
    <p>Replace it with this export, or keep both under the next free name.</p>
  {/if}
</AskWindow>
