// @vitest-environment happy-dom
//
// After a repair, the focus its button took goes to the list, or to the
// note that there is none, never to the page (#860); and only for a repair
// that applied, so a later edit elsewhere keeps its focus. The browser
// check against the core is in e2e/pattern-parameters.spec.ts.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import type { Freshness } from './checking';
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
/** The repairs asked for, and, while one is held, what lets it be answered. */
let asked: number;
let held: Promise<void> | null;

beforeEach(() => {
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
  answer = 'applied';
  asked = 0;
  held = null;
});

afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

function show(revision: number, problems: Problem[], freshness: Freshness = 'current') {
  const list: Problems = { revision, problems } as Problems;
  act(() =>
    root.render(
      <ProblemsPanel
        problems={list}
        language="en"
        t={t}
        onShow={() => {}}
        onRepair={async () => {
          asked += 1;
          await held;
          return answer;
        }}
        freshness={freshness}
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

// #1241: the button of a repair, or its menu's, is never `disabled`, which
// would drop the focus it has.
describe('Repair', () => {
  const button = () => testid('problem-repair')!.querySelector<HTMLButtonElement>('button')!;
  const MENU: Problem = { ...UNDECLARED, repairs: [...UNDECLARED.repairs, { kind: 'declareParameter', token: '{other}', refusal: null }] };
  const described = (element: Element) =>
    (element.getAttribute('aria-describedby') ?? '')
      .split(' ')
      .map((id) => document.getElementById(id)?.textContent ?? '')
      .join(' ')
      .trim();

  it('is busy while it works, keeps the focus, asks once, and can be pressed again once refused', async () => {
    answer = { outcome: 'refused' };
    let letGo = () => {};
    held = new Promise((resolve) => (letGo = resolve));
    show(1, [UNDECLARED]);
    await act(async () => host.querySelector<HTMLElement>('[role="option"]')!.click());
    button().focus();
    await act(async () => button().click());
    expect(button().getAttribute('aria-busy')).toBe('true');
    expect(button().disabled).toBe(false);
    expect(document.activeElement).toBe(button());
    await act(async () => button().click());
    expect(asked).toBe(1);
    await act(async () => letGo());
    expect(button().getAttribute('aria-busy')).toBeNull();
    expect(document.activeElement).toBe(button());
    await act(async () => button().click());
    expect(asked).toBe(2);
  });

  it.each([
    ['the button', UNDECLARED],
    ['the menu', MENU],
  ])('says it waits for the check, as %s', async (_, problem) => {
    show(1, [problem]);
    await act(async () => host.querySelector<HTMLElement>('[role="option"]')!.click());
    expect(button().getAttribute('aria-disabled')).toBeNull();
    show(1, [problem], 'checking');
    expect(button().getAttribute('aria-disabled')).toBe('true');
    expect(described(button())).toBe('Checking…');
  });
});
