<!-- RX-UI: an on/off switch as the steps' cards have it (StepCard): a key lying on
     its side, its LED lit while it is on. -->
<script lang="ts">
  let { on, label, title, disabled = false, onclick }: { on: boolean; label: string; title?: string; disabled?: boolean; onclick: () => void } = $props();
</script>

<!-- The label is a bigger target than the key looks. -->
<label {title}>
  <button class={['raised hk', { lit: on }]} role="switch" aria-checked={on} aria-label={label} {disabled} {onclick}><i></i></button>
</label>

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

  .hk {
    display: grid;
    place-items: center;
    width: 44px;
    height: 26px;
    min-width: 0;
    min-height: 0;
    padding: 0;
  }

  .hk:disabled {
    opacity: 0.45;
  }

  i {
    width: 20px;
    height: 4px;
    border-radius: 2px;
    background: color-mix(in srgb, var(--fg) 24%, transparent);
    transition:
      background 0.1s,
      box-shadow 0.1s;
  }

  .lit i {
    background: var(--accent);
    box-shadow: 0 0 6px 1px var(--accent);
  }
</style>
