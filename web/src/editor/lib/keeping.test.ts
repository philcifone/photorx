// A saved edit is never lost: not to a slow or broken connection, not to
// leaving early, not to a second tab or device, not to Undo.
//
// The real editor store and the real calls, against a pretend server that
// answers late, fails, or saves and loses its answer.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

type Stored = { recipe: { crop?: { x: number } }; state: unknown; updated_at: number };
type Trouble = 'fine' | 'down' | 'answer lost';

/** Stamps are never used twice, as on the real one. */
let clock = 100;

/** The server's side of an edit, as api.rs has it: one is replaced only by
 *  someone who has read it. */
class PretendServer {
  edits = new Map<number, Stored>();
  /** Every edit saved, in order: `id:x`. */
  log: string[] = [];
  delay: (saving: boolean) => number = () => 20;
  trouble: () => Trouble = () => 'fine';

  /** What photo `id`'s edit is: its crop's x, or null for no edit. */
  x = (id: number) => this.edits.get(id)?.recipe.crop?.x ?? null;

  /** Someone else (another tab, a phone) saves an edit. */
  elsewhere(id: number, x: number) {
    this.edits.set(id, { recipe: { channels: 1, steps: [], crop: crop(x) } as Stored['recipe'], state: { steps: [] }, updated_at: ++clock });
  }

  fetch = async (url: string, init: { method?: string; body?: string } = {}): Promise<Response> => {
    const at = /^\/api\/photos\/(\d+)\/edit(?:\?base=(\d+))?$/.exec(url);
    if (url !== '/api/effects' && !at) return new Promise(() => {}); // renders and the like
    const trouble = this.trouble();
    // Half the wait on the way there, half on the way back.
    await new Promise((ok) => setTimeout(ok, this.delay(!!init.method) / 2));
    if (trouble === 'down') throw new TypeError('Failed to fetch');
    const answer = at ? this.edit(Number(at[1]), init, at[2]) : json([]);
    await new Promise((ok) => setTimeout(ok, this.delay(!!init.method) / 2));
    if (trouble === 'answer lost') throw new TypeError('Failed to fetch');
    return answer;
  };

  private edit(id: number, init: { method?: string; body?: string }, query?: string): Response {
    const now = this.edits.get(id);
    if (!init.method) return json(now ?? { recipe: null, state: null, updated_at: null });
    const body = init.body ? JSON.parse(init.body) : query ? { base: Number(query) } : {};
    const empty = init.method === 'DELETE' || (!body.state && !body.recipe.crop && !body.recipe.frame);
    const same = empty
      ? !now
      : now && JSON.stringify([now.recipe, now.state]) === JSON.stringify([body.recipe, body.state]);
    // `base` left out: a build from before the check.
    if (!same && 'base' in body && (now?.updated_at ?? null) !== body.base)
      return new Response('changed elsewhere', { status: 409 });
    if (same) return json(now ?? { recipe: null, state: null, updated_at: null });
    this.log.push(`${id}:${empty ? null : body.recipe.crop?.x}`);
    if (empty) this.edits.delete(id);
    else this.edits.set(id, { recipe: body.recipe, state: body.state, updated_at: ++clock });
    return json(this.edits.get(id) ?? { recipe: null, state: null, updated_at: null });
  }
}

const json = (v: unknown) => new Response(JSON.stringify(v));
const crop = (x: number) => ({ x, y: 0, w: 0.25, h: 1 });

let server: PretendServer;
vi.stubGlobal('fetch', (url: string, init?: object) => server.fetch(url, init));
const { App } = await import('./app.svelte');
const { restoreEdit, turnSaved } = await import('../../lib/cullturn');

const wait = (ms: number) => vi.advanceTimersByTimeAsync(ms);
const photo = (id: number) => ({ id, name: `${id}.jpg` });
/** A change made on screen: the crop's x says which one it was. */
function change(app: InstanceType<typeof App>, x: number) {
  app.recipe.crop = crop(x);
  app.commit();
}

beforeEach(() => {
  vi.useFakeTimers();
  server = new PretendServer();
});
afterEach(() => void vi.useRealTimers());

describe('an edit outlives', () => {
  it('leaving at once after a change, and coming straight back', async () => {
    server.elsewhere(1, 0.1);
    server.delay = (saving) => (saving ? 6000 : 20);
    const app = new App();
    void app.open(photo(1));
    await wait(5000);
    change(app, 0.2);
    app.close();
    void app.open(photo(1)); // before that save has got there
    await wait(20_000);
    expect(app.recipe.crop?.x).toBe(0.2);
    expect(server.x(1)).toBe(0.2);
  });

  it('a connection that drops as it is saved, after moving to another photo', async () => {
    const app = new App();
    void app.open(photo(1));
    await wait(1000);
    server.trouble = () => 'down';
    change(app, 0.2);
    void app.open(photo(2));
    await wait(5000);
    expect(server.x(1)).toBeNull();
    server.trouble = () => 'fine';
    await wait(60_000);
    expect(server.x(1)).toBe(0.2);
  });

  it('an answer that is lost on the way back', async () => {
    const app = new App();
    void app.open(photo(1));
    await wait(1000);
    server.trouble = () => 'answer lost';
    change(app, 0.2);
    await wait(1000);
    change(app, 0.3);
    await wait(1000);
    expect(app.error).toContain('Not saved yet');
    server.trouble = () => 'fine';
    await wait(60_000);
    expect(server.x(1)).toBe(0.3);
    expect(app.notSaving).toBe(false);
    expect(app.error).toBeNull();
  });

  it('an earlier save that arrives after a later one', async () => {
    const app = new App();
    void app.open(photo(1));
    await wait(1000);
    server.delay = () => 8000;
    change(app, 0.2);
    await wait(700);
    server.delay = () => 20;
    change(app, 0.3);
    await wait(30_000);
    expect(server.x(1)).toBe(0.3);
  });

  it('a change made in another tab: this one says so, and does not save over it', async () => {
    server.elsewhere(1, 0.1);
    const app = new App();
    void app.open(photo(1));
    await wait(1000);
    server.elsewhere(1, 0.5);
    change(app, 0.2);
    await wait(60_000);
    expect(server.x(1)).toBe(0.5);
    expect(app.notSaving).toBe(true);
    expect(app.error).toBeTruthy();
    // Not read yet, and another photo is opened: it is said there, by name.
    const told: string[] = [];
    app.ontrouble = (name, why) => void told.push(name, why);
    void app.open(photo(2));
    expect(app.error).toBeNull();
    expect(told[0]).toBe(photo(1).name);
    expect(told[1]).toContain('changed somewhere else');
  });

  it('a message about saving that was put away comes back when asked for', async () => {
    server.elsewhere(1, 0.1);
    const app = new App();
    void app.open(photo(1));
    await wait(1000);
    server.elsewhere(1, 0.5);
    change(app, 0.2);
    await wait(60_000);
    app.dismissError();
    expect(app.notSaving).toBe(true);
    app.sayUnsaved();
    expect(app.error).toContain('changed somewhere else');
  });

  it('a step this build does not know, though the rest would open', async () => {
    server.edits.set(1, {
      recipe: { crop: crop(0.1) },
      state: { steps: [{ effect: 'from-a-later-version', params: {} }] },
      updated_at: 5,
    });
    const app = new App();
    void app.open(photo(1));
    await wait(1000);
    change(app, 0.2);
    await wait(5000);
    expect(server.edits.get(1)?.updated_at).toBe(5);
    expect(app.notSaving).toBe(true);
  });

  it('undoing a turn made before it', async () => {
    const turned = turnSaved(1, 1);
    await wait(100);
    const t = await turned;
    const app = new App();
    void app.open(photo(1));
    await wait(1000);
    change(app, 0.2);
    app.close();
    await wait(1000);
    const undone = restoreEdit(1, t.before, t.edited).then(
      () => 'put back',
      () => 'refused',
    );
    await wait(1000);
    expect(await undone).toBe('refused');
    expect(server.x(1)).toBe(0.2);
  });

  it('two turns undone one after the other, which does work', async () => {
    server.elsewhere(1, 0.1);
    const before = JSON.stringify(server.edits.get(1)?.recipe);
    const run = async <T>(p: Promise<T>) => (await wait(100), p);
    const a = await run(turnSaved(1, 1));
    const b = await run(turnSaved(1, 1));
    await run(restoreEdit(1, b.before, b.edited));
    await run(restoreEdit(1, a.before, a.edited));
    expect(JSON.stringify(server.edits.get(1)?.recipe)).toBe(before);
  });
});

it('whatever is done, in whatever order, on whatever connection', async () => {
  for (let seed = 1; seed <= 300; seed++) {
    // The same sequence every run (mulberry32).
    let s = seed;
    const roll = () => {
      s = (s + 0x6d2b79f5) | 0;
      let t = Math.imul(s ^ (s >>> 15), 1 | s);
      t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
    server = new PretendServer();
    server.delay = () => roll() * roll() * 6000;
    server.trouble = () => (roll() < 0.15 ? 'down' : roll() < 0.15 ? 'answer lost' : 'fine');
    const app = new App();
    /** The last change made to each photo that the editor took. */
    const last = new Map<number, number>();
    for (const id of [1, 2, 3]) {
      server.elsewhere(id, id / 100);
      last.set(id, id / 100);
    }
    let n = 0;
    const story: string[] = [];
    for (let i = 0; i < 25; i++) {
      const what = roll();
      if (what < 0.35) {
        const id = 1 + Math.floor(roll() * 3);
        story.push(`open ${id}`);
        void app.open(photo(id));
      } else if (what < 0.45) {
        story.push('close');
        app.close();
      } else if (app.doc && app.recipe.crop && !app.notSaving) {
        // Only once its edit is on screen: before that there is nothing
        // to change, and the store is asked to hold still instead.
        const x = 0.1 + ++n / 1000;
        story.push(`change ${app.doc.id} to ${x}, from ${app.recipe.crop.x}`);
        // What is on screen is the latest there is, never an older one.
        expect(app.recipe.crop.x, `seed ${seed}: ${story.join('; ')}`).toBe(last.get(app.doc.id));
        last.set(app.doc.id, x);
        change(app, x);
      } else if (app.doc) {
        (app as unknown as { scheduleSave(): void }).scheduleSave();
      }
      await wait(roll() * 2500);
    }
    app.close();
    server.trouble = () => 'fine';
    await wait(200_000);
    for (const [id, x] of last) expect(server.x(id), `seed ${seed}, photo ${id}: ${story.join('; ')}`).toBe(x);
  }
}, 60_000);
