// @vitest-environment happy-dom
//
// The question to read asks apart, unticked, whether to include the user's
// pattern library (TP15, #900, the user's decision of 9 December 2026): read
// access to the case alone never shows it. What it sends is behind its (?),
// not a sentence under it. The browser check, against the core and af-mcp,
// is in e2e/web-agents.spec.ts.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { AgentAskDialog } from './AgentAskDialog';
import type { AgentAnswer, AgentAsk } from '../core/Core';
import { translate, type Language, type MessageKey } from '../i18n/messages';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLDivElement;
let root: Root;
let answers: [string, AgentAnswer, boolean][];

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

const asked = (id: string, need: AgentAsk['need'], filed: number | null = null, batch: number | null = null): AgentAsk => ({ id, client: 'claude-code', title: 'Claude Code', need, filed, batch });

function shown(ask: AgentAsk | null, language: Language = 'en', sessions?: number) {
  const t = (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);
  act(() =>
    root.render(<AgentAskDialog ask={ask} sessions={sessions} caseName="brakes.sacm" t={t} onAnswer={(id, answer, library) => answers.push([id, answer, library])} />),
  );
}

const box = () => document.querySelector<HTMLInputElement>('[data-testid="agent-ask-library"] input, input[data-testid="agent-ask-library"]');
const click = (testId: string) => act(() => document.querySelector<HTMLElement>(`[data-testid="${testId}"]`)!.click());

describe('several sessions of one agent asking (#1735)', () => {
  const said = () => document.querySelector('[data-testid="agent-ask-sessions"]')?.textContent ?? null;

  it('says how many and whom an answer is for, and nothing for one', () => {
    shown(asked('A1', 'read'), 'en', 2);
    expect(said()).toBe('2 sessions of Claude Code are asking. For this session answers one of them, any other answer all of them.');
    shown(asked('A2', 'read'), 'en', 1);
    expect(said()).toBeNull();
    shown(asked('A3', 'read'));
    expect(said()).toBeNull();
  });

  it('says that the last is of another session, once one of several was let in', () => {
    shown(asked('A1', 'read'), 'en', 2);
    click('agent-ask-once');
    shown(asked('A2', 'read'), 'en', 1);
    expect(said()).toBe('Another session of Claude Code is asking. Not now also refuses the one you allowed.');
    // Of another need, it is not one of those.
    shown(asked('A3', 'save'), 'en', 1);
    expect(said()).toBeNull();
    // Nor is one asked after the last was answered.
    shown(asked('A2', 'read'), 'en', 1);
    click('agent-ask-once');
    shown(asked('A4', 'read'), 'en', 1);
    expect(said()).toBeNull();
  });
});

describe('the question to read and the pattern library (#900)', () => {
  it('asks apart, unticked, and a reading allowed without it leaves it out', () => {
    shown(asked('A1', 'read'));
    expect(box()).not.toBeNull();
    expect(box()!.checked).toBe(false);
    expect(document.body.textContent).toContain('Include my pattern library');
    click('agent-ask-once');
    expect(answers).toEqual([['A1', 'once', false]]);
  });

  it('includes it when ticked, with For this session, and never in a later question of the same number', () => {
    shown(asked('A1', 'read'));
    act(() => box()!.click());
    click('agent-ask-once');
    expect(answers).toEqual([['A1', 'once', true]]);
    shown(asked('A1', 'read'));
    expect(box()!.checked).toBe(false);
    act(() => box()!.click());
    shown(null);
    shown(asked('A1', 'read'));
    expect(box()!.checked).toBe(false);
  });

  it('includes it when ticked, with While this case is open', () => {
    shown(asked('A1', 'read'));
    act(() => box()!.click());
    expect(box()!.checked).toBe(true);
    click('agent-ask-lasting');
    expect(answers).toEqual([['A1', 'whileOpen', true]]);
  });

  it('is never included with Not now, ticked or not', () => {
    shown(asked('A1', 'read'));
    act(() => box()!.click());
    click('agent-ask-not-now');
    expect(answers).toEqual([['A1', 'notNow', false]]);
  });

  it('is unticked again for the next question', () => {
    shown(asked('A1', 'read'));
    act(() => box()!.click());
    shown(asked('A2', 'read'));
    expect(box()!.checked).toBe(false);
    click('agent-ask-once');
    expect(answers).toEqual([['A2', 'once', false]]);
  });

  it('is not asked with a question to file', () => {
    shown(asked('A1', 'file'));
    expect(box()).toBeNull();
    click('agent-ask-lasting');
    expect(answers).toEqual([['A1', 'always', false]]);
  });

  it('says what it sends behind its (?), in English and Japanese, naming the client and its model provider', () => {
    shown(asked('A1', 'read'));
    const tip = document.querySelector('[data-testid="agent-ask-library-tip"]');
    expect(tip).not.toBeNull();
    // No sentence on screen: the explanation is the toggletip's.
    expect(translate('en', 'agentsAskLibraryTip', { client: 'Claude Code' })).toBe(
      'The text of every pattern in your library goes to Claude Code and its model provider, including patterns unrelated to what is open.',
    );
    shown(asked('A2', 'read'), 'ja');
    expect(document.body.textContent).toContain('パターンライブラリも含める');
    expect(translate('ja', 'agentsAskLibraryTip', { client: 'Claude Code' })).toContain('Claude Code とそのモデル提供者');
  });
});

// The question to read the files a case cites (#1025, the user's decision of
// 12 December 2026): a question of its own, like the save question, with
// For this session, While this case is open and Not now, never Always, and
// no pattern library.
describe('the question to read the files a case cites (#1025)', () => {
  it('names the client and the case, and offers no Always and no library', () => {
    shown(asked('A1', 'citedFiles'));
    expect(document.querySelector('[role="alertdialog"]')?.textContent).toContain(
      'Allow Claude Code to read the files brakes.sacm cites?',
    );
    expect(document.querySelector('[data-testid="agent-ask-text"]')?.textContent).toBe(
      'It reads them only in the folders it was allowed, and sends what it reads to its own model.',
    );
    expect(box()).toBeNull();
    expect(document.querySelector('[data-testid="agent-ask-caution"]')).toBeNull();
    expect(document.querySelector('[data-testid="agent-ask-lasting"]')?.textContent).toBe('While this case is open');
    expect(document.body.textContent).not.toContain('Always');
  });

  it.each([
    ['agent-ask-once', 'once'],
    ['agent-ask-lasting', 'whileOpen'],
    ['agent-ask-not-now', 'notNow'],
  ] as const)('answers %s as %s', (button, answer) => {
    shown(asked('A1', 'citedFiles'));
    click(button);
    expect(answers).toEqual([['A1', answer, false]]);
  });

  it('is asked in Japanese', () => {
    shown(asked('A1', 'citedFiles'), 'ja');
    expect(document.querySelector('[role="alertdialog"]')?.textContent).toContain(
      'Claude Code に brakes.sacm が引用するファイルの読み取りを許可しますか？',
    );
    expect(document.querySelector('[data-testid="agent-ask-lasting"]')?.textContent).toBe('このケースを開いている間');
  });
});

describe('the question whether an agent may file another batch of findings (#1151)', () => {
  it('names the client, the batch and what it filed, with Not now and Allow alone', () => {
    shown(asked('A3', 'moreFindings', 100, 50));
    expect(document.querySelector('[role="alertdialog"]')?.textContent).toContain('Allow Claude Code to file 50 more findings?');
    expect(document.querySelector('[data-testid="agent-ask-text"]')?.textContent).toBe(
      'It has filed 100 findings on this case. They stay in the review; with Not now, it files no more until the case is reopened.',
    );
    expect(document.querySelector('[data-testid="agent-ask-lasting"]')).toBeNull();
    expect(box()).toBeNull();
    expect(document.querySelector('[data-testid="agent-ask-once"]')?.textContent).toBe('Allow 50 more');
    click('agent-ask-once');
    expect(answers).toEqual([['A3', 'once', false]]);
  });

  it('says one finding in the singular, and Not now refuses', () => {
    shown(asked('A4', 'moreFindings', 1, 1));
    expect(document.querySelector('[role="alertdialog"]')?.textContent).toContain('Allow Claude Code to file 1 more finding?');
    expect(document.querySelector('[data-testid="agent-ask-text"]')?.textContent).toContain('It has filed 1 finding on this case.');
    click('agent-ask-not-now');
    expect(answers).toEqual([['A4', 'notNow', false]]);
  });

  it('is asked in Japanese', () => {
    shown(asked('A5', 'moreFindings', 50, 50), 'ja');
    expect(document.querySelector('[role="alertdialog"]')?.textContent).toContain('Claude Code にさらに 50 件の指摘の記録を許可しますか？');
    expect(document.querySelector('[data-testid="agent-ask-once"]')?.textContent).toBe('さらに 50 件を許可');
  });
});
