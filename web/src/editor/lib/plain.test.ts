import { describe, expect, it } from 'vitest';
import { showsHelp, showsInfo } from './plain';

describe('which steps explain themselves', () => {
  it('leaves the lines off common tools and keeps them on the obscure', () => {
    expect(showsHelp('hsl', 'reds_hue')).toBe(false);
    expect(showsHelp('balance', 'shadows_red')).toBe(false);
    expect(showsHelp('balance', 'luminosity')).toBe(true);
    expect(showsHelp('channelmixer', 'grays')).toBe(true);
    expect(showsHelp('channelmixer', 'blue_green')).toBe(false);
    expect(showsHelp('vignette', 'amount')).toBe(false);
    expect(showsHelp('vignette', 'roundness')).toBe(true);
    expect(showsHelp('zoneeq', 'size')).toBe(true);
    expect(showsHelp(undefined, 'anything')).toBe(true);
  });

  it('keeps More info on the EQs, Lens, Invert and Sharpen', () => {
    for (const id of ['zoneeq', 'detaileq', 'hueeq', 'neutralseq', 'lens', 'invert', 'sharpen'])
      expect(showsInfo(id)).toBe(true);
    for (const id of ['hsl', 'curves', 'retouch']) expect(showsInfo(id)).toBe(false);
  });
});
