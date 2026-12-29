// @vitest-environment happy-dom
//
// File ▸ Import GSN Metamodel File… (GF-2, GM5): when its dialog is needed,
// and what can be tried again after a refusal.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { CaseDocument } from '../document/useDocument';
import { useImport } from './useImport';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const importQuestions = vi.fn();
const importGsnMetamodel = vi.fn();
const core = { importQuestions } as unknown as CaseDocument['core'];
const doc = { importGsnMetamodel };
const now = (then: () => void) => then();
let host: HTMLElement;
let root: Root;
let hook: ReturnType<typeof useImport>;

function Page() {
  hook = useImport({ core, fileName: 'case.gsn', guard: now, linkedGate: now, doc });
  return hook.importAsk ? (
    <div role="dialog"><button>Import</button></div>
  ) : (
    <div className="af-canvas-host" tabIndex={0} />
  );
}

beforeEach(async () => {
  vi.resetAllMocks();
  host = document.body.appendChild(document.createElement('div'));
  root = createRoot(host);
  await act(async () => root.render(<Page />));
});
afterEach(async () => {
  await act(async () => root.unmount());
  host.remove();
  vi.useRealTimers();
});

const start = () => act(async () => hook.startImport());

describe('the import of a GSN metamodel file', () => {
  it('is made at once when there is nothing to ask', async () => {
    importQuestions.mockResolvedValue({ result: 'questions', refused: [], listed: [] });
    importGsnMetamodel.mockResolvedValue('imported');
    await start();
    expect(importGsnMetamodel).toHaveBeenCalledWith('case.gsn', 'case.sacm');
    expect(hook.importAsk).toBeNull();
  });

  it('lists what it would carry before it is made', async () => {
    importQuestions.mockResolvedValue({ result: 'questions', refused: [], listed: [{}] });
    await start();
    expect(importGsnMetamodel).not.toHaveBeenCalled();
    expect(hook.importAsk).toMatchObject({ source: 'case.gsn', busy: false });
  });

  it('focuses the diagram when the import finishes before the dialog has left the screen', async () => {
    vi.useFakeTimers();
    importQuestions.mockResolvedValue({ result: 'questions', refused: [], listed: [{}] });
    importGsnMetamodel.mockResolvedValue('imported');
    await start();
    host.querySelector('button')!.focus();
    await act(async () => {
      hook.runImport('case.gsn', []);
      // A frame can run while React is still preparing the new case.
      await vi.runAllTimersAsync();
    });
    await vi.runAllTimersAsync();
    expect(document.activeElement).toBe(host.querySelector('.af-canvas-host'));
  });

  it('tells a refusal of the file from one of the place chosen', async () => {
    importQuestions.mockResolvedValue({ result: 'questions', refused: [], listed: [] });
    importGsnMetamodel.mockResolvedValueOnce([{ code: 'AF-IMPORT-003', element: '', detail: null }]);
    await start();
    expect(hook.importAsk).toMatchObject({ refused: [{ code: 'AF-IMPORT-003' }], after: null });
    importGsnMetamodel.mockResolvedValueOnce([{ code: 'AF-IMPORT-009', element: '', detail: null }]);
    await start();
    expect(hook.importAsk).toMatchObject({ refused: [], after: [{ code: 'AF-IMPORT-009' }] });
  });
});
