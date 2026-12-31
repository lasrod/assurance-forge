// A stand-in for the desktop's link to agents, for the browser tests of the
// Agents (MCP) dialog, the questions and what an agent files (milestone 5,
// step 2, DL15). Only a build made with `--mode e2e` has it, and only with
// `?agents=fake`: a test asks and files through `window.__assuranceForgeAgents`,
// as af-mcp would through the desktop, and the page answers as it would there.
// A scripted agent's `call` goes to the core itself, in its worker, as the
// web link's does (`AgentSide`): what the core answers or refuses is real.

import type { AgentFiled, AgentNeed, AgentSaved, ReviewAsk } from '../../../crates/af-api/bindings/api';
import type { AgentAnswer, AgentFile, Agents, AgentServer, AgentTool, AgentToolDone, AgentToolRefusal, AgentsLink, AgentsPairing } from './Core';
import type { WorkerAgents } from './webAgents';

/** What the core answered a scripted agent's call: its answer, or its refusal's code and arguments. */
export interface FakeAgentsReply {
  answer: unknown;
  code: string | null;
  arguments: string[];
}

export interface FakeAgentsHook {
  /** A client asks to read, to file or to save: a question, as the desktop's grants make it. `title` is its `clientInfo.title`; `filed` and `batch`, for `moreFindings`, the findings the client filed on the case and the batch asked (#1151). */
  ask(client: string, need: AgentNeed, title?: string, filed?: number, batch?: number): string;
  /** A client files in the review: the page is told (DL8). */
  filed(what: AgentFiled): void;
  /** A client's `save` wrote the case or its review: the page is told, as the desktop tells it (SG6). */
  saved(what: AgentSaved): void;
  /** A client's request, listed (DL10). */
  request(client: string, tool: string, code: string | null): void;
  /** The question `id` dropped without the page being told, as the desktop drops one when the case changes. */
  withdraw(id: string): void;
  /** How the question `id` was answered, or null while it waits. */
  answered(id: string): AgentAnswer | null;
  /** Whether the question `id` was answered with the pattern library included, or null while it waits (TP15, #900). */
  answeredLibrary(id: string): boolean | null;
  /** The clients the user stopped sharing the pattern library with, in order (TP15, #900). */
  withdrawn(): string[];
  /** What the page last set: on, and the clients always allowed to file. */
  setting(): { on: boolean; always: string[] };
  /** The cap on an agent's findings the page last set, or null before it set one (#1151). */
  findingsCap(): number | null;
  /** What the page last told the shell for `review_request` (DL16): the active review request and the node selected. */
  told(): { asked: ReviewAsk | null; selected: string | null };
  /**
   * A scripted agent's call, by the client `client` in the af-mcp session
   * `session`, answered on the core as the link answers af-mcp's: listed,
   * and what it files told to the page. The script answers the core's own
   * questions to read (While this case is open, without the pattern
   * library) and to file (Always).
   */
  call(client: string, session: string, tool: string, args?: Record<string, unknown>): Promise<FakeAgentsReply>;
  /** The link as the shell has it: not listening, why, and the browser's pairing. */
  link(state: { listening?: boolean; failed?: string | null; pairing?: AgentsPairing | null }): void;
}

declare global {
  interface Window {
    __assuranceForgeAgents?: FakeAgentsHook;
    /** Set before the page loads: a client that asks as the link starts, before `set` answers. */
    __assuranceForgeAgentsAskOnStart?: { client: string; need: AgentNeed };
    /** Set before the page loads: how long, in ms, the shell takes to listen. */
    __assuranceForgeAgentsListenDelay?: number;
    /** Set before the page loads: how long, in ms, the shell takes to take a setting or a withdrawal of Always (#1280). */
    __assuranceForgeAgentsDelays?: { set?: number; withdrawAlways?: number };
    /** Set before the page loads: af-mcp as the desktop has it, or null for none; a Windows install's when unset. */
    __assuranceForgeAgentsServer?: AgentServer | null;
    /** The link takes no cap on an agent's findings while it is set (#1922). */
    __assuranceForgeAgentsCapRefused?: boolean;
    /** The files the page asked the shell to open (DI11), in order. */
    __assuranceForgeAgentsOpened?: AgentFile[];
    /** The AI tools as the shell finds them (#1619), set before the page loads or changed by the test; three not connected when unset. */
    __assuranceForgeAgentTools?: AgentTool[];
    /** What the page asked of the tools, in order: `connect codex`, with what it saw. */
    __assuranceForgeAgentToolsAsked?: string[];
    /** The shell cannot say how the tools are set up. */
    __assuranceForgeAgentToolsUnread?: boolean;
    /** What the shell refuses the next change with. */
    __assuranceForgeAgentToolsRefuse?: AgentToolRefusal;
    /** Set before the page loads: the shell could not open a file. */
    __assuranceForgeAgentsOpenFails?: boolean;
  }
}

/** The tools of a Windows user, none connected. */
function fakeTools(): AgentTool[] {
  const runs = String.raw`"C:\Program Files\Assurance Forge\af-mcp.exe"`;
  const home = String.raw`C:\Users\you`;
  const desktop = String.raw`${home}\AppData\Roaming\Claude\claude_desktop_config.json`;
  const codex = String.raw`${home}\.codex\config.toml`;
  return [
    { tool: 'claudeDesktop', state: 'notConnected', settings: desktop, copy: `${desktop}.before-assurance-forge-1`, runs, entry: 'none', more: [] },
    { tool: 'claudeCode', state: 'notConnected', settings: String.raw`${home}\.claude.json`, copy: null, runs, entry: 'none', more: [] },
    { tool: 'codex', state: 'notConnected', settings: codex, copy: `${codex}.before-assurance-forge-1`, runs, entry: 'none', more: [] },
  ];
}

/** `what` recorded, and `tool` changed as the shell would, unless the test has it refused. */
function changeTool(what: string, tool: AgentTool['tool'], change: (found: AgentTool) => AgentTool): AgentToolDone {
  const set = (to: typeof change) => {
    window.__assuranceForgeAgentTools = (window.__assuranceForgeAgentTools ?? fakeTools()).map((each) => (each.tool === tool ? to(each) : each));
  };
  const copy = (window.__assuranceForgeAgentTools ?? fakeTools()).find((each) => each.tool === tool)?.copy ?? null;
  (window.__assuranceForgeAgentToolsAsked ??= []).push(what);
  const refuse = window.__assuranceForgeAgentToolsRefuse;
  if (refuse) {
    window.__assuranceForgeAgentToolsRefuse = undefined;
    // The old entry is gone then, and the new one is not there.
    if (refuse.code === 'agent-tool-lost') set(gone);
    // As Tauri rejects: with what the command answered.
    throw refuse;
  }
  set(change);
  return { copy };
}

/** `found` with no entry of ours: Claude Code's file is only read, and no entry of its goes at the next. */
const gone = ({ tool, settings, runs }: AgentTool): AgentTool => {
  const copy = settings && tool !== 'claudeCode' ? `${settings}.before-assurance-forge-2` : null;
  return { tool, settings, copy, runs, entry: 'none', more: [], state: 'notConnected' };
};

/** The stand-in, answering a scripted agent's calls on `core`, the core's worker, when it is given. */
export function fakeAgents(core?: WorkerAgents): AgentsLink {
  /** A round trip of the shell, as long as a test asked it to be. */
  const slow = async (call: 'set' | 'withdrawAlways') => {
    const ms = window.__assuranceForgeAgentsDelays?.[call];
    if (ms) await new Promise((resolve) => setTimeout(resolve, ms));
  };
  const state: Agents = { on: false, listening: false, failed: null, asks: [], clients: [], always: [], activity: null };
  const answers = new Map<string, AgentAnswer>();
  const libraries = new Map<string, boolean>();
  const withdrawn: string[] = [];
  let told: { asked: ReviewAsk | null; selected: string | null } = { asked: null, selected: null };
  let next = 0;
  let findingsCap: number | null = null;
  const changes = new Set<() => void>();
  const filings = new Set<(what: AgentFiled) => void>();
  const savings = new Set<(what: AgentSaved) => void>();
  const changed = () => changes.forEach((listener) => listener());
  // Each client's title by its name, as the desktop keeps them.
  const titles = new Map<string, string>();
  const client = (name: string) => {
    let found = state.clients.find((each) => each.name === name);
    if (!found) {
      found = { name, title: null, reads: false, files: false, saves: false, citedFiles: false, library: false, requests: [] };
      state.clients.push(found);
    }
    found.title = titles.get(name) ?? null;
    return found;
  };
  const copy = (): Agents => structuredClone(state);
  // What agents did on the active review request, as the core in the
  // worker measured it from the calls it answered (step 2): the desktop's
  // link gives its page the same, from the same code.
  const heard = async () => {
    if (core) state.activity = (await core.state(state.on, state.listening, state.failed)).activity ?? null;
  };
  const ask = (name: string, need: AgentNeed, title?: string, filed?: number, batch?: number) => {
    next += 1;
    const id = `A${next}`;
    if (title) titles.set(name, title);
    state.asks.push({ id, client: name, title: titles.get(name) ?? null, need, filed: filed ?? null, batch: batch ?? null });
    client(name);
    changed();
    return id;
  };
  window.__assuranceForgeAgents = {
    ask,
    filed: (what) => filings.forEach((listener) => listener(what)),
    saved: (what) => savings.forEach((listener) => listener(what)),
    request: (name, tool, code) => {
      client(name).requests.push({ tool, at: Date.now(), code });
      changed();
    },
    withdraw: (id) => {
      state.asks = state.asks.filter((each) => each.id !== id);
    },
    answered: (id) => answers.get(id) ?? null,
    answeredLibrary: (id) => libraries.get(id) ?? null,
    withdrawn: () => [...withdrawn],
    setting: () => ({ on: state.on, always: [...state.always] }),
    findingsCap: () => findingsCap,
    told: () => structuredClone(told),
    call: async (name, session, tool, args = {}) => {
      if (!core) throw new Error('no core');
      const send = async () =>
        core.reply(
          'e2e-fake',
          JSON.stringify({ tool, arguments: args, client: name, ...(titles.has(name) ? { title: titles.get(name) } : {}), session, at: Date.now() }),
        );
      let replied = await send();
      // The core asks its user first: the script answers as the user would.
      for (let tries = 0; tries < 3; tries += 1) {
        const reply = replied.reply as { reply: string; code?: string; arguments?: string[] };
        const ask = reply.reply === 'refused' ? reply.arguments?.[0] : undefined;
        if (reply.code === 'AF-MCP-004' && ask) await core.answer(ask, 'whileOpen', false);
        else if (reply.code === 'AF-MCP-009' && ask) await core.answer(ask, 'always', false);
        else break;
        replied = await send();
      }
      const reply = replied.reply as { reply: string; answer?: unknown; code?: string; arguments?: string[] };
      const code = reply.reply === 'refused' ? (reply.code ?? null) : null;
      client(name).requests.push({ tool, at: Date.now(), code });
      await heard();
      changed();
      for (const what of replied.filed) filings.forEach((listener) => listener(what));
      return { answer: reply.answer ?? null, code, arguments: reply.arguments ?? [] };
    },
    link: (more) => {
      if (more.listening !== undefined) state.listening = more.listening;
      if (more.failed !== undefined) state.failed = more.failed;
      if (more.pairing !== undefined) state.pairing = more.pairing;
      changed();
    },
  };
  return {
    web: false,
    state: async () => copy(),
    // As a desktop installed on Windows has it, unless a test sets another.
    server: async () =>
      window.__assuranceForgeAgentsServer !== undefined
        ? structuredClone(window.__assuranceForgeAgentsServer)
        : {
            path: String.raw`C:\Program Files\Assurance Forge\af-mcp.exe`,
            os: 'windows',
            found: true,
            bundle: String.raw`C:\Program Files\Assurance Forge\agents\assurance-forge-0.4.0-windows-x86_64.mcpb`,
            plugin: String.raw`C:\Program Files\Assurance Forge\agents\claude-code`,
          },
    openFile: async (which) => {
      if (window.__assuranceForgeAgentsOpenFails) throw new Error('agent-file-unopened');
      (window.__assuranceForgeAgentsOpened ??= []).push(which);
    },
    tools: {
      look: async () => {
        if (window.__assuranceForgeAgentToolsUnread) throw new Error('unread');
        return structuredClone((window.__assuranceForgeAgentTools ??= fakeTools()));
      },
      connect: async (tool, seen) =>
        changeTool(`connect ${tool} ${seen ?? '-'}`, tool, (found) =>
          found.state === 'package' ? { ...found, also: null, entry: 'none' } : { tool, settings: found.settings, copy: null, runs: found.runs, entry: 'ours', more: [], state: 'connected', args: [] },
        ),
      disconnect: async (tool, seen) => changeTool(`disconnect ${tool} ${seen ?? '-'}`, tool, gone),
    },
    set: async (on, always) => {
      await slow('set');
      state.on = on;
      state.listening = on;
      state.always = [...always];
      // Not awaited, so the setting answers as soon as the stand-in's did;
      // the worker takes its calls in order, so a scripted call after it
      // finds it set.
      void core?.set(on, always).catch(() => undefined);
      // As the desktop's link starts, a client already waiting asks, just
      // after the answer: told only to a page that already listens.
      const early = window.__assuranceForgeAgentsAskOnStart;
      if (on && early) {
        window.__assuranceForgeAgentsAskOnStart = undefined;
        setTimeout(() => ask(early.client, early.need), 0);
      }
      return copy();
    },
    answer: async (id, answer, library) => {
      const ask = state.asks.find((each) => each.id === id);
      if (!ask) throw new Error('AF-MCP-011');
      libraries.set(id, library);
      // As the grants take it: any answer but for the session is for the client's others that wait too (#1735).
      const answered = state.asks.filter((each) => each.id === id || (answer !== 'once' && each.client === ask.client && each.need === ask.need));
      for (const each of answered) answers.set(each.id, answer);
      state.asks = state.asks.filter((each) => !answered.includes(each));
      const asked = client(ask.client);
      if (answer !== 'notNow') {
        if (ask.need === 'read') {
          asked.reads = true;
          // As the grants take it: only a reading allowed shares the library.
          if (library) asked.library = true;
        } else if (ask.need === 'file') asked.files = true;
        else if (ask.need === 'save') asked.saves = true;
        else if (ask.need === 'citedFiles') asked.citedFiles = true;
      }
      if (answer === 'always' && ask.need === 'file' && !state.always.includes(ask.client)) state.always.push(ask.client);
      return copy();
    },
    tell: async (asked, selected, caseName) => {
      told = { asked: asked ? structuredClone(asked) : null, selected };
      await core?.tell(asked, selected, caseName ?? null);
      const before = JSON.stringify(state.activity);
      await heard();
      if (JSON.stringify(state.activity) !== before) changed();
    },
    withdrawLibrary: async (name) => {
      withdrawn.push(name);
      client(name).library = false;
      await core?.withdrawLibrary(name);
      return copy();
    },
    // As the desktop's grants take it (#1280): no longer kept, and filing
    // goes with it, on or off; a client that has not called stays unlisted.
    withdrawAlways: async (name) => {
      await slow('withdrawAlways');
      if (!state.always.includes(name)) return copy();
      state.always = state.always.filter((each) => each !== name);
      const found = state.clients.find((each) => each.name === name);
      if (found) found.files = false;
      await core?.withdrawAlways(name);
      return copy();
    },
    tellPatterns: async (patterns) => {
      await core?.tellPatterns(patterns);
    },
    setFindingsCap: async (cap) => {
      if (window.__assuranceForgeAgentsCapRefused) throw new Error('refused');
      findingsCap = cap;
      // As the core's grants: a question whose client filed fewer than the
      // raised cap is answered by it, and goes.
      state.asks = state.asks.filter((each) => each.need !== 'moreFindings' || (each.filed ?? 0) >= cap);
      await core?.setFindingsCap(cap);
      return copy();
    },
    listen: async (onChanged, onFiled, onSaved) => {
      // The shell's listening is a round trip, as Tauri's is; a test may make it a slow one.
      await new Promise((resolve) => setTimeout(resolve, window.__assuranceForgeAgentsListenDelay ?? 50));
      changes.add(onChanged);
      filings.add(onFiled);
      if (onSaved) savings.add(onSaved);
      return () => {
        changes.delete(onChanged);
        filings.delete(onFiled);
        if (onSaved) savings.delete(onSaved);
      };
    },
  };
}
