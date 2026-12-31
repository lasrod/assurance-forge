import { beforeAll, describe, expect, it, vi } from 'vitest';
import type { WasmCore } from '../wasm/af_wasm';
import { packing, serveCore, trapped, type CompiledCore } from './serveCore';
import type { Answer, Call, Loading, Lost, Phase, Poisoned } from './workerLink';

/** What the stand-in core was told was saved: the case's revisions, the review's. */
const saves: number[] = [];
const reviewSaves: number[] = [];

// The browser's store stood in: the reports kept, and whether writing fails
// (a private window, a full disk).
// `writes`: each copy written, removed or set aside, by its name.
const store = vi.hoisted(() => ({ reports: new Map<string, { report: string }>(), fails: false, onPut: () => undefined as void, writes: [] as string[], also: [] as string[] }));
// The review's revision in the stood-in core: an agent's finding moves it.
const review = vi.hoisted(() => ({ revision: 1, fails: false, finding: undefined as string | undefined }));
/** The case's file as it is written. */
const written = { xmi: '<xmi/>' };
vi.mock('./webRecovery', async (original) => {
  const actual = await original<typeof import('./webRecovery')>();
  const refuse = () => {
    if (store.fails) throw new Error('indexeddb');
  };
  return {
    ...actual,
    indexedDbRecovery: {
      get: async () => undefined,
      put: async (name: string) => {
        refuse();
        store.writes.push(`put ${name}`);
      },
      delete: async (name: string) => void store.writes.push(`delete ${name}`),
      setAside: async (name: string) => void store.writes.push(`setAside ${name}`),
      probe: async () => undefined,
      reports: async (_name: string, caseDigest: string | null) =>
        [...store.reports].filter(([, each]) => (each as { caseDigest?: string | null }).caseDigest === caseDigest).map(([id, each]) => ({ id, ...each })),
      reportKept: async ({ id }: { id: string }) => {
        refuse();
        return store.reports.has(id);
      },
      putReport: async (name: string, report: { report: string; caseDigest: string | null }) => {
        refuse();
        let key = `${name}|${report.caseDigest ?? ''}`;
        while (store.reports.has(key)) key += '+';
        store.reports.set(key, report);
        store.onPut();
        return key;
      },
      deleteReport: async ({ id }: { id: string }) => void store.reports.delete(id),
      deleteReportsOf: async (report: string) => {
        for (const [key, each] of store.reports) if (each.report === report) store.reports.delete(key);
      },
      moveReport: async () => null,
      alsoFor: async (those: { id: string }[]) => void store.also.push(...those.map((each) => each.id)),
    },
  };
});

/** A core stood in for af-wasm's: its diagram traps, as a Rust panic does in WebAssembly. */
class StandIn {
  diagram(): string {
    throw new WebAssembly.RuntimeError('unreachable');
  }
  history(): string {
    return JSON.stringify({ revision: 1, canUndo: false, canRedo: false, modified: false });
  }
  // An open in its phases, each told as it starts (RS9).
  openWatched(_bytes: Uint8Array, tell: (phase: string) => void): string {
    for (const phase of ['AF-OPEN-001', 'AF-OPEN-002', 'AF-OPEN-003']) tell(phase);
    return JSON.stringify({ result: 'opened', revision: 1, nodes: 1, edges: 0 });
  }
  newCase(): string {
    return JSON.stringify({ result: 'opened', revision: 1, nodes: 1, edges: 0 });
  }
  write(): string {
    return JSON.stringify({ result: 'written', revision: 1, xmi: written.xmi });
  }
  // Saved, nothing is left for a recovery copy to keep.
  recoveryCopy(): string {
    return JSON.stringify({ result: 'remove', revision: 1 });
  }
  markSaved(revision: number): boolean {
    saves.push(revision);
    return revision === 1;
  }
  // The review's revision starts again with each case: 1 in the first and the second.
  reviewRevision(): number {
    return review.revision;
  }
  writeReview(_name: string, at: number): string {
    return JSON.stringify({ result: 'written', reviewRevision: review.revision, json: JSON.stringify({ savedAt: at, finding: review.finding }) });
  }
  markReviewSaved(revision: number): boolean {
    if (review.fails) throw new Error('unwritable');
    if (revision !== review.revision) return false;
    reviewSaves.push(revision);
    return true;
  }
}

/** The worker's scope, in the test: the answers it posts. */
type Posted = Answer | Lost | Poisoned | Phase | Loading;
const posted: Posted[] = [];
const ORIGIN = 'http://localhost:4174';
const scope = globalThis as unknown as {
  self: {
    location: { origin: string };
    onmessage: ((event: MessageEvent<unknown>) => void) | null;
    onmessageerror: (() => void) | null;
    postMessage(message: Posted): void;
  };
};

// The core's WebAssembly, as the worker downloads it: ten bytes in two pieces.
const fetched = vi.hoisted(() => ({ count: 0 }));

beforeAll(async () => {
  vi.stubGlobal('fetch', async () => {
    fetched.count += 1;
    const body = new ReadableStream<Uint8Array>({
      start(controller) {
        controller.enqueue(new Uint8Array(4));
        controller.enqueue(new Uint8Array(6));
        controller.close();
      },
    });
    return new Response(body, { headers: { 'content-type': 'application/wasm', 'content-length': '10' } });
  });
  scope.self = { location: { origin: ORIGIN }, onmessage: null, onmessageerror: null, postMessage: (message) => void posted.push(message) };
  serveCore({
    url: new URL('http://localhost:4174/assets/stand_in_bg.wasm'),
    init: async () => undefined,
    Core: StandIn as unknown as CompiledCore['Core'],
    packer: {} as CompiledCore['packer'],
  });
});

const answerTo = (id: number) => posted.find((message): message is Answer => 'id' in message && message.id === id);

/** Sends `method` to the worker, as the page does (no origin), and waits for its answer. */
async function send(id: number, method: string, args: unknown[] = []): Promise<Answer> {
  scope.self.onmessage?.({ origin: '', data: { id, method, args } } as MessageEvent<Call>);
  await vi.waitFor(() => expect(answerTo(id)).toBeDefined());
  return answerTo(id)!;
}

/** Lets anything the worker would do with a message happen. */
const settle = () => new Promise((resolve) => setTimeout(resolve, 20));

describe('the core in its worker', () => {
  it('downloads the core when the page asks, telling the bytes as they arrive, and once only (#1110)', async () => {
    expect(await send(900, 'load')).toMatchObject({ ok: true });
    const told = posted.filter((message) => 'loading' in message).map((message) => (message as Loading).loading);
    expect(told.at(-1)).toEqual({ loaded: 10, total: 10, done: true, failed: false });
    expect(told.every((each) => each.total === 10 && !each.failed)).toBe(true);
    expect(await send(901, 'load')).toMatchObject({ ok: true });
    expect(fetched.count).toBe(1);
  });

  it('answers no call before it is started, and none it does not have', async () => {
    expect(await send(1, 'history')).toMatchObject({ ok: false, thrown: { message: 'core-not-started' } });
    const fonts = { sansRegular: new Uint8Array(), sansSemiBold: new Uint8Array(), japaneseRegular: new Uint8Array(), japaneseSemiBold: new Uint8Array(), monoRegular: new Uint8Array() };
    expect(await send(2, 'start', [fonts, 'en', 0])).toMatchObject({ ok: true });
    expect(await send(3, 'toString')).toMatchObject({ ok: false, thrown: { message: 'core-unknown-call:toString' } });
    // The core's JSON passed on as text, for the page to parse.
    expect(await send(4, 'history')).toMatchObject({ ok: true, json: expect.stringContaining('"revision":1') });
  });

  it('takes no message from another origin, and none that is not a call', async () => {
    const before = posted.length;
    scope.self.onmessage?.({ origin: 'https://elsewhere.example', data: { id: 30, method: 'history', args: [] } } as MessageEvent<unknown>);
    for (const data of [null, 'history', { id: 31, method: 'history' }, { id: '32', method: 'history', args: [] }, { id: 33, method: 7, args: [] }]) {
      scope.self.onmessage?.({ origin: '', data } as MessageEvent<unknown>);
    }
    await settle();
    expect(posted.length).toBe(before);
    // Its own origin is the page's too.
    scope.self.onmessage?.({ origin: ORIGIN, data: { id: 34, method: 'history', args: [] } } as MessageEvent<unknown>);
    await vi.waitFor(() => expect(answerTo(34)).toMatchObject({ ok: true }));
  });

  it('writes a save without marking it saved, and marks it only when told the download went', async () => {
    const written = await send(10, 'write', ['case.sacm', 1]);
    expect(written).toMatchObject({ ok: true, value: { result: 'written', revision: 1, name: 'case.sacm', text: '<xmi/>' } });
    expect(saves).toEqual([]);
    // Asked of another revision than written: not saved.
    expect(await send(11, 'write', ['case.sacm', 2])).toMatchObject({ ok: true, value: { result: 'refused', code: 'AF-SAVE-006' } });
    const { opening } = (written as { value: { opening: number } }).value;
    expect(await send(12, 'saved', ['case.sacm', 1, opening])).toMatchObject({ ok: true, value: { result: 'saved', revision: 1, name: 'case.sacm' } });
    expect(saves).toEqual([1]);
  });

  it('tells the page each phase of an open as it starts, with the open’s number, before the open is answered (RS9)', async () => {
    const before = posted.length;
    expect(await send(25, 'open', [new Uint8Array([1]), 'phases.sacm'])).toMatchObject({ ok: true });
    const told = posted.slice(before) as { open?: number }[];
    const open = told[0].open ?? 0;
    expect(told).toEqual([
      { phase: 'AF-OPEN-001', open },
      { phase: 'AF-OPEN-002', open },
      { phase: 'AF-OPEN-003', open },
      expect.objectContaining({ id: 25, ok: true }),
    ]);
    // The next open is the next number; a new case is counted too.
    expect(await send(26, 'newCase', ['new.sacm', 'Case', 'Package'])).toMatchObject({ ok: true });
    const next = posted.length;
    expect(await send(27, 'open', [new Uint8Array([1]), 'phases.sacm'])).toMatchObject({ ok: true });
    expect(posted[next]).toEqual({ phase: 'AF-OPEN-001', open: open + 2 });
  });

  it('marks nothing saved for a download written from a case opened before another', async () => {
    saves.length = 0;
    const review = (await send(20, 'writeReview', ['first.sacm', 1, 1, 0])) as { value: { opening: number } };
    const write = (await send(21, 'write', ['first.sacm', 1])) as { value: { opening: number } };
    // Another case opens before the page says the downloads went.
    expect(await send(22, 'open', [new Uint8Array([1]), 'second.sacm'])).toMatchObject({ ok: true });
    expect(await send(23, 'reviewSaved', ['first.sacm', 1, review.value.opening])).toMatchObject({ ok: true, value: { result: 'refused', code: 'AF-REPORT-009' } });
    expect(await send(24, 'saved', ['first.sacm', 1, write.value.opening])).toMatchObject({ ok: true, value: { result: 'refused', code: 'AF-SAVE-006' } });
    expect(reviewSaves).toEqual([]);
    expect(saves).toEqual([]);
  });

  it('marks the review saved by the case’s Save only once the report it handed over is kept (I1)', async () => {
    reviewSaves.length = 0;
    store.reports.clear();
    expect(await send(200, 'open', [new Uint8Array([1]), 'case.sacm'])).toMatchObject({ ok: true });
    const handOver = async (id: number, at: number, said: number | null = at) => {
      const written = (await send(id, 'writeReview', ['case.sacm', 1, 1, at])) as { value: { opening: number } };
      return send(id + 1, 'reviewSaved', ['case.sacm', 1, written.value.opening, said]);
    };
    // Kept: marked saved.
    expect(await handOver(201, 500)).toMatchObject({ ok: true, value: { result: 'saved' } });
    expect(reviewSaves).toEqual([1]);
    expect([...store.reports.keys()].some((key) => key.startsWith('case.sacm|'))).toBe(true);
    // Not kept, the store failing: downloaded, and still not saved, as the
    // answer says, so the status does not say it saved.
    store.fails = true;
    expect(await handOver(203, 600)).toMatchObject({ ok: true, value: { result: 'refused', code: 'AF-REPORT-014' } });
    store.fails = false;
    // Not the report written: nothing kept.
    await handOver(205, 700, 701);
    // No report written since.
    const opening = (await send(207, 'writeReview', ['case.sacm', 1, 1, 800])) as { value: { opening: number } };
    await send(208, 'reviewSaved', ['case.sacm', 1, opening.value.opening, null]);
    expect(reviewSaves).toEqual([1, 1]);
    expect(await send(209, 'reviewSaved', ['case.sacm', 1, opening.value.opening, 800])).toMatchObject({ ok: true });
    expect(reviewSaves).toEqual([1, 1]);
    // A new case keeps nothing (NC3): not marked saved by its Save, and said so.
    expect(await send(210, 'newCase', ['new.sacm', 'Case', 'Package'])).toMatchObject({ ok: true });
    expect(await handOver(211, 900)).toMatchObject({ ok: true, value: { result: 'refused', code: 'AF-REPORT-014' } });
    expect(reviewSaves).toEqual([1, 1]);
  });

  it('refuses the case’s Save of the review when it changed meanwhile, and keeps no report of it', async () => {
    reviewSaves.length = 0;
    store.reports.clear();
    review.revision = 1;
    expect(await send(230, 'open', [new Uint8Array([1]), 'case.sacm'])).toMatchObject({ ok: true });
    // The page looks for a copy of the file it opened: the file is the session's.
    expect(await send(239, 'recoveryFound', ['case.sacm'])).toMatchObject({ ok: true });
    // Changed between the report written and its save: refused, as the desktop does.
    const first = (await send(231, 'writeReview', ['case.sacm', 1, 1, 500])) as { value: { opening: number } };
    review.revision = 2;
    let puts = 0;
    store.onPut = () => void (puts += 1);
    expect(await send(232, 'reviewSaved', ['case.sacm', 1, first.value.opening, 500])).toMatchObject({
      ok: true,
      value: { result: 'refused', code: 'AF-REPORT-009' },
    });
    // Refused before anything is kept.
    expect(puts).toBe(0);
    expect(store.reports.size).toBe(0);
    // Changed while the report was being kept: refused, and the report kept goes.
    const second = (await send(233, 'writeReview', ['case.sacm', 1, 2, 600])) as { value: { opening: number } };
    store.onPut = () => void (review.revision = 3);
    expect(await send(234, 'reviewSaved', ['case.sacm', 2, second.value.opening, 600])).toMatchObject({
      ok: true,
      value: { result: 'refused', code: 'AF-REPORT-009' },
    });
    store.onPut = () => undefined;
    expect(store.reports.size).toBe(0);
    expect(reviewSaves).toEqual([]);
    // One an earlier save kept is there again (#1803).
    const kept = async (id: number, at: number) => {
      const written = (await send(id, 'writeReview', ['case.sacm', 1, 3, at])) as { value: { opening: number } };
      return send(id + 1, 'reviewSaved', ['case.sacm', 3, written.value.opening, at]);
    };
    expect(await kept(240, 700)).toMatchObject({ value: { result: 'saved' } });
    store.onPut = () => void (review.revision = 4);
    expect(await kept(242, 800)).toMatchObject({ value: { result: 'refused' } });
    store.onPut = () => undefined;
    expect([...store.reports.values()]).toMatchObject([{ savedAt: 700 }]);
    // One kept for the case as an earlier file goes once a save of the later one is made.
    review.revision = 3;
    written.xmi = '<xmi later=""/>';
    expect(await send(244, 'write', ['case.sacm', 1])).toMatchObject({ ok: true });
    expect(await kept(245, 900)).toMatchObject({ value: { result: 'saved' } });
    expect([...store.reports.values()]).toMatchObject([{ savedAt: 900 }]);
    written.xmi = '<xmi/>';
    review.revision = 1;
  });

  it('a save whose review cannot be marked saved puts the report before it back (#1803)', async () => {
    reviewSaves.length = 0;
    store.reports.clear();
    review.revision = 1;
    expect(await send(250, 'open', [new Uint8Array([1]), 'case.sacm'])).toMatchObject({ ok: true });
    expect(await send(251, 'recoveryFound', ['case.sacm'])).toMatchObject({ ok: true });
    const hand = async (id: number, at: number) => {
      const made = (await send(id, 'writeReview', ['case.sacm', 1, 1, at])) as { value: { opening: number } };
      return send(id + 1, 'reviewSaved', ['case.sacm', 1, made.value.opening, at]);
    };
    expect(await hand(252, 500)).toMatchObject({ value: { result: 'saved' } });
    review.fails = true;
    expect(await hand(254, 600)).toMatchObject({ ok: false });
    review.fails = false;
    expect([...store.reports.values()]).toMatchObject([{ savedAt: 500 }]);
    // Another case opened while the report is kept: nothing of that one is marked saved, and the report stays. It is
    // whole and the latest of its review, so the one of the save before goes.
    reviewSaves.length = 0;
    let opened: Promise<unknown> = Promise.resolve();
    store.onPut = () => void (opened = send(256, 'open', [new Uint8Array([1]), 'case.sacm']));
    review.finding = 'Later.';
    expect(await hand(257, 700)).toMatchObject({ ok: true, value: { result: 'refused', code: 'AF-REPORT-009' } });
    await opened;
    store.onPut = () => undefined;
    expect(reviewSaves).toEqual([]);
    expect([...store.reports.values()]).toMatchObject([{ savedAt: 700, report: '{"savedAt":700,"finding":"Later."}' }]);
    review.finding = undefined;
  });

  /** A report kept at `savedAt` for the file of the one byte `byte`. */
  const seed = async (key: string, byte: number, savedAt: number) => {
    const bytes = new Uint8Array(await crypto.subtle.digest('SHA-256', new Uint8Array([byte])));
    const caseDigest = [...bytes].map((each) => each.toString(16).padStart(2, '0')).join('');
    store.reports.set(key, { report: `{"savedAt":${savedAt}}`, savedAt, caseDigest } as { report: string });
  };
  /** The next digest asked for is given once the function answered is called. */
  const slowDigest = () => {
    let give: () => void = () => undefined;
    const waits = new Promise<void>((resolve) => (give = resolve));
    const digest = crypto.subtle.digest.bind(crypto.subtle);
    vi.spyOn(crypto.subtle, 'digest').mockImplementationOnce(async (how, what) => {
      await waits;
      return digest(how, what);
    });
    return give;
  };

  it('a file whose digest is known only once another is open leaves that one its own report kept (#1821)', async () => {
    store.reports.clear();
    await seed('a', 1, 500);
    await seed('b', 2, 600);
    const give = slowDigest();
    expect(await send(270, 'open', [new Uint8Array([1]), 'case.sacm'])).toMatchObject({ ok: true });
    await send(271, 'recoveryFound', ['case.sacm']);
    const first = send(272, 'handedOverWaiting', ['case.sacm']);
    expect(await send(273, 'open', [new Uint8Array([2]), 'case.sacm'])).toMatchObject({ ok: true });
    await send(274, 'recoveryFound', ['case.sacm']);
    expect(await send(275, 'handedOverWaiting', ['case.sacm'])).toMatchObject({ ok: true, value: [{ id: 'b', savedAt: 600 }] });
    give();
    expect(await first).toMatchObject({ ok: true, value: [] });
    await send(276, 'handedOverDiscard', ['b']);
    expect([...store.reports.keys()]).toEqual(['a']);
  });

  it('a case saved as another opens is not taken for the file the other’s reports are kept for (#1821)', async () => {
    store.reports.clear();
    store.also.length = 0;
    await seed('a', 1, 500);
    await seed('b', 2, 600);
    expect(await send(280, 'open', [new Uint8Array([1]), 'case.sacm'])).toMatchObject({ ok: true });
    await send(281, 'recoveryFound', ['case.sacm']);
    expect(await send(287, 'handedOverWaiting', ['case.sacm'])).toMatchObject({ value: [{ savedAt: 500 }] });
    const give = slowDigest();
    const made = (await send(282, 'write', ['case.sacm', 1])) as { value: { opening: number } };
    const saving = send(283, 'saved', ['case.sacm', 1, made.value.opening]);
    await settle();
    expect(await send(284, 'open', [new Uint8Array([2]), 'case.sacm'])).toMatchObject({ ok: true });
    await send(285, 'recoveryFound', ['case.sacm']);
    expect(await send(286, 'handedOverWaiting', ['case.sacm'])).toMatchObject({ value: [{ savedAt: 600 }] });
    give();
    expect(await saving).toMatchObject({ ok: true });
    // The first file's own is kept for what was saved of it.
    expect(store.also).toEqual(['a']);
  });

  it('says the review kept could not be read, not that it is gone, where the browser does not answer (#1821)', async () => {
    store.reports.clear();
    await seed('case.sacm|', 1, 500);
    expect(await send(260, 'open', [new Uint8Array([1]), 'case.sacm'])).toMatchObject({ ok: true });
    expect(await send(261, 'recoveryFound', ['case.sacm'])).toMatchObject({ ok: true });
    expect(await send(262, 'handedOverWaiting', ['case.sacm'])).toMatchObject({ ok: true, value: [{ savedAt: 500 }] });
    store.fails = true;
    expect(await send(263, 'handedOverOpen', ['case.sacm|', 1])).toMatchObject({ ok: true, json: expect.stringContaining('"code":"AF-REPORT-019"') });
    store.fails = false;
    store.reports.clear();
    expect(await send(264, 'handedOverOpen', ['case.sacm|', 1])).toMatchObject({ ok: true, json: expect.stringContaining('"code":"AF-REPORT-013"') });
  });

  it('says the review kept is no longer kept when Open it finds none, not that a file could not be read', async () => {
    store.reports.clear();
    expect(await send(220, 'open', [new Uint8Array([1]), 'case.sacm'])).toMatchObject({ ok: true });
    expect(await send(221, 'handedOverOpen', ['case.sacm|', 1])).toMatchObject({ ok: true, json: expect.stringContaining('"code":"AF-REPORT-013"') });
  });

  it('takes a trap or an overflowed stack as poisoning, and af-wasm’s own refusals not', () => {
    expect(trapped(new WebAssembly.RuntimeError('unreachable'))).toBe(true);
    expect(trapped(new RangeError('Maximum call stack size exceeded'))).toBe(true);
    const internal = new Error('too much recursion');
    internal.name = 'InternalError';
    expect(trapped(internal)).toBe(true);
    expect(trapped(new Error('core-serialize'))).toBe(false);
  });

  it('tells the page at once when a call traps, and refuses every call after as poisoned', async () => {
    const before = posted.length;
    expect(await send(5, 'diagram')).toMatchObject({ ok: false, thrown: { name: 'RuntimeError', message: 'unreachable' } });
    // The page is told before the call's own answer: it fails the calls on their way.
    expect(posted.slice(before)[0]).toEqual({ poisoned: true });
    expect(await send(6, 'history')).toMatchObject({ ok: false, thrown: { message: 'core-poisoned' } });
  });

  it('once poisoned, neither writes over nor removes the recovery copy kept before, whatever the page asks (#1154)', async () => {
    const writes = store.writes.length;
    const asked: [string, unknown[]][] = [
      ['recoveryKeep', ['case.sacm', 1]],
      ['recoveryDiscard', []],
      ['saved', ['case.sacm', 1, 0]],
      ['reviewSaved', ['case.sacm', 1, 0, null]],
      ['close', []],
      ['open', [new Uint8Array([1]), 'case.sacm']],
      ['newCase', ['new.sacm', 'Case', 'Package']],
    ];
    let id = 40;
    for (const [method, args] of asked) {
      expect(await send(id++, method, args), method).toMatchObject({ ok: false, thrown: { message: 'core-poisoned' } });
    }
    await settle();
    expect(store.writes.slice(writes)).toEqual([]);
  });

  it('once poisoned, writes neither the case nor its review for a Save, nor a file made from the case', async () => {
    // A worker of its own, its core's every call by name.
    const called: (string | symbol)[] = [];
    class Counted extends StandIn {
      constructor() {
        super();
        return new Proxy(this, {
          get(target, key) {
            const value: unknown = Reflect.get(target, key, target);
            if (typeof value !== 'function') return value;
            return (...args: unknown[]) => {
              called.push(key);
              return (value as (...args: unknown[]) => unknown).apply(target, args);
            };
          },
        });
      }
      importGsnMetamodel(): string {
        return JSON.stringify({ result: 'written', xmi: '<imported/>' });
      }
      exportSvg(): unknown {
        return { unpacked: 'a picture', free: () => undefined };
      }
      exportPage(): unknown {
        return { unpacked: 'a page', free: () => undefined };
      }
      hasFace(): boolean {
        return true;
      }
      fontBytes(): Uint8Array {
        return new Uint8Array();
      }
    }
    // The export module: a file whose one byte is the length of what it is given.
    const packer = {
      default: async () => undefined,
      Packer: class {
        pack(unpacked: string) {
          return { name: unpacked, bytes: new Uint8Array([unpacked.length]), free: () => undefined };
        }
      },
    };
    const shared = scope.self;
    const own: Posted[] = [];
    scope.self = { location: { origin: ORIGIN }, onmessage: null, onmessageerror: null, postMessage: (message) => void own.push(message) };
    try {
      serveCore({
        url: new URL('http://localhost:4174/assets/stand_in_bg.wasm'),
        init: async () => undefined,
        Core: Counted as unknown as CompiledCore['Core'],
        packer: packer as unknown as CompiledCore['packer'],
      });
      /** All the worker tells the page for one call. */
      const told = async (id: number, method: string, args: unknown[] = []) => {
        const from = own.length;
        scope.self.onmessage?.({ origin: '', data: { id, method, args } } as MessageEvent<Call>);
        await vi.waitFor(() => expect(own.slice(from).some((message) => 'id' in message && message.id === id)).toBe(true));
        await settle();
        return own.slice(from);
      };
      const fonts = { sansRegular: new Uint8Array(), sansSemiBold: new Uint8Array(), japaneseRegular: new Uint8Array(), japaneseSemiBold: new Uint8Array(), monoRegular: new Uint8Array() };
      expect((await told(1, 'start', [fonts, 'en', 0])).at(-1)).toMatchObject({ ok: true });
      // What the page asks for each file, the core's call that makes it, and the file.
      const asked: [string, unknown[], string, object][] = [
        ['write', ['case.sacm', 1], 'write', { value: { result: 'written', text: '<xmi/>' } }],
        ['writeReview', ['case.sacm', 1, 1, 1], 'writeReview', { value: { result: 'written', text: JSON.stringify({ savedAt: 1, finding: review.finding }) } }],
        ['importMade', [], 'importGsnMetamodel', { json: JSON.stringify({ result: 'written', xmi: '<imported/>' }) }],
        ['exportSvgFile', [{}], 'exportSvg', { value: { result: 'exported', name: 'a picture', bytes: new Uint8Array([9]) } }],
        ['exportPageFile', [{}], 'exportPage', { value: { result: 'exported', name: 'a page', bytes: new Uint8Array([6]) } }],
      ];
      let id = 1;
      // Before the fault, each is written, from the core.
      for (const [method, args, call, file] of asked) {
        const from = called.length;
        expect(await told(++id, method, args), method).toMatchObject([{ id, ok: true, ...file }]);
        expect(called.slice(from), method).toContain(call);
      }
      expect(await told(++id, 'diagram')).toMatchObject([{ poisoned: true }, { ok: false, thrown: { message: 'unreachable' } }]);
      const before = [...called];
      for (const [method, args] of asked) {
        // The refusal and nothing more, so the page has no text to download.
        expect(await told(++id, method, args), method).toEqual([{ id, ok: false, thrown: { error: true, name: 'Error', message: 'core-poisoned' } }]);
      }
      expect(called).toEqual(before);
    } finally {
      scope.self = shared;
    }
  });

  it('says a call it could not read is lost, so the page fails the calls waiting', () => {
    scope.self.onmessageerror?.();
    expect(posted.at(-1)).toEqual({ lost: true });
  });

  it('loads the export module on the first export only, and again after a load that failed', async () => {
    // af-wasm's faces, copied into the module once.
    const core = { fontBytes: (face: number) => new Uint8Array([face]), hasFace: () => true } as unknown as WasmCore;
    const handed: Uint8Array[][] = [];
    let loads = 0;
    let reachable = false;
    const load = async () => {
      loads += 1;
      if (!reachable) throw new TypeError('Failed to fetch dynamically imported module');
      return {
        default: async () => undefined,
        Packer: class {
          constructor(...fonts: Uint8Array[]) {
            handed.push(fonts);
          }
          pack(unpacked: string) {
            return unpacked === 'unsubsettable'
              ? { refused: 'AF-EXPORT-003', name: '', bytes: new Uint8Array(), free: () => undefined }
              : { refused: undefined, name: 'case.svg', bytes: new TextEncoder().encode(unpacked), free: () => undefined };
          }
        },
      } as unknown as typeof import('../wasm-export/af_export_wasm');
    };
    const pack = packing(core, load);
    expect(loads).toBe(0);
    expect(await pack('{}')).toEqual({ result: 'refused', code: 'AF-EXPORT-007' });
    reachable = true;
    expect(await pack('first')).toEqual({ result: 'exported', name: 'case.svg', bytes: new TextEncoder().encode('first') });
    expect(await pack('unsubsettable')).toEqual({ result: 'refused', code: 'AF-EXPORT-003' });
    expect(await pack('second')).toMatchObject({ result: 'exported' });
    expect(loads).toBe(2);
    expect(handed).toEqual([[0, 1, 2, 3, 4].map((face) => new Uint8Array([face]))]);
  });

  it('copies the faces into the export module again once the Japanese faces have come (#1124)', async () => {
    let japanese = false;
    const core = {
      fontBytes: (face: number) => (face === 2 || face === 3) && !japanese ? new Uint8Array() : new Uint8Array([face]),
      hasFace: (face: number) => (face === 2 || face === 3 ? japanese : true),
    } as unknown as WasmCore;
    const handed: number[][] = [];
    const freed: number[] = [];
    let loads = 0;
    const load = async () => {
      loads += 1;
      return {
        default: async () => undefined,
        Packer: class {
          readonly made = handed.length;
          constructor(...fonts: Uint8Array[]) {
            handed.push(fonts.map((font) => font.length));
          }
          free() {
            freed.push(this.made);
          }
          pack() {
            return { refused: undefined, name: 'case.svg', bytes: new Uint8Array(), free: () => undefined };
          }
        },
      } as unknown as typeof import('../wasm-export/af_export_wasm');
    };
    const pack = packing(core, load);
    await pack('english');
    await pack('english again');
    expect(handed).toEqual([[1, 1, 0, 0, 1]]);
    japanese = true;
    await pack('japanese');
    await pack('japanese again');
    expect(handed).toEqual([
      [1, 1, 0, 0, 1],
      [1, 1, 1, 1, 1],
    ]);
    // The module's glue is the worker's: its WebAssembly is set up again, not fetched.
    expect(loads).toBe(2);
    // The first, with its copies of the faces, is freed; the second is in use.
    expect(freed).toEqual([0]);
  });

  it('makes the export module again once when two exports follow the Japanese faces (#1124)', async () => {
    let japanese = false;
    const core = {
      fontBytes: (face: number) => new Uint8Array([face]),
      hasFace: (face: number) => (face === 2 || face === 3 ? japanese : true),
    } as unknown as WasmCore;
    let made = 0;
    const load = async () =>
      ({
        default: async () => undefined,
        Packer: class {
          constructor() {
            made += 1;
          }
          free() {}
          pack() {
            return { refused: undefined, name: 'case.svg', bytes: new Uint8Array(), free: () => undefined };
          }
        },
      }) as unknown as typeof import('../wasm-export/af_export_wasm');
    const pack = packing(core, load);
    await pack('english');
    japanese = true;
    await Promise.all([pack('one'), pack('two')]);
    expect(made).toBe(2);
  });

  it('calls an export module that trapped no more, and asks for a reload', async () => {
    const core = { fontBytes: () => new Uint8Array(), hasFace: () => true } as unknown as WasmCore;
    const packed: string[] = [];
    const load = async () =>
      ({
        default: async () => undefined,
        Packer: class {
          pack(unpacked: string) {
            packed.push(unpacked);
            if (unpacked === 'trap') throw new WebAssembly.RuntimeError('unreachable');
            if (unpacked === 'not json') throw new Error('export-unpacked');
            return { refused: undefined, name: 'case.svg', bytes: new Uint8Array(), free: () => undefined };
          }
        },
      }) as unknown as typeof import('../wasm-export/af_export_wasm');
    const pack = packing(core, load);
    // Its own refusal is the call's error, as af-wasm's are.
    await expect(pack('not json')).rejects.toThrow('export-unpacked');
    expect(await pack('first')).toMatchObject({ result: 'exported' });
    expect(await pack('trap')).toEqual({ result: 'refused', code: 'AF-EXPORT-008' });
    expect(await pack('after')).toEqual({ result: 'refused', code: 'AF-EXPORT-008' });
    expect(packed).toEqual(['not json', 'first', 'trap']);
  });
});
