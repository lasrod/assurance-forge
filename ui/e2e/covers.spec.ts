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
const versionOf = (page: Page, name: string) => covers(page).getByRole('textbox', { name, exact: true });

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
  await expect(rows(page)).toHaveCount(2);
  const unit = versionOf(page, 'Brake control unit');
  await expect(unit).toHaveValue('4.2');
  // Emptied, it is kept and says why: it does not stop covering it.
  await unit.fill('');
  await unit.press('Enter');
  await expect(covers(page)).toContainText('Enter a version, or use Stop covering.');
  await expect(unit).toHaveAttribute('aria-invalid', 'true');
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
  await expect(rows(page)).toHaveCount(1);
  await expect(status(page)).toContainText('“Fault injection test report FIT-07” no longer covers “Brake control unit”.');
  await expect(versionOf(page, 'Electric actuators')).toBeFocused();
  await rows(page).first().getByRole('button', { name: 'Stop covering' }).click();
  await expect(rows(page)).toHaveCount(0);
  await expect(page.getByTestId('covers-add')).toBeFocused();
});

test('what the case has already is chosen, its version filled in, what is covered already refused', async ({ page }) => {
  await opened(page, 'Sn1');
  await page.getByTestId('covers-add').click();
  await expect(dialog(page)).toHaveAccessibleName('Add what “Fault injection test report FIT-07” covers');
  await expect(page.getByTestId('covered-filter')).toBeFocused();
  const row = (key: string) => page.getByTestId('covered-table').locator(`tbody tr[data-id="${key}"]`);
  const confirm = page.getByTestId('covered-confirm');
  await expect(page.getByTestId('covered-table').locator('tbody tr[aria-selected="true"]')).toHaveCount(0);
  await expect(confirm).toHaveAttribute('aria-disabled', 'true');
  await row('brake-control-unit').click();
  await expect(page.getByTestId('covered-already')).toHaveText('Already covered, at 4.2');
  await expect(confirm).toHaveAttribute('aria-disabled', 'true');
  await row('hydraulic-backup').click();
  await expect(page.getByTestId('covered-new-version')).toHaveValue('4.2');
  await confirm.click();
  await expect(dialog(page)).toHaveCount(0);
  await expect(rows(page)).toHaveCount(3);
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
