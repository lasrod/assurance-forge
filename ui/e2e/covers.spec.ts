// Covers (#1489, W106): what a cited report examined, each thing at a
// version, beside its version and date in Element Properties. It is changed
// at another version, stopped, and added from what the case has or anew.

import { expect, test, type Page } from '@playwright/test';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const revision = async (page: Page) => (await hook(page))?.revision;
const status = (page: Page) => page.getByTestId('status');
const dialog = (page: Page) => page.getByRole('dialog');
const covers = (page: Page) => page.getByTestId('element-covers');
const rows = (page: Page) => covers(page).getByTestId('covered-row');
const versionOf = (page: Page, name: string) => covers(page).getByRole('textbox', { name: `${name} version`, exact: true });

/** The braking example with the Solution `id` selected, from its row in the Evidence register. */
async function opened(page: Page, id: string) {
  await page.goto('/?sample=assurance-forge-braking-example.sacm.xmi');
  await expect.poll(() => revision(page)).toBe(1);
  await page.getByRole('button', { name: 'Evidence', exact: true }).click();
  const row = page.getByRole('grid', { name: 'Evidence' }).locator(`tbody tr[data-id="${id}"]`);
  await row.evaluate((element) => element.scrollIntoView({ block: 'center' }));
  await row.click();
  await expect(page.getByTestId('element-evidence')).toBeVisible();
}

test('a report’s version of what it covers is changed, never emptied, and Undo takes it back', async ({ page }) => {
  await opened(page, 'Sn1');
  await expect(rows(page)).toHaveCount(3);
  const unit = versionOf(page, 'Brake control unit');
  await expect(unit).toHaveValue('4.2');
  // Emptied, it is kept and says why: it does not stop covering it.
  await unit.fill('');
  await unit.press('Enter');
  await expect(covers(page)).toContainText('Enter a version, or use Stop covering.');
  await expect(unit).toHaveAttribute('aria-invalid', 'true');
  // Spaces are no version either.
  await unit.press('Escape');
  await unit.fill('  ');
  await unit.press('Enter');
  await expect(covers(page)).toContainText('Enter a version, or use Stop covering.');
  expect(await revision(page)).toBe(1);
  await unit.fill('4.3');
  await unit.press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toContainText('“Fault injection test report FIT-07” now covers “Brake control unit” at 4.3.');
  await expect(unit).toBeFocused();
  await status(page).getByRole('button', { name: 'Undo' }).or(page.getByTestId('status-undo')).first().click();
  await expect(unit).toHaveValue('4.2');
});

test('Stop covering takes a row away, the focus to the one beside it, then to the button', async ({ page }) => {
  await opened(page, 'Sn1');
  await rows(page).first().getByRole('button', { name: 'Stop covering' }).click();
  await expect(rows(page)).toHaveCount(2);
  await expect(status(page)).toContainText('“Fault injection test report FIT-07” no longer covers “Brake control unit”.');
  await expect(versionOf(page, 'Electric actuators')).toBeFocused();
  await rows(page).first().getByRole('button', { name: 'Stop covering' }).click();
  await expect(rows(page)).toHaveCount(1);
  await rows(page).first().getByRole('button', { name: 'Stop covering' }).click();
  await expect(rows(page)).toHaveCount(0);
  await expect(page.getByTestId('covers-add')).toBeFocused();
});

test('what the case has already is chosen, its version filled in, what is covered already refused', async ({ page }) => {
  await opened(page, 'Sn1');
  await expect(rows(page)).toHaveCount(3);
  await page.getByTestId('covers-add').click();
  await expect(dialog(page)).toHaveAccessibleName('Add what “Fault injection test report FIT-07” covers');
  await expect(page.getByTestId('covered-filter')).toBeFocused();
  const row = (key: string) => page.getByTestId('covered-table').locator(`tbody tr[data-id="${key}"]`);
  const confirm = page.getByTestId('covered-confirm');
  await page.getByTestId('covered-filter').fill('zzz');
  await expect(page.getByTestId('covered-count')).toHaveText('0 of 6 items');
  await page.getByTestId('covered-filter').fill('');
  // The names' heading starts where they do, after the radio mark (#1999).
  const start = (selector: string) =>
    page.getByTestId('covered-table').locator(selector).first().evaluate((element) => {
      const text = document.createRange();
      text.selectNodeContents(element);
      return text.getBoundingClientRect().left;
    });
  expect(Math.abs((await start('thead [role="columnheader"]')) - (await start('tbody .datum-table-cell-text')))).toBeLessThan(1);
  await expect(page.getByTestId('covered-table').locator('tbody tr[aria-selected="true"]')).toHaveCount(0);
  await expect(confirm).toHaveAttribute('aria-disabled', 'true');
  await row('brake-control-unit').click();
  await expect(page.getByTestId('covered-already')).toHaveText('Already covered, at 4.2');
  await expect(confirm).toHaveAttribute('aria-disabled', 'true');
  await expect(page.getByTestId('covered-new-version')).toHaveCount(0);
  // A version typed for one is not carried to the next.
  await row('operating-conditions').click();
  await page.getByTestId('covered-new-version').fill('D');
  await row('hydraulic-backup').click();
  await expect(page.getByTestId('covered-new-version')).toHaveValue('4.2');
  await confirm.click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(rows(page)).toHaveCount(4);
  await expect(page.getByTestId('covers-add')).toBeFocused();
  await expect(status(page)).toContainText('“Fault injection test report FIT-07” now covers “Hydraulic backup”, 4.2.');
});

test('a new item is named, its key made from the name, and a key the case has is refused at its field', async ({ page }) => {
  // The field report, of which nothing is said.
  await opened(page, 'Sn5');
  await expect(rows(page)).toHaveCount(0);
  await page.getByTestId('covers-add').click();
  await dialog(page).getByRole('radio', { name: 'New' }).check();
  await page.getByTestId('covered-name').fill('Brake control unit');
  const key = page.getByTestId('covered-key');
  await expect(key).toHaveValue('brake-control-unit');
  await page.getByTestId('covered-new-version').fill('4.1');
  await page.getByTestId('covered-confirm').click();
  await expect(key).toBeFocused();
  await expect(dialog(page)).toContainText('This case already has this key. Choose it under “In this case”.');
  expect(await revision(page)).toBe(1);
  await page.getByTestId('covered-name').fill('Test vehicles');
  // The key follows the name until it is written.
  await expect(key).toHaveValue('test-vehicles');
  await key.fill('vehicles');
  await page.getByTestId('covered-new-version').press('Enter');
  await expect(dialog(page)).toHaveCount(0);
  await expect(versionOf(page, 'Test vehicles')).toHaveValue('4.1');
  await page.getByTestId('covers-add').click();
  await expect(page.getByTestId('covered-table').locator('tbody tr[data-id="vehicles"]')).toContainText('Test vehicles');
  await page.keyboard.press('Escape');
  await expect(page.getByTestId('covers-add')).toBeFocused();
});

test('opened just after an edit, the dialog knows what the report covers now', async ({ page }) => {
  await opened(page, 'Sn1');
  // The version typed and not applied: the click that opens the dialog applies it.
  await versionOf(page, 'Brake control unit').fill('4.3');
  await page.getByTestId('covers-add').click();
  const table = page.getByTestId('covered-table');
  await table.locator('tbody tr[data-id="brake-control-unit"]').click();
  await expect(page.getByTestId('covered-already')).toHaveText('Already covered, at 4.3');
  await page.keyboard.press('Escape');
  await rows(page).first().getByRole('button', { name: 'Stop covering' }).click();
  await page.getByTestId('covers-add').click();
  await table.locator('tbody tr[data-id="brake-control-unit"]').click();
  await expect(page.getByTestId('covered-already')).toBeEmpty();
  await expect(page.getByTestId('covered-new-version')).toHaveValue('4.2');
});

test('in Japanese, the fields, the dialog and the status are in Japanese', async ({ page }) => {
  await page.goto('/?sample=assurance-forge-braking-example.sacm.xmi&lang=ja');
  await expect.poll(() => revision(page)).toBe(1);
  await page.getByTestId('evidence-tab').or(page.getByRole('button', { name: '証拠', exact: true })).first().click();
  await page.locator('tbody tr[data-id="Sn5"]').click();
  await expect(covers(page)).toContainText('対象');
  await page.getByTestId('covers-add').click();
  await expect(dialog(page)).toHaveAccessibleName('「Field report FR-118」の対象を追加');
  await page.getByTestId('covered-table').locator('tbody tr[data-id="hydraulic-backup"]').click();
  await page.getByTestId('covered-confirm').click();
  await expect(status(page)).toContainText('「Field report FR-118」の対象に「Hydraulic backup」（版 4.2）を追加しました。');
});

test('a long name with nowhere to break leaves the fields their width', async ({ page }) => {
  await opened(page, 'Sn5');
  const width = async (id: string) => (await page.getByTestId(id).first().boundingBox())!.width;
  const before = await width('element-version');
  await page.getByTestId('covers-add').click();
  await dialog(page).getByRole('radio', { name: 'New' }).check();
  await page.getByTestId('covered-name').fill('電動油圧ブレーキ制御装置ソフトウェア');
  await page.getByTestId('covered-new-version').fill('1');
  await page.getByTestId('covered-confirm').click();
  await expect(rows(page)).toHaveCount(1);
  expect(await width('element-version')).toBeGreaterThan(before * 0.8);
  expect(await width('covered-version')).toBeGreaterThan(before * 0.8);
});
