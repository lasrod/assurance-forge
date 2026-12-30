// @vitest-environment happy-dom
//
// Remove… is asked from its Cancel, the safe one, as it is asked; a removal
// refused keeps focus on Remove, so that Enter retries rather than cancels
// (#1043). Escape cancels what is asked, and a row removed leaves focus on
// the nearest of its own list (#1054). The browser checks are in
// e2e/review.spec.ts.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { translate, type MessageKey } from '../i18n/messages';
import { ItemAsks, rowAfterRemoval, type Asking } from './ReviewPanel';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);
const none = () => {};

let host: HTMLElement;
let root: Root;
let cancelled: number;

function show(refusal: string | null, asking: Asking = 'remove', checking = false, note = '') {
  act(() =>
    root.render(
      <ItemAsks
        asking={asking}
        refusal={refusal}
        id="F1"
        kind="finding"
        note={note}
        onNote={none}
        t={t}
        reviewer={null}
        onName={none}
        onCancel={() => (cancelled += 1)}
        onResolve={none}
        ending="fixed"
        onEnding={none}
        alsoRecord={false}
        onAlsoRecord={none}
        challengedNode="G1"
        onEnd={none}
        onWhy={none}
        onRemove={none}
        checking={checking}
      />,
    ),
  );
}

beforeEach(() => {
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
  cancelled = 0;
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

describe('Remove… asked of a finding', () => {
  it('is asked from Cancel, and a refusal keeps focus on Remove', () => {
    show(null);
    const cancel = [...host.querySelectorAll('button')].find((button) => button.textContent === 'Cancel');
    expect(document.activeElement).toBe(cancel);
    const remove = host.querySelector<HTMLButtonElement>('[data-testid="review-remove-confirm"]')!;
    remove.focus();
    show('The review is being read again.');
    expect(document.activeElement).toBe(remove);
  });
});

describe('Escape in what is asked (#1054)', () => {
  const escape = (target: Element) => act(() => void target.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true })));

  it('cancels it, from a field as from a button', () => {
    for (const asking of ['resolve', 'challenge', 'why', 'remove'] as const) {
      show(null, asking);
      cancelled = 0;
      const field = host.querySelector('input[type="text"], input:not([type]), textarea');
      escape(field ?? host.querySelector('button')!);
      expect(cancelled, asking).toBe(1);
    }
  });

  it('does not cancel while an input method composes: that Escape drops what is not converted yet', () => {
    for (const asking of ['resolve', 'why'] as const) {
      show(null, asking);
      cancelled = 0;
      const field = host.querySelector('input')!;
      act(() => void field.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', isComposing: true, bubbles: true, cancelable: true })));
      // WebKit's Escape as composition ends says so by its key code.
      act(() => void field.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', keyCode: 229, bubbles: true, cancelable: true })));
      expect(cancelled, asking).toBe(0);
    }
  });

  it('does nothing while nothing is asked, only a refusal said', () => {
    show('Refused.', null);
    escape(host.querySelector('[role="alert"]')!);
    expect(cancelled).toBe(0);
  });
});

describe('what is asked, while the review is checked (#1241)', () => {
  it.each(['resolve', 'challenge', 'why', 'remove'] as const)('says why %s cannot be done yet', (asking) => {
    show(null, asking, true, 'Reworded.');
    const action = host.querySelector('button[aria-disabled="true"]')!;
    const why = (action.getAttribute('aria-describedby') ?? '').split(' ').map((id) => document.getElementById(id)?.textContent ?? '');
    expect(why.join(' ').trim()).toBe('Checking…');
  });
});

describe('the row focused once one is removed (#1054)', () => {
  it('is the next of its group, else the previous, else the nearest of its list', () => {
    const byElement = [[['F2', 'F3'], ['F1']]];
    expect(rowAfterRemoval(byElement, 'F2')).toBe('F3');
    expect(rowAfterRemoval(byElement, 'F3')).toBe('F2');
    expect(rowAfterRemoval(byElement, 'F1')).toBe('F3');
    expect(rowAfterRemoval([[['F1'], ['F2']]], 'F1')).toBe('F2');
  });

  it('stays in its own list: a group of the Challenges filter is a list of its own', () => {
    const groups = [[['F1', 'F2']], [['F3']]];
    expect(rowAfterRemoval(groups, 'F3')).toBeNull();
    expect(rowAfterRemoval(groups, 'F2')).toBe('F1');
    expect(rowAfterRemoval([[['F1']]], 'F1')).toBeNull();
    expect(rowAfterRemoval(groups, 'F9')).toBeNull();
  });
});
