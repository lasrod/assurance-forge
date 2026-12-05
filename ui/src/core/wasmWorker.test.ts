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
  },
}));

/** The worker's scope, in the test: the answers it posts. */
const posted: Answer[] = [];
const scope = globalThis as unknown as { self: { onmessage: ((event: MessageEvent<Call>) => void) | null; postMessage(message: Answer): void } };

beforeAll(async () => {
  scope.self = { onmessage: null, postMessage: (message) => void posted.push(message) };
  await import('./wasm.worker');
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

  it('refuses every call after one trapped, as poisoned: the core may be part way through a change', async () => {
    expect(await send(5, 'diagram')).toMatchObject({ ok: false, thrown: { name: 'RuntimeError', message: 'unreachable' } });
    expect(await send(6, 'history')).toMatchObject({ ok: false, thrown: { message: 'core-poisoned' } });
  });
});
