<script lang="ts">
  // On a group's card: save its steps as a look, to put on other photos.
  import { tick } from 'svelte';
  import { app } from '../lib/app.svelte';
  import { caution, forLook, isOwnName, mineKey } from '../lib/looks';
  import { looks } from '../lib/looks.svelte';
  import type { JamGroup, StepState } from '../lib/types';

  let { group, steps }: { group: JamGroup; steps: StepState[] } = $props();

  let naming = $state(false);
  let name = $state('');
  let said = $state('');
  let busy = $state(false);
  /** The name asked about: saving it once more replaces the look it has. */
  let replacing = $state<string | null>(null);
  let field = $state<HTMLInputElement>();

  const care = $derived(caution(steps, group));
  const some = $derived(forLook(steps).length > 0);

  async function start() {
    // One of the user's, changed: most likely to be saved over.
    name = group.look?.startsWith(mineKey('')) ? group.name : '';
    said = '';
    replacing = null;
    naming = true;
    await tick();
    field?.focus();
    field?.select();
  }

  async function save(e: SubmitEvent) {
    e.preventDefault();
    const n = name.trim();
    if (busy) return;
    if (!n) return void (said = 'Give it a name first.');
    if (isOwnName(n)) return void (said = 'That is one of photoRx’s own. Pick another name.');
    busy = true;
    try {
      const res = await app.saveLook(group.id, n, replacing === n);
      if (res === 'taken') {
        replacing = n;
        said = `You have a look named ${n}. Replace it? Photos it is on stay as they are.`;
      } else {
        looks.forget(res.key);
        void looks.load();
        naming = false;
        said = `Saved as ${res.name}. It is under Looks, first in the row.`;
      }
    } catch (err) {
      said = err instanceof Error ? err.message : String(err);
    } finally {
      busy = false;
    }
  }
</script>

<div class="save" class:naming>
  {#if naming}
    <form onsubmit={save}>
      <input
        bind:this={field}
        bind:value={name}
        oninput={() => ((said = ''), (replacing = null))}
        onkeydown={(e) => {
          if (e.key !== 'Escape') return;
          e.stopPropagation();
          naming = false;
          said = '';
        }}
        type="text"
        maxlength="40"
        placeholder="Name"
        aria-label="Name of the look"
        autocomplete="off"
      />
      {#if care}<p>{care}</p>{/if}
      <div class="keys">
        <button type="button" class="plain" onclick={() => ((naming = false), (said = ''))}>Cancel</button>
        <button type="submit" class="primary" disabled={busy}>{replacing ? 'Replace' : 'Save'}</button>
      </div>
    </form>
  {:else}
    <button class="plain" onclick={start} disabled={!some || !!group.off} title="Keep these steps, to put on other photos">Save as a look</button>
  {/if}
  <p role="status" class:none={!said}>{said}</p>
</div>

<style>
  /* On Ungroup's line; a line of its own while it asks for a name. */
  .save {
    flex: 1;
    min-width: 0;
  }

  .naming {
    flex-basis: 100%;
    padding: 0 6px;
  }

  .save > .plain {
    font-size: 0.9rem;
  }

  form {
    padding: 8px 0 4px;
  }

  input {
    width: 100%;
  }

  .save:not(.naming) p {
    padding-left: 12px;
  }

  p {
    margin: 6px 0;
    font-size: 0.82rem;
    line-height: 1.4;
    color: var(--fg-dim);
  }

  .none {
    display: none;
  }

  .keys {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 8px;
  }
</style>
