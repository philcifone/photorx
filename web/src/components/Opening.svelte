<!-- Over everything while photoRx starts again with another library: nothing
     done on the page now could be meant for that one. -->
<script lang="ts">
  import NoticeCard from 'rx-ui/NoticeCard.svelte';

  let { name }: { name: string } = $props();
</script>

<dialog
  {@attach (d) => (d as HTMLDialogElement).showModal()}
  aria-label={`Opening ${name}`}
  oncancel={(e) => e.preventDefault()}
>
  <NoticeCard kind="wait" title={`Opening ${name}`} />
</dialog>

<style>
  dialog {
    width: min(480px, calc(100vw - 24px));
    margin: auto auto calc(12px + env(safe-area-inset-bottom));
    padding: 0;
    background: none;
    box-shadow: none;
    overflow: visible;
  }
</style>
