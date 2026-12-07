// The browser's pattern library (pattern templates plan, TP9): the pattern
// files the user picks, kept as copies in this browser's IndexedDB, in a
// database of their own. Unlike the recent files, which keep ten and drop the
// oldest, a copy is kept until the user removes it. On this machine only,
// never sent anywhere. Without IndexedDB (a private window, blocked site data)
// the library holds only the patterns shipped with the application.

import type { LibrarySource, OpenedFile, OpenResult, PatternLibrary } from './Core';

const DATABASE = 'assurance-forge-patterns';
const FILES = 'files';
const VERSION = 1;
/** The source the files picked make. Each file of it is removed by its own id. */
export const PICKED = 'picked';

/** A copy kept: the file's name and bytes as picked, and when. */
export interface KeptPattern {
  id: string;
  name: string;
  bytes: Uint8Array;
  addedAt: number;
}

function sameBytes(a: Uint8Array, b: Uint8Array): boolean {
  return a.length === b.length && a.every((byte, at) => byte === b[at]);
}

/**
 * What of `picked` is to be kept beside `kept`: each file, once, but one the
 * library holds already, the same name with the same bytes. A file of the
 * same name with other bytes is kept beside it: nothing is dropped but by the
 * user.
 */
export function newlyPicked<T extends { name: string; bytes: Uint8Array }>(kept: readonly T[], picked: readonly T[]): T[] {
  const out: T[] = [];
  for (const file of picked) {
    if ([...kept, ...out].some((other) => other.name === file.name && sameBytes(other.bytes, file.bytes))) continue;
    out.push(file);
  }
  return out;
}

/** A file's text, or empty when it is not UTF-8: a file is never read in part, and empty text is no pattern. */
export function fileText(bytes: Uint8Array): string {
  try {
    return new TextDecoder('utf-8', { fatal: true }).decode(bytes);
  } catch {
    return '';
  }
}

function request<T>(made: IDBRequest<T>): Promise<T> {
  return new Promise((resolve, reject) => {
    made.onsuccess = () => resolve(made.result);
    made.onerror = () => reject(made.error ?? new Error('indexeddb'));
  });
}

function database(): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    const opening = indexedDB.open(DATABASE, VERSION);
    opening.onupgradeneeded = () => {
      const db = opening.result;
      if (!db.objectStoreNames.contains(FILES)) db.createObjectStore(FILES, { keyPath: 'id' });
    };
    opening.onsuccess = () => resolve(opening.result);
    opening.onerror = () => reject(opening.error ?? new Error('indexeddb'));
    opening.onblocked = () => reject(new Error('indexeddb-blocked'));
  });
}

async function store<T>(mode: IDBTransactionMode, work: (files: IDBObjectStore) => Promise<T>): Promise<T> {
  const db = await database();
  try {
    return await work(db.transaction(FILES, mode).objectStore(FILES));
  } finally {
    db.close();
  }
}

let made = 0;
function newId(): string {
  made += 1;
  return typeof crypto !== 'undefined' && 'randomUUID' in crypto ? crypto.randomUUID() : `${Date.now()}-${made}`;
}

/**
 * The browser's pattern library, opening a copy with `open` and telling
 * `opened` of each file it opened, which the recent files keep.
 */
export function createWebPatterns(
  open: (bytes: Uint8Array, name: string) => Promise<OpenResult>,
  opened: (name: string, bytes: Uint8Array, result: OpenResult) => void,
): PatternLibrary {
  // Each copy whole, bytes and all: the store keeps no list of names apart.
  const all = async (): Promise<KeptPattern[]> => {
    try {
      const files = await store('readonly', (files) => request(files.getAll() as IDBRequest<KeptPattern[]>));
      return files.sort((a, b) => a.addedAt - b.addedAt);
    } catch {
      return [];
    }
  };
  return {
    list: async (): Promise<LibrarySource[]> => {
      const files = await all();
      if (files.length === 0) return [];
      // A copy is never changed: its id is its stamp.
      return [{ id: PICKED, kind: 'picked', location: null, found: true, files: files.map((file) => ({ id: file.id, name: file.name, stamp: file.id })) }];
    },
    text: async (id) => {
      try {
        const kept = await store('readonly', (files) => request(files.get(id) as IDBRequest<KeptPattern | undefined>));
        return kept ? fileText(kept.bytes) : null;
      } catch {
        return null;
      }
    },
    addFolder: null,
    addFiles: async (picked) => {
      const now = Date.now();
      const adding = newlyPicked(await all(), picked.map((file, at) => ({ ...file, id: newId(), addedAt: now + at })));
      if (adding.length === 0) return;
      await store('readwrite', async (files) => {
        for (const file of adding) await request(files.put({ id: file.id, name: file.name, bytes: file.bytes, addedAt: file.addedAt } satisfies KeptPattern));
      });
    },
    remove: async (id) => {
      try {
        await store('readwrite', (files) => request(files.delete(id)));
      } catch {
        // Nothing was kept.
      }
    },
    open: async (id, wanted): Promise<OpenedFile | null> => {
      let kept: KeptPattern | undefined;
      try {
        kept = await store('readonly', (files) => request(files.get(id) as IDBRequest<KeptPattern | undefined>));
      } catch {
        return null;
      }
      // A later request started while the copy was read: it must not reach the core.
      if (!wanted() || !kept) return null;
      const result = await open(kept.bytes, kept.name);
      opened(kept.name, kept.bytes, result);
      return { name: kept.name, result };
    },
  };
}
