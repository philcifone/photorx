import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { Waits, WORDS_MS } from './waits.svelte';

describe('what is waited for', () => {
  beforeEach(() => void vi.useFakeTimers());
  afterEach(() => void vi.useRealTimers());

  it('has words only once it has lasted', () => {
    const w = new Waits();
    w.put('editor', { words: 'Opening A' });
    vi.advanceTimersByTime(WORDS_MS - 1);
    expect(w.said).toBeNull();
    vi.advanceTimersByTime(1);
    expect(w.said?.words).toBe('Opening A');
    w.put('editor', null);
    expect(w.said).toBeNull();
  });

  it('is one wait while its words change', () => {
    const w = new Waits();
    w.put('editor', { words: 'Opening A' });
    vi.advanceTimersByTime(WORDS_MS / 2);
    w.put('editor', { words: 'Developing A' });
    vi.advanceTimersByTime(WORDS_MS / 2);
    expect(w.said?.words).toBe('Developing A');
  });

  it('starts its time again after a short one', () => {
    const w = new Waits();
    w.put('editor', { words: 'Opening A' });
    vi.advanceTimersByTime(WORDS_MS / 2);
    w.put('editor', null);
    vi.advanceTimersByTime(WORDS_MS * 2);
    w.put('editor', { words: 'Opening B' });
    expect(w.said).toBeNull();
  });

  it('shows how far along at once, what has words first', () => {
    const w = new Waits();
    w.put('import', { part: 0.25 });
    expect(w.part).toBe(0.25);
    expect(w.said).toBeNull();
    w.put('editor', { words: 'Exporting', part: 0.5 });
    expect(w.part).toBe(0.5);
    w.put('editor', { words: 'Encoding', part: null });
    expect(w.part).toBe(0.25);
  });
});
