// @vitest-environment happy-dom
import { describe, expect, it } from 'vitest';
import { FACES_WANTED } from './facesOnDemand';
import { StartError, type FontBytes } from './start';
import { createWasmCore } from './wasmCore';
import { crossing, type Call, type FromWorker, type Port } from './workerLink';

/** A worker whose diagram wants the Japanese faces and which refuses the ones it is handed, as af-wasm refuses a face it cannot read. */
function refusing() {
  const port: Port = {
    postMessage: (message) => {
      const call = structuredClone(message) as Call;
      let reply: FromWorker;
      if (call.method === 'diagram') reply = { id: call.id, ok: false, thrown: crossing(new Error(FACES_WANTED)) };
      else if (call.method === 'addJapanese') reply = { id: call.id, ok: false, thrown: crossing(new Error('font-unreadable:JapaneseRegular')) };
      else reply = { id: call.id, ok: true, value: undefined };
      queueMicrotask(() => port.onmessage?.({ data: reply } as MessageEvent<FromWorker>));
    },
    terminate: () => undefined,
    onmessage: null,
    onerror: null,
    onmessageerror: null,
  };
  return port;
}

const latin: FontBytes = {
  sansRegular: new Uint8Array([1]),
  sansSemiBold: new Uint8Array([2]),
  japaneseRegular: new Uint8Array(),
  japaneseSemiBold: new Uint8Array(),
  monoRegular: new Uint8Array([5]),
};

describe('the Japanese faces fetched for the browser’s core (#1124)', () => {
  it('names a face the core cannot read as the start names one, so the page says the fonts failed', async () => {
    const japanese = async () => ({ regular: new Uint8Array([3]), semiBold: new Uint8Array([4]) });
    const core = await createWasmCore(latin, 'en', refusing(), undefined, japanese);
    const failed = await core.diagram().catch((error: unknown) => error);
    expect(failed).toBeInstanceOf(StartError);
    expect(failed).toMatchObject({ code: 'font-unreadable', detail: 'JapaneseRegular' });
  });
});
