/**
 * Close a window that slides on a phone (`dialog.rises`, app.css): it goes
 * back down first. Where it has no motion (a wide window, reduced motion) it
 * closes at once.
 */
export async function lower(dialog: HTMLDialogElement): Promise<void> {
  if (!dialog.open || dialog.classList.contains('leaving')) return;
  dialog.classList.add('leaving');
  // Its own and its backdrop's; a cancelled one is over too.
  const moving = dialog.getAnimations({ subtree: true }).filter((a) => a instanceof CSSAnimation);
  await Promise.allSettled(moving.map((a) => a.finished));
  dialog.close();
  dialog.classList.remove('leaving');
}
