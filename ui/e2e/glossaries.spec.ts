// The case's glossaries (W109, W110 of the mapping record, #1602): one
// renamed from its row in the Glossary tab and in the Case Explorer, another
// added, and a new term saying which it goes to. Each change is one undo
// step, and all of it is done from the keyboard.

import { expect, test, type Page } from '@playwright/test';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const revision = async (page: Page) => (await hook(page))?.revision;
const status = (page: Page) => page.getByTestId('status');
const list = (page: Page) => page.getByTestId('glossary-list');
const item = (page: Page, name: string) => list(page).getByRole('treeitem', { name: new RegExp(`^${name}`) });
const row = (page: Page, name: string, explorer = 'Case Explorer') => page.getByRole('tree', { name: explorer }).getByRole('treeitem', { name: new RegExp(`^${name}`) });
const dialog = (page: Page, name: string) => page.getByRole('dialog', { name });

async function opened(page: Page, sample = 'terms.sacm.xmi', language = 'en', tab: string | null = 'Glossary') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}&lang=${language}`);
  await expect.poll(() => revision(page)).toBe(1);
  if (tab === null) return;
  await page.getByRole('button', { name: tab, exact: true }).click();
  await expect(page.getByTestId('glossary-panel')).toBeVisible();
}

test('a glossary is renamed where the Glossary tab shows it, and one undo takes it back', async ({ page }) => {
  await opened(page);
  await item(page, 'CoreTerms').focus();
  await page.keyboard.press('Enter');
  await expect(item(page, 'CoreTerms')).toHaveAttribute('aria-selected', 'true');
  await page.keyboard.press('F2');
  const name = page.getByTestId('glossary-package-name');
  await expect(name).toBeFocused();
  await expect(name).toHaveValue('CoreTerms');
  // Another glossary's name: refused, and nothing changes.
  await name.fill('Standards');
  await name.press('Enter');
  await expect(status(page)).toContainText('Another glossary has that name.');
  expect(await revision(page)).toBe(1);
  await name.fill('Core words');
  await name.press('Enter');
  await expect(status(page)).toHaveText('Glossary renamed to Core words.');
  await expect(item(page, 'Core words')).toHaveAttribute('aria-selected', 'true');
  await expect(row(page, 'Core words')).toBeVisible();
  await name.blur();
  await page.keyboard.press('ControlOrMeta+z');
  await expect(item(page, 'CoreTerms')).toBeVisible();
  await expect(item(page, 'Core words')).toHaveCount(0);
});

test('another glossary is added from the Glossary tab, and a term goes in the one said', async ({ page }) => {
  await opened(page);
  await item(page, 'Standards').focus();
  await page.keyboard.press('Enter');
  const add = page.getByTestId('glossary-add-package');
  await add.focus();
  await page.keyboard.press('Enter');
  const asked = dialog(page, 'Add a glossary');
  const name = asked.getByTestId('module-name');
  await expect(name).toBeFocused();
  await expect(name).toHaveValue('Glossary');
  await name.fill('Standards');
  await name.press('Enter');
  await expect(asked).toContainText('Another glossary has that name.');
  await expect(name).toBeFocused();
  await name.fill('Road rules');
  await name.press('Enter');
  await expect(asked).toHaveCount(0);
  await expect(status(page)).toHaveText('Glossary Road rules added.');
  // Its row, focused; a term added now goes in it, and the dialog says so.
  await expect(item(page, 'Road rules')).toBeFocused();
  await expect(item(page, 'Road rules')).toHaveAttribute('aria-selected', 'true');
  await page.getByTestId('glossary-add').focus();
  await page.keyboard.press('Enter');
  const term = dialog(page, 'Add a term');
  await expect(term.getByRole('option', { name: 'Road rules' })).toHaveAttribute('aria-selected', 'true');
  await expect(term.getByRole('option')).toHaveText(['CoreTerms', 'Standards', 'Road rules']);
  await term.getByTestId('add-term-text').fill('SOTIF');
  await term.getByTestId('add-term-text').press('Enter');
  await expect(term).toHaveCount(0);
  await expect(list(page).getByRole('treeitem').nth(-2)).toHaveText(/^Road rules/);
  await expect(list(page).getByRole('treeitem').nth(-1)).toHaveText(/^SOTIF/);
  // One undo step each: the term, then the glossary.
  await item(page, 'Road rules').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect(item(page, 'SOTIF')).toHaveCount(0);
  await expect(item(page, 'Road rules')).toBeVisible();
  await page.keyboard.press('ControlOrMeta+z');
  await expect(item(page, 'Road rules')).toHaveCount(0);
});

test('a glossary chosen in the Add term dialog takes the term, whichever is selected', async ({ page }) => {
  await opened(page);
  await item(page, 'ODD').click();
  await page.getByTestId('glossary-add').click();
  const term = dialog(page, 'Add a term');
  await expect(term.getByRole('option', { name: 'CoreTerms' })).toHaveAttribute('aria-selected', 'true');
  await term.getByTestId('add-term-text').fill('ISO 21448');
  await term.getByRole('option', { name: 'Standards' }).click();
  await term.getByTestId('add-term-confirm').click();
  await expect(list(page).getByRole('treeitem').nth(-1)).toHaveText(/^ISO 21448/);
});

test('a case with one glossary is asked nothing and shows nothing more', async ({ page }) => {
  await opened(page, 'evidence.sacm.xmi');
  await expect(list(page).getByRole('treeitem', { level: 1 })).toHaveCount(1);
  await expect(page.getByTestId('glossary-add-package')).toHaveCount(0);
  await page.getByTestId('glossary-add').click();
  await expect(dialog(page, 'Add a term').getByRole('listbox')).toHaveCount(0);
});

test('from the Case Explorer, a glossary is added to a case with none, and renamed', async ({ page }) => {
  await opened(page, 'no-problems.sacm.xmi', 'en', null);
  const file = page.getByRole('tree', { name: 'Case Explorer' }).getByRole('treeitem').first();
  await file.focus();
  await page.keyboard.press('Shift+F10');
  await expect(page.getByRole('menuitem', { name: 'Rename Glossary…' })).toHaveCount(0);
  await page.getByRole('menuitem', { name: 'New Glossary…' }).press('Enter');
  const name = page.getByTestId('module-name');
  await expect(name).toBeFocused();
  await name.fill('Road rules');
  await name.press('Enter');
  // Shown in the Glossary tab, with no term yet.
  await expect(item(page, 'Road rules')).toBeFocused();
  await row(page, 'Road rules').focus();
  await page.keyboard.press('Shift+F10');
  await page.getByRole('menuitem', { name: 'Rename Glossary…' }).press('Enter');
  const asked = dialog(page, 'Rename the glossary');
  await expect(asked.getByTestId('module-name')).toHaveValue('Road rules');
  await asked.getByTestId('module-name').fill('Rules of the road');
  await asked.getByTestId('module-name').press('Enter');
  await expect(status(page)).toHaveText('Glossary renamed to Rules of the road.');
  await expect(row(page, 'Rules of the road')).toBeFocused();
});

test('in Japanese, a new glossary is named in the language chosen', async ({ page }) => {
  await opened(page, 'terms.sacm.xmi', 'ja', '用語集');
  await item(page, 'Standards').click();
  await page.getByTestId('glossary-add-package').click();
  const asked = dialog(page, '用語集を追加');
  await expect(asked.getByTestId('module-name')).toHaveValue('用語集');
  await expect(asked.getByRole('radio', { name: '日本語' })).toBeChecked();
  await asked.getByTestId('module-name').fill('道路規則');
  await asked.getByTestId('module-name').press('Enter');
  await expect(status(page)).toHaveText('用語集 道路規則 を追加しました。');
  await expect(item(page, '道路規則')).toBeFocused();
  await expect(item(page, '道路規則').locator('[lang="ja"]').first()).toHaveText('道路規則');
});
