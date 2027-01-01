// Builds the core and the export module as WebAssembly, for the interface:
//
//   pnpm --dir ui wasm
//
// crates/af-wasm into src/wasm, and crates/af-export-wasm into
// src/wasm-export. wasm-pack optimizes the first with the wasm-opt that
// wasm-tools.mjs fetches by its checksum, as it does wasm-bindgen's command. That one, binaryen 117, crashes on the second, which holds
// brotli (#867), so the second is optimized with the binaryen pinned in
// package.json. It is not used for both: npm's build of it runs on one
// thread, and takes minutes on the core.

import { spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync, statSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { delimiter, dirname, join, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { coreSize } from './wasm-size.mjs';
import { wasmTools } from './wasm-tools.mjs';

const ui = dirname(dirname(fileURLToPath(import.meta.url)));

/** `path` without npm packages' tools, where wasm-pack would find the pinned wasm-opt before its own. */
const withoutPackages = (path) =>
  path
    .split(delimiter)
    .filter((folder) => !folder.includes(`${sep}node_modules${sep}`))
    .join(delimiter);

function run(command, args, env = process.env) {
  const { status, error } = spawnSync(command, args, { cwd: ui, env, stdio: 'inherit' });
  if (error) console.error(`${command}: ${error.message}`);
  if (status !== 0) process.exit(status ?? 1);
}

const folders = await wasmTools();
// PATH could not name it, and wasm-pack would take another one there.
if (folders.some((folder) => folder.includes(delimiter))) throw new Error(`the folder of the repository has a ${delimiter} in its name: ${ui}`);
const tools = folders.join(delimiter);
// Windows spells it Path; a copy of the environment has it as it is spelled.
const env = Object.fromEntries(Object.entries(process.env).map(([name, value]) => [name, name.toUpperCase() === 'PATH' ? tools + delimiter + withoutPackages(value) : value]));
// wasm-pack installs nothing by itself, nor uses what it downloaded before
// into its own cache, unchecked: that is an empty folder here.
const none = mkdtempSync(join(tmpdir(), 'wasm-pack-'));
process.on('exit', () => rmSync(none, { recursive: true, force: true }));
env.WASM_PACK_CACHE = none;
const build = (name, folder, ...more) =>
  run('wasm-pack', ['build', '--mode', 'no-install', `../crates/${name}`, '--release', '--target', 'web', '--out-dir', `../../ui/src/${folder}`, '--out-name', name.replaceAll('-', '_'), ...more], env);

// The core is compiled for its size (crates/af-wasm/size.toml, #2026), and may not outgrow its limit unseen.
build('af-wasm', 'wasm', '--', '--config', join(ui, '..', 'crates', 'af-wasm', 'size.toml'));
const { within, text } = coreSize(statSync(join('src', 'wasm', 'af_wasm_bg.wasm')).size);
console[within ? 'log' : 'error'](`wasm: ${text}`);
if (!within && process.env.CI) process.exit(1);
build('af-export-wasm', 'wasm-export', '--no-opt');
const module = join('src', 'wasm-export', 'af_export_wasm_bg.wasm');
// -O, as wasm-pack does.
run(process.execPath, [join('node_modules', 'binaryen', 'bin', 'wasm-opt'), module, '-O', '-o', module]);
console.log(`${module}: optimized`);
