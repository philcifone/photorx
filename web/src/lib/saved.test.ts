import { describe, expect, it } from 'vitest';
import { Delivery, headline } from './saved.svelte';

describe('what photoRx says', () => {
  it('keeps what failed until it was read, whatever news comes', () => {
    const d = new Delivery();
    d.say('Not undone', 'The photo was edited since the turn.');
    d.tell('Saved a.jpg');
    d.dismiss(d.notice!.n);
    expect(d.notice).toBeNull();
    expect(d.troubles.map((t) => t.name)).toEqual(['Not undone']);
    d.heard(d.troubles[0].n);
    expect(d.troubles).toEqual([]);
  });

  it('says the same thing once', () => {
    const d = new Delivery();
    d.say('A', 'why');
    d.say('B', 'why');
    d.say('A', 'why');
    expect(d.troubles.map((t) => t.name)).toEqual(['B', 'A']);
  });

  it('leaves newer news up when the time of the last one is over', () => {
    const d = new Delivery();
    d.tell('one');
    const first = d.notice!.n;
    d.tell('two');
    d.dismiss(first);
    expect(d.notice?.name).toBe('two');
  });

  it('has a headline where the reason starts with one', () => {
    expect(headline('Not saved yet: the server did not answer. Trying again.')).toEqual({ title: 'Not saved yet', detail: 'The server did not answer. Trying again.' });
    expect(headline('Not saved yet. Trying again.')).toEqual({ title: 'Not saved yet. Trying again.' });
    expect(headline('No room on the disk')).toEqual({ title: 'No room on the disk' });
  });
});
