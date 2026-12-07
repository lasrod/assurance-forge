// Each documentation system's snippet from the website kit's README, tried in
// a real build (issue #791). For each system it writes a minimal site with
// the sample kit (docs/af/) and the README's snippet as written
// (ui/src/export/kitReadme.ts, read by Node's own type stripping, Node 22.18
// or later), with {script} and {data} filled as the core fills them. The
// Website kit workflow (.github/workflows/website-kit.yml) builds it with the
// system's own tool, then this script serves what was built under a path
// prefix, with the kit's policy, and opens the page in Chromium: the diagram
// must draw, its faces load, and nothing break the policy, fail to load or
// log an error.
//
//   node ui/kit-sites/sites.mjs make <system> <folder>
//   node ui/kit-sites/sites.mjs check <system> <built folder> [<screenshot.png>]
//
// The policy is the kit's, `script-src 'self'; connect-src 'self'; font-src
// 'self'`, with the hash of each inline script the system's own build wrote
// into the page, which the system needs and the kit does not: a script the
// page runs later, inline, is refused as the kit's policy refuses it.
// `check` needs Playwright, from this folder's package.json.

import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { cpSync, existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { dirname, extname, join, normalize, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

import { SNIPPETS } from '../src/export/kitReadme.ts';

const ROOT = fileURLToPath(new URL('../..', import.meta.url));
const HERE = fileURLToPath(new URL('.', import.meta.url));
const KIT = join(ROOT, 'docs', 'af');
const SHORTCODE = join(ROOT, 'crates', 'af-export', 'kit', 'af-diagram.html');
const STEM = 'sacm_example_core_argument';
const SCRIPT = 'af-diagram-1.js';
const DATA = `${STEM}.diagram.json`;
/** The viewer's files, which it loads beside itself. */
const VIEWER = [SCRIPT, 'af-diagram-1.css', `${STEM}.sans.woff2`, `${STEM}.sans-semibold.woff2`, `${STEM}.mono.woff2`, 'OFL.txt'];
/** Where every site is served: under a prefix, as GitHub Pages serves a project's site. */
const PREFIX = '/kit-prefix/';
const POLICY = ["script-src 'self'", "connect-src 'self'", "font-src 'self'"];

/** The page the snippet's element is on, under the prefix, for each system. */
export const PAGES = {
  plain: 'guide/case.html',
  mkdocs: 'guide/case/',
  docusaurus: 'guide/case/',
  sphinx: 'guide/case.html',
  hugo: 'guide/case/',
  antora: 'kit/case.html',
  jekyll: 'guide/case.html',
};

/** The code of each part of `system`'s snippet, filled as the core fills the README. */
function snippet(system, count) {
  const parts = SNIPPETS[system];
  if (parts.length !== count) throw new Error(`${system}'s snippet has ${parts.length} parts, not ${count}: say in sites.mjs where each goes.`);
  return parts.map((code) => (code ?? []).join('\n').replaceAll('{script}', SCRIPT).replaceAll('{data}', DATA));
}

function write(path, text) {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, text);
}

/** The kit's `files` copied into `folder`. */
function kit(folder, files) {
  mkdirSync(folder, { recursive: true });
  for (const name of files) cpSync(join(KIT, name), join(folder, name));
}

/** `text` with `from` replaced by `to`, which must be there once. */
function replaced(text, from, to) {
  if (text.split(from).length !== 2) throw new Error(`The snippet no longer holds ${JSON.stringify(from)} once: say in sites.mjs what fills it.`);
  return text.replace(from, () => to);
}

const html = (title, head, body) =>
  `<!DOCTYPE html>\n<html lang="en">\n<head>\n<meta charset="utf-8">\n<title>${title}</title>\n${head}\n</head>\n<body>\n<h1>${title}</h1>\n${body}\n</body>\n</html>\n`;

const MAKE = {
  plain(site) {
    const [page] = snippet('plain', 1);
    kit(join(site, 'af'), [...VIEWER, DATA]);
    // One folder below the site's root, as the README says.
    write(join(site, 'guide', 'case.html'), html('Case', '', page));
  },

  mkdocs(site) {
    const [config, page] = snippet('mkdocs', 2);
    // No Google Fonts: the site's own fonts would need a policy of their own.
    write(join(site, 'mkdocs.yml'), `site_name: Kit\nsite_url: https://example.org${PREFIX}\ntheme:\n  name: material\n  font: false\n${config}\n`);
    kit(join(site, 'docs', 'af'), [...VIEWER, DATA]);
    write(join(site, 'docs', 'index.md'), '# Kit\n\n[The case](guide/case.md)\n');
    write(join(site, 'docs', 'guide', 'case.md'), `# Case\n\n${page}\n`);
  },

  docusaurus(site) {
    const [config, page] = snippet('docusaurus', 2);
    cpSync(join(HERE, 'docusaurus'), site, { recursive: true });
    const rest = [
      "  title: 'Kit',",
      "  url: 'https://example.org',",
      "  onBrokenLinks: 'throw',",
      "  presets: [['classic', {docs: false, blog: false}]],",
    ].join('\n');
    write(join(site, 'docusaurus.config.js'), `${replaced(replaced(config, "const baseUrl = '/';", `const baseUrl = '${PREFIX}';`), '  // the rest of the configuration', rest)}\n`);
    kit(join(site, 'static', 'af'), [...VIEWER, DATA]);
    write(join(site, 'src', 'pages', 'index.md'), '# Kit\n');
    write(join(site, 'src', 'pages', 'guide', 'case.mdx'), `# Case\n\n${page}\n`);
  },

  sphinx(site) {
    const [config, page] = snippet('sphinx', 2);
    write(join(site, 'conf.py'), `project = "Kit"\n${config}\n`);
    kit(join(site, '_static', 'af'), [...VIEWER, DATA]);
    write(join(site, 'index.rst'), 'Kit\n===\n\n.. toctree::\n\n   guide/case\n');
    write(join(site, 'guide', 'case.rst'), `Case\n====\n\n${page}\n`);
  },

  hugo(site) {
    const [, page] = snippet('hugo', 2);
    write(join(site, 'hugo.toml'), `baseURL = "https://example.org${PREFIX}"\ntitle = "Kit"\ndisableKinds = ["taxonomy", "term", "rss", "sitemap"]\n`);
    cpSync(SHORTCODE, join(site, 'layouts', 'shortcodes', 'af-diagram.html'));
    write(join(site, 'layouts', 'single.html'), html('{{ .Title }}', '', '{{ .Content }}'));
    write(join(site, 'layouts', 'list.html'), html('{{ .Title }}', '', '{{ .Content }}'));
    kit(join(site, 'static', 'af'), [...VIEWER, DATA]);
    write(join(site, 'content', '_index.md'), '---\ntitle: Kit\n---\n');
    write(join(site, 'content', 'guide', 'case.md'), `---\ntitle: Case\n---\n\n${page}\n`);
  },

  antora(site) {
    const [playbook, , partial, page] = snippet('antora', 4);
    cpSync(join(HERE, 'antora'), site, { recursive: true });
    // The default UI, as Antora's own documentation starts a site with it: one
    // build of it, which the workflow fetches beside the playbook and checks by
    // SHA-256 (the project tags no releases of it).
    const bundle = ['  bundle:', '    url: ./ui-bundle.zip'].join('\n');
    write(
      join(site, 'antora-playbook.yml'),
      `site:\n  title: Kit\n  url: https://example.org${PREFIX.slice(0, -1)}\ncontent:\n  sources:\n  - url: ./content\n    branches: HEAD\n${playbook}\n${bundle}\noutput:\n  dir: ./build\n`,
    );
    kit(join(site, 'supplemental-ui', 'af'), VIEWER);
    write(join(site, 'supplemental-ui', 'partials', 'head-meta.hbs'), `${partial}\n`);
    const content = join(site, 'content');
    write(join(content, 'antora.yml'), "name: kit\ntitle: Kit\nversion: ~\n");
    kit(join(content, 'modules', 'ROOT', 'attachments'), [DATA]);
    write(join(content, 'modules', 'ROOT', 'pages', 'index.adoc'), '= Kit\n\nxref:case.adoc[The case]\n');
    write(join(content, 'modules', 'ROOT', 'pages', 'case.adoc'), `= Case\n\n${page}\n`);
    // Antora reads content from a git repository.
    for (const args of [['init', '-q', '-b', 'main'], ['add', '-A'], ['-c', 'user.name=kit', '-c', 'user.email=kit@example.org', 'commit', '-q', '--allow-empty', '-m', 'kit']]) {
      const done = spawnSync('git', args, { cwd: content, stdio: 'inherit' });
      if (done.status !== 0) throw new Error(`git ${args.join(' ')} failed`);
    }
  },

  jekyll(site) {
    const [layout, page] = snippet('jekyll', 2);
    write(join(site, '_config.yml'), `title: Kit\nbaseurl: ${PREFIX.slice(0, -1)}\n`);
    write(join(site, '_layouts', 'default.html'), html('{{ page.title }}', layout, '{{ content }}'));
    kit(join(site, 'af'), [...VIEWER, DATA]);
    write(join(site, 'index.md'), '---\nlayout: default\ntitle: Kit\n---\n');
    write(join(site, 'guide', 'case.md'), `---\nlayout: default\ntitle: Case\n---\n\n${page}\n`);
  },
};

const TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.json': 'application/json',
  '.woff2': 'font/woff2',
  '.woff': 'font/woff',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.ico': 'image/x-icon',
  '.txt': 'text/plain; charset=utf-8',
};

/** The text of each inline script in an HTML page. */
export function inlineScripts(page) {
  const bodies = [];
  for (const [, attributes, body] of page.matchAll(/<script\b([^>]*)>([\s\S]*?)<\/script[^>]*>/gi)) {
    if (!/(?:^|\s)src\s*=/i.test(attributes)) bodies.push(body);
  }
  return bodies;
}

/**
 * The policy for an HTML page: the kit's, and the hash of each inline script
 * the build wrote into it. `check` fails a page whose inline script names the
 * kit, so a snippet cannot pass by an inline script the kit's own policy refuses.
 */
export function policy(page) {
  const hashes = inlineScripts(page).map((body) => `'sha256-${createHash('sha256').update(body, 'utf-8').digest('base64')}'`);
  return POLICY.map((each, n) => (n === 0 ? [each, ...hashes].join(' ') : each)).join('; ');
}

/** Whether an inline script names the kit: the element, the viewer or its files. */
export const namesKit = (body) => /af-diagram|\.diagram\.json|\.woff2/.test(body);

/** The file a path under the prefix names, as a static host finds it: a folder's index.html, or the name with .html. */
function found(site, path) {
  if (!path.startsWith(PREFIX)) return null;
  const file = normalize(join(site, path.slice(PREFIX.length)));
  if (file !== site && !file.startsWith(site + sep)) return null;
  for (const each of [file, join(file, 'index.html'), `${file}.html`]) if (existsSync(each) && statSync(each).isFile()) return each;
  return null;
}

/** `site` served under the prefix on a port the system gives. */
async function served(site) {
  const server = createServer((request, response) => {
    let path;
    try {
      path = decodeURIComponent(new URL(request.url ?? '/', 'http://localhost').pathname);
    } catch {
      response.statusCode = 400;
      response.end();
      return;
    }
    const file = found(site, path);
    if (!file) {
      response.statusCode = 404;
      response.end();
      return;
    }
    const type = TYPES[extname(file)] ?? 'application/octet-stream';
    const bytes = readFileSync(file);
    response.setHeader('Content-Type', type);
    if (type.startsWith('text/html')) response.setHeader('Content-Security-Policy', policy(bytes.toString('utf-8')));
    response.end(bytes);
  });
  await new Promise((done, failed) => {
    server.once('error', failed);
    server.listen(0, '127.0.0.1', done);
  });
  return { origin: `http://127.0.0.1:${server.address().port}`, close: () => (server.closeAllConnections(), new Promise((done) => server.close(done))) };
}

async function check(system, site, picture) {
  const { chromium } = await import('playwright');
  const nodes = JSON.parse(readFileSync(join(KIT, DATA), 'utf-8')).nodes.length;
  const server = await served(resolve(site));
  const browser = await chromium.launch();
  const problems = [];
  try {
    const page = await browser.newPage({ viewport: { width: 1280, height: 1000 } });
    const failed = [];
    // Until the check below adds its own inline script, whose refusal Chromium logs as an error.
    let watching = true;
    page.on('pageerror', (error) => problems.push(`page error: ${error.message}`));
    page.on('console', (message) => {
      if (watching && message.type() === 'error') problems.push(`console error: ${message.text()}`);
    });
    page.on('requestfailed', (request) => failed.push(`${request.url()} (${request.failure()?.errorText})`));
    page.on('response', (response) => {
      if (response.status() >= 400 && !response.url().endsWith('/favicon.ico')) failed.push(`${response.url()} (${response.status()})`);
    });
    await page.addInitScript(() => {
      window.__violations = [];
      document.addEventListener('securitypolicyviolation', (event) => window.__violations.push(`${event.violatedDirective} ${event.blockedURI} at ${event.sourceFile}:${event.lineNumber}`));
    });
    const url = `${server.origin}${PREFIX}${PAGES[system]}`;
    const response = await fetch(url);
    console.log(`${system}: opening ${url} under ${response.headers.get('content-security-policy')}`);
    for (const body of inlineScripts(await response.text())) if (namesKit(body)) problems.push(`an inline script names the kit, which script-src 'self' would refuse: ${body.trim().slice(0, 120)}`);
    await page.goto(url, { waitUntil: 'load' });
    let drawn = 0;
    try {
      await page.locator('af-diagram [role=tree]').waitFor({ state: 'attached', timeout: 30_000 });
      await page.evaluate(() => document.fonts.ready);
      drawn = await page.locator('af-diagram .afv-stage g[data-node]').count();
    } catch (error) {
      problems.push(`the diagram did not draw: ${error.message.split('\n')[0]}`);
    }
    if (drawn !== nodes) problems.push(`${drawn} nodes drawn, not ${nodes}`);
    const faces = await page.evaluate(() => [...document.fonts].map((face) => `${face.family.replaceAll('"', '')} ${face.weight} ${face.status}`));
    const own = faces.filter((face) => face.startsWith('af-diagram-'));
    if (own.length === 0) problems.push('no face of the kit was loaded');
    for (const face of own) if (!face.endsWith(' loaded')) problems.push(`face not loaded: ${face}`);
    const height = await page.locator('af-diagram').first().evaluate((host) => host.getBoundingClientRect().height).catch(() => 0);
    if (height < 200) problems.push(`the element is ${height} px high`);
    await page.waitForTimeout(500);
    for (const each of await page.evaluate(() => window.__violations)) problems.push(`policy violated: ${each}`);
    watching = false;
    // The policy is in force: a script the page adds inline is refused, as one the kit added would be.
    const refused = await page.evaluate(async () => {
      const script = document.createElement('script');
      script.textContent = 'window.__ran = true';
      document.head.append(script);
      await new Promise((done) => setTimeout(done, 100));
      return !window.__ran && window.__violations.some((each) => each.startsWith('script-src'));
    });
    if (!refused) problems.push('the policy is not in force: an inline script the page added ran');
    for (const each of failed) problems.push(`not loaded: ${each}`);
    if (picture) {
      mkdirSync(dirname(picture), { recursive: true });
      await page.locator('af-diagram').first().scrollIntoViewIfNeeded().catch(() => {});
      await page.screenshot({ path: picture, fullPage: true });
    }
    console.log(`${system}: ${drawn} of ${nodes} nodes drawn; faces ${own.join(', ') || 'none'}`);
  } finally {
    await browser.close();
    await server.close();
  }
  for (const problem of problems) console.error(`${system}: ${problem}`);
  if (problems.length > 0) process.exit(1);
  console.log(`${system}: the diagram draws under ${PREFIX}, with no violation of the policy, failed load or error.`);
}

const [command, system, folder, picture] = process.argv.slice(2);
if (!(system in PAGES) || !folder || !['make', 'check'].includes(command)) {
  console.error(`node ui/kit-sites/sites.mjs make|check <${Object.keys(PAGES).join('|')}> <folder> [<screenshot.png>]`);
  process.exit(2);
}
if (command === 'make') {
  MAKE[system](resolve(folder));
  console.log(`${system}: made ${resolve(folder)}`);
} else await check(system, folder, picture);
