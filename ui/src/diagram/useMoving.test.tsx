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

let answer: (targets: MoveTargets) => void;
const move = vi.fn();
const connect = vi.fn();
const doc = { connectTargets: vi.fn(() => new Promise<MoveTargets>((resolve) => (answer = resolve))), connect, moveTargets: vi.fn(() => new Promise<MoveTargets>((resolve) => (answer = resolve))), move, moveRefused: vi.fn() } as unknown as CaseDocument;
const targets = (revision: number) => ({ id: 'g2', revision, top: { refusal: null }, nodes: [{ id: 'g1', refusal: null }], lines: [] }) as unknown as MoveTargets;
const outline = [{ id: 'g1', identifier: 'G1' }, { id: 'g2', identifier: 'G2' }] as CaseDocument['outline'];
const menuRequest = { current: 0 };
let root: Root;
let hook: ReturnType<typeof useMoving>;

function Page({ revision }: { revision: number }) {
  const diagram = { revision, diagram: { nodes: [{ id: 'g1', kind: 'goal', away: null }, { id: 'g2', kind: 'goal', away: null }, { id: 'ag1', kind: 'goal', away: { cites: 'x' } }], edges: [] } } as unknown as CaseDocument['diagram'];
  hook = useMoving({ diagram, outline, menuAt: null, setSelected: () => undefined, followEdit: () => undefined, drawnAt: () => null, menuRequest, t: (key, values) => translate('en', key, values), doc });
  return null;
}
const show = (revision: number) => act(async () => root.render(<Page revision={revision} />));

beforeEach(async () => {
  vi.clearAllMocks();
  root = createRoot(document.createElement('div'));
  await show(1);
});
afterEach(() => act(async () => root.unmount()));

describe('a move being chosen', () => {
  it('ends with the revision its places are of', async () => {
    await act(async () => {
      void hook.startMove('g2', false);
      answer(targets(1));
    });
    expect(hook.moving?.identifier).toBe('G2');
    await show(2);
    expect(hook.moving).toBeNull();
  });

  it('is made when the node was dropped before the core answered', async () => {
    await act(async () => void hook.startMove('g2', true));
    await act(async () => hook.endDrag({ on: 'node', id: 'g1' }));
    expect(move).not.toHaveBeenCalled();
    await act(async () => answer(targets(1)));
    expect(move).toHaveBeenCalledOnce();
    expect(move.mock.calls[0]?.[1]).toBe('g1');
    expect(hook.moving).toBeNull();
  });

  it('asks which line an away goal joined to nothing takes, dragged or not, and moves nothing (#1757)', async () => {
    const either = { id: 'ag1', revision: 1, nodes: [{ id: 'g1', refusal: null, support: true, context: true }], lines: [] } as unknown as MoveTargets;
    for (const byDrag of [false, true]) {
      await act(async () => void hook.startMove('ag1', byDrag));
      await act(async () => answer(either));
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
});
