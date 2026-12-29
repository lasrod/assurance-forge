// IndexedDB requests can succeed before their transaction rolls back.
// Recent files, pattern files and recovery copies wait for the commit.

export function request<T>(made: IDBRequest<T>): Promise<T> {
  return new Promise((resolve, reject) => {
    made.onsuccess = () => resolve(made.result);
    made.onerror = () => reject(made.error ?? new Error('indexeddb'));
  });
}

export async function within<T>(
  db: Promise<IDBDatabase>,
  names: string[],
  mode: IDBTransactionMode,
  work: (...stores: IDBObjectStore[]) => Promise<T>,
): Promise<T> {
  const opened = await db;
  try {
    const transaction = opened.transaction(names, mode);
    const done = new Promise<void>((resolve, reject) => {
      transaction.oncomplete = () => resolve();
      transaction.onerror = () => reject(transaction.error ?? new Error('indexeddb'));
      transaction.onabort = () => reject(transaction.error ?? new Error('indexeddb-abort'));
    });
    // What `work` throws says it first.
    done.catch(() => undefined);
    let result: T;
    try {
      // Undone by the browser, what was asked of it may never be answered.
      const undone = new Promise<never>((_resolve, reject) => void done.catch(reject));
      result = await Promise.race([work(...names.map((each) => transaction.objectStore(each))), undone]);
    } catch (error) {
      // What it wrote before goes too (#1783).
      try {
        transaction.abort();
      } catch {
        // Aborted already, by the request that failed.
      }
      throw error;
    }
    // A write is kept once its transaction has committed.
    await done;
    return result;
  } finally {
    opened.close();
  }
}
