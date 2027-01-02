// @vitest-environment happy-dom
//
// The review asked of the user's agents (DL16): what the shell is told of it,
// and that its finish is announced once, only when the page saw it unfinished.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { Agents, Core, Review, ReviewActivity } from '../core/Core';
import { translate } from '../i18n/messages';
import { requestProgress } from './reviewRequest';
import { useReviewRequest } from './useReviewRequest';
import type { Recording } from './useReviewer';

vi.mock('./reviewRequest', async (original) => ({ ...(await original<typeof import('./reviewRequest')>()), requestProgress: vi.fn() }));

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const tell = vi.fn(async () => undefined);
const core = { agents: { tell } } as unknown as Core;
const doc = { say: vi.fn(), changeReview: vi.fn(), sameFile: () => async () => true };
let recording: Recording = { now: () => 'Ana', ask: async () => 'Ana' };
const asked = (id: string) => ({ requests: [{ id, scope: 'node', nodes: ['g1'], at: 1, kind: 'review', status: { status: 'active' } }], findings: [], marks: [], proposals: [] }) as unknown as Review;
const progress = (done: boolean) =>
  vi.mocked(requestProgress).mockReturnValue({ nodes: ['g1'], checked: new Set(done ? ['g1'] : []), being: new Set(), done, findings: 0, filed: done, open: 0 } as unknown as ReturnType<typeof requestProgress>);

let root: Root;
let hook: ReturnType<typeof useReviewRequest>;

function Page({ review, caseOpen, on, selected, activity }: { review: Review | null; caseOpen: boolean; on: boolean; selected: string | null; activity: ReviewActivity | null }) {
  hook = useReviewRequest(core, {
    opened: 1, caseOpen, review, outline: [], diagram: null, selected, descriptions: [{ id: '_a', identifier: 'ACP1', from: ['g1'], name: null, nameLanguage: null, statement: null, statementLanguage: null }], fileName: 'case.sacm',
    agents: { on, listening: true, activity } as Agents, now: 2, recording, nodeName: (id) => id,
    t: (key, values) => translate('en', key, values), doc, onAsked: () => undefined,
  });
  return null;
}
const show = (review: Review | null, { caseOpen = true, on = true, selected = null as string | null, activity = null as ReviewActivity | null } = {}) =>
  act(async () => root.render(<Page review={review} caseOpen={caseOpen} on={on} selected={selected} activity={activity} />));

beforeEach(() => {
  vi.clearAllMocks();
  progress(false);
  root = createRoot(document.createElement('div'));
});
afterEach(() => act(async () => root.unmount()));

describe('the review asked for', () => {
  it('is told to the shell, and none once the case is closed', async () => {
    await show(asked('R1'));
    expect(tell).toHaveBeenLastCalledWith(expect.objectContaining({ id: 'R1' }), null, 'case.sacm');
    await show(asked('R1'), { caseOpen: false });
    expect(tell).toHaveBeenLastCalledWith(null, null, 'case.sacm');
  });

  it('is told with the element selected, an ACP’s description too, and no line', async () => {
    await show(null, { selected: '_a' });
    expect(tell).toHaveBeenLastCalledWith(null, '_a', 'case.sacm');
    await show(null, { selected: 'E1 G1 S1' });
    expect(tell).toHaveBeenLastCalledWith(null, null, 'case.sacm');
  });

  it('is not told while agents are off', async () => {
    await show(asked('R1'), { on: false });
    expect(hook.reach).toBe(false);
    expect(tell).not.toHaveBeenCalled();
  });

  it('is announced when it finishes, until another takes its place', async () => {
    // The review is read after the file is open.
    await show(null);
    await show(asked('R1'));
    expect(hook.finished).toBeNull();
    progress(true);
    await show({ ...asked('R1') });
    expect(hook.finished).toMatchObject({ id: 'R1', checked: 1, total: 1 });
    progress(false);
    await show(asked('R2'));
    expect(hook.finished).toBeNull();
  });

  it('is not announced when it was finished already as the case opened', async () => {
    await show(null);
    progress(true);
    await show(asked('R1'));
    expect(hook.finished).toBeNull();
  });

  it('is not announced again for each file an agent reads', async () => {
    const at: ReviewActivity = { request: 'R1', asked: 1, client: 'claude-code', title: 'Claude Code', pickedUp: 1, last: 2, node: 'g1', reading: null, nodes: ['g1'] };
    await show(asked('R1'), { activity: at });
    const said = hook.announced;
    expect(said).toContain('Review R1');
    await show(asked('R1'), { activity: { ...at, reading: 'requested' } });
    expect(hook.announced).toBe(said);
  });

  it('marks a node as being checked once an agent is on it, and the marks stay the same object while they say the same (#2040)', async () => {
    const at: ReviewActivity = { request: 'R1', asked: 1, client: 'claude-code', title: null, pickedUp: 1, last: 2, node: null, reading: null, nodes: [] };
    const review = asked('R1');
    await show(review, { activity: at });
    expect([...hook.marks!.being!]).toEqual([]);
    await show(review, { activity: { ...at, node: 'g1', nodes: ['g1'] } });
    const marks = hook.marks;
    expect([...marks!.being!]).toEqual(['g1']);
    await show(review, { activity: { ...at, last: 3, node: 'g1', nodes: ['g1'] } });
    expect(hook.marks).toBe(marks);
  });

  it('marks a node whose id has a space in it', async () => {
    vi.mocked(requestProgress).mockReturnValue({ ...requestProgress({ nodes: [], at: 0 }, null), nodes: ['Goal 3'], being: new Set(['Goal 3']) });
    await show(asked('R1'));
    expect([...hook.marks!.being!]).toEqual(['Goal 3']);
  });
});

it('is asked for under a name: with none given, nothing is asked for and the dialog stays (#1925)', async () => {
  let given: string | null = null;
  recording = { now: () => null, ask: async () => given };
  await show(asked('R1'));
  await act(async () => hook.start('g1'));
  doc.changeReview.mockResolvedValue({ result: 'refused', code: 'x', arguments: [] });
  await act(async () => void (await hook.ask('element')));
  expect(doc.changeReview).not.toHaveBeenCalled();
  expect(hook.asking).not.toBeNull();
  given = 'Bo';
  await act(async () => void (await hook.ask('element')));
  expect(doc.changeReview).toHaveBeenCalledOnce();
  expect(hook.asking).toBeNull();
  recording = { now: () => 'Ana', ask: async () => 'Ana' };
});
