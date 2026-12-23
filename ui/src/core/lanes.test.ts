import { describe, expect, it } from 'vitest';
import type { Core } from './Core';
import { DROPPED, withLanes } from './lanes';

/** A promise the test settles. */
function deferred<T = unknown>() {
  let resolve!: (value: T) => void;
  let reject!: (error: unknown) => void;
  const promise = new Promise<T>((yes, no) => {
    resolve = yes;
    reject = no;
  });
  return { promise, resolve, reject };
}

/**
 * Lets the lanes take their turn: a task, after the promises settled now.
 * They take it by a message, which Node gives before it runs an immediate;
 * a timer may come first on a busy machine. Again, for what a turn settles.
 */
const turn = async () => {
  for (let round = 0; round < 3; round += 1) await new Promise<void>((resolve) => setImmediate(resolve));
};

/**
 * A core whose every call is held until the test answers it: `sent` lists
 * the calls in the order they reached it, `answer` settles the oldest
 * waiting call of a name.
 */
function heldCore() {
  const sent: string[] = [];
  const held: { method: string; done: ReturnType<typeof deferred> }[] = [];
  const call = (method: string) => () => {
    sent.push(method);
    const done = deferred();
    held.push({ method, done });
    return done.promise;
  };
  const core = {
    open: call('open'),
    cancelOpen: call('cancelOpen'),
    setText: call('setText'),
    undo: call('undo'),
    diagram: call('diagram'),
    outline: call('outline'),
    history: call('history'),
    problems: call('problems'),
    glossary: call('glossary'),
    evidence: call('evidence'),
    review: call('review'),
    dispose: () => {
      sent.push('dispose');
    },
    recovery: { keep: call('recovery.keep') },
    recent: { remember: call('recent.remember') },
    library: { list: call('library.list'), text: call('library.text') },
    patternSummary: call('patternSummary'),
  } as unknown as Core;
  const answer = (method: string, value: unknown = null) => {
    const at = held.findIndex((each) => each.method === method);
    if (at < 0) throw new Error(`${method} is not waiting`);
    const [{ done }] = held.splice(at, 1);
    done.resolve(value);
  };
  const fail = (method: string) => {
    const at = held.findIndex((each) => each.method === method);
    const [{ done }] = held.splice(at, 1);
    done.reject(new Error('core-poisoned'));
  };
  return { core, sent, answer, fail };
}

describe('the two lanes', () => {
  it('sends the commands and their answers at once, in the order made, ahead of the derived reads asked before them', async () => {
    const { core, sent, answer } = heldCore();
    let onScreen = 1;
    const laned = withLanes(core, () => onScreen);
    const edited = laned.setText('a', 'name', 'x');
    const problems = laned.derived('problems', 1);
    void laned.undo();
    await turn();
    // The read waits behind both commands.
    expect(sent).toEqual(['setText', 'undo']);
    // The command's caller asks for its answers as soon as it is answered:
    // they go before the read, which the next revision drops.
    const answers = edited.then(() => {
      onScreen = 2;
      return Promise.all([laned.diagram(), laned.outline()]);
    });
    answer('setText');
    answer('undo');
    await turn();
    expect(sent).toEqual(['setText', 'undo', 'diagram', 'outline']);
    answer('diagram');
    answer('outline');
    await answers;
    expect(await problems).toBe(DROPPED);
    await turn();
    expect(sent).not.toContain('problems');
  });

  it('sends one derived read at a time, once nothing of the first lane is on its way', async () => {
    const { core, sent, answer } = heldCore();
    const laned = withLanes(core, () => 3);
    const problems = laned.derived('problems', 3);
    const glossary = laned.derived('glossary', 3);
    await turn();
    expect(sent).toEqual(['problems']);
    answer('problems', { revision: 3 });
    expect(await problems).toEqual({ revision: 3 });
    await turn();
    expect(sent).toEqual(['problems', 'glossary']);
    answer('glossary', { revision: 3, packages: [] });
    expect(await glossary).toEqual({ revision: 3, packages: [] });
  });

  it('sends a command at once while a derived read is on its way, and holds the next read until it is answered', async () => {
    const { core, sent, answer } = heldCore();
    const laned = withLanes(core, () => 1);
    void laned.derived('problems', 1);
    const evidence = laned.derived('evidence', 1);
    await turn();
    expect(sent).toEqual(['problems']);
    // The edit waits at most for the read already sent.
    const edited = laned.setText('a', 'name', 'x');
    expect(sent).toEqual(['problems', 'setText']);
    answer('problems');
    await turn();
    // The command is on its way: the next read waits for it.
    expect(sent).toEqual(['problems', 'setText']);
    answer('setText', 'applied');
    expect(await edited).toBe('applied');
    await turn();
    expect(sent).toEqual(['problems', 'setText', 'evidence']);
    answer('evidence');
    await evidence;
  });

  it('drops a read its asker no longer wants, or of a revision no longer on screen, unsent', async () => {
    const { core, sent, answer } = heldCore();
    let onScreen: number | null = 1;
    let wanted = true;
    const laned = withLanes(core, () => onScreen);
    const edited = laned.setText('a', 'name', 'x');
    const review = laned.derived('review', 1, () => wanted);
    const glossary = laned.derived('glossary', 1);
    const evidence = laned.derived('evidence', 2);
    wanted = false;
    onScreen = 2;
    answer('setText');
    await edited;
    expect(await review).toBe(DROPPED);
    expect(await glossary).toBe(DROPPED);
    await turn();
    // The read of the revision on screen is sent.
    expect(sent).toEqual(['setText', 'evidence']);
    answer('evidence', { revision: 2 });
    expect(await evidence).toEqual({ revision: 2 });
    // Nothing open: nothing derived is sent.
    onScreen = null;
    expect(await laned.derived('problems', 2)).toBe(DROPPED);
  });

  it('frees each lane when its call fails, so a refused or poisoned call holds nothing', async () => {
    const { core, sent, answer, fail } = heldCore();
    const laned = withLanes(core, () => 1);
    const edited = laned.setText('a', 'name', 'x');
    const problems = laned.derived('problems', 1);
    const glossary = laned.derived('glossary', 1);
    fail('setText');
    await expect(edited).rejects.toThrow('core-poisoned');
    await turn();
    expect(sent).toEqual(['setText', 'problems']);
    fail('problems');
    await expect(problems).rejects.toThrow('core-poisoned');
    await turn();
    expect(sent).toEqual(['setText', 'problems', 'glossary']);
    answer('glossary');
    await glossary;
  });

  it('counts the calls of the recovery copy and the like in the first lane, and answers a call that is not a promise at once', async () => {
    const { core, sent, answer } = heldCore();
    const laned = withLanes(core, () => 1);
    const kept = laned.recovery.keep('case.sacm', 1);
    const problems = laned.derived('problems', 1);
    await turn();
    expect(sent).toEqual(['recovery.keep']);
    answer('recovery.keep', 'kept');
    expect(await kept).toBe('kept');
    await turn();
    expect(sent).toEqual(['recovery.keep', 'problems']);
    answer('problems');
    await problems;
    laned.dispose();
    expect(sent).toContain('dispose');
    // The same function each time it is read.
    expect(laned.recovery.keep).toBe(laned.recovery.keep);
    expect(laned.setText).toBe(laned.setText);
  });

  it('sends a derived read asked as a call in the second lane, and never drops it', async () => {
    const { core, sent, answer } = heldCore();
    let onScreen = 1;
    const laned = withLanes(core, () => onScreen);
    const edited = laned.setText('a', 'name', 'x');
    const review = laned.review();
    onScreen = 2;
    await turn();
    expect(sent).toEqual(['setText']);
    answer('setText');
    await edited;
    await turn();
    expect(sent).toEqual(['setText', 'review']);
    answer('review', { revision: 4 });
    expect(await review).toEqual({ revision: 4 });
  });

  it('holds nothing for an open’s Cancel, which must not wait for anything', async () => {
    const { core, sent, answer } = heldCore();
    const told: string[] = [];
    const laned = withLanes(core, () => 1, (method, lane) => told.push(`${lane}:${method}`));
    const opened = laned.open(new Uint8Array(), 'case.sacm');
    const problems = laned.derived('problems', 1);
    void laned.cancelOpen();
    expect(sent).toEqual(['open', 'cancelOpen']);
    answer('open');
    await opened;
    await turn();
    // The Cancel still unanswered holds back no derived read.
    expect(sent).toEqual(['open', 'cancelOpen', 'problems']);
    expect(told).toEqual(['first:open', 'second:problems']);
    answer('problems');
    await problems;
    answer('cancelOpen');
  });

  it('holds nothing for a recent file kept, which no one waits for', async () => {
    const { core, sent, answer } = heldCore();
    const laned = withLanes(core, () => 1);
    void laned.recent.remember('case.sacm', new Uint8Array(), { result: 'opened', revision: 1 } as never);
    const problems = laned.derived('problems', 1);
    await turn();
    expect(sent).toEqual(['recent.remember', 'problems']);
    answer('problems');
    await problems;
    answer('recent.remember');
  });

  it('tells what it sends, and in which lane', async () => {
    const { core, answer } = heldCore();
    const told: string[] = [];
    const laned = withLanes(core, () => 1, (method, lane) => told.push(`${lane}:${method}`));
    const edited = laned.setText('a', 'name', 'x');
    const problems = laned.derived('problems', 1);
    answer('setText');
    await edited;
    await turn();
    answer('problems');
    await problems;
    expect(told).toEqual(['first:setText', 'second:problems']);
  });

  it('holds nothing while the pattern library is listed, and reads its summaries one at a time in the second lane', async () => {
    const { core, sent, answer } = heldCore();
    const told: string[] = [];
    const laned = withLanes(core, () => 1, (method, lane) => told.push(`${lane}:${method}`));
    // A folder on a drive that does not answer: the listing and a file's text are never answered here.
    void laned.library.list();
    void laned.library.text('a');
    const problems = laned.derived('problems', 1);
    await turn();
    expect(sent).toEqual(['library.list', 'library.text', 'problems']);
    answer('problems');
    await problems;

    const first = laned.patternSummary('one');
    const second = laned.patternSummary('two');
    const glossary = laned.derived('glossary', 1);
    await turn();
    expect(sent.slice(3)).toEqual(['patternSummary']);
    // A command goes at once, while a summary is on its way.
    const edited = laned.setText('a', 'name', 'x');
    expect(sent.slice(3)).toEqual(['patternSummary', 'setText']);
    answer('patternSummary', { kind: 'refused', code: 'AF-EDIT-094' });
    expect(await first).toEqual({ kind: 'refused', code: 'AF-EDIT-094' });
    await turn();
    expect(sent.slice(3)).toEqual(['patternSummary', 'setText']);
    answer('setText');
    await edited;
    await turn();
    expect(sent.slice(3)).toEqual(['patternSummary', 'setText', 'patternSummary']);
    answer('patternSummary');
    await second;
    await turn();
    expect(sent.slice(3)).toEqual(['patternSummary', 'setText', 'patternSummary', 'glossary']);
    answer('glossary');
    await glossary;
    expect(told).toEqual(['second:problems', 'second:patternSummary', 'first:setText', 'second:patternSummary', 'second:glossary']);
  });
});
