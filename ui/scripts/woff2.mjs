// The WOFF2 of a TrueType face, as the build makes the Japanese measured
// faces' (#1124; src/fonts/woff2.ts): `node scripts/woff2.mjs <in.ttf>
// <out.woff2>`. The tests' WOFF2 faces in testdata/fonts are made with it.

import { readFile, writeFile } from 'node:fs/promises';
import { brotliCompress, constants } from 'node:zlib';
import { encode } from '../src/fonts/woff2.ts';

/**
 * Brotli at its best, in its mode for fonts, with the largest window WOFF2
 * allows: what the application fetches is made once, at the build.
 * @param {Uint8Array} data
 * @returns {Promise<Uint8Array>}
 */
export function fontBrotli(data) {
  return new Promise((resolve, reject) =>
    brotliCompress(
      data,
      {
        params: {
          [constants.BROTLI_PARAM_MODE]: constants.BROTLI_MODE_FONT,
          [constants.BROTLI_PARAM_QUALITY]: 11,
          [constants.BROTLI_PARAM_LGWIN]: 24,
          [constants.BROTLI_PARAM_SIZE_HINT]: data.byteLength,
        },
      },
      (error, result) => (error ? reject(error) : resolve(new Uint8Array(result.buffer, result.byteOffset, result.byteLength))),
    ),
  );
}

/**
 * The WOFF2 of the TrueType file at `path`.
 * @param {string} path
 */
export async function woff2Of(path) {
  return encode(new Uint8Array(await readFile(path)), fontBrotli);
}

if (process.argv[1]?.replaceAll('\\', '/').endsWith('/scripts/woff2.mjs')) {
  const [from, to] = process.argv.slice(2);
  if (!from || !to) {
    console.error('usage: node scripts/woff2.mjs <in.ttf> <out.woff2>');
    process.exit(2);
  }
  await writeFile(to, await woff2Of(from));
}
