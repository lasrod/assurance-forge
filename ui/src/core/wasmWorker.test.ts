import { beforeAll, describe, expect, it, vi } from 'vitest';
import type { Answer, Call } from './workerLink';

// af-wasm stood in: its diagram traps, as a Rust panic does in WebAssembly.
vi.mock('../wasm/af_wasm', () => ({
  default: async () => undefined,
  WasmCore: class {
    diagram(): string {
      throw new WebAssembly.RuntimeError('unreachable');
    }
    history(): string {
      return JSON.stringify({ revision: 1, canUndo: false, canRedo: false, modified: false });
    }
    write(): string {
      return JSON.stringify({ result: 'written', revision: 1, xmi: '<xmi/>' });
    }
    markSaved(revision: number): boolean {
      saves.push(revision);
      return revision === 1;
    }
  },
}));

/** The revisions the core was told were saved. */
const saves: number[] = [];

/** The worker's scope, in the test: the answers it posts. */
const posted: Answer[] = [];
const scope = globalThis as unknown as {
  self: { onmessage: ((event: MessageEvent<Call>) => void) | null; onmessageerror: (() => void) | null; postMessage(message: Answer): void };
};
let trapped: (error: unknown) => boolean;

beforeAll(async () => {
  scope.self = { onmessage: null, onmessageerror: null, postMessage: (message) => void posted.push(message) };
  ({ trapped } = await import('./wasm.worker'));
});

/** Sends `method` to the worker and waits for its answer. */
async function send(id: number, method: string, args: unknown[] = []): Promise<Answer> {
  scope.self.onmessage?.({ data: { id, method, args } } as MessageEvent<Call>);
  await vi.waitFor(() => expect(posted.some((answer) => answer.id === id)).toBe(true));
  return posted.find((answer) => answer.id === id)!;
}

describe('the core in its worker', () => {
  it('answers no call before it is started, and none it does not have', async () => {
    expect(await send(1, 'history')).toMatchObject({ ok: false, thrown: { message: 'core-not-started' } });
    const fonts = { sansRegular: new Uint8Array(), sansSemiBold: new Uint8Array(), japaneseRegular: new Uint8Array(), japaneseSemiBold: new Uint8Array(), monoRegular: new Uint8Array() };
    expect(await send(2, 'start', [fonts, 'en', 0])).toMatchObject({ ok: true });
    expect(await send(3, 'toString')).toMatchObject({ ok: false, thrown: { message: 'core-unknown-call:toString' } });
    // The core's JSON passed on as text, for the page to parse.
    expect(await send(4, 'history')).toMatchObject({ ok: true, json: expect.stringContaining('"revision":1') });
  });

  it('writes a save without marking it saved, and marks it only when told the download went', async () => {
    expect(await send(10, 'write', ['case.sacm', 1])).toMatchObject({ ok: true, value: { result: 'written', revision: 1, name: 'case.sacm', text: '<xmi/>' } });
    expect(saves).toEqual([]);
    // Asked of another revision than written: not saved.
    expect(await send(11, 'write', ['case.sacm', 2])).toMatchObject({ ok: true, value: { result: 'refused', code: 'AF-SAVE-006' } });
    expect(await send(12, 'saved', ['case.sacm', 1])).toMatchObject({ ok: true, value: { result: 'saved', revision: 1, name: 'case.sacm' } });
    expect(saves).toEqual([1]);
  });

  it('takes a trap or an overflowed stack as poisoning, and af-wasm’s own refusals not', () => {
    expect(trapped(new WebAssembly.RuntimeError('unreachable'))).toBe(true);
    expect(trapped(new RangeError('Maximum call stack size exceeded'))).toBe(true);
    const internal = new Error('too much recursion');
    internal.name = 'InternalError';
    expect(trapped(internal)).toBe(true);
    expect(trapped(new Error('core-serialize'))).toBe(false);
  });

  it('refuses every call after one trapped, as poisoned: the core may be part way through a change', async () => {
    expect(await send(5, 'diagram')).toMatchObject({ ok: false, thrown: { name: 'RuntimeError', message: 'unreachable' } });
    expect(await send(6, 'history')).toMatchObject({ ok: false, thrown: { message: 'core-poisoned' } });
  });

  it('says a call it could not read is lost, so the page fails the calls waiting', () => {
    scope.self.onmessageerror?.();
    expect(posted.at(-1)).toEqual({ lost: true });
  });
});
