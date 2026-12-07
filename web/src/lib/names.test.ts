import { describe, expect, it } from 'vitest';
import { cleanStem, defaultName } from './api';

describe('download names (D-74)', () => {
  it('start as photorx and the date', () => {
    expect(defaultName(new Date(2026, 11, 6))).toBe('photorx-2026-12-06');
  });

  it('keep what was typed, made safe', () => {
    expect(cleanStem('  Trips for Ann ')).toBe('Trips for Ann');
    expect(cleanStem('a/b\\c')).toBe('a-b-c');
    expect(cleanStem('..hidden')).toBe('hidden');
    expect(cleanStem('   ')).toBe(defaultName());
  });
});
