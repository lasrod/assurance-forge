// The worker's download of the core, failed (#1382): each way it fails is
// told to the page with what was seen, before the call that waits for it
// fails. The worker downloads once, so each case loads it anew.

import { afterEach, describe, expect, it, vi } from 'vitest';
import type { Answer, Call, Loading } from './workerLink';

const compiled = vi.hoisted(() => ({ by: (() => Promise.resolve()) as (response: Response) => Promise<void> }));
vi.mock('../wasm/af_wasm', () => ({ default: ({ module_or_path }: { module_or_path: Response }) => compiled.by(module_or_path), WasmCore: class {} }));

const scope = globalThis as unknown as {
  self: { location: { origin: string }; onmessage: ((event: MessageEvent<unknown>) => void) | null; onmessageerror: (() => void) | null; postMessage(message: unknown): void };
};

/** What the page is told of a download answered by `answer`, compiled by `compile`. */
async function told(answer: () => Promise<Response>, compile: (response: Response) => Promise<void> = async (response) => void (await response.arrayBuffer())) {
  vi.resetModules();
  vi.stubGlobal('fetch', answer);
  compiled.by = compile;
  const posted: unknown[] = [];
  scope.self = { location: { origin: 'http://localhost:4174' }, onmessage: null, onmessageerror: null, postMessage: (message) => void posted.push(message) };
  await import('./wasm.worker');
  scope.self.onmessage?.({ origin: '', data: { id: 1, method: 'load', args: [] } } as unknown as MessageEvent<Call>);
  await vi.waitFor(() => expect(posted.some((message) => (message as Answer).id === 1)).toBe(true));
  expect(posted.find((message) => (message as Answer).id === 1)).toMatchObject({ ok: false });
  const failures = posted.filter((message) => 'loading' in (message as object)).map((message) => (message as Loading).loading).filter((each) => each.failed);
  return failures.map(({ cause }) => cause);
}

/** A body of one piece, then its end, an error or nothing more. */
const body = (then: 'end' | 'break') =>
  new ReadableStream<Uint8Array>({
    pull(controller) {
      if (controller.desiredSize === 1) controller.enqueue(new Uint8Array(4));
      if (then === 'end') controller.close();
      else controller.error(new TypeError('network error'));
    },
  });

const file = 'af_wasm_bg.wasm';
const wasm = { 'content-type': 'application/wasm' };

describe('the core’s download, failed', () => {
  afterEach(() => vi.unstubAllGlobals());

  it.each([401, 403, 404, 410, 429, 500, 503])('refused with %i, keeps the status', async (status) => {
    expect(await told(async () => new Response('gone', { status }))).toEqual([{ code: 'AF-START-001', status, file, error: null }]);
  });

  it('with no answer, says so and no more', async () => {
    expect(await told(() => Promise.reject(new TypeError('Failed to fetch https://secret.example')))).toEqual([{ code: 'AF-START-002', status: null, file, error: 'TypeError' }]);
  });

  it('stopped part way, is a download interrupted, not a core the browser cannot run', async () => {
    expect((await told(async () => new Response(body('break'), { headers: wasm })))[0]).toEqual({ code: 'AF-START-003', status: 200, file, error: 'TypeError' });
  });

  it('answered with a web page, says that', async () => {
    expect(await told(async () => new Response('<h1>Blocked</h1>', { headers: { 'content-type': 'text/html; charset=utf-8' } }))).toEqual([{ code: 'AF-START-004', status: 200, file, error: null }]);
  });

  it('where WebAssembly is turned off, says the browser cannot run it, and downloads nothing', async () => {
    vi.stubGlobal('WebAssembly', undefined);
    const fetched = vi.fn(async () => new Response(body('end'), { headers: wasm }));
    expect(await told(fetched)).toEqual([{ code: 'AF-START-006', status: null, file, error: null }]);
    expect(fetched).not.toHaveBeenCalled();
  });

  it('that the browser cannot compile, says that', async () => {
    const compile = async () => {
      throw new WebAssembly.CompileError('expected magic word');
    };
    expect(await told(async () => new Response(body('end'), { headers: wasm }), compile)).toEqual([{ code: 'AF-START-006', status: 200, file, error: 'CompileError' }]);
  });
});
