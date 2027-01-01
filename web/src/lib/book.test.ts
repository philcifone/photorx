import { describe, expect, it } from 'vitest';
import type { Listed } from '../layouts/api';
import type { Photo } from './api';
import { bookOf, leavesOf, moved, readPaper } from './book';
import type { Entry } from './strip';

const photo = (id: number, name: string) => ({ id, name, kind: 'jpeg', edited: null }) as Photo;
const strip: Entry[] = [
  { kind: 'layout', layout: { id: 7, name: 'Card', stamp: 'x' } as unknown as Listed },
  { kind: 'photo', cell: photo(1, '1.JPG'), files: [photo(1, '1.JPG'), photo(2, '1.RAF')], one: photo(2, '1.RAF') },
];

describe('the pages of a PDF', () => {
  it('are the strip in its order, a stack once', () => {
    const pages = leavesOf(strip);
    expect(pages.map((p) => p.name)).toEqual(['Card', '1.RAF']);
    expect(bookOf(moved(pages, 0, 1), readPaper(null), 'a.pdf')).toEqual({
      pages: [{ photo: 2 }, { layout: 7 }],
      paper: 'photo',
      landscape: null,
      name: 'a.pdf',
    });
  });

  it('stay where they are past the ends', () => {
    expect(moved(['a', 'b'], 0, -1)).toEqual(['a', 'b']);
    expect(moved(['a', 'b'], 1, 1)).toEqual(['a', 'b']);
  });

  it('remember their paper, and not a bad one', () => {
    expect(readPaper('{"paper":"a4","turn":"landscape"}')).toEqual({ paper: 'a4', turn: 'landscape' });
    expect(readPaper('{"paper":"b5"}')).toEqual({ paper: 'photo', turn: 'auto' });
    expect(readPaper('nonsense')).toEqual({ paper: 'photo', turn: 'auto' });
  });
});
