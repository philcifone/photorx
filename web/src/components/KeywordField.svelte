<!-- A photo's keywords as chips, with a field to add more (D-66, option A).
     Type and press Enter (or a comma) to add; suggestions come from the
     library's keywords and follow the arrow keys. Backspace in an empty
     field takes the last chip off. A keyword with levels shows its parents
     dimmed and its last level plainly: travel / baltimore.

     The selection sheet (slice 3) reuses it with `some`: keywords on only
     some of the photos, shown with how many, which a tap puts on all. -->
<script lang="ts">
  import X from '@lucide/svelte/icons/x';
  import { cleanKeyword, keywords as library, sameKeyword, splitKeyword, suggest } from '../lib/keywords.svelte';

  interface Props {
    /** The keywords on the photo (or on every photo of a selection). */
    keywords: string[];
    /** Keywords on only some of a selection, with how many have each. */
    some?: { path: string; n: number }[];
    /** How many photos a selection holds (for "3 of 7"). */
    of?: number;
    /** While the photo's details load: the field keeps the cursor but waits. */
    readonly?: boolean;
    /** Enter (or an arrow) in an empty field: on to the next photo, or back
     *  with Shift (the left arrow). Not given in the selection sheet. */
    onnext?: (dir: 1 | -1) => void;
    onadd: (keyword: string) => void;
    onremove: (keyword: string) => void;
    /** A tap on a keyword only some of a selection have: put it on all. */
    onall?: (keyword: string) => void;
  }
  let { keywords, some = [], of = 1, readonly = false, onnext, onadd, onremove, onall }: Props = $props();

  let input = $state<HTMLInputElement>();
  let typed = $state('');
  let focused = $state(false);
  /** The suggestion the arrow keys are on; -1 for none (Enter adds what is typed). */
  let pick = $state(-1);

  const shown = $derived(
    focused ? suggest(library.list, typed, [...keywords, ...some.map((s) => s.path)]) : [],
  );

  /** Put the cursor in the field (the K key). */
  export function focus() {
    input?.focus();
  }

  /** Add what is typed, as Enter would (the selection sheet's Save). */
  export function commit() {
    if (typed.trim()) add(typed);
  }

  function add(raw: string) {
    const k = cleanKeyword(raw);
    typed = '';
    pick = -1;
    if (!k || keywords.some((have) => sameKeyword(have, k))) return;
    // Typing one that some of a selection have: on all, as a tap would.
    const partial = some.find((s) => sameKeyword(s.path, k));
    if (partial && onall) onall(partial.path);
    else onadd(k);
  }

  /** Nothing typed or picked: Enter and the side arrows move between photos. */
  const empty = $derived(!typed.trim() && pick < 0);

  function key(e: KeyboardEvent) {
    if (e.key === 'Enter' && empty && onnext) {
      e.preventDefault();
      onnext(e.shiftKey ? -1 : 1);
    } else if ((e.key === 'ArrowRight' || e.key === 'ArrowLeft') && !typed && pick < 0 && onnext) {
      e.preventDefault();
      onnext(e.key === 'ArrowRight' ? 1 : -1);
    } else if (e.key === 'Enter' || (e.key === ',' && typed.trim())) {
      e.preventDefault();
      if (readonly) return;
      if (pick >= 0 && shown[pick]) add(shown[pick]);
      else if (typed.trim()) add(typed);
    } else if (e.key === 'ArrowDown' && shown.length) {
      e.preventDefault();
      pick = (pick + 1) % shown.length;
    } else if (e.key === 'ArrowUp' && shown.length) {
      e.preventDefault();
      pick = pick <= 0 ? shown.length - 1 : pick - 1;
    } else if (e.key === 'Backspace' && !typed && keywords.length && !readonly) {
      onremove(keywords[keywords.length - 1]);
    } else if (e.key === 'Escape') {
      // First the suggestions, then the field (and not the sheet it is in).
      if (pick >= 0 || typed) {
        e.preventDefault();
        pick = -1;
        typed = '';
      } else input?.blur();
    } else {
      return;
    }
    // The loupe's own keys (culling, Escape) must not see these.
    e.stopPropagation();
  }
</script>

{#snippet label(path: string)}
  {@const s = splitKeyword(path)}
  <span class="text">
    {#each s.parents as p, i (i)}<span class="parent">{p}</span><span class="sep">/</span>{/each}<span class="leaf">{s.leaf}</span>
  </span>
{/snippet}

<div class="field" role="group" aria-label="Keywords">
  {#each keywords as k (k)}
    <span class="chip">
      {@render label(k)}
      <button class="remove" onclick={() => onremove(k)} aria-label="Remove keyword {k}" title="Remove">
        <X size={12} strokeWidth={2} />
      </button>
    </span>
  {/each}
  {#each some as s (s.path)}
    <button
      class="chip partial"
      onclick={() => onall?.(s.path)}
      title="On {s.n} of {of}: tap to put it on all"
      aria-label="{s.path}, on {s.n} of {of}. Put it on all"
    >
      {@render label(s.path)}
      <span class="count">{s.n}/{of}</span>
    </button>
  {/each}
  <input
    bind:this={input}
    bind:value={typed}
    type="text"
    {readonly}
    placeholder={keywords.length || some.length ? 'Add' : 'Add a keyword'}
    aria-label="Add a keyword"
    autocomplete="off"
    autocapitalize="off"
    spellcheck="false"
    enterkeyhint={empty && onnext ? 'next' : 'enter'}
    onfocus={() => {
      focused = true;
      library.want();
    }}
    onblur={() => {
      // A tap on a suggestion lands before the blur takes it away.
      setTimeout(() => (focused = false), 150);
      if (typed.trim() && !readonly) add(typed);
    }}
    oninput={() => (pick = -1)}
    onkeydown={key}
  />
</div>
{#if shown.length}
  <ul class="suggest" role="listbox" aria-label="Suggestions">
    {#each shown as s, i (s)}
      <li role="option" aria-selected={i === pick}>
        <button
          class:on={i === pick}
          onpointerdown={(e) => e.preventDefault()}
          onclick={() => {
            if (!readonly) add(s);
            input?.focus();
          }}
        >
          {@render label(s)}
        </button>
      </li>
    {/each}
  </ul>
{/if}

<style>
  .field {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px;
  }

  .chip {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    max-width: 100%;
    min-height: 26px;
    padding: 2px 4px 2px 9px;
    border-radius: 999px;
    background: var(--accent-soft);
    color: var(--fg);
    font-size: 0.82rem;
  }

  /* On only some of a selection: outlined, not filled. */
  .chip.partial {
    padding-right: 8px;
    background: none;
    border: 1px dashed var(--fg-dim);
    font-weight: 400;
  }

  .text {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .parent,
  .sep,
  .count {
    color: var(--fg-dim);
  }

  .sep {
    margin: 0 2px;
  }

  .count {
    margin-left: 4px;
    font-size: 0.75rem;
    font-variant-numeric: tabular-nums;
  }

  .remove {
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    min-height: 0;
    padding: 0;
    border-radius: 50%;
    background: none;
    color: var(--fg-dim);
  }

  .remove:hover {
    color: var(--fg);
    background: var(--fill-strong);
  }

  /* Through `.field`, to outrank the editor's own field styles. */
  .field input {
    flex: 1;
    min-width: 7em;
    min-height: 0;
    padding: 3px 2px;
    border: none;
    border-radius: 6px;
    background: none;
    box-shadow: none;
    color: var(--fg);
    font: inherit;
  }

  .field input:focus {
    outline: none;
    background: color-mix(in srgb, var(--track) var(--track-ink), transparent);
    box-shadow: var(--field);
  }

  /* iPhones zoom the page into any field set under 16px (see MetaFields). */
  @media (pointer: coarse) {
    .field input {
      font-size: max(16px, 1em);
    }
  }

  .suggest {
    list-style: none;
    margin: 4px 0 0;
    padding: 4px;
    border-radius: var(--radius-md, 10px);
    background: var(--card);
    border: 1px solid var(--line);
  }

  .suggest button {
    display: block;
    width: 100%;
    min-height: 0;
    padding: 6px 8px;
    border-radius: 6px;
    background: none;
    text-align: left;
    font-weight: 400;
    font-size: 0.85rem;
  }

  .suggest button.on,
  .suggest button:hover {
    background: var(--accent-soft);
  }

  @media (pointer: coarse) {
    .remove {
      width: 28px;
      height: 28px;
    }
    .suggest button {
      padding: 10px 8px;
    }
  }
</style>
