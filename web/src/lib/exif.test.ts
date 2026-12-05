import { describe, expect, it } from 'vitest';
import { cameraName, formatSize, formatTaken, infoRows } from './exif';
import type { PhotoDetail } from './api';

describe('exif formatting', () => {
  it('dates ignore the browser time zone', () => {
    expect(formatTaken('2020-04-26 18:45:59')).toBe('Apr 26, 2020, 6:45 PM');
  });

  it('sizes', () => {
    expect(formatSize(512)).toBe('512 B');
    expect(formatSize(24061605)).toBe('24.1 MB');
  });

  it('camera names do not repeat the make', () => {
    expect(cameraName('Canon', 'Canon EOS 6D')).toBe('Canon EOS 6D');
    expect(cameraName('FUJIFILM', 'X100V')).toBe('FUJIFILM X100V');
    expect(cameraName('NIKON CORPORATION', 'NIKON Z 6')).toBe('NIKON Z 6');
    expect(cameraName(null, null)).toBeNull();
  });

  it('rows skip what is missing and turn portrait sizes', () => {
    const p: PhotoDetail = {
      id: 1, name: '_MG_1053.CR2', kind: 'cr2', flag: 0, rating: 0, color: null,
      path: '2020-04-26/_MG_1053.CR2', size: 24061605, taken_at: '2020-04-26 18:45:59',
      make: 'Canon', model: 'Canon EOS 6D', lens: null, iso: 100, aperture: 4.5,
      shutter: '1/180', focal_mm: 40, width: 5472, height: 3648, orientation: 8,
      title: null, caption: null, notes: null, keywords: [],
    };
    const rows = Object.fromEntries(infoRows(p).map((r) => [r.label, r.value]));
    expect(rows.Lens).toBeUndefined();
    expect(rows.Exposure).toBe('1/180  ·  f/4.5  ·  ISO 100  ·  40 mm');
    expect(rows.Size).toBe('3648 × 5472  ·  20.0 MP');
    expect(rows.Folder).toBe('2020-04-26');
  });
});
