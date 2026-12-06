// IBM Plex for the website's files (X6 of docs/roadmap/diagram-export.md,
// DX19): the five faces the layout measures with, taken from IBM's own npm
// packages and checked by hash, so the website's diagrams are drawn with the
// faces the application draws with and nothing of DATUM enters the build.
//
// The packages carry each complete face as WOFF 1, which is the TrueType
// tables IBM built, each compressed with zlib. Decoding it gives back that
// TrueType file; its SHA-256 is the one testdata/fonts/README.md records for
// the faces DATUM measures with. plex.json pins each package by its npm
// integrity and each face by that SHA-256; a file that does not match is
// refused, whether fetched, cached or handed in.

import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { gunzipSync, inflateSync } from 'node:zlib';

/** The pins: plex.json beside this file. */
export function readPins(path = new URL('./plex.json', import.meta.url)) {
  return JSON.parse(readFileSync(path, 'utf8'));
}

/** The faces of `pins`, in the order the core takes them (af_layout::Fonts::new). */
export function facesOf(pins) {
  return pins.packages.flatMap((pkg) => pkg.faces.map((face) => ({ ...face, package: pkg.name, version: pkg.version })));
}

/** `bytes` as npm writes an integrity: `sha512-` and the digest in base64. */
export function integrityOf(bytes) {
  return `sha512-${createHash('sha512').update(bytes).digest('base64')}`;
}

export function sha256(bytes) {
  return createHash('sha256').update(bytes).digest('hex');
}

/** Refuses `bytes` unless their SHA-256 is `expected`. */
export function checkFace(bytes, expected, label) {
  const got = sha256(bytes);
  if (got !== expected) throw new Error(`${label}: SHA-256 ${got}, but plex.json pins ${expected}. Not IBM's face as pinned: refused.`);
  return bytes;
}

/** Refuses `bytes` unless their npm integrity is `expected`. */
export function checkTarball(bytes, expected, label) {
  const got = integrityOf(bytes);
  if (got !== expected) throw new Error(`${label}: integrity ${got}, but plex.json pins ${expected}: refused.`);
  return bytes;
}

/**
 * The files named in `wanted` from a gzipped tar, by their paths in it. Only
 * regular files are read; a pax or GNU long name applies to the entry after it.
 */
export function untar(tgz, wanted) {
  const tar = gunzipSync(tgz);
  const found = new Map();
  const text = (at, length) => {
    const field = tar.subarray(at, at + length);
    const end = field.indexOf(0);
    return field.toString('utf8', 0, end === -1 ? length : end);
  };
  let longName = null;
  for (let at = 0; at + 512 <= tar.length; ) {
    if (tar.subarray(at, at + 512).every((byte) => byte === 0)) break;
    const size = parseInt(text(at + 124, 12).trim() || '0', 8);
    if (!Number.isSafeInteger(size) || size < 0) throw new Error('A tar entry has no size.');
    const type = String.fromCharCode(tar[at + 156] || 48);
    const prefix = text(at + 345, 155);
    const name = longName ?? (prefix ? `${prefix}/${text(at, 100)}` : text(at, 100));
    const body = tar.subarray(at + 512, at + 512 + size);
    if (body.length !== size) throw new Error(`${name}: the tar ends inside it.`);
    longName = null;
    if (type === 'x') {
      const path = /(?:^|\n)\d+ path=([^\n]*)\n/.exec(body.toString('utf8'));
      longName = path ? path[1] : null;
    } else if (type === 'L') {
      longName = body.toString('utf8').replace(/\0.*$/s, '');
    } else if ((type === '0' || type === '\0') && wanted.has(name)) {
      found.set(name, Buffer.from(body));
    }
    at += 512 + Math.ceil(size / 512) * 512;
  }
  return found;
}

/**
 * The TrueType (sfnt) file a WOFF 1 file was made from (WOFF 1.0, section
 * 5): the table directory in tag order, as WOFF holds it; each table
 * decompressed and placed in the order WOFF holds the data, padded to four
 * bytes; the header's search fields computed from the number of tables.
 */
export function woffToSfnt(woff, label = 'WOFF') {
  if (woff.length < 44 || woff.toString('latin1', 0, 4) !== 'wOFF') throw new Error(`${label}: not WOFF 1.`);
  if (woff.readUInt32BE(8) !== woff.length) throw new Error(`${label}: its length is not its header's.`);
  const flavor = woff.readUInt32BE(4);
  const count = woff.readUInt16BE(12);
  const total = woff.readUInt32BE(16);
  if (count === 0 || 44 + count * 20 > woff.length) throw new Error(`${label}: no table directory.`);
  const tables = [];
  for (let i = 0; i < count; i += 1) {
    const at = 44 + i * 20;
    const tag = woff.toString('latin1', at, at + 4);
    const offset = woff.readUInt32BE(at + 4);
    const compressed = woff.readUInt32BE(at + 8);
    const length = woff.readUInt32BE(at + 12);
    const checksum = woff.readUInt32BE(at + 16);
    if (offset + compressed > woff.length) throw new Error(`${label}: ${tag} lies outside the file.`);
    const raw = woff.subarray(offset, offset + compressed);
    const data = compressed < length ? inflateSync(raw) : Buffer.from(raw);
    if (data.length !== length) throw new Error(`${label}: ${tag} is ${data.length} bytes, not ${length}.`);
    tables.push({ tag, offset, checksum, data });
  }
  const pad = (n) => (n + 3) & ~3;
  const selector = Math.floor(Math.log2(count));
  const range = 2 ** selector * 16;
  let cursor = 12 + count * 16;
  const placed = new Map();
  for (const table of [...tables].sort((a, b) => a.offset - b.offset)) {
    placed.set(table.tag, cursor);
    cursor += pad(table.data.length);
  }
  if (cursor !== total) throw new Error(`${label}: decodes to ${cursor} bytes, not the ${total} its header says.`);
  const sfnt = Buffer.alloc(cursor);
  sfnt.writeUInt32BE(flavor, 0);
  sfnt.writeUInt16BE(count, 4);
  sfnt.writeUInt16BE(range, 6);
  sfnt.writeUInt16BE(selector, 8);
  sfnt.writeUInt16BE(count * 16 - range, 10);
  tables.forEach((table, i) => {
    const at = 12 + i * 16;
    sfnt.write(table.tag, at, 'latin1');
    sfnt.writeUInt32BE(table.checksum, at + 4);
    sfnt.writeUInt32BE(placed.get(table.tag), at + 8);
    sfnt.writeUInt32BE(table.data.length, at + 12);
    table.data.copy(sfnt, placed.get(table.tag));
  });
  // The packages leave out tables the TrueType release has (DSIG, meta), so
  // head's checkSumAdjustment is set again for this file, as the OpenType
  // specification defines it: 0xB1B0AFBA less the sum of the whole file,
  // taken with the adjustment zero. A table's own checksum leaves it out.
  const head = placed.get('head');
  if (head === undefined) throw new Error(`${label}: no head table.`);
  sfnt.writeUInt32BE(0, head + 8);
  sfnt.writeUInt32BE((0xb1b0afba - sum32(sfnt)) >>> 0, head + 8);
  return sfnt;
}

/** The sum of `bytes` as big-endian 32-bit words, modulo 2^32 (the file's length is a multiple of four). */
function sum32(bytes) {
  let sum = 0;
  for (let i = 0; i + 4 <= bytes.length; i += 4) sum = (sum + bytes.readUInt32BE(i)) >>> 0;
  return sum;
}

/** The faces of one package's tarball, each decoded and checked: file name to bytes. */
export function facesFromTarball(pkg, tgz) {
  checkTarball(tgz, pkg.integrity, `${pkg.name} ${pkg.version}`);
  const woffs = untar(tgz, new Set(pkg.faces.map((face) => face.woff)));
  return new Map(
    pkg.faces.map((face) => {
      const woff = woffs.get(face.woff);
      if (!woff) throw new Error(`${pkg.name} ${pkg.version}: no ${face.woff}.`);
      return [face.file, checkFace(woffToSfnt(woff, face.woff), face.sha256, `${face.file} (${pkg.name} ${pkg.version})`)];
    }),
  );
}

/**
 * Where `pkg` is fetched from: IBM's package on the npm registry, by its name
 * and version. A pin naming another package or any other address is refused,
 * so the command fetches from nowhere else, whatever plex.json says.
 */
export function tarballOf(pkg) {
  const label = `${pkg.name} ${pkg.version}`;
  if (!/^@ibm\/[a-z0-9-]+$/.test(pkg.name) || !/^\d+\.\d+\.\d+$/.test(pkg.version)) throw new Error(`${label}: not an IBM package at a version: refused.`);
  const url = `https://registry.npmjs.org/${pkg.name}/-/${pkg.name.slice('@ibm/'.length)}-${pkg.version}.tgz`;
  if (pkg.tarball !== url) throw new Error(`${label}: plex.json gives ${pkg.tarball}, not IBM's package on npm (${url}): refused.`);
  return url;
}

/**
 * A folder holding the five faces, each checked by its SHA-256: `given`, a
 * folder of them (DATUM's measured faces are the same files); else `cache`,
 * filled from IBM's packages where a face is missing or not as pinned.
 */
export async function plexFaces({ pins = readPins(), given = null, cache, fetchBytes = fetchTarball, log = () => {} }) {
  if (given) {
    for (const face of facesOf(pins)) checkFace(readFileSync(join(given, face.file)), face.sha256, join(given, face.file));
    return given;
  }
  mkdirSync(cache, { recursive: true });
  const kept = (face) => {
    const path = join(cache, face.file);
    return existsSync(path) && sha256(readFileSync(path)) === face.sha256;
  };
  for (const pkg of pins.packages) {
    if (pkg.faces.every(kept)) continue;
    const url = tarballOf(pkg);
    log(`Fetching ${pkg.name} ${pkg.version} from ${url}`);
    for (const [file, bytes] of facesFromTarball(pkg, await fetchBytes(url))) {
      // Written aside and moved, so a face cut short is never taken for one.
      writeFileSync(join(cache, `${file}.part`), bytes);
      renameSync(join(cache, `${file}.part`), join(cache, file));
    }
  }
  for (const face of facesOf(pins)) checkFace(readFileSync(join(cache, face.file)), face.sha256, join(cache, face.file));
  return cache;
}

async function fetchTarball(url) {
  const response = await fetch(url);
  if (!response.ok) throw new Error(`${url}: ${response.status} ${response.statusText}`);
  return Buffer.from(await response.arrayBuffer());
}
