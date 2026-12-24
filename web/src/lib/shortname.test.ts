import { describe, expect, it } from 'vitest';
import { cutMiddle, splitName } from './shortname';

describe('splitName', () => {
  it('leaves a camera name whole', () => {
    expect(splitName('DSCF2041.JPG')).toEqual(['', 'DSCF2041.JPG']);
  });
  it('keeps the number and the ending of a long one', () => {
    expect(splitName('2026-10-04 ridge walk DSCF2043-2.JPG')).toEqual(['2026-10-04 ridge walk ', 'DSCF2043-2.JPG']);
  });
  it('never cuts a character in half', () => {
    const [a, b] = splitName('\u{1F304}'.repeat(20));
    expect([...a].length).toBe(6);
    expect([...b].length).toBe(14);
  });
});

describe('cutMiddle', () => {
  const width = (t: string) => [...t].length; // every letter one wide
  it('keeps the start and the end', () => {
    expect(cutMiddle('Rome', 10, width)).toBe('Rome');
    expect(cutMiddle('2020-04-26 (Philly & Contact Sheets)', 20, width)).toBe('2020-04-26 (\u2026Sheets)');
  });
  it('fits whatever the room, with no space beside the dots', () => {
    const name = '2026-12-19 Pennsylvania film scans';
    for (let room = 6; room < 40; room++) {
      const got = cutMiddle(name, room, width);
      expect(width(got)).toBeLessThanOrEqual(room);
      expect(got).not.toMatch(/ \u2026|\u2026 /);
    }
  });
});
