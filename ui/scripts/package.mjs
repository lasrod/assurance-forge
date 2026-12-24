// The desktop packages, from the Tauri bundler (#793; DI8, DI11 in
// ARCHITECTURE.md, "Distribution"): the application with af-mcp beside it
// as an `externalBin`, and the Claude Desktop bundle and the Claude Code
// plugin as resources in `agents/`. Unsigned: signing is left to the keys
// in crates/af-desktop/packaging/packages.conf.json, unset here.
//
//   pnpm --dir ui build      # first: the interface the application embeds
//   pnpm --dir ui package [--bundles <list>]
//   pnpm --dir ui build:connect && pnpm --dir ui package --connect [--bundles <list>]
//
//   --connect   Assurance Forge Connect (#1621, crates/af-connect-app) in
//               place of the application: af-mcp beside it, the licence
//               texts, and neither the bundle nor the plugin.
//   --bundles   the formats, comma separated; by default nsis on Windows,
//               app,dmg on macOS, deb,appimage on Linux. The AppImage needs
//               a square PNG among the icons, which the bundler stops
//               without: the icons are made square from the brand mark
//               (`pnpm --dir ui icons`, #563).
//
// Over SSH on macOS, set CI=true: the bundler then skips laying out the
// .dmg's Finder window, which needs a logged-in session to script.
//
// Steps: af-mcp built for release; staged in target/packages as the
// bundler wants an external binary, named with the target triple; the
// bundle and the plugin made around it by `cargo xtask distribution`, in
// target/packages/agents; then `tauri build` with the packages'
// configuration merged over the application's. The packages are in
// Cargo's target folder, under release/bundle/<format>.

import { spawnSync } from 'node:child_process';
import { chmodSync, copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { keepOtherDmgs } from './kept-dmgs.mjs';
import { licences, licencesText } from './licences.mjs';

const ui = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const root = resolve(ui, '..');
const staging = join(root, 'target', 'packages');

const DEFAULT_BUNDLES = { win32: 'nsis', darwin: 'app,dmg', linux: 'deb,appimage' };

function fail(message) {
  console.error(`package: ${message}`);
  process.exit(1);
}

function run(command, args, options = {}) {
  console.error(`> ${command} ${args.join(' ')}`);
  const result = spawnSync(command, args, { stdio: 'inherit', cwd: root, ...options });
  if (result.error) fail(`${command}: ${result.error.message}`);
  if (result.status !== 0) fail(`${command} ${args[0]} exited with ${result.status}`);
}

// pnpm passes on a `--` written before the script's own arguments.
const args = process.argv.slice(2).filter((arg, index) => !(index === 0 && arg === '--'));
const usage = 'usage: pnpm --dir ui package [--connect] [--bundles <list>]';
const connect = args[0] === '--connect';
if (connect) args.shift();
const program = join(root, 'crates', connect ? 'af-connect-app' : 'af-desktop');
const page = connect ? 'dist-connect' : 'dist';
let bundles = DEFAULT_BUNDLES[process.platform];
if (args.length > 0) {
  if (args.length !== 2 || args[0] !== '--bundles' || !args[1] || args[1].startsWith('-')) fail(usage);
  bundles = args[1];
}
if (!bundles) fail(`no package formats for ${process.platform}: give --bundles`);

if (!existsSync(join(ui, page, 'index.html'))) fail(`ui/${page} has no index.html: run \`pnpm --dir ui ${connect ? 'build:connect' : 'build'}\` first`);
const tauri = join(ui, 'node_modules', '@tauri-apps', 'cli', 'tauri.js');
if (!existsSync(tauri)) fail('the Tauri CLI is not installed: run `pnpm --dir ui install`');

// af-mcp for release, found where Cargo says it put it (CARGO_TARGET_DIR is honoured).
console.error('> cargo build --release -p af-mcp');
const built = spawnSync('cargo', ['build', '--release', '-p', 'af-mcp', '--message-format=json-render-diagnostics'], {
  cwd: root,
  stdio: ['ignore', 'pipe', 'inherit'],
  encoding: 'utf8',
  maxBuffer: 1 << 28,
});
if (built.status !== 0) fail('cargo build -p af-mcp failed');
const afMcp = built.stdout
  .split('\n')
  .filter((line) => line.startsWith('{'))
  .map((line) => JSON.parse(line))
  .find((message) => message.reason === 'compiler-artifact' && message.target?.name === 'af-mcp' && message.executable)?.executable;
if (!afMcp) fail('cargo built no af-mcp');

// The bundler takes an external binary named for the target it is built for.
const rustc = spawnSync('rustc', ['-vV'], { encoding: 'utf8' });
const triple = /^host: (.+)$/m.exec(rustc.stdout ?? '')?.[1]?.trim();
if (!triple) fail('rustc -vV named no host');
const exe = process.platform === 'win32' ? '.exe' : '';

// Connect is made after the application in the same run: what that staged stays.
if (!connect) rmSync(staging, { recursive: true, force: true });
mkdirSync(staging, { recursive: true });
const sidecar = join(staging, `af-mcp-${triple}${exe}`);
copyFileSync(afMcp, sidecar);
if (exe === '') chmodSync(sidecar, 0o755);
// The application shows its licences in Help; Connect carries them as a file.
if (connect) writeFileSync(join(staging, 'THIRD-PARTY-LICENCES.txt'), licencesText(licences()));
else run('cargo', ['xtask', 'distribution', afMcp, join(staging, 'agents')]);

// Put back as the script ends, so also when the bundler fails.
if (bundles.split(',').includes('dmg')) {
  const { productName } = JSON.parse(readFileSync(join(program, 'tauri.conf.json'), 'utf8'));
  process.on('exit', keepOtherDmgs(join(dirname(afMcp), 'bundle', 'dmg'), productName, join(dirname(afMcp), 'other-dmgs')));
}
run(process.execPath, [tauri, 'build', '--ci', '--config', join('packaging', 'packages.conf.json'), '--bundles', ...bundles.split(',')], {
  cwd: program,
});
console.error(`package: ${bundles} made, in <target>/release/bundle`);
