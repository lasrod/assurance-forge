// The two programs wasm-pack runs on what is shipped, wasm-bindgen's command
// and wasm-opt: each at the version named here, taken in only when its
// archive has the SHA-256 written here (#1726). wasm-pack would download
// both by itself with no checksum, but takes the ones it finds on PATH first,
// where wasm.mjs puts these, and forbids it to install any other.
//
// Kept under node_modules/.cache, so that they are downloaded once.
//
// wasm-bindgen's version is the crate's in Cargo.lock: when that moves,
// move it here with the digests of its release's files
//   gh api repos/wasm-bindgen/wasm-bindgen/releases/tags/<version> \
//     --jq '.assets[] | "\(.name) \(.digest)"'

import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const ui = dirname(dirname(fileURLToPath(import.meta.url)));
const CACHE = join(ui, 'node_modules', '.cache', 'wasm-tools');

const BINDGEN = '0.2.130';
/** The one wasm-pack 0.15.0 downloads: a later one is a change of what is shipped. */
const BINARYEN = '117';

const bindgen = (target) => ({
  url: `https://github.com/wasm-bindgen/wasm-bindgen/releases/download/${BINDGEN}/wasm-bindgen-${BINDGEN}-${target}.tar.gz`,
  bin: `wasm-bindgen-${BINDGEN}-${target}`,
  program: 'wasm-bindgen',
});
const binaryen = (target) => ({
  url: `https://github.com/WebAssembly/binaryen/releases/download/version_${BINARYEN}/binaryen-version_${BINARYEN}-${target}.tar.gz`,
  bin: `binaryen-version_${BINARYEN}/bin`,
  program: 'wasm-opt',
});

/** By Node's `platform-arch`: each archive, its SHA-256, the folder in it that holds the program, and the program. */
export const TOOLS = {
  'win32-x64': [
    { ...bindgen('x86_64-pc-windows-msvc'), sha256: '844d23f1b56097549b936dd2e0d561fadebc1e8c9e985d5068b6b919654104ad' },
    { ...binaryen('x86_64-windows'), sha256: 'b09f260176483bd30194303ccb15ac81c2247e4e566894f9d931e4313cb36d58' },
  ],
  'darwin-arm64': [
    { ...bindgen('aarch64-apple-darwin'), sha256: 'b90ddb9357f584b1af897d58ad77e4cce2b48fc17e2a967bc249a87f72809444' },
    { ...binaryen('arm64-macos'), sha256: 'f2d962ff294b38ea3cfbbae8f6c728089d9375a57bac9a1880eb86779d6d3a84' },
  ],
  'darwin-x64': [
    { ...bindgen('x86_64-apple-darwin'), sha256: 'eb209c115b7cb95832423c1aa3f4d06d6c53f63ef74fc4b6fb79ef0b2eea5f10' },
    { ...binaryen('x86_64-macos'), sha256: 'c0be7b448888f2c851a853ca19299b09d42cac8c3090c716d14cc8ec3c0ac849' },
  ],
  'linux-x64': [
    { ...bindgen('x86_64-unknown-linux-musl'), sha256: '9687f3bb551b9f66f37ed32a40d7913a00f7962db653054e56857bc306c3227f' },
    { ...binaryen('x86_64-linux'), sha256: '3dc677006555b355ea2da5e82602065a161d5e83eaefd3f759afa00b96e83212' },
  ],
  'linux-arm64': [
    { ...bindgen('aarch64-unknown-linux-musl'), sha256: '99ffc93ce80081b91632e2b539b782821a8f3439ab0fddc645287462b2f55d3d' },
    { ...binaryen('aarch64-linux'), sha256: 'ad560204426015a815faa45693c83bef7d58677d38a39422c272a30ba4b6da2a' },
  ],
};

/** The version of the wasm-bindgen crate that Cargo.lock's text has. */
export function lockedBindgen(lock) {
  return /^name = "wasm-bindgen"\r?\nversion = "([^"]+)"/m.exec(lock)?.[1];
}

/** Refuses a Cargo.lock whose wasm-bindgen is not the one named here: wasm-pack would download the command it needs unchecked. */
export function checkBindgen(lock) {
  const locked = lockedBindgen(lock);
  if (locked !== BINDGEN) throw new Error(`Cargo.lock has wasm-bindgen ${locked}, ui/scripts/wasm-tools.mjs ${BINDGEN}: move the version and its digests there too`);
}

const pause = (seconds) => new Promise((done) => setTimeout(done, seconds * 1000));

/** What `url` holds, asked for again when the server is away. */
async function download(url, fetched = fetch) {
  for (let attempt = 1; ; attempt += 1) {
    try {
      const answer = await fetched(url);
      if (answer.ok) return Buffer.from(await answer.arrayBuffer());
      throw new Error(`${url} answered ${answer.status}`);
    } catch (error) {
      if (attempt === 4) throw error;
      await pause(attempt * 5);
    }
  }
}

/** The archive's folder that holds the program, from the cache or downloaded, checked and unpacked. */
export async function tool({ url, sha256, bin, program }, cache = CACHE, fetched = fetch) {
  const kept = join(cache, sha256);
  const whole = (folder) => existsSync(join(folder, bin, program)) || existsSync(join(folder, bin, `${program}.exe`));
  if (whole(kept)) return join(kept, bin);
  // One that lost its program, as to a virus scanner, is fetched again.
  rmSync(kept, { recursive: true, force: true });
  const archive = await download(url, fetched);
  const found = createHash('sha256').update(archive).digest('hex');
  if (found !== sha256) throw new Error(`${url} has the SHA-256 ${found}, not ${sha256}: it is not used`);
  mkdirSync(cache, { recursive: true });
  // Unpacked beside its place and then moved there: what is in the cache is whole.
  const fresh = mkdtempSync(join(cache, 'new-'));
  try {
    writeFileSync(join(fresh, 'archive.tar.gz'), archive);
    // By its bare name in its own folder: GNU's tar takes `C:` for a host.
    const { status, error, stderr } = spawnSync('tar', ['-xzf', 'archive.tar.gz'], { cwd: fresh, encoding: 'utf8' });
    if (error || status !== 0) throw new Error(`tar could not unpack ${url}: ${error?.message ?? stderr}`);
    rmSync(join(fresh, 'archive.tar.gz'));
    if (!whole(fresh)) throw new Error(`${url} has no ${bin}/${program}`);
    for (let attempt = 1; !whole(kept); attempt += 1) {
      // Another build may put it there meanwhile; and on Windows a virus
      // scanner holds what was just unpacked for a moment.
      try {
        renameSync(fresh, kept);
      } catch (moved) {
        if (attempt === 10) throw moved;
        await pause(0.5);
      }
    }
  } finally {
    rmSync(fresh, { recursive: true, force: true });
  }
  return join(kept, bin);
}

/** The folders of both programs, for the front of PATH. */
export async function wasmTools() {
  checkBindgen(readFileSync(join(ui, '..', 'Cargo.lock'), 'utf8'));
  const system = `${process.platform}-${process.arch}`;
  if (!Object.hasOwn(TOOLS, system)) throw new Error(`ui/scripts/wasm-tools.mjs names no wasm-bindgen and wasm-opt for ${system}`);
  return Promise.all(TOOLS[system].map((one) => tool(one)));
}
