import { describe, expect, it, vi } from 'vitest';
import { createWasmCore, loadingWorker } from './wasmCore';
import { StartError, type FontBytes } from './start';
import { WORKER_DISPOSED, POISONED, createLink, crossing, type Call, type FromWorker, type Lost, type Poisoned, type Port } from './workerLink';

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
  const answer = (message: FromWorker) => port.onmessage?.({ data: message } as MessageEvent<FromWorker>);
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
    // Not a trap: refused as a worker gone, not as a core poisoned, which an agent would be told was a crash (#1154).
    const worker = fakePort();
    const link = createLink(worker.port);
    const waiting = [link.call('diagram', []), link.call('problems', [])];
    worker.fail();
    for (const call of waiting) expect(String(((await settled(call)) as { error: unknown }).error)).toBe(`Error: ${WORKER_DISPOSED}`);
    expect(worker.prevented()).toBe(true);
    expect(worker.terminated()).toBe(true);
    const after = link.call('history', []);
    expect(String(((await settled(after)) as { error: unknown }).error)).toBe(`Error: ${WORKER_DISPOSED}`);
    // Nothing is sent to a worker that is gone.
    expect(worker.sent).toHaveLength(2);
  });

  it('fails the calls waiting when an answer cannot be read', async () => {
    const worker = fakePort();
    const link = createLink(worker.port);
    const waiting = link.call('diagram', []);
    worker.port.onmessageerror?.({} as MessageEvent);
    expect(String(((await settled(waiting)) as { error: unknown }).error)).toBe(`Error: ${WORKER_DISPOSED}`);
  });

  it('fails every call waiting when the worker says it could not read one', async () => {
    const worker = fakePort();
    const link = createLink(worker.port);
    const waiting = link.call('diagram', []);
    worker.port.onmessage?.({ data: { lost: true } } as MessageEvent<Lost>);
    expect(String(((await settled(waiting)) as { error: unknown }).error)).toBe(`Error: ${WORKER_DISPOSED}`);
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

  it('tells each phase of an open the worker says, and answers the open after', async () => {
    const worker = fakePort();
    const heard: string[] = [];
    const link = createLink(worker.port, (phase, open) => heard.push(`${phase}/${open}`));
    const opened = link.call('open', [new Uint8Array([1])]);
    worker.answer({ phase: 'AF-OPEN-001', open: 1 });
    worker.answer({ phase: 'AF-OPEN-002', open: 1 });
    expect(heard).toEqual(['AF-OPEN-001/1', 'AF-OPEN-002/1']);
    worker.answer({ id: worker.sent[0].id, ok: true, value: { result: 'opened' } });
    expect(await opened).toEqual({ result: 'opened' });
  });

  it('tells the core’s download as the worker reads it (#1110), and answers calls as before', async () => {
    const worker = fakePort();
    const heard: unknown[] = [];
    const link = createLink(worker.port, undefined, (loading) => heard.push(loading));
    const history = link.call('history', []);
    worker.answer({ loading: { loaded: 10, total: null, done: false, failed: false } });
    worker.answer({ loading: { loaded: 20, total: null, done: true, failed: false } });
    expect(heard).toEqual([
      { loaded: 10, total: null, done: false, failed: false },
      { loaded: 20, total: null, done: true, failed: false },
    ]);
    worker.answer({ id: worker.sent[0].id, ok: true, value: { revision: 1 } });
    expect(await history).toEqual({ revision: 1 });
  });

  it('goes on in a new worker when one is stopped: the open answered at once, the rest sent there after its start, in order', async () => {
    const old = fakePort();
    const heard: string[] = [];
    const link = createLink(old.port, (phase) => heard.push(phase));
    const opened = link.call('open', [new Uint8Array([1])]);
    const after = link.call('history', []);
    expect(link.waitingFor(new Set(['open']))).toBe(true);
    const fresh = fakePort();
    link.restart(fresh.port, { method: 'start', args: ['fonts'] }, [{ method: 'setLanguage', args: ['ja'] }], (call) =>
      call.method === 'open' ? { value: { result: 'refused', code: 'AF-OPEN-004' } } : null,
    );
    expect(await opened).toEqual({ result: 'refused', code: 'AF-OPEN-004' });
    expect(old.terminated()).toBe(true);
    // Nothing the stopped worker says is heard: a late phase or answer.
    old.answer({ phase: 'AF-OPEN-003', open: 1 });
    old.answer({ id: old.sent[1].id, ok: true, value: { revision: 9 } });
    expect(heard).toEqual([]);
    // A call made while the new worker starts waits with the rest.
    const meanwhile = link.call('diagram', []);
    expect(fresh.sent.map((call) => call.method)).toEqual(['start']);
    fresh.answer({ id: fresh.sent[0].id, ok: true, value: undefined });
    await Promise.resolve();
    expect(fresh.sent.map((call) => [call.method, call.args])).toEqual([
      ['start', ['fonts']],
      ['setLanguage', ['ja']],
      ['history', []],
      ['diagram', []],
    ]);
    fresh.answer({ id: fresh.sent[1].id, ok: true, value: undefined });
    fresh.answer({ id: fresh.sent[2].id, ok: true, value: { revision: 3 } });
    fresh.answer({ id: fresh.sent[3].id, ok: true, value: null });
    expect(await after).toEqual({ revision: 3 });
    expect(await meanwhile).toBeNull();
    expect(link.waitingFor(new Set(['open']))).toBe(false);
  });

  it('fails only the call held through a restart whose arguments cannot be copied', async () => {
    const old = fakePort();
    const link = createLink(old.port);
    void link.call('open', []);
    const fresh = fakePort();
    link.restart(fresh.port, { method: 'start', args: [] }, [], () => ({ value: null }));
    const bad = link.call('setText', [() => undefined]);
    const good = link.call('history', []);
    fresh.answer({ id: fresh.sent[0].id, ok: true, value: undefined });
    expect(((await settled(bad)) as { error: Error }).error.name).toBe('DataCloneError');
    expect(fresh.sent.map((call) => call.method)).toEqual(['start', 'history']);
    fresh.answer({ id: fresh.sent[1].id, ok: true, value: { revision: 2 } });
    expect(await good).toEqual({ revision: 2 });
  });

  it('refuses every call on its way and after when the new worker does not start', async () => {
    const old = fakePort();
    const link = createLink(old.port);
    void link.call('open', []).catch(() => undefined);
    const after = link.call('history', []);
    const fresh = fakePort();
    link.restart(fresh.port, { method: 'start', args: [] }, [], () => null);
    fresh.answer({ id: fresh.sent[0].id, ok: false, thrown: crossing(new Error('core-started')) });
    expect(String(((await settled(after)) as { error: unknown }).error)).toBe(`Error: ${WORKER_DISPOSED}`);
    expect(fresh.terminated()).toBe(true);
    expect(String(((await settled(link.call('history', []))) as { error: unknown }).error)).toBe(`Error: ${WORKER_DISPOSED}`);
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
    expect(worker.sent[0].args).toEqual([fonts, 'ja', 0, 0, 0, expect.any(String)]);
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
    // The web link to agents is the page's (milestone 5, step 3), off: nothing of it reached the worker.
    expect(core.agents).not.toBeNull();
    expect(worker.sent.slice(4)).toEqual([]);
    expect(core.saveAs).toBeNull();
  });

  it('starts the first worker downloading the core before the fonts arrive, and hears it before and after the link (#1110)', async () => {
    const worker = fakePort();
    const heard: unknown[] = [];
    const first = loadingWorker((loading) => heard.push(loading), () => worker.port);
    expect(first).toBe(worker.port);
    // Asked to download at once, with an id no call of the link's takes.
    expect(worker.sent).toEqual([{ id: 0, method: 'load', args: [] }]);
    worker.answer({ loading: { loaded: 5, total: 50, done: false, failed: false } });
    // Its answer to the download is no call's.
    worker.answer({ id: 0, ok: true, value: undefined });
    const starting = createWasmCore(fonts, 'en', first, (loading) => heard.push(loading));
    worker.answer({ loading: { loaded: 50, total: 50, done: true, failed: false } });
    worker.answer({ id: worker.sent[1].id, ok: true, value: undefined });
    await starting;
    expect(worker.sent[1].method).toBe('start');
    expect(heard).toEqual([
      { loaded: 5, total: 50, done: false, failed: false },
      { loaded: 50, total: 50, done: true, failed: false },
    ]);
  });

  it('takes the worker splash.js started, once, and hears what it said before (#2028)', async () => {
    const worker = fakePort();
    const told = { loaded: 5, total: 50, done: false, failed: false };
    const early = () => Object.assign(globalThis, { afEarlyCore: { worker: worker.port, heard: [{ type: 'message', data: { loading: told } }] } });
    early();
    const heard: unknown[] = [];
    expect(loadingWorker((loading) => heard.push(loading))).toBe(worker.port);
    expect(heard).toEqual([told]);
    expect('afEarlyCore' in globalThis).toBe(false);
    // An application with a worker of its own starts that one, and ends this.
    early();
    const own = fakePort();
    expect(loadingWorker(() => undefined, () => own.port)).toBe(own.port);
    expect(worker.terminated()).toBe(true);
    expect('afEarlyCore' in globalThis).toBe(false);
  });

  it('fails the start of splash.js’s worker that failed before it was taken (#2028)', async () => {
    const worker = fakePort();
    Object.assign(globalThis, { afEarlyCore: { worker: worker.port, heard: [{ type: 'error', preventDefault: () => undefined }] } });
    const first = loadingWorker(() => undefined);
    const { error } = (await settled(createWasmCore(fonts, 'en', first))) as { error: StartError };
    expect(error.cause?.code).toBe('AF-START-005');
    expect(worker.terminated()).toBe(true);
  });

  it('fails the start of a first worker that failed before the link took it, and says so at once (#1110)', async () => {
    const worker = fakePort();
    const heard: unknown[] = [];
    const first = loadingWorker((loading) => heard.push(loading), () => worker.port);
    // Its script could not be loaded, while the fonts are still on their way.
    worker.fail();
    expect(worker.prevented()).toBe(true);
    expect(heard).toEqual([{ loaded: 0, total: null, done: false, failed: true, cause: { code: 'AF-START-005', status: null, file: null, error: null } }]);
    const { error } = (await settled(createWasmCore(fonts, 'en', first))) as { error: StartError };
    expect(error).toBeInstanceOf(StartError);
    expect(error.code).toBe('core');
    expect(error.cause?.code).toBe('AF-START-005');
    expect(worker.terminated()).toBe(true);
  });

  it('tells a worker whose script never came from one that came and did not start (#1382)', async () => {
    const silent = fakePort();
    const linked = createWasmCore(fonts, 'en', loadingWorker(() => undefined, () => silent.port));
    silent.fail();
    expect(((await settled(linked)) as { error: StartError }).error.cause?.code).toBe('AF-START-005');
    const heard = fakePort();
    const starting = createWasmCore(fonts, 'en', loadingWorker(() => undefined, () => heard.port));
    heard.answer({ loading: { loaded: 50, total: 50, done: true, failed: false } });
    heard.answer({ id: heard.sent[1].id, ok: false, thrown: { error: true, name: 'RuntimeError', message: 'unreachable at /home/me' } });
    expect(((await settled(starting)) as { error: StartError }).error.cause).toEqual({ code: 'AF-START-007', status: null, file: null, error: 'RuntimeError' });
  });

  it('holds a lock as long as the core runs, and lets go of it once the core is gone, though the page stays (#1828)', async () => {
    const held = new Set<string>();
    const request = async (name: string, work: () => Promise<unknown>) => {
      held.add(name);
      await work();
      held.delete(name);
    };
    vi.stubGlobal('navigator', { locks: { request } });
    try {
      for (const end of ['trap', 'dispose']) {
        const worker = fakePort();
        const starting = createWasmCore(fonts, 'en', worker.port);
        worker.answer({ id: worker.sent[0].id, ok: true, value: undefined });
        const core = await starting;
        expect([...held].map((name) => name.endsWith(String(worker.sent[0].args[5])))).toEqual([true]);
        if (end === 'trap') worker.answer({ poisoned: true });
        else core.dispose();
        await tick();
        expect(held.size, end).toBe(0);
      }
    } finally {
      vi.unstubAllGlobals();
    }
  });

  it('keeps a port given for the worker, and starts again in it after a cancel, as a test’s stand-in', async () => {
    const worker = fakePort();
    const starting = createWasmCore(fonts, 'en', worker.port);
    worker.answer({ id: worker.sent[0].id, ok: true, value: undefined });
    const core = await starting;
    const opened = core.open(new Uint8Array([1]), 'case.sacm');
    await core.cancelOpen();
    expect((await opened).result).toBe('refused');
    // The same port, given the settings again: no worker of the browser's was made.
    expect(worker.sent.filter((call) => call.method === 'start')).toHaveLength(2);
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

  it('cancels an open by a new worker in place of the one stopped, given the settings again, and does nothing with no open on its way', async () => {
    const workers = [fakePort(), fakePort()];
    let made = 0;
    const starting = createWasmCore(fonts, 'en', () => workers[made++].port);
    const [first, second] = workers;
    first.answer({ id: first.sent[0].id, ok: true, value: undefined });
    const core = await starting;
    const heard: string[] = [];
    core.onOpenPhase(({ phase }) => heard.push(phase));
    void core.setLanguage('ja');
    await core.cancelOpen();
    // No open on its way: the worker is kept.
    expect(made).toBe(1);
    const opened = core.open(new Uint8Array([1]), 'case.sacm');
    first.answer({ phase: 'AF-OPEN-001', open: 1 });
    expect(heard).toEqual(['AF-OPEN-001']);
    await core.cancelOpen();
    expect(await opened).toEqual({ result: 'refused', code: 'AF-OPEN-004', template: '', arguments: [], line: null, column: null });
    expect(first.terminated()).toBe(true);
    expect(made).toBe(2);
    // The same tab's still, whose copies are its own (#1828).
    expect(second.sent[0].args).toEqual([fonts, 'en', 0, 0, 0, first.sent[0].args[5]]);
    second.answer({ id: second.sent[0].id, ok: true, value: undefined });
    await tick();
    // The language set before is set again, and the unanswered setLanguage sent again after it.
    expect(second.sent.slice(1).map((call) => [call.method, call.args])).toEqual([
      ['setLanguage', ['ja']],
      ['setLanguage', ['ja']],
    ]);
  });

  it('starts the core after a cancel by what made the first worker, not by its own', async () => {
    const workers = [fakePort(), fakePort()];
    let made = 0;
    const make = () => workers[made++].port;
    const starting = createWasmCore(fonts, 'en', loadingWorker(() => undefined, make), undefined, undefined, undefined, make);
    const [first, second] = workers;
    first.answer({ id: first.sent[1].id, ok: true, value: undefined });
    const core = await starting;
    void core.open(new Uint8Array([1]), 'case.sacm');
    await core.cancelOpen();
    expect(first.terminated()).toBe(true);
    expect(made).toBe(2);
    expect(second.sent[0].method).toBe('start');
  });

  it('hears the phases of the last open sent alone, not of one given up for another, and counts again in a new worker', async () => {
    const workers = [fakePort(), fakePort()];
    let made = 0;
    const starting = createWasmCore(fonts, 'en', () => workers[made++].port);
    const [first, second] = workers;
    first.answer({ id: first.sent[0].id, ok: true, value: undefined });
    const core = await starting;
    const heard: string[] = [];
    core.onOpenPhase(({ phase }) => heard.push(phase));
    void core.open(new Uint8Array([1]), 'first.sacm');
    first.answer({ phase: 'AF-OPEN-001', open: 1 });
    // A new case, then a second file: the first open's later phases are not heard.
    void core.newCase('new.sacm', 'Case', 'Package');
    void core.open(new Uint8Array([2]), 'second.sacm');
    first.answer({ phase: 'AF-OPEN-002', open: 1 });
    first.answer({ phase: 'AF-OPEN-001', open: 3 });
    expect(heard).toEqual(['AF-OPEN-001', 'AF-OPEN-001']);
    // Cancelled: the new worker numbers its opens from 1.
    await core.cancelOpen();
    second.answer({ id: second.sent[0].id, ok: true, value: undefined });
    void core.open(new Uint8Array([3]), 'third.sacm');
    first.answer({ phase: 'AF-OPEN-003', open: 3 });
    second.answer({ phase: 'AF-OPEN-002', open: 1 });
    expect(heard).toEqual(['AF-OPEN-001', 'AF-OPEN-001', 'AF-OPEN-002']);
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
