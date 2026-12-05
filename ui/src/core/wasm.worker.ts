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
import { JsonText, POISONED, crossing, type Answer, type Call } from './workerLink';
import type { FontBytes } from './start';

let calls: WasmCalls | null = null;
// Set once a call trapped in the WebAssembly (a Rust panic, memory run out):
// the core may be part way through a change, so no call reaches it again.
let poisoned = false;

/** Starts the core with the page's fonts, in `language`; `slowTexts` as the browser tests' build sets it. */
async function start(fonts: FontBytes, language: string, slowTexts: number): Promise<void> {
  if (calls) throw new Error('core-started');
  await init();
  // af-wasm refuses a face as `font-unreadable:<FaceName>`: the page words it.
  const core = new WasmCore(fonts.sansRegular, fonts.sansSemiBold, fonts.japaneseRegular, fonts.japaneseSemiBold, fonts.monoRegular, language);
  calls = createWasmCalls(core, slowTexts);
}

async function run({ method, args }: Call): Promise<unknown> {
  if (method === 'start') return start(...(args as [FontBytes, string, number]));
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

self.onmessage = (event: MessageEvent<Call>) => {
  const call = event.data;
  run(call).then(
    (value) => answer(value instanceof JsonText ? { id: call.id, ok: true, json: value.text } : { id: call.id, ok: true, value }),
    (error: unknown) => {
      if (error instanceof WebAssembly.RuntimeError) poisoned = true;
      answer({ id: call.id, ok: false, thrown: crossing(error) });
    },
  );
};
