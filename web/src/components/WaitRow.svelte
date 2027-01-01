<!-- The path's place under the top bar while you wait for something: what photoRx
     is doing, and an X that asks, where it can be stopped. The line under it says
     how far along it is (WorkingLine.svelte). The path comes back after. -->
<script lang="ts">
  import ConfirmKeys from 'rx-ui/ConfirmKeys.svelte';
  import XMark from 'rx-ui/XMark.svelte';
  import type { Wait } from '../lib/waits.svelte';

  let { wait }: { wait: Wait } = $props();
</script>

<!-- .breadcrumbs: the row it stands in, whose height the page makes room for. -->
<div class="breadcrumbs" role="status">
  <span class="what">{wait.words}</span>
  {#if wait.part != null}<span class="part">{Math.round(100 * wait.part)}%</span>{/if}
  {#if wait.stop}
    <ConfirmKeys flat title={wait.stop.name} Icon={XMark} choices={[wait.stop]} />
  {/if}
</div>

<style>
  .breadcrumbs {
    display: flex;
    align-items: center;
    gap: 10px;
    height: var(--crumbs-h);
    padding: 4px 6px 0 16px;
    border-bottom: 1px solid var(--line);
    background: var(--card);
    --under: var(--card);
    box-shadow: var(--cast);
    font-family: var(--font);
    font-size: 0.9rem;
  }
  .what {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .part {
    flex: none;
    margin-right: 10px;
    color: var(--fg-dim);
    font-variant-numeric: tabular-nums;
  }
  /* As high as the row, and as wide as a finger. */
  .breadcrumbs :global(button) {
    min-height: 28px;
    height: 28px;
    margin-right: 0;
  }
  .breadcrumbs :global(.icon-btn) {
    min-width: 44px;
  }
</style>
