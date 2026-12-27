// @vitest-environment happy-dom
//
// The recovery question (R5) asks the same of a copy an earlier session
// left beside the file, set aside by the desktop (#1062), and says it is
// one (#1088): the same title, answers and counts.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { translate, type Language, type MessageKey } from '../i18n/messages';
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
            code="AF-RECOVER-002"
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
