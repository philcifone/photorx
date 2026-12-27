import { describe, expect, it } from 'vitest';
import { editable, leftOut } from './theirs';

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
