import { describe, expect, it } from 'vitest';
import { cameraName, formatSize, formatTaken, infoRows, scanRows } from './exif';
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

  it('a scanRx frame shows its scan, film and conversion', () => {
    const rows = Object.fromEntries(
      scanRows({
        scanrx: '0.1.0',
        turns: 1,
        scan: { dpi: 3200, frame_mm: [38.9, 123.4, 23.84, 35.4] },
        conversion: { film: 'negative', method: 'density', contrast: 0.6, density: 0.075, balance: 'frame', bw: true },
      }).map((r) => [r.label, r.value]),
    );
    // A quarter turn swaps the frame's sides.
    expect(rows['Scan']).toBe('3200 dpi  ·  35.4 × 23.8 mm');
    expect(rows['Film']).toBe('Negative  ·  B&W');
    expect(rows['Conversion']).toBe('density  ·  contrast 0.6  ·  density 0.075  ·  balance frame');
    expect(rows['Converted by']).toBe('scanRx 0.1.0');
    expect(rows['Made from']).toBeUndefined();

    // A project of an opened file: no scan, the file it came from.
    const opened = scanRows({ made_from: 'roll-7.tif', conversion: null });
    expect(opened).toEqual([{ label: 'Made from', value: 'roll-7.tif' }]);
  });
});
