// A photo's saved edit must outlive anything done before it has loaded.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const crop = { x: 0.1, y: 0, w: 0.5, h: 1 };
let offline = false;
let answer: (saved: unknown) => void;
const saveEdit = vi.fn(async () => ({ updated_at: 1 }));

vi.mock('./api', async (original) => {
  // Anything else asked of the server: never answered.
  const never = () => new Promise(() => {});
  const real = await original<Record<string, unknown>>();
  const quiet = Object.fromEntries(Object.entries(real).map(([k, v]) => [k, typeof v === 'function' ? never : v]));
  return {
    ...quiet,
    getEffects: async () => {
      if (offline) throw new Error('offline');
      return [];
    },
    getEdit: () => new Promise((ok) => (answer = ok)),
    saveEdit,
  };
});

const { App } = await import('./app.svelte');
const settle = () => vi.advanceTimersByTimeAsync(5000);

describe('a saved edit still on its way', () => {
  beforeEach(() => void vi.useFakeTimers());
  afterEach(() => {
    vi.useRealTimers();
    saveEdit.mockClear();
  });

  it('is what Crop opens on, however early the tap', async () => {
    const app = new App();
    void app.open({ id: 1, name: 'a.jpg' });
    void app.startCrop();
    await settle();
    expect(app.cropping).toBeNull();
    answer({ state: { steps: [] }, recipe: { crop } });
    await settle();
    expect(app.cropping?.rect).toEqual(crop);
    app.cancelCrop();
    expect(app.recipe.crop).toEqual(crop);
  });

  it('is not saved over', async () => {
    const app = new App();
    void app.open({ id: 1, name: 'a.jpg' });
    app.recipe.steps = [];
    (app as unknown as { scheduleSave(): void }).scheduleSave();
    await settle();
    expect(saveEdit).not.toHaveBeenCalled();
  });

  it('is not saved over when the tools did not load either', async () => {
    offline = true;
    const app = new App();
    void app.open({ id: 1, name: 'a.jpg' });
    await settle();
    answer({ state: { steps: [{ effect: 'levels', params: {} }] }, recipe: { crop } });
    await settle();
    offline = false;
    expect(app.notSaving).toBe(true);
  });
});
