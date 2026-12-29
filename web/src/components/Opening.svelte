<!-- Over everything while photoRx starts again with another library: nothing
     done on the page now could be meant for that one. -->
<script lang="ts">
  let { name }: { name: string } = $props();
</script>

<dialog
  {@attach (d) => (d as HTMLDialogElement).showModal()}
  aria-label={`Opening ${name}`}
  oncancel={(e) => e.preventDefault()}
>
  <p role="status">Opening <b>{name}</b></p>
</dialog>

<style>
  p {
    margin: 0;
    padding: 18px 24px;
    text-align: center;
    overflow-wrap: anywhere;
  }
  b {
    font-weight: 600;
  }
</style>
