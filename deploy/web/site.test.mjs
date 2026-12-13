// deploy/web/site.mjs: the header file's checks fire, the site is staged
// only from a build that names itself as asked and whose files the header
// file types (#562), and the deployed site's and its host's checks fire
// (ASVS 5.0 V4.1.1, V12, V13.4.3, V13.4.4; #920).
//
//   node --test deploy/web/site.test.mjs

import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

import { DEPLOY_FILES, HEADERS_FILE, compareVersions, directives, everyResponse, headerProblems, headersFor, hostProblems, liveProblems, parseHeaders, parseVersion, previewHeaders, releaseProblems, samplePaths, sitePaths, stage, typeProblem } from './site.mjs';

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

/**
 * A fetch that answers as a site serving `commit` with `headers` would,
 * each path with the Content-Type the header file gives it (or `types`
 * says), JSON as Cloudflare names it.
 */
function site(commit, headers, types = {}) {
  return async (url) => {
    const type = types[url.pathname] ?? headersFor(HEADERS, url.pathname).get('content-type') ?? 'application/json';
    if (url.pathname === '/version.json') return new Response(JSON.stringify({ commit }), { status: 200, headers: { 'Content-Type': type } });
    return new Response('<!doctype html>', { status: 200, headers: { ...headers, 'Content-Type': type } });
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
  // Each file asked for with the Content-Type the header file names (ASVS V4.1.1).
  const paths = ['/', '/assets/index-abc.js', '/version.json'];
  assert.deepEqual(await liveProblems('https://daily.assurance-forge.com', COMMIT, { fetcher: site(COMMIT, all), paths }), []);
  const plain = await liveProblems('https://daily.assurance-forge.com', COMMIT, { fetcher: site(COMMIT, all, { '/': 'text/html' }), paths });
  assert.deepEqual(plain, ['/: Content-Type sent as "text/html", not "text/html; charset=utf-8"']);
  const untyped = await liveProblems('https://daily.assurance-forge.com', COMMIT, { fetcher: site(COMMIT, all, { '/assets/index-abc.js': 'application/octet-stream' }), paths });
  assert.match(untyped.join('\n'), /\/assets\/index-abc\.js: Content-Type sent as/);
});

test('each file a browser reads as text is given its type with its charset', () => {
  assert.equal(headersFor(HEADERS, '/').get('content-type'), 'text/html; charset=utf-8');
  assert.equal(headersFor(HEADERS, '/assets/index-abc.js').get('content-type'), 'text/javascript; charset=utf-8');
  assert.equal(headersFor(HEADERS, '/splash.js').get('content-type'), 'text/javascript; charset=utf-8');
  assert.equal(headersFor(HEADERS, '/assets/assurance-forge-example.sacm-BYEChiSJ.xmi').get('content-type'), 'application/xml; charset=utf-8');
  // The rules combine as Cloudflare combines them: /assets/* detaches and sets again.
  assert.equal(headersFor(HEADERS, '/assets/index-abc.js').get('cache-control'), 'public, max-age=31536000, immutable');
  assert.equal(headersFor(HEADERS, '/').get('cache-control'), 'no-cache');
  for (const path of ['/', '/splash.js', '/favicon.svg', '/favicon.ico', '/version.json', '/assets/a.css', '/assets/a.wasm', '/assets/a.woff2', '/assets/a.ttf', '/assets/a.png', '/assets/a.xmi']) {
    assert.equal(typeProblem(HEADERS, path), null, path);
  }
  assert.match(typeProblem(HEADERS, '/notes.txt'), /no Content-Type/);
  assert.match(typeProblem(HEADERS, '/LICENSE'), /no Content-Type/);
  assert.match(typeProblem(changed('text/css; charset=utf-8', 'text/css'), '/assets/a.css'), /not one type with charset=utf-8/);
  // A second rule naming a type joins it to the first with a comma.
  assert.match(typeProblem(`${HEADERS}\n/assets/*.js\n  Content-Type: text/javascript; charset=utf-8\n`, '/assets/a.js'), /not one type/);
  assert.match(headerProblems(changed('  X-Content-Type-Options: nosniff', '  X-Content-Type-Options: nosniff\n  Content-Type: text/html; charset=utf-8')).join('\n'), /`\/\*` rule sets Content-Type/);
});

test('a build with a file the header file gives no type with its charset is refused', () => {
  const dist = build(daily);
  writeFileSync(join(dist, 'assets', 'notes.txt'), 'text');
  assert.throws(() => stage({ dist, out: join(mkdtempSync(join(tmpdir(), 'af-site-out-')), 'site'), channel: 'daily' }), /\/assets\/notes\.txt: no Content-Type/);
  assert.deepEqual(sitePaths(dist), ['/', '/assets/index-abc.js', '/assets/notes.txt', '/version.json']);
  // The staged site's header file is read by Cloudflare, not served: the live check does not ask for it.
  const out = join(mkdtempSync(join(tmpdir(), 'af-site-out-')), 'site');
  stage({ dist: build(daily), out, channel: 'daily' });
  assert.deepEqual(sitePaths(join(out, 'public')), ['/', '/assets/index-abc.js', '/version.json']);
  assert.deepEqual(samplePaths(['/', '/assets/a.js', '/assets/b.js', '/assets/c.css', '/splash.js', '/version.json']), ['/', '/assets/a.js', '/assets/c.css', '/version.json']);
});

/** A probe that answers as a host would that does as `answers` says, and otherwise as it should. */
function host(answers = {}) {
  const tls = { TLSv1: 'refused', 'TLSv1.1': 'refused', 'TLSv1.2': 'accepted', 'TLSv1.3': 'accepted', ...answers.tls };
  const requests = {
    'GET http://daily.assurance-forge.com/version.json': { status: 301, location: 'https://daily.assurance-forge.com/version.json' },
    'TRACE https://daily.assurance-forge.com/': { status: 405, location: null },
    'GET https://daily.assurance-forge.com/assets/': { status: 404, location: null },
    ...answers.requests,
  };
  return { tls: async (_host, version) => tls[version], request: async (url, method) => requests[`${method} ${url}`] };
}

test('the host is checked for its TLS versions and certificate, the redirect, TRACE and listings', async () => {
  const origin = 'https://daily.assurance-forge.com';
  assert.deepEqual(await hostProblems(origin, { probe: host() }), []);
  const cases = [
    [{ tls: { 'TLSv1.1': 'accepted' } }, /TLSv1\.1: accepted/],
    [{ tls: { TLSv1: 'accepted' } }, /TLSv1: accepted/],
    // A client that could not offer the old version has not shown that the host refuses it.
    [{ tls: { 'TLSv1.1': 'ERR_SSL_NO_PROTOCOLS_AVAILABLE no protocols available' } }, /TLSv1\.1: could not tell/],
    [{ tls: { 'TLSv1.2': 'UNABLE_TO_VERIFY_LEAF_SIGNATURE unable to verify the first certificate' } }, /TLSv1\.2: UNABLE_TO_VERIFY/],
    [{ tls: { 'TLSv1.3': 'refused' } }, /TLSv1\.3: refused/],
    [{ requests: { 'GET http://daily.assurance-forge.com/version.json': { status: 200, location: null } } }, /not a permanent redirect/],
    [{ requests: { 'GET http://daily.assurance-forge.com/version.json': { status: 301, location: 'http://daily.assurance-forge.com/version.json' } } }, /not a permanent redirect/],
    [{ requests: { 'TRACE https://daily.assurance-forge.com/': { status: 200, location: null } } }, /TRACE: 200, not refused/],
    [{ requests: { 'GET https://daily.assurance-forge.com/assets/': { status: 200, location: null } } }, /\/assets\/: 200, not 404/],
  ];
  for (const [answers, expected] of cases) {
    const problems = await hostProblems(origin, { probe: host(answers) });
    assert.ok(problems.some((problem) => expected.test(problem)), `${expected} among ${JSON.stringify(problems)}`);
  }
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
