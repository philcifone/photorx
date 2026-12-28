import { describe, expect, it } from 'vitest';
import type { EffectGroup as EffectGroupId } from './types';
import { groupEffects, paramShown, stepUsesSamples, usesSamples } from './palette';
import type { EffectGroup, EffectInfo } from './types';

const GROUP: Record<string, EffectGroup> = {
  invert: 'data',
  bitcrush: 'data',
  backwards: 'data',
  shift: 'data',
  shuffle: 'data',
  pixelsort: 'pixel',
};

const fx = (id: string): EffectInfo => ({
  id,
  group: GROUP[id] ?? 'audio',
  version: 1,
  audacity: '',
  summary: '',
  details: '',
  random_within: false,
  exact_preview: false,
  params: [],
});

describe('groupEffects', () => {
  it('splits the groups, in picker order', () => {
    const ids = ['shuffle', 'pixelsort', 'echo', 'stutter', 'reverb', 'shift', 'delay', 'amplify', 'bitcrush', 'backwards', 'speed', 'phaser'];
    const groups = groupEffects(ids.map(fx));
    expect(groups.map((g) => [g.label, g.effects.map((e) => e.id)])).toEqual([
      ['Delay', ['echo', 'delay', 'reverb']],
      ['Distortion', ['amplify', 'bitcrush']],
      ['Modulation', ['phaser']],
      ['Tempo', ['speed']],
      ['Data', ['backwards', 'shift', 'shuffle']],
      ['Pixel', ['pixelsort', 'stutter']],
    ]);
  });

  // photoRx: its tools by what they are for, wherever the server has them.
  it('shows photoRx tools under Light, Color, EQ, Fix and Effects', () => {
    const server: Record<string, EffectGroupId> = {
      exposure: 'light',
      curves: 'light',
      detaileq: 'light',
      zoneeq: 'light',
      dehaze: 'light',
      whitebalance: 'color',
      vibrance: 'color',
      channelmixer: 'color',
      hueeq: 'color',
      neutralseq: 'color',
      sharpen: 'pixel',
      lens: 'pixel',
      retouch: 'pixel',
      collage: 'pixel',
      grain: 'pixel',
      graymix: 'color',
      print: 'light',
      toning: 'color',
      vignette: 'light',
      invert: 'color',
    };
    const groups = groupEffects(Object.entries(server).map(([id, group]) => ({ ...fx(id), group })));
    expect(groups.map((g) => [g.label, g.effects.map((e) => e.id)])).toEqual([
      ['Black & White', ['graymix', 'print', 'toning', 'grain']],
      ['Light', ['exposure', 'curves']],
      ['Color', ['whitebalance', 'vibrance', 'channelmixer']],
      ['EQ', ['zoneeq', 'detaileq', 'hueeq', 'neutralseq']],
      ['Fix', ['lens', 'retouch', 'sharpen', 'dehaze']],
      ['Effects', ['vignette', 'invert', 'collage']],
    ]);
    // Still photo tools: no encoding.
    expect(usesSamples({ ...fx('zoneeq'), group: 'light' })).toBe(false);
  });

  it('moves stutter and invert to another group for display only', () => {
    const groups = groupEffects([{ ...fx('invert'), group: 'color' }, fx('stutter')]);
    expect(groups.map((g) => g.id)).toEqual(['effects', 'pixel']);
    // They still read samples.
    expect(usesSamples(fx('stutter'))).toBe(true);
    expect(stepUsesSamples(fx('invert'), {})).toBe(true);
  });

  it('splits the filters along the Audacity menu, the photo groups last', () => {
    const ids = ['invert', 'eq', 'lowpass', 'pitch', 'freeze', 'basstreble', 'denoise', 'pluck'];
    const groups = groupEffects(ids.map((id) => ({ ...fx(id), group: id === 'invert' ? 'color' : 'filter' })));
    expect(groups.map((g) => [g.label, g.effects.map((e) => e.id)])).toEqual([
      ['Delay', ['pluck']],
      ['Tempo', ['pitch']],
      ['EQ', ['basstreble', 'eq']],
      ['Filters', ['lowpass']],
      ['Spectral', ['denoise', 'freeze']],
      ['Effects', ['invert']],
    ]);
  });

  it('puts unknown effects last in their group and drops empty groups', () => {
    const groups = groupEffects([fx('wobble'), fx('echo')]);
    expect(groups).toHaveLength(1);
    expect(groups[0].effects.map((e) => e.id)).toEqual(['echo', 'wobble']);
  });

  it('knows pixel effects ignore the sample settings', () => {
    expect(usesSamples(fx('pixelsort'))).toBe(false);
    // photoRx: and so do its tool groups (D-52).
    expect(usesSamples({ ...fx('exposure'), group: 'light' })).toBe(false);
    expect(usesSamples(fx('echo'))).toBe(true);
  });
});

describe('invert modes (D-84)', () => {
  const invert: EffectInfo = {
    ...fx('invert'),
    params: [{ name: 'mode', kind: 'choice', default: 'samples', help: '', choices: ['samples', 'hue', 'solarize'] }],
  } as EffectInfo;

  it('uses the encoding only in samples mode, the default', () => {
    expect(stepUsesSamples(invert, {})).toBe(true);
    expect(stepUsesSamples(invert, { mode: 'samples' })).toBe(true);
    expect(stepUsesSamples(invert, { mode: 'hue' })).toBe(false);
    expect(stepUsesSamples(fx('echo'), { mode: 'hue' })).toBe(true);
    expect(stepUsesSamples(fx('pixelsort'), {})).toBe(false);
  });

  it('shows channel and threshold only where they apply', () => {
    expect(paramShown(invert, 'channel', {})).toBe(false);
    expect(paramShown(invert, 'channel', { mode: 'solarize' })).toBe(true);
    expect(paramShown(invert, 'threshold', { mode: 'solarize' })).toBe(true);
    expect(paramShown(invert, 'threshold', { mode: 'hue' })).toBe(false);
    expect(paramShown(invert, 'mode', { mode: 'hue' })).toBe(true);
  });
});
