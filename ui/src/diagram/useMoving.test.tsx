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
const doc = { moveTargets: vi.fn(() => new Promise<MoveTargets>((resolve) => (answer = resolve))), move, moveRefused: vi.fn() } as unknown as CaseDocument;
const targets = (revision: number) => ({ id: 'g2', revision, top: { refusal: null }, nodes: [{ id: 'g1', refusal: null }], lines: [] }) as unknown as MoveTargets;
const outline = [{ id: 'g1', identifier: 'G1' }, { id: 'g2', identifier: 'G2' }] as CaseDocument['outline'];
const menuRequest = { current: 0 };
let root: Root;
let hook: ReturnType<typeof useMoving>;

function Page({ revision }: { revision: number }) {
  const diagram = { revision, diagram: { nodes: [{ id: 'g1', kind: 'goal' }, { id: 'g2', kind: 'goal' }], edges: [] } } as unknown as CaseDocument['diagram'];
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
});
