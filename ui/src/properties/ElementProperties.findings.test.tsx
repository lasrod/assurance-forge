// @vitest-environment happy-dom
//
// Element Properties' Review section lists the node's findings as the
// Review tab's rows say them (#1098, FI7, FI15): the problem's first
// sentence, then the marks (id, guidelines, kind of doubt, status), not the
// element, which is the one selected, nor who filed it, which the Review
// tab's detail says.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import type { ReviewFinding } from '../core/Core';
import { translate, type MessageKey } from '../i18n/messages';
import { ElementFinding } from './ElementProperties';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);

const finding = (more: Partial<ReviewFinding> = {}): ReviewFinding =>
  ({
    id: 'F1',
    node: { id: 'id-G2', identifier: 'G2', kind: 'goal' },
    // Two, as saved before SCCG 0.12 (D2): tagged so.
    guidelines: ['EV.4', 'CL.3'],
    pass: null,
    problem: 'The claim is vague, e.g. it names no hazard. Nor does its context.\nSecond line.',
    repair: null,
    reviewer: 'Ana',
    client: 'claude-code',
    filedAt: 0,
    editedAt: null,
    sccgVersion: '0.11.0',
    filedAgainst: { role: 'claim', identifier: 'G2', statement: [{ lang: null, text: 'Was.' }] },
    profile: 'claim_review',
    status: { status: 'open' },
    state: { state: 'current' },
    amended: [],
    stillApplies: null,
    noLongerApplies: null,
    ...more,
  }) as ReviewFinding;

let host: HTMLElement;
let root: Root;
let opened: string[];

function show(shown: ReviewFinding) {
  act(() =>
    root.render(
      <ul>
        <ElementFinding finding={shown} t={t} onOpen={(id) => opened.push(id)} />
      </ul>,
    ),
  );
}

beforeEach(() => {
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
  opened = [];
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

describe('a finding in Element Properties (#1098)', () => {
  it('is its problem’s first sentence, then its marks, as the Review tab’s row; not the agent’s name', () => {
    show(finding({ doubt: 'undermining' }));
    const item = host.querySelector('li')!;
    expect(item.querySelector('[data-testid="element-finding-summary"]')?.textContent).toBe('The claim is vague, e.g. it names no hazard.');
    // The element is the one selected: not said again, as under its heading in the Review tab.
    expect(item.querySelector('[data-testid="element-finding-marks"]')?.textContent).toBe('F1 · EV.4, CL.3 · before SCCG 0.12 · undermining');
    expect(item.textContent).not.toContain('claude-code');
    expect(item.textContent).not.toContain('agent');
    expect(item.textContent).not.toContain('Nor does its context');
  });

  it('keeps each guideline a link to the Guidelines tab', () => {
    show(finding());
    const links = [...host.querySelectorAll<HTMLElement>('[data-testid="element-finding-marks"] button')];
    expect(links.map((link) => link.textContent)).toEqual(['EV.4', 'CL.3']);
    act(() => links[1]!.click());
    expect(opened).toEqual(['CL.3']);
  });

  it('says its status in the Review tab’s words', () => {
    show(finding({ state: { state: 'stale', changes: [{ change: 'statement' }] } as ReviewFinding['state'], amended: [{ at: 1, client: null, guidelines: ['CL.1'], problem: 'Was.', repair: null }] as ReviewFinding['amended'] }));
    expect(host.querySelector('[data-testid="element-finding-marks"]')?.textContent).toBe('F1 · EV.4, CL.3 · before SCCG 0.12 · amended · element changed since filed');
    expect(host.querySelector('[data-testid="element-finding-status"]')?.textContent).toBe('amended · element changed since filed');
  });

  it('breaks a line only between its marks, never inside one (#1098)', () => {
    show(finding({ doubt: 'undermining', state: { state: 'stale', changes: [{ change: 'statement' }] } as ReviewFinding['state'] }));
    const marks = [...host.querySelectorAll<HTMLElement>('.af-element-finding-mark')];
    expect(marks.map((mark) => mark.textContent)).toEqual(['F1', 'EV.4', 'CL.3', 'before SCCG 0.12', 'undermining', 'element changed since filed']);
  });
});
