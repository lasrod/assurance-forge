// @vitest-environment happy-dom
//
// A pass of the selected node's profile in Element Properties' Review
// section (#1305): its name, what it covers behind a (?), where it stands,
// and its own control to mark it as having found nothing, or to remove that
// mark, as the review packet's does (PK7).

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import type { ReviewMark } from '../core/Core';
import { translate, type MessageKey } from '../i18n/messages';
import { ElementPass, type PassShown } from './ElementProperties';
import type { PassStanding } from '../review/assessments';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const tIn = (language: 'en' | 'ja') => (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);
const t = tIn('en');

const wording: PassShown = { id: 'wording', name: 'Wording', question: 'Is the claim stated well?' };

const mark = (state: 'current' | 'stale' = 'current'): ReviewMark =>
  ({
    node: { id: 'G3', identifier: 'G3', kind: 'goal' },
    pass: 'wording',
    by: null,
    client: null,
    at: 1,
    sccgVersion: '0.11.0',
    state: state === 'current' ? { state: 'current' } : { state: 'stale', changes: [{ change: 'statement' }] },
  }) as unknown as ReviewMark;

let host: HTMLElement;
let root: Root;
let asked: boolean[];
let answer: string | null;

function show(standing: PassStanding, more: { pass?: PassShown; unavailable?: string; language?: 'en' | 'ja' } = {}) {
  act(() =>
    root.render(
      <ul>
        <ElementPass
          pass={more.pass ?? wording}
          standing={standing}
          t={more.language ? tIn(more.language) : t}
          unavailable={more.unavailable}
          onMark={async (on) => {
            asked.push(on);
            return answer;
          }}
        />
      </ul>,
    ),
  );
}

const commands = () => [...host.querySelectorAll<HTMLButtonElement>('[data-pass-command]')];
const press = async (button: HTMLButtonElement) => {
  await act(async () => {
    button.click();
  });
};

beforeEach(() => {
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
  asked = [];
  answer = null;
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

describe('a pass in Element Properties (#1305)', () => {
  it('not reviewed, is marked as having found nothing from its own row', async () => {
    show({ kind: 'notReviewed' });
    expect(host.querySelector('[data-testid="element-review-pass-standing"]')?.textContent).toBe('Not reviewed');
    const [mark, ...rest] = commands();
    expect(rest).toEqual([]);
    expect(mark!.textContent).toBe('Mark nothing found');
    // Its name starts with its words, and says which pass, so four rows' are told apart.
    expect(mark!.getAttribute('aria-label')).toBe('Mark nothing found: Wording');
    // Not a ghost: beside the standing's words it reads as a control (#1305 review).
    expect(mark!.getAttribute('data-variant')).not.toBe('ghost');
    await press(mark!);
    expect(asked).toEqual([true]);
  });

  it('marked, has its mark removed from its row', async () => {
    show({ kind: 'nothingFound', mark: mark() });
    expect(host.querySelector('[data-testid="element-review-pass-standing"]')?.textContent).toBe('Nothing found');
    const buttons = commands();
    expect(buttons.map((button) => button.textContent)).toEqual(['Remove mark']);
    expect(buttons[0]!.getAttribute('aria-label')).toBe('Remove mark: Wording');
    await press(buttons[0]!);
    expect(asked).toEqual([false]);
  });

  it('marked against the node as it was, is marked again or has its mark removed', async () => {
    show({ kind: 'nothingFound', mark: mark('stale') });
    expect(host.querySelector('[data-testid="element-review-pass-standing"]')?.textContent).toBe('Nothing found (node changed since)');
    const buttons = commands();
    expect(buttons.map((button) => button.textContent)).toEqual(['Mark again', 'Remove mark']);
    await press(buttons[0]!);
    expect(asked).toEqual([true]);
  });

  it('assessed one guideline at a time, is set back from its row as a marked one is', async () => {
    show({ kind: 'assessed', notJudged: 0, allNotJudged: false, partly: null, clients: ['Claude Code'] });
    const buttons = commands();
    expect(buttons.map((button) => button.textContent)).toEqual(['Remove result']);
    expect(buttons[0]!.getAttribute('aria-label')).toBe('Remove result: Wording');
    await press(buttons[0]!);
    expect(asked).toEqual([false]);
  });

  it('with an open finding, says so and offers no mark: the finding is its answer', () => {
    show({ kind: 'findings', count: 2 });
    expect(host.querySelector('[data-testid="element-review-pass-standing"]')?.textContent).toBe('2 open findings');
    expect(commands()).toEqual([]);
  });

  it('says what the pass covers behind a (?), in the catalogue’s English, not in a sentence on the row', () => {
    show({ kind: 'notReviewed' });
    const about = host.querySelector('[data-testid="element-review-pass-about"]');
    expect(about).not.toBeNull();
    expect(host.querySelector('button[aria-label="About Wording"]')).not.toBeNull();
    // The question is the toggletip's, not the row's own text.
    const row = host.querySelector('li')!.cloneNode(true) as HTMLElement;
    row.querySelectorAll('[data-testid="element-review-pass-about"]').forEach((tip) => tip.remove());
    expect(row.textContent).not.toContain('Is the claim stated well?');
  });

  it('with nothing to say what it covers, has no (?)', () => {
    show({ kind: 'notReviewed' }, { pass: { id: null, name: null, question: '' } });
    expect(host.querySelector('[data-testid="element-review-pass-about"]')).toBeNull();
    expect(host.querySelector('[data-testid="element-review-pass-name"]')?.textContent).toBe('The whole profile');
    expect(commands()[0]!.getAttribute('aria-label')).toBe('Mark nothing found: The whole profile');
  });

  it('while a proposal is previewed, keeps its control, saying why, and marks nothing', async () => {
    show({ kind: 'notReviewed' }, { unavailable: t('previewingReason') });
    const [mark] = commands();
    expect(mark!.getAttribute('aria-disabled')).toBe('true');
    await press(mark!);
    expect(asked).toEqual([]);
  });

  it('refused, says why on its row', async () => {
    answer = 'This check has an open finding on the element: F1.';
    show({ kind: 'notReviewed' });
    await press(commands()[0]!);
    expect(host.querySelector('[role="alert"]')?.textContent).toBe('This check has an open finding on the element: F1.');
  });

  it('gives the focus its command had to the one in its place once the review says so', async () => {
    show({ kind: 'notReviewed' });
    const button = commands()[0]!;
    button.focus();
    await press(button);
    // The button goes as the review changes; the focus goes to Remove mark.
    show({ kind: 'nothingFound', mark: mark() });
    expect(document.activeElement?.getAttribute('aria-label')).toBe('Remove mark: Wording');
  });

  it('says a refusal only while the pass stands as it was refused', async () => {
    answer = 'This check has an open finding on the element: F1.';
    show({ kind: 'notReviewed' });
    await press(commands()[0]!);
    expect(host.querySelector('[role="alert"]')).not.toBeNull();
    show({ kind: 'findings', count: 1 });
    show({ kind: 'notReviewed' });
    expect(host.querySelector('[role="alert"]')).toBeNull();
  });

  it('leaves the focus where the user put it while the review was answering, its (?) too', async () => {
    show({ kind: 'notReviewed' });
    await press(commands()[0]!);
    const about = host.querySelector<HTMLElement>('button[aria-label="About Wording"]')!;
    about.focus();
    show({ kind: 'nothingFound', mark: mark() });
    expect(document.activeElement).toBe(about);
  });

  it('is said in Japanese, the pass’s name in the catalogue’s English', () => {
    show({ kind: 'notReviewed' }, { language: 'ja' });
    expect(commands()[0]!.textContent).toBe('指摘なしとする');
    expect(commands()[0]!.getAttribute('aria-label')).toBe('指摘なしとする：Wording');
    expect(host.querySelector('[data-testid="element-review-pass-name"]')?.getAttribute('lang')).toBe('en');
  });
});
