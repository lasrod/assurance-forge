// How far the start has got (#1110): the bytes of each file a start
// downloads (the core's WebAssembly in the browser, and the measured faces
// in either shell), then the start itself, until the core answers. The
// startup splash (StartupSplash.tsx) shows it. Pure but for the store's
// listeners: the clock is given, so the tests hold it.

import type { StartCause } from './startCause';

/** How long a download may go with no new bytes before the splash offers a reload. */
export const STALL_LOADING_MS = 10_000;
/** How long the start, every file arrived, may take before the splash offers a reload. */
export const STALL_STARTING_MS = 20_000;

/** One file: the bytes read of it, its size where known (0 where not), and whether it has all arrived. */
export interface StartFile {
  loaded: number;
  total: number;
  done: boolean;
}

/** A start as it stands: a new object at each change. */
export interface StartSnapshot {
  files: Readonly<Record<string, StartFile>>;
  /** When it last moved: bytes arrived, a file finished, or it began. */
  movedAt: number;
  /** A file could not be downloaded. */
  failed: boolean;
  /** Why, as first told (#1382): what fails after it is its consequence. */
  cause?: StartCause;
}

/** Downloading, starting the core with every file arrived, or failed. */
export type StartPhase = 'loading' | 'starting' | 'failed';

export interface StartProgress {
  snapshot(): StartSnapshot;
  /** Calls `listener` at each change; the function it gives stops it. */
  subscribe(listener: () => void): () => void;
  /** `loaded` bytes of `name` read so far; `total`, its size where the response says it exactly. */
  read(name: string, loaded: number, total?: number | null): void;
  /** Every byte of `name` has arrived. */
  done(name: string): void;
  /** A file could not be downloaded, and why; the first told is kept. */
  fail(cause?: StartCause): void;
  /** Every file to be downloaded again from nothing: a fetch tried again (#1124). */
  restart(): void;
}

/** The start's phase. */
export function phase(snapshot: StartSnapshot): StartPhase {
  if (snapshot.failed) return 'failed';
  return Object.values(snapshot.files).every((file) => file.done) ? 'starting' : 'loading';
}

/**
 * The bytes read of every file, as a whole percentage of their sizes: below
 * 100 until every file has arrived, so the bar is never full while it still
 * waits; null while a file of unknown size is still on its way.
 */
export function percent(snapshot: StartSnapshot): number | null {
  const files = Object.values(snapshot.files);
  if (files.every((file) => file.done)) return 100;
  if (files.some((file) => !file.done && file.total <= 0)) return null;
  let loaded = 0;
  let total = 0;
  for (const file of files) {
    if (file.total <= 0) continue;
    total += file.total;
    loaded += file.done ? file.total : Math.min(file.loaded, file.total);
  }
  return total === 0 ? 0 : Math.min(99, Math.floor((loaded / total) * 100));
}

/** How long the start may stand still in its phase. */
function allowed(snapshot: StartSnapshot): number | null {
  const now = phase(snapshot);
  return now === 'failed' ? null : now === 'loading' ? STALL_LOADING_MS : STALL_STARTING_MS;
}

/** Whether the start has stood still too long at `now`: a reload is offered. */
export function stalled(snapshot: StartSnapshot, now: number): boolean {
  const limit = allowed(snapshot);
  return limit !== null && now - snapshot.movedAt >= limit;
}

/** How long from `now` until the start counts as stalled, if it does not move; null once failed. */
export function stallDelay(snapshot: StartSnapshot, now: number): number | null {
  const limit = allowed(snapshot);
  return limit === null ? null : Math.max(0, snapshot.movedAt + limit - now);
}

/** A start of the files `totals` names, each by the size the build knows of it (0 if none). */
export function createStartProgress(totals: Readonly<Record<string, number>>, now: () => number = () => performance.now()): StartProgress {
  const files: Record<string, StartFile> = {};
  for (const [name, total] of Object.entries(totals)) files[name] = { loaded: 0, total, done: false };
  let current: StartSnapshot = { files, movedAt: now(), failed: false };
  const listeners = new Set<() => void>();
  const change = (next: Partial<StartSnapshot>) => {
    current = { ...current, ...next };
    for (const listener of listeners) listener();
  };
  const file = (name: string, next: Partial<StartFile>) => ({ ...current.files, [name]: { ...current.files[name], ...next } });
  return {
    snapshot: () => current,
    subscribe(listener) {
      listeners.add(listener);
      return () => void listeners.delete(listener);
    },
    read(name, loaded, total) {
      const was = current.files[name];
      if (!was || was.done) return;
      const size = total && total > 0 ? total : was.total;
      if (loaded <= was.loaded && size === was.total) return;
      change({ files: file(name, { loaded: Math.max(loaded, was.loaded), total: size }), movedAt: loaded > was.loaded ? now() : current.movedAt });
    },
    done(name) {
      const was = current.files[name];
      if (!was || was.done) return;
      change({ files: file(name, { done: true }), movedAt: now() });
    },
    fail(cause) {
      if (!current.failed) change({ failed: true, cause });
    },
    restart() {
      const again: Record<string, StartFile> = {};
      for (const [name, file] of Object.entries(current.files)) again[name] = { loaded: 0, total: file.total, done: false };
      change({ files: again, movedAt: now(), failed: false, cause: undefined });
    },
  };
}

/**
 * The size a response gives of its body, exactly: its Content-Length, unless
 * it is compressed, when the length is of the compressed bytes and the body
 * reads as more.
 */
export function contentTotal(response: Response): number | null {
  const encoding = response.headers.get('content-encoding');
  if (encoding !== null && encoding.trim().toLowerCase() !== 'identity') return null;
  const length = Number(response.headers.get('content-length'));
  return Number.isSafeInteger(length) && length > 0 ? length : null;
}

/** The whole body of `response`, telling `onBytes` the bytes read after each piece. */
export async function readAll(response: Response, onBytes: (loaded: number) => void): Promise<Uint8Array<ArrayBuffer>> {
  if (!response.body) {
    const bytes = new Uint8Array(await response.arrayBuffer());
    onBytes(bytes.byteLength);
    return bytes;
  }
  const reader = response.body.getReader();
  const pieces: Uint8Array[] = [];
  let loaded = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    pieces.push(value);
    loaded += value.byteLength;
    onBytes(loaded);
  }
  const bytes = new Uint8Array(loaded);
  let at = 0;
  for (const piece of pieces) {
    bytes.set(piece, at);
    at += piece.byteLength;
  }
  return bytes;
}
