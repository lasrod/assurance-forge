// The patterns shipped with Assurance Forge (pattern templates plan, T6;
// TP9): files of the interface's build, in this folder, the same in the
// desktop and the browser. Each is loaded when the Patterns panel first
// lists them, not with the page. An application built from this code gives
// further ones of its own beside them (docs/roadmap/pattern-templates.md, TP9).

import type { LibraryFile } from '../core/Core';

const FILES = import.meta.glob<string>('./*.sacm', { query: '?raw', import: 'default' });

/** A shipped pattern: a file of the build, with its text. */
export interface ShippedPattern extends LibraryFile {
  text: string;
}

/**
 * The further patterns an application ships: each file's bare name, with no
 * folder in it and no two the same, and its text, which never changes while
 * the application runs. Asked for each time the library is listed, so that a
 * load that failed is tried again; the library waits for it to settle.
 */
export type FurtherPatterns = () => Promise<readonly { name: string; text: string }[]>;

/**
 * The shipped patterns: this folder's by file name, then an application's
 * further ones as it gives them. Neither is lost where the other cannot be
 * loaded.
 */
export async function shippedPatterns(further?: FurtherPatterns): Promise<ShippedPattern[]> {
  const lists = await Promise.allSettled([ownPatterns(), furtherPatterns(further)]);
  return lists.flatMap((list) => (list.status === 'fulfilled' ? list.value : []));
}

/** An application's, under ids that are none of this folder's. */
async function furtherPatterns(further?: FurtherPatterns): Promise<ShippedPattern[]> {
  const files = (await further?.()) ?? [];
  return files.map(({ name, text }) => ({ id: `further/${name}`, name, stamp: name, text }));
}

/** This folder's patterns, by file name. A build's file never changes: its name is its stamp. */
async function ownPatterns(): Promise<ShippedPattern[]> {
  const files = Object.entries(FILES).sort(([a], [b]) => a.localeCompare(b));
  return Promise.all(
    files.map(async ([path, load]) => {
      const name = path.replace(/^\.\//, '');
      return { id: name, name, stamp: name, text: await load() };
    }),
  );
}
