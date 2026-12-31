import { describe, expect, it, vi } from 'vitest';
import { askWhy, editable, leftOut, opens, whyNot } from './theirs';

const ph = (name: string, kind: string) => ({ name, kind });

describe("glitchRx's projects", () => {
  it('are the only ones photoRx does not edit', () => {
    expect(editable(ph('a.glrx', 'glrx'))).toBe(false);
    for (const kind of ['jpeg', 'raf', 'phrx', 'snrx']) expect(editable(ph('a', kind))).toBe(true);
  });
  it('are counted in the note, among others', () => {
    const jpg = ph('b.jpg', 'jpeg');
    expect(leftOut([jpg])).toBeNull();
    expect(leftOut([ph('a.glrx', 'glrx')])?.[0]).toBe('This is a glitchRx project');
    expect(leftOut([jpg, ph('a.glrx', 'glrx')])?.[0]).toBe('Left out 1 glitchRx project');
    expect(leftOut([ph('a.glrx', 'glrx'), jpg, ph('c.glrx', 'glrx')])?.[0]).toBe('Left out 2 glitchRx projects');
  });
});

describe('a file photoRx cannot open', () => {
  const [bad, jpg, glrx] = [{ id: 7, kind: 'png' }, { id: 8, kind: 'jpeg' }, { id: 9, kind: 'glrx' }];
  const answer = (status: number) => vi.stubGlobal('fetch', async () => ({ status }));
  it('is one the server says it cannot read, not one that only did not come', async () => {
    answer(404);
    await askWhy(7);
    expect(editable(bad)).toBe(true);
    answer(415);
    await askWhy(7);
    expect(editable(bad)).toBe(false);
    vi.unstubAllGlobals();
  });
  it("has a note of its own, and glitchRx's projects theirs", () => {
    expect(whyNot(bad)).toBe('photoRx cannot open this file');
    expect(whyNot(glrx)).toBe('Edited in glitchRx');
    expect(leftOut([bad])).toEqual(['photoRx cannot open this file', 'Try a JPEG, PNG, TIFF, RAF, CR2 or DNG file.']);
    expect(leftOut([bad, jpg])?.[0]).toBe('Left out 1 file photoRx cannot open');
    expect(leftOut([glrx])?.[0]).toBe('This is a glitchRx project');
    expect(leftOut([bad, jpg, glrx])).toEqual(['Left out 2 photos', '1 glitchRx project, to edit in glitchRx, and 1 photoRx cannot open.']);
  });
  it('opens again once its picture comes', () => {
    opens(7);
    expect(editable(bad)).toBe(true);
  });
});
