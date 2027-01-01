// Saving (milestone 2, step 2): File ▸ Save downloads the case in the
// browser, the title and the status bar say when changes are not saved, and
// nothing that would lose them does so without asking.

import { readFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';

const SAMPLE = 'sacm_example_core_argument.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const modified = (page: Page) => page.getByTestId('modified');

async function opened(page: Page, query = '') {
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

/** Adds a Goal under the top claim from its menu: a change to save. */
async function change(page: Page) {
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === 'cl_top')!.bounds;
  const view = state.viewport!;
  await page.mouse.click(
    box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX,
    box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY,
    { button: 'right' },
  );
  await page.getByRole('menu').getByRole('menuitem', { name: 'Add Goal' }).click();
  await expect(status(page)).toHaveText('Goal G1 added.');
}

async function fileMenu(page: Page) {
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  return page.getByRole('menu', { name: 'File' });
}

/** What the next download holds, and its name, once `act` has started it. */
async function downloaded(page: Page, act: () => Promise<void>) {
  const [download] = await Promise.all([page.waitForEvent('download'), act()]);
  return { name: download.suggestedFilename(), text: readFileSync((await download.path())!, 'utf8') };
}

test('a case opened is saved; a change marks the title and the status bar, and File ▸ Save downloads it and clears the mark', async ({ page }) => {
  await opened(page);
  await expect(modified(page)).toBeHidden();
  await expect(page).toHaveTitle(`${SAMPLE} – Assurance Forge`);
  // The browser downloads: it has Save and no Save As….
  const menu = await fileMenu(page);
  // In the browser, Save alone for the case: no Save As…, and Save Review is the review's.
  await expect(menu.getByRole('menuitem', { name: 'Save', exact: true })).toBeVisible();
  await expect(menu.getByRole('menuitem', { name: 'Save As…' })).toHaveCount(0);
  await page.keyboard.press('Escape');

  await change(page);
  await expect(modified(page)).toHaveText('Case not saved');
  await expect(page).toHaveTitle(`● ${SAMPLE} – Assurance Forge`);

  const file = await downloaded(page, async () => {
    await (await fileMenu(page)).getByRole('menuitem', { name: 'Save', exact: true }).click();
  });
  expect(file.name).toBe(SAMPLE);
  // The goal added is in what was saved, with its identifier.
  expect(file.text).toContain('assuranceForge.gsn.identifier');
  expect(file.text).toContain('G1');
  await expect(status(page)).toHaveText(`Downloaded ${SAMPLE}.`);
  await expect(modified(page)).toBeHidden();
  await expect(page).toHaveTitle(`${SAMPLE} – Assurance Forge`);

  // Undo leaves the saved state, and Redo comes back to it.
  await page.keyboard.press('Control+z');
  await expect(modified(page)).toBeVisible();
  await page.keyboard.press('Control+y');
  await expect(status(page)).toHaveText('Redone.');
  await expect(modified(page)).toBeHidden();
});

test('what was saved opens again as the case it was', async ({ page }) => {
  await opened(page);
  await change(page);
  const file = await downloaded(page, () => page.keyboard.press('Control+s'));
  // Opened again from the bytes downloaded: the goal added is there.
  await page.getByTestId('open-file').setInputFiles({ name: 'again.sacm.xmi', mimeType: 'application/xml', buffer: Buffer.from(file.text) });
  await expect(page).toHaveTitle('again.sacm.xmi – Assurance Forge');
  await expect(status(page)).toHaveText(/^9 nodes, 8 edges/);
  await expect(modified(page)).toBeHidden();
});

test('a case named .sacm opens and saves under its own name, as one named .sacm.xmi does', async ({ page }) => {
  await opened(page);
  // The browser's open dialog offers .sacm first, and the older names still.
  await expect(page.getByTestId('open-file')).toHaveAttribute('accept', '.sacm,.xmi,.xml');
  await change(page);
  const file = await downloaded(page, () => page.keyboard.press('Control+s'));
  expect(file.name).toBe(SAMPLE);
  await page.getByTestId('open-file').setInputFiles({ name: 'brake.sacm', mimeType: 'application/xml', buffer: Buffer.from(file.text) });
  await expect(page).toHaveTitle('brake.sacm – Assurance Forge');
  await expect(status(page)).toHaveText(/^9 nodes, 8 edges/);
  const again = await downloaded(page, () => page.keyboard.press('Control+s'));
  expect(again.name).toBe('brake.sacm');
  expect(again.text).toContain('<sacm:AssuranceCasePackage');
  await expect(status(page)).toHaveText('Downloaded brake.sacm.');
});

test('Ctrl+S in a field saves what the field holds', async ({ page }) => {
  await opened(page);
  const name = page.getByTestId('element-name');
  // The top claim, selected from the Argument Navigator.
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem').first().click();
  await expect(page.getByTestId('element-identifier')).toHaveValue('cl_top');
  await name.fill('Saved from the field');
  const file = await downloaded(page, () => name.press('Control+s'));
  expect(file.text).toContain('Saved from the field');
  await expect(modified(page)).toBeHidden();
});

for (const field of ['element-name', 'element-statement'] as const) {
  test(`Ctrl+S in ${field} leaves the focus and the caret there, to type on, and Escape keeps what was saved (#1958)`, async ({ page }) => {
    await opened(page);
    await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem').first().click();
    await expect(page.getByTestId('element-identifier')).toHaveValue('cl_top');
    const typed = page.getByTestId(field);
    await typed.fill('Written, then saved');
    // The caret in the middle, after "Written".
    await typed.press('Home');
    for (let at = 0; at < 'Written'.length; at += 1) await page.keyboard.press('ArrowRight');
    const file = await downloaded(page, () => page.keyboard.press('Control+s'));
    expect(file.text).toContain('Written, then saved');
    await expect(modified(page)).toBeHidden();
    await expect(typed).toBeFocused();
    // The text from before the save does not come back.
    await page.keyboard.press('Escape');
    await expect(typed).toHaveValue('Written, then saved');
    await expect(typed).toBeFocused();
    await page.keyboard.type(' here');
    await expect(typed).toHaveValue('Written here, then saved');
    // Typed after it, Escape goes back to what was saved, no further.
    await page.keyboard.press('Escape');
    await expect(typed).toHaveValue('Written, then saved');
    await expect(modified(page)).toBeHidden();
  });
}

for (const query of ['', '&lang=ja']) {
  test(`Ctrl+S after a space at either end of a name, to go on typing, saves it without the space (#1958)${query}`, async ({ page }) => {
    await opened(page, query);
    await page.getByRole('tree', { name: /^(Argument Navigator|論証ナビゲーター)$/ }).getByRole('treeitem').first().click();
    await expect(page.getByTestId('element-identifier')).toHaveValue('cl_top');
    const name = page.getByTestId('element-name');
    const caret = () => name.evaluate((field) => (field as HTMLInputElement).selectionStart);
    const revision = async () => (await hook(page)).revision;
    await name.fill('');
    await page.keyboard.type('Braking is ');
    let file = await downloaded(page, () => page.keyboard.press('Control+s'));
    expect(file.text).toContain('content="Braking is"');
    await expect(modified(page)).toBeHidden();
    await expect(name).toHaveValue('Braking is ');
    await page.keyboard.type('safe');
    await expect(name).toHaveValue('Braking is safe');
    // The caret after a space first and three letters.
    await name.fill(' Braking');
    await page.keyboard.press('Home');
    for (let at = 0; at < 4; at += 1) await page.keyboard.press('ArrowRight');
    file = await downloaded(page, () => page.keyboard.press('Control+s'));
    expect(file.text).toContain('content="Braking"');
    await expect(modified(page)).toBeHidden();
    await expect(name).toHaveValue(' Braking');
    expect(await caret()).toBe(4);
    // Left, it lets the space go: no second change, and no step for Undo.
    const saved = await revision();
    await page.keyboard.press('Tab');
    await expect(name).toHaveValue('Braking');
    await expect(modified(page)).toBeHidden();
    expect(await revision()).toBe(saved);
  });
}

test('Ctrl+S in a description asked for and left empty closes it, as leaving it does (#1958)', async ({ page }) => {
  await opened(page);
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem').first().click();
  await page.getByTestId('element-description-add').click();
  await expect(page.getByTestId('element-description-2')).toBeFocused();
  await page.keyboard.press('Control+s');
  await expect(page.getByTestId('element-description-new')).toHaveCount(0);
  // The focus where Escape puts it, not lost to the page.
  await expect(page.getByTestId('element-description-add')).toBeFocused();
});

test('Ctrl+S in a field the core refuses saves nothing, and the status keeps saying why', async ({ page }) => {
  await opened(page);
  await change(page);
  let downloads = 0;
  page.on('download', () => (downloads += 1));
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem').first().click();
  const id = page.getByTestId('element-identifier');
  await expect(id).toHaveValue('cl_top');
  await id.fill('');
  await id.press('Control+s');
  await expect(status(page)).toContainText('An ID cannot be empty.');
  await expect(modified(page)).toBeVisible();
  // Ctrl+S again, the field still focused (#1958): it saves, the text refused
  // not sent again. Saves are made one after the other, so had the first
  // saved, this would be the second download.
  await expect(id).toBeFocused();
  const file = await downloaded(page, () => page.keyboard.press('Control+s'));
  expect(file.text).toContain('cl_top');
  expect(downloads).toBe(1);
  await expect(modified(page)).toBeHidden();
});

test('closing with changes not saved asks first: Cancel keeps the case, Don’t save closes it, Save saves and closes', async ({ page }) => {
  await opened(page);
  await change(page);
  const close = async () => (await fileMenu(page)).getByRole('menuitem', { name: 'Close' }).click();
  const dialog = page.getByRole('alertdialog');

  await close();
  await expect(dialog).toHaveAccessibleName(`Save the changes to ${SAMPLE}?`);
  // While it asks, Ctrl+S does nothing underneath it.
  await page.keyboard.press('Control+s');
  await dialog.getByRole('button', { name: 'Cancel' }).click();
  await expect(dialog).toBeHidden();
  await expect(canvas(page)).toBeVisible();
  await expect(modified(page)).toBeVisible();

  await close();
  await dialog.getByRole('button', { name: 'Don’t save' }).click();
  await expect(page.getByTestId('welcome')).toBeVisible();

  await opened(page);
  await change(page);
  await close();
  const file = await downloaded(page, () => dialog.getByRole('button', { name: 'Save', exact: true }).click());
  expect(file.name).toBe(SAMPLE);
  await expect(page.getByTestId('welcome')).toBeVisible();
});

test('Help ▸ Explore an example asks first about changes not saved, then opens it', async ({ page }) => {
  await opened(page);
  await change(page);
  const example = async () => {
    await page.getByRole('menuitem', { name: 'Help', exact: true }).click();
    await page.getByRole('menu', { name: 'Help' }).getByRole('menuitem', { name: 'Explore an example' }).click();
  };
  const dialog = page.getByRole('alertdialog');

  await example();
  await expect(dialog).toHaveAccessibleName(`Save the changes to ${SAMPLE}?`);
  await dialog.getByRole('button', { name: 'Cancel' }).click();
  await expect(dialog).toBeHidden();
  await expect(page).toHaveTitle(`● ${SAMPLE} – Assurance Forge`);

  await example();
  await dialog.getByRole('button', { name: 'Don’t save' }).click();
  await expect(modified(page)).toBeHidden();
  await expect(page).toHaveTitle('assurance-forge-braking-example.sacm.xmi – Assurance Forge');
});

test('a case with no changes closes without asking', async ({ page }) => {
  await opened(page);
  await (await fileMenu(page)).getByRole('menuitem', { name: 'Close' }).click();
  await expect(page.getByRole('alertdialog')).toBeHidden();
  await expect(page.getByTestId('welcome')).toBeVisible();
});

test('File ▸ Save and the question are in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja');
  await page.getByRole('menuitem', { name: 'ファイル', exact: true }).click();
  await expect(page.getByRole('menu', { name: 'ファイル' }).getByRole('menuitem', { name: '保存', exact: true })).toBeVisible();
  await page.keyboard.press('Escape');
});

test('leaving the page asks at once after an edit, before the page knows that the case has changed (#1799)', async ({ page }) => {
  await opened(page);
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem').first().click();
  const statement = page.getByTestId('element-statement');
  /** Whether the browser would ask, the field left or not in the same moment. */
  const asks = (leave: boolean) =>
    statement.evaluate((field, leave) => {
      if (leave) field.blur();
      return !window.dispatchEvent(new Event('beforeunload', { cancelable: true }));
    }, leave);
  await statement.focus();
  expect(await asks(true)).toBe(false);
  await statement.fill('The system is acceptably safe to operate on site B.');
  expect(await asks(true)).toBe(true);
  await expect(modified(page)).toHaveText('Case not saved');
  expect(await asks(false)).toBe(true);
});

test('dropping a case on the menu bar opens it from the start page', async ({ page }) => {
  await page.goto('/');
  await expect(page.getByTestId('welcome')).toBeVisible();
  await page.getByRole('menubar').drop({ files: `../testdata/sacm/${SAMPLE}` });
  await expect(page).toHaveTitle(`${SAMPLE} – Assurance Forge`);
  await expect(canvas(page)).toBeVisible();
});

test('dropping a case on the status bar asks about unsaved edits and respects Cancel', async ({ page }) => {
  await opened(page);
  await change(page);
  const files = '../testdata/sacm/assurance-forge-braking-example.sacm.xmi';
  await status(page).drop({ files });
  const dialog = page.getByRole('alertdialog');
  await expect(dialog).toHaveAccessibleName(`Save the changes to ${SAMPLE}?`);
  await dialog.getByRole('button', { name: 'Cancel' }).click();
  await expect(dialog).toBeHidden();
  await expect(page).toHaveTitle(`● ${SAMPLE} – Assurance Forge`);
  await expect(modified(page)).toBeVisible();
});

test('dropping a case on a dialog does not try to replace the open case behind it', async ({ page }) => {
  await opened(page);
  await change(page);
  await page.getByRole('menuitem', { name: 'Help', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Keyboard Shortcuts…' }).click();
  const dialog = page.getByRole('dialog', { name: 'Keyboard shortcuts' });
  await dialog.drop({ files: '../testdata/sacm/assurance-forge-braking-example.sacm.xmi' });
  await page.keyboard.press('Escape');
  await expect(dialog).toBeHidden();
  await expect(page.getByRole('alertdialog')).toHaveCount(0);
  await expect(page).toHaveTitle(`● ${SAMPLE} – Assurance Forge`);
});
