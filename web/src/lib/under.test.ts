import { expect, it } from 'vitest';
import { cellAt, placeOf } from './under';

it('goes from places to photos and back, past what is unfolded', () => {
  const extras = [
    { after: 1, n: 2 },
    { after: 2, n: 1 },
  ];
  const row = Array.from({ length: 8 }, (_, p) => cellAt(p, extras)).map((c) => (c.k === null ? `${c.i}` : `${c.i}.${c.k}`));
  expect(row).toEqual(['0', '1', '1.0', '1.1', '2', '2.0', '3', '4']);
  for (let i = 0; i < 5; i++) expect(cellAt(placeOf(i, extras), extras)).toMatchObject({ i, k: null });
});
