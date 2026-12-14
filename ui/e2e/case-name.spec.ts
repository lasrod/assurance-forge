// The case's own name changed from its row in the Case Explorer (W93 of the
// mapping record, #1235), as a module's is: what shows it follows, an export
// among it, and one undo brings it back. The name is the case's text, so it
// has the language choice a name has (LG6). A pattern's name is set in
// Pattern Properties (W77), not here.

import { readFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const row = (page: Page, name: string | RegExp, explorer = 'Case Explorer') => page.getByRole('tree', { name: explorer }).getByRole('treeitem', { name });
const status = (page: Page) => page.getByTestId('status');
const dialog = (page: Page) => page.getByRole('dialog');
const revision = async (page: Page) => (await hook(page))?.revision;

async function opened(page: Page, sample: string, language = 'en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}&lang=${language}`);
  await expect.poll(() => revision(page)).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** The title of the page File ▸ Export ▸ Interactive Diagram… downloads. */
async function exportedTitle(page: Page) {
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name: 'Export', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Interactive Diagram…' }).click();
  const download = page.waitForEvent('download');
  await page.getByTestId('export-page-export').click();
  const path = await (await download).path();
  await expect(dialog(page)).toHaveCount(0);
  return /<title>(.*)<\/title>/.exec(readFileSync(path, 'utf8'))?.[1];
}

test('a case made with New Case is named from the Case Explorer, and its export is titled so', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto('/?lang=en');
  await page.getByTestId('welcome').getByRole('button', { name: 'New case' }).click();
  await expect(row(page, /^New assurance case/)).toBeVisible();
  const made = (await revision(page))!;
  expect(await exportedTitle(page)).toContain('New assurance case');

  // From the keyboard, as a module's: the menu of its row, its item, and the name selected.
  await row(page, /^New assurance case/).click();
  await row(page, /^New assurance case/).press('Shift+F10');
  const menu = page.getByRole('menu', { name: 'Case Explorer: New assurance case' });
  await expect(menu.getByRole('menuitem', { name: 'Rename Module…' })).toHaveCount(0);
  await menu.getByRole('menuitem', { name: 'Rename Case…' }).press('Enter');
  await expect(dialog(page)).toHaveAccessibleName('Rename the case');
  const name = dialog(page).getByTestId('module-name');
  await expect(name).toBeFocused();
  await expect(name).toHaveValue('New assurance case');
  // A case in English alone has no language to choose.
  await expect(dialog(page).getByRole('radio')).toHaveCount(0);
  // With no name there is nothing to rename it to, and Rename says so.
  await name.fill('  ');
  await name.press('Enter');
  const rename = dialog(page).getByTestId('module-confirm');
  await expect(rename).toHaveAttribute('aria-disabled', 'true');
  await expect(rename).toHaveAccessibleDescription('Enter a name');
  expect(await revision(page)).toBe(made);
  await name.fill(' Enterprise trust ');
  await name.press('Enter');
  await expect(dialog(page)).toHaveCount(0);
  await expect(status(page)).toHaveText('Case renamed to Enterprise trust.');
  await expect(row(page, /^Enterprise trust/)).toBeFocused();
  expect(await exportedTitle(page)).toContain('Enterprise trust');

  // One undo takes it back.
  await page.keyboard.press('ControlOrMeta+z');
  await expect(row(page, /^New assurance case/)).toBeVisible();
  await expect(row(page, /^Enterprise trust/)).toHaveCount(0);
});

test('a case in two languages is named in the one chosen, and the name says so wherever it is shown', async ({ page }) => {
  await opened(page, 'languages.sacm.xmi');
  await row(page, /^Languages/).click({ button: 'right' });
  await page.getByRole('menuitem', { name: 'Rename Case…' }).click();
  const choice = dialog(page).getByRole('radiogroup', { name: 'Name language' }).or(dialog(page).getByRole('group', { name: 'Name language' }));
  const name = dialog(page).getByTestId('module-name');
  await expect(name).toBeFocused();
  await expect(choice.getByRole('radio', { name: 'English' })).toBeChecked();
  await expect(name).toHaveAttribute('lang', 'en');
  // The choice is before the text, one Shift+Tab away, and the arrows change it.
  await name.fill('Bremsen');
  await page.keyboard.press('Shift+Tab');
  await expect(choice.getByRole('radio', { name: 'English' })).toBeFocused();
  await page.keyboard.press('ArrowRight');
  await expect(choice.getByRole('radio', { name: 'German' })).toBeChecked();
  await expect(name).toHaveAttribute('lang', 'de');
  await name.press('Enter');
  await expect(dialog(page)).toHaveCount(0);
  await expect(status(page)).toHaveText('Case renamed to Bremsen.');
  await expect(status(page).locator('[lang="de"]')).toHaveText('Bremsen');
  await expect(row(page, /^Bremsen/).locator('[lang="de"]').first()).toHaveText('Bremsen');
  expect(await revision(page)).toBe(2);
  // The same text in another language is an edit of its own (LG6).
  await row(page, /^Bremsen/).click({ button: 'right' });
  await page.getByRole('menuitem', { name: 'Rename Case…' }).click();
  await expect(choice.getByRole('radio', { name: 'German' })).toBeChecked();
  await choice.getByRole('radio', { name: 'English' }).check();
  // Enter on the choice confirms, as in the name; the status says what changed.
  await choice.getByRole('radio', { name: 'English' }).press('Enter');
  await expect(dialog(page)).toHaveCount(0);
  await expect(status(page)).toHaveText('The case’s name is now in English.');
  await expect(row(page, /^Bremsen/).locator('[lang="en"]').first()).toHaveText('Bremsen');
  expect(await revision(page)).toBe(3);
});

test('another file opened while the name is asked for takes the dialog with it', async ({ page }) => {
  await opened(page, 'languages.sacm.xmi');
  await row(page, /^Languages/).click({ button: 'right' });
  await page.getByRole('menuitem', { name: 'Rename Case…' }).click();
  await dialog(page).getByTestId('module-name').fill('Meant for the first');
  // As a file still being read comes in: its case has the id of the first's.
  const other = readFileSync('../testdata/sacm/languages.sacm.xmi', 'utf8').replaceAll('content="Languages"', 'content="Second"');
  await page.getByTestId('open-file').setInputFiles({ name: 'second.sacm', mimeType: 'application/xml', buffer: Buffer.from(other) });
  await expect(row(page, /^Second/)).toBeVisible();
  await expect(dialog(page)).toHaveCount(0);
});

test('a pattern beside a case in one file has no Rename Case…, which the core would refuse', async ({ page }) => {
  await opened(page, 'languages.sacm.xmi');
  const ns = 'xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001"';
  const mixed = `<?xml version="1.0" encoding="UTF-8"?><xmi:XMI ${ns}><sacm:AssuranceCasePackage xmi:id="pattern" isAbstract="true"><name content="Hazard"/></sacm:AssuranceCasePackage><sacm:AssuranceCasePackage xmi:id="case"><name content="Braking"/><argumentPackage xmi:id="m"><name content="Main"/></argumentPackage></sacm:AssuranceCasePackage></xmi:XMI>`;
  await page.getByTestId('open-file').setInputFiles({ name: 'mixed.sacm', mimeType: 'application/xml', buffer: Buffer.from(mixed) });
  await row(page, /^Hazard/).click({ button: 'right' });
  await expect(page.getByRole('menuitem', { name: 'New Module…' })).toBeVisible();
  await expect(page.getByRole('menuitem', { name: 'Rename Case…' })).toHaveCount(0);
  await page.keyboard.press('Escape');
  await row(page, /^Braking/).click({ button: 'right' });
  await expect(page.getByRole('menuitem', { name: 'Rename Case…' })).toBeVisible();
});

test('a pattern’s own row has no Rename Case…: its name is set in Pattern Properties', async ({ page }) => {
  await opened(page, 'pattern-file.sacm.xmi');
  const pattern = page.getByRole('tree', { name: 'Case Explorer' }).getByRole('treeitem').nth(1);
  await pattern.click({ button: 'right' });
  await expect(page.getByRole('menu').getByRole('menuitem', { name: 'New Module…' })).toBeVisible();
  await expect(page.getByRole('menuitem', { name: /^Rename/ })).toHaveCount(0);
});

test('the case is renamed in Japanese words', async ({ page }) => {
  await opened(page, 'languages-en.sacm.xmi', 'ja');
  await row(page, /^LanguagesEnglish/, 'ケースエクスプローラー').click({ button: 'right' });
  await page.getByRole('menuitem', { name: 'ケース名を変更…' }).click();
  await expect(dialog(page)).toHaveAccessibleName('ケース名の変更');
  // The interface's language is the second one a case in English is written in (LG4).
  await dialog(page).getByRole('radio', { name: '日本語' }).check();
  await dialog(page).getByTestId('module-name').fill('制動装置');
  await dialog(page).getByTestId('module-confirm').click();
  await expect(status(page)).toHaveText('ケース名を 制動装置 に変更しました。');
  await expect(status(page).locator('[lang="ja"]')).toHaveText('制動装置');
});
