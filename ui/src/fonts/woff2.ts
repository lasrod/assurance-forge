// A TrueType face as WOFF2 (W3C, WOFF File Format 2.0), for the build
// (#1124): the web application fetches the two Japanese measured faces as
// WOFF2, which the core reads back into the very tables of the TrueType file
// (crates/af-layout/src/woff2.rs) and the canvas draws with. Every table is
// stored as it is, glyf and loca with their null transform (3), in one
// Brotli stream, as af-export's WOFF2 (crates/af-export/src/woff2.rs)
// writes its subsets: the tables a browser and the core read are the
// face's own, byte for byte.
//
// The Brotli is the caller's, so this runs where the build does
// (vite.config.ts gives Node's zlib) and imports nothing.

/** Compresses `data` with Brotli, in its mode for fonts. */
export type Brotli = (data: Uint8Array) => Uint8Array | Promise<Uint8Array>;

/** One table of a TrueType file: its tag and its bytes. */
export interface Table {
  tag: string;
  data: Uint8Array;
}

/** The tables of the TrueType or OpenType file `ttf`, in the order its directory lists them. */
export function tables(ttf: Uint8Array): { flavor: number; tables: Table[] } {
  const view = new DataView(ttf.buffer, ttf.byteOffset, ttf.byteLength);
  if (ttf.byteLength < 12) throw new Error('woff2: not a font file');
  const flavor = view.getUint32(0);
  if (flavor !== 0x00010000 && flavor !== 0x4f54544f) throw new Error('woff2: not a TrueType or OpenType file');
  const count = view.getUint16(4);
  const read: Table[] = [];
  for (let index = 0; index < count; index += 1) {
    const at = 12 + 16 * index;
    if (at + 16 > ttf.byteLength) throw new Error('woff2: the table directory is cut short');
    const tag = String.fromCharCode(ttf[at], ttf[at + 1], ttf[at + 2], ttf[at + 3]);
    const offset = view.getUint32(at + 8);
    const length = view.getUint32(at + 12);
    if (offset + length > ttf.byteLength) throw new Error(`woff2: the table ${tag} is cut short`);
    read.push({ tag, data: ttf.subarray(offset, offset + length) });
  }
  return { flavor, tables: read };
}

/** `value` as a UIntBase128: seven bits a byte, the first the highest, each but the last with its top bit set. */
export function base128(value: number): number[] {
  const bytes = [value & 0x7f];
  let rest = Math.floor(value / 128);
  while (rest > 0) {
    bytes.unshift((rest & 0x7f) | 0x80);
    rest = Math.floor(rest / 128);
  }
  return bytes;
}

/** The TrueType file `ttf` as WOFF2, its tables compressed with `brotli`. */
export async function encode(ttf: Uint8Array, brotli: Brotli): Promise<Uint8Array> {
  const { flavor, tables: read } = tables(ttf);
  // In tag order, with loca straight after glyf, as the format asks of the two.
  const sorted = read.filter((table) => table.tag !== 'loca').sort((a, b) => (a.tag < b.tag ? -1 : a.tag > b.tag ? 1 : 0));
  const loca = read.find((table) => table.tag === 'loca');
  const glyf = sorted.findIndex((table) => table.tag === 'glyf');
  if (loca && glyf >= 0) sorted.splice(glyf + 1, 0, loca);
  const directory: number[] = [];
  let streamLength = 0;
  for (const table of sorted) {
    // An arbitrary tag follows; glyf and loca have no transform at 3, every other table at 0.
    const transform = table.tag === 'glyf' || table.tag === 'loca' ? 3 : 0;
    directory.push(0x3f | (transform << 6));
    for (let index = 0; index < 4; index += 1) directory.push(table.tag.charCodeAt(index));
    directory.push(...base128(table.data.byteLength));
    streamLength += table.data.byteLength;
  }
  const stream = new Uint8Array(streamLength);
  let at = 0;
  for (const table of sorted) {
    stream.set(table.data, at);
    at += table.data.byteLength;
  }
  const compressed = await brotli(stream);
  const sfntSize = 12 + 16 * sorted.length + sorted.reduce((sum, table) => sum + Math.ceil(table.data.byteLength / 4) * 4, 0);
  const length = Math.ceil((48 + directory.length + compressed.byteLength) / 4) * 4;
  const out = new Uint8Array(length);
  const view = new DataView(out.buffer);
  out.set([0x77, 0x4f, 0x46, 0x32], 0); // wOF2
  view.setUint32(4, flavor);
  view.setUint32(8, length);
  view.setUint16(12, sorted.length);
  view.setUint32(16, sfntSize);
  view.setUint32(20, compressed.byteLength);
  // Version 1.0; no metadata, no private data.
  view.setUint16(24, 1);
  out.set(directory, 48);
  out.set(compressed, 48 + directory.length);
  return out;
}
