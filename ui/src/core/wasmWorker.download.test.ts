// The worker's download of the core, refused by the server (#1110): told to
// the page as a failed download, not only as a start that failed, so the
// splash says the core could not be downloaded. In a file of its own: the
// worker downloads once, and wasmWorker.test.ts's download succeeds.

import { beforeAll, describe, expect, it, vi } from 'vitest';
import type { Answer, Call, Loading } from './workerLink';

vi.mock('../wasm/af_wasm', () => ({ default: async () => undefined, WasmCore: class {} }));

const posted: unknown[] = [];
const scope = globalThis as unknown as {
  self: { location: { origin: string }; onmessage: ((event: MessageEvent<unknown>) => void) | null; onmessageerror: (() => void) | null; postMessage(message: unknown): void };
};

beforeAll(async () => {
  vi.stubGlobal('fetch', async () => new Response('gone', { status: 404 }));
  scope.self = { location: { origin: 'http://localhost:4174' }, onmessage: null, onmessageerror: null, postMessage: (message) => void posted.push(message) };
  await import('./wasm.worker');
});

describe('the core’s download, refused', () => {
  it('is told as a failed download, and fails the call', async () => {
    scope.self.onmessage?.({ origin: '', data: { id: 1, method: 'load', args: [] } } as unknown as MessageEvent<Call>);
    await vi.waitFor(() => expect(posted.some((message) => (message as Answer).id === 1)).toBe(true));
    expect(posted.find((message) => (message as Answer).id === 1)).toMatchObject({ ok: false, thrown: { message: 'core-download:404' } });
    expect(posted.filter((message) => 'loading' in (message as object)).map((message) => (message as Loading).loading)).toEqual([{ loaded: 0, total: null, done: false, failed: true }]);
  });
});
