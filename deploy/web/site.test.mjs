// deploy/web/site.mjs: the header file's checks fire, the site is staged
// only from a build that names itself as asked and whose files the header
// file types (#562), and the deployed site's and its host's checks fire
// (ASVS 5.0 V4.1.1, V12, V13.4.3, V13.4.4; #920).
//
//   node --test deploy/web/site.test.mjs

import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

import { DEPLOY_FILES, HEADERS_FILE, agentFiles, agentsRelease, compareVersions, directives, everyResponse, headerProblems, headersFor, hostProblems, liveCheck, liveProblems, parseHeaders, parseVersion, previewHeaders, releaseProblems, samplePaths, sitePaths, stage, tlsAnswer, tlsOptions, typeProblem } from './site.mjs';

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
  // The page is isolated from other origins (#1203): COEP with COOP, and its files for itself alone.
  const all = everyResponse(HEADERS);
  assert.equal(all['Cross-Origin-Embedder-Policy'], 'require-corp');
  assert.equal(all['Cross-Origin-Opener-Policy'], 'same-origin');
  assert.equal(all['Cross-Origin-Resource-Policy'], 'same-origin');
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
    [changed('max-age=63072000; includeSubDomains', 'max-age=63072000'), /without includeSubDomains/],
    [changed('  Referrer-Policy:', '  X-Referrer:'), /no Referrer-Policy/],
    [changed('  Permissions-Policy:', '  X-Permissions:'), /no Permissions-Policy/],
    [changed('  Cross-Origin-Opener-Policy:', '  X-Opener:'), /no Cross-Origin-Opener-Policy: same-origin/],
    [changed('Cross-Origin-Embedder-Policy: require-corp', 'Cross-Origin-Embedder-Policy: credentialless'), /no Cross-Origin-Embedder-Policy: require-corp/],
    [changed('  Cross-Origin-Embedder-Policy: require-corp\n', ''), /no Cross-Origin-Embedder-Policy: require-corp/],
    [changed('Cross-Origin-Resource-Policy: same-origin', 'Cross-Origin-Resource-Policy: cross-origin'), /no Cross-Origin-Resource-Policy: same-origin/],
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
  writeFileSync(join(dist, 'assets', 'af_wasm_bg-abc.wasm'), Buffer.from('\0asm\x01\0\0\0', 'latin1'));
  writeFileSync(join(dist, 'assets', 'wasm.worker-abc.js'), '');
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
  // The core as WebAssembly: a page sent in its place, with 200, is seen (#1382).
  const core = ['/assets/af_wasm_bg-abc.wasm'];
  assert.deepEqual(await liveProblems('https://daily.assurance-forge.com', COMMIT, { fetcher: site(COMMIT, all, { [core[0]]: 'application/wasm' }), paths: core }), []);
  const page = await liveProblems('https://daily.assurance-forge.com', COMMIT, { fetcher: site(COMMIT, all, { [core[0]]: 'text/html; charset=utf-8' }), paths: core });
  assert.deepEqual(page, ['/assets/af_wasm_bg-abc.wasm: Content-Type sent as "text/html; charset=utf-8", not "application/wasm"']);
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
  assert.deepEqual(sitePaths(dist), ['/', '/assets/af_wasm_bg-abc.wasm', '/assets/index-abc.js', '/assets/notes.txt', '/assets/wasm.worker-abc.js', '/version.json']);
  // The staged site's header file is read by Cloudflare, not served: the live check does not ask for it.
  const out = join(mkdtempSync(join(tmpdir(), 'af-site-out-')), 'site');
  stage({ dist: build(daily), out, channel: 'daily' });
  assert.deepEqual(sitePaths(join(out, 'public')), ['/', '/assets/af_wasm_bg-abc.wasm', '/assets/index-abc.js', '/assets/wasm.worker-abc.js', '/version.json']);
  assert.deepEqual(samplePaths(['/', '/assets/a.js', '/assets/b.js', '/assets/c.css', '/splash.js', '/version.json']), ['/', '/assets/a.js', '/assets/c.css', '/version.json']);
  // Each file the application cannot start without, however many share its extension (#1382).
  const needed = ['/assets/a.js', '/assets/af_export_wasm_bg-1.wasm', '/assets/af_wasm_bg-1.wasm', '/assets/b.js', '/assets/wasm.worker-1.js'];
  assert.deepEqual(samplePaths(needed), needed.filter((path) => path !== '/assets/b.js'));
});

test('a build without the core, or with something else in its place, is refused (#1382)', () => {
  const refused = (change, expected) => {
    const dist = build(daily);
    change(join(dist, 'assets'));
    assert.throws(() => stage({ dist, out: join(mkdtempSync(join(tmpdir(), 'af-site-out-')), 'site'), channel: 'daily' }), expected);
  };
  refused((assets) => rmSync(join(assets, 'af_wasm_bg-abc.wasm')), /cannot start: 0 files of the core/);
  refused((assets) => rmSync(join(assets, 'wasm.worker-abc.js')), /cannot start: no script of the core's worker/);
  refused((assets) => writeFileSync(join(assets, 'af_wasm_bg-abc.wasm'), ''), /af_wasm_bg-abc\.wasm is not WebAssembly/);
  refused((assets) => writeFileSync(join(assets, 'af_export_wasm_bg-abc.wasm'), '<!doctype html>'), /af_export_wasm_bg-abc\.wasm is not WebAssembly/);
});

/**
 * A probe that answers as a host would that does as `answers` says, and
 * otherwise as it should; `calls` records what it was asked.
 */
function host(answers = {}, origin = 'https://daily.assurance-forge.com') {
  const { hostname } = new URL(origin);
  const tls = { TLSv1: 'refused', 'TLSv1.1': 'refused', 'TLSv1.2': 'accepted', 'TLSv1.3': 'accepted', ...answers.tls };
  const requests = {
    [`GET http://${hostname}/version.json`]: { status: 301, location: new URL('/version.json', origin).href },
    [`TRACE ${new URL('/', origin).href}`]: { status: 405, location: null },
    [`GET ${new URL('/assets/', origin).href}`]: { status: 404, location: null },
    ...answers.requests,
  };
  const calls = [];
  return {
    calls,
    tls: async (name, version, port) => {
      calls.push(`tls ${name}:${port} ${version}`);
      const answer = tls[version];
      return typeof answer === 'function' ? answer() : answer;
    },
    request: async (url, method) => {
      calls.push(`${method} ${url}`);
      return requests[`${method} ${url}`] ?? { error: `no answer for ${method} ${url}` };
    },
  };
}

const texts = (findings) => findings.map((finding) => finding.text);

test('the host is checked for its TLS versions and certificate, the redirect, TRACE and listings', async () => {
  const origin = 'https://daily.assurance-forge.com';
  assert.deepEqual(await hostProblems(origin, { probe: host() }), []);
  // Each finding says whether it is the zone's setting in Cloudflare (reported) or the site's (failing the deploy).
  const cases = [
    [{ tls: { 'TLSv1.1': 'accepted' } }, /TLSv1\.1: accepted/, true],
    [{ tls: { TLSv1: 'accepted' } }, /TLSv1: accepted/, true],
    // A client that could not offer the old version has not shown that the host refuses it.
    [{ tls: { 'TLSv1.1': 'ERR_SSL_NO_PROTOCOLS_AVAILABLE no protocols available' } }, /TLSv1\.1: could not tell/, true],
    [{ tls: { 'TLSv1.2': 'UNABLE_TO_VERIFY_LEAF_SIGNATURE unable to verify the first certificate' } }, /TLSv1\.2: UNABLE_TO_VERIFY/, true],
    [{ tls: { 'TLSv1.3': 'refused' } }, /TLSv1\.3: refused/, true],
    [{ requests: { 'GET http://daily.assurance-forge.com/version.json': { status: 200, location: null } } }, /not a permanent redirect/, true],
    [{ requests: { 'GET http://daily.assurance-forge.com/version.json': { status: 301, location: 'http://daily.assurance-forge.com/version.json' } } }, /not a permanent redirect/, true],
    [{ requests: { 'TRACE https://daily.assurance-forge.com/': { status: 200, location: null } } }, /TRACE: 200, not refused/, true],
    [{ requests: { 'GET https://daily.assurance-forge.com/assets/': { status: 200, location: null } } }, /\/assets\/: 200, not 404/, false],
  ];
  for (const [answers, expected, zone] of cases) {
    const findings = await hostProblems(origin, { probe: host(answers) });
    const found = findings.find((finding) => expected.test(finding.text));
    assert.ok(found, `${expected} among ${JSON.stringify(texts(findings))}`);
    assert.equal(found.zone, zone, `${expected}: the zone's`);
  }
  const unsure = await hostProblems(origin, { probe: host({ tls: { 'TLSv1.1': 'ECONNRESET socket hang up' } }) });
  assert.equal(unsure[0].unsure, true);
});

test('the host is reached by its name, and plain HTTP asked of the same name', async () => {
  // A port in the origin is no part of the name the certificate is for.
  const origin = 'https://daily.example.test:8443';
  const probe = host({}, origin);
  assert.deepEqual(await hostProblems(origin, { probe }), []);
  assert.ok(probe.calls.includes('tls daily.example.test:8443 TLSv1.2'), JSON.stringify(probe.calls));
  assert.ok(probe.calls.includes('GET http://daily.example.test/version.json'), JSON.stringify(probe.calls));
  assert.ok(probe.calls.includes('TRACE https://daily.example.test:8443/'), JSON.stringify(probe.calls));
});

test('only the host saying it does not speak the version is a refusal', () => {
  assert.equal(tlsAnswer({ code: 'ERR_SSL_TLSV1_ALERT_PROTOCOL_VERSION', message: 'tlsv1 alert protocol version' }), 'refused');
  assert.equal(tlsAnswer({ code: 'ERR_SSL_UNSUPPORTED_PROTOCOL', message: 'unsupported protocol' }), 'refused');
  // A reset, a handshake failure or a reply that is no TLS shows nothing about the version.
  for (const code of ['ERR_SSL_WRONG_VERSION_NUMBER', 'ERR_SSL_SSLV3_ALERT_HANDSHAKE_FAILURE', 'ECONNRESET', 'ERR_SSL_NO_PROTOCOLS_AVAILABLE']) {
    assert.notEqual(tlsAnswer({ code, message: 'm' }), 'refused', code);
  }
});

test('only the probes of TLS 1.0 and 1.1 lower the security level; 1.2 and 1.3 are a default client', () => {
  for (const version of ['TLSv1', 'TLSv1.1']) assert.equal(tlsOptions('daily.example.test', 443, version).ciphers, 'DEFAULT:@SECLEVEL=0', version);
  for (const version of ['TLSv1.2', 'TLSv1.3']) {
    const options = tlsOptions('daily.example.test', 443, version);
    assert.equal(options.ciphers, undefined, version);
    assert.notEqual(options.rejectUnauthorized, false, version);
    assert.deepEqual([options.host, options.servername, options.minVersion, options.maxVersion], ['daily.example.test', 'daily.example.test', version, version]);
  }
});

/** liveCheck as `site.mjs live` runs it, against fakes, with no waiting: its code and what it said. */
async function checked({ headers = everyResponse(HEADERS), probe = host(), wait = 0 } = {}) {
  const said = { log: [], warn: [], error: [] };
  const code = await liveCheck('https://daily.assurance-forge.com', COMMIT, {
    fetcher: site(COMMIT, headers),
    paths: ['/'],
    probe,
    wait,
    sleep: async () => {},
    log: (line) => said.log.push(line),
    warn: (line) => said.warn.push(line),
    error: (line) => said.error.push(line),
  });
  return { code, ...said };
}

test("the deploy fails for what the repository sets, and only reports the zone's settings", async () => {
  assert.equal((await checked()).code, 0);
  // TLS 1.0 and 1.1 accepted: the zone's setting, reported, the deploy not failed.
  const old = await checked({ probe: host({ tls: { TLSv1: 'accepted', 'TLSv1.1': 'accepted' } }) });
  assert.equal(old.code, 0);
  assert.match(old.warn.join('\n'), /TLSv1: accepted[\s\S]*TLSv1\.1: accepted/);
  // A folder listed: the Worker's, the repository's.
  const listed = await checked({ probe: host({ requests: { 'GET https://daily.assurance-forge.com/assets/': { status: 200, location: null } } }) });
  assert.equal(listed.code, 1);
  assert.match(listed.error.join('\n'), /\/assets\/: 200/);
  // A header of the file not sent.
  const { 'Content-Security-Policy': _gone, ...rest } = everyResponse(HEADERS);
  const bare = await checked({ headers: rest });
  assert.equal(bare.code, 1);
  assert.match(bare.error.join('\n'), /Content-Security-Policy: not sent/);
});

test('a probe that could not tell is asked again within the wait', async () => {
  let first = true;
  const probe = host({ tls: { 'TLSv1.1': () => (first ? ((first = false), 'ECONNRESET socket hang up') : 'refused') } });
  const result = await checked({ probe, wait: 60 });
  assert.equal(result.code, 0);
  assert.deepEqual(result.warn, []);
  assert.equal(probe.calls.filter((call) => call.endsWith(' TLSv1.1')).length, 2);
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

test('the daily build offers the latest published release that has every agent file (#1465)', () => {
  const release = (tag_name, more = {}) => ({ tag_name, draft: false, assets: agentFiles(tag_name), ...more });
  assert.equal(agentsRelease([release('0.4.0', { assets: ['assurance-forge-0.4.0-windows-x86_64-setup.exe'] })]), null);
  assert.equal(agentsRelease([release('0.5.0'), release('0.10.0'), release('0.9.0')]), '0.10.0');
  // A draft is not published, one without its bundle would be a dead link, and other tags are no release.
  assert.equal(agentsRelease([release('0.5.0'), release('0.6.0', { draft: true }), release('0.7.0', { assets: agentFiles('0.7.0').slice(1) }), release('snapshot-2026-09-26')]), '0.5.0');
  assert.equal(agentsRelease([{ tag_name: '0.5.0', draft: false }]), null);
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
