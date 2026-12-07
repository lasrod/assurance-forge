// The patterns shipped with Assurance Forge (pattern templates plan, T6;
// TP9): files of the interface's build, in this folder, the same in the
// desktop and the browser. Each is loaded when the Patterns panel first
// lists them, not with the page.

import type { LibraryFile } from '../core/Core';

const FILES = import.meta.glob<string>('./*.sacm', { query: '?raw', import: 'default' });

/** The shipped patterns, by file name. */
export async function shippedPatterns(): Promise<LibraryFile[]> {
  const files = Object.entries(FILES).sort(([a], [b]) => a.localeCompare(b));
  return Promise.all(
    files.map(async ([path, load]) => {
      const name = path.replace(/^\.\//, '');
      return { id: name, name, text: await load() };
    }),
  );
}
