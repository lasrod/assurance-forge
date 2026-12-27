// @vitest-environment happy-dom
//
// The Agents dialog shows which client the user shared their pattern library
// with, and lets them stop it there; reading the case stays (TP15, #900).

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { AgentsDialog, failedText } from './AgentsDialog';
import type { AgentChallenges, AgentFile, Agents, AgentServer } from '../core/Core';
import { translate, type Language, type MessageKey } from '../i18n/messages';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLDivElement;
let root: Root;
let stopped: string[];
let chosen: AgentChallenges[];
/** What each Copy hands over, and whether the clipboard takes it. */
let copies: string[];
let clipboardTakes: boolean;
const copied = async (text: string) => {
  copies.push(text);
  return clipboardTakes;
};
const copyPairing = copied;
const copySetup = copied;

beforeEach(() => {
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
  stopped = [];
  chosen = [];
  copies = [];
  clipboardTakes = true;
});

afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

const client = (name: string, library: boolean) => ({ name, title: null, reads: true, files: false, saves: false, citedFiles: false, library, requests: [] });

function shown(clients: Agents['clients'], language: Language = 'en', challenges?: AgentChallenges, pairing: Agents['pairing'] = null, failed: string | null = null) {
  const t = (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);
  const agents: Agents = { on: true, listening: !failed, failed, asks: [], clients, always: [], activity: null, pairing };
  act(() =>
    root.render(
      <AgentsDialog
        agents={agents}
        server={null}
        web
        t={t}
        time={() => '12:00'}
        onSet={() => undefined}
        onCopy={copyPairing}
        onCopySetup={copySetup}
        onWithdrawLibrary={(name) => stopped.push(name)}
        onWithdrawAlways={async () => false}
        challenges={challenges}
        onChallenges={(setting) => chosen.push(setting)}
        onClose={() => undefined}
      />,
    ),
  );
}

const of = (name: string) => document.querySelector(`[data-testid="agents-client"][data-client="${name}"]`)!;

describe('the (?) of the pairing (#1465)', () => {
  it('stays while it has focus, with the text it had last', () => {
    const at = (state: 'dialing' | 'unanswered' | 'differs' | 'connected') => shown([], 'en', undefined, { code: 'K7QM4TXD9PWRH2FB3NCE6V8GJA', state, refused: null });
    const tip = () => document.querySelector<HTMLElement>('[data-testid="agents-differs-tip"], [data-testid="agents-unanswered-tip"]');
    at('unanswered');
    act(() => tip()!.querySelector('button')!.focus());
    at('differs');
    expect(tip()!.dataset.testid).toBe('agents-differs-tip');
    at('connected');
    expect(tip()!.dataset.testid).toBe('agents-differs-tip');
    act(() => (document.activeElement as HTMLElement).blur());
    expect(tip()).toBeNull();
  });
});

describe('the pairing code (WL5, #920)', () => {
  it('is shown in its seven groups, each kept whole with its dash, in halves of four groups and three', () => {
    shown([], 'en', undefined, { code: 'K7QM4TXD9PWRH2FB3NCE6V8GJA', state: 'dialing', refused: null });
    const code = document.querySelector('[data-testid="agents-pairing-code"]')!;
    expect(code.textContent).toBe('K7QM-4TXD-9PWR-H2FB-3NCE-6V8G-JA');
    const groups = [...code.querySelectorAll('.af-agents-code-group')].map((group) => group.textContent);
    expect(groups).toEqual(['K7QM-', '4TXD-', '9PWR-', 'H2FB-', '3NCE-', '6V8G-', 'JA']);
    expect(code.querySelectorAll('wbr')).toHaveLength(6);
    const halves = [...code.querySelectorAll('.af-agents-code-half')].map((half) => half.textContent);
    expect(halves).toEqual(['K7QM-4TXD-9PWR-H2FB-', '3NCE-6V8G-JA']);
  });
});

describe('a Copy’s result, beside its button in the dialog (#1133)', () => {
  const PAIRING = { code: 'K7QM4TXD9PWRH2FB', state: 'dialing', refused: null } as const;
  const button = (testId: string) => document.querySelector<HTMLButtonElement>(`[data-testid="${testId}"]`)!;
  /** The live region beside it, and the DATUM status it shows. */
  const note = (testId: string) => document.querySelector(`[data-testid="${testId}"]`)!;
  const pressed = async (testId: string) => {
    await act(async () => button(testId).click());
  };

  it('says the pairing code was copied, or not, in a live region beside its Copy, with DATUM’s sign for each', async () => {
    shown([], 'en', undefined, PAIRING);
    const region = note('agents-pairing-copied');
    expect(region.getAttribute('role')).toBe('status');
    expect(region.textContent).toBe('');
    // Beside the Copy, in the pairing code's line.
    expect(region.parentElement).toBe(button('agents-pairing-copy').parentElement);
    await pressed('agents-pairing-copy');
    expect(copies).toEqual(['K7QM-4TXD-9PWR-H2FB']);
    expect(region.textContent).toBe('Pairing code copied.');
    expect(region.querySelector('.datum-status')!.getAttribute('data-tone')).toBe('success');
    clipboardTakes = false;
    await pressed('agents-pairing-copy');
    expect(region.textContent).toBe('Could not copy.');
    expect(region.querySelector('.datum-status')!.getAttribute('data-tone')).toBe('error');
    // The same result twice is a new message, so it is said again.
    const first = region.firstElementChild;
    await pressed('agents-pairing-copy');
    expect(region.textContent).toBe('Could not copy.');
    expect(region.firstElementChild).not.toBe(first);
  });

  it('says it in Japanese', async () => {
    shown([], 'ja', undefined, PAIRING);
    await pressed('agents-pairing-copy');
    expect(note('agents-pairing-copied').textContent).toBe('ペアリングコードをコピーしました。');
    clipboardTakes = false;
    await pressed('agents-pairing-copy');
    expect(note('agents-pairing-copied').textContent).toBe('コピーできませんでした。');
  });

  it('says a setup was copied beside its own Copy, and not beside the pairing code’s', async () => {
    shown([], 'en', undefined, PAIRING);
    await pressed('agents-setup-copy');
    expect(copies).toEqual(['claude mcp add -s user assurance-forge -- af-mcp']);
    expect(note('agents-setup-copied').textContent).toBe('Setup for Claude Code copied.');
    expect(note('agents-setup-copied').getAttribute('role')).toBe('status');
    expect(note('agents-pairing-copied').textContent).toBe('');
    clipboardTakes = false;
    await pressed('agents-setup-copy');
    expect(note('agents-setup-copied').textContent).toBe('Could not copy.');
  });

  it('says the latest press’s result, not an earlier one that settles after it', async () => {
    // The pairing code's copy waits (as behind a permission prompt); the setup's, pressed after it, does not.
    let pairingSettles: (done: boolean) => void = () => undefined;
    const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);
    const agents: Agents = { on: true, listening: true, failed: null, asks: [], clients: [], always: [], activity: null, pairing: PAIRING };
    act(() =>
      root.render(
        <AgentsDialog
          agents={agents}
          server={null}
          web
          t={t}
          time={() => '12:00'}
          onSet={() => undefined}
          onCopy={() =>
            new Promise<boolean>((resolve) => {
              pairingSettles = resolve;
            })
          }
          onCopySetup={async () => true}
          onWithdrawLibrary={() => undefined}
          onWithdrawAlways={async () => false}
          onClose={() => undefined}
        />,
      ),
    );
    await pressed('agents-pairing-copy');
    await pressed('agents-setup-copy');
    expect(note('agents-setup-copied').textContent).toBe('Setup for Claude Code copied.');
    await act(async () => pairingSettles(false));
    expect(note('agents-pairing-copied').textContent).toBe('');
    expect(note('agents-setup-copied').textContent).toBe('Setup for Claude Code copied.');
  });

  it('forgets a setup’s result once another client is chosen, so choosing back does not say it again', async () => {
    shown([], 'en', undefined, PAIRING);
    await pressed('agents-setup-copy');
    expect(note('agents-setup-copied').textContent).toBe('Setup for Claude Code copied.');
    const radio = (value: string) => document.querySelector<HTMLInputElement>(`input[name="agents-setup-client"][value="${value}"]`)!;
    act(() => radio('vscode').click());
    expect(note('agents-setup-copied').textContent).toBe('');
    act(() => radio('claudeCode').click());
    expect(note('agents-setup-copied').textContent).toBe('');
  });
});

describe('what a client may do (DL10)', () => {
  it('says saving and the cited files where they are allowed, and only there', () => {
    const may = { ...client('claude-code', false), files: true, saves: true, citedFiles: true };
    shown([may, client('codex', false)]);
    expect(of('claude-code').textContent).toBe('claude-code may read the case · may file · may save · may read the cited files');
    expect(of('codex').textContent).toBe('codex may read the case · may not file');
    shown([may], 'ja');
    expect(of('claude-code').textContent).toContain('ケースを読み取り可 · 記録可 · 保存可 · 引用されたファイルを読み取り可');
  });
});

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

describe('Always for this client, withdrawn in the dialog (#1280)', () => {
  /**
   * The dialog over agents that change as the shell answers: a withdrawal takes the name from `always`, and filing
   * from the client, as the core does; `refuse` has the shell refuse it.
   */
  function withdrawing(start: Agents, language: Language = 'en', refuse = false) {
    const t = (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);
    let agents = start;
    const asked: string[] = [];
    const render = () =>
      act(() =>
        root.render(
          <AgentsDialog
            agents={agents}
            server={null}
            web
            t={t}
            time={() => '12:00'}
            onSet={() => undefined}
            onCopy={copyPairing}
            onCopySetup={copySetup}
            onWithdrawLibrary={() => undefined}
            onWithdrawAlways={async (name) => {
              asked.push(name);
              if (refuse) return false;
              agents = {
                ...agents,
                always: agents.always.filter((each) => each !== name),
                clients: agents.clients.map((each) => (each.name === name ? { ...each, files: false } : each)),
              };
              render();
              return true;
            }}
            onClose={() => undefined}
          />,
        ),
      );
    render();
    return asked;
  }
  const agentsWith = (clients: Agents['clients'], always: string[], on = true): Agents => ({
    on,
    listening: on,
    failed: null,
    asks: [],
    clients,
    always,
    activity: null,
    pairing: null,
  });
  const filing = (name: string, files: boolean, title: string | null = null) => ({ ...client(name, false), files, title });
  const said = () => document.querySelector('[data-testid="agents-said"]')!;
  const listed = () => [...document.querySelectorAll('[data-testid="agents-always-client"]')].map((each) => each.getAttribute('data-client'));
  const buttons = () => [...document.querySelectorAll<HTMLButtonElement>('[data-testid="agents-always"] [data-testid="agents-client-always-stop"]')];
  const heading = () => document.querySelector('[data-testid="agents-always"]')?.previousElementSibling;

  it('lists every client always allowed, called or not, each with Ask before filing; a called one says may always file', () => {
    withdrawing(agentsWith([filing('claude-code', true, 'Claude Code'), filing('codex', true), filing('gemini', false)], ['claude-code', 'kept']));
    expect(of('claude-code').querySelector('[data-testid="agents-client-always"]')?.textContent).toBe('may always file');
    expect(of('codex').querySelector('[data-testid="agents-client-always"]')).toBeNull();
    expect(of('codex').textContent).toContain('may file');
    // The control is in the one list of standing grants, never in a called client's row.
    expect(document.querySelectorAll('[data-testid="agents-client"] [data-testid="agents-client-always-stop"]')).toHaveLength(0);
    expect(heading()?.tagName).toBe('H3');
    expect(heading()?.textContent).toBe('Always allowed to file');
    expect(listed()).toEqual(['claude-code', 'kept']);
    // By its title once it has called; by its MCP name otherwise.
    expect(buttons().map((button) => [button.textContent, button.getAttribute('aria-label')])).toEqual([
      ['Ask before filing', 'Ask before filing: Claude Code'],
      ['Ask before filing', 'Ask before filing: kept'],
    ]);
  });

  it('says of one always allowed that may not read only that, and never that it may not file (#1815)', () => {
    withdrawing(agentsWith([{ ...filing('claude-code', false), reads: false }, { ...filing('codex', false), reads: false }], ['claude-code']));
    expect(of('claude-code').textContent).toBe('claude-code may not read the case');
    expect(listed()).toEqual(['claude-code']);
    expect(of('codex').textContent).toBe('codex may not read the case · may not file');
  });

  it('is not shown while no client is always allowed', () => {
    withdrawing(agentsWith([filing('claude-code', true)], []));
    expect(document.querySelector('[data-testid="agents-always"]')).toBeNull();
  });

  it('withdraws one with no confirmation, says so in the dialog, and puts focus on the entry now in its place', async () => {
    const asked = withdrawing(agentsWith([filing('claude-code', true)], ['claude-code', 'codex', 'gemini']));
    const region = said();
    expect(region.getAttribute('role')).toBe('status');
    expect(region.textContent).toBe('');
    buttons()[0].focus();
    await act(async () => buttons()[0].click());
    expect(asked).toEqual(['claude-code']);
    expect(listed()).toEqual(['codex', 'gemini']);
    expect(of('claude-code').textContent).toContain('may not file');
    expect(of('claude-code').querySelector('[data-testid="agents-client-always"]')).toBeNull();
    expect(region.textContent).toBe('claude-code will be asked before it files.');
    expect(document.activeElement).toBe(buttons()[0]);
    expect(document.activeElement?.getAttribute('aria-label')).toBe('Ask before filing: codex');
  });

  it('puts focus on the one before once the last goes, and on the clients’ heading once none is left', async () => {
    withdrawing(agentsWith([], ['claude-code', 'codex'], false));
    await act(async () => buttons()[1].click());
    expect(listed()).toEqual(['claude-code']);
    expect(document.activeElement).toBe(buttons()[0]);
    await act(async () => buttons()[0].click());
    expect(document.querySelector('[data-testid="agents-always"]')).toBeNull();
    expect(document.activeElement?.textContent).toBe('Agents that have called');
    expect(said().textContent).toBe('claude-code will be asked before it files.');
  });

  it('says a withdrawal the shell refused beside its button, which stays, with focus on it', async () => {
    withdrawing(agentsWith([filing('claude-code', true)], ['claude-code']), 'en', true);
    const button = buttons()[0];
    button.focus();
    await act(async () => button.click());
    const refused = document.querySelector('[data-client="claude-code"] [data-testid="agents-always-refused"]')!;
    expect(refused.getAttribute('role')).toBe('status');
    expect(refused.textContent).toBe('claude-code is still always allowed to file: it could not be withdrawn.');
    expect(said().textContent).toBe('');
    expect(buttons()).toHaveLength(1);
    expect(document.activeElement).toBe(buttons()[0]);
    expect(buttons()[0].getAttribute('aria-describedby')).toBe(refused.id);
  });

  it('says it in Japanese', async () => {
    withdrawing(agentsWith([filing('claude-code', true)], ['claude-code', 'codex']), 'ja');
    expect(of('claude-code').textContent).toContain('常に記録可');
    expect(heading()?.textContent).toBe('常に記録を許可');
    expect(buttons()[0].textContent).toBe('記録の前に確認');
    // The name begins with the words shown (WCAG 2.5.3).
    expect(buttons()[0].getAttribute('aria-label')).toBe('記録の前に確認：claude-code');
    await act(async () => buttons()[0].click());
    expect(said().textContent).toBe('claude-code が記録する前に確認します。');
  });
});

describe('a link that did not start (#1204)', () => {
  const say = (language: Language) => (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);

  it('says when its socket had no place, and why, with the code', () => {
    expect(failedText('link-socket-too-long', say('en'))).toBe(
      'On, but the link to agents did not start: its socket’s path would be longer than this system allows (link-socket-too-long).',
    );
    expect(failedText('link-socket-folder', say('en'))).toBe(
      'On, but the link to agents did not start: /tmp/assurance-forge-<user id> is not yours alone. Have it removed and try again (link-socket-folder).',
    );
    expect(failedText('link-failed', say('en'))).toBe('On, but the link to agents did not start (link-failed).');
  });

  it('says it in Japanese', () => {
    expect(failedText('link-socket-too-long', say('ja'))).toContain('ソケットのパス');
    expect(failedText('link-socket-folder', say('ja'))).toContain('ソケット用のフォルダー /tmp/assurance-forge-<ユーザー ID>');
    expect(failedText('link-socket-folder', say('ja'))).toContain('（link-socket-folder）');
  });

  it('keeps the code on one line in the status line', () => {
    shown([], 'en', undefined, null, 'link-socket-folder');
    const state = document.querySelector('[data-testid="agents-state"]')!;
    expect(state.getAttribute('role')).toBe('status');
    expect(state.textContent).toBe(failedText('link-socket-folder', say('en')));
    expect(state.querySelector('.af-agents-state-code')?.textContent).toBe('link-socket-folder');
  });
});

describe('when an agent may challenge (CR11)', () => {
  const radios = () => [...document.querySelectorAll<HTMLInputElement>('[data-testid="agents-challenges"] input[type="radio"]')];

  it('offers the three settings, When I ask by default, each with its (?), and hands a choice over', () => {
    shown([]);
    const group = document.querySelector('[data-testid="agents-challenges"]')!;
    expect(group.querySelector('legend')?.textContent).toBe('When an agent may challenge');
    expect(radios().map((radio) => [radio.value, radio.checked, radio.labels?.[0].textContent])).toEqual([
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
    expect(radios()[1].labels?.[0].textContent).toBe('構築中も');
  });
});

describe('how many findings an agent files before you are asked (#1151)', () => {
  let caps: number[];
  beforeEach(() => {
    caps = [];
  });
  function offered(cap: number, language: Language = 'en') {
    const t = (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);
    const agents: Agents = { on: false, listening: false, failed: null, asks: [], clients: [], always: [], activity: null };
    act(() =>
      root.render(
        <AgentsDialog
          agents={agents}
          server={null}
          web
          t={t}
          time={() => '12:00'}
          onSet={() => undefined}
          onCopy={async () => true}
          onCopySetup={async () => true}
          onWithdrawLibrary={() => undefined}
          onWithdrawAlways={async () => false}
          onChallenges={() => undefined}
          findingsCap={cap}
          onFindingsCap={(value) => caps.push(value)}
          onClose={() => undefined}
        />,
      ),
    );
  }
  const input = () => document.querySelector<HTMLInputElement>('input[data-testid="agents-findings-cap-input"]')!;
  /** The field's name, as aria-labelledby gives it. */
  const name = () => document.getElementById(input().getAttribute('aria-labelledby') ?? '')?.textContent;
  /** Types `text` into the field and presses Enter. */
  const enter = (text: string) =>
    act(() => {
      input().focus();
      Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')!.set!.call(input(), text);
      input().dispatchEvent(new Event('input', { bubbles: true }));
      input().dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
    });

  it('shows the number kept, after the challenge setting, named by its label, with its (?), even with Agents (MCP) off', () => {
    offered(50);
    expect(input().value).toBe('50');
    // Named once, by DATUM's FieldLabel above it, which a click on focuses it by.
    expect(name()).toBe('Findings before I am asked');
    expect(document.querySelector(`label[for="${input().id}"]`)?.textContent).toBe('Findings before I am asked');
    expect(document.querySelector('[data-testid="agents-findings-cap-tip"]')).not.toBeNull();
    const challenges = document.querySelector('[data-testid="agents-challenges"]')!;
    expect(challenges.compareDocumentPosition(input()) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    // No sentence in the dialog explains it: it is behind its (?).
    expect(document.body.textContent).not.toContain('is stopped');
  });

  it('hands a whole number within its bounds over, and refuses a decimal or one out of bounds', () => {
    offered(50);
    enter('120');
    expect(caps).toEqual([120]);
    enter('12.5');
    enter('0');
    enter('501');
    expect(caps).toEqual([120]);
    expect(input().getAttribute('aria-invalid')).toBe('true');
  });

  it('is named in Japanese', () => {
    offered(50, 'ja');
    expect(name()).toBe('確認までの指摘数');
  });
});

describe('Save when I accept a proposal (SG9 of the agent save plan)', () => {
  let set: boolean[];
  beforeEach(() => {
    set = [];
  });
  /** The dialog, offering the setting as the desktop does (`desktop`), or not, as the browser does not. */
  function offered(desktop: boolean, saveOnAccept?: boolean, language: Language = 'en') {
    const t = (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);
    const agents: Agents = { on: false, listening: false, failed: null, asks: [], clients: [], always: [], activity: null };
    act(() =>
      root.render(
        <AgentsDialog
          agents={agents}
          server={null}
          web={!desktop}
          t={t}
          time={() => '12:00'}
          onSet={() => undefined}
          onCopy={async () => true}
          onCopySetup={async () => true}
          onWithdrawLibrary={() => undefined}
          onWithdrawAlways={async () => false}
          onChallenges={() => undefined}
          saveOnAccept={saveOnAccept}
          onSaveOnAccept={desktop ? (on) => set.push(on) : undefined}
          onClose={() => undefined}
        />,
      ),
    );
  }
  const box = () => document.querySelector<HTMLInputElement>('input[data-testid="agents-save-on-accept"]');

  it('is off by default, beside the challenge setting, with its (?), and hands a change over', () => {
    offered(true);
    const input = box()!;
    expect(input).not.toBeNull();
    expect(input.checked).toBe(false);
    expect(input.closest('label')?.textContent).toContain('Save when I accept a proposal');
    expect(document.querySelector('[data-testid="agents-save-on-accept-tip"]')).not.toBeNull();
    // Shown with Agents (MCP) off too: it is about the user's own Accept.
    // After the challenge setting, before the setup.
    const challenges = document.querySelector('[data-testid="agents-challenges"]')!;
    expect(challenges.compareDocumentPosition(input) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    // No sentence in the dialog explains it: it is behind its (?).
    expect(host.ownerDocument.body.textContent).not.toContain('with no dialog');
    act(() => input.click());
    expect(set).toEqual([true]);
  });

  it('shows the setting kept, in Japanese too', () => {
    offered(true, true, 'ja');
    expect(box()?.checked).toBe(true);
    expect(box()?.closest('label')?.textContent).toContain('提案を承認したら保存する');
  });

  it('is not offered in the browser (question 6)', () => {
    offered(false, true);
    expect(box()).toBeNull();
    expect(document.querySelector('[data-testid="agents-save-on-accept-tip"]')).toBeNull();
  });
});

// Step 1 of docs/roadmap/agent-clients.md (#1321): VS Code's and Cursor's
// install links, a button in both shells, which the desktop's shell opens
// and the browser follows; and the link to the release beside the browser's
// (?) on af-mcp.
describe('the install links and the release af-mcp comes from (#1321)', () => {
  let opened: AgentFile[];
  let followed: string[];
  beforeEach(() => {
    opened = [];
    followed = [];
  });
  const WINDOWS: AgentServer = { path: String.raw`C:\Program Files\Assurance Forge\af-mcp.exe`, os: 'windows', found: true };
  /** The dialog as the desktop shows it with `server`, or as the browser does (`server` undefined). */
  function setup(server?: AgentServer | null, language: Language = 'en') {
    const t = (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);
    const agents: Agents = { on: false, listening: false, failed: null, asks: [], clients: [], always: [], activity: null };
    const desktop = server !== undefined;
    act(() =>
      root.render(
        <AgentsDialog
          agents={agents}
          server={server ?? null}
          web={!desktop}
          t={t}
          time={() => '12:00'}
          onSet={() => undefined}
          onCopy={async () => true}
          onCopySetup={async () => true}
          onOpenFile={desktop ? (which) => opened.push(which) : undefined}
          onFollowInstall={desktop ? undefined : (link, which) => followed.push(`${which} ${link}`)}
          releaseLink={() => ({ opensLabel: '(opens in a new tab)' })}
          onWithdrawLibrary={() => undefined}
          onWithdrawAlways={async () => false}
          onClose={() => undefined}
        />,
      ),
    );
  }
  const choose = (value: string) => act(() => document.querySelector<HTMLInputElement>(`input[name="agents-setup-client"][value="${value}"]`)!.click());
  const install = () => document.querySelector<HTMLElement>('[data-testid="agents-install-open"]');
  const setupText = () => document.querySelector('[data-testid="agents-setup-text"]')!.textContent;

  it('offers seven clients, Codex, Cursor and Gemini CLI among them, each with its setup and its (?)', () => {
    setup(WINDOWS);
    const labels = [...document.querySelectorAll('input[name="agents-setup-client"]')].map((input) => input.closest('label')?.textContent);
    expect(labels).toEqual(['Claude Code', 'Claude Desktop', 'Codex', 'VS Code', 'Cursor', 'Gemini CLI', 'Other MCP client']);
    choose('codex');
    expect(setupText()).toBe(String.raw`codex mcp add assurance-forge -- "C:\Program Files\Assurance Forge\af-mcp.exe"`);
    expect(document.querySelector('[data-testid="agents-setup-tip"] button')?.getAttribute('aria-label')).toBe('About the setup for Codex');
    choose('gemini');
    expect(setupText()).toBe(String.raw`gemini mcp add -s user assurance-forge "C:\Program Files\Assurance Forge\af-mcp.exe"`);
    choose('cursor');
    expect(JSON.parse(setupText()!)).toEqual({ mcpServers: { 'assurance-forge': { type: 'stdio', command: WINDOWS.path } } });
  });

  it('has the desktop’s shell open VS Code’s and Cursor’s install link, naming only the client', () => {
    setup(WINDOWS);
    expect(install()).toBeNull();
    for (const client of ['vscode', 'cursor'] as const) {
      choose(client);
      const button = install()!;
      expect(button.tagName).toBe('BUTTON');
      expect(button.textContent).toBe(client === 'vscode' ? 'Install in VS Code' : 'Install in Cursor');
      expect(document.querySelector('[data-testid="agents-install-tip"] button')?.getAttribute('aria-label')).toBe(
        client === 'vscode' ? 'About installing in VS Code' : 'About installing in Cursor',
      );
      act(() => button.click());
    }
    expect(opened).toEqual(['vscode', 'cursor']);
    // Beside the text to copy, which stays.
    expect(document.querySelectorAll('[data-testid="agents-setup-copy"]')).toHaveLength(1);
    for (const client of ['claudeCode', 'claudeDesktop', 'codex', 'gemini', 'other']) {
      choose(client);
      expect(install(), client).toBeNull();
    }
  });

  it('offers no install link where the desktop has no af-mcp, cannot say where it is, or its place does not last', () => {
    for (const server of [{ ...WINDOWS, found: false }, { ...WINDOWS, os: 'linux', path: '/tmp/.mount_x/usr/bin/af-mcp', temporary: 'appImage' as const }, null]) {
      setup(server);
      choose('vscode');
      expect(install()).toBeNull();
    }
  });

  it('has the browser follow the link that installs af-mcp by name, from the same button, and links to the release', () => {
    setup();
    choose('vscode');
    const vscode = `vscode:mcp/install?${encodeURIComponent(JSON.stringify({ name: 'assurance-forge', command: 'af-mcp' }))}`;
    expect(install()!.tagName).toBe('BUTTON');
    expect(install()!.getAttribute('data-link')).toBe(vscode);
    act(() => install()!.click());
    choose('cursor');
    const cursor = `cursor://anysphere.cursor-deeplink/mcp/install?name=assurance-forge&config=${encodeURIComponent(btoa('{"command":"af-mcp"}'))}`;
    act(() => install()!.click());
    expect(followed).toEqual([`vscode ${vscode}`, `cursor ${cursor}`]);
    expect(opened).toEqual([]);
    // Beside the (?) on af-mcp, not in it: an External link to the releases, which opens a new tab.
    const release = document.querySelector<HTMLAnchorElement>('a[data-testid="agents-setup-release"]')!;
    expect(release.getAttribute('href')).toBe('https://github.com/lasrod/assurance-forge/releases');
    expect(release.textContent).toContain('Get af-mcp');
    expect(release.closest('.af-heading-tip')).not.toBeNull();
  });

  it('gives the desktop no link to the release: af-mcp is beside it', () => {
    setup(WINDOWS);
    expect(document.querySelector('[data-testid="agents-setup-release"]')).toBeNull();
  });

  it('names the install link in Japanese', () => {
    setup(WINDOWS, 'ja');
    choose('cursor');
    expect(install()!.textContent).toBe('Cursor にインストール');
  });
});

describe('what a screen reader is given (#1139, #1140)', () => {
  const PAIRING = { code: 'K7QM4TXD9PWRH2FB', state: 'connected', refused: null } as const;

  it('describes the dialog by nothing: no control, code, status line or list read as it opens (#1139)', async () => {
    shown([client('claude-code', true)], 'en', 'whenAsked', PAIRING);
    const dialog = document.querySelector('[role="dialog"]')!;
    expect(dialog.getAttribute('aria-label') ?? document.getElementById(dialog.getAttribute('aria-labelledby')!)!.textContent).toBe('Agents (MCP)');
    expect(dialog.hasAttribute('aria-describedby')).toBe(false);
    // Nor once a Copy has said its result.
    await act(async () => document.querySelector<HTMLButtonElement>('[data-testid="agents-pairing-copy"]')!.click());
    expect(document.querySelector('[data-testid="agents-pairing-copied"]')!.textContent).toBe('Pairing code copied.');
    expect(dialog.hasAttribute('aria-describedby')).toBe(false);
  });

  it('makes each setup a named Tab stop, so a long path can be scrolled from the keyboard (#1140)', () => {
    shown([], 'en');
    const text = document.querySelector<HTMLElement>('[data-testid="agents-setup-text"]')!;
    expect(text.tabIndex).toBe(0);
    expect(text.getAttribute('role')).toBe('group');
    expect(text.getAttribute('aria-label')).toBe('Setup for Claude Code');
    act(() => root.unmount());
    root = createRoot(host);
    shown([], 'ja');
    expect(document.querySelector('[data-testid="agents-setup-text"]')!.getAttribute('aria-label')).toBe('Claude Code の設定');
  });
});
