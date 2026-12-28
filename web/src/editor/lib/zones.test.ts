import { describe, expect, it } from 'vitest';
import { nearestDot } from './dots';
import { ZONES, zonesMoved } from './zones';

describe("Print's zones", () => {
  it('has eleven dots, V in the middle and middle gray', () => {
    expect(ZONES.at).toEqual([0, 26, 51, 77, 102, 128, 153, 179, 204, 230, 255]);
    expect(ZONES.say(5, 128)).toEqual({ what: 'Zone V', much: 'No change', color: 'rgb(119 119 119)' });
    expect(ZONES.ramp[0]).toBe('rgb(0 0 0)');
    expect(ZONES.ramp[10]).toBe('rgb(255 255 255)');
  });

  it('reads heights as zones, two at most', () => {
    expect(zonesMoved(255)).toBe('+2.0');
    expect(zonesMoved(0)).toBe('−2.0');
    expect(zonesMoved(179)).toBe('+0.8');
  });

  it('finds the zone of a spot on the photo', () => {
    expect(nearestDot(ZONES, 80)).toBe(3);
  });
});
