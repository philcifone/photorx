<!-- Exclude a folder from the library (D-38): asked from the folder tree
     (a right click on a row, or press and hold on a phone). It
     confirms first, since it hides a whole folder; Settings lists the
     excluded folders to bring them back. -->
<script lang="ts">
  import AskWindow from 'rx-ui/AskWindow.svelte';
  import type { Folder } from '../lib/api';
  import { nameOf } from '../lib/tree';

  let { onconfirm }: { onconfirm: (folder: Folder) => Promise<void> } = $props();

  let ask: AskWindow;
  let folder = $state<Folder | null>(null);

  /** Ask about this folder. A second call while open is ignored (a long
   *  press and the context menu it raises can both ask). */
  export function show(f: Folder): void {
    folder = f;
    ask.show();
  }
</script>

<AskWindow
  bind:this={ask}
  title={`Exclude ${folder ? nameOf(folder.path) : ''}?`}
  keys={[{ name: 'Exclude', kind: 'primary', act: () => folder && onconfirm(folder) }]}
>
  {#if folder}
    <p class="path dim">{folder.path}</p>
    <p>
      Its {folder.total.toLocaleString()}
      {folder.total === 1 ? 'photo is' : 'photos are'} hidden, and photoRx stops reading it. Flags, stars and labels in
      it are kept. Include it again in Settings.
    </p>
  {/if}
</AskWindow>

<style>
  .path {
    font-family: var(--font-mono);
    font-size: 0.8rem;
    overflow-wrap: anywhere;
  }
</style>
