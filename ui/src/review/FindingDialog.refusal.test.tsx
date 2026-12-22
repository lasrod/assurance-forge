// @vitest-environment happy-dom
//
// Where a refusal of a finding is said (#991): the one about the problem's
// text at the Problem field, as its error and description, the field marked
// invalid; any other below the form, the field not marked invalid by it.
// The browser check of the first, against the core, is in
// e2e/finding-refusal.spec.ts; the core refuses nothing else that the
// dialog lets a person send, so the second is checked here alone.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import type { Guidelines } from '../core/Core';
import { FindingDialog, type FindingRefusal } from './FindingDialog';
import { translate, type MessageKey } from '../i18n/messages';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLDivElement;
let root: Root;

beforeEach(() => {
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
});

afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);

// What the dialog reads of the catalogue: one profile, one guideline.
const catalogue = {
  profiles: [{ id: 'claim', displayName: 'Claim review', passes: [], guidelineIds: ['CL.1'] }],
  guidelines: [{ id: 'CL.1', title: 'Claims are propositions', shortRule: 'A claim is true or false.', repairs: [] }],
  retired: [],
} as unknown as Guidelines;

async function refusedWith(refusal: FindingRefusal) {
  act(() =>
    root.render(
      <FindingDialog
        filing={{ node: 'G3', name: 'Goal G3', profile: 'claim', guidelines: ['CL.1'], problem: 'Vague.' }}
        catalogue={catalogue}
        t={t}
        onCancel={() => {}}
        onFile={() => Promise.resolve(refusal)}
      />,
    ),
  );
  await act(async () => document.querySelector<HTMLElement>('[data-testid="finding-file"]')!.click());
}

const problem = () => document.querySelector<HTMLTextAreaElement>('textarea[data-testid="finding-problem"]')!;
const description = (control: HTMLElement) =>
  (control.getAttribute('aria-describedby') ?? '')
    .split(' ')
    .filter(Boolean)
    .map((id) => document.getElementById(id)?.textContent ?? '')
    .join(' ');
const below = () => document.querySelector('[data-testid="finding-refusal"]');

describe('a refusal of a finding (#991)', () => {
  it('about the problem is the Problem field’s error and description, and marks it invalid', async () => {
    await refusedWith({ code: 'AF-REVIEW-008', text: 'Say what is wrong.' });
    expect(problem().getAttribute('aria-invalid')).toBe('true');
    expect(description(problem())).toBe('Error: Say what is wrong.');
    expect(below()).toBeNull();
    expect(document.activeElement).toBe(problem());
  });

  it('about anything else stays below the form, and the field is not marked invalid', async () => {
    await refusedWith({ code: 'AF-REVIEW-005', text: 'CL.9 is not of this profile.' });
    expect(problem().hasAttribute('aria-invalid')).toBe(false);
    expect(description(problem())).toBe('');
    expect(below()?.textContent).toBe('CL.9 is not of this profile.');
    expect(below()?.getAttribute('role')).toBe('alert');
    expect(document.activeElement).not.toBe(problem());
  });
});
