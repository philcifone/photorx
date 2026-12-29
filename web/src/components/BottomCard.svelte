<!-- A short message on a card that slides up from the bottom edge, and back
     down by itself, or at a tap. `say` shows one. It goes in the window that
     has something to say: over an open window, the page under it is inert.
     Its look is .bottom-card (app.css), as the Opening card's. -->
<script lang="ts">
  import { prefersReducedMotion } from 'svelte/motion';
  import { fly } from 'svelte/transition';

  const STAY_MS = 4000;
  const LEAVE_MS = 240;

  let message = $state('');
  let timer: ReturnType<typeof setTimeout> | undefined;

  /** Show this, in place of what is there. */
  export function say(text: string): void {
    clearTimeout(timer);
    message = text;
    timer = setTimeout(hide, STAY_MS);
  }

  export function hide(): void {
    clearTimeout(timer);
    message = '';
  }

  $effect(() => () => clearTimeout(timer));
</script>

<!-- The status is always there, so a screen reader hears what comes into it. -->
<div role="status">
  {#if message}
    <!-- A popover is drawn over an open window. -->
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div
      class="bottom-card"
      popover="manual"
      {@attach (el) => (el as HTMLElement).showPopover()}
      out:fly={{ y: '100%', opacity: 1, duration: prefersReducedMotion.current ? 0 : LEAVE_MS }}
      onclick={hide}
    >
      {message}
    </div>
  {/if}
</div>
