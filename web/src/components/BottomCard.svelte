<!-- News in a window that is open: `say` shows it on the card all news has (rx-ui's
     NoticeCard). It goes in the window that has something to say: over an open
     window, the page under it is inert, and the app's own cards with it. -->
<script lang="ts">
  import { Info } from '@lucide/svelte';
  import NoticeCard from 'rx-ui/NoticeCard.svelte';
  import NoticeDock from 'rx-ui/NoticeDock.svelte';

  let message = $state('');

  /** Show this, in place of what is there. */
  export function say(text: string): void {
    message = text;
  }

  export function hide(): void {
    message = '';
  }
</script>

<NoticeDock raise={message}>
  {#if message}<NoticeCard Icon={Info} title={message} ongone={hide} />{/if}
</NoticeDock>
