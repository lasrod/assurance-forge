// @vitest-environment happy-dom
//
// The recovery question (R5) asks the same of a copy an earlier session
// left beside the file, set aside by the desktop (#1062), and says it is
// one (#1088): the same title, answers and counts.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { translate, type Language, type MessageKey } from '../i18n/messages';
import { SETTLES } from './discardOnce';
import { RecoveryDialog, UnreadCopyDialog, type OfferedRecovery } from './RecoveryDialog';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLDivElement;
let root: Root;
let answers: string[];

beforeEach(() => {
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
  answers = [];
});

afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

const offered = (earlier: boolean | undefined): OfferedRecovery => ({
  name: 'brakes.sacm',
  writtenAt: 0,
  baseMatches: true,
  findings: 2,
  proposals: 0,
  marks: 0,
  requests: 0,
  decisions: 0,
  suggestions: 0,
  reviewOfOtherFile: false,
  earlier,
});

function shown(copy: OfferedRecovery, language: Language = 'en') {
  const t = (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);
  act(() =>
    root.render(
      <RecoveryDialog
        offered={copy}
        time="12:00"
        asksWhere
        t={t}
        list={(items) => items.join(', ')}
        onRestore={() => answers.push('restore')}
        onDiscard={() => answers.push('discard')}
      />,
    ),
  );
}

const text = (testId: string) => document.querySelector(`[data-testid="${testId}"]`)?.textContent;
const click = (testId: string) => act(() => document.querySelector<HTMLElement>(`[data-testid="${testId}"]`)!.click());

describe('the recovery question', () => {
  it('asks of the file’s own copy as before', () => {
    shown(offered(undefined));
    expect(text('recovery-intro')).toBe('Unsaved changes, kept at 12:00.');
    shown(offered(false));
    expect(text('recovery-intro')).toBe('Unsaved changes, kept at 12:00.');
  });

  it('says a copy beside the file’s own is another session’s, with the same answers (#1088)', () => {
    shown(offered(true));
    expect(document.body.textContent).toContain('Restore the changes to brakes.sacm?');
    expect(text('recovery-intro')).toBe('Unsaved changes from another session, kept at 12:00.');
    expect(text('recovery-also')).toBe('Also 2 findings.');
    click('recovery-discard');
    click('recovery-restore');
    expect(answers).toEqual(['discard', 'restore']);
  });

  it('says so in Japanese', () => {
    shown(offered(true), 'ja');
    expect(text('recovery-intro')).toBe('別のセッションで 12:00 に残した、保存されていない変更です。');
  });
});

describe('the question of a copy that cannot be read (#1783)', () => {
  it('says why, and starts on keeping it', () => {
    for (const language of ['en', 'ja'] as const) {
      act(() =>
        root.render(
          <UnreadCopyDialog
            name="brakes.sacm"
            asked={{ code: 'AF-RECOVER-002', another: false }}
            t={(key, values) => translate(language, key, values)}
            onKeep={() => answers.push('keep')}
            onDiscard={() => answers.push('discard')}
          />,
        ),
      );
      if (language === 'en') {
        expect(document.body.textContent).toContain('Discard the copy of changes to brakes.sacm?');
        expect(text('unread-copy')).toBe('It holds unsaved changes, but it cannot be read. It is not a copy this version of Assurance Forge reads; a later version may.');
      } else expect(text('unread-copy')).toContain('読み取れません。');
    }
    expect(document.activeElement).toBe(document.querySelector('[data-testid="unread-copy-keep"]'));
    click('unread-copy-discard');
    click('unread-copy-keep');
    expect(answers).toEqual(['discard', 'keep']);
  });
});

describe('one press, one copy discarded (#1783, #1821)', () => {
  const press = (id: string, count: number) =>
    act(() => {
      document.querySelector(`[data-testid="${id}"]`)!.dispatchEvent(new MouseEvent('click', { bubbles: true, detail: count }));
    });
  const unread = (code: string | null, another = false) =>
    act(() =>
      root.render(
        <UnreadCopyDialog
          name="brakes.sacm"
          asked={code === null ? null : { code, another }}
          t={(key, values) => translate('en', key, values)}
          onKeep={() => answers.push('keep')}
          onDiscard={() => answers.push('discard')}
        />,
      ),
    );
  let now = 10_000;
  beforeEach(() => {
    vi.spyOn(performance, 'now').mockImplementation(() => now);
  });
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('a press meant for the question before does not discard the next, a slow second click neither', () => {
    unread('AF-RECOVER-003');
    now += SETTLES;
    press('unread-copy-discard', 1);
    expect(answers).toEqual(['discard']);
    unread(null);
    unread('AF-RECOVER-002', true);
    expect(document.body.textContent).toContain('Discard another copy of changes to brakes.sacm?');
    press('unread-copy-discard', 2);
    now += SETTLES - 1;
    press('unread-copy-discard', 1);
    expect(answers).toEqual(['discard']);
    // The third is of a copy that can be read, in the other dialog.
    unread(null);
    shown(offered(true));
    now += SETTLES - 1;
    press('recovery-discard', 1);
    expect(answers).toEqual(['discard']);
    now += 1;
    press('recovery-discard', 1);
    expect(answers).toEqual(['discard', 'discard']);
  });

  it('a press is of the time and the question it began in, however late it is let go of', () => {
    const down = (id: string) => act(() => void document.querySelector(`[data-testid="${id}"]`)!.dispatchEvent(new MouseEvent('pointerdown', { bubbles: true })));
    unread('AF-RECOVER-003');
    now += SETTLES;
    press('unread-copy-discard', 1);
    unread(null);
    unread('AF-RECOVER-002', true);
    now += SETTLES - 1;
    down('unread-copy-discard');
    now += SETTLES;
    press('unread-copy-discard', 1);
    expect(answers).toEqual(['discard']);
    // Begun in one question and let go of in the next.
    down('unread-copy-discard');
    unread('AF-RECOVER-005', true);
    now += SETTLES;
    press('unread-copy-discard', 1);
    expect(answers).toEqual(['discard']);
    down('unread-copy-discard');
    press('unread-copy-discard', 1);
    expect(answers).toEqual(['discard', 'discard']);
  });

  it('the keyboard waits for nothing', () => {
    unread('AF-RECOVER-003');
    press('unread-copy-discard', 0);
    unread(null);
    unread('AF-RECOVER-002', true);
    press('unread-copy-discard', 0);
    expect(answers).toEqual(['discard', 'discard']);
  });

  it('a question on its way out discards nothing', () => {
    unread('AF-RECOVER-003');
    const discard = document.querySelector<HTMLElement>('[data-testid="unread-copy-discard"]')!;
    unread(null);
    if (discard.isConnected) act(() => discard.click());
    expect(answers).toEqual([]);
  });
});
