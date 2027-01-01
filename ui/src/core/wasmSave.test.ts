// @vitest-environment happy-dom
import { afterEach, describe, expect, it, vi } from 'vitest';
import { createWasmCore, DOWNLOAD_GAP_MS } from './wasmCore';
import type { FontBytes } from './start';
import { crossing, type Call, type FromWorker, type Port } from './workerLink';

/** A worker in the test that answers each call by its method, as `answers` says, and keeps the calls. */
function answering(answers: Record<string, (args: unknown[]) => unknown>) {
  const sent: Call[] = [];
  const port: Port = {
    postMessage: (message) => {
      const call = structuredClone(message) as Call;
      sent.push(call);
      const answer = answers[call.method];
      let reply: FromWorker;
      try {
        reply = { id: call.id, ok: true, value: answer ? answer(call.args) : undefined };
      } catch (error) {
        reply = { id: call.id, ok: false, thrown: crossing(error) };
      }
      queueMicrotask(() => port.onmessage?.({ data: reply } as MessageEvent<FromWorker>));
    },
    terminate: () => undefined,
    onmessage: null,
    onerror: null,
    onmessageerror: null,
  };
  return { port, sent };
}

const fonts: FontBytes = {
  sansRegular: new Uint8Array([1]),
  sansSemiBold: new Uint8Array([2]),
  japaneseRegular: new Uint8Array([3]),
  japaneseSemiBold: new Uint8Array([4]),
  monoRegular: new Uint8Array([5]),
};

/** The names the page handed over as downloads. */
function downloadsTaken(): string[] {
  const names: string[] = [];
  vi.spyOn(URL, 'createObjectURL').mockReturnValue('blob:test');
  vi.spyOn(URL, 'revokeObjectURL').mockReturnValue(undefined);
  vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(function (this: HTMLAnchorElement) {
    names.push(this.download);
  });
  return names;
}

const written = (name: string) => () => ({ result: 'written', revision: 3, opening: 1, name, text: '{}' });

afterEach(() => {
  vi.restoreAllMocks();
});

describe('File ▸ Save in the browser (SG5 of the agent save plan)', () => {
  it('downloads the case and then the review’s report, when the review has changes not saved', async () => {
    const names = downloadsTaken();
    const worker = answering({
      write: written('case.sacm'),
      saved: () => ({ result: 'saved', revision: 3, name: 'case.sacm' }),
      history: () => ({ revision: 3, reviewModified: true }),
      writeReview: written('case.review.json'),
      reviewSaved: () => ({ result: 'saved', revision: 7, name: 'case.review.json' }),
    });
    const core = await createWasmCore(fonts, 'en', worker.port);
    const result = await core.save('case.sacm', 3, 7);
    expect(result).toEqual({ result: 'saved', revision: 3, name: 'case.sacm', review: { result: 'saved', revision: 7, name: 'case.review.json' } });
    expect(names).toEqual(['case.sacm', 'case.review.json']);
    // The review as the page showed it, at its revision.
    expect(worker.sent.find((call) => call.method === 'writeReview')?.args.slice(0, 3)).toEqual(['case.sacm', 3, 7]);
    // Handed over with the case's Save at the report's own time, for the
    // copy kept until it is saved beyond doubt (SG5).
    const at = worker.sent.find((call) => call.method === 'writeReview')?.args[3];
    expect(typeof at).toBe('number');
    expect(worker.sent.find((call) => call.method === 'reviewSaved')?.args[3]).toBe(at);
  });

  it('hands over the report once the case’s download is taken, not on its heels: WebKit may lose it (#1067)', async () => {
    const times: number[] = [];
    vi.spyOn(URL, 'createObjectURL').mockReturnValue('blob:test');
    vi.spyOn(URL, 'revokeObjectURL').mockReturnValue(undefined);
    vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(() => void times.push(performance.now()));
    const worker = answering({
      write: written('case.sacm'),
      saved: () => ({ result: 'saved', revision: 3, name: 'case.sacm' }),
      history: () => ({ revision: 3, reviewModified: true }),
      writeReview: written('case.review.json'),
      reviewSaved: () => ({ result: 'saved', revision: 7, name: 'case.review.json' }),
    });
    const core = await createWasmCore(fonts, 'en', worker.port);
    await core.save('case.sacm', 3, 7);
    expect(times).toHaveLength(2);
    expect(times[1]! - times[0]!).toBeGreaterThanOrEqual(DOWNLOAD_GAP_MS);
  });

  it('keeps the whole gap when a timer fires early, as a Node timer may on a busy machine (#1377)', async () => {
    const early = globalThis.setTimeout;
    vi.spyOn(globalThis, 'setTimeout').mockImplementation(((run: () => void, ms?: number) => early(run, Math.max(0, (ms ?? 0) - 20))) as typeof setTimeout);
    const times: number[] = [];
    vi.spyOn(URL, 'createObjectURL').mockReturnValue('blob:test');
    vi.spyOn(URL, 'revokeObjectURL').mockReturnValue(undefined);
    vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(() => void times.push(performance.now()));
    const worker = answering({
      write: written('case.sacm'),
      saved: () => ({ result: 'saved', revision: 3, name: 'case.sacm' }),
      history: () => ({ revision: 3, reviewModified: true }),
      writeReview: written('case.review.json'),
      reviewSaved: () => ({ result: 'saved', revision: 7, name: 'case.review.json' }),
    });
    const core = await createWasmCore(fonts, 'en', worker.port);
    await core.save('case.sacm', 3, 7);
    expect(times).toHaveLength(2);
    expect(times[1]! - times[0]!).toBeGreaterThanOrEqual(DOWNLOAD_GAP_MS);
  });

  it('leaves the case downloaded and says the review was not, with its code, when the report is refused', async () => {
    const names = downloadsTaken();
    const worker = answering({
      write: written('case.sacm'),
      saved: () => ({ result: 'saved', revision: 3, name: 'case.sacm' }),
      history: () => ({ revision: 3, reviewModified: true }),
      writeReview: () => ({ result: 'refused', code: 'AF-REPORT-009' }),
    });
    const core = await createWasmCore(fonts, 'en', worker.port);
    const result = await core.save('case.sacm', 3, 7);
    expect(result).toEqual({ result: 'saved', revision: 3, name: 'case.sacm', review: { result: 'refused', code: 'AF-REPORT-009' } });
    expect(names).toEqual(['case.sacm']);
    expect(worker.sent.some((call) => call.method === 'reviewSaved')).toBe(false);
  });

  it('tells a review refused once its report was downloaded from one never handed over (#1997)', async () => {
    const names = downloadsTaken();
    let marks: () => object = () => ({ result: 'refused', code: 'AF-REPORT-009' });
    let writes: () => object = written('case.review.json');
    const worker = answering({ writeReview: () => writes(), reviewSaved: () => marks() });
    const core = await createWasmCore(fonts, 'en', worker.port);
    const save = () => core.saveReview('case.sacm', 3, 7, 1);
    expect(await save()).toEqual({ result: 'refused', code: 'AF-REPORT-009', written: true });
    marks = () => ({ result: 'saved', revision: 7, name: 'case.review.json' });
    expect(await save()).toEqual({ result: 'saved', revision: 7, name: 'case.review.json' });
    expect(names).toHaveLength(2);
    writes = () => ({ result: 'refused', code: 'AF-REPORT-009' });
    expect(await save()).toEqual({ result: 'refused', code: 'AF-REPORT-009' });
    expect(names).toHaveLength(2);
  });

  it('downloads the case alone when the review has nothing to save, or the page asked for the case alone', async () => {
    const names = downloadsTaken();
    const worker = answering({
      write: written('case.sacm'),
      saved: () => ({ result: 'saved', revision: 3, name: 'case.sacm' }),
      history: () => ({ revision: 3, reviewModified: false }),
    });
    const core = await createWasmCore(fonts, 'en', worker.port);
    expect(await core.save('case.sacm', 3, 7)).toEqual({ result: 'saved', revision: 3, name: 'case.sacm' });
    expect(await core.save('case.sacm', 3, null)).toEqual({ result: 'saved', revision: 3, name: 'case.sacm' });
    expect(names).toEqual(['case.sacm', 'case.sacm']);
    expect(worker.sent.some((call) => call.method === 'writeReview')).toBe(false);
    // The case alone is the closing question's Save: the review was answered
    // there, so the copy kept of it goes (I3).
    expect(worker.sent.filter((call) => call.method === 'saved').map((call) => call.args[3])).toEqual([false, true]);
  });

  it('says nothing of the review when its state cannot be read: the case is downloaded, and the review left as it is', async () => {
    const names = downloadsTaken();
    const worker = answering({
      write: written('case.sacm'),
      saved: () => ({ result: 'saved', revision: 3, name: 'case.sacm' }),
      history: () => {
        throw new Error('history-unread');
      },
    });
    const core = await createWasmCore(fonts, 'en', worker.port);
    expect(await core.save('case.sacm', 3, 7)).toEqual({ result: 'saved', revision: 3, name: 'case.sacm' });
    expect(names).toEqual(['case.sacm']);
    expect(worker.sent.some((call) => call.method === 'writeReview')).toBe(false);
  });
});
