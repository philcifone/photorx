import { describe, expect, it } from 'vitest';
import { placeOf, textsOf, turnEdit, turnFrame, turnLists, turnMask, turnPoint, turnRect, turnSize, turnSpots, turnSteps } from './turn';
import { readSpots, writeSpots } from './spots';
import type { Lists, Mask } from './types';

/** The photo, before it turns. */
const SIZE = { w: 3000, h: 2000 };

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
    const t = turnMask(m, 1, SIZE);
    expect(t.invert).toBe(true);
    const [brush, linear, radial, rect, path, bright] = t.op!;
    expect(brush.shape === 'brush' && brush.stroke[0]).toEqual({ size: 0.05, hardness: 0.5, points: [0.8, 0.1, 0.6, 0.3] });
    expect(linear.shape === 'linear' && [linear.from, linear.to]).toEqual([[0.5, 0], [0.5, 1]]);
    expect(radial.shape === 'radial' && radial.hardness).toBe(0.8);
    expect(rect.shape === 'rect' && [rect.center, rect.size, rect.angle]).toEqual([[0.7, 0.2], [0.1, 0.4], 10]);
    expect(path.shape === 'path' && path.points).toEqual([[0.9, 0.1], [0.8, 0.5, 0.8, 0.6]]);
    expect(bright).toEqual(m.op![5]);
    // And back.
    expect(turnMask(t, -1, { w: 2000, h: 3000 })).toEqual(m);
  });

  it("Retouch's spots and their sources move", () => {
    const text = writeSpots([{ heal: true, x: 0.2, y: 0.3, r: 0.02, sx: 0.25, sy: 0.3, feather: 0.3, opacity: 1 }]);
    const [s] = readSpots(turnSpots(text, 1));
    expect([s.x, s.y, s.sx, s.sy, s.r]).toEqual([0.7, 0.2, 0.7, 0.25, 0.02]);
    // A brush stroke, every point of it; and back.
    const stroke = 'b 0.2000 0.3000 0.0040 0.2000 0.3300 0.30 1.00 0.5000 0.4000';
    expect(turnSpots(stroke, 1)).toBe('b 0.7000 0.2000 0.0040 0.6700 0.2000 0.30 1.00 0.6000 0.5000');
    expect(turnSpots(turnSpots(stroke, 1), -1)).toBe(stroke);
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

  const blank = { encoding: 'u8', channels: 1 as const, steps: [] };
  const brush = (x: number, y: number) => ({
    op: [{ mode: 'add' as const, shape: 'brush' as const, stroke: [{ size: 0.1, hardness: 1, points: [x, y] }] }],
  });

  it("the cull view's Turn: a photo with no edit gets one holding only the turn", () => {
    const t = turnEdit({ recipe: null, state: null }, 1, blank)!;
    expect(t.recipe).toEqual({ ...blank, frame: { turns: 1 } });
    expect(t.state).toBeNull();
  });

  it("the cull view's Turn moves the crop and masks; a smush keeps its steps and records its turn", () => {
    const step = { effect: 'exposure', seed: '0', params: {}, mask: brush(0, 0.25) };
    const recipe = {
      ...blank,
      crop: { x: 0.1, y: 0.2, w: 0.3, h: 0.5 },
      crop_result: true,
      frame: { turns: 3 },
      steps: [step],
      smush: { picture: 'p', count: 1, jams: [step] },
    };
    const state = { steps: [{ ...step, uid: 'a', enabled: true }], smush: { picture: 'p', count: 1, jams: [{ ...step, uid: 'b', enabled: true }] } };
    const t = turnEdit({ recipe, state }, 1, blank);
    expect(t.recipe!.frame).toEqual({ smush_turns: 3 });
    expect(t.recipe!.crop).toEqual({ x: 0.3, y: 0.1, w: 0.5, h: 0.3 });
    for (const s of [t.recipe!.steps[0], t.state!.steps![0]]) {
      const op = s.mask!.op![0];
      expect(op.shape === 'brush' && op.stroke[0].points).toEqual([0.75, 0]);
    }
    // The smushed steps stay as their picture was made.
    expect(t.recipe!.smush!.jams![0]).toEqual(step);
    // Turned back to where it was smushed: nothing to record.
    expect(turnEdit(t, -1, blank).recipe!.frame).toEqual({ turns: 3 });
  });

  it('named masks and pieces turn, in the setlist and in the list', () => {
    const lists: Lists = {
      masks: [{ name: 'Coat', op: [{ mode: 'add', shape: 'ellipse', center: [0.2, 0.3], size: [0.4, 0.1] }] }],
      pieces: [{ mask: 1, center: [0.2, 0.3], copy: [{ offset: [0.1, 0.25], flip: true }] }],
    };
    const t = turnEdit({ recipe: { ...blank, ...lists }, state: { steps: [], ...lists } }, 1, blank);
    for (const r of [t.recipe!, t.state!]) {
      expect(r.masks![0].op![0]).toMatchObject({ center: [0.7, 0.2], size: [0.1, 0.4] });
      expect(r.pieces![0].center).toEqual([0.7, 0.2]);
      expect(r.pieces![0].copy![0]).toEqual({ offset: [-0.25, 0.1], flip: true, angle: 180 });
    }
    // All the way round, it is where it was.
    expect(turnLists(lists, 1, SIZE, 4)).toEqual({ ...lists, pieces: [{ ...lists.pieces![0], copy: [{ offset: [0.1, 0.25], flip: true, angle: 0 }] }] });
  });

  it('a smush without its steps turns too', () => {
    const t = turnEdit({ recipe: { ...blank, smush: { picture: 'p', count: 2 } }, state: null }, 1, blank);
    expect(t.recipe!.frame).toEqual({ turns: 1, smush_turns: 0 });
  });
});


describe('what a render shows', () => {
  it('knows its size the way up it was asked for', () => {
    const s = { w: 6240, h: 4160 };
    expect(turnSize(s, 1)).toEqual({ w: 4160, h: 6240 });
    expect(turnSize(s, 2)).toEqual(s);
  });

  it('lines up only with a picture framed the same', () => {
    const crop = { x: 0, y: 0, w: 0.5, h: 1 };
    expect(placeOf({ crop })).toBe(placeOf({ crop: { ...crop }, frame: null }));
    expect(placeOf({ crop })).not.toBe(placeOf({}));
    // Upside down has the same shape, and still does not line up.
    expect(placeOf({ frame: { turns: 2 } })).not.toBe(placeOf({}));
  });
});

describe('words', () => {
  const blank = { encoding: 'u8', channels: 1 as const, steps: [] };
  const text = { words: 'Up', font: 'anton', size: 0.1, at: [0.1, 0.2] as [number, number], width: 0.4, color: '#ffffff' };
  const { color: _, ...letters } = text;
  const edit = {
    recipe: {
      ...blank,
      masks: [{ name: 'A', op: [{ shape: 'text' as const, mode: 'add' as const, ...letters }] }],
      steps: [{ effect: 'text', seed: '1', params: {}, text }],
    },
    state: null,
  };

  it('stay upright, their middle going with the photo, and come back', () => {
    const once = turnEdit(edit, 1, blank, SIZE);
    const at = once.recipe!.steps[0].text!.at;
    // The middle: (0.3, 0.29) of 3000 x 2000 goes to (0.71, 0.3) of 2000 x 3000.
    expect(at[0] + (0.4 * 3000) / 2 / 2000).toBeCloseTo(0.71);
    expect(at[1] + (1.2 * 0.1 * 3000) / 2 / 3000).toBeCloseTo(0.3);
    expect(once.recipe!.masks![0].op![0]).toMatchObject({ at });
    const back = turnEdit(once, -1, blank, { w: 2000, h: 3000 }).recipe!.steps[0].text!;
    expect(back.at[0]).toBeCloseTo(0.1, 4);
    expect(back.at[1]).toBeCloseTo(0.2, 4);
  });

  it('are all found in a saved edit', () => {
    expect(textsOf(edit).map((t) => t.words)).toEqual(['Up', 'Up']);
    expect(textsOf({ recipe: null, state: null })).toEqual([]);
  });
});

it('a drawn shape turns with the photo, its gradient too, and comes back', () => {
  const shape = { shape: 'ellipse' as const, center: [0.3, 0.2] as [number, number], size: [0.4, 0.1] as [number, number], fill: '#d79921', fill_to: '#161616' };
  const step = { uid: 'a', effect: 'shape', seed: '1', params: {}, enabled: true, shape };
  const once = turnSteps([step], 1, { w: 3000, h: 2000 });
  expect(once[0].shape).toEqual({ ...shape, center: [0.8, 0.3], size: [0.1, 0.4], turn: 90 });
  expect(turnSteps(once, -1, { w: 2000, h: 3000 })[0].shape).toEqual(shape);
});
