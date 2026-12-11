import { describe, expect, it } from 'vitest';
import { ANSWER_WAIT, heldFlush, heldStep, holding, UNHIDDEN_WAIT, type Holding } from './heldStatus';

type S = { name: string };
const state = (name: string): S => ({ name });

/** The holding after each render in turn: `[state, asking, says]`. */
function renders(first: S, steps: [S, boolean, boolean?][]): Holding<S> {
  let now = holding(first, false);
  for (const [next, asking, says] of steps) now = heldStep(now, next, asking, says ?? false);
  return now;
}

/** What the status line says for the holding's state: the messages before its own, by name. */
function said(now: Holding<S>): string[] | null {
  return now.said !== null && now.said.for === now.state ? [...now.said.before, now.state].map((each) => each.name) : null;
}

describe('a status written while a question is open (#1061)', () => {
  const opened = state('opened');
  const discarded = state('recoveryDiscarded');
  const reportDiscarded = state('reportDiscarded');

  it('is not held when nothing was written while asking', () => {
    const now = renders(opened, [
      [opened, true],
      [opened, false],
    ]);
    expect(said(now)).toBeNull();
    expect(now.waiting).toBeNull();
  });

  it('is said with the answer’s own status, which follows the question closing', () => {
    let now = renders(opened, [
      [opened, true],
      [discarded, true],
      // Discard of the report's question: it closes, its status comes after.
      [discarded, false, true],
    ]);
    expect(said(now)).toBeNull();
    expect(now.waiting).toEqual([discarded]);
    expect(now.wait).toBe(ANSWER_WAIT);
    now = heldStep(now, reportDiscarded, false, false);
    expect(said(now)).toEqual(['recoveryDiscarded', 'reportDiscarded']);
    // Said once: the next status is its own alone.
    now = heldStep(now, state('nameChanged'), false, false);
    expect(said(now)).toBeNull();
  });

  it('is said again alone, as news, a moment after the page is shown again, when the answer writes nothing (Not now)', () => {
    let now = renders(opened, [
      [opened, true],
      [discarded, true],
      [discarded, false, false],
    ]);
    // Not in the change that shows the page again: it would not be heard.
    expect(said(now)).toBeNull();
    expect(now.wait).toBe(UNHIDDEN_WAIT);
    now = heldFlush(now);
    expect(said(now)).toEqual(['recoveryDiscarded']);
    // A key of its own, not the state's: the region holds new text.
    expect(now.said!.key).not.toBe(discarded);
  });

  it('holds across a question that closes and the next that opens', () => {
    let now = renders(opened, [
      [opened, true],
      // The recovery question closes; the report's opens at once after.
      [opened, false, true],
      [opened, true],
      [discarded, true],
    ]);
    expect(now.held).toEqual([discarded]);
    now = heldStep(now, discarded, false, true);
    now = heldStep(now, reportDiscarded, false, false);
    expect(said(now)).toEqual(['recoveryDiscarded', 'reportDiscarded']);
  });

  it('keeps each status written while asking, in order', () => {
    const filed = state('agentFiled');
    const now = renders(opened, [
      [opened, true],
      [discarded, true],
      [filed, true],
      [filed, false, false],
    ]);
    expect(said(heldFlush(now))).toEqual(['recoveryDiscarded', 'agentFiled']);
  });

  it('says a status written in the render the question closes in with the held, a moment after', () => {
    const now = renders(opened, [
      [opened, true],
      [discarded, true],
      [reportDiscarded, false, true],
    ]);
    expect(said(now)).toBeNull();
    expect(now.wait).toBe(UNHIDDEN_WAIT);
    expect(said(heldFlush(now))).toEqual(['recoveryDiscarded', 'reportDiscarded']);
  });

  it('is said alone when the answer that was to write its own writes none, not with a later message', () => {
    let now = renders(opened, [
      [opened, true],
      [discarded, true],
      [discarded, false, true],
    ]);
    now = heldFlush(now);
    expect(said(now)).toEqual(['recoveryDiscarded']);
    now = heldStep(now, state('nameChanged'), false, false);
    expect(said(now)).toBeNull();
  });
});
