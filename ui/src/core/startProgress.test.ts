import { describe, expect, it } from 'vitest';
import { startCause } from './startCause';
import { STALL_LOADING_MS, STALL_STARTING_MS, contentTotal, createStartProgress, percent, phase, readAll, stallDelay, stalled } from './startProgress';

/** A start of two files, its clock in our hands. */
function twoFiles(totals: Record<string, number> = { core: 1000, font: 3000 }) {
  let at = 0;
  const progress = createStartProgress(totals, () => at);
  return { progress, tick: (ms: number) => (at += ms) };
}

describe('the bytes of a start, as a percentage', () => {
  it('counts every file against the sizes the build knows', () => {
    const { progress } = twoFiles();
    expect(percent(progress.snapshot())).toBe(0);
    progress.read('core', 500);
    expect(percent(progress.snapshot())).toBe(12);
    progress.read('font', 1500);
    expect(percent(progress.snapshot())).toBe(50);
  });

  it('takes a size the response gives over the one the build knows', () => {
    const { progress } = twoFiles();
    progress.read('core', 500, 500);
    expect(percent(progress.snapshot())).toBe(14);
  });

  it('stays below 100 until every file has arrived, and never runs past it', () => {
    const { progress } = twoFiles();
    progress.read('core', 5000);
    progress.read('font', 9000);
    expect(percent(progress.snapshot())).toBe(99);
    progress.done('core');
    progress.done('font');
    expect(percent(progress.snapshot())).toBe(100);
  });

  it('never goes back when a file says less than it said before', () => {
    const { progress } = twoFiles();
    progress.read('core', 800);
    progress.read('core', 200);
    expect(percent(progress.snapshot())).toBe(20);
  });

  it('has no percentage while a file has no known size', () => {
    const { progress } = twoFiles({ core: 0, font: 3000 });
    progress.read('core', 500);
    expect(percent(progress.snapshot())).toBeNull();
    progress.done('core');
    expect(percent(progress.snapshot())).toBe(0);
  });

  it('ignores a file it was not told of', () => {
    const { progress } = twoFiles();
    progress.read('other', 500);
    expect(progress.snapshot().files.other).toBeUndefined();
  });
});

describe('the phases of a start', () => {
  it('loads until every file has arrived, then starts', () => {
    const { progress } = twoFiles();
    expect(phase(progress.snapshot())).toBe('loading');
    progress.done('core');
    expect(phase(progress.snapshot())).toBe('loading');
    progress.done('font');
    expect(phase(progress.snapshot())).toBe('starting');
  });

  it('fails when told so, and stays failed', () => {
    const { progress } = twoFiles();
    progress.fail();
    expect(phase(progress.snapshot())).toBe('failed');
    progress.done('core');
    progress.done('font');
    expect(phase(progress.snapshot())).toBe('failed');
  });
});

describe('why a start failed (#1382)', () => {
  it('is the first told, and gone when it starts again', () => {
    const { progress } = twoFiles();
    const first = startCause('AF-START-001', { status: 404 });
    progress.fail(first);
    progress.fail(startCause('AF-START-007'));
    expect(progress.snapshot().cause).toBe(first);
    progress.restart();
    expect(progress.snapshot().cause).toBeUndefined();
  });
});

describe('a stalled start', () => {
  it('stalls after a while with no new bytes, and moves on when they come', () => {
    const { progress, tick } = twoFiles();
    tick(STALL_LOADING_MS - 1);
    expect(stalled(progress.snapshot(), STALL_LOADING_MS - 1)).toBe(false);
    expect(stallDelay(progress.snapshot(), STALL_LOADING_MS - 1)).toBe(1);
    expect(stalled(progress.snapshot(), STALL_LOADING_MS)).toBe(true);
    tick(1);
    progress.read('core', 10);
    expect(stalled(progress.snapshot(), STALL_LOADING_MS)).toBe(false);
    expect(stalled(progress.snapshot(), 2 * STALL_LOADING_MS)).toBe(true);
  });

  it('gives the start longer than a download, counted from its beginning', () => {
    const { progress, tick } = twoFiles();
    tick(5000);
    progress.done('core');
    progress.done('font');
    expect(stalled(progress.snapshot(), 5000 + STALL_LOADING_MS)).toBe(false);
    expect(stalled(progress.snapshot(), 5000 + STALL_STARTING_MS)).toBe(true);
  });

  it('is not stalled once failed', () => {
    const { progress } = twoFiles();
    progress.fail();
    expect(stalled(progress.snapshot(), 10 * STALL_STARTING_MS)).toBe(false);
    expect(stallDelay(progress.snapshot(), 0)).toBeNull();
  });
});

describe('listening to a start', () => {
  it('tells each change, with a new snapshot, until unsubscribed', () => {
    const { progress } = twoFiles();
    const seen: unknown[] = [];
    const stop = progress.subscribe(() => seen.push(progress.snapshot()));
    const before = progress.snapshot();
    progress.read('core', 10);
    expect(seen).toHaveLength(1);
    expect(seen[0]).not.toBe(before);
    // The same bytes again: nothing changed, nothing told.
    progress.read('core', 10);
    expect(seen).toHaveLength(1);
    stop();
    progress.read('core', 20);
    expect(seen).toHaveLength(1);
  });
});

describe('reading a response with its progress', () => {
  it('gives the whole body, and the bytes read after each piece', async () => {
    const pieces = [new Uint8Array([1, 2]), new Uint8Array([3]), new Uint8Array([4, 5, 6])];
    const body = new ReadableStream<Uint8Array>({
      start(controller) {
        for (const piece of pieces) controller.enqueue(piece);
        controller.close();
      },
    });
    const told: number[] = [];
    const bytes = await readAll(new Response(body), (loaded) => told.push(loaded));
    expect([...bytes]).toEqual([1, 2, 3, 4, 5, 6]);
    expect(told).toEqual([2, 3, 6]);
  });

  it('takes the length a response gives only when it is not compressed', () => {
    const plain = new Response('x', { headers: { 'content-length': '1234' } });
    expect(contentTotal(plain)).toBe(1234);
    const packed = new Response('x', { headers: { 'content-length': '1234', 'content-encoding': 'br' } });
    expect(contentTotal(packed)).toBeNull();
    expect(contentTotal(new Response('x'))).toBeNull();
  });
});

describe('a fetch tried again (#1124)', () => {
  it('starts again from nothing, no longer failed', () => {
    let at = 0;
    const progress = createStartProgress({ a: 10, b: 20 }, () => at);
    progress.read('a', 10);
    progress.done('a');
    progress.fail();
    at = 5;
    progress.restart();
    const snapshot = progress.snapshot();
    expect(snapshot.failed).toBe(false);
    expect(snapshot.movedAt).toBe(5);
    expect(snapshot.files).toEqual({ a: { loaded: 0, total: 10, done: false }, b: { loaded: 0, total: 20, done: false } });
    expect(phase(snapshot)).toBe('loading');
  });
});
