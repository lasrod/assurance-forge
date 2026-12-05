// The page's end of the link to the browser's core in its Web Worker (P5 of
// docs/roadmap/responsiveness.md). Each call is a message, and the worker
// starts each as it arrives, in the order the page made them, as the calls
// started when the core ran on the page: one queue, nothing reordered.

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
 * The core can no longer be trusted: a call trapped in the WebAssembly (a
 * panic), or the worker failed outside a call. Every call after is refused
 * with it, the code the desktop's commands answer after a panic (P4).
 */
export const POISONED = 'core-poisoned';
/** The core was disposed of: a call after is refused with it. */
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
  onmessage: ((event: MessageEvent<Answer | Lost | Poisoned>) => void) | null;
  onerror: ((event: ErrorEvent) => void) | null;
  onmessageerror: ((event: MessageEvent) => void) | null;
}

export interface Link {
  /** Calls `method` in the worker with `args`, copied there; its answer, or what it threw. */
  call(method: string, args: unknown[]): Promise<unknown>;
  /** Ends the worker: the calls on their way and every call after are refused. */
  dispose(): void;
}

export function createLink(port: Port): Link {
  const waiting = new Map<number, { resolve: (value: unknown) => void; reject: (error: unknown) => void }>();
  let next = 1;
  // Set once the worker is gone: the calls after are refused at once, never left to wait.
  let ended: Error | null = null;
  const end = (code: string) => {
    if (ended) return;
    ended = new Error(code);
    for (const { reject } of waiting.values()) reject(ended);
    waiting.clear();
    port.onmessage = null;
    port.onerror = null;
    port.onmessageerror = null;
    port.terminate();
  };
  port.onmessage = (event) => {
    const answer = event.data;
    if ('lost' in answer || 'poisoned' in answer) {
      end(POISONED);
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
  // waiting fail as a call to the core fails, and so does every one after.
  port.onerror = (event) => {
    event.preventDefault();
    end(POISONED);
  };
  port.onmessageerror = () => end(POISONED);
  return {
    call: (method, args) => {
      if (ended) return Promise.reject(ended);
      const id = next++;
      return new Promise((resolve, reject) => {
        waiting.set(id, { resolve, reject });
        try {
          port.postMessage({ id, method, args });
        } catch (error) {
          // Arguments that cannot be copied: this call fails, the others go on.
          waiting.delete(id);
          reject(error);
        }
      });
    },
    dispose: () => end(WORKER_DISPOSED),
  };
}
