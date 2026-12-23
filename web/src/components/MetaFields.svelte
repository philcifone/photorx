<!-- What Phil writes about a photo (SPEC 8, D-66, option A): title,
     caption, keywords and notes, at the top of the loupe's info panel.
     Each is one quiet line until used. Texts save as you type (a moment
     after you stop, and at once when you leave the field or the photo);
     keywords save as they are added or taken off. No Save button, as the
     culling keys have none. Notes stay private: they are never exported.

     It stays in place as the loupe moves from photo to photo (not remade
     per photo), so the keyword field keeps the cursor, and a phone its
     keyboard, while Phil keywords one photo after another. -->
<script lang="ts">
  import { tick, untrack } from 'svelte';
  import { updatePhoto, type Described } from '../lib/api';
  import { keywords as library } from '../lib/keywords.svelte';
  import KeywordField from './KeywordField.svelte';

  interface Props {
    /** The photo shown. */
    id: number;
    /** That photo's texts and keywords as loaded; null while loading. */
    described: Described | null;
    /** The photo's texts and keywords after a save. The id is the photo
     *  saved, which may no longer be the one shown (a save on leaving). */
    onsaved: (id: number, d: Described) => void;
    /** Enter in an empty keyword field: on to the next photo (or back). */
    onnext?: (dir: 1 | -1) => void;
  }
  let { id, described, onsaved, onnext }: Props = $props();

  type Text = 'title' | 'caption' | 'notes';
  // Local copies: what is typed is never overwritten by a save coming back.
  let texts = $state<Record<Text, string>>({ title: '', caption: '', notes: '' });
  let words = $state<string[]>([]);
  let error = $state<string | null>(null);
  /** The photo the fields hold; null while the next one's details load,
   *  when the fields are empty and wait (read-only, keeping the cursor). */
  let shown = $state<number | null>(null);
  const ready = $derived(shown === id);

  /** How long typing must pause before a save. */
  const SETTLE_MS = 700;
  const timers: Partial<Record<Text, ReturnType<typeof setTimeout>>> = {};
  /** What the server last had, so a field left unchanged saves nothing. */
  const saved: Record<Text, string> = { title: '', caption: '', notes: '' };

  // Another photo: save what waits for the last one, then fill the fields
  // from the new one's details (empty until they arrive). Later changes to
  // `described` for the same photo (its own saves coming back) are left
  // alone, so nothing typed is overwritten.
  $effect(() => {
    const d = described;
    const want = id;
    untrack(() => {
      if (shown === want) return;
      flushAll();
      texts = { title: d?.title ?? '', caption: d?.caption ?? '', notes: d?.notes ?? '' };
      Object.assign(saved, texts);
      words = d ? [...d.keywords] : [];
      error = null;
      shown = d ? want : null;
    });
  });

  function save(photo: number, patch: Parameters<typeof updatePhoto>[1]) {
    updatePhoto(photo, patch)
      .then((d) => {
        if (d.keywords) void library.refresh();
        // A save for a photo already left only updates the panel's cache.
        if (photo === shown) {
          error = null;
          // Keywords come back cleaned and sorted, in the case first written.
          if (d.keywords) words = d.keywords;
        }
        onsaved(photo, {
          title: d.title ?? null,
          caption: d.caption ?? null,
          notes: d.notes ?? null,
          keywords: d.keywords ?? [],
        });
      })
      .catch((e: unknown) => {
        // What was typed stays in the field; the next change tries again.
        if (photo === shown) error = e instanceof Error ? e.message : String(e);
      });
  }

  function flush(field: Text) {
    clearTimeout(timers[field]);
    delete timers[field];
    const v = texts[field].trim();
    if (shown === null || v === saved[field].trim()) return;
    saved[field] = v;
    save(shown, { [field]: v || null });
  }

  function flushAll() {
    for (const f of Object.keys(timers) as Text[]) flush(f);
  }

  function typing(field: Text) {
    clearTimeout(timers[field]);
    timers[field] = setTimeout(() => flush(field), SETTLE_MS);
  }

  // Closing the panel or the loupe saves what waits.
  $effect(() => () => untrack(flushAll));

  let keywordField = $state<ReturnType<typeof KeywordField>>();
  /** Put the cursor in the keyword field (the K key). */
  export function focusKeywords() {
    keywordField?.focus();
  }

  /** Grow a text box with what it holds, up to three lines (CSS caps it). */
  function grow(el: HTMLTextAreaElement) {
    const fit = () => {
      el.style.height = 'auto';
      el.style.height = `${el.scrollHeight}px`;
    };
    fit();
    el.addEventListener('input', fit);
    return () => el.removeEventListener('input', fit);
  }
  // Text set from code (a new photo) fires no input event: fit again.
  let captionEl = $state<HTMLTextAreaElement>();
  let notesEl = $state<HTMLTextAreaElement>();
  $effect(() => {
    void texts.caption;
    void texts.notes;
    // After the new text is in the boxes: measured before, a long note kept
    // the last photo's height and was cut off.
    void tick().then(() => {
      for (const el of [captionEl, notesEl]) {
        if (el) {
          el.style.height = 'auto';
          el.style.height = `${el.scrollHeight}px`;
        }
      }
    });
  });

  /** Enter in the title saves it and leaves; Escape leaves. */
  function textKey(e: KeyboardEvent, field: Text) {
    if ((e.key === 'Enter' && field === 'title') || e.key === 'Escape') {
      e.preventDefault();
      (e.currentTarget as HTMLElement).blur();
    }
    // Typing is the field's own: no culling key may see it.
    e.stopPropagation();
  }
</script>

<div class="meta">
  <input
    class="title"
    type="text"
    bind:value={texts.title}
    readonly={!ready}
    placeholder="Add a title"
    aria-label="Title"
    maxlength={200}
    enterkeyhint="done"
    oninput={() => typing('title')}
    onblur={() => flush('title')}
    onkeydown={(e) => textKey(e, 'title')}
  />
  <textarea
    rows="1"
    bind:this={captionEl}
    bind:value={texts.caption}
    readonly={!ready}
    placeholder="Add a caption"
    aria-label="Caption"
    maxlength={2000}
    {@attach grow}
    oninput={() => typing('caption')}
    onblur={() => flush('caption')}
    onkeydown={(e) => textKey(e, 'caption')}
  ></textarea>
  <KeywordField
    bind:this={keywordField}
    keywords={words}
    readonly={!ready}
    {onnext}
    onadd={(k) => {
      if (shown === null) return;
      words = [...words, k];
      save(shown, { keywords_add: [k] });
    }}
    onremove={(k) => {
      if (shown === null) return;
      words = words.filter((w) => w !== k);
      save(shown, { keywords_remove: [k] });
    }}
  />
  <textarea
    class="notes"
    rows="1"
    bind:this={notesEl}
    bind:value={texts.notes}
    readonly={!ready}
    placeholder="Add notes (private)"
    aria-label="Notes, never exported"
    maxlength={10000}
    {@attach grow}
    oninput={() => typing('notes')}
    onblur={() => flush('notes')}
    onkeydown={(e) => textKey(e, 'notes')}
  ></textarea>
  {#if error}<p class="error" role="alert">Not saved: {error}</p>{/if}
</div>

<style>
  .meta {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding-bottom: 10px;
    margin-bottom: 10px;
    border-bottom: var(--meta-line, var(--hairline)); /* none beside the file's rows */
  }

  /* Quiet until used: plain text, a shallow well while it has the cursor.
     Named through `.meta` to outrank the editor's own field styles. */
  .meta input,
  .meta textarea {
    width: 100%;
    min-height: 0;
    padding: 3px 2px;
    border: none;
    border-radius: 6px;
    background: none;
    box-shadow: none;
    color: var(--fg);
    font: inherit;
    resize: none;
  }

  .meta input:focus,
  .meta textarea:focus {
    outline: none;
    background: color-mix(in srgb, var(--track) var(--track-ink), transparent);
    box-shadow: var(--field);
  }

  input::placeholder,
  textarea::placeholder {
    color: var(--fg-dim);
  }

  .meta .title {
    font-family: var(--font-head);
    font-size: 1rem;
  }

  /* Three lines, then it scrolls. */
  .meta textarea {
    max-height: calc(3lh + 6px);
    overflow-y: auto;
  }

  .meta .notes {
    font-style: italic;
  }

  /* iPhones zoom the page into any field set under 16px, and the loupe
     (whose pinches are its own) cannot zoom back out. The page's rem is
     15px, so the title's 1rem needs this too (named here, as its own rule
     above outranks a plain `input`). */
  @media (pointer: coarse) {
    .meta input,
    .meta textarea,
    .meta .title {
      font-size: max(16px, 1em);
    }
  }

  .error {
    margin: 0;
    color: var(--danger);
    font-size: 0.8rem;
  }
</style>
