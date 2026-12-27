// Serves a compiled core to the page from a Web Worker (P5 of
// docs/roadmap/responsiveness.md, decision RS3 (b)), off the page's main
// thread, so a long call cannot keep the page from drawing or taking input:
// its download, its calls, and the recovery copy. Which core is the
// worker's to say (wasm.worker.ts; IV8 of docs/roadmap/interface-views.md).
// The page talks to it through wasmCore.ts, which serves `Core`.
//
// Each call starts as its message arrives, in the order the page sent them;
// the core's own work in a call runs to its end before the next call starts,
// as it did on the page.

import type { WasmCore } from '../wasm/af_wasm';
import type { Packer } from '../wasm-export/af_export_wasm';
import { createWasmCalls, type Exported, type Pack, type WasmCalls } from './wasmCalls';
import { JsonText, POISONED, crossing, type Answer, type Call, type CoreDownload, type Loading, type Lost, type Phase, type Poisoned } from './workerLink';
import type { FontBytes } from './start';
import { contentTotal } from './startProgress';
import { answerCause, errorOf, fileOf, startCause, type StartCause } from './startCause';

/** Whether `error` means the WebAssembly stopped part way: a trap, or its stack run out (RangeError in V8, InternalError in Firefox). */
export function trapped(error: unknown): boolean {
  return error instanceof WebAssembly.RuntimeError || error instanceof RangeError || (error instanceof Error && error.name === 'InternalError');
}

/** What a worker serves: a core compiled to WebAssembly, by its glue. */
export interface CompiledCore {
  /** Its WebAssembly. The worker writes the file's name out, as the bundler must see it. */
  url: URL;
  /** Compiles it from the response as it streams in. */
  init: (from: { module_or_path: Response }) => Promise<unknown>;
  /** The core: af-wasm's, or one with the same calls. */
  Core: new (...faces: ConstructorParameters<typeof WasmCore>) => WasmCore;
  /** The export module, whose own WebAssembly is fetched at the first export (DX3). */
  packer: typeof import('../wasm-export/af_export_wasm');
}

/** The Japanese regular face's place in `FaceName::ALL`. */
const JAPANESE_REGULAR = 2;
/** AF-EXPORT-007: the export module could not be loaded. */
const EXPORT_MODULE_NOT_LOADED = 'AF-EXPORT-007';
/** AF-EXPORT-008: the export module stopped part way, and is not used again. */
const EXPORT_MODULE_STOPPED = 'AF-EXPORT-008';

/**
 * The export's packing (DX3): the export module, crates/af-export-wasm, holds
 * the faces' subsetting, WOFF2's Brotli and the .zip, which nothing else
 * needs. Its WebAssembly is fetched the first time someone exports, never
 * before, so the application starts without it, and is kept for the exports
 * after. A fetch that failed is tried again on the next export: its glue is
 * part of the worker, since a browser keeps a dynamic import that failed as
 * failed (Chromium does), and only the WebAssembly is fetched late. A module
 * that trapped (a panic, its memory run out) may have stopped part way, so it is not called
 * again, as the core is not: an export then asks for the page to be reloaded.
 */
export function packing(core: WasmCore, load: () => Promise<typeof import('../wasm-export/af_export_wasm')>): Pack {
  let packer: Promise<Packer> | null = null;
  let japanese = false;
  let stopped = false;
  return async (unpacked): Promise<Exported> => {
    if (stopped) return { result: 'refused', code: EXPORT_MODULE_STOPPED };
    // The faces af-wasm was handed, copied in once, and again once the
    // Japanese ones have come (#1124): before, no export drew with them.
    // The one made before is freed, and its copies of the faces with it.
    if (packer && !japanese && core.hasFace(JAPANESE_REGULAR)) {
      packer.then(
        (old) => old.free(),
        () => undefined,
      );
      packer = null;
    }
    if (!packer) {
      // Said as the packer is asked for, not once it is made: another
      // export meanwhile waits for this one rather than making its own.
      japanese = core.hasFace(JAPANESE_REGULAR);
    }
    packer ??= load().then(async (module) => {
      await module.default();
      const [a, b, c, d, e] = [0, 1, 2, 3, 4].map((face) => core.fontBytes(face));
      return new module.Packer(a, b, c, d, e);
    });
    let loaded: Packer;
    try {
      loaded = await packer;
    } catch {
      packer = null;
      return { result: 'refused', code: EXPORT_MODULE_NOT_LOADED };
    }
    let file: ReturnType<Packer['pack']>;
    try {
      file = loaded.pack(unpacked);
    } catch (error) {
      if (!trapped(error)) throw error;
      stopped = true;
      return { result: 'refused', code: EXPORT_MODULE_STOPPED };
    }
    try {
      return file.refused !== undefined && file.refused !== null
        ? { result: 'refused', code: file.refused }
        : { result: 'exported', name: file.name, bytes: file.bytes };
    } finally {
      file.free();
    }
  };
}

/** How often the download is told at most: its pieces arrive many times a second. */
const TELL_EVERY_MS = 100;
/** Whether `data` is a call as the page sends one: an id, a name and its arguments. */
export function isCall(data: unknown): data is Call {
  if (typeof data !== 'object' || data === null) return false;
  const { id, method, args } = data as Partial<Call>;
  return Number.isSafeInteger(id) && typeof method === 'string' && Array.isArray(args);
}

/** Serves `compiled` to the page that made this worker: called once, as the worker starts. */
export function serveCore(compiled: CompiledCore): void {
  let calls: WasmCalls | null = null;
  // Set once a call trapped in the WebAssembly (a Rust panic, memory run out,
  // its stack overflowed): the core may be part way through a change, so it
  // is not called again, not even by a call that started before and waits on
  // IndexedDB.
  let poisoned = false;
  let loading: Promise<void> | null = null;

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

  /**
   * Downloads and compiles the core's WebAssembly, once (#1110). The page asks
   * as soon as it has made the worker, so the core downloads while the fonts
   * do; `start` waits for it.
   */
  function load(): Promise<void> {
    loading ??= download();
    return loading;
  }

  /**
   * The download, its bytes told to the page as they arrive, its size where
   * the response gives it exactly: counted on a copy of the body, while the
   * core compiles from the response itself as it streams in.
   */
  async function download(): Promise<void> {
    const tell = (download: CoreDownload) => self.postMessage({ loading: download } satisfies Loading);
    let loaded = 0;
    let total: number | null = null;
    const count = async (body: ReadableStream<Uint8Array>) => {
      const reader = body.getReader();
      let told = Number.NEGATIVE_INFINITY;
      for (;;) {
        const { done, value } = await reader.read();
        if (done) break;
        loaded += value.byteLength;
        if (performance.now() - told >= TELL_EVERY_MS) {
          told = performance.now();
          tell({ loaded, total, done: false, failed: false });
        }
      }
      tell({ loaded, total, done: true, failed: false });
    };
    // Told with what was seen, before the call that waits for it fails (#1382).
    const failed = (cause: StartCause, error: unknown = new Error(cause.code)): never => {
      tell({ loaded, total, done: false, failed: true, cause });
      throw error;
    };
    const file = fileOf(compiled.url);
    // WebAssembly turned off, by a setting or a policy: nothing to download it for.
    if (typeof WebAssembly === 'undefined') failed(startCause('AF-START-006', { file }));
    const response = await fetch(compiled.url).catch((error: unknown) => failed(startCause('AF-START-002', { file, error: errorOf(error) }), error));
    // Refused by the server (a 404 after a deploy), or something else in its place, is no core.
    const wrong = answerCause(compiled.url, response);
    if (wrong) failed(wrong);
    total = contentTotal(response);
    const copy = response.clone().body;
    const counted = copy ? count(copy) : Promise.resolve();
    const interrupted = counted.catch((error: unknown) => failed(startCause('AF-START-003', { status: response.status, file, error: errorOf(error) }), error));
    const ready = compiled.init({ module_or_path: response }).catch(async (error: unknown) => {
      // A download that stops fails the compiling too: what the bytes are is
      // said only of bytes that all came, or that the browser itself refused.
      if (!(error instanceof WebAssembly.CompileError || error instanceof WebAssembly.LinkError)) await counted;
      failed(startCause('AF-START-006', { status: response.status, file, error: errorOf(error) }), error);
    });
    await Promise.all([interrupted, ready]);
  }

  /** Starts the core with the page's fonts, in `language`; `slowTexts`, `slowChecks` and `slowOpen` as the browser tests' build sets them; `tab`, whose lock the page holds (tabLock.ts). */
  async function start(fonts: FontBytes, language: string, slowTexts: number, slowChecks: number, slowOpen = 0, tab = ''): Promise<void> {
    if (calls) throw new Error('core-started');
    await load();
    // af-wasm refuses a face as `font-unreadable:<FaceName>`: the page words it.
    // The Japanese faces are empty until the page fetches them (#1124).
    const core = new compiled.Core(fonts.sansRegular, fonts.sansSemiBold, fonts.japaneseRegular, fonts.japaneseSemiBold, fonts.monoRegular, language, fonts.japaneseCoverage ?? new Uint32Array());
    // An open's phases are told to the page as each starts, while the open runs (RS9).
    const tell = (phase: string, open: number) => self.postMessage({ phase, open } satisfies Phase);
    const held = guarded(core);
    calls = createWasmCalls(held, packing(held, async () => compiled.packer), slowTexts, slowChecks, slowOpen, tell, tab);
  }

  async function run({ method, args }: Call): Promise<unknown> {
    if (method === 'load') return load();
    if (method === 'start') return start(...(args as [FontBytes, string, number, number, number, string]));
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
}
