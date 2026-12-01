import { describe, expect, it } from 'vitest';
import { buildTree, findNode } from './tree';

describe('buildTree', () => {
  it('sums totals and drops empty branches', () => {
    const root = buildTree([
      { id: 1, path: '', parent: null, count: 2 },
      { id: 2, path: 'a', parent: 1, count: 0 },
      { id: 3, path: 'a/b', parent: 2, count: 5 },
      { id: 4, path: 'empty', parent: 1, count: 0 },
    ])!;
    expect(root.total).toBe(7);
    expect(root.children.map((c) => c.name)).toEqual(['a']);
    expect(root.children[0].total).toBe(5);
  });

  it('finds nested nodes', () => {
    const root = buildTree([
      { id: 1, path: '', parent: null, count: 0 },
      { id: 2, path: 'upload', parent: 1, count: 0 },
      { id: 3, path: 'upload/part-1', parent: 2, count: 4 },
    ])!;
    expect(findNode(root, 2)?.children.map((c) => c.name)).toEqual(['part-1']);
    expect(findNode(root, 99)).toBeNull();
  });

  it('sorts numerically', () => {
    const root = buildTree([
      { id: 1, path: '', parent: null, count: 0 },
      { id: 2, path: 'part10', parent: 1, count: 1 },
      { id: 3, path: 'part9', parent: 1, count: 1 },
    ])!;
    expect(root.children.map((c) => c.name)).toEqual(['part9', 'part10']);
  });
});
