// The browser's link to agents (milestone 5, step 3; "The web link" in
// ARCHITECTURE.md, WL1 to WL12). A page cannot listen, so while Agents (MCP)
// is on it dials the af-mcp its user's agent runs, on 127.0.0.1, every few
// seconds until one answers (WL2, WL4). Each side then proves it holds the
// pairing code the page shows and the user gave the agent, without sending
// it (WL5): af-mcp first, so a program squatting on the port learns nothing
// from the page. Once paired, af-mcp's calls are the desktop link's, and the
// core's worker answers each as the desktop answers it (`af_api::agents`):
// the same grants, the same questions, the same news of what an agent filed.

import type { AgentFiled, LibraryPattern, ReviewAsk } from '../../../crates/af-api/bindings/api';
import type { AgentAnswer, AgentChallenges, Agents, AgentsLink, AgentsPairing, ShellAgents } from './Core';
import { POISONED } from './workerLink';

/** The port af-mcp listens on for the page (WL4): af-mcp's `web::DEFAULT_PORT`. */
export const AGENTS_PORT = 47613;

/** How long the page waits between dials while it is not paired (WL4): af-mcp's `pair` waits five seconds for it. */
export const DIAL_EVERY = 2000;

/**
 * How long nothing answers before the page says so (#1465): a minute, in milliseconds. Most often the agent was not
 * given the code, or runs an older Assurance Forge server, which has no `pair`. Time, not a count of dials: browsers
 * hold back each dial after a failed one for longer and longer, up to a minute in Firefox.
 */
export const UNANSWERED_AFTER = 60_000;

/**
 * How long a program that took the connection has to pair (#1815), in milliseconds, before the page lets it go and
 * dials again (WL4): af-mcp waits five seconds for each of the page's messages. From when it took it, as the browser may ask the user first.
 */
export const PAIRED_WITHIN = 10_000;

/**
 * How many dials in a row find nothing listening before the af-mcp the page was paired with is taken to have ended
 * (#1761). It listens for as long as it runs, so one connection gone, as after the computer slept, is dialled again and
 * let in; two, as one dial can meet it with its few places for a handshake taken.
 */
const GONE_AFTER = 2;

/**
 * How many connections in a row are taken and hear nothing in PAIRED_WITHIN before the af-mcp the page was paired with is
 * taken to have ended (#1815). af-mcp speaks or closes within half that time; one held up, as the computer wakes, may miss it.
 */
const SILENT_AFTER = 3;

/** Where the page keeps its code while Agents (MCP) is on, for this tab alone: a reload dials with it again (WL8). */
const PAIRING_KEY = 'assurance-forge.agents.pairing.v1';

/** Crockford's base 32, which leaves out I, L, O and U: what af-mcp reads a code in. */
const ALPHABET = '0123456789ABCDEFGHJKMNPQRSTVWXYZ';
/** A code's length: 26 symbols of 5 bits, 130 bits, at least the 128 ASVS L2 asks (WL5, #920). */
export const CODE_LENGTH = 26;

/** AF-MCP-021: the code af-mcp proved is not this page's. */
export const CODE_MISMATCH = 'AF-MCP-021';

/** AF-MCP-022: af-mcp has a page already, which may be this one, its last connection not yet known to be gone. */
const ANOTHER_PAGE = 'AF-MCP-022';

/** AF-MCP-011 (`af_agent::codes::ARGUMENT`): a call that names another session than af-mcp's welcome did (#1815). */
const ANOTHER_SESSION = { reply: 'refused', code: 'AF-MCP-011', arguments: ['session'] };

/**
 * af-mcp's call refused once the core trapped (`af_agent::codes::STOPPED`,
 * AF-MCP-047): what stopped is the application, `af_agent::stopped::APPLICATION`,
 * which a reload of the page starts again (#1154).
 */
const STOPPED_REPLY = { reply: 'refused', code: 'AF-MCP-047', arguments: ['application'] };

/**
 * A new pairing code: 26 symbols, each of 32, from the browser's generator. Each symbol is one random byte's low
 * five bits; 256 is 8 times 32, so every symbol is as likely as another, and the code holds 26 times 5, 130 bits.
 */
export function newCode(random: (bytes: Uint8Array) => Uint8Array = (bytes) => crypto.getRandomValues(bytes)): string {
  const bytes = random(new Uint8Array(CODE_LENGTH));
  return Array.from(bytes, (byte) => ALPHABET[byte % 32]).join('');
}

/** A code as the page shows it: groups of four, the last of two, joined by dashes. */
export function shownCode(code: string): string {
  return code.match(/.{1,4}/g)?.join('-') ?? code;
}

/** The code as shown, in its groups, each with the dash after it: the dialog keeps each whole, so a line breaks only after a dash. */
export function codeGroups(code: string): string[] {
  return shownCode(code).match(/[^-]+-?/g) ?? [];
}

function hex(bytes: ArrayBuffer | Uint8Array): string {
  return Array.from(new Uint8Array(bytes), (byte) => byte.toString(16).padStart(2, '0')).join('');
}

/**
 * The setting `setAgents` was last given, `[on, always]`, without `client` among those always allowed to file: what a
 * core started in place of one stopped is given once the user withdrew it (#1280), so that core never has it back.
 */
export function settingWithout(given: unknown[] | undefined, client: string): unknown[] | undefined {
  if (!given) return given;
  const [on, always] = given as [boolean, string[]];
  return [on, always.filter((name) => name !== client)];
}

/** 32 random bytes as hex: a nonce, new for each connection. */
export function nonce(): string {
  return hex(crypto.getRandomValues(new Uint8Array(32)));
}

/** HMAC-SHA-256 of `label`, `page` and `mcp`, one to a line, keyed by `code`, as hex: af-mcp's `web::proof`. */
export async function proof(code: string, label: 'af-mcp' | 'page', page: string, mcp: string): Promise<string> {
  const encoder = new TextEncoder();
  const key = await crypto.subtle.importKey('raw', encoder.encode(code), { name: 'HMAC', hash: 'SHA-256' }, false, ['sign']);
  return hex(await crypto.subtle.sign('HMAC', key, encoder.encode(`${label}\n${page}\n${mcp}`)));
}

/** Whether `a` is `b`, reading every character whatever differs. */
function same(a: string, b: string): boolean {
  if (a.length !== b.length) return false;
  let differ = 0;
  for (let at = 0; at < a.length; at += 1) differ |= a.charCodeAt(at) ^ b.charCodeAt(at);
  return differ === 0;
}

/** An agent's call answered in the worker (af-wasm's `agentReply`): the reply for af-mcp, and what the page is told. */
export interface AgentReplied {
  reply: unknown;
  changed: boolean;
  filed: AgentFiled[];
}

/** What the web link asks of the core's worker: af-wasm's agent calls. */
export interface WorkerAgents {
  reply(instance: string, call: string): Promise<AgentReplied>;
  state(on: boolean, listening: boolean, failed: string | null): Promise<ShellAgents>;
  set(on: boolean, always: string[]): Promise<void>;
  answer(id: string, answer: AgentAnswer, library: boolean): Promise<void>;
  /** The user stops sharing their pattern library with a client (#900). */
  withdrawLibrary(client: string): Promise<void>;
  /** The user withdraws Always for this client from a client (#1280). */
  withdrawAlways(client: string): Promise<void>;
  /** When an agent may challenge (CR11 of the challenge round). */
  setChallenges(setting: AgentChallenges): Promise<void>;
  /** How many findings an agent files before the user is asked (#1151). */
  setFindingsCap(cap: number): Promise<void>;
  /** af-mcp's session ended: what it asked and the user has not answered is withdrawn (#1761), and what was allowed it alone ends (#1815). */
  sessionEnded(session: string): Promise<void>;
  tell(asked: ReviewAsk | null, selected: string | null, caseName: string | null): Promise<void>;
  /** The library's patterns, for `patterns` and `pattern` (#900). */
  tellPatterns(patterns: LibraryPattern[]): Promise<void>;
}

/** What the link needs of a WebSocket: the browser's, or a stand-in in the tests. */
export interface Socket {
  send(data: string): void;
  close(): void;
  onopen: ((event: Event) => void) | null;
  onmessage: ((event: MessageEvent) => void) | null;
  onclose: ((event: CloseEvent) => void) | null;
  onerror: ((event: Event) => void) | null;
}

export interface WebAgentsOptions {
  worker: WorkerAgents;
  /** af-mcp's port: {@link AGENTS_PORT}, but in the browser tests' build. */
  port?: number;
  dial?: (url: string) => Socket;
  /** Where the code is kept for this tab: sessionStorage. */
  storage?: Pick<Storage, 'getItem' | 'setItem' | 'removeItem'> | null;
  /** Calls `retry` after `ms`: setTimeout, or the tests' clock. */
  later?: (retry: () => void, ms: number) => () => void;
  /** Whether the browser has refused this page local network access (WL10). */
  blocked?: () => Promise<boolean>;
  code?: () => string;
}

/** The browser's link to agents, and what the page's core tells it. */
export interface WebAgents extends AgentsLink {
  /** A case opened or closed in the worker: the questions about the last went with it (DL6). */
  caseChanged(): void;
  dispose(): void;
}

/** Whether Chrome's local network access is refused this page, where the browser says (WL10). */
async function refusedLocalAccess(): Promise<boolean> {
  for (const name of ['local-network-access', 'loopback-network']) {
    try {
      const status = await navigator.permissions.query({ name } as unknown as PermissionDescriptor);
      if (status.state === 'denied') return true;
    } catch {
      // A browser without it.
    }
  }
  return false;
}

function sessionStore(): Pick<Storage, 'getItem' | 'setItem' | 'removeItem'> | null {
  try {
    return sessionStorage;
  } catch {
    return null;
  }
}

/** The session af-mcp's call names; null where it names none, or is no call. */
function sessionOf(call: string): string | null {
  try {
    const { session } = (JSON.parse(call) ?? {}) as Record<string, unknown>;
    return typeof session === 'string' ? session : null;
  } catch {
    return null;
  }
}

/** What af-mcp sends before the pairing is done (af-mcp's `web` messages). */
type Greeting = { challenge: { mcp: string; proof: string } } | { welcome: { session: string } } | { refused: { code: string } };

/** af-mcp's message, or null where it is none this page knows: exactly one greeting, whole. */
function greetingOf(text: string): Greeting | null {
  let said: unknown;
  try {
    said = JSON.parse(text);
  } catch {
    return null;
  }
  if (typeof said !== 'object' || said === null) return null;
  const field = (at: unknown, key: string): string | null => {
    const value = typeof at === 'object' && at !== null ? (at as Record<string, unknown>)[key] : null;
    return typeof value === 'string' ? value : null;
  };
  const { challenge, welcome, refused } = said as Record<string, unknown>;
  if ([challenge, welcome, refused].filter((each) => each !== undefined).length !== 1) return null;
  const [mcp, proven, session, code] = [field(challenge, 'mcp'), field(challenge, 'proof'), field(welcome, 'session'), field(refused, 'code')];
  if (mcp !== null && proven !== null) return { challenge: { mcp, proof: proven } };
  if (session !== null) return { welcome: { session } };
  return code === null ? null : { refused: { code } };
}

export function createWebAgents(options: WebAgentsOptions): WebAgents {
  const { worker } = options;
  const port = options.port ?? AGENTS_PORT;
  const dial = options.dial ?? ((url: string) => new WebSocket(url) as Socket);
  const storage = options.storage === undefined ? sessionStore() : options.storage;
  const later =
    options.later ??
    ((retry: () => void, ms: number) => {
      const timer = setTimeout(retry, ms);
      return () => clearTimeout(timer);
    });
  const blocked = options.blocked ?? refusedLocalAccess;
  const makeCode = options.code ?? (() => newCode());

  let on = false;
  let pairing: AgentsPairing | null = null;
  let socket: Socket | null = null;
  let connected = false;
  // Ends the wait for af-mcp's first answer, while there is one (#1465).
  let unwatch: (() => void) | null = null;
  let waiting: (() => void) | null = null;
  // Connections in a row that ended with no word this page knows (#1465).
  let wordless = 0;
  // Connections in a row let go of here, as what took them said nothing this page knows (#1815).
  let silent = 0;
  // The af-mcp session last paired with, until it is known to have ended, and the dials in a row since that nothing took (#1761).
  let session: string | null = null;
  let unheard = 0;
  // The connections a program on the port took, so that a dial's end is not judged after a later one was.
  let taken = 0;
  // The instance the core answers as (MF13): new each time the link is turned on.
  let instance = '';
  const changes = new Set<() => void>();
  const filings = new Set<(what: AgentFiled) => void>();
  const changed = () => changes.forEach((listener) => listener());

  const kept = (): string | null => {
    const code = storage?.getItem(PAIRING_KEY) ?? null;
    return code && code.length === CODE_LENGTH && [...code].every((symbol) => ALPHABET.includes(symbol)) ? code : null;
  };
  const say = (state: AgentsPairing['state'], refused: string | null = null) => {
    if (!pairing || (pairing.state === state && pairing.refused === refused)) return;
    pairing = { ...pairing, state, refused };
    changed();
  };

  /** Waits for af-mcp from now, and says so when nothing has answered: also in place of an old refusal, as each new one starts the wait again (#1815). */
  const watch = () => {
    unwatch?.();
    unwatch = null;
    if (!on) return;
    unwatch = later(() => {
      unwatch = null;
      if (pairing?.state === 'dialing' || pairing?.state === 'refused') say('unanswered');
    }, UNANSWERED_AFTER);
  };
  const answered = () => {
    unwatch?.();
    unwatch = null;
    if (pairing?.state === 'unanswered') say('dialing');
  };

  /** The session last paired with ended, or lets this page in no more: its questions leave the page (#1761), and what was allowed it alone ends (#1815). The call fails only where the worker stopped, its grants gone with it, and every call after fails too: it is not made again. */
  const sessionEnded = () => {
    const ended = session;
    session = null;
    unheard = 0;
    if (ended === null) return;
    void worker.sessionEnded(ended).then(changed, () => undefined);
  };

  const schedule = () => {
    waiting?.();
    waiting = null;
    if (!on) return;
    waiting = later(() => {
      waiting = null;
      open();
    }, DIAL_EVERY);
  };

  function open() {
    if (!on || socket || !pairing) return;
    const code = pairing.code;
    const page = nonce();
    let ws: Socket;
    try {
      ws = dial(`ws://127.0.0.1:${port}/`);
    } catch {
      schedule();
      return;
    }
    socket = ws;
    // Each message in turn: the proofs take a moment, and calls are answered in the order sent.
    let queue = Promise.resolve();
    let opened = false;
    // Whether it came to something: a program that takes the connection and says nothing, or stops half way, has not answered (#1737, #1815).
    let heard = false;
    const came = () => {
      if (heard) return;
      heard = true;
      answered();
    };
    // Lets go of one that does not pair in time.
    let overdue: (() => void) | null = null;
    const inTime = () => {
      overdue?.();
      overdue = null;
    };
    // The session af-mcp's welcome named: every call is of it.
    let paired: string | null = null;
    // Whether what this connection came to is already told, or af-mcp spoke as this page does.
    let understood = false;
    let mcpNonce = '';
    const end = () => {
      if (socket !== ws) return;
      socket = null;
      // Ended from this side once paired: the page is not paired any more.
      if (connected) {
        connected = false;
        say('dialing');
      }
      try {
        ws.close();
      } catch {
        // Closed already.
      }
    };
    const handle = async (text: string) => {
      if (socket !== ws) return;
      if (paired !== null) {
        // That session's end takes its questions away: another's would stay (#1815).
        if (sessionOf(text) !== paired) {
          ws.send(JSON.stringify(ANOTHER_SESSION));
          return;
        }
        // af-mcp's call, answered on the core as the desktop answers it.
        let replied: AgentReplied;
        try {
          replied = await worker.reply(instance, text);
        } catch (error) {
          // The core trapped: every call is refused until the page is
          // loaded again, as the desktop and af-mcp refuse (#1144, #1154).
          if (!(error instanceof Error && error.message === POISONED)) throw error;
          if (socket === ws) ws.send(JSON.stringify(STOPPED_REPLY));
          return;
        }
        // Done on the core: told before the reply, which af-mcp may not be there for any more (#1815).
        if (replied.changed) changed();
        for (const what of replied.filed) filings.forEach((listener) => listener(what));
        if (socket === ws) ws.send(JSON.stringify(replied.reply));
        return;
      }
      const greeting = greetingOf(text);
      if (!greeting) {
        // Another version's words, or another program's: this page cannot pair with it (#1465).
        came();
        understood = true;
        // The port is one af-mcp's for as long as it runs, so the session last paired with is over (#1815).
        sessionEnded();
        say('differs');
        end();
        return;
      }
      understood = true;
      wordless = 0;
      silent = 0;
      if ('refused' in greeting) {
        came();
        // The af-mcp on the port has no code of this page's: none of this page's waits on it any more (#1761).
        if (greeting.refused.code !== ANOTHER_PAGE) sessionEnded();
        say('refused', greeting.refused.code);
        end();
        return;
      }
      if ('challenge' in greeting) {
        mcpNonce = greeting.challenge.mcp;
        // af-mcp proves it holds the code first: the page proves nothing to a program that does not (WL5).
        const right = same(greeting.challenge.proof, await proof(code, 'af-mcp', page, mcpNonce));
        // Gone meanwhile, it says nothing of the connection there is now (#1815).
        if (socket !== ws) return;
        if (!right) {
          came();
          sessionEnded();
          say('refused', CODE_MISMATCH);
          end();
          return;
        }
        const ours = await proof(code, 'page', page, mcpNonce);
        if (socket === ws) ws.send(JSON.stringify({ proof: ours }));
        return;
      }
      if ('welcome' in greeting && mcpNonce) {
        // The port is one af-mcp's for as long as it runs: another session on it is there because the last one ended.
        came();
        inTime();
        const now = greeting.welcome.session;
        if (session !== now) sessionEnded();
        session = now;
        paired = now;
        connected = true;
        say('connected');
        return;
      }
      came();
      sessionEnded();
      say('differs');
      end();
    };
    ws.onopen = () => {
      opened = true;
      overdue = later(() => {
        overdue = null;
        silent += 1;
        if (silent >= SILENT_AFTER) sessionEnded();
        end();
      }, PAIRED_WITHIN);
      unheard = 0;
      taken += 1;
      ws.send(JSON.stringify({ pair: { page } }));
    };
    ws.onmessage = (event: MessageEvent) => {
      const text = typeof event.data === 'string' ? event.data : '';
      queue = queue.then(() => handle(text)).catch(() => end());
    };
    ws.onerror = () => undefined;
    ws.onclose = () => {
      inTime();
      const wasOurs = socket === ws;
      if (wasOurs) socket = null;
      if (wasOurs && opened && !understood) {
        // It let the page in and left with no word: an af-mcp that does not
        // know the page's first message does that. Once can be one closing.
        wordless += 1;
        if (wordless > 1) {
          // As of one whose words are not af-mcp's: it is no af-mcp this page was paired with (#1815).
          sessionEnded();
          say('differs');
        }
      } else if (!opened) {
        wordless = 0;
        silent = 0;
        if (wasOurs && session !== null) {
          const [whose, before] = [session, taken];
          // One the browser itself refused says nothing of af-mcp (WL10).
          void blocked().then((refused) => {
            if (refused || !on || session !== whose || taken !== before) return;
            unheard += 1;
            if (unheard >= GONE_AFTER) sessionEnded();
          });
        }
        if (pairing?.state === 'differs') {
          // Nothing listens any more: waiting for one again.
          say('dialing');
          watch();
        }
      }
      if (connected && wasOurs) {
        connected = false;
        say('dialing');
      } else if (paired === null && (pairing?.state === 'dialing' || pairing?.state === 'unanswered')) {
        // Nothing answered: the browser may be what refused (WL10).
        void blocked().then((refused) => {
          if (refused && on && !connected) say('blocked');
        });
      }
      if (wasOurs || !socket) {
        // One that had answered is gone: the wait starts again.
        if (heard) watch();
        schedule();
      }
    };
  }

  const start = () => {
    wordless = 0;
    silent = 0;
    const code = kept() ?? makeCode();
    storage?.setItem(PAIRING_KEY, code);
    instance = `web-${nonce().slice(0, 16)}`;
    pairing = { code, state: 'dialing', refused: null };
    watch();
    open();
  };
  const stop = () => {
    waiting?.();
    waiting = null;
    unwatch?.();
    unwatch = null;
    const ws = socket;
    socket = null;
    connected = false;
    // Its questions go with the setting (DL5).
    session = null;
    unheard = 0;
    ws?.close();
    pairing = null;
    storage?.removeItem(PAIRING_KEY);
  };

  const state = async (): Promise<Agents> => ({
    ...(await worker.state(on, on && connected, null)),
    pairing: on ? pairing : null,
  });

  return {
    web: true,
    state,
    // No page can know where af-mcp is: the setup names the program.
    server: async () => null,
    set: async (next, always) => {
      // Off at once: no call af-mcp sends after this reaches the worker,
      // whose grants the setting clears (DL5).
      if (!next && on) {
        on = false;
        stop();
      }
      await worker.set(next, always);
      if (next && !on) {
        on = true;
        start();
      }
      return state();
    },
    codeCopied: () => {
      if (pairing?.state === 'unanswered') say('dialing');
      if (pairing?.state === 'dialing' || pairing?.state === 'refused') watch();
    },
    answer: async (id, answer, library) => {
      await worker.answer(id, answer, library);
      return state();
    },
    withdrawLibrary: async (client) => {
      await worker.withdrawLibrary(client);
      return state();
    },
    withdrawAlways: async (client) => {
      await worker.withdrawAlways(client);
      return state();
    },
    setChallenges: (setting) => worker.setChallenges(setting),
    setFindingsCap: async (cap) => {
      // A raised cap may answer a question waiting below it: read again.
      await worker.setFindingsCap(cap);
      return state();
    },
    tell: (asked, selected, caseName) => worker.tell(asked, selected, caseName ?? null),
    tellPatterns: (patterns) => worker.tellPatterns(patterns),
    listen: async (onChanged, onFiled) => {
      changes.add(onChanged);
      filings.add(onFiled);
      return () => {
        changes.delete(onChanged);
        filings.delete(onFiled);
      };
    },
    caseChanged: () => {
      if (on) changed();
    },
    dispose: () => {
      on = false;
      waiting?.();
      waiting = null;
      unwatch?.();
      unwatch = null;
      const ws = socket;
      socket = null;
      ws?.close();
      changes.clear();
      filings.clear();
    },
  };
}
