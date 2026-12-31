// @vitest-environment happy-dom
//
// The agents' link as the page holds it (DL5 to DL10): what is handed over as
// the page starts and in which order, what is kept only once the shell has
// it, and what an agent filed until the user has been to see it.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { AgentFiled, Agents, Core, Review } from '../core/Core';
import type { DocumentState, Opening } from '../document/documentState';
import { translate } from '../i18n/messages';
import { loadAgents, loadFindingsCap, saveAgents, saveFindingsCap } from './agents';
import { useAgents } from './useAgents';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let root: Root;
let hook: ReturnType<typeof useAgents>;
let calls: string[];
let shell: { on: boolean; always: string[] };
let refuses: string | null;
let cap: number | null;
let filed: (what: AgentFiled) => void;
let core: Core;
let docState: DocumentState;
const doc = { opening: null as Opening | null, say: vi.fn(), sayNews: vi.fn(), agentSaved: vi.fn(), reviewChanged: vi.fn() };

const now = () => ({ ...shell, asks: [], clients: [] }) as unknown as Agents;
const answers = async (name: string, change: () => void = () => undefined) => {
  calls.push(name);
  if (refuses === name) throw new Error('refused');
  change();
  return now();
};

const passesOf = () => ['wording', 'structure'];
function Page({ opened, review = null }: { opened: number; review?: Review | null }) {
  hook = useAgents(core, { opened, state: docState, review, outline: [], described: new Map(), passesOf, language: 'en', t: (key, values) => translate('en', key, values), doc });
  return null;
}
const show = (opened = 1, review: Review | null = null) => act(async () => root.render(<Page opened={opened} review={review} />));

beforeEach(() => {
  localStorage.clear();
  vi.clearAllMocks();
  calls = [];
  refuses = null;
  cap = null;
  docState = { kind: 'empty' };
  doc.opening = null;
  shell = { on: false, always: [] };
  core = {
    agents: {
      listen: async (_changed: () => void, onFiled: (what: AgentFiled) => void) => {
        calls.push('listen');
        filed = onFiled;
        return () => undefined;
      },
      setFindingsCap: (to: number) => answers('setFindingsCap', () => (cap = to)),
      set: (on: boolean, always: string[]) => answers('set', () => (shell = { on, always: [...always] })),
      state: () => answers('state'),
      withdrawAlways: (client: string) => answers('withdrawAlways', () => (shell.always = shell.always.filter((each) => each !== client))),
    },
  } as unknown as Core;
  root = createRoot(document.createElement('div'));
});
afterEach(() => act(async () => root.unmount()));

describe("the agents' link", () => {
  it('listens, then hands over the limits, and turns the link on last', async () => {
    saveAgents({ on: true, always: ['helper'] });
    await show();
    expect(calls).toEqual(['listen', 'setFindingsCap', 'set']);
    expect(hook.agents?.on).toBe(true);
    expect(shell.always).toEqual(['helper']);
  });

  it('says that it could not be handed over, rather than starting for ever', async () => {
    refuses = 'set';
    await show();
    expect(hook.agents).toBeNull();
    expect(hook.handOverFailed).toBe(true);
  });

  it('stays off when the limit on findings is not taken, says so, and tries again (#1922)', async () => {
    saveAgents({ on: true, always: ['helper'] });
    saveFindingsCap(5);
    refuses = 'setFindingsCap';
    await show();
    expect(shell).toEqual({ on: false, always: ['helper'] });
    expect(hook.agents?.on).toBe(false);
    expect(hook.capFailed).toBe(true);
    // Kept as the user set it: the next start tries again.
    expect(loadAgents().on).toBe(true);
    // Turned on by hand, it is not on without the limit either.
    const then = vi.fn();
    await act(async () => hook.setOn(true, then));
    expect(shell.on).toBe(false);
    expect(then).toHaveBeenCalledWith(null);
    expect(hook.capFailed).toBe(true);
    refuses = null;
    await act(async () => hook.setOn(true));
    expect(shell.on).toBe(true);
    expect(cap).toBe(5);
    expect(hook.capFailed).toBe(false);
  });

  it('says nothing of a limit not taken while agents are off (#1922)', async () => {
    refuses = 'setFindingsCap';
    await show();
    expect(hook.agents?.on).toBe(false);
    expect(hook.capFailed).toBe(false);
  });

  it('turns on with the number set just before (#1922)', async () => {
    // Not taken at the start: turning on hands a number over, the one set just before.
    refuses = 'setFindingsCap';
    await show();
    refuses = null;
    const sent = numbersSent();
    const turned = vi.spyOn(core.agents!, 'set').mockImplementation((on, always) => answers('set', () => (sent.push(`on with ${cap}`), (shell = { on, always }))));
    await act(async () => {
      hook.setFindingsCap(7);
      hook.setOn(true);
    });
    expect(turned).toHaveBeenCalledTimes(1);
    expect(sent).toEqual([7, 'on with 7']);
    expect(loadFindingsCap()).toBe(7);
  });

  /** Each number the link is sent from now on, in order; those in `not` are refused. */
  function numbersSent(...not: number[]) {
    const sent: unknown[] = [];
    const { setFindingsCap } = core.agents!;
    core.agents!.setFindingsCap = (to) => {
      sent.push(to);
      return not.includes(to) ? Promise.reject(new Error('refused')) : setFindingsCap(to);
    };
    return sent;
  }
  const notices = () => doc.say.mock.calls.map(([said]) => said.kind);

  it('hands the number kept over again when a new one is refused (#1922)', async () => {
    saveAgents({ on: true, always: [] });
    await show();
    const sent = numbersSent(7);
    await act(async () => hook.setFindingsCap(7));
    // The link may hold 7 for a core started later, though it was refused.
    expect(sent).toEqual([7, 50]);
    expect(shell.on).toBe(true);
    expect(notices()).toEqual(['agentFindingsCapNotSet']);
    expect([hook.findingsCap, loadFindingsCap()]).toEqual([50, 50]);
  });

  it('turns agents off, and says so, when the number kept is refused too (#1922)', async () => {
    saveAgents({ on: true, always: ['helper'] });
    await show();
    numbersSent(7, 50);
    await act(async () => hook.setFindingsCap(7));
    expect(shell).toEqual({ on: false, always: ['helper'] });
    expect(hook.agents?.on).toBe(false);
    expect(hook.capFailed).toBe(true);
    expect(notices()).toEqual(['agentsKeptOff']);
    // As at the start, the next one tries again.
    expect(loadAgents().on).toBe(true);
  });

  it('turns on once the limit is taken, when the user has agents on (#1922)', async () => {
    saveAgents({ on: true, always: ['helper'] });
    refuses = 'setFindingsCap';
    await show();
    refuses = null;
    await act(async () => hook.setFindingsCap(7));
    expect(shell).toEqual({ on: true, always: ['helper'] });
    expect(hook.agents?.on).toBe(true);
    expect(hook.capFailed).toBe(false);
    expect(notices().at(-1)).toBe('agentsTurnedOn');
  });

  it('stays off once the limit is taken, when the user only tried to turn them on (#1922)', async () => {
    refuses = 'setFindingsCap';
    await show();
    await act(async () => hook.setOn(true));
    expect(hook.capFailed).toBe(true);
    refuses = null;
    await act(async () => hook.setFindingsCap(7));
    expect(shell.on).toBe(false);
    expect(hook.capFailed).toBe(false);
  });

  it('keeps agents on for the next start when Always is withdrawn while they are kept off (#1922)', async () => {
    saveAgents({ on: true, always: ['helper'] });
    refuses = 'setFindingsCap';
    await show();
    await act(async () => void hook.withdrawAlways('helper'));
    expect(loadAgents()).toEqual({ on: true, always: [] });
  });

  describe('says that agents were kept off (#1922)', () => {
    beforeEach(() => {
      vi.useFakeTimers();
      saveAgents({ on: true, always: [] });
      refuses = 'setFindingsCap';
    });
    afterEach(() => void vi.useRealTimers());
    const wait = (ms: number) => act(async () => void vi.advanceTimersByTime(ms));
    /** The status line shows `next` from now on. */
    const says = (next: DocumentState) => {
      docState = next;
      return show();
    };

    it('once the page has started, and again after an open that took its place before it was read', async () => {
      docState = { kind: 'starting' };
      await show();
      expect(notices()).toEqual([]);
      await says({ kind: 'empty' });
      expect(notices()).toEqual(['agentsKeptOff']);
      await says({ kind: 'agentsKeptOff' });
      await wait(1000);
      // An open on its way shows no message; what it came to is read first.
      doc.opening = {} as Opening;
      await says({ kind: 'agentsKeptOff' });
      await wait(60_000);
      doc.opening = null;
      await says({ kind: 'openCancelled', name: 'case.sacm' });
      await wait(4000);
      expect(notices()).toHaveLength(1);
      await wait(1000);
      expect(notices()).toEqual(['agentsKeptOff', 'agentsKeptOff']);
      // Read by now: the next message takes its place for good.
      await says({ kind: 'agentsKeptOff' });
      await wait(5000);
      await says({ kind: 'openCancelled', name: 'case.sacm' });
      await wait(60_000);
      expect(notices()).toHaveLength(2);
    });

    it("never in the place of an error, or of an edit and its Undo", async () => {
      docState = { kind: 'unreadable' };
      await show();
      await wait(60_000);
      await says({ kind: 'undone', made: 3 });
      await wait(60_000);
      expect(notices()).toEqual([]);
    });
  });

  it('keeps the setting only once the shell has it', async () => {
    await show();
    refuses = 'set';
    await act(async () => hook.setOn(true));
    expect(loadAgents().on).toBe(false);
    refuses = null;
    await act(async () => hook.setOn(true));
    expect(loadAgents().on).toBe(true);
  });

  it('does not give back an Always withdrawn just before (#1280)', async () => {
    saveAgents({ on: true, always: ['helper'] });
    await show();
    await act(async () => {
      void hook.withdrawAlways('helper');
      hook.setOn(true);
    });
    expect(shell.always).toEqual([]);
    expect(loadAgents().always).toEqual([]);
  });

  it('holds what an agent filed until it is seen, and forgets it with the file', async () => {
    await show();
    await act(async () => filed({ client: 'helper', kind: 'finding', id: 'F1', node: null } as unknown as AgentFiled));
    expect(hook.news.map((each) => each.id)).toEqual(['F1']);
    expect(hook.unseen.size).toBe(1);
    await act(async () => hook.seen([...hook.unseen][0]!));
    expect(hook.unseen.size).toBe(0);
    await act(async () => filed({ client: 'helper', kind: 'finding', id: 'F2', node: null } as unknown as AgentFiled));
    await show(2);
    expect(hook.news).toEqual([]);
    expect(hook.unseen.size).toBe(0);
  });

  /** The review with each node's passes marked, at the time given. */
  const reviewed = (nodes: Record<string, Record<string, number>>, findings: unknown[] = []) =>
    ({
      marks: Object.entries(nodes).flatMap(([id, passes]) => Object.entries(passes).map(([pass, at]) => ({ node: { id }, profile: 'claim', pass, state: { state: 'current' }, at }))),
      findings,
      proposals: [],
      requests: [],
      requestNodes: [],
    }) as unknown as Review;
  const mark = (node = 'G3') => act(async () => filed({ client: 'helper', kind: 'mark', id: null, node }));
  const said = () => doc.sayNews.mock.calls.map(([news]) => [news.what, news.node]);

  it('says a node once, when its last check is marked, not at each check (#1506)', async () => {
    await show(1, reviewed({}));
    await mark();
    await show(1, reviewed({ G3: { wording: 1 } }));
    expect(said()).toEqual([]);
    await mark();
    await show(1, reviewed({ G3: { wording: 1, structure: 2 } }));
    expect(said()).toEqual([['mark', 'G3']]);
  });

  it('says a node checked again only when every check is in again (#1506)', async () => {
    await show(1, reviewed({ G3: { wording: 1, structure: 1 } }));
    await mark();
    await show(1, reviewed({ G3: { wording: 5, structure: 1 } }));
    expect(said()).toEqual([]);
    await mark();
    await show(1, reviewed({ G3: { wording: 5, structure: 6 } }));
    expect(said()).toEqual([['mark', 'G3']]);
  });

  it('says a finding at once, and nothing more where it is the last check (#1506)', async () => {
    const finding = { id: 'F1', node: { id: 'G3' }, profile: 'claim', pass: 'structure', state: { state: 'current' }, status: { status: 'open' }, filedAt: 2 };
    await show(1, reviewed({}));
    await mark();
    await act(async () => filed({ client: 'helper', kind: 'finding', id: 'F1', node: 'G3' }));
    await show(1, reviewed({ G3: { wording: 1 } }, [finding]));
    expect(said()).toEqual([['finding', 'G3']]);
  });

  it('names every node finished in one reading of the review (#1506)', async () => {
    await show(1, reviewed({}));
    await mark('G3');
    await mark('G4');
    await show(1, reviewed({ G3: { wording: 1, structure: 1 }, G4: { wording: 1, structure: 1 } }));
    expect(said()).toEqual([['mark', 'G3, G4']]);
  });
});
