// @vitest-environment happy-dom
//
// After a repair, the focus its button took goes to the list, or to the
// note that there is none, never to the page (#860); and only for a repair
// that applied, so a later edit elsewhere keeps its focus. The browser
// check against the core is in e2e/pattern-parameters.spec.ts.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import type { Problem, Problems } from './core/Core';
import { translate, type MessageKey } from './i18n/messages';
import { ProblemsPanel } from './ProblemsPanel';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);

const UNDECLARED: Problem = {
  source: 'gsn',
  severity: 'warning',
  code: 'AF-GSN-027',
  requirement: 'GSN3-PAT-007',
  template: null,
  arguments: [{ name: 'token', value: { type: 'text', value: '{item}' } }],
  elements: [{ id: 'G1', identifier: 'G1', kind: 'goal' }],
  relationship: null,
  line: null,
  column: null,
  repairs: [{ kind: 'declareParameter', token: '{item}', refusal: null }],
};
const OTHER: Problem = { ...UNDECLARED, code: 'AF-GSN-031', arguments: [{ name: 'topic', value: { type: 'text', value: 'version' } }], elements: [], repairs: [] };

let host: HTMLElement;
let root: Root;
let answer: unknown;

beforeEach(() => {
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
  answer = 'applied';
});

afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

function show(revision: number, problems: Problem[]) {
  const list: Problems = { revision, problems } as Problems;
  act(() =>
    root.render(
      <ProblemsPanel
        problems={list}
        language="en"
        t={t}
        onShow={() => {}}
        onRepair={async () => answer}
        onOpenTerm={() => {}}
        filters={{ severities: [], sources: [] }}
        onFilters={() => {}}
        cseOn={false}
      />,
    ),
  );
}

const testid = (id: string) => host.querySelector<HTMLElement>(`[data-testid="${id}"]`);

async function repairFirst() {
  const option = host.querySelector<HTMLElement>('[role="option"]')!;
  await act(async () => option.click());
  const button = testid('problem-repair')!.querySelector<HTMLButtonElement>('button')!;
  button.focus();
  await act(async () => button.click());
  // The button goes with its problem, as it does when the list of the next revision comes.
  (document.activeElement as HTMLElement | null)?.blur();
}

describe('the focus after a repair (#860)', () => {
  it('goes to the list when problems remain', async () => {
    show(1, [UNDECLARED, OTHER]);
    await repairFirst();
    show(2, [OTHER]);
    expect(document.activeElement?.getAttribute('role')).toBe('option');
  });

  it('goes to the note when none remains', async () => {
    show(1, [UNDECLARED]);
    await repairFirst();
    show(2, []);
    expect(document.activeElement).toBe(testid('problems-none'));
  });

  it('is not taken at a later revision when the repair did not apply', async () => {
    answer = { outcome: 'refused' };
    show(1, [UNDECLARED, OTHER]);
    await repairFirst();
    show(2, [OTHER]);
    expect(document.activeElement).toBe(document.body);
  });
});
