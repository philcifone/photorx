<!-- What Phil writes about a photo (SPEC 8, D-66, option A): title,
     caption, keywords and notes, at the top of the loupe's info panel.
     Each is one quiet line until used. Texts save as you type (a moment
     after you stop, and at once when you leave the field or the photo);
     keywords save as they are added or taken off. No Save button, as the
     culling keys have none. Notes stay private: they are never exported. -->
<script lang="ts">
  import { untrack } from 'svelte';
  import { updatePhoto, type Described } from '../lib/api';
  import { keywords as library } from '../lib/keywords.svelte';
  import KeywordField from './KeywordField.svelte';

  interface Props {
    id: number;
    /** As loaded; the fields start from it (the panel remakes them per photo). */
    described: Described;
    /** The photo's texts and keywords after a save. The id is the photo
     *  saved, which may no longer be the one shown (a save on leaving). */
    onsaved: (id: number, d: Described) => void;
  }
  let { id, described, onsaved }: Props = $props();

  type Text = 'title' | 'caption' | 'notes';
  // Local copies: what is typed is never overwritten by a save coming back.
  let texts = $state<Record<Text, string>>(
    untrack(() => ({
      title: described.title ?? '',
      caption: described.caption ?? '',
      notes: described.notes ?? '',
    })),
  );
  let words = $state<string[]>(untrack(() => [...described.keywords]));
  let error = $state<string | null>(null);

  /** How long typing must pause before a save. */
  const SETTLE_MS = 700;
  const timers: Partial<Record<Text, ReturnType<typeof setTimeout>>> = {};
  /** What the server last had, so a field left unchanged saves nothing. */
  const saved: Record<Text, string> = untrack(() => ({ ...texts }));

  function save(patch: Parameters<typeof updatePhoto>[1]) {
    updatePhoto(id, patch)
      .then((d) => {
        error = null;
        if (d.keywords) {
          // Keywords come back cleaned and sorted, in the case first written.
          words = d.keywords;
          void library.refresh();
        }
        onsaved(id, {
          title: d.title ?? null,
          caption: d.caption ?? null,
          notes: d.notes ?? null,
          keywords: d.keywords ?? words,
        });
      })
      .catch((e: unknown) => {
        // What was typed stays in the field; the next change tries again.
        error = e instanceof Error ? e.message : String(e);
      });
  }

  function flush(field: Text) {
    clearTimeout(timers[field]);
    delete timers[field];
    const v = texts[field].trim();
    if (v === saved[field].trim()) return;
    saved[field] = v;
    save({ [field]: v || null });
  }

  function typing(field: Text) {
    clearTimeout(timers[field]);
    timers[field] = setTimeout(() => flush(field), SETTLE_MS);
  }

  // Leaving the photo (the panel remakes this per photo) saves what waits.
  $effect(() => () => {
    for (const f of Object.keys(timers) as Text[]) flush(f);
  });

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
    bind:value={texts.caption}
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
    onadd={(k) => {
      words = [...words, k];
      save({ keywords_add: [k] });
    }}
    onremove={(k) => {
      words = words.filter((w) => w !== k);
      save({ keywords_remove: [k] });
    }}
  />
  <textarea
    class="notes"
    rows="1"
    bind:value={texts.notes}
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
    border-bottom: var(--hairline);
  }

  /* Quiet until used: plain text, a line under it while it has the cursor. */
  input,
  textarea {
    width: 100%;
    padding: 3px 2px;
    border: none;
    border-bottom: 1px solid transparent;
    border-radius: 0;
    background: none;
    color: var(--fg);
    font: inherit;
    resize: none;
  }

  input:focus,
  textarea:focus {
    outline: none;
    border-bottom-color: var(--accent);
  }

  input::placeholder,
  textarea::placeholder {
    color: var(--fg-dim);
  }

  .title {
    font-family: var(--font-head);
    font-size: 1rem;
  }

  /* Three lines, then it scrolls. */
  textarea {
    max-height: calc(3lh + 6px);
    overflow-y: auto;
  }

  .notes {
    font-style: italic;
  }

  .error {
    margin: 0;
    color: var(--danger);
    font-size: 0.8rem;
  }
</style>
