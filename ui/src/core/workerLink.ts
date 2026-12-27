// The page's end of the link to the browser's core in its Web Worker (P5 of
// docs/roadmap/responsiveness.md). Each call is a message, and the worker
// starts each as it arrives, in the order the page made them, as the calls
// started when the core ran on the page: one queue, nothing reordered.

import type { StartCause } from './startCause';

/** A call to the worker: `method` of its calls (wasmCalls.ts), or `start`. */
export interface Call {
  id: number;
  method: string;
  args: unknown[];
}

/** What a call threw, as it can cross to the page: an error by its name and message, anything else as it was. */
export type Thrown = { error: true; name: string; message: string } | { error: false; value: unknown };

/** An answer the worker passes on as the core's JSON text, for the page to parse. */
export class JsonText {
  constructor(readonly text: string) {}
}

/** The worker's answer to the call `id`: a value, JSON text to parse, or what the call threw. */
export type Answer =
  | { id: number; ok: true; value: unknown }
  | { id: number; ok: true; json: string }
  | { id: number; ok: false; thrown: Thrown };

/** The worker could not read a call: which one is unknown, so the page ends the link. */
export interface Lost {
  lost: true;
}

/** A call trapped in the core: the page refuses every call on its way and after, and takes no late answer. */
export interface Poisoned {
  poisoned: true;
}

/**
 * An open's phase as it starts in the worker (RS9): its code, told while
 * the open runs, and the open's number, counted from 1 as the opens (a
 * file, a new case or pattern) arrive in this worker.
 */
export interface Phase {
  phase: string;
  open: number;
}

/**
 * The core's WebAssembly as the worker downloads it (#1110): the bytes read,
 * its size where the response gives it exactly (not compressed), whether it
 * has all arrived, and whether the download failed.
 */
export interface Loading {
  loading: CoreDownload;
}

export interface CoreDownload {
  loaded: number;
  total: number | null;
  done: boolean;
  failed: boolean;
  /** Why it failed (#1382). */
  cause?: StartCause;
}

/** What the worker sends the page. */
export type FromWorker = Answer | Lost | Poisoned | Phase | Loading;

/**
 * The core can no longer be trusted: a call trapped in the WebAssembly (a
 * panic). Every call after is refused with it, the code the desktop's
 * commands answer after a panic (P4), and an agent's with AF-MCP-047 (#1154).
 */
export const POISONED = 'core-poisoned';
/**
 * The core was disposed of, or its worker is gone with nothing trapped (it
 * failed outside a call, a call or an answer could not be read, a new one
 * did not start): a call after is refused with it, and an agent is not told
 * of a crash (#1154).
 */
export const WORKER_DISPOSED = 'core-disposed';

/** What `thrown` was in the worker, thrown again on the page. */
export function rethrown(thrown: Thrown): unknown {
  if (!thrown.error) return thrown.value;
  const error = new Error(thrown.message);
  error.name = thrown.name;
  return error;
}

/** `error`, made to cross: an error keeps its name and message, as `String(error)` reads them. */
export function crossing(error: unknown): Thrown {
  if (error instanceof Error) return { error: true, name: error.name, message: error.message };
  // Strings, numbers and the like cross as they are; anything else as its text.
  const plain = error === null || ['string', 'number', 'boolean', 'undefined'].includes(typeof error);
  return { error: false, value: plain ? error : String(error) };
}

/** What the page needs of a worker: `Worker`, or a stand-in in the tests. */
export interface Port {
  postMessage(message: Call): void;
  terminate(): void;
  onmessage: ((event: MessageEvent<FromWorker>) => void) | null;
  onerror: ((event: ErrorEvent) => void) | null;
  onmessageerror: ((event: MessageEvent) => void) | null;
}

export interface Link {
  /** Calls `method` in the worker with `args`, copied there; its answer, or what it threw. */
  call(method: string, args: unknown[]): Promise<unknown>;
  /** Ends the worker: the calls on their way and every call after are refused. */
  dispose(): void;
  /**
   * Stops the worker and goes on in `port`'s, as Cancel stops an open
   * (RS8): `start` is sent there first, and nothing else until it has
   * answered. Each call on its way that `answered` gives an answer for is
   * answered so at once; every other, and every call made meanwhile, is
   * sent there after `start` and `then`, in the order the page made them.
   * Should the start fail, they and every call after are refused with
   * {@link WORKER_DISPOSED}.
   */
  restart(port: Port, start: Omit<Call, 'id'>, then: Omit<Call, 'id'>[], answered: (call: Call) => { value: unknown } | null): void;
  /** Whether a call of one of `methods` is on its way: sent and not yet answered. */
  waitingFor(methods: ReadonlySet<string>): boolean;
}

/** A call on its way: what it was, and who waits for its answer. */
interface Waiting {
  call: Call;
  resolve: (value: unknown) => void;
  reject: (error: unknown) => void;
}

/**
 * `port`, the worker, linked to the page. `phase` hears each phase of an
 * open the worker tells (RS9), with the open's number; `loading`, the core's
 * download (#1110); `over`, that the link has ended, once.
 */
export function createLink(port: Port, phase: (code: string, open: number) => void = () => undefined, loading: (download: CoreDownload) => void = () => undefined, over: () => void = () => undefined): Link {
  const waiting = new Map<number, Waiting>();
  // The ids of the calls a restart makes of its own (the new worker's start and settings).
  const own = new Set<number>();
  let next = 1;
  // Set once the worker is gone: the calls after are refused at once, never left to wait.
  let ended: Error | null = null;
  let worker = port;
  // The calls held while a new worker starts, sent once it has; null when none is starting.
  let held: Call[] | null = null;
  const post = (call: Call) => {
    if (held) held.push(call);
    else worker.postMessage(call);
  };
  /** Stops listening to `gone` and ends it: nothing it says after is heard. */
  const stop = (gone: Port) => {
    gone.onmessage = null;
    gone.onerror = null;
    gone.onmessageerror = null;
    gone.terminate();
  };
  const end = (code: string) => {
    if (ended) return;
    ended = new Error(code);
    for (const { reject } of waiting.values()) reject(ended);
    waiting.clear();
    held = null;
    stop(worker);
    over();
  };
  const listen = (to: Port) => {
    to.onmessage = (event) => {
      const answer = event.data;
      if ('lost' in answer || 'poisoned' in answer) {
        end('poisoned' in answer ? POISONED : WORKER_DISPOSED);
        return;
      }
      if ('phase' in answer) {
        phase(answer.phase, answer.open);
        return;
      }
      if ('loading' in answer) {
        loading(answer.loading);
        return;
      }
      const caller = waiting.get(answer.id);
      if (!caller) return;
      waiting.delete(answer.id);
      if (!answer.ok) caller.reject(rethrown(answer.thrown));
      else if ('json' in answer) {
        try {
          caller.resolve(JSON.parse(answer.json));
        } catch (error) {
          caller.reject(error);
        }
      } else caller.resolve(answer.value);
    };
    // An error outside any call (the worker's script not loaded, an error
    // nothing caught), or an answer that cannot be read: which call it
    // belonged to is unknown, and the core may be in any state. The calls
    // waiting fail as a call to the core fails, and so does every one after,
    // as with a worker gone: no trap is known, so no crash is told (#1154).
    to.onerror = (event) => {
      event.preventDefault();
      end(WORKER_DISPOSED);
    };
    to.onmessageerror = () => end(WORKER_DISPOSED);
  };
  listen(port);
  /** Waits for the answer to `call`, sent now or once a new worker has started. */
  const send = (call: Call) =>
    new Promise((resolve, reject) => {
      waiting.set(call.id, { call, resolve, reject });
      try {
        post(call);
      } catch (error) {
        // Arguments that cannot be copied: this call fails, the others go on.
        waiting.delete(call.id);
        reject(error);
      }
    });
  return {
    call: (method, args) => {
      if (ended) return Promise.reject(ended);
      return send({ id: next++, method, args });
    },
    dispose: () => end(WORKER_DISPOSED),
    restart: (port, start, then, answered) => {
      if (ended) return;
      stop(worker);
      worker = port;
      listen(port);
      const again: Call[] = [];
      // In the order the page made them: a map keeps the order its ids were set in.
      for (const [id, { call, resolve, reject }] of waiting) {
        if (own.has(id)) {
          // A worker's own call, of one stopped as it started: not the page's.
          waiting.delete(id);
          own.delete(id);
          reject(new Error(WORKER_DISPOSED));
          continue;
        }
        const answer = answered(call);
        if (answer) {
          waiting.delete(id);
          resolve(answer.value);
        } else again.push(call);
      }
      // The new worker's own calls, which no one on the page waits for:
      // `start` sent at once, `then` held with the rest until it answers.
      const ours = (call: Omit<Call, 'id'>) => {
        const id = next++;
        own.add(id);
        const answer = send({ id, ...call });
        void answer.then(
          () => own.delete(id),
          () => own.delete(id),
        );
        return answer;
      };
      held = null;
      const starting = ours(start);
      held = [];
      for (const call of then) void ours(call).catch(() => undefined);
      held.push(...again);
      starting.then(
        () => {
          if (worker !== port || !held) return;
          const sending = held;
          held = null;
          for (const call of sending) {
            try {
              worker.postMessage(call);
            } catch (error) {
              // Arguments that cannot be copied: this call fails, the others go on.
              const caller = waiting.get(call.id);
              waiting.delete(call.id);
              caller?.reject(error);
            }
          }
        },
        () => {
          if (worker === port) end(WORKER_DISPOSED);
        },
      );
    },
    waitingFor: (methods) => [...waiting.values()].some(({ call }) => methods.has(call.method)),
  };
}
