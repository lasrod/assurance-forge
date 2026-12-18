// @vitest-environment happy-dom
//
// The Problems panel's toolbar and count line (PF1, PF3, #1329): the
// severities alone in the toolbar; while a kind hides a problem here, the
// line names how many kinds are hidden beside Show all, which shows
// everything again. The menus are checked in the browser, in
// e2e/problem-filters.spec.ts.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import type { Problem, Problems } from './core/Core';
import { translate, type MessageKey } from './i18n/messages';
import type { ProblemFilters } from './layout';
import { ProblemsPanel } from './ProblemsPanel';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);

const problem = (code: string, severity: Problem['severity']): Problem => ({
  source: 'sacm',
  severity,
  code,
  requirement: null,
  template: null,
  arguments: [],
  elements: [],
  relationship: null,
  line: null,
  column: null,
  repairs: [],
});

const LIST = [problem('SACM-MULT-001', 'warning'), problem('SACM-MULT-001', 'warning'), problem('SACM-ID-004', 'info')];

let host: HTMLElement;
let root: Root;
let set: ProblemFilters[];

beforeEach(() => {
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
  set = [];
});

afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

function show(filters: ProblemFilters) {
  act(() =>
    root.render(
      <ProblemsPanel
        problems={{ revision: 1, problems: LIST } as Problems}
        language="en"
        t={t}
        onShow={() => {}}
        onRepair={() => {}}
        onOpenTerm={() => {}}
        filters={filters}
        onFilters={(next) => set.push(next)}
      />,
    ),
  );
}

const line = () => host.querySelector<HTMLElement>('[data-testid="problems-filtered"]');
const hiddenKinds = () => host.querySelector<HTMLElement>('[data-testid="problems-hidden-kinds"]');

describe('the Problems panel’s filters (PF1, PF3)', () => {
  it('offers the severities alone, and no line while nothing is hidden', () => {
    show({ severities: [], kinds: [] });
    const toggles = [...host.querySelectorAll('[role="toolbar"] button')].map((button) => button.textContent?.replace(/\s+/g, ' ').trim());
    expect(toggles).toEqual(['Errors 0', 'Warnings 2', 'Information 1']);
    expect(line()).toBeNull();
    expect(host.querySelectorAll('[role="option"]')).toHaveLength(3);
  });

  it('names how many kinds are hidden while one hides a problem here, beside Show all', () => {
    show({ severities: [], kinds: ['SACM-MULT-001', 'AF-GSN-001'] });
    expect(host.querySelectorAll('[role="option"]')).toHaveLength(1);
    expect(line()?.textContent).toContain('Showing 1 of 3.');
    expect(hiddenKinds()?.textContent?.replace(/\s+/g, ' ').trim()).toBe('Hidden kinds 2');
    act(() => host.querySelector<HTMLElement>('[data-testid="problems-show-all"]')!.click());
    expect(set).toEqual([{ severities: [], kinds: [] }]);
  });

  it('names no kind while only a severity hides, and no line while a kind hidden has none here', () => {
    show({ severities: ['info'], kinds: [] });
    expect(line()?.textContent).toContain('Showing 2 of 3.');
    expect(hiddenKinds()).toBeNull();
    show({ severities: [], kinds: ['AF-GSN-001'] });
    expect(line()).toBeNull();
  });
});
