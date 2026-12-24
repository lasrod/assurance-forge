// The web application's site (#562, SD16 and SD20 of
// docs/roadmap/security-1-0.md): ui/dist as Cloudflare's Workers static
// assets, with the response headers of deploy/web/_headers. What the Web
// application workflow (.github/workflows/web.yml) runs between building
// the interface and deploying it, and what the browser tests and the
// nightly ZAP baseline read the headers from. No server code: the Worker
// has no script, only these files.
//
//   node deploy/web/site.mjs check [<_headers>]
//       the header file holds what SD16 asks, and nothing off the origin
//   node deploy/web/site.mjs release <tag> < <releases, one JSON object to a line>
//       the tag is a version, and no release of a later one is published:
//       production serves the latest release, never an older one
//   node deploy/web/site.mjs agents < <releases, one JSON object to a line, with their assets' names>
//       prints the latest release that has af-mcp and the bundles, which the
//       daily build offers (#1465), or nothing
//   node deploy/web/site.mjs stage --dist ui/dist --out <dir> --channel daily|release [--commit <sha>] [--version <v>]
//       <dir>/public: the build and the header file; beside it the Worker's
//       configuration and the lockfile of the Wrangler that deploys it.
//       Refused when the build does not name itself as asked (its
//       version.json: the channel, the commit, the version), or has a file
//       the header file gives no Content-Type with its charset
//   node <site>/site.mjs live <https://host> --commit <sha> [--headers <file>] [--wait <seconds>]
//       the deployed site serves that commit's build, with every header of
//       the file's `/*` rule as the file has it (the staged site's own
//       public/_headers when this script is the staged copy) and a file of
//       each type with its Content-Type; then the host lists no folder,
//       and, reported but not failing (the zone's settings in Cloudflare),
//       accepts TLS 1.2 and 1.3 alone, with a trusted certificate,
//       redirects plain HTTP to HTTPS and refuses TRACE
//
// Tested by site.test.mjs (`node --test deploy/web/site.test.mjs`).

import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync } from 'node:fs';
import { request as httpRequest } from 'node:http';
import { request as httpsRequest } from 'node:https';
import { join, relative, resolve, sep } from 'node:path';
import { connect as tlsConnect } from 'node:tls';
import { fileURLToPath } from 'node:url';

const HERE = fileURLToPath(new URL('.', import.meta.url));
/** The header file, beside this script. */
export const HEADERS_FILE = join(HERE, '_headers');
/** What goes beside the site for the deploy: the Worker's configuration, the Wrangler that deploys it, and this script, which checks the deployed site. */
export const DEPLOY_FILES = ['wrangler.jsonc', 'package.json', 'pnpm-lock.yaml', 'site.mjs'];
/** The port af-mcp listens on for the page (WL4, ui/src/core/webAgents.ts `AGENTS_PORT`). */
export const WEB_LINK = 'ws://127.0.0.1:47613';
/** Cloudflare's limits on a header file: rules, and characters to a line. */
export const MAX_RULES = 100;
export const MAX_LINE = 2000;

/**
 * The rules of a header file, in its order: each a URL pattern, the headers
 * it sets (name and value) and those it detaches (`! Name`). A line starting
 * `#` is a comment; a pattern starts at the line's start, its headers are
 * indented under it.
 */
export function parseHeaders(text) {
  const rules = [];
  const problems = [];
  text.split(/\r?\n/).forEach((line, index) => {
    const at = `line ${index + 1}`;
    if (line.length > MAX_LINE) problems.push(`${at} is ${line.length} characters, over Cloudflare's ${MAX_LINE}`);
    if (line.trim() === '' || line.trimStart().startsWith('#')) return;
    if (!/^\s/.test(line)) {
      rules.push({ pattern: line.trim(), set: [], detach: [] });
      return;
    }
    const rule = rules.at(-1);
    if (!rule) {
      problems.push(`${at}: a header before any URL pattern`);
      return;
    }
    const detached = /^\s+!\s*([A-Za-z0-9-]+)\s*$/.exec(line);
    if (detached) {
      rule.detach.push(detached[1]);
      return;
    }
    const header = /^\s+([A-Za-z0-9-]+):\s*(.*?)\s*$/.exec(line);
    if (!header || header[2] === '') {
      problems.push(`${at}: not "Name: value" or "! Name"`);
      return;
    }
    rule.set.push([header[1], header[2]]);
  });
  if (rules.length > MAX_RULES) problems.push(`${rules.length} rules, over Cloudflare's ${MAX_RULES}`);
  return { rules, problems };
}

/** The headers the `/*` rule sets, by name as written: what every response carries. */
export function everyResponse(text) {
  const all = parseHeaders(text).rules.find((rule) => rule.pattern === '/*');
  return Object.fromEntries(all?.set ?? []);
}

/** The headers `vite preview` sends when AF_PREVIEW_HEADERS=1 (ui/vite.config.ts): the `/*` rule's. */
export function previewHeaders(file = HEADERS_FILE) {
  return everyResponse(readFileSync(file, 'utf8'));
}

/**
 * A CSP's directives: each name, in lower case, to its sources as written,
 * the first copy of each; `repeated` names those given again.
 */
export function directives(policy) {
  const found = new Map();
  const repeated = [];
  for (const part of policy.split(';')) {
    const [name, ...sources] = part.trim().split(/\s+/);
    if (!name) continue;
    const key = name.toLowerCase();
    // A browser enforces the first and ignores the rest (CSP 3, "parse a
    // serialized CSP"), so the first is the one kept, and a second is
    // reported: it reads as if it counted.
    if (found.has(key)) repeated.push(key);
    else found.set(key, sources);
  }
  return Object.assign(found, { repeated });
}

/**
 * The sources each directive may name; any other directive, `'self'` or
 * `'none'`. Nothing off the origin but the web link's loopback address:
 * `data:` only for images and fonts (DATUM's styles carry small icons and
 * faces so), and a style element only by its hash (react-aria's, which
 * DATUM's buttons bring).
 */
const ALLOWED = {
  'script-src': ["'self'", "'wasm-unsafe-eval'"],
  'connect-src': ["'self'", WEB_LINK],
  'img-src': ["'self'", 'data:'],
  'font-src': ["'self'", 'data:'],
  'style-src': ["'self'", /^'sha256-[A-Za-z0-9+/]{43}='$/],
};
const allows = (name, source) => (ALLOWED[name] ?? ["'self'", "'none'"]).some((allowed) => (typeof allowed === 'string' ? allowed === source : allowed.test(source)));
/** Directives that must be `'none'`: none of them falls back to default-src. */
const NONE = ['base-uri', 'form-action', 'frame-ancestors'];

/**
 * What the header file lacks of SD16, or holds against it: each a sentence.
 * The CSP of every response allows the wasm core (`script-src 'self'
 * 'wasm-unsafe-eval'`) and nothing off the origin but the web link's
 * loopback address; framing, the base URL and forms are `'none'`; and the
 * other headers are there.
 */
export function headerProblems(text) {
  const { rules, problems } = parseHeaders(text);
  const all = rules.find((rule) => rule.pattern === '/*');
  if (!all) return [...problems, 'no `/*` rule: no header reaches every response'];
  const headers = new Map(all.set.map(([name, value]) => [name.toLowerCase(), value]));
  for (const rule of rules) {
    for (const name of rule.detach) {
      if (name.toLowerCase() !== 'cache-control') problems.push(`${rule.pattern} detaches ${name}: only Cache-Control may differ by path`);
    }
    if (rule !== all && rule.set.some(([name]) => name.toLowerCase() === 'content-security-policy')) problems.push(`${rule.pattern} sets a second CSP`);
  }
  const policy = headers.get('content-security-policy');
  if (!policy) {
    problems.push('no Content-Security-Policy on every response');
  } else {
    const found = directives(policy);
    for (const name of found.repeated) problems.push(`${name} is given twice: a browser enforces only the first`);
    const defaults = found.get('default-src');
    if (!defaults || defaults.join(' ') !== "'none'") problems.push("default-src is not 'none'");
    const script = found.get('script-src') ?? [];
    if (!script.includes("'self'") || !script.includes("'wasm-unsafe-eval'")) problems.push("script-src lacks 'self' 'wasm-unsafe-eval'");
    for (const name of NONE) {
      if (found.get(name)?.join(' ') !== "'none'") problems.push(`${name} is not 'none'`);
    }
    if (found.has('upgrade-insecure-requests')) problems.push('upgrade-insecure-requests would make the web link wss://, which af-mcp does not speak');
    for (const [name, sources] of found) {
      for (const source of sources) {
        if (!allows(name, source)) problems.push(`${name} allows ${source}: nothing off the origin, nor inline or eval'd script`);
      }
    }
  }
  if (headers.get('x-content-type-options')?.toLowerCase() !== 'nosniff') problems.push('no X-Content-Type-Options: nosniff');
  const hsts = /max-age=(\d+)/i.exec(headers.get('strict-transport-security') ?? '');
  if (!hsts || Number(hsts[1]) < 31536000) problems.push('no Strict-Transport-Security of a year or more');
  else if (!/;\s*includeSubDomains\b/i.test(headers.get('strict-transport-security'))) problems.push('Strict-Transport-Security without includeSubDomains');
  if (!headers.get('referrer-policy')) problems.push('no Referrer-Policy');
  if (!headers.get('permissions-policy')) problems.push('no Permissions-Policy');
  // Cross-origin isolation (#1203): nothing of another origin's in the page's process unless it chose to be.
  for (const [name, value] of [
    ['Cross-Origin-Opener-Policy', 'same-origin'],
    ['Cross-Origin-Embedder-Policy', 'require-corp'],
    ['Cross-Origin-Resource-Policy', 'same-origin'],
  ]) {
    if (headers.get(name.toLowerCase()) !== value) problems.push(`no ${name}: ${value}`);
  }
  if (headers.has('content-type')) problems.push('the `/*` rule sets Content-Type: every file would be served as one type');
  return problems;
}

/**
 * The extensions Cloudflare names a type for that needs no charset: binary
 * files, and JSON, which is UTF-8 by its standard (RFC 8259) and has no
 * charset parameter. Any other file is given its type, with its charset,
 * by the header file (ASVS 5.0 V4.1.1).
 */
export const TYPED = ['wasm', 'png', 'ico', 'ttf', 'woff', 'woff2', 'json'];

/** A URL pattern as Cloudflare compiles it: `*` matches anything, `/` included; the rest is literal. */
const patternExp = (pattern) => new RegExp(`^${pattern.split('*').map((part) => part.replace(/[-/\\^$*+?.()|[\]{}]/g, '\\$&')).join('.*')}$`);

/**
 * The headers the file's rules give the path, as Cloudflare applies them:
 * every rule whose pattern matches, in order, a detach removing what came
 * before, a header set twice joined with a comma. Each name, in lower
 * case, to its value.
 */
export function headersFor(text, path) {
  const found = new Map();
  for (const rule of parseHeaders(text).rules) {
    if (!patternExp(rule.pattern).test(path)) continue;
    for (const name of rule.detach) found.delete(name.toLowerCase());
    for (const [name, value] of rule.set) {
      const key = name.toLowerCase();
      found.set(key, found.has(key) ? `${found.get(key)}, ${value}` : value);
    }
  }
  return found;
}

/** The path a file of the site is served at: `/index.html` at `/`. */
export const servedAt = (file) => (file === '/index.html' ? '/' : file);

/** A file's extension, in lower case, without the dot; '' for none. */
const extension = (path) => /\.([^./]+)$/.exec(path)?.[1].toLowerCase() ?? '';

/**
 * What the header file gives a file served at `path` that ASVS 5.0 V4.1.1
 * forbids: no Content-Type where Cloudflare names none or names it without
 * its charset, or one without `charset=utf-8`. Null when it is right.
 */
export function typeProblem(text, path) {
  const type = headersFor(text, path).get('content-type');
  if (type === undefined) return TYPED.includes(extension(path)) ? null : `${path}: no Content-Type in the header file, and Cloudflare names none with its charset`;
  return /^[^,]*;\s*charset=utf-8$/i.test(type) ? null : `${path}: Content-Type "${type}" is not one type with charset=utf-8`;
}

/** Every file of the site in `dir`, as the path it is served at, sorted; the header file is read, not served. */
export function sitePaths(dir) {
  return readdirSync(dir, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => servedAt(`/${relative(dir, join(entry.parentPath, entry.name)).split(sep).join('/')}`))
    .filter((path) => path !== '/_headers')
    .sort();
}

/** A file the application cannot start without, beside its page: its WebAssembly, or the script of the worker that runs it (#1382). */
const starts = (path) => extension(path) === 'wasm' || /\/wasm\.worker[^/]*\.js$/.test(path);

/**
 * Of `paths`, `/`, the first of each extension, and every file the
 * application cannot start without: what the deployed site is asked for.
 */
export function samplePaths(paths) {
  const seen = new Set();
  return paths.filter((path) => {
    if (starts(path)) return true;
    const key = path === '/' ? '/' : extension(path);
    if (seen.has(key)) return false;
    seen.add(key);
    return true;
  });
}

/**
 * A version as SemVer 2.0.0 writes it (an optional leading `v`), its core
 * and its pre-release identifiers; null for anything else.
 */
export function parseVersion(text) {
  const match = /^v?(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-((?:0|[1-9]\d*|\d*[A-Za-z-][0-9A-Za-z-]*)(?:\.(?:0|[1-9]\d*|\d*[A-Za-z-][0-9A-Za-z-]*))*))?(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?$/.exec(text ?? '');
  if (!match) return null;
  return { core: match.slice(1, 4).map(BigInt), pre: match[4] ? match[4].split('.') : [] };
}

/**
 * SemVer 2.0.0 precedence (its section 11): below zero when `a` comes
 * before `b`, zero when they rank the same (build metadata is ignored),
 * above zero when after. A pre-release comes before its release;
 * identifiers compare numerically when both are numbers, a number before
 * a word, words in ASCII order, and a shorter list first when the rest
 * are equal.
 */
export function compareVersions(a, b) {
  const [x, y] = [parseVersion(a), parseVersion(b)];
  if (!x || !y) throw new Error(`not a version: ${x ? b : a}`);
  for (let at = 0; at < 3; at++) {
    if (x.core[at] !== y.core[at]) return x.core[at] < y.core[at] ? -1 : 1;
  }
  if (x.pre.length === 0 && y.pre.length === 0) return 0;
  if (x.pre.length === 0 || y.pre.length === 0) return x.pre.length === 0 ? 1 : -1;
  for (let at = 0; at < Math.min(x.pre.length, y.pre.length); at++) {
    const [p, q] = [x.pre[at], y.pre[at]];
    if (p === q) continue;
    const [pn, qn] = [/^\d+$/.test(p), /^\d+$/.test(q)];
    if (pn && qn) return BigInt(p) < BigInt(q) ? -1 : 1;
    if (pn !== qn) return pn ? -1 : 1;
    return p < q ? -1 : 1;
  }
  return Math.sign(x.pre.length - y.pre.length);
}

/**
 * Why a published release may not go to production: its tag is not a
 * version, or a release of a later version is published already, which
 * app. serves or will (an older fix published after it, 0.3.2 after
 * 0.4.1, would roll app. back). `releases` are the repository's, as
 * GitHub lists them (`tag_name`, `draft`); drafts and tags that are not
 * versions are not releases of the application. A pre-release counts as a
 * release: before 1.0 every release is one.
 */
export function releaseProblems(tag, releases) {
  if (!parseVersion(tag)) return [`the tag ${tag} is not a version`];
  const later = releases
    .filter((release) => !release.draft && parseVersion(release.tag_name))
    .filter((release) => compareVersions(release.tag_name, tag) > 0)
    .map((release) => release.tag_name)
    .sort(compareVersions);
  return later.length === 0 ? [] : [`${later.at(-1)} is published, later than ${tag}: app. keeps the latest release`];
}

/** Whether the release `tag` has Assurance Forge Connect (#1621): 0.7.0 is the first, as ui/src/agents/agentSetup.ts has it. */
function hasConnect(tag) {
  const [, major, minor] = /^(\d+)\.(\d+)\./.exec(tag) ?? [];
  return Number(major) > 0 || Number(minor) >= 7;
}

/** The files the Agents dialog links in a release (`agentFile`, ui/src/agents/agentSetup.ts): Connect and af-mcp for each system, and the bundles. */
export function agentFiles(tag) {
  const name = (rest) => `assurance-forge-${tag}-${rest}`;
  return [
    name('windows-x86_64-af-mcp.exe'),
    name('macos-aarch64-af-mcp'),
    name('linux-x86_64-af-mcp'),
    name('windows-x86_64.mcpb'),
    name('macos-aarch64.mcpb'),
    ...(hasConnect(tag) ? [name('windows-x86_64-connect-setup.exe'), name('macos-aarch64-connect.dmg'), name('linux-x86_64-connect.deb')] : []),
  ];
}

/**
 * The latest published release that has every file the Agents dialog links
 * (#1465), or null: the releases before 0.5.0 have the installers alone.
 * `releases` as `releaseProblems` takes them, with `assets`, their names.
 */
export function agentsRelease(releases) {
  return (
    releases
      .filter((release) => !release.draft && parseVersion(release.tag_name))
      .filter((release) => agentFiles(release.tag_name).every((file) => (release.assets ?? []).includes(file)))
      .map((release) => release.tag_name)
      .sort(compareVersions)
      .at(-1) ?? null
  );
}

/** The repository's releases on stdin, one JSON object to a line. */
function releasesGiven() {
  return readFileSync(0, 'utf8')
    .split(/\r?\n/)
    .filter((line) => line.trim())
    .map((line) => JSON.parse(line));
}

/** The value of `--name` in `args`, or undefined. */
function option(args, name) {
  const at = args.indexOf(`--${name}`);
  return at < 0 ? undefined : args[at + 1];
}

/** The channel each Worker environment's build names: the daily build of main, or a release. */
export const CHANNELS = { daily: 'daily', release: 'release' };

/** What is missing of the core in the build at `dist`, or null: its WebAssembly, whole enough to begin as one, and its worker's script. */
function coreProblem(dist) {
  const paths = sitePaths(dist).filter(starts);
  const cores = paths.filter((path) => /\/af_wasm_bg[^/]*\.wasm$/.test(path));
  if (cores.length !== 1) return `${cores.length} files of the core's WebAssembly (af_wasm_bg*.wasm), not 1`;
  if (!paths.some((path) => path.endsWith('.js'))) return "no script of the core's worker (wasm.worker*.js)";
  const bad = paths.find((path) => path.endsWith('.wasm') && !readFileSync(join(dist, path)).subarray(0, 4).equals(Buffer.from('\0asm')));
  return bad === undefined ? null : `${bad} is not WebAssembly`;
}

/**
 * The site to deploy, in `out`: `public/` with the build and the header
 * file, and beside it what deploys it. Throws, writing nothing, when the
 * header file has a problem, the build does not name itself as asked, or
 * the core is not in it.
 */
export function stage({ dist, out, channel, commit, version, headersFile = HEADERS_FILE, deployDir = HERE }) {
  if (!Object.hasOwn(CHANNELS, channel)) throw new Error(`the channel is daily or release, not ${channel}`);
  const headers = readFileSync(headersFile, 'utf8');
  const problems = headerProblems(headers);
  if (problems.length > 0) throw new Error(`the header file: ${problems.join('; ')}`);
  if (!existsSync(join(dist, 'index.html'))) throw new Error(`no index.html in ${dist}`);
  if (existsSync(join(dist, '_headers'))) throw new Error(`${dist} has a _headers of its own: the header file is deploy/web/_headers`);
  let named;
  try {
    named = JSON.parse(readFileSync(join(dist, 'version.json'), 'utf8'));
  } catch {
    throw new Error(`no version.json in ${dist}: the build does not name itself`);
  }
  if (named.channel !== CHANNELS[channel]) throw new Error(`the build is of channel "${named.channel}", not ${channel}: build it with AF_BUILD_CHANNEL=${channel}`);
  if (!/^[0-9a-f]{40}$/.test(named.commit ?? '')) throw new Error(`the build names no commit (${named.commit})`);
  if (commit !== undefined && named.commit !== commit) throw new Error(`the build is of ${named.commit}, not ${commit}`);
  if (version !== undefined && named.version !== version) throw new Error(`the build is version ${named.version}, not ${version}`);
  if (!/^\d{4}-\d{2}-\d{2}$/.test(named.date ?? '')) throw new Error(`the build names no date (${named.date})`);
  const untyped = sitePaths(dist).map((path) => typeProblem(headers, path)).filter(Boolean);
  if (untyped.length > 0) throw new Error(`the header file: ${untyped.join('; ')}`);
  const core = coreProblem(dist);
  if (core !== null) throw new Error(`the build cannot start: ${core}`);
  if (existsSync(out) && readdirSync(out).length > 0) throw new Error(`${out} is not empty`);
  mkdirSync(join(out, 'public'), { recursive: true });
  cpSync(dist, join(out, 'public'), { recursive: true });
  cpSync(headersFile, join(out, 'public', '_headers'));
  for (const file of DEPLOY_FILES) cpSync(join(deployDir, file), join(out, file));
  return named;
}

/**
 * Whether the site at `origin` serves the build of `commit` with every
 * header of the `/*` rule, and each of `paths` with its Content-Type (the
 * header file's where it names one, with its charset; `application/wasm`
 * for WebAssembly, so a page sent in its place is seen): the problems,
 * none when it does.
 */
export async function liveProblems(origin, commit, { headersFile = HEADERS_FILE, fetcher = fetch, paths = ['/', '/version.json'] } = {}) {
  const problems = [];
  const named = await fetcher(new URL('/version.json', origin), { cache: 'no-store', redirect: 'error' })
    .then((response) => (response.ok ? response.json() : Promise.reject(new Error(`version.json: ${response.status}`))))
    .catch((error) => ({ error: String(error.message ?? error) }));
  if (named.error) problems.push(named.error);
  else if (named.commit !== commit) problems.push(`it serves ${named.commit}, not ${commit}`);
  const page = await fetcher(new URL('/', origin), { cache: 'no-store', redirect: 'error' }).catch((error) => ({ error }));
  if (page.error) {
    problems.push(`the page: ${page.error.message ?? page.error}`);
    return problems;
  }
  if (!page.ok) problems.push(`the page: ${page.status}`);
  const text = readFileSync(headersFile, 'utf8');
  for (const [name, value] of Object.entries(everyResponse(text))) {
    const sent = page.headers.get(name);
    if (sent !== value) problems.push(`${name}: ${sent === null ? 'not sent' : `sent as "${sent}"`}`);
  }
  for (const path of paths) {
    const response = await fetcher(new URL(path, origin), { method: 'HEAD', cache: 'no-store', redirect: 'error' }).catch((error) => ({ error }));
    if (response.error) {
      problems.push(`${path}: ${response.error.message ?? response.error}`);
      continue;
    }
    if (!response.ok) {
      problems.push(`${path}: ${response.status}`);
      continue;
    }
    const sent = response.headers.get('content-type');
    const named = headersFor(text, path).get('content-type') ?? (extension(path) === 'wasm' ? 'application/wasm' : undefined);
    if (sent === null) problems.push(`${path}: no Content-Type`);
    else if (named !== undefined && sent !== named) problems.push(`${path}: Content-Type sent as "${sent}", not "${named}"`);
  }
  return problems;
}

/** The TLS versions only 1.2 and 1.3 may be instead of. */
const OLD_TLS = ['TLSv1', 'TLSv1.1'];

/**
 * The options of a probe of one TLS version. For 1.2 and 1.3, a client's
 * defaults: the certificate checked for the name against the public
 * roots, the default ciphers. For 1.0 and 1.1, every cipher at security
 * level 0, which lets this client offer an old version at all, so that a
 * refusal is the host's; what certificate comes back then does not matter.
 */
export function tlsOptions(hostname, port, version) {
  const options = { host: hostname, port, servername: hostname, minVersion: version, maxVersion: version };
  if (OLD_TLS.includes(version)) options.ciphers = 'DEFAULT:@SECLEVEL=0';
  return options;
}

/**
 * What a handshake that failed says of its version: 'refused' only when
 * the host answered that it does not speak it (TLS's protocol_version
 * alert, or OpenSSL's unsupported protocol); anything else, a reset, a
 * handshake failure or a reply that is not TLS, could not tell.
 */
export function tlsAnswer(error) {
  return ['ERR_SSL_TLSV1_ALERT_PROTOCOL_VERSION', 'ERR_SSL_UNSUPPORTED_PROTOCOL'].includes(error.code) ? 'refused' : `${error.code ?? ''} ${error.message}`.trim();
}

/**
 * How the host behind the site is reached, the network's side of it: the
 * TLS versions it accepts, its certificate, and the requests it refuses.
 * The default probe makes the connections; a test gives its own.
 */
export const PROBE = {
  /** 'accepted' (and for 1.2 and 1.3 the certificate trusted), 'refused' by the host, or why it could not tell. */
  tls: (hostname, version, port = 443) =>
    new Promise((done) => {
      const socket = tlsConnect(tlsOptions(hostname, port, version));
      socket.setTimeout(15000, () => socket.destroy(new Error('no answer in 15 seconds')));
      socket.on('secureConnect', () => {
        socket.end();
        done('accepted');
      });
      socket.on('error', (error) => done(tlsAnswer(error)));
    }),
  /** The status and Location of one request, followed nowhere, its body unread. */
  request: (url, method) =>
    new Promise((done) => {
      const send = url.startsWith('https:') ? httpsRequest : httpRequest;
      const request = send(url, { method, timeout: 15000 }, (response) => {
        response.resume();
        done({ status: response.statusCode, location: response.headers.location ?? null });
      });
      request.on('timeout', () => request.destroy(new Error('no answer in 15 seconds')));
      request.on('error', (error) => done({ error: error.message }));
      request.end();
    }),
};

/**
 * What the host at `origin` does that ASVS 5.0 forbids: TLS below 1.2
 * accepted, or 1.2 or 1.3 not with a trusted certificate (V12.1.1,
 * V12.2.2); plain HTTP answered but by a redirect to the same address
 * over HTTPS (V12.2.1); `TRACE` answered (V13.4.4); a folder listed
 * (V13.4.3). Each finding's `text`; `zone` when it is the Cloudflare zone's
 * setting, the maintainer's in its dashboard, not the repository's (all but
 * the listing, which is the Worker's static assets); `unsure` when a probe
 * could not tell. None when it does nothing of these.
 */
export async function hostProblems(origin, { probe = PROBE } = {}) {
  const findings = [];
  const found = (text, { zone = true, unsure = false } = {}) => findings.push({ text, zone, unsure });
  const url = new URL(origin);
  const port = Number(url.port || 443);
  for (const version of OLD_TLS) {
    const answer = await probe.tls(url.hostname, version, port);
    if (answer === 'accepted') found(`${version}: accepted, where only 1.2 and 1.3 may be`);
    else if (answer !== 'refused') found(`${version}: could not tell (${answer}), where only 1.2 and 1.3 may be`, { unsure: true });
  }
  for (const version of ['TLSv1.2', 'TLSv1.3']) {
    const answer = await probe.tls(url.hostname, version, port);
    if (answer !== 'accepted') found(`${version}: ${answer}`, { unsure: answer !== 'refused' });
  }
  const plain = new URL('/version.json', origin);
  plain.protocol = 'http:';
  plain.port = '';
  const secure = new URL('/version.json', origin).href;
  const redirect = await probe.request(plain.href, 'GET');
  if (![301, 308].includes(redirect.status) || redirect.location !== secure) found(`${plain.href}: ${redirect.error ?? `${redirect.status} to ${redirect.location}`}, not a permanent redirect to ${secure}`, { unsure: Boolean(redirect.error) });
  const trace = await probe.request(new URL('/', origin).href, 'TRACE');
  if (!(trace.status >= 400)) found(`TRACE: ${trace.error ?? trace.status}, not refused`, { unsure: Boolean(trace.error) });
  const folder = await probe.request(new URL('/assets/', origin).href, 'GET');
  if (folder.status !== 404) found(`/assets/: ${folder.error ?? folder.status}, not 404`, { zone: false, unsure: Boolean(folder.error) });
  return findings;
}

/** A line for the run's log that GitHub Actions shows as a warning on the run. */
const warning = (line) => console.log(process.env.GITHUB_ACTIONS === 'true' ? `::warning title=The host's settings::${line}` : `warning: ${line}`);

/**
 * `site.mjs live`: whether the site at `origin` serves `commit` with the
 * file's headers and types, then how its host answers, asked again every
 * `pause` until each answer is sure or `wait` seconds pass. 0 when the
 * site is right: what the repository sets (the headers, the types, the
 * Worker's listing) fails the deploy; what is the zone's setting in
 * Cloudflare (its TLS versions, certificate, redirect, `TRACE`) is
 * reported as a warning and does not, so a deploy is not counted failed,
 * and made again each night, for a setting no deploy can change.
 */
export async function liveCheck(origin, commit, { headersFile, paths, fetcher, probe, wait = 120, pause = 10000, sleep = (ms) => new Promise((done) => setTimeout(done, ms)), log = console.log, warn = warning, error = console.error } = {}) {
  const until = Date.now() + wait * 1000;
  for (;;) {
    const problems = await liveProblems(origin, commit, { headersFile, paths, ...(fetcher ? { fetcher } : {}) });
    const findings = problems.length === 0 ? await hostProblems(origin, probe ? { probe } : {}) : [];
    const sure = problems.length === 0 && findings.every((finding) => !finding.unsure && finding.zone);
    if (sure || Date.now() >= until) {
      for (const problem of problems) error(`site: ${origin}: ${problem}`);
      if (problems.length > 0) return 1;
      log(`site: ${origin} serves ${commit} with every header of the file`);
      for (const finding of findings) (finding.zone ? warn : error)(`site: ${origin}: ${finding.text}${finding.zone ? " (the zone's setting in Cloudflare)" : ''}`);
      if (findings.some((finding) => !finding.zone)) return 1;
      if (findings.length === 0) log(`site: ${origin} accepts TLS 1.2 and 1.3 alone, with a trusted certificate, redirects plain HTTP, refuses TRACE and lists no folder`);
      return 0;
    }
    await sleep(pause);
  }
}

async function main(args) {
  const [command, ...rest] = args;
  if (command === 'check') {
    const file = rest[0] ? resolve(rest[0]) : HEADERS_FILE;
    const problems = headerProblems(readFileSync(file, 'utf8'));
    for (const problem of problems) console.error(`site: ${problem}`);
    if (problems.length > 0) return 1;
    console.log(`site: ${file} holds SD16's headers`);
    return 0;
  }
  if (command === 'release') {
    // The repository's releases, one JSON object to a line, on stdin.
    const tag = rest[0];
    if (!tag) throw new Error('release <tag> < releases (one JSON object to a line)');
    const releases = releasesGiven();
    const problems = releaseProblems(tag, releases);
    for (const problem of problems) console.error(`site: ${problem}`);
    if (problems.length > 0) return 1;
    console.log(`site: ${tag} is the latest of ${releases.length} releases`);
    return 0;
  }
  if (command === 'agents') {
    console.log(agentsRelease(releasesGiven()) ?? '');
    return 0;
  }
  if (command === 'stage') {
    const named = stage({
      dist: resolve(option(rest, 'dist') ?? 'ui/dist'),
      out: resolve(option(rest, 'out') ?? ''),
      channel: option(rest, 'channel'),
      commit: option(rest, 'commit'),
      version: option(rest, 'version'),
    });
    console.log(`site: staged ${named.version} (${named.channel}, ${named.date}, ${named.commit}) in ${option(rest, 'out')}`);
    return 0;
  }
  if (command === 'live') {
    const origin = rest[0];
    const commit = option(rest, 'commit');
    if (!origin?.startsWith('https://') || !commit) throw new Error('live <https://host> --commit <sha>');
    const staged = join(HERE, 'public', '_headers');
    const headersFile = option(rest, 'headers') ? resolve(option(rest, 'headers')) : existsSync(staged) ? staged : HEADERS_FILE;
    // The staged site's files, one of each type, when this is the staged copy.
    const publicDir = join(HERE, 'public');
    const paths = existsSync(publicDir) ? samplePaths(sitePaths(publicDir)) : undefined;
    return liveCheck(origin, commit, { headersFile, paths, wait: Number(option(rest, 'wait') ?? 120) });
  }
  console.error('site: check | release | agents | stage | live (see the comment at the top of deploy/web/site.mjs)');
  return 2;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main(process.argv.slice(2)).then(
    (code) => process.exit(code),
    (error) => {
      console.error(`site: ${error.message}`);
      process.exit(1);
    },
  );
}
