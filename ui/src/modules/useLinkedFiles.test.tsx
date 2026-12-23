// @vitest-environment happy-dom
//
// Reading the files a case cites (SF2): which file a pick may stand for, and
// what the core is told of one that cannot be read.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { Core } from '../core/Core';
import { useLinkedFiles } from './useLinkedFiles';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const cited = 'parts/brakes.sacm.xmi';
const core = {
  linkedFiles: vi.fn(async () => [{ document: cited, state: 'unread' }]),
  linkFile: vi.fn(async () => ({ result: 'read' })),
  linkFailed: vi.fn(async () => undefined),
};
const doc = { say: vi.fn(), relinked: vi.fn(async () => undefined) };
let root: Root;
let hook: ReturnType<typeof useLinkedFiles>;

function Page({ open, fileName }: { open: boolean; fileName: string }) {
  const diagram = (open ? { revision: 1, layout: 1 } : null) as Parameters<typeof useLinkedFiles>[1]['diagram'];
  hook = useLinkedFiles(core as unknown as Core, { opened: 1, diagram, fileName, doc });
  return null;
}
const show = (open = true, fileName = 'case.sacm') => act(async () => root.render(<Page open={open} fileName={fileName} />));
const pick = (name: string) => act(async () => hook.pick(cited, new File(['<x/>'], name)));

beforeEach(() => {
  vi.clearAllMocks();
  root = createRoot(document.createElement('div'));
});
afterEach(() => act(async () => root.unmount()));

describe('the files a case cites', () => {
  it('are listed while a case is open, those not read counted', async () => {
    await show();
    expect(hook.unread).toBe(1);
    await show(false);
    expect(hook.files).toEqual([]);
  });

  it('take a file of the name cited, and what reads through it is read again', async () => {
    await show();
    await pick('brakes.sacm.xmi');
    expect(core.linkFile).toHaveBeenCalledOnce();
    expect(doc.say).toHaveBeenCalledWith({ kind: 'linkedRead', document: cited });
    expect(doc.relinked).toHaveBeenCalledOnce();
  });

  it('take no file of another name', async () => {
    await show();
    await pick('steering.sacm.xmi');
    expect(core.linkFile).not.toHaveBeenCalled();
    expect(doc.say).toHaveBeenCalledWith({ kind: 'linkedWrongName', document: cited, chosen: 'steering.sacm.xmi' });
  });

  it('never read the case itself as another file (#970)', async () => {
    await show(true, 'case.sacm');
    await act(async () => hook.pick('case.sacm', new File(['<x/>'], 'case.sacm')));
    expect(core.linkFile).not.toHaveBeenCalled();
    expect(core.linkFailed).toHaveBeenCalledWith('case.sacm', 'AF-LINKED-008');
  });
});
