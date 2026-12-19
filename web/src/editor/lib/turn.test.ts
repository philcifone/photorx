import { describe, expect, it } from 'vitest';
import { turnFrame, turnMask, turnPoint, turnRect, turnSpots } from './turn';
import { readSpots, writeSpots } from './spots';
import type { Mask } from './types';

describe('quarter turns', () => {
  it('a clockwise turn brings the left edge to the top', () => {
    expect(turnPoint(0, 0.25, 1)).toEqual([0.75, 0]);
    expect(turnPoint(0.75, 0, -1)).toEqual([0, 0.25]);
  });

  it('a crop turns with the photo, and back', () => {
    const c = { x: 0.1, y: 0.2, w: 0.3, h: 0.5 };
    const cw = turnRect(c, 1);
    // The crop's top-left corner was its bottom-left before the turn.
    expect(cw).toEqual({ x: 0.3, y: 0.1, w: 0.5, h: 0.3 });
    expect(turnRect(cw, -1)).toEqual(c);
    // Four turns, the same crop.
    expect(turnRect(turnRect(turnRect(cw, 1), 1), 1)).toEqual(c);
  });

  it('every kind of mask component moves, and lengths stay', () => {
    const m: Mask = {
      invert: true,
      op: [
        { mode: 'add', shape: 'brush', stroke: [{ size: 0.05, hardness: 0.5, points: [0.1, 0.2, 0.3, 0.4] }] },
        { mode: 'add', shape: 'linear', from: [0, 0.5], to: [1, 0.5] },
        { mode: 'add', shape: 'radial', from: [0.5, 0.5], to: [0.6, 0.5], hardness: 0.8 },
        { mode: 'add', shape: 'rect', center: [0.2, 0.3], size: [0.4, 0.1], angle: 10 },
        { mode: 'add', shape: 'path', points: [[0.1, 0.1], [0.5, 0.2, 0.6, 0.2]] },
        { mode: 'subtract', shape: 'brightness', low: 0.1, high: 0.9, soft: 0.1 },
      ],
    };
    const t = turnMask(m, 1);
    expect(t.invert).toBe(true);
    const [brush, linear, radial, rect, path, bright] = t.op!;
    expect(brush.shape === 'brush' && brush.stroke[0]).toEqual({ size: 0.05, hardness: 0.5, points: [0.8, 0.1, 0.6, 0.3] });
    expect(linear.shape === 'linear' && [linear.from, linear.to]).toEqual([[0.5, 0], [0.5, 1]]);
    expect(radial.shape === 'radial' && radial.hardness).toBe(0.8);
    expect(rect.shape === 'rect' && [rect.center, rect.size, rect.angle]).toEqual([[0.7, 0.2], [0.1, 0.4], 10]);
    expect(path.shape === 'path' && path.points).toEqual([[0.9, 0.1], [0.8, 0.5, 0.8, 0.6]]);
    expect(bright).toEqual(m.op![5]);
    // And back.
    expect(turnMask(t, -1)).toEqual(m);
  });

  it("Retouch's spots and their sources move", () => {
    const text = writeSpots([{ heal: true, x: 0.2, y: 0.3, r: 0.02, sx: 0.25, sy: 0.3, feather: 0.3, opacity: 1 }]);
    const [s] = readSpots(turnSpots(text, 1));
    expect([s.x, s.y, s.sx, s.sy, s.r]).toEqual([0.7, 0.2, 0.7, 0.25, 0.02]);
  });

  it('the frame counts turns round and turns its tilts', () => {
    expect(turnFrame(undefined, 1)).toEqual({ turns: 1 });
    expect(turnFrame({ turns: 3 }, 1)).toBeUndefined();
    expect(turnFrame(undefined, -1)).toEqual({ turns: 3 });
    // Clockwise: vertical v to horizontal v, horizontal h to vertical -h.
    expect(turnFrame({ angle: 2, vertical: 20, horizontal: 10 }, 1)).toEqual({
      angle: 2,
      turns: 1,
      vertical: -10,
      horizontal: 20,
    });
    expect(turnFrame(turnFrame({ vertical: 20, horizontal: 10 }, 1), -1)).toEqual({ vertical: 20, horizontal: 10 });
  });
});
