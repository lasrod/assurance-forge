// A stand-in for the desktop's link to agents, for the browser tests of the
// Agents (MCP) dialog, the questions and what an agent files (milestone 5,
// step 2, G3). Only a build made with `--mode e2e` has it, and only with
// `?agents=fake`: a test asks and files through `window.__assuranceForgeAgents`,
// as af-mcp would through the desktop, and the page answers as it would there.

import type { AgentFiled, AgentNeed, Agents } from '../../../crates/af-api/bindings/api';
import type { AgentAnswer, AgentsLink } from './Core';

export interface FakeAgentsHook {
  /** A client asks to read or to file: a question, as the desktop's grants make it. */
  ask(client: string, need: AgentNeed): string;
  /** A client files in the review: the page is told (DL8). */
  filed(what: AgentFiled): void;
  /** A client's request, listed (DL10). */
  request(client: string, tool: string, code: string | null): void;
  /** How the question `id` was answered, or null while it waits. */
  answered(id: string): AgentAnswer | null;
  /** What the page last set: on, and the clients always allowed to file. */
  setting(): { on: boolean; always: string[] };
}

declare global {
  interface Window {
    __assuranceForgeAgents?: FakeAgentsHook;
  }
}

export function fakeAgents(): AgentsLink {
  const state: Agents = { on: false, listening: false, failed: null, asks: [], clients: [], always: [] };
  const answers = new Map<string, AgentAnswer>();
  let next = 0;
  const changes = new Set<() => void>();
  const filings = new Set<(what: AgentFiled) => void>();
  const changed = () => changes.forEach((listener) => listener());
  const client = (name: string) => {
    let found = state.clients.find((each) => each.name === name);
    if (!found) {
      found = { name, reads: false, files: false, requests: [] };
      state.clients.push(found);
    }
    return found;
  };
  const copy = (): Agents => structuredClone(state);
  window.__assuranceForgeAgents = {
    ask: (name, need) => {
      next += 1;
      const id = `A${next}`;
      state.asks.push({ id, client: name, need });
      client(name);
      changed();
      return id;
    },
    filed: (what) => filings.forEach((listener) => listener(what)),
    request: (name, tool, code) => {
      client(name).requests.push({ tool, at: Date.now(), code });
      changed();
    },
    answered: (id) => answers.get(id) ?? null,
    setting: () => ({ on: state.on, always: [...state.always] }),
  };
  return {
    state: async () => copy(),
    set: async (on, always) => {
      state.on = on;
      state.listening = on;
      state.always = [...always];
      return copy();
    },
    answer: async (id, answer) => {
      const ask = state.asks.find((each) => each.id === id);
      if (!ask) throw new Error('AF-MCP-011');
      answers.set(id, answer);
      state.asks = state.asks.filter((each) => each.id !== id);
      const asked = client(ask.client);
      if (answer !== 'notNow') {
        if (ask.need === 'read') asked.reads = true;
        else asked.files = true;
      }
      if (answer === 'always' && ask.need === 'file' && !state.always.includes(ask.client)) state.always.push(ask.client);
      return copy();
    },
    listen: async (onChanged, onFiled) => {
      changes.add(onChanged);
      filings.add(onFiled);
      return () => {
        changes.delete(onChanged);
        filings.delete(onFiled);
      };
    },
  };
}
