import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { deflateSync } from 'node:zlib';
import { argb, pixels } from './icons.mjs';

const read = (path) => readFileSync(new URL(`../../assets/${path}`, import.meta.url));

/** The chunks of an .icns, by type. */
function chunks(file) {
  const found = new Map();
  for (let at = 8; at < file.length; at += file.readUInt32BE(at + 4)) {
    found.set(file.toString('ascii', at, at + 4), file.subarray(at + 8, at + file.readUInt32BE(at + 4)));
  }
  return found;
}

/** The pixels of an ARGB drawing of `count` pixels, red, green, blue and alpha of each. */
function unpacked(bytes, count) {
  assert.equal(bytes.toString('ascii', 0, 4), 'ARGB');
  const out = [];
  for (let at = 4; at < bytes.length; ) {
    const first = bytes[at];
    if (first < 128) out.push(...bytes.subarray(at + 1, at + 2 + first));
    else out.push(...new Array(first - 125).fill(bytes[at + 1]));
    at += first < 128 ? first + 2 : 2;
  }
  assert.equal(out.length, count * 4, 'four channels, whole');
  return Buffer.from(Array.from({ length: count }, (_, pixel) => [1, 2, 3, 0].map((channel) => out[channel * count + pixel])).flat());
}

/** A PNG of `rgba`, each line under the filter `filters` gives it. */
function png(width, rgba, filters) {
  const row = width * 4;
  const lines = filters.map((filter, y) =>
    Buffer.from([
      filter,
      ...Array.from({ length: row }, (_, x) => {
        const at = (dx, dy) => (x - dx < 0 || y - dy < 0 ? 0 : rgba[(y - dy) * row + x - dx]);
        const [left, up, corner] = [at(4, 0), at(0, 1), at(4, 1)];
        const near = [left, up, corner].map((value) => Math.abs(left + up - corner - value));
        const paeth = near[0] <= near[1] && near[0] <= near[2] ? left : near[1] <= near[2] ? up : corner;
        return (rgba[y * row + x] - [0, left, up, (left + up) >> 1, paeth][filter]) & 255;
      }),
    ]),
  );
  const chunk = (type, data) => {
    const head = Buffer.alloc(8);
    head.writeUInt32BE(data.length, 0);
    head.write(type, 4, 'ascii');
    return Buffer.concat([head, data, Buffer.alloc(4)]);
  };
  const header = Buffer.alloc(13);
  header.writeUInt32BE(width, 0);
  header.writeUInt32BE(filters.length, 4);
  header.set([8, 6], 8);
  return Buffer.concat([Buffer.alloc(8), chunk('IHDR', header), chunk('IDAT', deflateSync(Buffer.concat(lines))), chunk('IEND', Buffer.alloc(0))]);
}

test('a PNG is read under each filter, and its drawing packed whole', () => {
  // Runs, and none, longer than one packet holds: 150 pixels unlike their neighbours, then 450 alike.
  const rgba = Buffer.from(Array.from({ length: 120 * 5 * 4 }, (_, at) => (at < 600 ? (at * 37 + (at >> 3)) & 255 : at % 4)));
  const drawn = png(120, rgba, [4, 1, 2, 3, 0]);
  assert.deepEqual(pixels(drawn), rgba);
  assert.deepEqual(unpacked(argb(drawn), 600), rgba);
});

test("the macOS icon's 16 and 32 px are ARGB, never PNG under icp4 and icp5, which Finder draws as noise (#1112)", () => {
  const held = chunks(read('icon.icns'));
  assert.ok(!held.has('icp4') && !held.has('icp5'));
  assert.deepEqual(unpacked(held.get('ic05'), 32 * 32), pixels(read('icons/32x32.png')));
  assert.equal(unpacked(held.get('ic04'), 16 * 16).length, 16 * 16 * 4);
});
