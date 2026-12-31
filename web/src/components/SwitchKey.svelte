<!-- RX-UI: rx-ui's own SwitchKey, from its next tag: then this file goes, and the
     imports name rx-ui. -->
<script lang="ts">
  // On or off, as a hardware key lying on its side: its light is lit while the
  // thing is on. For a step, a group, what lies on the canvas, and every setting.
  // The size of a switch; room for a finger around it is the row's, which a <label>
  // round both gives.
  interface Props {
    on: boolean;
    /** What it switches, for a screen reader: "Group enabled". */
    label: string;
    title?: string;
    disabled?: boolean;
    onclick: () => void;
  }
  let { on, label, title, disabled = false, onclick }: Props = $props();
</script>

<button class={['raised hk', { lit: on }]} role="switch" aria-checked={on} aria-label={label} {title} {disabled} {onclick}><i class="led"></i></button>

<style>
  .hk {
    flex: none;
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
    cursor: default;
  }

  .led {
    width: 20px;
    height: 4px;
    border-radius: 2px;
    background: color-mix(in srgb, var(--fg) 24%, transparent);
    transition:
      background 0.1s,
      box-shadow 0.1s;
  }

  .lit .led {
    background: var(--accent);
    box-shadow: 0 0 6px 1px var(--accent);
  }
</style>
