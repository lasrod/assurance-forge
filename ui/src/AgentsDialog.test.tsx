// @vitest-environment happy-dom
//
// The Agents dialog shows which client the user shared their pattern library
// with, and lets them stop it there; reading the case stays (TP15, #900).

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { AgentsDialog } from './AgentsDialog';
import type { Agents } from './core/Core';
import { translate, type Language, type MessageKey } from './i18n/messages';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLDivElement;
let root: Root;
let stopped: string[];

beforeEach(() => {
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
  stopped = [];
});

afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

const client = (name: string, library: boolean) => ({ name, title: null, reads: true, files: false, library, requests: [] });

function shown(clients: Agents['clients'], language: Language = 'en') {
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
