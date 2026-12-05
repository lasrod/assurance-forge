import { describe, expect, it } from 'vitest';
import { createWasmCore } from './wasmCore';
import { StartError, type FontBytes } from './start';
import { WORKER_DISPOSED, POISONED, createLink, crossing, type Answer, type Call, type Lost, type Poisoned, type Port } from './workerLink';

/** A worker in the test: it keeps the calls sent, answers when told, and can fail as a worker fails. */
function fakePort() {
  const sent: Call[] = [];
  let terminated = false;
  const port: Port = {
    postMessage: (message) => void sent.push(structuredClone(message)),
    terminate: () => void (terminated = true),
    onmessage: null,
    onerror: null,
    onmessageerror: null,
  };
  const answer = (message: Answer) => port.onmessage?.({ data: message } as MessageEvent<Answer>);
  let prevented = false;
  const fail = () => port.onerror?.({ preventDefault: () => void (prevented = true) } as ErrorEvent);
  return { port, sent, answer, fail, terminated: () => terminated, prevented: () => prevented };
}

const settled = <T>(promise: Promise<T>) => promise.then((value) => ({ value }), (error: unknown) => ({ error }));

describe('the link to the worker', () => {
  it('sends the calls in the order they are made, and gives each its own answer, in any order they come', async () => {
    const worker = fakePort();
    const link = createLink(worker.port);
    const first = link.call('diagram', []);
    const second = link.call('add', ['G1', 'Goal', 3]);
    expect(worker.sent.map((call) => [call.method, call.args])).toEqual([
      ['diagram', []],
      ['add', ['G1', 'Goal', 3]],
    ]);
    worker.answer({ id: worker.sent[1].id, ok: true, value: { result: 'added' } });
    worker.answer({ id: worker.sent[0].id, ok: true, value: null });
    expect(await first).toBeNull();
    expect(await second).toEqual({ result: 'added' });
  });

  it('parses an answer passed on as the core’s JSON text, and fails the call whose text is not JSON', async () => {
    const worker = fakePort();
    const link = createLink(worker.port);
    const diagram = link.call('diagram', []);
    const broken = link.call('problems', []);
    worker.answer({ id: worker.sent[0].id, ok: true, json: '{"revision":3,"nodes":[]}' });
    worker.answer({ id: worker.sent[1].id, ok: true, json: '{"revision":' });
    expect(await diagram).toEqual({ revision: 3, nodes: [] });
    expect(((await settled(broken)) as { error: Error }).error).toBeInstanceOf(SyntaxError);
  });

  it('throws on the page what the call threw in the worker, an error by its name and message', async () => {
    const worker = fakePort();
    const link = createLink(worker.port);
    const failed = link.call('diagram', []);
    worker.answer({ id: worker.sent[0].id, ok: false, thrown: crossing(new Error('core-serialize')) });
    const { error } = (await settled(failed)) as { error: Error };
    expect(error).toBeInstanceOf(Error);
    expect(String(error)).toBe('Error: core-serialize');
    // Anything else thrown is thrown as it was.
    const text = link.call('open', [new Uint8Array([1])]);
    worker.answer({ id: worker.sent[1].id, ok: false, thrown: crossing('not an error') });
    expect(await settled(text)).toEqual({ error: 'not an error' });
  });

  it('fails every call waiting, and every call after, when the worker fails outside a call: none is left to hang', async () => {
    const worker = fakePort();
    const link = createLink(worker.port);
    const waiting = [link.call('diagram', []), link.call('problems', [])];
    worker.fail();
    for (const call of waiting) expect(String(((await settled(call)) as { error: unknown }).error)).toBe(`Error: ${POISONED}`);
    expect(worker.prevented()).toBe(true);
    expect(worker.terminated()).toBe(true);
    const after = link.call('history', []);
    expect(String(((await settled(after)) as { error: unknown }).error)).toBe(`Error: ${POISONED}`);
    // Nothing is sent to a worker that is gone.
    expect(worker.sent).toHaveLength(2);
  });

  it('fails the calls waiting when an answer cannot be read', async () => {
    const worker = fakePort();
    const link = createLink(worker.port);
    const waiting = link.call('diagram', []);
    worker.port.onmessageerror?.({} as MessageEvent);
    expect(String(((await settled(waiting)) as { error: unknown }).error)).toBe(`Error: ${POISONED}`);
  });

  it('fails every call waiting when the worker says it could not read one', async () => {
    const worker = fakePort();
    const link = createLink(worker.port);
    const waiting = link.call('diagram', []);
    worker.port.onmessage?.({ data: { lost: true } } as MessageEvent<Lost>);
    expect(String(((await settled(waiting)) as { error: unknown }).error)).toBe(`Error: ${POISONED}`);
    expect(worker.terminated()).toBe(true);
  });

  it('fails every call on its way at once when the core is poisoned, and takes no late answer', async () => {
    const worker = fakePort();
    const link = createLink(worker.port);
    // As a recovery copy's write, waiting on IndexedDB in the worker.
    const waiting = [link.call('recoveryKeep', ['case.sacm', 3]), link.call('history', [])];
    worker.port.onmessage?.({ data: { poisoned: true } } as MessageEvent<Poisoned>);
    for (const call of waiting) expect(String(((await settled(call)) as { error: unknown }).error)).toBe(`Error: ${POISONED}`);
    expect(worker.terminated()).toBe(true);
    // Its answer, come late, changes nothing.
    worker.answer({ id: worker.sent[0].id, ok: true, value: { result: 'kept' } });
    expect(String(((await settled(link.call('history', []))) as { error: unknown }).error)).toBe(`Error: ${POISONED}`);
  });

  it('fails only the call whose arguments cannot be copied', async () => {
    const worker = fakePort();
    const link = createLink(worker.port);
    const bad = link.call('open', [() => undefined]);
    expect(((await settled(bad)) as { error: Error }).error.name).toBe('DataCloneError');
    const good = link.call('history', []);
    worker.answer({ id: worker.sent[0].id, ok: true, value: { revision: 1 } });
    expect(await good).toEqual({ revision: 1 });
  });

  it('ends the worker when disposed of, and refuses the calls after', async () => {
    const worker = fakePort();
    const link = createLink(worker.port);
    const waiting = link.call('diagram', []);
    link.dispose();
    expect(worker.terminated()).toBe(true);
    expect(String(((await settled(waiting)) as { error: unknown }).error)).toBe(`Error: ${WORKER_DISPOSED}`);
    expect(String(((await settled(link.call('diagram', []))) as { error: unknown }).error)).toBe(`Error: ${WORKER_DISPOSED}`);
  });
});

const fonts: FontBytes = {
  sansRegular: new Uint8Array([1]),
  sansSemiBold: new Uint8Array([2]),
  japaneseRegular: new Uint8Array([3]),
  japaneseSemiBold: new Uint8Array([4]),
  monoRegular: new Uint8Array([5]),
};

/** Lets the calls made so far reach the fake worker. */
const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

describe('the browser core on the page', () => {
  it('starts the worker with the fonts and the language, and sends each call by its name', async () => {
    const worker = fakePort();
    const starting = createWasmCore(fonts, 'ja', worker.port);
    expect(worker.sent[0].method).toBe('start');
    expect(worker.sent[0].args).toEqual([fonts, 'ja', 0, 0]);
    worker.answer({ id: worker.sent[0].id, ok: true, value: undefined });
    const core = await starting;
    void core.setText('G1', 'name', 'A name');
    void core.recovery.keep('case.sacm', 4);
    void core.recovery.found('case.sacm');
    await tick();
    expect(worker.sent.slice(1, 4).map((call) => [call.method, call.args])).toEqual([
      ['setText', ['G1', 'name', 'A name']],
      ['recoveryKeep', ['case.sacm', 4]],
      ['recoveryFound', ['case.sacm']],
    ]);
    // Nothing of the page's own reached the worker.
    expect(Object.hasOwn(core, 'recoveryKeep')).toBe(false);
    expect(core.agents).toBeNull();
    expect(core.saveAs).toBeNull();
  });

  it('says which face the core could not read, as af-wasm names it', async () => {
    const worker = fakePort();
    const starting = settled(createWasmCore(fonts, 'en', worker.port));
    worker.answer({ id: worker.sent[0].id, ok: false, thrown: crossing(new Error('font-unreadable:JapaneseRegular')) });
    const { error } = (await starting) as { error: StartError };
    expect(error).toBeInstanceOf(StartError);
    expect([error.code, error.detail]).toEqual(['font-unreadable', 'JapaneseRegular']);
    expect(worker.terminated()).toBe(true);
  });

  it('fails to start, not hangs, when the worker fails before it answers', async () => {
    const worker = fakePort();
    const starting = settled(createWasmCore(fonts, 'en', worker.port));
    worker.fail();
    const { error } = (await starting) as { error: StartError };
    expect(error).toBeInstanceOf(StartError);
    expect(error.code).toBe('core');
  });
});
