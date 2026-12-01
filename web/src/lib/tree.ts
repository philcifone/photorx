// Turn the server's flat folder list into a tree with recursive totals.
// Folders with no photos anywhere below them are left out.

import type { Folder } from './api';

export interface TreeNode {
  folder: Folder;
  name: string; // last path segment
  total: number; // photos here and in every subfolder
  children: TreeNode[];
}

export function buildTree(folders: Folder[]): TreeNode | null {
  const nodes = new Map<number, TreeNode>();
  for (const f of folders) {
    const name = f.path === '' ? '' : f.path.slice(f.path.lastIndexOf('/') + 1);
    nodes.set(f.id, { folder: f, name, total: f.count, children: [] });
  }
  let root: TreeNode | null = null;
  for (const node of nodes.values()) {
    const parent = node.folder.parent === null ? undefined : nodes.get(node.folder.parent);
    if (parent) parent.children.push(node);
    else if (node.folder.path === '') root = node;
  }
  if (!root) return null;
  // Totals bottom-up, then drop empty branches and sort by name.
  const settle = (n: TreeNode): number => {
    n.total = n.folder.count + n.children.reduce((sum, c) => sum + settle(c), 0);
    n.children = n.children
      .filter((c) => c.total > 0)
      .sort((a, b) => a.name.localeCompare(b.name, undefined, { numeric: true }));
    return n.total;
  };
  settle(root);
  return root;
}

/** The node for a folder id, searching depth-first. */
export function findNode(node: TreeNode, id: number): TreeNode | null {
  if (node.folder.id === id) return node;
  for (const c of node.children) {
    const hit = findNode(c, id);
    if (hit) return hit;
  }
  return null;
}
