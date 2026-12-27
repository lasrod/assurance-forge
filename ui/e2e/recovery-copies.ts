// The browser's recovery copies, read from its IndexedDB: shared by the specs.

import { expect, type Page } from '@playwright/test';

/** The names the browser keeps a copy for. */
export function copies(page: Page): Promise<string[]> {
  return kept(page, 'assurance-forge-recovery', 'copies');
}

/**
 * The names of the cases the browser keeps a report for, handed over with
 * their Save (SG5): one for each report.
 */
export function reports(page: Page): Promise<string[]> {
  return kept(page, 'assurance-forge-reports', 'reports');
}

/** The version of the copies' database: 1, which every build opens; null when it is not made. */
export function copiesVersion(page: Page): Promise<number | null> {
  return page.evaluate(
    () =>
      new Promise<number | null>((resolve, reject) => {
        const opening = indexedDB.open('assurance-forge-recovery');
        let missing = false;
        opening.onupgradeneeded = () => {
          missing = true;
          opening.transaction?.abort();
        };
        opening.onerror = () => (missing ? resolve(null) : reject(opening.error));
        opening.onsuccess = () => {
          const version = opening.result.version;
          opening.result.close();
          resolve(version);
        };
      }),
  );
}

function kept(page: Page, database: string, store: string): Promise<string[]> {
  return page.evaluate(
    ({ database, store }) =>
      new Promise<string[]>((resolve, reject) => {
        // At the version the page made it: a version named here would be refused once it is later.
        const opening = indexedDB.open(database);
        // Not made yet: no copy. Making it here, without its stores, would
        // keep the page from making it.
        let missing = false;
        opening.onupgradeneeded = () => {
          missing = true;
          opening.transaction?.abort();
        };
        opening.onerror = () => (missing ? resolve([]) : reject(opening.error));
        opening.onsuccess = () => {
          const db = opening.result;
          if (!db.objectStoreNames.contains(store)) {
            db.close();
            resolve([]);
            return;
          }
          const keys = db.transaction(store).objectStore(store).getAllKeys();
          keys.onsuccess = () => {
            db.close();
            // A report's key starts with its case's name.
            resolve(keys.result.map((key) => String(Array.isArray(key) ? key[0] : key)));
          };
          keys.onerror = () => reject(keys.error);
        };
      }),
    { database, store },
  );
}

/**
 * Ends `page` as a crash ends it: no `beforeunload`, nothing given up, and
 * its lock, which tells other tabs that it is at work (#1828), let go of. A
 * page closed by the test may hold that for some seconds more on a busy
 * machine; a process that ended does not.
 */
export async function crash(page: Page): Promise<void> {
  const watcher = await page.context().newPage();
  await watcher.route('**/locks-held', (route) => route.fulfill({ contentType: 'text/html', body: '' }));
  await watcher.goto('/locks-held');
  const held = () => watcher.evaluate(async () => (await navigator.locks.query()).held?.length ?? 0);
  const before = await held();
  await page.close({ runBeforeUnload: false });
  if (before > 0) await expect.poll(held, { timeout: 20_000 }).toBeLessThan(before);
  await watcher.close();
}
