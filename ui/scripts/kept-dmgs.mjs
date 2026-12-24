// The bundler empties release/bundle/dmg before it writes a .dmg there
// (tauri-bundler's macos/dmg), so the application's and Connect's, made one
// after the other, would leave only the last (#1621).

import { existsSync, mkdirSync, readdirSync, renameSync, rmSync } from 'node:fs';
import { join } from 'node:path';

/**
 * Sets aside, in `aside`, every .dmg of `folder` but those of `product`,
 * which is about to be made. Answers what puts them back.
 */
export function keepOtherDmgs(folder, product, aside) {
  const found = existsSync(folder) ? readdirSync(folder) : [];
  const others = found.filter((name) => name.endsWith('.dmg') && !name.startsWith(`${product}_`));
  if (others.length === 0) return () => {};
  mkdirSync(aside, { recursive: true });
  for (const name of others) renameSync(join(folder, name), join(aside, name));
  return () => {
    mkdirSync(folder, { recursive: true });
    for (const name of others) renameSync(join(aside, name), join(folder, name));
    rmSync(aside, { recursive: true });
  };
}
