<!-- The Find sheet (0.11.0, D-68; docs/briefs/finding-things.md): opened
     from the filter row's search key, or with /. Words at the top, matched
     by the server against names, folders, titles, captions, notes,
     keywords, cameras and lenses; under them the file types, cameras,
     lenses and years among the photos open, each with how many photos the
     rest of the filter lets through, to tap; and a date range. The grid
     follows as you type or tap, and the foot says how many it shows.

     Within a list several taps mean any of them (JPEG or RAW); between the
     parts, all of them (RAW and X100V and 2024). Closing keeps what is
     set; Clear takes the sheet's parts off, leaving flags, colors, stars
     and the keyword as they were. -->
<script lang="ts">
  import { Search, X } from '@lucide/svelte';
  import type { Photo } from '../lib/api';
  import {
    facets,
    finds,
    typeLabel,
    withoutFind,
    type Count,
    type Filter,
    type Judge,
  } from '../lib/filter';

  import XMark from 'rx-ui/XMark.svelte';

  interface Props {
    filter: Filter;
    /** The photos open (files, not cells): what the lists are made of. */
    photos: readonly Photo[];
    judge: Judge<Photo>;
    /** How many cells the grid shows now. */
    shown: number;
    onchange: (f: Filter) => void;
  }
  let { filter, photos, judge, shown, onchange }: Props = $props();

  let dialog: HTMLDialogElement;
  let field = $state<HTMLInputElement>();
  let open = $state(false);
  /** The words as typed; sent a moment after typing stops. */
  let text = $state('');
  let typing: ReturnType<typeof setTimeout> | undefined;
  const TYPE_MS = 300;
  /** The filter as the sheet opened: X goes back to it. */
  let before: Filter | null = null;
  let keep = false;

  export function show(): void {
    if (dialog.open) return;
    text = filter.text ?? '';
    before = $state.snapshot(filter) as Filter;
    keep = false;
    open = true;
    dialog.showModal();
    // The words first: what most finds start with.
    field?.focus();
    field?.select();
  }

  /** Done keeps the find; X and Escape put back the one before it. The grid
   *  behind follows as you choose, either way. */
  function closed() {
    open = false;
    if (keep) sendText(); // anything still waiting goes now
    else {
      clearTimeout(typing);
      typing = undefined;
      if (before && JSON.stringify(before) !== JSON.stringify(filter)) onchange(before);
    }
    before = null;
  }

  function done() {
    keep = true;
    dialog.close();
  }

  function typed() {
    clearTimeout(typing);
    typing = setTimeout(sendText, TYPE_MS);
  }

  function sendText() {
    clearTimeout(typing);
    typing = undefined;
    const t = text.trim();
    if (t === (filter.text ?? '')) return;
    const { text: _, ...rest } = filter;
    onchange(t ? { ...rest, text: t } : rest);
  }

  /** The lists, worked out only while the sheet is open. */
  const lists = $derived(open ? facets(photos, filter, judge) : null);

  /** A list's entries, with any chosen one it no longer has kept (count
   *  0), so it can still be taken off. */
  function withChosen(list: Count[], chosen: string[] | undefined): Count[] {
    const missing = (chosen ?? []).filter((v) => !list.some((c) => c.value === v));
    return [...list, ...missing.map((value) => ({ value, count: 0 }))];
  }

  type ListKey = 'types' | 'cameras' | 'lenses';
  function toggle(key: ListKey, value: string) {
    const now = filter[key] ?? [];
    const next = now.includes(value) ? now.filter((v) => v !== value) : [...now, value];
    const { [key]: _, ...rest } = filter;
    onchange(next.length ? { ...rest, [key]: next } : rest);
  }

  /** A year chosen: the whole year, or none if it was the one chosen. */
  const yearOn = (y: string) => filter.from === `${y}-01-01` && filter.to === `${y}-12-31`;
  function toggleYear(y: string) {
    const { from: _f, to: _t, ...rest } = filter;
    onchange(yearOn(y) ? rest : { ...rest, from: `${y}-01-01`, to: `${y}-12-31` });
  }

  function setDate(key: 'from' | 'to', value: string) {
    const { [key]: _, ...rest } = filter;
    onchange(value ? { ...rest, [key]: value } : rest);
  }

  function clearAll() {
    clearTimeout(typing);
    text = '';
    onchange(withoutFind(filter));
    field?.focus();
  }

  /** Enter in the field: send the words now and close. */
  function fieldKey(e: KeyboardEvent) {
    if (e.key === 'Enter') {
      e.preventDefault();
      done();
    }
  }

  const SECTIONS: { key: ListKey; title: string; label: (v: string) => string }[] = [
    { key: 'types', title: 'File type', label: typeLabel },
    { key: 'cameras', title: 'Camera', label: (v) => v },
    { key: 'lenses', title: 'Lens', label: (v) => v },
  ];
</script>

<dialog bind:this={dialog} aria-labelledby="find-title" onclose={closed}>
  <div class="window-head">
    <button class="icon-btn flat" onclick={() => dialog.close()} title="Cancel" aria-label="Cancel"><XMark /></button>
    <h2 id="find-title">Find</h2>
    <button class="button primary" onclick={done}>Done</button>
  </div>
  <div class="head lip">
    <label class="field">
      <Search size={17} strokeWidth={1.75} />
      <input
        bind:this={field}
        type="search"
        bind:value={text}
        oninput={typed}
        onkeydown={fieldKey}
        placeholder="Name, title, caption, keyword, camera..."
        aria-label="Words to find"
        autocomplete="off"
        autocapitalize="off"
        spellcheck="false"
        enterkeyhint="search"
      />
      {#if text}
        <button
          class="clearfield"
          onclick={() => {
            text = '';
            sendText();
            field?.focus();
          }}
          aria-label="Clear the words"
          title="Clear the words"><X size={15} strokeWidth={1.75} /></button
        >
      {/if}
    </label>
    <p class="hint">
      Every word must match: file and folder names, titles, captions, notes, keywords, cameras and lenses. Use
      <code>"quotes"</code> for words together and <code>-word</code> to leave one out.
    </p>
  </div>

  <div class="body scroll-well">
    {#if lists}
      {#each SECTIONS as sec (sec.key)}
        {@const list = withChosen(lists[sec.key], filter[sec.key])}
        {#if list.length}
          <section>
            <h3>{sec.title}</h3>
            <div class="chips" role="group" aria-label={sec.title}>
              {#each list as c (c.value)}
                {@const on = !!filter[sec.key]?.includes(c.value)}
                <button
                  class="chip raised"
                  class:on
                  class:none={c.count === 0}
                  aria-pressed={on}
                  title={sec.label(c.value)}
                  onclick={() => toggle(sec.key, c.value)}
                >
                  <span class="name">{sec.label(c.value)}</span>
                  <span class="n">{c.count.toLocaleString()}</span>
                </button>
              {/each}
            </div>
          </section>
        {/if}
      {/each}
      <section>
        <h3>Date taken</h3>
        {#if lists.years.length}
          <div class="chips" role="group" aria-label="Year">
            {#each lists.years as y (y.value)}
              {@const on = yearOn(y.value)}
              <button class="chip raised" class:on aria-pressed={on} onclick={() => toggleYear(y.value)}>
                <span class="name">{y.value}</span>
                <span class="n">{y.count.toLocaleString()}</span>
              </button>
            {/each}
          </div>
        {/if}
        <div class="dates">
          <label>
            <span>From</span>
            <input
              type="date"
              value={filter.from ?? ''}
              max={filter.to}
              onchange={(e) => setDate('from', e.currentTarget.value)}
            />
          </label>
          <label>
            <span>To</span>
            <input
              type="date"
              value={filter.to ?? ''}
              min={filter.from}
              onchange={(e) => setDate('to', e.currentTarget.value)}
            />
          </label>
        </div>
      </section>
    {/if}
  </div>

  <div class="foot lip-up">
    <span class="shown" role="status">
      {shown.toLocaleString()}
      {shown === 1 ? 'photo' : 'photos'}
    </span>
    {#if finds(filter) || text}
      <button class="button" onclick={clearAll}>Clear</button>
    {/if}
  </div>
</dialog>

<style>
  dialog {
    display: none;
    flex-direction: column;
  }
  dialog[open] {
    display: flex;
  }
  .head {
    padding: var(--pad) var(--pad) 10px;
    position: relative; /* its shade falls over the body (depth.css's .lip) */
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .field {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 6px 0 10px;
    border-radius: 8px;
    background: color-mix(in srgb, var(--track) var(--track-ink), transparent);
    box-shadow: var(--field);
    color: var(--fg-dim);
  }
  .field:focus-within {
    box-shadow:
      var(--field),
      0 0 0 3px var(--accent-soft);
  }
  .field input {
    flex: 1;
    min-width: 0;
    padding: 8px 0;
    border: none;
    background: none;
    box-shadow: none; /* the field is the box around it */
    color: var(--fg);
    font: inherit;
    outline: none;
  }
  /* The browser's own clear key: ours instead, the same on every one. */
  .field input::-webkit-search-cancel-button {
    display: none;
  }
  .clearfield {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    border-radius: 50%;
    color: var(--fg-dim);
  }
  .clearfield:hover {
    background: var(--fill-strong);
    color: var(--fg);
  }
  .hint {
    margin: 0;
    color: var(--fg-dim);
    font-size: 0.8rem;
  }
  .hint code {
    font-size: 0.8rem;
  }
  .body {
    overflow-y: auto;
    min-height: 0;
    flex: 1;
    padding: 0 var(--pad) 8px;
  }
  section {
    padding: 10px 0 12px;
    border-top: var(--hairline);
  }
  section:first-child {
    border-top: none;
  }
  h3 {
    margin: 0 0 8px;
    font-family: inherit;
    font-size: 0.8rem;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    color: var(--fg-dim);
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 9px;
  }
  /* A value to tap: a key with its count, tinted when chosen. */
  .chip {
    display: inline-flex;
    align-items: baseline;
    gap: 6px;
    max-width: 100%;
    padding: 6px 11px;
    color: var(--fg);
    font-size: 0.9rem;
  }
  .chip.on {
    color: var(--accent);
    font-weight: 600;
  }
  .chip.none:not(.on) {
    opacity: 0.5;
  }
  .chip .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .chip .n {
    color: var(--fg-dim);
    font-size: 0.78rem;
    font-weight: 400;
    font-variant-numeric: tabular-nums;
  }
  /* From and To side by side, each label over its field, so they line
     up on a phone too. */
  .dates {
    display: grid;
    /* minmax(0, ...): a column may be narrower than its field would like
       (iOS gives a date field a wide minimum, and they overlapped). */
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    gap: 10px 14px;
    margin-top: 12px;
  }
  .dates label {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
    color: var(--fg-dim);
    font-size: 0.8rem;
  }
  .dates input {
    /* Drawn as our own field, so iOS keeps it to the column's width. */
    -webkit-appearance: none;
    appearance: none;
    display: block;
    width: 100%;
    min-width: 0;
    min-height: 40px;
    box-sizing: border-box;
    padding: 6px 10px;
    text-align: left;
    border-radius: 8px;
    border: none;
    color: var(--fg);
    font: inherit;
  }
  .dates input::-webkit-date-and-time-value {
    text-align: left;
  }
  .foot {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 8px;
    padding: 10px var(--pad);
    position: relative; /* and its shade up over it (.lip-up) */
  }
  .shown {
    margin-right: auto;
    color: var(--fg-dim);
    font-size: 0.9rem;
    font-variant-numeric: tabular-nums;
  }
  /* iPhones zoom into fields under 16px (see MetaFields). */
  @media (pointer: coarse) {
    .field input,
    .dates input {
      font-size: 16px;
    }
    .chip {
      padding: 8px 12px;
    }
  }
</style>
