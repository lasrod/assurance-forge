import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { brotliCompressSync, brotliDecompressSync, constants } from 'node:zlib';
import { describe, expect, it } from 'vitest';
import { base128, encode, tables } from './woff2';

const face = new Uint8Array(readFileSync(resolve(__dirname, '../../../testdata/fonts/AFTestSansJP-Regular.ttf')));
// A quick Brotli: what is tested is the file around it.
const brotli = (data: Uint8Array) => new Uint8Array(brotliCompressSync(data, { params: { [constants.BROTLI_PARAM_MODE]: constants.BROTLI_MODE_FONT, [constants.BROTLI_PARAM_QUALITY]: 4 } }));

/** A WOFF2 file read back as the core reads it (crates/af-layout/src/woff2.rs): its tags, transforms and tables. */
function read(woff2: Uint8Array) {
  const view = new DataView(woff2.buffer, woff2.byteOffset, woff2.byteLength);
  const count = view.getUint16(12);
  let at = 48;
  const entries: Array<{ tag: string; transform: number; length: number }> = [];
  for (let index = 0; index < count; index += 1) {
    const flags = woff2[at];
    expect(flags & 0x3f).toBe(0x3f);
    const tag = String.fromCharCode(...woff2.subarray(at + 1, at + 5));
    at += 5;
    let length = 0;
    for (;;) {
      const byte = woff2[at];
      at += 1;
      length = length * 128 + (byte & 0x7f);
      if ((byte & 0x80) === 0) break;
    }
    entries.push({ tag, transform: flags >> 6, length });
  }
  const stream = brotliDecompressSync(woff2.subarray(at, at + view.getUint32(20)));
  let offset = 0;
  const data = new Map<string, Uint8Array>();
  for (const entry of entries) {
    data.set(entry.tag, new Uint8Array(stream.subarray(offset, offset + entry.length)));
    offset += entry.length;
  }
  expect(offset).toBe(stream.byteLength);
  return { view, entries, data };
}

describe('a face as WOFF2 (#1124)', () => {
  it('holds every table of the TrueType file as it is, none transformed', async () => {
    const woff2 = await encode(face, brotli);
    const { view, entries, data } = read(woff2);
    expect(String.fromCharCode(...woff2.subarray(0, 4))).toBe('wOF2');
    expect(view.getUint32(4)).toBe(0x00010000);
    expect(view.getUint32(8)).toBe(woff2.byteLength);
    expect(woff2.byteLength % 4).toBe(0);
    const original = tables(face).tables;
    expect(entries.map((entry) => entry.tag).sort()).toEqual(original.map((table) => table.tag).sort());
    // Byte for byte, compared as bytes: `toEqual` walks a typed array
    // element by element, over a second on the 700 KB face and over the
    // test's 5 s under coverage on a busy runner (#1377).
    for (const table of original) expect(Buffer.compare(data.get(table.tag) ?? new Uint8Array(), table.data), table.tag).toBe(0);
    // glyf and loca with their null transform, loca straight after glyf; every other table at 0.
    const glyf = entries.findIndex((entry) => entry.tag === 'glyf');
    expect(entries[glyf + 1].tag).toBe('loca');
    for (const entry of entries) expect(entry.transform).toBe(entry.tag === 'glyf' || entry.tag === 'loca' ? 3 : 0);
    expect(woff2.byteLength).toBeLessThan(face.byteLength / 2);
  });

  it('writes lengths seven bits a byte, the first the highest', () => {
    expect(base128(63)).toEqual([63]);
    expect(base128(128)).toEqual([0x81, 0x00]);
    expect(base128(0x1234)).toEqual([0xa4, 0x34]);
    expect(base128(5_707_624)).toEqual([0x82, 0xdc, 0xae, 0x68]);
  });

  it('refuses what is not a TrueType or OpenType file', async () => {
    await expect(encode(new TextEncoder().encode('wOF2 is not a face'), brotli)).rejects.toThrow('woff2');
  });
});
