// The browser's recovery copies, read from its IndexedDB: shared by the specs.

import type { Page } from '@playwright/test';

/** The names the browser keeps a copy for. */
export function copies(page: Page): Promise<string[]> {
  return page.evaluate(
    () =>
      new Promise<string[]>((resolve, reject) => {
        const opening = indexedDB.open('assurance-forge-recovery', 1);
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
          if (!db.objectStoreNames.contains('copies')) {
            db.close();
            resolve([]);
            return;
          }
          const keys = db.transaction('copies').objectStore('copies').getAllKeys();
          keys.onsuccess = () => {
            db.close();
            resolve(keys.result.map(String));
          };
          keys.onerror = () => reject(keys.error);
        };
      }),
  );
}
