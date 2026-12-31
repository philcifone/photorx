// The whole page in rx-ui's crop screen, the edit page's own. The screen works on a
// picture and its pixels: the page is drawn for it once, and its dots are the pixels.
// It has no tilts and no turns here (LayoutPage hides their keys).

import type { Crop } from 'rx-ui/crop';
import type { CropHost } from 'rx-ui/crophost';
import { drawPage, type Picture } from './draw';
import { leastPart, type Page } from './page';

const ALL: Crop = { x: 0, y: 0, w: 1, h: 1 };
/** The picture's longer side: sharp on any screen the frame is set on. */
const LONG = 2000;

export class PageCrop implements CropHost {
  readonly tool = { magnifier: true };
  readonly cropTilt = { angle: 0, vertical: 0, horizontal: 0 };
  readonly cropSize: { w: number; h: number };
  readonly cropPicture: { url: string; spin: number };
  cropping = $state.raw<{ rect: Crop }>({ rect: ALL });
  readonly cropDirty = $derived(this.cropping.rect.w < 1 || this.cropping.rect.h < 1);

  /** `onend` gets the part to keep, in shares of the page, or null for all of it. */
  constructor(
    private readonly page: Page,
    picture: (slot: string) => Picture,
    private readonly onend: (part: Crop | null) => void,
  ) {
    this.cropSize = { w: Math.round(page.w * page.dpi), h: Math.round(page.h * page.dpi) };
    const k = LONG / Math.max(page.w, page.h);
    const canvas = document.createElement('canvas');
    [canvas.width, canvas.height] = [Math.round(page.w * k), Math.round(page.h * k)];
    const ctx = canvas.getContext('2d');
    if (ctx) drawPage(ctx, page, { x: 0, y: 0, w: canvas.width, h: canvas.height }, picture);
    this.cropPicture = { url: canvas.toDataURL('image/jpeg', 0.92), spin: 0 };
  }

  setCropRect(r: Crop): void {
    this.cropping = { rect: leastPart(r, this.page) };
  }
  resetCrop(): void {
    this.cropping = { rect: ALL };
  }
  applyCrop(): void {
    this.onend(this.cropDirty ? this.cropping.rect : null);
  }
  cancelCrop(): void {
    this.onend(null);
  }

  setCropTilt(): void {}
  async uprightFrom(): Promise<void> {}
  turnPhoto(): void {}
}
