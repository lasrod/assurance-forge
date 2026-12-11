// The browser's recovery copies, read from its IndexedDB: shared by the specs.

import type { Page } from '@playwright/test';

/** The names the browser keeps a copy for. */
export function copies(page: Page): Promise<string[]> {
  return kept(page, 'copies');
}

/** The names of the cases the browser keeps a report for, handed over with their Save (SG5). */
export function reports(page: Page): Promise<string[]> {
  return kept(page, 'reports');
}

function kept(page: Page, store: string): Promise<string[]> {
  return page.evaluate(
    (store) =>
      new Promise<string[]>((resolve, reject) => {
        // At the version the page made it: a version named here would be refused once it is later.
        const opening = indexedDB.open('assurance-forge-recovery');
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
            resolve(keys.result.map(String));
          };
          keys.onerror = () => reject(keys.error);
        };
      }),
    store,
  );
}
