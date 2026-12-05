import { describe, expect, it } from 'vitest';
import { cleanKeyword, sameKeyword, splitKeyword, suggest } from './keywords.svelte';

describe('keywords', () => {
  it('cleans as the server does', () => {
    expect(cleanKeyword('  travel / baltimore ')).toBe('travel/baltimore');
    expect(cleanKeyword('places//philly/')).toBe('places/philly');
    expect(cleanKeyword('New   York')).toBe('New York');
    expect(cleanKeyword(' / ')).toBeNull();
    expect(cleanKeyword('x'.repeat(101))).toBeNull();
    expect(cleanKeyword(Array(11).fill('a').join('/'))).toBeNull();
  });

  it('matches without regard to ASCII case', () => {
    expect(sameKeyword('DC', 'dc')).toBe(true);
    expect(sameKeyword('Café', 'CAFÉ')).toBe(false); // as SQLite's NOCASE
  });

  it('splits off the last level', () => {
    expect(splitKeyword('travel/dc/museum')).toEqual({ parents: ['travel', 'dc'], leaf: 'museum' });
    expect(splitKeyword('art')).toEqual({ parents: [], leaf: 'art' });
  });

  const all = [
    { path: 'DC', count: 1237 },
    { path: 'museum', count: 1237 },
    { path: 'travel', count: 1238 },
    { path: 'travel/baltimore', count: 3 },
    { path: 'personal', count: 25 },
    { path: 'art', count: 1 },
  ];

  it('suggests the last level first, then any level, then any part', () => {
    expect(suggest(all, 'ba', [])).toEqual(['travel/baltimore']);
    expect(suggest(all, 'tr', [])).toEqual(['travel', 'travel/baltimore']);
    expect(suggest(all, 'use', [])).toEqual(['museum']);
  });

  it('with nothing typed, the most used, leaving out what the photo has', () => {
    expect(suggest(all, '', ['Travel'], 3)).toEqual(['DC', 'museum', 'personal']);
  });
});
