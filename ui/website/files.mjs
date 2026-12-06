// The website's files (X6 of docs/roadmap/diagram-export.md, DX19): the
// website kit of each example case, made by the core in CI from IBM's own
// Plex, checked by hash, without DATUM. They are committed in docs/af/,
// where this repository's documentation site shows them and the website
// (issue #564) copies them; CI makes them again and fails when what is
// committed is not what the command makes, so they cannot fall behind the
// viewer or the core.
//
//   node ui/website/files.mjs [--check] [--fonts <dir>] [--out <dir>]
//
// It builds the viewer as the application's export does (viewer.mjs), with
// this folder's Vite or the interface's; takes the export's English words
// from the interface (src/export/exportWords.ts, read by Node's own type
// stripping, Node 22.18 or later); takes IBM Plex from IBM's npm packages
// into target/plex/, or from `--fonts`, a folder of the same five faces,
// each checked against plex.json; and runs the core's half, `cargo run -p
// af-api --example website`, into a folder of its own. `--check` compares
// what it made with docs/af/, byte for byte; without it what it made
// replaces docs/af/, once the core's half has succeeded. `--out` writes
// them to an empty or new folder instead.

import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import { plexFaces, readPins } from './plex.mjs';
import { buildViewer } from './viewer.mjs';

const ROOT = fileURLToPath(new URL('../..', import.meta.url));
const COMMITTED = join(ROOT, 'docs', 'af');

/**
 * The example cases (proposed in X6): the user guide's sample, which
 * docs/user-guide/website-kit.md shows, and the welcome page's example,
 * every GSN element and mark the editor supports, in two modules.
 */
export const CASES = ['sacm_example_core_argument.sacm.xmi', 'assurance-forge-example.sacm.xmi'];

/** The command's options, from its arguments. */
export function options(args) {
  const chosen = { check: false, fonts: null, out: null };
  for (let i = 0; i < args.length; i += 1) {
    const arg = args[i];
    if (arg === '--check') chosen.check = true;
    else if (arg === '--fonts' || arg === '--out') {
      const value = args[i + 1];
      if (!value || value.startsWith('--')) throw new Error(`${arg} needs a folder.`);
      chosen[arg.slice(2)] = value;
      i += 1;
    } else throw new Error(`Unknown argument ${arg}. Usage: node ui/website/files.mjs [--check] [--fonts <dir>] [--out <dir>]`);
  }
  if (chosen.check && chosen.out) throw new Error('--check compares with docs/af/; it writes nowhere else.');
  return chosen;
}

/** The files of `dir`, by name, with their bytes. */
export function filesIn(dir) {
  if (!existsSync(dir)) return new Map();
  return new Map(
    readdirSync(dir, { withFileTypes: true })
      .filter((entry) => entry.isFile())
      .map((entry) => [entry.name, readFileSync(join(dir, entry.name))]),
  );
}

/** How `committed` differs from `made`: each file made otherwise, missing, or not made. */
export function differences(committed, made) {
  const said = [];
  for (const [name, bytes] of made) {
    if (!committed.has(name)) said.push(`${name}: not committed`);
    else if (!committed.get(name).equals(bytes)) said.push(`${name}: committed otherwise`);
  }
  for (const name of committed.keys()) if (!made.has(name)) said.push(`${name}: committed, but not made`);
  return said.sort();
}

/** `made` written to `out`, and what else `out` held taken away, so it holds only what is made. */
export function replaceWith(out, made) {
  mkdirSync(out, { recursive: true });
  for (const name of filesIn(out).keys()) if (!made.has(name)) rmSync(join(out, name));
  for (const [name, bytes] of made) writeFileSync(join(out, name), bytes);
}

/** Vite's `build`: this folder's, else the interface's (Node looks up from here). */
async function vite() {
  try {
    return (await import('vite')).build;
  } catch {
    throw new Error('No Vite: run `pnpm --dir ui/website install --frozen-lockfile --ignore-workspace` (or `pnpm --dir ui install`).');
  }
}

/** The export's words in English, as the interface gives them. */
async function words() {
  const { MESSAGES } = await import('../src/i18n/messages.ts');
  const { exportWords } = await import('../src/export/exportWords.ts');
  return exportWords((key) => MESSAGES.en[key]);
}

async function main() {
  const chosen = options(process.argv.slice(2));
  const out = chosen.out ? resolve(chosen.out) : COMMITTED;
  if (chosen.out && filesIn(out).size) throw new Error(`${out} is not empty: --out writes only to an empty or new folder.`);
  const fonts = await plexFaces({
    pins: readPins(),
    given: chosen.fonts && resolve(chosen.fonts),
    cache: join(ROOT, 'target', 'plex'),
    log: (line) => console.log(line),
  });
  console.log(`IBM Plex, checked by hash: ${fonts}`);
  const { script, style } = await buildViewer(await vite(), 'kit');
  const work = mkdtempSync(join(tmpdir(), 'af-website-'));
  try {
    const request = join(work, 'request.json');
    writeFileSync(request, JSON.stringify({ words: await words(), viewer: { script, style } }));
    // Made apart in every mode, so a run that fails leaves docs/af/ as it was.
    const apart = join(work, 'af');
    mkdirSync(apart);
    const cases = CASES.map((file) => join(ROOT, 'testdata', 'sacm', file));
    const cargo = spawnSync('cargo', ['run', '--quiet', '-p', 'af-api', '--example', 'website', '--', request, fonts, apart, ...cases], {
      cwd: ROOT,
      stdio: 'inherit',
    });
    if (cargo.error) throw new Error(`cargo could not be started: ${cargo.error.message}`);
    if (cargo.status !== 0) throw new Error(`The core's half failed (cargo exited ${cargo.status ?? cargo.signal}).`);
    const made = filesIn(apart);
    if (chosen.check) {
      const said = differences(filesIn(COMMITTED), made);
      if (said.length) {
        console.error(['docs/af/ is not what the command makes:', ...said.map((line) => `  ${line}`), 'Make them again with `node ui/website/files.mjs` and commit docs/af/.'].join('\n'));
        process.exitCode = 1;
      } else console.log(`docs/af/ is current: ${made.size} files, as made.`);
      return;
    }
    replaceWith(out, made);
    console.log(`Wrote ${made.size} files to ${relative(ROOT, out) || out}.`);
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
}

// Run as a command, not imported by its tests. Compared by real paths, since
// Node names this module by its real path and argv[1] by the path as typed.
if (process.argv[1] && realpathSync(process.argv[1]) === realpathSync(fileURLToPath(import.meta.url))) {
  main().catch((error) => {
    console.error(`website: ${error.message}`);
    process.exitCode = 1;
  });
}
