import { describe, expect, it } from 'vitest';
import { crumbsFor, steps } from './crumbs';

const ids: Record<string, number> = { '': 1, trips: 2, 'trips/rome': 3 };
const page = { path: 'trips/rome', below: false, all: false, library: 'Pictures', photo: null, idOf: (p: string) => ids[p] };

describe('steps', () => {
  it('is every folder on the way', () => {
    expect(steps('a/b/c')).toEqual(['a', 'a/b', 'a/b/c']);
    expect(steps('')).toEqual([]);
  });
});

describe('crumbsFor', () => {
  it('leads to the open folder, which is no link', () => {
    expect(crumbsFor(page)).toEqual([
      { label: 'Folders', href: '#/' },
      { label: 'trips', href: '#/f/2' },
      { label: 'rome' },
    ]);
  });
  it('names the library for photos at its root', () => {
    expect(crumbsFor({ ...page, path: '' }).map((c) => c.label)).toEqual(['Folders', 'Pictures']);
  });
  it('has the folder itself above all its photos', () => {
    expect(crumbsFor({ ...page, below: true }).slice(2)).toEqual([{ label: 'rome', href: '#/f/3' }, { label: 'All photos' }]);
  });
  it('is absent on the folder list and on All photos', () => {
    expect(crumbsFor({ ...page, path: null })).toEqual([]);
    expect(crumbsFor({ ...page, path: '', below: true, all: true })).toEqual([]);
  });
  it('ends at an open photo, and goes back to where it was opened', () => {
    const photo = { name: 'a.jpg' };
    expect(crumbsFor({ ...page, photo }).slice(1)).toEqual([
      { label: 'trips', href: '#/f/2' },
      { label: 'rome', back: true },
      { label: 'a.jpg', from: undefined },
    ]);
    expect(crumbsFor({ ...page, path: '', below: true, all: true, photo: { ...photo, folder: 'trips' } })).toEqual([
      { label: 'Folders', href: '#/' },
      { label: 'All photos', back: true },
      { label: 'a.jpg', from: 'trips' },
    ]);
    expect(crumbsFor({ ...page, path: null, photo })[0]).toEqual({ label: 'Folders', back: true });
  });
  it('shows a folder not looked up yet as words', () => {
    expect(crumbsFor({ ...page, idOf: () => undefined })[1]).toEqual({ label: 'trips' });
  });
});
