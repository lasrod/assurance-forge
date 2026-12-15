// File ▸ Export ▸ Diagram for a Website… (X5 of docs/roadmap/diagram-export.md):
// the browser downloads `<case>.zip`, the website kit, which is unpacked and
// served from a local server under a path prefix (/prefix/af/), as a
// documentation site serves it, with the kit's policy as a header:
// `script-src 'self'; connect-src 'self'; font-src 'self'` and nothing else
// (DX14). A page of its own, with no inline script or style, holds the
// `<af-diagram>` elements. Each attribute works (DX12), `af-select` tells the
// page, two elements on one page share no id and each draws with its own
// faces, the policy holds, and nothing is asked for but the kit's files and
// the page. The kit's own index.html, opened from disk, says how to see the
// diagram, and served shows the diagram and nothing of that (#1226).

import { expect, test, type Locator, type Page, type TestInfo } from '@playwright/test';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { createServer, type Server } from 'node:http';
import type { AddressInfo } from 'node:net';
import { dirname, extname, join, normalize, sep } from 'node:path';
import { pathToFileURL } from 'node:url';

import { toggletipSaid } from './patterns';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);

/** The kit's policy, sent as a header with every file (DX14). */
const POLICY = "default-src 'none'; script-src 'self'; connect-src 'self'; font-src 'self'";

async function opened(page: Page, sample: string, language = 'en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}&lang=${language}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

/** The files of a stored `.zip`, read by its central directory. */
function unzipped(zip: Buffer): Map<string, Buffer> {
  const end = zip.length - 22;
  expect(zip.readUInt32LE(end)).toBe(0x06054b50);
  let at = zip.readUInt32LE(end + 16);
  const files = new Map<string, Buffer>();
  for (let n = zip.readUInt16LE(end + 10); n > 0; n--) {
    expect(zip.readUInt32LE(at)).toBe(0x02014b50);
    const size = zip.readUInt32LE(at + 24);
    const nameLength = zip.readUInt16LE(at + 28);
    const header = zip.readUInt32LE(at + 42);
    const name = zip.subarray(at + 46, at + 46 + nameLength).toString('utf-8');
    const data = header + 30 + zip.readUInt16LE(header + 26) + zip.readUInt16LE(header + 28);
    files.set(name, zip.subarray(data, data + size));
    at += 46 + nameLength;
  }
  return files;
}

/** The menu's and the dialog's words, in each language of the interface. */
const WORDS = {
  en: { file: 'File', exportMenu: 'Export', item: 'Diagram for a Website…', dialog: 'Export a diagram for a website' },
  ja: { file: 'ファイル', exportMenu: '書き出し', item: 'ウェブサイト用のダイアグラム…', dialog: 'ウェブサイト用のダイアグラムを書き出す' },
};

/** File ▸ Export ▸ Diagram for a Website…: its dialog. */
async function kitDialog(page: Page, words = WORDS.en) {
  await page.getByRole('menuitem', { name: words.file, exact: true }).click();
  await page.getByRole('menu', { name: words.file }).getByRole('menuitem', { name: words.exportMenu, exact: true }).click();
  await page.getByRole('menuitem', { name: words.item }).click();
  const dialog = page.getByRole('dialog', { name: words.dialog, exact: true });
  await expect(dialog).toBeVisible();
  return dialog;
}

/** File ▸ Export ▸ Diagram for a Website…, with Modules on when `modules`; the kit's files. */
async function kitOf(page: Page, info: TestInfo, modules = false, words = WORDS.en) {
  const dialog = await kitDialog(page, words);
  if (modules) await dialog.getByTestId('export-page-modules').check();
  const download = page.waitForEvent('download');
  await page.getByTestId('export-page-export').click();
  const done = await download;
  const path = info.outputPath(done.suggestedFilename());
  await done.saveAs(path);
  await expect(page.getByRole('dialog')).toHaveCount(0);
  return { name: done.suggestedFilename(), files: unzipped(readFileSync(path)) };
}

interface Data {
  title: string;
  nodes: { id: string; identifier: string; kind: string; bounds: [number, number, number, number]; away?: unknown }[];
  outline: { node: number; level: number; reference: boolean }[];
  modules?: { title: string; module: { id: string; identifier: string } }[];
}

const TYPES: Record<string, string> = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.json': 'application/json',
  '.woff2': 'font/woff2',
  '.svg': 'image/svg+xml',
  '.txt': 'text/plain; charset=utf-8',
};

/**
 * The folder `root` served on a port the system gives, every file with the
 * kit's policy as a header; the paths asked for are recorded. A file `hold`
 * names is answered once its promise is done.
 */
async function served(root: string, hold: Record<string, Promise<void>> = {}): Promise<{ origin: string; asked: string[]; close: () => Promise<void> }> {
  const asked: string[] = [];
  const server: Server = createServer((request, response) => {
    const path = decodeURIComponent(new URL(request.url ?? '/', 'http://localhost').pathname);
    asked.push(path);
    const file = normalize(join(root, path.endsWith('/') ? `${path}index.html` : path));
    if (!file.startsWith(root + sep)) {
      response.statusCode = 403;
      response.end();
      return;
    }
    try {
      const bytes = readFileSync(file);
      response.setHeader('Content-Type', TYPES[extname(file)] ?? 'application/octet-stream');
      response.setHeader('Content-Security-Policy', POLICY);
      const held = hold[path.slice(path.lastIndexOf('/') + 1)];
      if (held) void held.then(() => response.end(bytes));
      else response.end(bytes);
    } catch {
      response.statusCode = 404;
      response.end();
    }
  });
  await new Promise<void>((resolve, reject) => {
    server.once('error', reject);
    server.listen(0, '127.0.0.1', resolve);
  });
  return {
    origin: `http://127.0.0.1:${(server.address() as AddressInfo).port}`,
    asked,
    // The reader's page may still hold a connection open, which close alone would wait for.
    close: () =>
      new Promise<void>((resolve) => {
        server.close(() => resolve());
        server.closeAllConnections();
      }),
  };
}

/** The kit unpacked into `<site>/prefix/af/`, and `pages` (name and body) beside it in `<site>/prefix/guide/case/`. */
function site(info: TestInfo, files: Map<string, Buffer>, pages: Record<string, string>): string {
  const root = info.outputPath('site');
  for (const [name, bytes] of files) {
    const path = join(root, 'prefix', 'af', ...name.split('/'));
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, bytes);
  }
  for (const [name, body] of Object.entries(pages)) {
    const path = join(root, 'prefix', 'guide', 'case', name);
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, body);
  }
  return root;
}

/** A page with no inline script or style: the viewer as a module, then `body`. */
function htmlPage(body: string, language = 'en', more = ''): string {
  return `<!DOCTYPE html>\n<html lang="${language}">\n<head>\n<meta charset="utf-8">\n<title>A page of a site</title>\n<script type="module" src="../../af/af-diagram-1.js"></script>${more}\n</head>\n<body>\n<h1>A page of a site</h1>\n${body}\n</body>\n</html>\n`;
}

/** `page` at `url`, every request and every violation of the policy recorded. */
async function visit(page: Page, url: string) {
  const requests: string[] = [];
  const errors: string[] = [];
  page.on('request', (request) => requests.push(request.url()));
  page.on('pageerror', (error) => errors.push(error.message));
  await page.addInitScript(() => {
    const seen: string[] = [];
    (window as unknown as { __violations: string[] }).__violations = seen;
    document.addEventListener('securitypolicyviolation', (event) => seen.push(`${event.violatedDirective} ${event.blockedURI}`));
  });
  await page.setViewportSize({ width: 1280, height: 1000 });
  await page.goto(url);
  // Firefox's own request for an icon, which the test's policy refuses, is not the kit's.
  const violations = async () => (await page.evaluate(() => (window as unknown as { __violations: string[] }).__violations)).filter((each) => !each.endsWith('/favicon.ico'));
  return { requests, errors, violations };
}

/** Whether each node of `element` is drawn. */
const drawnNodes = (page: Page, element: string) =>
  page.locator(`${element} .afv-stage g[data-node]`).evaluateAll((all) => all.map((each) => getComputedStyle(each).display !== 'none'));

test('Diagram for a Website… downloads a kit whose elements, served under a prefix and the kit’s policy, draw as chosen and ask for nothing else', async ({ page, context }, info) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi');
  const kit = await kitOf(page, info);
  expect(kit.name).toBe('sacm_example_core_argument.zip');
  await expect(page.getByTestId('status')).toHaveText("Downloaded sacm_example_core_argument.zip: its README.txt says how to put it on a site. It holds every element's text.");
  const stem = 'sacm_example_core_argument';
  expect([...kit.files.keys()].sort()).toEqual(
    [
      'README.txt',
      'index.html',
      'af-diagram-1.js',
      'af-diagram-1.css',
      `${stem}.diagram.json`,
      `${stem}.svg`,
      `${stem}.sans.woff2`,
      `${stem}.sans-semibold.woff2`,
      `${stem}.mono.woff2`,
      'OFL.txt',
      'layouts/shortcodes/af-diagram.html',
    ].sort(),
  );
  const readme = kit.files.get('README.txt')!.toString('utf-8');
  expect(readme).toContain(`<af-diagram src="../af/${stem}.diagram.json"></af-diagram>`);
  expect(readme).toContain("{{< af-diagram src=\"af/" + stem + '.diagram.json" >}}');
  const data = JSON.parse(kit.files.get(`${stem}.diagram.json`)!.toString('utf-8')) as Data;
  const root = data.nodes[data.outline[0].node];
  const child = data.nodes[data.outline[1].node];

  const src = `../../af/${stem}.diagram.json`;
  const server = await served(
    site(info, kit.files, {
      'index.html': htmlPage(
        `<af-diagram id="one" src="${src}" show="${root.identifier} ${child.identifier}" highlight="${child.identifier}"></af-diagram>\n` +
          `<af-diagram id="two" src="${src}" theme="dark" lang="ja" outline="below"></af-diagram>\n` +
          `<af-diagram src="${src}" outline="none" theme="light"></af-diagram>`,
      ),
    }),
  );
  try {
    const reader = await context.newPage();
    const { requests, errors, violations } = await visit(reader, `${server.origin}/prefix/guide/case/`);
    for (const element of ['#one', '#two', 'af-diagram:nth-of-type(3)']) await expect(reader.locator(`${element} [role=tree]`)).toBeAttached();
    await reader.evaluate(() => document.fonts.ready);

    // show: the nodes named, at their places, and the line between them; highlight marks one (DX12).
    expect(await drawnNodes(reader, '#one')).toEqual(data.nodes.map((node) => node === root || node === child));
    await expect(reader.locator('#one .afv-stage .af-edges > g:not(.afv-hide)')).toHaveCount(1);
    await expect(reader.locator('#one [role=treeitem]')).toHaveCount(2);
    await expect(reader.locator('#one .afv-highlight')).toHaveCount(1);
    expect((await drawnNodes(reader, '#two')).every(Boolean)).toBe(true);
    // theme: the second dark, whatever the reader's; the third light. lang: the second's words Japanese.
    const ground = (element: string) => reader.locator(element).evaluate((host) => getComputedStyle(host.shadowRoot!.querySelector('.afv-stage')!).backgroundColor);
    expect(await ground('#two')).toBe('rgb(10, 13, 18)');
    expect(await ground('af-diagram:nth-of-type(3)')).toBe('rgb(228, 233, 239)');
    await expect(reader.locator('#two .afv-fit')).toHaveAttribute('aria-label', '全体を表示');
    await expect(reader.locator('#one .afv-fit')).toHaveAttribute('aria-label', 'Fit to view');
    // Each viewer fills its element, 70% of the window high, and no more.
    for (const element of ['#one', '#two', 'af-diagram:nth-of-type(3)']) {
      const heights = await reader.locator(element).evaluate((host) => [host.getBoundingClientRect().height, host.shadowRoot!.querySelector('.af-viewer')!.getBoundingClientRect().height]);
      expect(heights).toEqual([700, 700]);
    }
    // outline: beside, below, and none until its button is pressed.
    const navigatorBox = async (element: string) => (await reader.locator(`${element} .afv-navigator`).boundingBox())!;
    const stageBox = async (element: string) => (await reader.locator(`${element} .afv-stage`).boundingBox())!;
    expect((await navigatorBox('#one')).x).toBeGreaterThan((await stageBox('#one')).x + 100);
    await reader.locator('#two').scrollIntoViewIfNeeded();
    expect((await navigatorBox('#two')).y).toBeGreaterThan((await stageBox('#two')).y + 100);
    await expect(reader.locator('af-diagram:nth-of-type(3) .afv-navigator')).toBeHidden();
    await reader.locator('af-diagram:nth-of-type(3) .afv-navigator-toggle').click();
    await expect(reader.locator('af-diagram:nth-of-type(3) .afv-navigator')).toBeVisible();
    // The titles are not headings: the page's own outline stays its own.
    await expect(reader.getByRole('heading')).toHaveCount(1);

    // Each element's ids start with its own prefix, and no two elements share one.
    const ids = await reader.locator('af-diagram').evaluateAll((hosts) => hosts.map((host) => [...host.shadowRoot!.querySelectorAll('[id]')].map((each) => each.id)));
    const prefixes = ids.map((each) => new Set(each.map((id) => /^af-diagram-\d+-/.exec(id)?.[0] ?? '')));
    for (const each of prefixes) expect([...each]).toHaveLength(1);
    expect(new Set(prefixes.map((each) => [...each][0])).size).toBe(3);
    // Each draws with faces of its own, loaded beside the viewer, under the policy.
    const faces = await reader.evaluate(() => [...document.fonts].map((face) => `${face.family.replaceAll('"', '')} ${face.weight} ${face.status}`));
    expect(faces.length).toBeGreaterThan(0);
    for (const face of faces) expect(face).toMatch(/^af-diagram-\d+-(sans|sans-jp|mono) (400|600) loaded$/);
    const family = await reader.locator('#one .afv-stage text.af-sans').first().evaluate((text) => getComputedStyle(text).fontFamily);
    expect(family).toMatch(/^"?af-diagram-\d+-sans"?,/);

    // Nothing but the page and the kit's own files is asked for, each once, and nothing breaks the policy.
    expect(await violations()).toEqual([]);
    expect(errors).toEqual([]);
    const own = new Set([
      `${server.origin}/prefix/guide/case/`,
      `${server.origin}/prefix/af/af-diagram-1.js`,
      `${server.origin}/prefix/af/af-diagram-1.css`,
      `${server.origin}/prefix/af/${stem}.diagram.json`,
      `${server.origin}/prefix/af/${stem}.sans.woff2`,
      `${server.origin}/prefix/af/${stem}.sans-semibold.woff2`,
      `${server.origin}/prefix/af/${stem}.mono.woff2`,
    ]);
    // The browser's own request for an icon is not the kit's.
    expect(requests.filter((url) => !own.has(url) && !url.endsWith('/favicon.ico'))).toEqual([]);
    expect(server.asked.filter((path) => path.endsWith('.diagram.json'))).toHaveLength(1);

    // The policy is in force: a style or a script put in the page now is refused.
    const injected = await reader.evaluate(() => {
      const style = document.createElement('style');
      style.textContent = 'h1 { color: rgb(255, 0, 0) !important }';
      document.head.append(style);
      const script = document.createElement('script');
      script.textContent = 'window.__ran = true';
      document.body.append(script);
      return { red: getComputedStyle(document.querySelector('h1')!).color === 'rgb(255, 0, 0)', ran: (window as unknown as { __ran?: boolean }).__ran ?? false };
    });
    expect(injected).toEqual({ red: false, ran: false });
    await reader.locator('#one').scrollIntoViewIfNeeded();
    await reader.screenshot({ path: info.outputPath('kit-page.png'), fullPage: true });
  } finally {
    await server.close();
  }
});

test('af-select tells the page the reader’s choice, selected moves it both ways, and a new show adds nodes without moving the others', async ({ page, context }, info) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi');
  const kit = await kitOf(page, info);
  const stem = 'sacm_example_core_argument';
  const data = JSON.parse(kit.files.get(`${stem}.diagram.json`)!.toString('utf-8')) as Data;
  const root = data.nodes[data.outline[0].node];
  const child = data.nodes[data.outline[1].node];
  const server = await served(
    site(info, kit.files, {
      'index.html': htmlPage(`<af-diagram id="case" src="../../af/${stem}.diagram.json" show="${root.identifier}"></af-diagram>`),
    }),
  );
  try {
    const reader = await context.newPage();
    const { violations } = await visit(reader, `${server.origin}/prefix/guide/case/`);
    await expect(reader.locator('#case [role=treeitem]')).toHaveCount(1);
    await reader.evaluate(() => {
      const seen: unknown[] = [];
      (window as unknown as { __chosen: unknown[] }).__chosen = seen;
      document.addEventListener('af-select', (event) => seen.push((event as CustomEvent).detail));
    });
    const chosen = () => reader.evaluate(() => (window as unknown as { __chosen: { identifier: string; selected: string; kind: string }[] }).__chosen);

    // The reader clicks the node: the page is told, and `selected` says it.
    const rootBox = async () => (await reader.locator(`#case .afv-stage g[data-node="${data.nodes.indexOf(root)}"]`).boundingBox())!;
    await reader.locator(`#case .afv-stage g[data-node="${data.nodes.indexOf(root)}"]`).click();
    await expect.poll(chosen).toEqual([expect.objectContaining({ identifier: root.identifier, selected: root.identifier, kind: root.kind })]);
    await expect(reader.locator('#case')).toHaveAttribute('selected', root.identifier);
    // A link names the node in the element of that id (DX21).
    expect(await reader.evaluate(() => location.hash)).toBe(`#case.${encodeURIComponent(root.identifier)}`);
    // Where it is drawn on the screen once its details are open, which a later subset leaves where it is.
    await expect(reader.locator('#case .afv-details')).toBeVisible();
    await reader.waitForTimeout(100);
    const before = await rootBox();

    // The page grows the subset: the node shown before stays where it was (DX12, "without jumping").
    await reader.locator('#case').evaluate((host, names) => host.setAttribute('show', names), `${root.identifier} ${child.identifier}`);
    await expect(reader.locator('#case [role=treeitem]')).toHaveCount(2);
    await expect
      .poll(async () => {
        const after = await rootBox();
        return Math.abs(after.x - before.x) + Math.abs(after.y - before.y);
      })
      .toBeLessThan(1);

    // The page selects: the row follows, and the page is not told of its own choice.
    await reader.locator('#case').evaluate((host, name) => host.setAttribute('selected', name), child.identifier);
    await expect(reader.locator(`#case [role=treeitem][aria-selected=true]`)).toHaveAttribute('data-node', String(data.nodes.indexOf(child)));
    expect(await chosen()).toHaveLength(1);
    // The page's choice leaves the address as the reader's choice left it.
    expect(await reader.evaluate(() => location.hash)).toBe(`#case.${encodeURIComponent(root.identifier)}`);
    // The reader chooses again, and the page sets back what it set before: the selection moves back.
    await reader.locator(`#case [role=treeitem][data-node="${data.nodes.indexOf(root)}"]`).click();
    await expect(reader.locator('#case')).toHaveAttribute('selected', root.identifier);
    await reader.locator('#case').evaluate((host, name) => host.setAttribute('selected', name), child.identifier);
    await expect(reader.locator(`#case [role=treeitem][aria-selected=true]`)).toHaveAttribute('data-node', String(data.nodes.indexOf(child)));
    // The page takes `selected` away: nothing is selected, and a redraw selects nothing again.
    await reader.locator('#case').evaluate((host) => host.removeAttribute('selected'));
    await expect(reader.locator(`#case [role=treeitem][aria-selected=true]`)).toHaveCount(0);
    await expect(reader.locator('#case .afv-details')).toBeHidden();
    // highlight added by the page marks the node.
    await reader.locator('#case').evaluate((host, name) => host.setAttribute('highlight', name), child.identifier);
    await expect(reader.locator('#case .afv-highlight')).toHaveCount(1);
    await expect(reader.locator(`#case [role=treeitem][aria-selected=true]`)).toHaveCount(0);
    // The theme set by the page; the Dark button sets it too.
    await reader.locator('#case').evaluate((host) => host.setAttribute('theme', 'dark'));
    await expect(reader.locator('#case .afv-dark')).toHaveAttribute('aria-pressed', 'true');
    await reader.locator('#case .afv-dark').click();
    await expect(reader.locator('#case')).toHaveAttribute('theme', 'light');
    expect(await violations()).toEqual([]);
  } finally {
    await server.close();
  }
});

test('view opens a module, a second copy of the viewer defines nothing again, and data of another major is refused in its place', async ({ page, context }, info) => {
  await opened(page, 'modular.sacm.xmi');
  const kit = await kitOf(page, info, true);
  const stem = 'modular';
  const json = kit.files.get(`${stem}.diagram.json`)!.toString('utf-8');
  const data = JSON.parse(json) as Data;
  const module = data.modules![0];
  const later = JSON.stringify({ ...JSON.parse(json), version: 2 });
  const files = new Map(kit.files);
  files.set('later.diagram.json', Buffer.from(later));
  const server = await served(
    site(info, files, {
      'index.html': htmlPage(
        `<af-diagram id="m" src="../../af/${stem}.diagram.json" view="${module.module.identifier}"></af-diagram>\n<af-diagram id="later" src="../../af/later.diagram.json"></af-diagram>`,
        'en',
        // The same viewer again, under another address: its define is guarded.
        '\n<script type="module" src="../../af/af-diagram-1.js?again"></script>',
      ),
    }),
  );
  try {
    const reader = await context.newPage();
    const { errors, violations } = await visit(reader, `${server.origin}/prefix/guide/case/`);
    await expect(reader.locator('#m .afv-title')).toHaveText(module.title);
    await expect(reader.locator('#m .afv-view-picker')).toHaveValue('1');
    // Another major: said in the diagram's place, in the page's language (DX22).
    await expect(reader.locator('#later .afv-refused')).toHaveText(
      'This diagram is of format version 2, which this viewer cannot show. Export it again, or open it with the viewer of that version.',
    );
    // The page changes the view.
    await reader.locator('#m').evaluate((host) => host.removeAttribute('view'));
    await expect(reader.locator('#m .afv-title')).toHaveText(data.title);
    expect(await reader.evaluate(() => typeof customElements.get('af-diagram'))).toBe('function');
    expect(errors).toEqual([]);
    expect(await violations()).toEqual([]);
  } finally {
    await server.close();
  }
});

/** What the kit's page says where it cannot show the diagram, paragraph by paragraph, then the command. */
const UNOPENED = {
  en: [
    'This diagram needs a web server and JavaScript. A page opened from disk cannot show it.',
    'To see it on this computer, unpack the .zip and run this in its folder. It needs Python; on macOS and Linux, write python3.',
    'Then open http://127.0.0.1:8000/ in the browser.',
    'File ▸ Export ▸ Interactive Diagram… in Assurance Forge makes a diagram in one file, which opens with a double-click and can be sent to someone.',
  ],
  ja: [
    'このダイアグラムの表示には、ウェブサーバーと JavaScript が必要です。ディスクから開いたページでは表示できません。',
    'このコンピューターで見るには、.zip を展開し、そのフォルダーで次のコマンドを実行します。Python が必要です。macOS と Linux では python の代わりに python3 と入力します。',
    '次に、ブラウザーで http://127.0.0.1:8000/ を開きます。',
    'Assurance Forge の「ファイル ▸ 書き出し ▸ インタラクティブなダイアグラム…」を使うと、ダブルクリックで開け、人にも送れる、1 ファイルにまとめたダイアグラムを作れます。',
  ],
};
const COMMAND = 'python -m http.server --bind 127.0.0.1';

for (const language of ['en', 'ja'] as const) {
  test(`the kit’s page opened from disk says how to see the diagram, and which export opens by itself (#1226, ${language})`, async ({ page, playwright, browserName }, info) => {
    await opened(page, 'sacm_example_core_argument.sacm.xmi', language);
    const kit = await kitOf(page, info, false, WORDS[language]);
    const url = pathToFileURL(join(site(info, kit.files, {}), 'prefix', 'af', 'index.html')).href;
    // Playwright's Firefox lets a page opened from disk read the files beside it, which the reader's does not.
    const browser = await playwright[browserName].launch(browserName === 'firefox' ? { firefoxUserPrefs: { 'security.fileuri.strict_origin_policy': true } } : {});
    try {
      const reader = await browser.newPage();
      await reader.goto(url);
      await expect(reader.locator('html')).toHaveAttribute('lang', language);
      // Plain text in the element's place, for the eye and for a screen reader alike.
      await expect(reader.locator('af-diagram p')).toHaveText(UNOPENED[language]);
      for (const said of UNOPENED[language]) await expect(reader.getByText(said, { exact: true })).toBeVisible();
      await expect(reader.getByRole('code')).toHaveText(COMMAND);
      await expect(reader.getByRole('code')).toBeVisible();
      expect(await reader.evaluate(() => customElements.get('af-diagram') === undefined)).toBe(true);
      // The README gives the same command.
      expect(kit.files.get('README.txt')!.toString('utf-8')).toContain(COMMAND);
      await reader.screenshot({ path: info.outputPath('from-disk.png') });
    } finally {
      await browser.close();
    }
  });
}

test('the kit’s page served shows the diagram; what it says from disk is not drawn while the viewer loads, and neither drawn nor read after (#1226)', async ({ page, context }, info) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi');
  const kit = await kitOf(page, info);
  let load = () => {};
  const server = await served(site(info, kit.files, {}), { 'af-diagram-1.js': new Promise<void>((resolve) => (load = resolve)) });
  try {
    const reader = await context.newPage();
    const going = reader.goto(`${server.origin}/prefix/af/`);
    await expect.poll(() => server.asked.some((path) => path.endsWith('/af-diagram-1.js'))).toBe(true);
    await reader.waitForSelector('af-diagram pre', { state: 'attached' });
    // Long enough for a page whose drawing nothing holds to have drawn its text.
    await reader.waitForTimeout(500);
    const before = await reader.evaluate(() => ({ holds: 'blocking' in HTMLScriptElement.prototype, painted: performance.getEntriesByType('paint').length }));
    // Firefox has no `blocking="render"`: over a connection this slow, it draws the text until the viewer loads.
    if (before.holds) expect(before.painted).toBe(0);
    load();
    await going;
    await expect(reader.locator('af-diagram [role=tree]')).toBeAttached();
    // The text is still in the element, drawn nowhere and named to no one.
    await expect(reader.locator('af-diagram > p')).toHaveCount(4);
    for (const said of await reader.locator('af-diagram > p, af-diagram > pre').all()) await expect(said).toBeHidden();
    const read = await reader.locator('body').ariaSnapshot();
    expect(read).toContain('tree');
    for (const words of [...UNOPENED.en, COMMAND]) expect(read).not.toContain(words);
    await reader.screenshot({ path: info.outputPath('served.png') });
  } finally {
    load();
    await server.close();
  }
});

/** How far the choices start under the dialog's title. */
const underTitle = (dialog: Locator) =>
  dialog.evaluate((host) => host.querySelector('legend')!.getBoundingClientRect().top - host.querySelector('h2')!.getBoundingClientRect().bottom);

test('the kit’s dialog says behind a (?) that its page needs a web server, and which export does not (#1226)', async ({ page }, info) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi');
  const dialog = await kitDialog(page);
  // It opens on itself, as without the (?), named by its title alone.
  await expect(dialog).toBeFocused();
  const about = dialog.getByTestId('export-kit-tip');
  await about.getByRole('button', { name: 'About the website kit' }).click();
  await expect(await toggletipSaid(about)).toHaveText('The exported page needs a web server. File ▸ Export ▸ Interactive Diagram… makes a file that opens with a double-click.');
  await page.screenshot({ path: info.outputPath('kit-dialog.png') });
  // The (?) takes nothing of the room between the title and what is under it.
  expect(await underTitle(dialog)).toBeGreaterThanOrEqual(12);
  // Escape closes the (?)'s text first, then the dialog.
  await page.keyboard.press('Escape');
  await expect(dialog).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(page.getByRole('dialog')).toHaveCount(0);
  // Interactive Diagram…, the file itself, has nothing to say of it.
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name: 'Export', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Interactive Diagram…' }).click();
  await expect(page.getByRole('dialog', { name: 'Export an interactive diagram' }).getByRole('button', { name: /^About/ })).toHaveCount(0);
});

// #1246: the (?) by the title was alone on a line where the title filled its
// own, and sat about 3 px under the title's centre line. DATUM centres it on
// the title's small letters, which is 2 px under the middle of their line.
for (const language of ['en', 'ja'] as const) {
  test(`the (?) stays with the last word of the dialog's title, level with it, at any width, in ${language} (#1246)`, async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 900 });
    await page.goto(`/?sample=prechecks.sacm.xmi&theme=light&lang=${language}`);
    await expect.poll(() => page.evaluate(() => window.__assuranceForge?.revision)).toBe(1);
    const dialog = await kitDialog(page, WORDS[language]);
    for (const width of [1280, 340, 325, 320, 317, 314, 310]) {
      await page.setViewportSize({ width, height: 900 });
      const at = await dialog.evaluate((element) => {
        const title = element.querySelector('.datum-dialog-title')!;
        const words = document.createRange();
        words.selectNodeContents(title);
        const lines = [...words.getClientRects()];
        const last = lines[lines.length - 1]!;
        const tip = element.querySelector('.datum-dialog-title-row button')!.getBoundingClientRect();
        return { apart: (tip.top + tip.bottom) / 2 - (last.top + last.bottom) / 2, after: tip.right - last.right };
      });
      expect(Math.abs(at.apart), `${width} px wide: off the last line's centre`).toBeLessThanOrEqual(2);
      expect(at.after, `${width} px wide: after the last word`).toBeGreaterThan(0);
    }
  });
}
