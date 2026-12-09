// @vitest-environment happy-dom
//
// The Agents dialog shows which client the user shared their pattern library
// with, and lets them stop it there; reading the case stays (TP15, #900).

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { AgentsDialog } from './AgentsDialog';
import type { AgentChallenges, Agents } from './core/Core';
import { translate, type Language, type MessageKey } from './i18n/messages';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLDivElement;
let root: Root;
let stopped: string[];
let chosen: AgentChallenges[];

beforeEach(() => {
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
  stopped = [];
  chosen = [];
});

afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

const client = (name: string, library: boolean) => ({ name, title: null, reads: true, files: false, library, requests: [] });

function shown(clients: Agents['clients'], language: Language = 'en', challenges?: AgentChallenges) {
  const t = (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);
  const agents: Agents = { on: true, listening: true, failed: null, asks: [], clients, always: [], activity: null };
  act(() =>
    root.render(
      <AgentsDialog
        agents={agents}
        server={null}
        web
        t={t}
        time={() => '12:00'}
        onSet={() => undefined}
        onCopy={() => undefined}
        onCopySetup={() => undefined}
        onWithdrawLibrary={(name) => stopped.push(name)}
        challenges={challenges}
        onChallenges={(setting) => chosen.push(setting)}
        onClose={() => undefined}
      />,
    ),
  );
}

const of = (name: string) => document.querySelector(`[data-testid="agents-client"][data-client="${name}"]`)!;

describe('the pattern library shared with a client (#900)', () => {
  it('says so, and stops it for that client alone', () => {
    shown([client('claude-code', true), client('codex', false)]);
    expect(of('claude-code').querySelector('[data-testid="agents-client-library"]')?.textContent).toBe(' · may read your pattern library');
    expect(of('codex').querySelector('[data-testid="agents-client-library"]')).toBeNull();
    expect(of('codex').querySelector('[data-testid="agents-client-library-stop"]')).toBeNull();
    const stop = of('claude-code').querySelector<HTMLButtonElement>('[data-testid="agents-client-library-stop"]')!;
    expect(stop.getAttribute('aria-label')).toBe('Stop sharing the pattern library with claude-code');
    act(() => stop.click());
    expect(stopped).toEqual(['claude-code']);
  });

  it('says it in Japanese', () => {
    shown([client('claude-code', true)], 'ja');
    expect(of('claude-code').textContent).toContain('パターンライブラリを読み取り可');
    expect(of('claude-code').textContent).toContain('パターンライブラリの共有を停止');
  });
});

describe('when an agent may challenge (CR11)', () => {
  const radios = () => [...document.querySelectorAll<HTMLInputElement>('[data-testid="agents-challenges"] input[type="radio"]')];

  it('offers the three settings, When I ask by default, each with its (?), and hands a choice over', () => {
    shown([]);
    const group = document.querySelector('[data-testid="agents-challenges"]')!;
    expect(group.querySelector('legend')?.textContent).toBe('When an agent may challenge');
    expect(radios().map((radio) => [radio.value, radio.checked, radio.closest('label')?.textContent])).toEqual([
      ['whenAsked', true, 'When I ask'],
      ['whileBuilding', false, 'While it builds'],
      ['never', false, 'Never'],
    ]);
    for (const value of ['whenAsked', 'whileBuilding', 'never']) expect(document.querySelector(`[data-testid="agents-challenges-tip-${value}"]`)).not.toBeNull();
    // No sentence in the dialog explains them: each is behind its (?).
    expect(group.textContent).not.toContain('An agent');
    act(() => radios()[2].click());
    expect(chosen).toEqual(['never']);
  });

  it('shows the setting kept, in Japanese too', () => {
    shown([], 'ja', 'whileBuilding');
    expect(radios().map((radio) => radio.checked)).toEqual([false, true, false]);
    expect(radios()[1].closest('label')?.textContent).toBe('構築中も');
  });
});
