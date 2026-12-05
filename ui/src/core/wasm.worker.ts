// The browser's core in its own Web Worker (P5 of docs/roadmap/responsiveness.md,
// decision RS3 (b)): af-wasm and the recovery copy, off the page's main
// thread, so a long call cannot keep the page from drawing or taking input.
// The page talks to it through wasmCore.ts, which serves `Core`.
//
// Each call starts as its message arrives, in the order the page sent them;
// the core's own work in a call runs to its end before the next call starts,
// as it did on the page.

import init, { WasmCore } from '../wasm/af_wasm';
import { createWasmCalls, type WasmCalls } from './wasmCalls';
import { JsonText, POISONED, crossing, type Answer, type Call, type Lost, type Phase, type Poisoned } from './workerLink';
import type { FontBytes } from './start';

let calls: WasmCalls | null = null;
// Set once a call trapped in the WebAssembly (a Rust panic, memory run out,
// its stack overflowed): the core may be part way through a change, so it
// is not called again, not even by a call that started before and waits on
// IndexedDB.
let poisoned = false;

/** Whether `error` means the WebAssembly stopped part way: a trap, or its stack run out (RangeError in V8, InternalError in Firefox). */
export function trapped(error: unknown): boolean {
  return error instanceof WebAssembly.RuntimeError || error instanceof RangeError || (error instanceof Error && error.name === 'InternalError');
}

/**
 * Poisons the core, and tells the page at once: it refuses every call on
 * its way, those waiting here on IndexedDB too, rather than wait for them.
 */
function poison() {
  if (poisoned) return;
  poisoned = true;
  self.postMessage({ poisoned: true } satisfies Poisoned);
}

/** `core`, every method of which refuses once it is poisoned, and poisons it when it traps. */
function guarded(core: WasmCore): WasmCore {
  return new Proxy(core, {
    get(target, key) {
      const value: unknown = Reflect.get(target, key, target);
      if (typeof value !== 'function') return value;
      return (...args: unknown[]) => {
        if (poisoned) throw new Error(POISONED);
        try {
          return (value as (...args: unknown[]) => unknown).apply(target, args);
        } catch (error) {
          if (trapped(error)) poison();
          throw error;
        }
      };
    },
  });
}

/** Starts the core with the page's fonts, in `language`; `slowTexts`, `slowChecks` and `slowOpen` as the browser tests' build sets them. */
async function start(fonts: FontBytes, language: string, slowTexts: number, slowChecks: number, slowOpen = 0): Promise<void> {
  if (calls) throw new Error('core-started');
  await init();
  // af-wasm refuses a face as `font-unreadable:<FaceName>`: the page words it.
  const core = new WasmCore(fonts.sansRegular, fonts.sansSemiBold, fonts.japaneseRegular, fonts.japaneseSemiBold, fonts.monoRegular, language);
  // An open's phases are told to the page as each starts, while the open runs (RS9).
  const tell = (phase: string, open: number) => self.postMessage({ phase, open } satisfies Phase);
  calls = createWasmCalls(guarded(core), slowTexts, slowChecks, slowOpen, tell);
}

async function run({ method, args }: Call): Promise<unknown> {
  if (method === 'start') return start(...(args as [FontBytes, string, number, number, number]));
  if (!calls) throw new Error('core-not-started');
  if (poisoned) throw new Error(POISONED);
  // Only the calls' own names: nothing the page sends reaches anything else.
  if (!Object.hasOwn(calls, method)) throw new Error(`core-unknown-call:${method}`);
  const work = calls[method as keyof WasmCalls] as (...args: unknown[]) => Promise<unknown>;
  return work(...args);
}

function answer(message: Answer) {
  try {
    self.postMessage(message);
  } catch (error) {
    // An answer that cannot be copied fails its call, not the link.
    self.postMessage({ id: message.id, ok: false, thrown: crossing(error) } satisfies Answer);
  }
}

/** Whether `data` is a call as the page sends one: an id, a name and its arguments. */
export function isCall(data: unknown): data is Call {
  if (typeof data !== 'object' || data === null) return false;
  const { id, method, args } = data as Partial<Call>;
  return Number.isSafeInteger(id) && typeof method === 'string' && Array.isArray(args);
}

self.onmessage = (event: MessageEvent<unknown>) => {
  // A dedicated worker hears only the page that made it, whose messages
  // come with no origin, or its own. Anything else, or anything that is not
  // a call, is not answered and reaches nothing.
  if (event.origin !== '' && event.origin !== self.location.origin) return;
  const call = event.data;
  if (!isCall(call)) return;
  run(call).then(
    (value) => answer(value instanceof JsonText ? { id: call.id, ok: true, json: value.text } : { id: call.id, ok: true, value }),
    (error: unknown) => answer({ id: call.id, ok: false, thrown: crossing(error) }),
  );
};

// A call that cannot be read here is lost, and which one is unknown: the
// page fails every call waiting rather than leave one to wait for ever.
self.onmessageerror = () => self.postMessage({ lost: true } satisfies Lost);
