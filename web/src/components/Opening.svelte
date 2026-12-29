<!-- Over everything while photoRx starts again with another library: nothing
     done on the page now could be meant for that one. -->
<script lang="ts">
  let { name }: { name: string } = $props();
</script>

<dialog
  class="bottom-card"
  {@attach (d) => (d as HTMLDialogElement).showModal()}
  aria-label={`Opening ${name}`}
  oncancel={(e) => e.preventDefault()}
>
  <span role="status">Opening <b>{name}</b></span>
</dialog>

<style>
  b {
    font-weight: 600;
  }
</style>
