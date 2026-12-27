// @vitest-environment happy-dom
//
// Moving a node (W21): the places offered are of one revision, and a drop
// before the core's answer is still made.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { MoveTargets } from '../core/Core';
import { translate } from '../i18n/messages';
import type { CaseDocument } from '../document/useDocument';
import { useMoving } from './useMoving';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

/** What the core is asked, in order, each answered apart. */
let asked: { of: 'connect' | 'move'; id: string; answer: (targets: MoveTargets | null) => void }[] = [];
const ask = (of: 'connect' | 'move') => vi.fn((id: string) => new Promise<MoveTargets | null>((answer) => asked.push({ of, id, answer })));
/** Answers the one question asked, which must be `of` the node `id`. */
const answer = (of: 'connect' | 'move', id: string, targets: MoveTargets) => {
  expect(asked.map((one) => [one.of, one.id])).toEqual([[of, id]]);
  asked.pop()!.answer(targets);
};
const setSelected = vi.fn();
const move = vi.fn();
const connect = vi.fn();
const doc = { connectTargets: ask('connect'), connect, moveTargets: ask('move'), move, moveRefused: vi.fn() } as unknown as CaseDocument;
const targets = (revision: number) => ({ id: 'g2', revision, top: { refusal: null }, nodes: [{ id: 'g1', refusal: null }], lines: [] }) as unknown as MoveTargets;
const outline = [{ id: 'g1', identifier: 'G1' }, { id: 'g2', identifier: 'G2' }] as CaseDocument['outline'];
const menuRequest = { current: 0 };
let root: Root;
let hook: ReturnType<typeof useMoving>;

function Page({ revision }: { revision: number }) {
  const diagram = { revision, diagram: { nodes: [{ id: 'g1', kind: 'goal', away: null }, { id: 'g2', kind: 'goal', away: null }, { id: 'ag1', kind: 'goal', away: { cites: 'x' } }, { id: 'r1', kind: 'moduleReference', away: null }], edges: [] } } as unknown as CaseDocument['diagram'];
  hook = useMoving({ diagram, outline, menuAt: null, setSelected, followEdit: () => undefined, drawnAt: () => null, menuRequest, t: (key, values) => translate('en', key, values), doc });
  return null;
}
const show = (revision: number) => act(async () => root.render(<Page revision={revision} />));

beforeEach(async () => {
  vi.clearAllMocks();
  asked = [];
  root = createRoot(document.createElement('div'));
  await show(1);
});
afterEach(() => act(async () => root.unmount()));

describe('a move being chosen', () => {
  it('ends with the revision its places are of', async () => {
    await act(async () => {
      void hook.startMove('g2', false);
      answer('move', 'g2', targets(1));
    });
    expect(hook.moving?.identifier).toBe('G2');
    await show(2);
    expect(hook.moving).toBeNull();
  });

  it('is made when the node was dropped before the core answered', async () => {
    await act(async () => void hook.startMove('g2', true));
    await act(async () => hook.endDrag({ on: 'node', id: 'g1' }));
    expect(move).not.toHaveBeenCalled();
    await act(async () => answer('move', 'g2', targets(1)));
    expect(move).toHaveBeenCalledOnce();
    expect(move.mock.calls[0]?.[1]).toBe('g1');
    expect(hook.moving).toBeNull();
  });

  it('asks which line an away goal or a module reference joined to nothing takes, dragged or not, and moves nothing (#1757)', async () => {
    const either = (id: string) => ({ id, revision: 1, nodes: [{ id: 'g1', refusal: null, support: true, context: true }], lines: [] }) as unknown as MoveTargets;
    for (const [id, byDrag] of [['ag1', false], ['ag1', true], ['r1', false], ['r1', true]] as const) {
      await act(async () => void hook.startMove(id, byDrag));
      await act(async () => answer('connect', id, either(id)));
      expect(hook.moving?.connect).toBe('first');
      await act(async () => (byDrag ? hook.endDrag({ on: 'node', id: 'g1' }) : hook.moveTo('g1')));
      expect(connect).not.toHaveBeenCalled();
      expect(hook.joinAsk?.to).toBe('g1');
      await act(async () => hook.finishConnect(hook.joinAsk!.current, 'g1', true));
      expect(connect).toHaveBeenCalledOnce();
      expect(connect.mock.calls[0]?.[5]).toBe(true);
      expect(hook.moving).toBeNull();
      connect.mockClear();
    }
    expect(move).not.toHaveBeenCalled();
  });

  it('is the one begun last, whichever the core answers first (#1757)', async () => {
    const of = (id: string) => ({ ...targets(1), id }) as MoveTargets;
    // Two from the menu, then a drag that is dropped while both are asked for.
    await act(async () => void hook.startMove('g2', false));
    await act(async () => void hook.startMove('g1', false));
    const [first, second] = asked;
    await act(async () => second!.answer(of('g1')));
    await act(async () => first!.answer(of('g2')));
    expect(hook.moving?.identifier).toBe('G1');
    expect(setSelected.mock.calls).toEqual([['g1']]);

    asked = [];
    await act(async () => void hook.startMove('g1', false));
    await act(async () => void hook.startMove('g2', true));
    await act(async () => hook.endDrag({ on: 'node', id: 'g1' }));
    const [menu, drag] = asked;
    await act(async () => menu!.answer(null));
    expect(move).not.toHaveBeenCalled();
    await act(async () => drag!.answer(of('g2')));
    expect(move).toHaveBeenCalledOnce();
    expect(move.mock.calls[0]?.[1]).toBe('g1');
  });

  it('leaves the drag begun after it as it is (#1757)', async () => {
    // The node of the first asked for is dragged again: its first answer is
    // not the drag's, which is dropped after it.
    await act(async () => void hook.startMove('g2', false));
    await act(async () => void hook.startMove('g2', true));
    const [menu, drag] = asked;
    await act(async () => menu!.answer(null));
    await act(async () => drag!.answer(targets(1)));
    expect(hook.moving?.dragged).toBe(true);
    await act(async () => hook.endDrag({ on: 'node', id: 'g1' }));
    expect(move).toHaveBeenCalledOnce();
  });
});
