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
import type { AgentAnswer, AgentAsk } from './core/Core';
import { translate, type Language, type MessageKey } from './i18n/messages';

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

const asked = (id: string, need: AgentAsk['need']): AgentAsk => ({ id, client: 'claude-code', title: 'Claude Code', need });

function shown(ask: AgentAsk, language: Language = 'en') {
  const t = (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);
  act(() =>
    root.render(<AgentAskDialog ask={ask} caseName="brakes.sacm" t={t} onAnswer={(id, answer, library) => answers.push([id, answer, library])} />),
  );
}

const box = () => document.querySelector<HTMLInputElement>('[data-testid="agent-ask-library"] input, input[data-testid="agent-ask-library"]');
const click = (testId: string) => act(() => document.querySelector<HTMLElement>(`[data-testid="${testId}"]`)!.click());

describe('the question to read and the pattern library (#900)', () => {
  it('asks apart, unticked, and a reading allowed without it leaves it out', () => {
    shown(asked('A1', 'read'));
    expect(box()).not.toBeNull();
    expect(box()!.checked).toBe(false);
    expect(document.body.textContent).toContain('Include my pattern library');
    click('agent-ask-once');
    expect(answers).toEqual([['A1', 'once', false]]);
  });

  it('includes it when ticked, with For this session and with While this case is open', () => {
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
