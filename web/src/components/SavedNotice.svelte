<!-- RX-UI: the saved-file notice, also in glitchRx, drifted. -->
<!-- photoRx 0.14.0 (D-74; options page 3, A): where a download went. A
     short notice at the bottom of the window: in the desktop app, the
     file's name and folder with Show in folder; in a browser, that the
     download started. It leaves after a few seconds, or stays while the
     pointer is on it. -->
<script lang="ts">
  import { CircleCheck, Download, FolderOpen, Info, TriangleAlert, X } from '@lucide/svelte';
  import { delivery } from '../lib/saved.svelte';

  const STAY_MS = 6000;
  let hovering = $state(false);

  // Each new notice starts the clock again; hovering holds it.
  $effect(() => {
    const n = delivery.notice;
    if (!n || hovering) return;
    const t = setTimeout(() => {
      if (delivery.notice?.n === n.n) delivery.dismiss();
    }, n.kind === 'failed' || n.kind === 'edit' ? STAY_MS * 2 : STAY_MS);
    return () => clearTimeout(t);
  });

  /** A home path shortened as a file manager shows it. */
  const tilde = (p: string) => p.replace(/^\/home\/[^/]+/, '~');
</script>

{#if delivery.notice}
  {@const n = delivery.notice}
  <div
    class="notice"
    class:failed={n.kind === 'failed' || n.kind === 'edit'}
    role="status"
    aria-live="polite"
    onpointerenter={() => (hovering = true)}
    onpointerleave={() => (hovering = false)}
  >
    <span class="icon" aria-hidden="true">
      {#if n.kind === 'saved'}
        <CircleCheck size={20} strokeWidth={1.75} />
      {:else if n.kind === 'downloading'}
        <Download size={20} strokeWidth={1.75} />
      {:else if n.kind === 'note'}
        <Info size={20} strokeWidth={1.75} />
      {:else}
        <TriangleAlert size={20} strokeWidth={1.75} />
      {/if}
    </span>
    <span class="text">
      <span>
        {#if n.kind === 'saved'}Saved <b class="name">{n.name}</b>
        {:else if n.kind === 'downloading'}Downloading <b class="name">{n.name}</b>
        {:else if n.kind === 'edit' || n.kind === 'note'}{n.name}
        {:else}Could not save{n.name ? ` ${n.name}` : ''}{/if}
      </span>
      <span class="dim small">{n.kind === 'saved' ? tilde(n.detail) : n.detail}</span>
    </span>
    {#if n.path}
      <button class="action" onclick={() => n.path && delivery.showInFolder(n.path)}>
        <FolderOpen size={17} strokeWidth={1.75} />Show in folder
      </button>
    {/if}
    <button class="icon-btn flat close" onclick={() => delivery.dismiss()} aria-label="Close" title="Close">
      <X size={17} strokeWidth={1.75} />
    </button>
  </div>
{/if}

<style>
  .notice {
    position: fixed;
    left: 50%;
    bottom: calc(16px + env(safe-area-inset-bottom));
    transform: translateX(-50%);
    z-index: 60;
    width: min(560px, calc(100vw - 24px));
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 6px 8px 14px;
    border-radius: var(--radius-window);
    background: var(--card);
    color: var(--fg);
    box-shadow: var(--raised);
    animation: rise 0.18s ease-out;
  }
  @keyframes rise {
    from {
      opacity: 0;
      transform: translate(-50%, 8px);
    }
  }
  .icon {
    flex: none;
    display: grid;
    color: var(--accent);
  }
  .failed .icon {
    color: var(--danger);
  }
  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    line-height: 1.3;
  }
  .name {
    font-family: var(--font-mono);
    font-weight: 400;
    overflow-wrap: anywhere;
  }
  .small {
    font-size: 0.8rem;
    overflow-wrap: anywhere;
  }
  .action {
    flex: none;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--accent);
    font-weight: 600;
    padding: 8px 6px;
    border-radius: var(--radius);
  }
  .close {
    flex: none;
    min-width: 36px;
    min-height: 36px;
    color: var(--fg-dim);
  }
  @media (prefers-reduced-motion: reduce) {
    .notice {
      animation: none;
    }
  }
</style>
