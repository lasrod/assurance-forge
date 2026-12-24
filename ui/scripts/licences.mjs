// The licences of what Assurance Forge is made of (#1453, MB7 of
// docs/architecture/menu-bar.md), for Help ▸ About: made as the interface is
// built, so the list is the build's own and never drifts. The interface's
// npm packages (`pnpm licenses list --prod`) and the Rust crates compiled
// into its WebAssembly (`cargo tree` of af-wasm and af-export-wasm), and,
// apart, the crates only the desktop application, Assurance Forge Connect and
// af-mcp beside them are built from. The workspace's own crates are the application, under its own
// licence. Each component's licence text is read from its package, and each
// text is kept once, however many components share it.

import { execFileSync } from 'node:child_process';
import { readdirSync, readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';

const root = resolve(import.meta.dirname, '../..');

/** A package's own licence files, read and joined: LICENSE, LICENSE-MIT, LICENCE.md, COPYING, NOTICE... */
function licenceText(folder) {
  let names = [];
  try {
    names = readdirSync(folder).filter((name) => /^(licen[cs]e|copying|notice|unlicense)/i.test(name)).sort();
  } catch {
    return '';
  }
  return names
    .map((name) => {
      try {
        return readFileSync(join(folder, name), 'utf8').replace(/\r\n/g, '\n').trim();
      } catch {
        return '';
      }
    })
    .filter((text) => text !== '')
    .join('\n\n');
}

function run(command, args, cwd) {
  return execFileSync(command, args, { cwd, encoding: 'utf8', maxBuffer: 256 * 1024 * 1024, stdio: ['ignore', 'pipe', 'pipe'] });
}

/** pnpm with `args`: the pnpm running this build where it is one, else the one on the path (`pnpm.cmd` on Windows, through its shell). */
function pnpm(args, cwd) {
  const own = process.env.npm_execpath ?? '';
  if (/pnpm/i.test(own) && /\.c?js$/.test(own)) return run(process.execPath, [own, ...args], cwd);
  if (process.platform !== 'win32') return run('pnpm', args, cwd);
  return execFileSync(`pnpm ${args.join(' ')}`, { cwd, encoding: 'utf8', maxBuffer: 256 * 1024 * 1024, stdio: ['ignore', 'pipe', 'pipe'], shell: true });
}

/** The interface's npm packages, as pnpm installed them for production. */
function npmPackages() {
  const listed = JSON.parse(pnpm(['licenses', 'list', '--prod', '--json'], join(root, 'ui')));
  const out = [];
  for (const [licence, packages] of Object.entries(listed)) {
    for (const each of packages) {
      const folder = each.paths?.[0] ?? '';
      // DATUM's packages carry no SPDX licence: theirs is the DATUM Licence (THIRD-PARTY-NOTICES.md).
      const datum = each.name.startsWith('@assurance-forge/datum-');
      out.push({
        name: each.name,
        version: each.versions?.[0] ?? '',
        licence: datum ? 'DATUM Licence 1.0' : licence,
        source: each.homepage ?? '',
        folder,
      });
    }
  }
  return out;
}

/** The crates a `cargo tree` of `packages` reaches, for `target` if given, as `name version`. */
function crateIds(packages, target) {
  const args = ['tree', '--locked', '-e', 'normal', '--prefix', 'none', '--format', '{p}'];
  for (const name of packages) args.push('-p', name);
  if (target) args.push('--target', target);
  const ids = new Set();
  for (const line of run('cargo', args, root).split(/\r?\n/)) {
    const match = /^(\S+) v(\S+)/.exec(line.trim());
    if (match) ids.add(`${match[1]} ${match[2]}`);
  }
  return ids;
}

/** Every package `cargo metadata` knows, by `name version`, with whether it is the workspace's own. */
function crateMetadata() {
  const metadata = JSON.parse(run('cargo', ['metadata', '--locked', '--format-version', '1'], root));
  const own = new Set(metadata.workspace_members);
  const byId = new Map();
  for (const each of metadata.packages) {
    byId.set(`${each.name} ${each.version}`, {
      name: each.name,
      version: each.version,
      licence: each.license ?? (each.license_file ? 'See its licence' : ''),
      source: each.repository ?? each.homepage ?? '',
      folder: dirname(each.manifest_path),
      own: own.has(each.id),
    });
  }
  return byId;
}

function crates(ids, metadata) {
  return [...ids].map((id) => metadata.get(id)).filter((each) => each && !each.own);
}

/**
 * `{ application, notices, texts, interface, desktop }`: the application's
 * own licence and the third-party notices; the licence texts, each once;
 * and the components, each `{ name, version, licence, source, text }`, its
 * text an index into `texts`, sorted by name.
 */
export function licences() {
  const metadata = crateMetadata();
  const inInterface = crateIds(['af-wasm', 'af-export-wasm'], 'wasm32-unknown-unknown');
  const inDesktop = crateIds(['af-desktop', 'af-connect-app', 'af-mcp']);
  for (const id of inInterface) inDesktop.delete(id);
  const texts = [];
  const textAt = new Map();
  const entry = ({ name, version, licence, source, folder }) => {
    const text = licenceText(folder);
    let at = -1;
    if (text !== '') {
      at = textAt.get(text) ?? texts.length;
      if (at === texts.length) {
        texts.push(text);
        textAt.set(text, at);
      }
    }
    return { name, version, licence, source, text: at };
  };
  const byName = (a, b) => a.name.localeCompare(b.name) || a.version.localeCompare(b.version);
  const interfaceList = [...npmPackages(), ...crates(inInterface, metadata)].map(entry).sort(byName);
  const desktopList = crates(inDesktop, metadata).map(entry).sort(byName);
  const read = (name) => readFileSync(join(root, name), 'utf8').replace(/\r\n/g, '\n').trim();
  return { application: read('LICENSE.md'), notices: read('THIRD-PARTY-NOTICES.md'), texts, interface: interfaceList, desktop: desktopList };
}

/**
 * The same as one text, for a package whose window does not show them
 * (Assurance Forge Connect, #1621): each component with its licence, then
 * each licence text once, numbered as the components name it.
 */
export function licencesText({ texts, interface: page, desktop }) {
  const lines = [...page, ...desktop].map(({ name, version, licence, text }) => `${name} ${version}: ${licence || 'no licence named'}${text < 0 ? '' : ` [${text + 1}]`}`);
  return `What this program is built from, each with its licence. The number names the text below.\n\n${lines.join('\n')}\n${texts.map((text, at) => `\n${'='.repeat(72)}\n[${at + 1}]\n\n${text}\n`).join('')}`;
}
