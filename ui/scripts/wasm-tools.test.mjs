// What wasm-pack runs is taken in by its SHA-256 alone (#1726).
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, test } from 'node:test';
import { checkBindgen, lockedBindgen, tool, TOOLS } from './wasm-tools.mjs';

const scratch = mkdtempSync(join(tmpdir(), 'wasm-tools-'));
after(() => rmSync(scratch, { recursive: true, force: true }));

mkdirSync(join(scratch, 'made', 'bin'), { recursive: true });
writeFileSync(join(scratch, 'made', 'bin', 'program'), 'a program');
assert.equal(spawnSync('tar', ['-czf', 'made.tar.gz', 'made'], { cwd: scratch }).status, 0);
const archive = readFileSync(join(scratch, 'made.tar.gz'));
const sha256 = createHash('sha256').update(archive).digest('hex');
const server = (asked) => async (url) => {
  asked.push(url);
  return new Response(archive);
};

const made = { url: 'https://example.com/made', sha256, bin: 'made/bin', program: 'program' };

test('a program is unpacked once, from the archive with its SHA-256', async () => {
  const [cache, asked] = [join(scratch, 'right'), []];
  for (let times = 0; times < 2; times += 1) {
    const bin = await tool(made, cache, server(asked));
    assert.equal(readFileSync(join(bin, 'program'), 'utf8'), 'a program');
  }
  assert.equal(asked.length, 1);
  assert.deepEqual(readdirSync(cache), [sha256], 'nothing left beside it');
});

test('one that lost its program is fetched again, and an archive without it refused', async () => {
  const [cache, asked] = [join(scratch, 'lost'), []];
  const bin = await tool(made, cache, server(asked));
  rmSync(join(bin, 'program'));
  assert.equal(readFileSync(join(await tool(made, cache, server(asked)), 'program'), 'utf8'), 'a program');
  assert.equal(asked.length, 2);
  await assert.rejects(tool({ ...made, program: 'other' }, join(scratch, 'none'), server([])), /has no made\/bin\/other/);
});

test('an archive with another SHA-256 is not unpacked', async () => {
  const cache = join(scratch, 'wrong');
  await assert.rejects(tool({ ...made, sha256: '0'.repeat(64) }, cache, server([])), /it is not used/);
  assert.equal(existsSync(cache), false);
});

test("wasm-bindgen's command is Cargo.lock's version, and each system has both programs", () => {
  const lock = readFileSync(new URL('../../Cargo.lock', import.meta.url), 'utf8');
  checkBindgen(lock);
  assert.throws(() => checkBindgen(lock.replace(`name = "wasm-bindgen"\nversion = "${lockedBindgen(lock)}"`, 'name = "wasm-bindgen"\nversion = "0.0.1"').replace(`name = "wasm-bindgen"\r\nversion = "${lockedBindgen(lock)}"`, 'name = "wasm-bindgen"\nversion = "0.0.1"')), /Cargo\.lock has wasm-bindgen 0\.0\.1/);
  assert.deepEqual(Object.keys(TOOLS), ['win32-x64', 'darwin-arm64', 'darwin-x64', 'linux-x64', 'linux-arm64']);
  for (const [system, tools] of Object.entries(TOOLS)) {
    assert.deepEqual(tools.map(({ url }) => /\/(wasm-bindgen|binaryen)\/releases\//.exec(url)?.[1]), ['wasm-bindgen', 'binaryen'], system);
    for (const one of tools) assert.match(one.sha256, /^[0-9a-f]{64}$/);
  }
});
