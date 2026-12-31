<!-- The switch key with a finger's room round it, for a card's header and a line with
     no <label> of its own. -->
<script lang="ts">
  import type { ComponentProps } from 'svelte';
  import SwitchKey from '../components/SwitchKey.svelte';

  let { title, ...key }: ComponentProps<typeof SwitchKey> = $props();
</script>

<label {title}><SwitchKey {...key} /></label>

<style>
  label {
    position: relative;
    z-index: 1; /* over a card's name, whose press covers the whole header */
    flex: none;
    display: grid;
    place-items: center;
    min-height: 44px;
    margin-right: -6px;
    padding: 0 6px;
    cursor: pointer;
  }
</style>
