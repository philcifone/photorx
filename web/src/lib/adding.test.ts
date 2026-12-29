import { expect, test } from 'vitest';
import { covered, newName, said, toggleExcluded, toggleLibrary, type Choices } from './adding';

const none: Choices = { excluded: new Set(), libraries: new Set() };

test('leaving a folder out covers what is in it, and its libraries go', () => {
  let c = toggleLibrary(toggleLibrary(none, 'up/2024'), 'upper');
  c = toggleExcluded(toggleExcluded(c, 'up/thumbs'), 'up');
  expect([...c.libraries]).toEqual(['upper']);
  expect(covered(c, 'up/2024')).toBe(true);
  expect(covered(c, 'up/2024/may')).toBe(true);
  expect(covered(c, 'up')).toBe(false);
  expect(covered(c, 'upper')).toBe(false);
  // Counted once; and what was out in it still is, once it is back.
  expect(said(c)).toBe('1 folder excluded, 1 library inside');
  expect(said(toggleExcluded(c, 'up'))).toBe('1 folder excluded, 1 library inside');
  expect(said(none)).toBe('Everything in it');
});

test('a folder that was moved shows where to', () => {
  expect(newName({ from: 'a/ALL UPLOADS', to: 'a/all-uploads' })).toEqual(['ALL UPLOADS', 'all-uploads']);
  expect(newName({ from: 'a/x', to: 'b/x' })).toEqual(['a/x', 'b/x']);
});
