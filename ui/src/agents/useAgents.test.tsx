// @vitest-environment happy-dom
//
// The agents' link as the page holds it (DL5 to DL10): what is handed over as
// the page starts and in which order, what is kept only once the shell has
// it, and what an agent filed until the user has been to see it.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { AgentFiled, Agents, Core, Review } from '../core/Core';
import { translate } from '../i18n/messages';
import { loadAgents, saveAgents } from './agents';
import { useAgents } from './useAgents';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let root: Root;
let hook: ReturnType<typeof useAgents>;
let calls: string[];
let shell: { on: boolean; always: string[] };
let refuses: string | null;
let filed: (what: AgentFiled) => void;
let core: Core;
const doc = { say: vi.fn(), sayNews: vi.fn(), agentSaved: vi.fn(), reviewChanged: vi.fn() };

const now = () => ({ ...shell, asks: [], clients: [] }) as unknown as Agents;
const answers = async (name: string, change: () => void = () => undefined) => {
  calls.push(name);
  if (refuses === name) throw new Error('refused');
  change();
  return now();
};

const passesOf = () => ['wording', 'structure'];
function Page({ opened, review = null }: { opened: number; review?: Review | null }) {
  hook = useAgents(core, { opened, state: { kind: 'empty' }, review, outline: [], passesOf, language: 'en', t: (key, values) => translate('en', key, values), doc });
  return null;
}
const show = (opened = 1, review: Review | null = null) => act(async () => root.render(<Page opened={opened} review={review} />));

beforeEach(() => {
  localStorage.clear();
  vi.clearAllMocks();
  calls = [];
  refuses = null;
  shell = { on: false, always: [] };
  core = {
    agents: {
      listen: async (_changed: () => void, onFiled: (what: AgentFiled) => void) => {
        calls.push('listen');
        filed = onFiled;
        return () => undefined;
      },
      setChallenges: () => answers('setChallenges'),
      setFindingsCap: () => answers('setFindingsCap'),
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
    expect(calls).toEqual(['listen', 'setChallenges', 'setFindingsCap', 'set']);
    expect(hook.agents?.on).toBe(true);
    expect(shell.always).toEqual(['helper']);
  });

  it('says that it could not be handed over, rather than starting for ever', async () => {
    refuses = 'set';
    await show();
    expect(hook.agents).toBeNull();
    expect(hook.handOverFailed).toBe(true);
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

  it('says a node once, when its last check is marked, not at each check (#1506)', async () => {
    const reviewed = (...passes: string[]) =>
      ({ marks: passes.map((pass) => ({ node: { id: 'G3' }, profile: 'claim', pass, state: { state: 'current' }, at: 1 })), findings: [], proposals: [], requests: [], requestNodes: [] }) as unknown as Review;
    const mark = { client: 'helper', kind: 'mark', id: null, node: 'G3' } as AgentFiled;
    await show(1, reviewed());
    await act(async () => filed(mark));
    await show(1, reviewed('wording'));
    expect(doc.sayNews).not.toHaveBeenCalled();
    await act(async () => filed(mark));
    await show(1, reviewed('wording', 'structure'));
    expect(doc.sayNews).toHaveBeenCalledTimes(1);
    expect(doc.sayNews).toHaveBeenCalledWith(expect.objectContaining({ what: 'mark', node: 'G3' }));
    // A finding is said at once, and stands for the checks before it.
    await act(async () => filed(mark));
    await act(async () => filed({ client: 'helper', kind: 'finding', id: 'F1', node: 'G3' }));
    await show(1, reviewed('wording', 'structure'));
    expect(doc.sayNews).toHaveBeenCalledTimes(2);
    expect(doc.sayNews).toHaveBeenLastCalledWith(expect.objectContaining({ what: 'finding', id: 'F1' }));
  });
});
