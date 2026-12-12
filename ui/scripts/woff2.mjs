// The WOFF2 of a TrueType face, as the build makes the Japanese measured
// faces' (#1124; src/fonts/woff2.ts): `node scripts/woff2.mjs <in.ttf>
// <out.woff2>`. The tests' WOFF2 faces in testdata/fonts are made with it.

import { randomBytes } from 'node:crypto';
import { existsSync } from 'node:fs';
import { mkdir, readFile, rename, rm, writeFile } from 'node:fs/promises';
import { dirname } from 'node:path';
import { brotliCompress, constants } from 'node:zlib';
import { encode } from '../src/fonts/woff2.ts';

/**
 * Brotli in its mode for fonts, with the largest window WOFF2 allows: at
 * its best (`quality` 11) by default, for what the application fetches,
 * made once, at the build; the development server asks for a fast one.
 * @param {Uint8Array} data
 * @param {number} [quality]
 * @returns {Promise<Uint8Array>}
 */
export function fontBrotli(data, quality = 11) {
  return new Promise((resolve, reject) =>
    brotliCompress(
      data,
      {
        params: {
          [constants.BROTLI_PARAM_MODE]: constants.BROTLI_MODE_FONT,
          [constants.BROTLI_PARAM_QUALITY]: quality,
          [constants.BROTLI_PARAM_LGWIN]: 24,
          [constants.BROTLI_PARAM_SIZE_HINT]: data.byteLength,
        },
      },
      (error, result) => (error ? reject(error) : resolve(new Uint8Array(result.buffer, result.byteOffset, result.byteLength))),
    ),
  );
}

/**
 * The WOFF2 of the TrueType file at `path`, its Brotli at `quality`.
 * @param {string} path
 * @param {number} [quality]
 */
export async function woff2Of(path, quality = 11) {
  return encode(new Uint8Array(await readFile(path)), (data) => fontBrotli(data, quality));
}

/**
 * The file at `kept`, made by `make` and kept there if it is not there yet:
 * written whole or not at all, since another build may read it meanwhile,
 * or make it at the same time (#1124). Each writes under a name of its own
 * and renames it into place; one that cannot because the other's is there
 * has it all the same.
 * @param {string} kept
 * @param {() => Promise<Uint8Array>} make
 * @returns {Promise<Uint8Array>}
 */
export async function keptOnce(kept, make) {
  try {
    return new Uint8Array(await readFile(kept));
  } catch {
    // Not made yet.
  }
  const bytes = await make();
  await mkdir(dirname(kept), { recursive: true });
  const part = `${kept}.${process.pid}.${randomBytes(6).toString('hex')}.part`;
  await writeFile(part, bytes);
  try {
    await rename(part, kept);
  } catch (error) {
    await rm(part, { force: true });
    if (!existsSync(kept)) throw error;
  }
  return bytes;
}

if (process.argv[1]?.replaceAll('\\', '/').endsWith('/scripts/woff2.mjs')) {
  const [from, to] = process.argv.slice(2);
  if (!from || !to) {
    console.error('usage: node scripts/woff2.mjs <in.ttf> <out.woff2>');
    process.exit(2);
  }
  await writeFile(to, await woff2Of(from));
}
