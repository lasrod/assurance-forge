// Evidence locations, problems and review findings in the interactive export
// (X7 of docs/roadmap/diagram-export.md, DX15 and DX16): each a checkbox of
// what readers can see, off by default and kept per user; a location a link
// only when it is a web or mail address, with rel="noopener noreferrer", and
// a path or an address that runs something shown as text; problems on their
// nodes in the app's own words and open findings with their guidelines, never
// a reviewer's or an agent's name; nothing requested and the page's policy
// held, in English and Japanese, light and dark. The files are opened from
// disk. WebKit reports the style Playwright puts in a page to take a
// screenshot as a violation of its policy: the page is checked before each.

import { expect, test, type Page, type TestInfo } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';

const SAMPLE = 'export-reading.sacm.xmi';
/** The review of the sample (crates/af-api/tests/export.rs writes it): F1 by Alice Example, F2 by the agent Claude Code, F3 resolved by Bob Example, F4 on Sn5. */
const REPORT = readFileSync(fileURLToPath(new URL('./fixtures/export-reading.review.json', import.meta.url)), 'utf-8');
/** The names the review holds, which an export never does (DX16). */
const NAMES = ['Alice Example', 'Bob Example', 'Claude Code'];

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);

type Key = 'evidence' | 'problems' | 'findings';
type Choice = Partial<Record<Key | 'descriptions' | 'glossary' | 'sacm', boolean>>;
type Language = 'en' | 'ja';

const WORDS = {
  en: { file: 'File', exportMenu: 'Export', item: 'Interactive Diagram…', kit: 'Diagram for a Website…', review: /^Review \(\d+\)$/ },
  ja: { file: 'ファイル', exportMenu: '書き出し', item: 'インタラクティブなダイアグラム…', kit: 'ウェブサイト用のダイアグラム…', review: /^レビュー ?[(（]\d+[)）]$/ },
};

/** The sample opened with its review, in `language`. */
async function opened(page: Page, language: Language = 'en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}&lang=${language}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await page.getByTestId('open-review-file').setInputFiles({ name: 'export-reading.review.json', mimeType: 'application/json', buffer: Buffer.from(REPORT) });
  await expect(page.getByRole('tab', { name: WORDS[language].review }).or(page.locator('.datum-rail').getByRole('button', { name: WORDS[language].review })).filter({ visible: true }).first()).toBeVisible();
}

/** File ▸ Export ▸ `item`'s dialog, opened. */
async function dialogOpened(page: Page, language: Language = 'en', item: 'item' | 'kit' = 'item') {
  const words = WORDS[language];
  await page.getByRole('menuitem', { name: words.file, exact: true }).click();
  await page.getByRole('menu', { name: words.file }).getByRole('menuitem', { name: words.exportMenu, exact: true }).click();
  await page.getByRole('menuitem', { name: words[item] }).click();
  await expect(page.getByRole('dialog')).toBeVisible();
}

/** Interactive Diagram… with the checkboxes as `choice` says, exported, the file kept in the test's output. */
async function exported(page: Page, info: TestInfo, choice: Choice = {}, language: Language = 'en') {
  await dialogOpened(page, language);
  for (const [key, on] of Object.entries(choice)) {
    const box = page.getByTestId(`export-page-${key}`);
    if ((await box.isChecked()) !== on) await box.click();
  }
  const download = page.waitForEvent('download');
  await page.getByTestId('export-page-export').click();
  const done = await download;
  const name = `${language}_${Object.entries(choice)
    .map(([key, on]) => `${key}-${on ? 'on' : 'off'}`)
    .join('_')}-${done.suggestedFilename()}`;
  const path = info.outputPath(name);
  await done.saveAs(path);
  await expect(page.getByRole('dialog')).toHaveCount(0);
  return { path, html: readFileSync(path, 'utf-8') };
}

interface Node {
  id: string;
  identifier: string;
  locations?: string[];
  problems?: number[];
  findings?: number[];
  mark?: [number, number];
}
interface Data {
  nodes: Node[];
  problems?: { code: string; severity: string }[];
  findings?: { id: string; node: string }[];
}

function dataOf(html: string): Data {
  const start = html.indexOf('<script type="application/json" id="af-data">');
  const open = html.indexOf('>', start) + 1;
  return JSON.parse(html.slice(open, html.indexOf('</script>', open))) as Data;
}

/** The file at `path` opened from disk, with every request, dialog and violation of its policy recorded. */
async function openedFromDisk(page: Page, path: string) {
  const requests: string[] = [];
  const dialogs: string[] = [];
  page.on('request', (request) => requests.push(request.url()));
  page.on('dialog', (dialog) => {
    dialogs.push(dialog.message());
    void dialog.dismiss();
  });
  await page.addInitScript(() => {
    const seen: string[] = [];
    (window as unknown as { __violations: string[] }).__violations = seen;
    document.addEventListener('securitypolicyviolation', (event) => seen.push(`${event.violatedDirective} ${event.blockedURI}`));
  });
  const url = pathToFileURL(path).href;
  await page.goto(url);
  await expect(page.locator('#case [role=tree]')).toBeVisible();
  await page.evaluate(() => document.fonts.ready);
  const seen = () => page.evaluate(() => (window as unknown as { __violations: string[] }).__violations);
  let taken = 0;
  const violations = async () => (await seen()).slice(taken);
  const outside = () => requests.filter((each) => !each.startsWith('data:') && each.split('#')[0] !== url);
  /** A screenshot, the page having broken no policy before it. */
  const shot = async (path: string) => {
    expect(await violations()).toEqual([]);
    await page.screenshot({ path });
    await page.waitForTimeout(50);
    taken = (await seen()).length;
  };
  return { violations, outside, shot, dialogs, url };
}

const indexOf = (data: Data, identifier: string) => data.nodes.findIndex((node) => node.identifier === identifier);
/** A node's own row in the Argument Navigator, chosen: its details shown. */
async function choose(page: Page, data: Data, identifier: string) {
  await page.locator(`#case [role=treeitem][data-node="${indexOf(data, identifier)}"]:not(.afv-reference)`).click();
  await expect(page.locator('#case .afv-details')).toBeVisible();
}
const details = (page: Page) => page.locator('#case .afv-details');

test('each is offered off, carried only when its checkbox is on, and kept for the next export', async ({ page, context }, info) => {
  test.slow();
  await opened(page);
  await dialogOpened(page);
  for (const key of ['evidence', 'problems', 'findings'] as const) await expect(page.getByTestId(`export-page-${key}`)).toBeChecked({ checked: false });
  await expect(page.getByTestId('export-page-evidence')).toHaveAccessibleName('Evidence locations');
  await expect(page.getByTestId('export-page-problems')).toHaveAccessibleName('Problems');
  await expect(page.getByTestId('export-page-findings')).toHaveAccessibleName('Review findings');
  await page.getByRole('dialog').screenshot({ path: info.outputPath('dialog-en.png') });
  await page.getByRole('button', { name: 'Cancel' }).click();

  // Off: nothing of any of them in the file or on the page.
  const off = await exported(page, info, { evidence: false, problems: false, findings: false });
  const none = dataOf(off.html);
  expect(none.problems).toBeUndefined();
  expect(none.findings).toBeUndefined();
  expect(none.nodes.some((node) => node.locations || node.problems || node.findings || node.mark)).toBe(false);
  // The viewer's own words name every code; the data names none of them.
  for (const text of ['https://example.org', 'javascript:', 'brake-report', 'AF-GSN-005', 'Acceptably safe', 'EV.4']) expect(JSON.stringify(none), text).not.toContain(text);
  const bare = await context.newPage();
  await openedFromDisk(bare, off.path);
  await expect(bare.locator('#case .afv-problem-mark')).toHaveCount(0);
  await choose(bare, none, 'Sn1');
  await expect(details(bare).locator('.afv-location')).toHaveCount(0);
  await choose(bare, none, 'G3');
  await expect(details(bare).locator('.afv-problems, .afv-findings')).toHaveCount(0);
  await bare.close();

  // Each alone carries only itself.
  const alone = async (key: Key) => dataOf((await exported(page, info, { evidence: key === 'evidence', problems: key === 'problems', findings: key === 'findings' })).html);
  const evidence = await alone('evidence');
  expect([evidence.problems, evidence.findings]).toEqual([undefined, undefined]);
  expect(evidence.nodes[indexOf(evidence, 'Sn1')].locations).toHaveLength(3);
  const problems = await alone('problems');
  expect(problems.findings).toBeUndefined();
  expect(problems.problems?.map((each) => each.code)).toEqual(['AF-GSN-005', 'AF-GSN-010', 'AF-REG-001']);
  expect(problems.nodes.some((node) => node.locations)).toBe(false);
  const findings = await alone('findings');
  expect(findings.problems).toBeUndefined();
  expect(findings.findings?.map((each) => each.id)).toEqual(['F1', 'F2', 'F4']);

  // The last choice is kept, per user, and offered again.
  await dialogOpened(page);
  await expect(page.getByTestId('export-page-findings')).toBeChecked();
  await expect(page.getByTestId('export-page-evidence')).toBeChecked({ checked: false });
  await page.getByRole('button', { name: 'Cancel' }).click();
  // The website kit's dialog offers the same.
  await dialogOpened(page, 'en', 'kit');
  for (const key of ['evidence', 'problems', 'findings'] as const) await expect(page.getByTestId(`export-page-${key}`)).toBeVisible();
  await page.getByRole('button', { name: 'Cancel' }).click();
});

test('a web or mail address is a link that tells the site nothing; a path or a script address is text', async ({ page, context }, info) => {
  await opened(page);
  const file = await exported(page, info, { evidence: true });
  const data = dataOf(file.html);
  const reader = await context.newPage();
  const { violations, outside, dialogs } = await openedFromDisk(reader, file.path);
  const location = (text: string) => details(reader).locator('.afv-location', { hasText: text });

  await choose(reader, data, 'Sn1');
  const web = details(reader).getByRole('link', { name: 'https://example.org/reports/brake-0412.pdf' });
  await expect(web).toHaveAttribute('href', 'https://example.org/reports/brake-0412.pdf');
  await expect(web).toHaveAttribute('rel', 'noopener noreferrer');
  await expect(web).toHaveAttribute('target', '_blank');
  const mail = details(reader).getByRole('link', { name: 'mailto:safety@example.org' });
  await expect(mail).toHaveAttribute('href', 'mailto:safety@example.org');
  await expect(mail).toHaveAttribute('rel', 'noopener noreferrer');
  // A Windows path is text: it would publish the author's disk.
  await expect(location('C:\\Users\\author\\Documents\\brake-report.docx')).toHaveCount(1);
  await expect(details(reader).getByRole('link')).toHaveCount(2);

  // Script, UNC, relative and file: are text, and clicking one does nothing.
  await choose(reader, data, 'Sn2');
  for (const text of ['javascript:alert(document.domain)', '\\\\fileserver\\safety\\hil-runs.xlsx', 'reports/hil/run-0412.pdf', 'file:///C:/Users/author/hil.pdf']) {
    await expect(location(text)).toHaveCount(1);
    expect(await location(text).evaluate((element) => element.tagName), text).toBe('SPAN');
  }
  await expect(details(reader).getByRole('link')).toHaveCount(0);
  await location('javascript:alert(document.domain)').click();
  await choose(reader, data, 'Sn3');
  for (const text of ['data:text/html,<script>alert(1)</script>', 'vbscript:msgbox(1)', 'JaVaScRiPt:alert(1)']) await expect(location(text)).toHaveCount(1);
  await expect(details(reader).getByRole('link')).toHaveCount(1);
  await expect(details(reader).getByRole('link')).toHaveAttribute('href', 'http://example.org/fta/esc');
  // A leading space: text, as it would not be read as the address it shows.
  await choose(reader, data, 'Sn4');
  await expect(details(reader).getByRole('link')).toHaveCount(0);
  await expect(details(reader).locator('.afv-location')).toHaveCount(1);

  // Every link on the page is one of the three, and no script ran.
  const hrefs = await reader.locator('#case a').evaluateAll((links) => links.map((link) => link.getAttribute('href') ?? ''));
  for (const href of hrefs) expect(href).toMatch(/^(https?:\/\/|mailto:)/);
  expect(dialogs).toEqual([]);
  expect(reader.url().split('#')[0]).toBe(pathToFileURL(file.path).href);
  expect(outside()).toEqual([]);
  expect(await violations()).toEqual([]);
});

test('problems and open findings are on their nodes in the app’s words, with no reviewer or agent named', async ({ page, context }, info) => {
  await opened(page);
  const file = await exported(page, info, { evidence: true, problems: true, findings: true });
  // Never a name, in the file or on the page.
  for (const name of NAMES) expect(file.html, name).not.toContain(name);
  // Nor who filed a finding or when: the data carries none of it (the viewer's own words for review problems do name a client, never used here).
  const data = dataOf(file.html);
  for (const key of ['"reviewer"', '"client"', '"filedAt"', '"by"', 'AF-REVIEW-']) expect(JSON.stringify(data), key).not.toContain(key);
  const reader = await context.newPage();
  await reader.setViewportSize({ width: 1400, height: 900 });
  const { violations, outside, shot } = await openedFromDisk(reader, file.path);
  for (const name of NAMES) await expect(reader.locator('body')).not.toContainText(name);

  // A mark on each node with either, the worst: G3 and G4 an error; G1, G2 and Sn5 a warning.
  const marks = reader.locator('#case .afv-problem-mark');
  await expect(marks).toHaveCount(5);
  await expect(reader.locator('#case .afv-problem-mark.afv-error')).toHaveCount(2);
  await expect(reader.locator(`#case [role=treeitem][data-node="${indexOf(data, 'G3')}"]`)).toHaveAccessibleName(/^Goal \(Error\)/);

  await choose(reader, data, 'G3');
  const problem = details(reader).locator('.afv-problems .afv-problem');
  await expect(details(reader).getByRole('heading', { name: 'Problems' })).toBeVisible();
  await expect(problem).toHaveCount(1);
  await expect(problem.locator('.afv-severity')).toHaveText('Error');
  await expect(problem.locator('.afv-issue-text')).toHaveText('Goal G3 has Goal G4 as its context, but in GSN only a Context, Assumption or Justification is context.');
  await expect(problem.locator('.afv-issue-meta')).toHaveText('AF-GSN-005 · GSN3-CORE-015');
  // F2, an agent's: its guideline and problem, and not the agent.
  const finding = details(reader).locator('.afv-findings .afv-finding');
  await expect(details(reader).getByRole('heading', { name: 'Review findings' })).toBeVisible();
  await expect(finding.locator('.afv-finding-head')).toHaveText('Finding F2');
  await expect(finding.locator('.afv-guidelines')).toContainText('CL.1');
  await expect(finding.locator('.afv-issue-text')).toHaveText('Two claims in one.');

  await choose(reader, data, 'G1');
  await expect(details(reader).locator('.afv-problems')).toHaveCount(0);
  await expect(finding.locator('.afv-finding-head')).toHaveText('Finding F1');
  await expect(finding.locator('.afv-issue-text')).toHaveText('“Acceptably safe” is not defined.');
  await expect(finding.locator('.afv-finding-repair')).toContainText('Name the risk acceptance criteria.');
  // F3 is resolved: on no node.
  await expect(reader.locator('#case')).not.toContainText('Says nothing of how far.');

  // Evidence for nothing: its locations, its warning and its finding, together.
  await choose(reader, data, 'Sn5');
  await expect(details(reader).getByRole('link', { name: 'https://example.org/data/brake-wear.csv' })).toHaveAttribute('rel', 'noopener noreferrer');
  await expect(details(reader).locator('.afv-location', { hasText: 'D:\\measurements\\brake-wear.csv' })).toHaveCount(1);
  await expect(problem.locator('.afv-severity')).toHaveText('Warning');
  await expect(problem.locator('.afv-issue-text')).toHaveText('Solution Sn5 is evidence for nothing: it supports and challenges nothing.');
  await expect(finding.locator('.afv-guidelines')).toContainText('EV.4');
  await expect(finding.locator('.afv-issue-text')).toHaveText('Cites the whole report.');
  await shot(info.outputPath('page-en-light.png'));
  await reader.emulateMedia({ colorScheme: 'dark' });
  await expect(reader.getByRole('button', { name: 'Dark' })).toHaveAttribute('aria-pressed', 'true');
  await shot(info.outputPath('page-en-dark.png'));

  expect(outside()).toEqual([]);
  expect(await violations()).toEqual([]);
});

test('in Japanese, the options, the problems in the app’s words and the findings are in its words', async ({ page, context }, info) => {
  await opened(page, 'ja');
  await dialogOpened(page, 'ja');
  await expect(page.getByTestId('export-page-evidence')).toHaveAccessibleName('証拠の場所');
  await expect(page.getByTestId('export-page-problems')).toHaveAccessibleName('問題');
  await expect(page.getByTestId('export-page-findings')).toHaveAccessibleName('レビューの指摘');
  await page.getByRole('dialog').screenshot({ path: info.outputPath('dialog-ja.png') });
  await page.keyboard.press('Escape');
  const file = await exported(page, info, { evidence: true, problems: true, findings: true }, 'ja');
  for (const name of NAMES) expect(file.html, name).not.toContain(name);
  const data = dataOf(file.html);
  const reader = await context.newPage();
  await reader.setViewportSize({ width: 1400, height: 900 });
  const { violations, outside, shot } = await openedFromDisk(reader, file.path);

  await choose(reader, data, 'G3');
  await expect(details(reader).getByRole('heading', { name: '問題' })).toBeVisible();
  await expect(details(reader).locator('.afv-severity')).toHaveText('エラー');
  await expect(details(reader).locator('.afv-problems .afv-issue-text')).toHaveText('ゴール G3 のコンテキストが ゴール G4 ですが、GSN でコンテキストになるのはコンテキスト、前提、正当化だけです。');
  await expect(details(reader).getByRole('heading', { name: 'レビューの指摘' })).toBeVisible();
  await expect(details(reader).locator('.afv-finding-head')).toHaveText('指摘 F2');

  await choose(reader, data, 'Sn5');
  await expect(details(reader).locator('dt', { hasText: '場所' })).toHaveCount(1);
  await expect(details(reader).locator('.afv-severity')).toHaveText('警告');
  await expect(details(reader).locator('.afv-problems .afv-issue-text')).toHaveText('ソリューション Sn5 は何も支持せず、何にも異議を唱えていない証拠です。');
  await expect(details(reader).locator('.afv-finding-repair dt')).toHaveText('修正案');
  await shot(info.outputPath('page-ja-light.png'));
  await reader.emulateMedia({ colorScheme: 'dark' });
  await expect(reader.getByRole('button', { name: 'ダーク' })).toHaveAttribute('aria-pressed', 'true');
  await shot(info.outputPath('page-ja-dark.png'));
  expect(outside()).toEqual([]);
  expect(await violations()).toEqual([]);
});
