import { describe, expect, it } from 'vitest';
import type { ParamInfo, ToolInfo } from './api';
import { History, fromSlider, moved, newStep, shown, toSlider, untouched, withParam, without } from './steps';

const p = (name: string, kind: ParamInfo['kind'], min: number | null, max: number | null, def: string): ParamInfo => ({
  name,
  kind,
  min,
  max,
  choices: null,
  default: def,
  help: '',
});

const levels: ToolInfo = {
  id: 'levels',
  name: 'Levels',
  summary: '',
  params: [p('black', 'int', 0, 254, '0'), p('gamma', 'float', 0.1, 10, '1'), p('opacity', 'float', 0, 1, '1')],
};

describe('steps', () => {
  it('start at the defaults and change one setting at a time', () => {
    const s = newStep(levels);
    expect(untouched(s, levels)).toBe(true);
    const list = withParam([s], 0, 'black', '20');
    expect(list[0].params.black).toBe('20');
    expect(s.params.black).toBe('0'); // the old list is left alone
    expect(untouched(list[0], levels)).toBe(false);
  });

  it('move and go', () => {
    const [a, b, c] = ['levels', 'curves', 'hsl'].map((effect) => ({ effect, params: {} }));
    expect(moved([a, b, c], 0, 1)).toEqual([b, a, c]);
    expect(moved([a, b, c], 2, 5)).toEqual([a, b, c]); // already last
    expect(moved([a, b, c], 2, -2)).toEqual([c, a, b]);
    expect(without([a, b, c], 1)).toEqual([a, c]);
  });
});

describe('sliders', () => {
  it('put gamma 1 in the middle of a log scale', () => {
    const gamma = levels.params[1];
    expect(toSlider(gamma, 1)).toBe(500);
    expect(fromSlider(gamma, 500)).toBe('1');
    expect(fromSlider(gamma, 0)).toBe('0.1');
    expect(fromSlider(gamma, 1000)).toBe('10');
  });

  it('run whole numbers straight', () => {
    const black = levels.params[0];
    expect(fromSlider(black, 1000)).toBe('254');
    expect(toSlider(black, 127)).toBe(500);
  });
});

describe('history', () => {
  it('undoes and redoes', () => {
    const h = new History();
    const one = [{ effect: 'levels', params: {} }];
    h.record([]);
    expect(h.undo(one)).toEqual([]);
    expect(h.redo([])).toEqual(one);
    expect(h.canRedo).toBe(false);
  });
});

describe('invert', () => {
  it('shows the threshold for solarize only', () => {
    const tool: ToolInfo = {
      id: 'invert',
      name: 'Invert',
      summary: '',
      params: [
        { ...p('mode', 'choice', null, null, 'negative'), choices: ['negative', 'hue', 'solarize'] },
        p('threshold', 'int', 0, 255, '128'),
      ],
    };
    const s = newStep(tool);
    expect(shown(s, tool.params[1], tool)).toBe(false);
    expect(shown({ ...s, params: { mode: 'solarize' } }, tool.params[1], tool)).toBe(true);
  });
});
