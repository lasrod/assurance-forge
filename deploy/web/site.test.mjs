// deploy/web/site.mjs: the header file's checks fire, and the site is staged
// only from a build that names itself as asked (#562).
//
//   node --test deploy/web/site.test.mjs

import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

import { DEPLOY_FILES, HEADERS_FILE, compareVersions, directives, everyResponse, headerProblems, liveProblems, parseHeaders, parseVersion, previewHeaders, releaseProblems, stage } from './site.mjs';

const HEADERS = readFileSync(HEADERS_FILE, 'utf8');
const COMMIT = 'ec8f18f68f007add996cf348a3b08236e163ce32';

/** The header file with `from` replaced by `to`, which must be in it. */
function changed(from, to) {
  assert.ok(HEADERS.includes(from), `the header file holds ${from}`);
  return HEADERS.replace(from, to);
}

test('the header file holds SD16 and nothing off the origin', () => {
  assert.deepEqual(headerProblems(HEADERS), []);
  const policy = everyResponse(HEADERS)['Content-Security-Policy'];
  assert.match(policy, /script-src 'self' 'wasm-unsafe-eval';/);
  assert.match(policy, /frame-ancestors 'none'/);
  assert.match(policy, /connect-src 'self' ws:\/\/127\.0\.0\.1:47613;/);
});

test('each of its rules fires', () => {
  const cases = [
    [changed('  Content-Security-Policy:', '  X-Gone:'), /no Content-Security-Policy/],
    [changed(" frame-ancestors 'none'", " frame-ancestors 'self'"), /frame-ancestors is not 'none'/],
    [changed("; frame-ancestors 'none'", ''), /frame-ancestors is not 'none'/],
    [changed("; base-uri 'none'", ''), /base-uri is not 'none'/],
    [changed("default-src 'none'", "default-src 'self'"), /default-src is not 'none'/],
    [changed("script-src 'self' 'wasm-unsafe-eval'", "script-src 'self'"), /script-src lacks/],
    [changed("'wasm-unsafe-eval'", "'wasm-unsafe-eval' 'unsafe-eval'"), /script-src allows 'unsafe-eval'/],
    [changed("script-src 'self'", "script-src 'self' https://cdn.example.com"), /script-src allows https:\/\/cdn\.example\.com/],
    [changed('ws://127.0.0.1:47613', 'ws://127.0.0.1:*'), /connect-src allows ws:\/\/127\.0\.0\.1:\*/],
    [changed("worker-src 'self'", "worker-src 'self' blob:"), /worker-src allows blob:/],
    [changed("img-src 'self' data:", "img-src 'self' data: https:"), /img-src allows https:/],
    [changed("frame-ancestors 'none'", "frame-ancestors 'none'; upgrade-insecure-requests"), /upgrade-insecure-requests/],
    [changed("frame-ancestors 'none'", "frame-ancestors 'none'; frame-ancestors *"), /frame-ancestors is given twice/],
    // The first copy is the one a browser enforces, not the last.
    [changed("default-src 'none'", "default-src 'none'; frame-ancestors *"), /frame-ancestors is not 'none'/],
    [changed('X-Content-Type-Options: nosniff', 'X-Content-Type-Options: sniff'), /nosniff/],
    [changed('max-age=63072000', 'max-age=600'), /Strict-Transport-Security/],
    [changed('  Referrer-Policy:', '  X-Referrer:'), /no Referrer-Policy/],
    [changed('  Permissions-Policy:', '  X-Permissions:'), /no Permissions-Policy/],
    [changed('! Cache-Control', '! Content-Security-Policy'), /detaches Content-Security-Policy/],
    [changed('/*\n', '/app/*\n'), /no `\/\*` rule/],
    [changed('  X-Content-Type-Options: nosniff', `  X-Long: ${'a'.repeat(2000)}`), /over Cloudflare's 2000/],
  ];
  for (const [text, expected] of cases) {
    const problems = headerProblems(text);
    assert.ok(problems.some((problem) => expected.test(problem)), `${expected} among ${JSON.stringify(problems)}`);
  }
});

test('the file is read as Cloudflare reads it: patterns, headers under them, detaches', () => {
  const { rules, problems } = parseHeaders('# a comment\n/*\n  A: 1\n  B: two words\n\n/assets/*\n  ! A\n  A: 2\n');
  assert.deepEqual(problems, []);
  assert.deepEqual(rules, [
    { pattern: '/*', set: [['A', '1'], ['B', 'two words']], detach: [] },
    { pattern: '/assets/*', set: [['A', '2']], detach: ['A'] },
  ]);
  assert.match(parseHeaders('  A: 1\n').problems[0], /before any URL pattern/);
  assert.match(parseHeaders('/*\n  not a header\n').problems[0], /not "Name: value"/);
});

test('the preview sends the `/*` rule, the security headers among it', () => {
  const headers = previewHeaders();
  assert.equal(headers['X-Content-Type-Options'], 'nosniff');
  assert.equal(headers['Content-Security-Policy'], everyResponse(HEADERS)['Content-Security-Policy']);
});

/** A build in a new folder, naming itself as `named` says. */
function build(named) {
  const dist = mkdtempSync(join(tmpdir(), 'af-site-dist-'));
  mkdirSync(join(dist, 'assets'));
  writeFileSync(join(dist, 'index.html'), '<!doctype html>');
  writeFileSync(join(dist, 'assets', 'index-abc.js'), '');
  if (named) writeFileSync(join(dist, 'version.json'), JSON.stringify(named));
  return dist;
}

const daily = { product: 'Assurance Forge', version: '0.4.0-dev', channel: 'daily', commit: COMMIT, date: '2026-12-12' };

test('a build is staged with the header file and what deploys it', () => {
  const out = join(mkdtempSync(join(tmpdir(), 'af-site-out-')), 'site');
  const named = stage({ dist: build(daily), out, channel: 'daily', commit: COMMIT });
  assert.equal(named.commit, COMMIT);
  assert.deepEqual(readdirSync(out).sort(), [...DEPLOY_FILES, 'public'].sort());
  assert.deepEqual(readdirSync(join(out, 'public')).sort(), ['_headers', 'assets', 'index.html', 'version.json']);
  assert.equal(readFileSync(join(out, 'public', '_headers'), 'utf8'), HEADERS);
  // The Worker's configuration names no route: the domains are the maintainer's.
  const config = readFileSync(join(out, 'wrangler.jsonc'), 'utf8');
  assert.doesNotMatch(config.replace(/^\s*\/\/.*$/gm, ''), /"routes?"|custom_domain/);
});

test('a build that does not name itself as asked is refused', () => {
  const out = () => join(mkdtempSync(join(tmpdir(), 'af-site-out-')), 'site');
  assert.throws(() => stage({ dist: build(null), out: out(), channel: 'daily' }), /does not name itself/);
  assert.throws(() => stage({ dist: build({ ...daily, channel: '' }), out: out(), channel: 'daily' }), /channel ""/);
  assert.throws(() => stage({ dist: build(daily), out: out(), channel: 'release' }), /channel "daily", not release/);
  assert.throws(() => stage({ dist: build(daily), out: out(), channel: 'daily', commit: 'f'.repeat(40) }), /not f{40}/);
  assert.throws(() => stage({ dist: build({ ...daily, channel: 'release' }), out: out(), channel: 'release', version: '0.4.0' }), /version 0\.4\.0-dev, not 0\.4\.0/);
  assert.throws(() => stage({ dist: build({ ...daily, commit: '' }), out: out(), channel: 'daily' }), /names no commit/);
  assert.throws(() => stage({ dist: build(daily), out: out(), channel: 'nightly' }), /daily or release/);
});

test('a build with a header file of its own, or a bad header file, is refused', () => {
  const dist = build(daily);
  writeFileSync(join(dist, '_headers'), '/*\n  A: 1\n');
  assert.throws(() => stage({ dist, out: join(mkdtempSync(join(tmpdir(), 'af-site-out-')), 'site'), channel: 'daily' }), /_headers of its own/);
  const bad = join(mkdtempSync(join(tmpdir(), 'af-site-headers-')), '_headers');
  writeFileSync(bad, changed(" frame-ancestors 'none'", " frame-ancestors 'self'"));
  assert.throws(() => stage({ dist: build(daily), out: join(mkdtempSync(join(tmpdir(), 'af-site-out-')), 'site'), channel: 'daily', headersFile: bad }), /frame-ancestors/);
});

/** A fetch that answers as a site serving `commit` with `headers` would. */
function site(commit, headers) {
  return async (url) => {
    if (url.pathname === '/version.json') return new Response(JSON.stringify({ commit }), { status: 200 });
    return new Response('<!doctype html>', { status: 200, headers });
  };
}

test('the deployed site is checked for its commit and every header', async () => {
  const all = everyResponse(HEADERS);
  assert.deepEqual(await liveProblems('https://daily.assurance-forge.com', COMMIT, { fetcher: site(COMMIT, all) }), []);
  const stale = await liveProblems('https://daily.assurance-forge.com', COMMIT, { fetcher: site('f'.repeat(40), all) });
  assert.match(stale.join('\n'), /serves f{40}, not/);
  const { 'Content-Security-Policy': _gone, ...rest } = all;
  const bare = await liveProblems('https://daily.assurance-forge.com', COMMIT, { fetcher: site(COMMIT, rest) });
  assert.deepEqual(bare, ['Content-Security-Policy: not sent']);
});

test('a repeated directive keeps its first copy, as a browser does', () => {
  const found = directives("default-src 'none'; frame-ancestors *; FRAME-ANCESTORS 'none'");
  assert.deepEqual(found.get('frame-ancestors'), ['*']);
  assert.deepEqual(found.repeated, ['frame-ancestors']);
});

test('versions rank by SemVer precedence, pre-releases and all', () => {
  // SemVer 2.0.0, section 11's own example, in order, and around it.
  const ordered = ['0.3.2', '0.4.0-alpha', '0.4.0-alpha.1', '0.4.0-alpha.beta', '0.4.0-beta', '0.4.0-beta.2', '0.4.0-beta.11', '0.4.0-rc.1', '0.4.0', '0.4.1', '0.10.0', '1.0.0-alpha.1', '1.0.0'];
  for (let a = 0; a < ordered.length; a++) {
    for (let b = 0; b < ordered.length; b++) {
      assert.equal(Math.sign(compareVersions(ordered[a], ordered[b])), Math.sign(a - b), `${ordered[a]} against ${ordered[b]}`);
    }
  }
  assert.equal(compareVersions('v0.4.0+build.7', '0.4.0'), 0);
  for (const text of ['0.4', '0.4.0.1', '00.4.0', '0.4.0-01', 'latest', '']) assert.equal(parseVersion(text), null, text);
});

test('production takes the latest release only: an older one published later is refused', () => {
  const releases = [
    { tag_name: '0.3.1', draft: false },
    { tag_name: '0.4.0-alpha.1', draft: false },
    { tag_name: '0.4.1', draft: false },
    { tag_name: '0.5.0', draft: true },
    { tag_name: 'website-2026', draft: false },
  ];
  assert.deepEqual(releaseProblems('0.4.1', releases), []);
  // A later pre-release goes too: before 1.0 every release is one.
  assert.deepEqual(releaseProblems('0.4.2-alpha.1', [...releases, { tag_name: '0.4.2-alpha.1', draft: false }]), []);
  const older = releaseProblems('0.3.2', [...releases, { tag_name: '0.3.2', draft: false }]);
  assert.equal(older.length, 1);
  assert.match(older[0], /0\.4\.1 is published, later than 0\.3\.2/);
  // A pre-release of the version already released is older than it.
  assert.match(releaseProblems('0.4.1-rc.1', releases)[0], /0\.4\.1 is published/);
  assert.match(releaseProblems('nightly', releases)[0], /not a version/);
});
