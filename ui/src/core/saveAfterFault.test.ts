// @vitest-environment happy-dom
import { afterEach, describe, expect, it, vi } from 'vitest';
import { serveCore, type CompiledCore } from './serveCore';
import type { FontBytes } from './start';
import { createWasmCore } from './wasmCore';
import type { FromWorker, Port } from './workerLink';

// Save in the browser from the page to the worker, both as they ship and
// joined in one process: what is stood in for is af-wasm, and the browser's
// downloads. The stand-in goes on writing after the fault, so that a Save
// refused is refused by the worker or the page, never for want of a file.
const core = vi.hoisted(() => ({ writes: 0, reports: 0, faulty: false }));

class StandIn {
  history(): string {
    return JSON.stringify({ revision: 1, canUndo: false, canRedo: false, modified: true, reviewModified: true });
  }
  diagram(): string {
    // As a Rust panic stops a call in WebAssembly.
    if (core.faulty) throw new WebAssembly.RuntimeError('unreachable');
    return '{}';
  }
  write(): string {
    core.writes += 1;
    return JSON.stringify({ result: 'written', revision: 1, xmi: '<xmi/>' });
  }
  markSaved(): boolean {
    return true;
  }
  recoveryCopy(): string {
    return JSON.stringify({ result: 'remove', revision: 1 });
  }
  reviewRevision(): number {
    return 1;
  }
  writeReview(): string {
    core.reports += 1;
    return JSON.stringify({ result: 'written', reviewRevision: 1, json: '{}' });
  }
  markReviewSaved(): boolean {
    return true;
  }
}

/** The page's end of the worker: `serveCore` running on a scope of its own. */
function worker(): Port {
  const scope = { location: { origin: 'http://localhost' }, onmessage: null as ((event: MessageEvent<unknown>) => void) | null, onmessageerror: null, postMessage: (told: FromWorker) => queueMicrotask(() => port.onmessage?.({ data: told } as MessageEvent<FromWorker>)) };
  const port: Port = {
    postMessage: (message) => queueMicrotask(() => scope.onmessage?.({ origin: '', data: message } as MessageEvent<unknown>)),
    terminate: () => undefined,
    onmessage: null,
    onerror: null,
    onmessageerror: null,
  };
  vi.stubGlobal('self', scope);
  vi.stubGlobal('fetch', async () => new Response(new Uint8Array(10), { headers: { 'content-type': 'application/wasm' } }));
  serveCore({ url: new URL('http://localhost/stand_in_bg.wasm'), init: async () => undefined, Core: StandIn as unknown as CompiledCore['Core'], packer: {} as CompiledCore['packer'] });
  return port;
}

const fonts: FontBytes = { sansRegular: new Uint8Array([1]), sansSemiBold: new Uint8Array([2]), japaneseRegular: new Uint8Array([3]), japaneseSemiBold: new Uint8Array([4]), monoRegular: new Uint8Array([5]) };

afterEach(() => {
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

describe('the user’s own Save after a fault in the core (#1144)', () => {
  it('is refused, and hands the browser nothing to download, though the core would still write', async () => {
    const names: string[] = [];
    vi.spyOn(URL, 'createObjectURL').mockReturnValue('blob:test');
    vi.spyOn(URL, 'revokeObjectURL').mockReturnValue(undefined);
    vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(function (this: HTMLAnchorElement) {
      names.push(this.download);
    });
    const page = await createWasmCore(fonts, 'en', worker());
    // Before the fault, Save downloads the case, and Save Review its review.
    expect(await page.save('case.sacm', 1, null)).toMatchObject({ result: 'saved' });
    expect(await page.saveReview('case.sacm', 1, 1, 1)).toMatchObject({ result: 'saved' });
    expect(names).toEqual(['case.sacm', 'case.review.json']);
    const before = { ...core };

    core.faulty = true;
    await expect(page.diagram()).rejects.toThrow();
    await expect(page.save('case.sacm', 1, 1)).rejects.toThrow('core-poisoned');
    await expect(page.saveReview('case.sacm', 1, 1, 1)).rejects.toThrow('core-poisoned');
    expect(names).toHaveLength(2);
    expect({ ...core }).toEqual({ ...before, faulty: true });
  });
});
