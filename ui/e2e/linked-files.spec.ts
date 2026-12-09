// Linked files (SF-1 of docs/roadmap/modular-files.md): a case that cites
// other files by `href` says how many are not read; File ▸ Linked Files…
// and that status open a dialog listing each; in the browser the user picks
// each file, or drops it on its row, and only a file of the name the case
// cites is read. Nothing is read without that choice. Once one is read
// (SF-2), the away elements citing it are drawn from it.

import { expect, test, type Page } from '@playwright/test';
import { toPage, zoomInOn } from './canvasPoint';

const SAMPLE = 'linked-case.sacm.xmi';
const LINKED = '../testdata/sacm/linked-steering.sacm.xmi';
const SHOTS = 'test-results/sf';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const rows = (page: Page) => page.getByTestId('linked-file');
const row = (page: Page, document: string) => page.locator(`[data-testid="linked-file"][data-document="${document}"]`);

async function opened(page: Page, language = 'en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}&theme=light&lang=${language}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

test('a case that cites other files says so, and reads one only once the user picks it', async ({ page }) => {
  await opened(page);
  const status = page.getByTestId('linked-status');
  await expect(status).toHaveText('2 linked files not read');
  await status.click();
  const dialog = page.getByRole('dialog', { name: 'Linked files' });
  await expect(dialog).toBeVisible();
  await expect(rows(page)).toHaveCount(2);
  await expect(row(page, 'linked-steering.sacm.xmi').getByTestId('linked-state')).toHaveText('Not read');
  await expect(row(page, 'linked-steering.sacm.xmi')).toContainText('6 citations');
  // The browser knows no folder: each is chosen, none read from a path.
  await expect(dialog.getByTestId('linked-read')).toHaveCount(0);
  await page.screenshot({ path: `${SHOTS}/web-linked-files-ask.png` });

  // A file of another name is not read.
  let chooser = page.waitForEvent('filechooser');
  await row(page, 'linked-steering.sacm.xmi').getByTestId('linked-choose').click();
  await (await chooser).setFiles('../testdata/sacm/sample.sacm.xmi');
  await expect(page.getByTestId('status')).toHaveText('The file chosen is named sample.sacm.xmi, not linked-steering.sacm.xmi: it was not read.');
  await expect(row(page, 'linked-steering.sacm.xmi').getByTestId('linked-state')).toHaveText('Not read');

  // The file it names is.
  chooser = page.waitForEvent('filechooser');
  await row(page, 'linked-steering.sacm.xmi').getByTestId('linked-choose').click();
  await (await chooser).setFiles(LINKED);
  await expect(row(page, 'linked-steering.sacm.xmi').getByTestId('linked-state')).toHaveText('Read');
  await expect(row(page, 'linked-steering.sacm.xmi').getByTestId('linked-choose')).toHaveCount(0);
  await expect(page.getByTestId('status')).toHaveText('Read linked-steering.sacm.xmi, read-only.');
  await page.screenshot({ path: `${SHOTS}/web-linked-files-read.png` });

  // The other is still not read; closing leaves the status saying so.
  await dialog.getByTestId('linked-close').click();
  await expect(status).toHaveText('1 linked file not read');

  // Opened again, it asks again: nothing is kept.
  await page.reload();
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect(page.getByTestId('linked-status')).toHaveText('2 linked files not read');
});

test('a file dropped on its row is read, and File ▸ Linked Files… opens the list', async ({ page }) => {
  await opened(page);
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Linked Files…' }).click();
  await expect(page.getByRole('dialog', { name: 'Linked files' })).toBeVisible();
  const bytes = await page.evaluate(async () => Array.from(new Uint8Array(await (await fetch('/samples/linked-steering.sacm.xmi')).arrayBuffer())));
  const transfer = await page.evaluateHandle((data) => {
    const dropped = new DataTransfer();
    dropped.items.add(new File([new Uint8Array(data)], 'linked-steering.sacm.xmi', { type: 'application/xml' }));
    return dropped;
  }, bytes);
  await row(page, 'linked-steering.sacm.xmi').dispatchEvent('drop', { dataTransfer: transfer });
  await expect(row(page, 'linked-steering.sacm.xmi').getByTestId('linked-state')).toHaveText('Read');
  // The case open is still the case: the drop opened nothing.
  expect((await hook(page)).revision).toBe(1);
  // Nor does a drop on a row already read, which takes none, or between rows.
  await row(page, 'linked-steering.sacm.xmi').dispatchEvent('drop', { dataTransfer: transfer });
  await page.getByTestId('linked-files').dispatchEvent('drop', { dataTransfer: transfer });
  await page.waitForTimeout(300);
  expect((await hook(page)).revision).toBe(1);
  await expect(page.getByRole('dialog', { name: 'Linked files' })).toBeVisible();
});

test('the list in Japanese', async ({ page }) => {
  await opened(page, 'ja');
  await expect(page.getByTestId('linked-status')).toHaveText('未読のリンクされたファイル 2 件');
  await page.getByTestId('linked-status').click();
  await expect(page.getByRole('dialog', { name: 'リンクされたファイル' })).toBeVisible();
  await expect(row(page, 'linked-absent.sacm.xmi').getByTestId('linked-state')).toHaveText('未読');
  await page.screenshot({ path: `${SHOTS}/web-linked-files-ask-ja.png` });
});

test('a case that cites no other file has nothing to list', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto('/?sample=sample.sacm.xmi&theme=light&lang=en');
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect(page.getByTestId('linked-status')).toHaveCount(0);
});

async function readSteering(page: Page) {
  await page.getByTestId('linked-status').click();
  const chooser = page.waitForEvent('filechooser');
  await row(page, 'linked-steering.sacm.xmi').getByTestId('linked-choose').click();
  await (await chooser).setFiles(LINKED);
  await expect(row(page, 'linked-steering.sacm.xmi').getByTestId('linked-state')).toHaveText('Read');
  await page.getByTestId('linked-close').click();
}

const awayModule = async (page: Page, id: string) => {
  const node = (await hook(page)).diagram!.diagram.nodes.find((candidate) => candidate.id === id);
  return node?.away ? node.away.label.map((line) => line.text).join(' ') : null;
};

test('once the linked file is read, the away elements citing it are drawn from it, and what it lacks is said', async ({ page }) => {
  await opened(page);
  // Before: neutral, each said not read.
  expect(await awayModule(page, 'away_SG1')).toBeNull();
  await page.getByTestId('problem-counts').getByRole('button').click();
  const problems = page.getByRole('listbox', { name: 'Problems' }).getByRole('option');
  await expect(problems.filter({ hasText: /away_SG1 cites an element of another file, which is not read/ })).toHaveCount(1);

  await readSteering(page);
  // After: each cited element of the file read is an away element of its module, or its interface.
  await expect.poll(() => awayModule(page, 'away_SG1')).toBe('Steering');
  expect(await awayModule(page, 'away_SG2')).toBe('SteeringInterface');
  expect(await awayModule(page, 'away_SA1')).toBe('Steering');
  expect(await awayModule(page, 'away_SSn1')).toBe('Steering');
  expect(await awayModule(page, 'away_SC1')).toBe('Steering');
  // An element the file does not hold, and a file not read, stay neutral and are said.
  expect(await awayModule(page, 'cites_no_element')).toBeNull();
  expect(await awayModule(page, 'cites_no_file')).toBeNull();
  await expect(problems.filter({ hasText: /away_SG1/ })).toHaveCount(0);
  await expect(problems.filter({ hasText: /cites_no_element cites an element the linked file does not hold/ })).toHaveCount(1);
  await expect(problems.filter({ hasText: /cites_no_file cites an element of another file, which is not read/ })).toHaveCount(1);
  // Nothing in the case changed: reading through is a view.
  expect((await hook(page)).revision).toBe(1);

  // Its properties name the module and the file it is in; no link opens it, for it is not in this file.
  const goal = (await hook(page)).diagram!.diagram.nodes.find((node) => node.id === 'away_SG1')!;
  const at = await toPage(page, { x: goal.bounds.x + goal.bounds.width / 2, y: goal.bounds.y + goal.bounds.height / 3 });
  await page.mouse.click(at.x, at.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('away_SG1');
  await expect(page.getByTestId('element-away-file')).toHaveText('Steering, in linked-steering.sacm.xmi');
  await expect(page.getByTestId('element-away-open')).toHaveCount(0);
  await page.screenshot({ path: `${SHOTS}/web-linked-drawn.png` });
  // Near enough to read, the module is named under the line.
  await zoomInOn(page, goal.away!.symbol);
  await page.locator('canvas.af-canvas').screenshot({ path: `${SHOTS}/web-linked-drawn-near.png` });
});

test('read through in Japanese', async ({ page }) => {
  await opened(page, 'ja');
  await page.getByTestId('linked-status').click();
  const chooser = page.waitForEvent('filechooser');
  await row(page, 'linked-steering.sacm.xmi').getByTestId('linked-choose').click();
  await (await chooser).setFiles(LINKED);
  await expect(row(page, 'linked-steering.sacm.xmi').getByTestId('linked-state')).toHaveText('読み込み済み');
  await page.getByTestId('linked-close').click();
  await expect.poll(() => awayModule(page, 'away_SG1')).toBe('Steering');
  await page.getByTestId('problem-counts').getByRole('button').click();
  const problems = page.getByRole('listbox', { name: '問題' }).getByRole('option');
  await expect(problems.filter({ hasText: /cites_no_element はリンクされたファイルにない要素を引用している/ })).toHaveCount(1);
  await page.screenshot({ path: `${SHOTS}/web-linked-drawn-ja.png` });
  const goal = (await hook(page)).diagram!.diagram.nodes.find((node) => node.id === 'away_SG1')!;
  await zoomInOn(page, goal.away!.symbol);
  await page.locator('canvas.af-canvas').screenshot({ path: `${SHOTS}/web-linked-drawn-near-ja.png` });
});
