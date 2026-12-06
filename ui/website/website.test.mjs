// The website's files (X6): the pieces of the command, run with Node's own
// test runner and nothing installed (`node --test ui/website/`), as CI runs
// them before the command.

import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { describe, it } from 'node:test';
import { deflateSync, gzipSync } from 'node:zlib';

import { CASES, differences, filesIn, options, replaceWith } from './files.mjs';
import { checkFace, checkTarball, facesOf, integrityOf, plexFaces, readPins, sha256, tarballOf, untar, woffToSfnt } from './plex.mjs';
import { FORMS } from './viewer.mjs';

const here = (path) => new URL(path, import.meta.url);

/** The sum of `bytes` as big-endian 32-bit words. */
function sum32(bytes) {
  const padded = Buffer.concat([bytes, Buffer.alloc((4 - (bytes.length % 4)) % 4)]);
  let sum = 0;
  for (let i = 0; i < padded.length; i += 4) sum = (sum + padded.readUInt32BE(i)) >>> 0;
  return sum;
}

/** A small TrueType file as a font tool writes one: tables in tag order, head's adjustment set. */
function sfnt(tables) {
  const tags = Object.keys(tables).sort();
  const pad = (n) => (n + 3) & ~3;
  let cursor = 12 + tags.length * 16;
  const placed = tags.map((tag) => {
    const at = cursor;
    cursor += pad(tables[tag].length);
    return at;
  });
  const file = Buffer.alloc(cursor);
  const selector = Math.floor(Math.log2(tags.length));
  file.writeUInt32BE(0x00010000, 0);
  file.writeUInt16BE(tags.length, 4);
  file.writeUInt16BE(2 ** selector * 16, 6);
  file.writeUInt16BE(selector, 8);
  file.writeUInt16BE(tags.length * 16 - 2 ** selector * 16, 10);
  tags.forEach((tag, i) => {
    const data = tables[tag];
    file.write(tag, 12 + i * 16, 'latin1');
    file.writeUInt32BE(sum32(data), 12 + i * 16 + 4);
    file.writeUInt32BE(placed[i], 12 + i * 16 + 8);
    file.writeUInt32BE(data.length, 12 + i * 16 + 12);
    data.copy(file, placed[i]);
  });
  const head = placed[tags.indexOf('head')];
  file.writeUInt32BE((0xb1b0afba - sum32(file)) >>> 0, head + 8);
  return file;
}

/** `font` as WOFF 1: each table compressed where that makes it smaller, the data in the font's order. */
function woff(font, extra = {}) {
  const count = font.readUInt16BE(4);
  const entries = [];
  for (let i = 0; i < count; i += 1) {
    const at = 12 + i * 16;
    const tag = font.toString('latin1', at, at + 4);
    const data = font.subarray(font.readUInt32BE(at + 8), font.readUInt32BE(at + 8) + font.readUInt32BE(at + 12));
    const packed = deflateSync(data);
    entries.push({ tag, checksum: font.readUInt32BE(at + 4), length: data.length, stored: packed.length < data.length ? packed : data });
  }
  let cursor = 44 + count * 20;
  const offsets = entries.map((entry) => {
    const at = cursor;
    cursor += (entry.stored.length + 3) & ~3;
    return at;
  });
  const file = Buffer.alloc(cursor);
  file.write('wOFF', 0, 'latin1');
  file.writeUInt32BE(0x00010000, 4);
  file.writeUInt32BE(extra.length ?? cursor, 8);
  file.writeUInt16BE(count, 12);
  file.writeUInt32BE(extra.total ?? font.length, 16);
  entries.forEach((entry, i) => {
    const at = 44 + i * 20;
    file.write(entry.tag, at, 'latin1');
    file.writeUInt32BE(offsets[i], at + 4);
    file.writeUInt32BE(entry.stored.length, at + 8);
    file.writeUInt32BE(entry.length, at + 12);
    file.writeUInt32BE(entry.checksum, at + 16);
    entry.stored.copy(file, offsets[i]);
  });
  return file;
}

/** A gzipped tar of `files` (path to bytes), with a pax header naming a long path. */
function tgz(files) {
  const blocks = [];
  const header = (name, size, type) => {
    const block = Buffer.alloc(512);
    block.write(name.slice(0, 99), 0, 'utf8');
    block.write('0000644\0', 100);
    block.write(`${size.toString(8).padStart(11, '0')}\0`, 124);
    block.write(type, 156);
    block.write('ustar\0', 257);
    return block;
  };
  const body = (bytes) => Buffer.concat([bytes, Buffer.alloc((512 - (bytes.length % 512)) % 512)]);
  for (const [path, bytes] of Object.entries(files)) {
    if (path.length > 99) {
      const record = (text) => {
        let length = text.length + 3;
        while (`${length} ${text}\n`.length !== length) length = `${length} ${text}\n`.length;
        return `${length} ${text}\n`;
      };
      const pax = Buffer.from(record(`path=${path}`));
      blocks.push(header('PaxHeader', pax.length, 'x'), body(pax));
    }
    blocks.push(header(path, bytes.length, '0'), body(bytes));
  }
  blocks.push(Buffer.alloc(1024));
  return gzipSync(Buffer.concat(blocks));
}

const head = () => {
  const table = Buffer.alloc(54, 7);
  table.writeUInt32BE(0, 8);
  return table;
};
const font = sfnt({ head: head(), glyf: Buffer.alloc(300, 1), cmap: Buffer.from('a small table'), 'cvt ': Buffer.from([1, 2, 3]) });

describe('WOFF 1 decoded', () => {
  it('gives back the TrueType file it was made from, its head adjustment for that file', () => {
    assert.ok(woffToSfnt(woff(font)).equals(font));
  });

  it('refuses what is not WOFF 1, or not whole', () => {
    assert.throws(() => woffToSfnt(Buffer.from('wOF2 and more bytes than a header needs, to forty-four')), /not WOFF 1/);
    const whole = woff(font);
    assert.throws(() => woffToSfnt(whole.subarray(0, whole.length - 4)), /length/);
    assert.throws(() => woffToSfnt(woff(font, { total: font.length + 4 })), /decodes to/);
  });
});

describe('The tar of a package', () => {
  it('gives the files asked for, by their paths, a long path through its pax header', () => {
    const long = `package/${'deep/'.repeat(30)}face.woff`;
    const found = untar(tgz({ 'package/a.woff': Buffer.from('A'), 'package/b.txt': Buffer.from('B'), [long]: Buffer.from('long') }), new Set(['package/a.woff', long]));
    assert.deepEqual([...found.keys()].sort(), [long, 'package/a.woff'].sort());
    assert.equal(found.get('package/a.woff').toString(), 'A');
    assert.equal(found.get(long).toString(), 'long');
  });
});

describe('IBM Plex, checked by hash', () => {
  const tarball = tgz({ 'package/fonts/A.woff': woff(font) });
  const pins = (changes = {}) => ({
    packages: [
      {
        name: '@ibm/plex-test',
        version: '1.0.0',
        tarball: changes.tarball ?? 'https://registry.npmjs.org/@ibm/plex-test/-/plex-test-1.0.0.tgz',
        integrity: changes.integrity ?? integrityOf(tarball),
        faces: [{ file: 'A.ttf', woff: 'package/fonts/A.woff', sha256: changes.sha256 ?? sha256(font) }],
      },
    ],
  });
  const scratch = () => mkdtempSync(join(tmpdir(), 'af-plex-test-'));

  it('fetches a package once, decodes its faces and keeps them', async () => {
    const cache = scratch();
    try {
      let fetched = 0;
      const fetchBytes = async () => {
        fetched += 1;
        return tarball;
      };
      assert.equal(await plexFaces({ pins: pins(), cache, fetchBytes }), cache);
      assert.ok(readFileSync(join(cache, 'A.ttf')).equals(font));
      await plexFaces({ pins: pins(), cache, fetchBytes });
      assert.equal(fetched, 1, 'a face kept as pinned is not fetched again');
    } finally {
      rmSync(cache, { recursive: true, force: true });
    }
  });

  it('refuses a face whose hash is not the one pinned', async () => {
    const cache = scratch();
    try {
      await assert.rejects(plexFaces({ pins: pins({ sha256: '0'.repeat(64) }), cache, fetchBytes: async () => tarball }), /A\.ttf .*SHA-256 .*refused/);
    } finally {
      rmSync(cache, { recursive: true, force: true });
    }
  });

  it('refuses a package whose integrity is not the one pinned', async () => {
    const cache = scratch();
    try {
      const other = tgz({ 'package/fonts/A.woff': woff(font), 'package/extra': Buffer.from('x') });
      await assert.rejects(plexFaces({ pins: pins(), cache, fetchBytes: async () => other }), /integrity .*refused/);
    } finally {
      rmSync(cache, { recursive: true, force: true });
    }
  });

  it('refuses a handed-in face that is not as pinned', async () => {
    const dir = scratch();
    try {
      writeFileSync(join(dir, 'A.ttf'), Buffer.from('not the face'));
      await assert.rejects(plexFaces({ pins: pins(), given: dir }), /SHA-256/);
      writeFileSync(join(dir, 'A.ttf'), font);
      assert.equal(await plexFaces({ pins: pins(), given: dir }), dir);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });

  it('fetches again a kept face that is not as pinned, and refuses it if the fetch is not either', async () => {
    const cache = scratch();
    try {
      writeFileSync(join(cache, 'A.ttf'), Buffer.from('a face cut short'));
      assert.equal(await plexFaces({ pins: pins(), cache, fetchBytes: async () => tarball }), cache);
      assert.ok(readFileSync(join(cache, 'A.ttf')).equals(font), 'replaced by the face pinned');
      writeFileSync(join(cache, 'A.ttf'), Buffer.from('a face cut short'));
      const other = tgz({ 'package/fonts/A.woff': woff(sfnt({ head: head(), glyf: Buffer.alloc(8, 2) })) });
      await assert.rejects(plexFaces({ pins: pins({ integrity: integrityOf(other) }), cache, fetchBytes: async () => other }), /A\.ttf .*SHA-256 .*refused/);
    } finally {
      rmSync(cache, { recursive: true, force: true });
    }
  });

  it("fetches only IBM's package on npm, whatever the pins give", async () => {
    const cache = scratch();
    try {
      const asked = [];
      const fetchBytes = async (url) => {
        asked.push(url);
        return tarball;
      };
      await assert.rejects(plexFaces({ pins: pins({ tarball: 'https://elsewhere.example/plex-test-1.0.0.tgz' }), cache, fetchBytes }), /not IBM's package on npm .*refused/);
      assert.deepEqual(asked, [], 'nothing fetched');
      assert.throws(() => tarballOf({ name: '@other/plex-test', version: '1.0.0', tarball: 'https://registry.npmjs.org/@other/plex-test/-/plex-test-1.0.0.tgz' }), /not an IBM package/);
      assert.throws(() => tarballOf({ name: '@ibm/plex-test', version: '1.0.0/../../x', tarball: '' }), /not an IBM package/);
      await plexFaces({ pins: pins(), cache, fetchBytes });
      assert.deepEqual(asked, ['https://registry.npmjs.org/@ibm/plex-test/-/plex-test-1.0.0.tgz']);
    } finally {
      rmSync(cache, { recursive: true, force: true });
    }
  });

  it('checks a hash and an integrity, and says what it found', () => {
    assert.throws(() => checkFace(Buffer.from('x'), sha256(Buffer.from('y')), 'face'), new RegExp(sha256(Buffer.from('x'))));
    assert.throws(() => checkTarball(Buffer.from('x'), integrityOf(Buffer.from('y')), 'pkg'), /integrity/);
    assert.ok(checkFace(font, sha256(font), 'face').equals(font));
  });
});

describe('plex.json', () => {
  const pins = readPins();

  it('pins the five faces the core takes, from IBM npm packages under the OFL', () => {
    assert.deepEqual(
      facesOf(pins).map((face) => face.file),
      ['IBMPlexSans-Regular.ttf', 'IBMPlexSans-SemiBold.ttf', 'IBMPlexSansJP-Regular.ttf', 'IBMPlexSansJP-SemiBold.ttf', 'IBMPlexMono-Regular.ttf'],
    );
    for (const pkg of pins.packages) {
      assert.match(pkg.name, /^@ibm\/plex-/);
      assert.equal(pkg.licence, 'OFL-1.1');
      assert.equal(tarballOf(pkg), pkg.tarball);
      assert.match(pkg.integrity, /^sha512-[A-Za-z0-9+/]{86}==$/);
    }
  });

  it('pins each face by the SHA-256 testdata/fonts/README.md records for it', () => {
    const readme = readFileSync(here('../../testdata/fonts/README.md'), 'utf8');
    for (const face of facesOf(pins)) {
      const row = new RegExp(`^\\| \`${face.file.replace('.', '\\.')}\` \\| \`([0-9a-f]{64})\` \\|$`, 'm').exec(readme);
      assert.ok(row, `${face.file} is in the README's table`);
      assert.equal(face.sha256, row[1], face.file);
    }
    // The test faces that are IBM's unchanged are the same files.
    for (const file of ['IBMPlexSans-Regular.ttf', 'IBMPlexSans-SemiBold.ttf', 'IBMPlexMono-Regular.ttf']) {
      const face = facesOf(pins).find((each) => each.file === file);
      assert.equal(sha256(readFileSync(here(`../../testdata/fonts/${file}`))), face.sha256, file);
    }
  });
});

describe('The build', () => {
  const lock = readFileSync(here('./pnpm-lock.yaml'), 'utf8');
  const version = (text, name) => new RegExp(`^  ${name}@([0-9][^:(]*):$`, 'm').exec(text)?.[1];

  it('installs nothing of DATUM', () => {
    assert.doesNotMatch(lock, /@assurance-forge|datum/i);
    assert.doesNotMatch(readFileSync(here('./package.json'), 'utf8'), /@assurance-forge|datum-/i);
  });

  it("builds the viewer with the interface's Vite, Rollup and esbuild, so the bytes are the application's", () => {
    const ui = readFileSync(here('../pnpm-lock.yaml'), 'utf8');
    for (const name of ['vite', 'rollup', 'esbuild']) {
      assert.ok(version(lock, name), `${name} is in the website's lockfile`);
      assert.equal(version(lock, name), version(ui, name), name);
    }
  });

  it('builds the forms the application exports', () => {
    assert.deepEqual(Object.keys(FORMS), ['page', 'kit']);
    for (const { entry, styles } of Object.values(FORMS)) {
      for (const file of [entry, ...styles]) assert.ok(readFileSync(here(`../${file}`)).length > 0, file);
    }
  });
});

describe('The command', () => {
  it('reads its options', () => {
    assert.deepEqual(options([]), { check: false, fonts: null, out: null });
    assert.deepEqual(options(['--check', '--fonts', 'f']), { check: true, fonts: 'f', out: null });
    assert.throws(() => options(['--fonts']), /needs a folder/);
    assert.throws(() => options(['--check', '--out', 'o']), /--check/);
    assert.throws(() => options(['--other']), /Unknown argument/);
  });

  it('runs on example cases that exist', () => {
    for (const file of CASES) assert.ok(readFileSync(here(`../../testdata/sacm/${file}`)).length > 0, file);
  });

  it('says each file made otherwise, missing or not made', () => {
    const made = new Map([
      ['a.js', Buffer.from('a')],
      ['b.json', Buffer.from('b')],
      ['c.woff2', Buffer.from('c')],
    ]);
    const committed = new Map([
      ['a.js', Buffer.from('a')],
      ['b.json', Buffer.from('B')],
      ['old.json', Buffer.from('o')],
    ]);
    assert.deepEqual(differences(made, made), []);
    assert.deepEqual(differences(committed, made), ['b.json: committed otherwise', 'c.woff2: not committed', 'old.json: committed, but not made']);
  });

  it('replaces what a folder holds with what is made, and only that', () => {
    const dir = mkdtempSync(join(tmpdir(), 'af-website-test-'));
    try {
      writeFileSync(join(dir, 'a.js'), 'old');
      writeFileSync(join(dir, 'gone.json'), 'no longer made');
      const made = new Map([
        ['a.js', Buffer.from('new')],
        ['b.json', Buffer.from('b')],
      ]);
      replaceWith(dir, made);
      assert.deepEqual(differences(filesIn(dir), made), []);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
});
