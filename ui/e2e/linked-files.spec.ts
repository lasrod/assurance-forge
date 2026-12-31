// Linked files (SF-1 of docs/roadmap/modular-files.md): a case that cites
// other files by `href` says how many are not read; File ▸ Linked Files…
// and that status open a dialog listing each; in the browser the user picks
// each file, or drops it on its row, and only a file of the name the case
// cites is read. Nothing is read without that choice. Once one is read
// (SF-2), the away elements citing it are drawn from it.

import { expect, test, type Page } from '@playwright/test';
import { subItem } from './patterns';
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
  // Its button went, and the focus on to the one file still to be read (#1257).
  await expect(dialog.getByTestId('linked-choose')).toHaveCount(1);
  await expect(dialog.getByTestId('linked-choose')).toBeFocused();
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
  expect((await hook(page))?.revision).toBe(1);
  // Nor does a drop on a row already read, which takes none, or between rows.
  await row(page, 'linked-steering.sacm.xmi').dispatchEvent('drop', { dataTransfer: transfer });
  await page.getByTestId('linked-files').dispatchEvent('drop', { dataTransfer: transfer });
  await page.waitForTimeout(300);
  expect((await hook(page))?.revision).toBe(1);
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
  await expect(row(page, 'linked-steering.sacm.xmi').getByTestId('linked-state')).toHaveText(/^(Read|読み込み済み)$/);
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
  await page.getByTestId('problem-counts').click();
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
  expect((await hook(page))?.revision).toBe(1);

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
  await page.getByTestId('problem-counts').click();
  const problems = page.getByRole('listbox', { name: '問題' }).getByRole('option');
  await expect(problems.filter({ hasText: /cites_no_element はリンクされたファイルにない要素を引用している/ })).toHaveCount(1);
  await page.screenshot({ path: `${SHOTS}/web-linked-drawn-ja.png` });
  const goal = (await hook(page)).diagram!.diagram.nodes.find((node) => node.id === 'away_SG1')!;
  await zoomInOn(page, goal.away!.symbol);
  await page.locator('canvas.af-canvas').screenshot({ path: `${SHOTS}/web-linked-drawn-near-ja.png` });
});

/** Opens a node's menu by a right-click on its centre, as drawn. */
async function menuOf(page: Page, id: string) {
  const box = (await page.locator('canvas.af-canvas').boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
  const view = state.viewport!;
  await page.mouse.click(box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY, {
    button: 'right',
  });
  const menu = page.getByRole('menu');
  await expect(menu).toBeVisible();
  return menu;
}

// SF-3 (SF4): the away dialog lists the modules of a linked file read
// beside this file's, under its name, with only what its interface
// publishes (MX6); the element chosen is cited by an `href`.
async function citeLinked(page: Page, language: 'en' | 'ja') {
  {
    const words =
      language === 'en'
        ? { more: 'Add', add: 'Away Goal…', group: 'In linked-steering.sacm.xmi', all: 'All modules', module: 'Steering, in linked-steering.sacm.xmi' }
        : { more: '追加', add: '外部ゴール…', group: 'linked-steering.sacm.xmi 内', all: 'すべてのモジュール', module: 'linked-steering.sacm.xmi の Steering' };
    await opened(page, language);
    await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
    // Not offered before the file is read: this case has no other module of its own.
    // Away kinds are under Add ▸ (#1450), which G1 has for its rarer kinds.
    const before = await menuOf(page, 'G1');
    await before.getByRole('menuitem', { name: words.more, exact: true }).click();
    await expect(page.getByRole('menu', { name: words.more, exact: true })).toBeVisible();
    await expect(page.getByRole('menuitem', { name: words.add, exact: true })).toHaveCount(0);
    await page.keyboard.press('Escape');
    await page.keyboard.press('Escape');
    await expect(page.getByRole('menu')).toHaveCount(0);
    const dialog = page.getByTestId('away-dialog');

    await readSteering(page);
    await (await subItem(await menuOf(page, 'G1'), words.more, words.add)).click();
    await expect(dialog).toBeVisible();
    // Its one published goal, SG2, the first chosen.
    const rows = dialog.locator('tbody [role="row"]');
    await expect(rows).toHaveCount(1);
    await expect(rows.nth(0)).toContainText('SG2');
    await dialog.getByTestId('away-module').getByRole('button', { name: /(Module|モジュール)$/ }).click();
    const options = page.getByRole('listbox');
    await expect(options.getByRole('group', { name: words.group })).toBeVisible();
    await expect(options.getByRole('option')).toHaveText([new RegExp(`^${words.all}`), new RegExp(words.module)]);
    await page.screenshot({ path: `test-results/sf3/away-dialog-linked-${language}.png` });
    await page.keyboard.press('Escape');
    await expect(options).toBeHidden();
    await page.getByTestId('away-confirm').click();
    await expect(dialog).toBeHidden();
    await expect.poll(async () => (await hook(page))?.revision).toBe(2);

    // Drawn from the linked file at once, as an away goal of its module.
    const added = (await hook(page)).selected!;
    await expect.poll(() => awayModule(page, added)).toBe('Steering');
    await expect(page.getByTestId('element-away-file')).toHaveText(words.module);
    // One undo step takes it back.
    await page.keyboard.press('Control+z');
    await expect.poll(async () => (await hook(page))?.revision).toBe(3);
    expect((await hook(page)).diagram!.diagram.nodes.some((node) => node.id === added)).toBe(false);
  }
}

test("the away dialog lists a linked file's module, and cites its element by href", async ({ page }) => citeLinked(page, 'en'));

test('the away dialog in Japanese', async ({ page }) => citeLinked(page, 'ja'));

test('the browser names the files cited by a relative path before its first save, once', async ({ page }) => {
  await opened(page);
  await page.keyboard.press('Control+s');
  const dialog = page.getByRole('dialog', { name: 'Files this file cites' });
  await expect(dialog).toBeVisible();
  await expect(dialog.getByTestId('linked-save-files').getByRole('listitem')).toHaveText(['linked-steering.sacm.xmi', 'linked-absent.sacm.xmi']);
  await page.screenshot({ path: 'test-results/sf3/web-save-linked.png' });
  // Cancelled, nothing is saved.
  await dialog.getByRole('button', { name: 'Cancel' }).click();
  await expect(dialog).toBeHidden();
  await expect(page.getByTestId('status')).not.toContainText('Downloaded');
  // Confirmed, the case is downloaded; the next save does not ask again.
  await page.keyboard.press('Control+s');
  const download = page.waitForEvent('download');
  await dialog.getByTestId('linked-save-confirm').click();
  expect((await download).suggestedFilename()).toBe(SAMPLE);
  const again = page.waitForEvent('download');
  await page.keyboard.press('Control+s');
  expect((await again).suggestedFilename()).toBe(SAMPLE);
  await expect(dialog).toBeHidden();
});

test('Ctrl+S in a field that opens the question gives the focus back once it closes, not before (#1958)', async ({ page }) => {
  await opened(page);
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem').first().click();
  const name = page.getByTestId('element-name');
  await name.fill('Named, then saved');
  await page.keyboard.press('Control+s');
  const dialog = page.getByRole('dialog', { name: 'Files this file cites' });
  await expect(dialog).toBeVisible();
  await expect(name).not.toBeFocused();
  await dialog.getByRole('button', { name: 'Cancel' }).click();
  await expect(name).toBeFocused();
  await expect(name).toHaveValue('Named, then saved');
});
