// The Glossary tab (milestone 3, step 1, G2; L1, L2, L9 and W40 to W43): the
// case's terms under their categories, by package (#1657); a term or a category
// added, changed and removed there, each one undo step; and one that
// something still uses is not removed, the refusal naming what uses it.

import { expect, test, type Page } from '@playwright/test';
import { toggletipSaid } from './patterns';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const status = (page: Page) => page.getByTestId('status');
const list = (page: Page) => page.getByTestId('glossary-list');
const item = (page: Page, name: string) => list(page).getByRole('treeitem', { name: new RegExp(`^${name}`, 'i') });
const revision = async (page: Page) => (await hook(page))?.revision;

async function opened(page: Page, sample = 'terms.sacm.xmi', query = '', tab = 'Glossary') {
  await page.goto(`/?sample=${sample}${query}`);
  await expect.poll(() => revision(page)).toBe(1);
  // The dock starts closed: its rail opens the tab.
  await page.getByRole('button', { name: tab, exact: true }).click();
  await expect(page.getByTestId('glossary-panel')).toBeVisible();
}

test('the terms are listed under their categories, by package, and a term shows what it is', async ({ page }) => {
  await opened(page);
  await expect(list(page).getByRole('treeitem')).toHaveText([
    /^CoreTerms\s*5 terms$/,
    /^Scope\s*1 term$/,
    // As the statements write it, not by its full name (#1586).
    /^ODD$/,
    /^Risk\s*2 terms$/,
    /^hazard$/i,
    /^危険源$/,
    // In no category: under the package itself, after them.
    /^safety case$/i,
    /^safety$/i,
    /^Standards\s*1 term$/,
    // An expression with no name is shown by its text (L2).
    /^ISO 26262/,
  ]);
  await expect(item(page, 'ODD')).toHaveAttribute('aria-level', '3');
  await expect(item(page, 'Safety case')).toHaveAttribute('aria-level', '2');
  await item(page, 'ODD').click();
  await expect(page.getByTestId('glossary-name')).toHaveValue('Operational design domain');
  await expect(page.getByTestId('glossary-text')).toHaveValue('ODD');
  await expect(page.getByTestId('glossary-definition')).toHaveValue('The conditions under which the system is designed to operate.');
  await expect(page.getByTestId('glossary-source')).toHaveValue('ISO 34503:2023');
  await expect(page.getByTestId('glossary-term-categories')).toHaveText('Scope');
  // An expression has no source.
  await item(page, 'ISO 26262').click();
  await expect(page.getByTestId('glossary-text')).toHaveValue('ISO 26262');
  await expect(page.getByTestId('glossary-source')).toHaveCount(0);
});

test('a term is added to the package chosen, changed, and taken back one step at a time', async ({ page }) => {
  await opened(page);
  await item(page, 'Standards').click();
  await page.getByTestId('glossary-add').click();
  const dialog = page.getByRole('dialog', { name: 'Add a term' });
  // Written as another term is: refused on the field, and the dialog stays.
  await dialog.getByTestId('add-term-text').fill('ODD');
  await dialog.getByTestId('add-term-text').press('Enter');
  await expect(dialog).toContainText('Another term is written the same.');
  await expect.poll(() => revision(page)).toBe(1);
  await dialog.getByTestId('add-term-text').fill('fault');
  // Enter begins a line of the definition, and adds nothing.
  await dialog.getByTestId('add-term-definition').fill('An abnormal condition.');
  await dialog.getByTestId('add-term-definition').press('Enter');
  await expect(dialog).toBeVisible();
  await dialog.getByTestId('add-term-definition').fill('An abnormal condition.');
  await dialog.getByTestId('add-term-confirm').click();
  await expect(dialog).toBeHidden();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText('Term fault added.');
  // In the package chosen, selected and focused, with its definition.
  await expect(list(page).getByRole('treeitem').nth(-1)).toHaveText(/^fault/);
  await expect(list(page).getByRole('treeitem').nth(-1)).toBeFocused();
  await expect(page.getByTestId('glossary-definition')).toHaveValue('An abnormal condition.');
  // Its full name, for an abbreviation, is optional: none until given.
  await expect(page.getByTestId('glossary-name')).toHaveValue('');
  await page.getByTestId('glossary-source').fill('ISO 26262-1');
  await page.getByTestId('glossary-source').press('Enter');
  await expect.poll(() => revision(page)).toBe(3);

  // Undo takes back one change at a time, from outside the fields: the term with its definition as one.
  await page.getByTestId('glossary-source').blur();
  await page.keyboard.press('ControlOrMeta+z');
  await expect(page.getByTestId('glossary-source')).toHaveValue('');
  await page.keyboard.press('ControlOrMeta+z');
  await expect(item(page, 'fault')).toHaveCount(0);
});

test('with several packages and none chosen, the add asks which', async ({ page }) => {
  await opened(page);
  await page.getByTestId('glossary-add').click();
  const dialog = page.getByRole('dialog', { name: 'Add a term' });
  // The list is labelled, with no sentence above it (DG2); how a term is
  // matched is behind its (?) (DG1).
  await expect(dialog.locator('.datum-meta, .datum-field-message')).toHaveCount(0);
  await expect(dialog.getByRole('listbox', { name: 'Glossary' })).toBeVisible();
  const matched = dialog.getByTestId('add-term-text-tip');
  await matched.getByRole('button', { name: 'About Term' }).click();
  await expect(await toggletipSaid(matched)).toHaveText('Matched as written, capitals too.');
  await page.keyboard.press('Escape');
  await expect(dialog).toBeVisible();
  await dialog.getByTestId('add-term-text').fill('fault');
  await expect(dialog.getByTestId('add-term-confirm')).toHaveAttribute('aria-disabled', 'true');
  await expect(dialog.getByTestId('add-term-confirm')).toHaveAccessibleDescription('Choose a glossary');
  await dialog.getByRole('option', { name: 'CoreTerms' }).click();
  await dialog.getByTestId('add-term-confirm').click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(list(page).getByRole('treeitem').nth(8)).toHaveText(/^fault/);
});

test('a term something uses is not removed, and the refusal names what uses it', async ({ page }) => {
  await opened(page);
  await item(page, 'ODD').click();
  await page.getByTestId('glossary-remove').click();
  // G3's statement is the term itself.
  const refusal = page.getByTestId('glossary-in-use');
  await expect(refusal).toHaveText('Not removed: it is still used by G3’s statement.');
  await expect(status(page)).toHaveText('Nothing changed. Something still uses it, so it is not removed.');
  expect(await revision(page)).toBe(1);
  // The link shows the node.
  await refusal.getByRole('button', { name: 'G3’s statement' }).click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');

  // One nothing uses is removed, from the keyboard too, and the next takes its place.
  await item(page, 'Safety case').click();
  await page.keyboard.press('Delete');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText('Term safety case removed.');
  // Named as the statements write it, a text in no language (LG7, #1190).
  await expect(status(page).locator('span[lang=""]')).toHaveText('safety case');
  await expect(item(page, 'Safety case')).toHaveCount(0);
  await expect(item(page, 'Safety')).toHaveAttribute('aria-selected', 'true');
  // The focus with it, so that a second Delete is of what is said.
  await expect(item(page, 'Safety')).toBeFocused();
  // The last of its category: the one before it takes its place, not the
  // next category or package, where an add would then go.
  await item(page, '危険源').click();
  await page.getByTestId('glossary-remove').click();
  await expect.poll(() => revision(page)).toBe(3);
  await expect(item(page, 'Hazard')).toHaveAttribute('aria-selected', 'true');
  await expect(item(page, 'Standards')).toHaveAttribute('aria-selected', 'false');
});

test('categories are set on a term, added, renamed, and kept while a term names them', async ({ page }) => {
  await opened(page);
  await item(page, 'Safety').filter({ hasNotText: 'case' }).click();
  await page.getByTestId('glossary-categories-menu').click();
  await page.getByRole('menuitemcheckbox', { name: 'Risk' }).click();
  await expect.poll(() => revision(page)).toBe(2);
  await page.keyboard.press('Escape');
  await expect(page.getByTestId('glossary-term-categories')).toHaveText('Risk');

  // Moved under it, and still selected.
  await expect(item(page, 'Risk')).toHaveText(/^Risk\s*3 terms$/);
  await expect(item(page, 'Safety').filter({ hasNotText: 'case' })).toHaveAttribute('aria-level', '3');
  await expect(item(page, 'Safety').filter({ hasNotText: 'case' })).toHaveAttribute('aria-selected', 'true');
  await item(page, 'Risk').click();
  await page.getByTestId('glossary-remove').click();
  await expect(page.getByTestId('glossary-in-use')).toHaveText('Not removed: it is still used by term Hazard, term Safety, term 危険源.');

  // Added to the selected one's package, named to be renamed.
  await page.getByTestId('glossary-add-category').click();
  await expect.poll(() => revision(page)).toBe(3);
  await expect(status(page)).toHaveText('Category Category added.');
  await expect(page.getByTestId('glossary-category-name')).toBeFocused();
  await page.keyboard.type('Method');
  await page.keyboard.press('Enter');
  await expect.poll(() => revision(page)).toBe(4);
  await expect(item(page, 'Method')).toBeVisible();
  // Another, while one is named as a new one is: named apart.
  await page.getByTestId('glossary-add-category').click();
  await expect.poll(() => revision(page)).toBe(5);
  await expect(status(page)).toHaveText('Category Category added.');
  await page.getByTestId('glossary-add-category').click();
  await expect.poll(() => revision(page)).toBe(6);
  await expect(status(page)).toHaveText('Category Category 2 added.');
  await page.locator('body').click({ position: { x: 1, y: 1 } });
  await page.keyboard.press('ControlOrMeta+z');
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => revision(page)).toBe(8);
  await item(page, 'Method').click();
  const name = page.getByTestId('glossary-category-name');
  await name.fill('Scope');
  await name.press('Enter');
  await expect(status(page)).toHaveText('Nothing changed. Another category of this glossary has that name.');
  // Nothing names it: removed.
  await item(page, 'Method').click();
  await page.getByTestId('glossary-remove').click();
  await expect(status(page)).toHaveText('Category Method removed.');
});

test('a term in two categories is under both, and stays on the row it was chosen on', async ({ page }) => {
  await opened(page);
  await item(page, 'ODD').click();
  await page.getByTestId('glossary-categories-menu').click();
  await page.getByRole('menuitemcheckbox', { name: 'Risk' }).click();
  await expect.poll(() => revision(page)).toBe(2);
  await page.keyboard.press('Escape');
  await expect(item(page, 'ODD')).toHaveCount(2);
  // One term, counted once.
  await expect(item(page, 'CoreTerms')).toHaveText(/^CoreTerms\s*5 terms$/);
  const [first, second] = [item(page, 'ODD').nth(0), item(page, 'ODD').nth(1)];
  await expect(first).toHaveAttribute('aria-selected', 'true');
  await expect(second).toHaveAttribute('aria-selected', 'false');
  // By the keyboard, past both: neither catches the selection.
  await first.focus();
  await page.keyboard.press('ArrowDown');
  await expect(item(page, 'Risk')).toBeFocused();
  await page.keyboard.press('ArrowDown');
  await expect(second).toBeFocused();
  await expect(second).toHaveAttribute('aria-selected', 'true');
  await expect(first).toHaveAttribute('aria-selected', 'false');
  await expect(page.getByTestId('glossary-text')).toHaveValue('ODD');
  await page.keyboard.press('ArrowDown');
  await expect(item(page, 'Hazard')).toBeFocused();
});

test('a term added with a category selected goes in it, though it is closed', async ({ page }) => {
  await opened(page);
  const risk = item(page, 'Risk');
  await risk.click();
  await page.keyboard.press('ArrowLeft');
  await expect(risk).toHaveAttribute('aria-expanded', 'false');
  await page.getByTestId('glossary-add').click();
  await expect(page.getByTestId('add-term-category')).toHaveText('Risk');
  await page.getByTestId('add-term-text').fill('fault');
  await page.getByTestId('add-term-definition').fill('An abnormal condition.');
  await page.getByTestId('add-term-confirm').click();
  await expect(risk).toHaveText(/^Risk\s*3 terms$/);
  await expect(item(page, 'fault')).toBeFocused();
  await expect(item(page, 'fault')).toHaveAttribute('aria-level', '3');
  await expect(page.getByTestId('glossary-term-categories')).toHaveText('Risk');
  // One step: said as the term added, and one undo takes it away whole.
  await expect(status(page)).toHaveText('Term fault added.');
  await expect.poll(() => revision(page)).toBe(2);
  await page.keyboard.press('ControlOrMeta+z');
  await expect(item(page, 'fault')).toHaveCount(0);
  await expect(risk).toHaveText(/^Risk\s*2 terms$/);
  await page.keyboard.press('ControlOrMeta+y');
  await expect(item(page, 'fault')).toHaveAttribute('aria-level', '3');
  // In the other glossary, chosen in the dialog, there is no such category.
  await risk.click();
  await page.getByTestId('glossary-add').click();
  await page.getByTestId('add-term-text').fill('ISO 21448');
  await page.getByRole('dialog').getByRole('option', { name: 'Standards' }).click();
  await expect(page.getByTestId('add-term-category')).toHaveText('None');
  await page.getByTestId('add-term-confirm').click();
  await expect(item(page, 'ISO 21448')).toHaveAttribute('aria-level', '2');
  await expect(risk).toHaveText(/^Risk\s*3 terms$/);
});

test('a term given a category that is closed is shown in it, and one closed over stays closed', async ({ page }) => {
  await opened(page);
  const risk = item(page, 'Risk');
  await risk.click();
  await page.keyboard.press('ArrowLeft');
  await expect(item(page, 'Hazard')).toHaveCount(0);
  await item(page, 'Safety case').click();
  await page.getByTestId('glossary-categories-menu').click();
  await page.getByRole('menuitemcheckbox', { name: 'Risk' }).click();
  await page.keyboard.press('Escape');
  await expect(item(page, 'Safety case')).toHaveAttribute('aria-level', '3');
  await expect(item(page, 'Safety case')).toHaveAttribute('aria-selected', 'true');
  // Its category closed from the term, twice Left: it does not open again.
  await item(page, 'Safety case').focus();
  await page.keyboard.press('ArrowLeft');
  await expect(risk).toBeFocused();
  await page.keyboard.press('ArrowLeft');
  await expect(risk).toHaveAttribute('aria-expanded', 'false');
});

test('both adds are always there, and the detail’s categories are unavailable where there are none', async ({ page }) => {
  await opened(page);
  await expect(page.getByTestId('glossary-panel').getByRole('radio', { name: 'Terms' })).toHaveCount(0);
  for (const name of ['CoreTerms', 'Risk', 'ODD']) {
    await item(page, name).click();
    await expect(page.getByTestId('glossary-add')).toBeVisible();
    await expect(page.getByTestId('glossary-add-category')).toBeVisible();
  }
  await item(page, 'ISO 26262').click();
  await expect(page.getByTestId('glossary-categories-menu')).toHaveAttribute('aria-disabled', 'true');
  await expect(page.getByTestId('glossary-categories-menu')).toHaveAccessibleDescription('This glossary has no categories.');
  // All three reached at 320 px, one under another.
  await page.setViewportSize({ width: 320, height: 600 });
  for (const id of ['glossary-add', 'glossary-add-category', 'glossary-remove']) {
    const box = (await page.getByTestId(id).boundingBox())!;
    expect(box.x + box.width).toBeLessThanOrEqual(320);
  }
});

test('given a category before its own, a term stays on its row, and the focus follows an undo', async ({ page }) => {
  await opened(page);
  await item(page, 'Hazard').click();
  await page.getByTestId('glossary-categories-menu').click();
  await page.getByRole('menuitemcheckbox', { name: 'Scope' }).click();
  await page.keyboard.press('Escape');
  await expect(item(page, 'Hazard')).toHaveCount(2);
  await expect(item(page, 'Hazard').nth(1)).toHaveAttribute('aria-selected', 'true');
  // The row under Scope goes with the undo: the focus, on it, goes to the one left.
  await item(page, 'Hazard').nth(0).click();
  await page.keyboard.press('ControlOrMeta+z');
  await expect(item(page, 'Hazard')).toHaveCount(1);
  await expect(item(page, 'Hazard')).toBeFocused();
  await expect(item(page, 'Hazard')).toHaveAttribute('aria-selected', 'true');
});

test('Delete is of the row with the focus, not of a term hidden in it', async ({ page }) => {
  await opened(page);
  // Nothing uses 危険源, so a Delete that took it for its category would remove it.
  await item(page, '危険源').click();
  await item(page, 'Risk').locator('.datum-tree-toggle').click();
  await expect(item(page, 'Risk')).toBeFocused();
  await page.keyboard.press('Delete');
  await expect(page.getByTestId('glossary-in-use')).toContainText('term 危険源');
  await expect(item(page, 'Risk')).toHaveAttribute('aria-selected', 'true');
  expect(await revision(page)).toBe(1);
});

test('the first term of a file with no glossary makes one', async ({ page }) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi');
  await expect(list(page)).toHaveText('The case has no terms.');
  await page.getByTestId('glossary-add').click();
  const dialog = page.getByRole('dialog', { name: 'Add a term' });
  // Said once it is made, not before (DG3).
  await expect(dialog.locator('.datum-meta')).toHaveCount(0);
  await dialog.getByTestId('add-term-text').fill('hazard');
  await dialog.getByTestId('add-term-text').press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText('Term hazard added, in a new glossary.');
  await expect(list(page).getByRole('treeitem')).toHaveText([/^Glossary\s*1/, /^hazard/]);
  // One step takes back both.
  await page.locator('body').click({ position: { x: 1, y: 1 } });
  await page.keyboard.press('ControlOrMeta+z');
  await expect(list(page)).toHaveText('The case has no terms.');
});

test('in Japanese, the tab and the definitions are in Japanese', async ({ page }) => {
  await opened(page, 'terms.sacm.xmi', '&lang=ja', '用語集');
  await item(page, 'ODD').click();
  await expect(page.getByTestId('glossary-definition-second')).toHaveValue('システムが動作するよう設計された条件。');
  await page.getByTestId('glossary-remove').click();
  await expect(page.getByTestId('glossary-in-use')).toHaveText('削除していません。G3 のステートメント で使われています。');
});

test('added in Japanese, a term is focused in its package opened, or its Japanese definition is when it has none', async ({ page }) => {
  await opened(page, 'terms.sacm.xmi', '&lang=ja', '用語集');
  // Its package closed: opened, so that the term is seen (#1586).
  const standards = item(page, 'Standards');
  await standards.click();
  await standards.press('ArrowLeft');
  await expect(standards).toHaveAttribute('aria-expanded', 'false');
  await page.getByTestId('glossary-add').click();
  await page.getByTestId('add-term-text').fill('故障');
  await page.getByTestId('add-term-definition').fill('異常な状態。');
  // Ctrl+Enter adds from the definition, where Enter begins a line.
  await page.getByTestId('add-term-definition').press('Control+Enter');
  await expect(item(page, '故障')).toBeFocused();
  await expect(page.getByTestId('glossary-definition-second')).toHaveValue('異常な状態。');
  // One field, in the language the switch is on (#1570).
  await expect(page.getByTestId('glossary-definition')).toHaveCount(0);
  await page.getByTestId('glossary-add').click();
  await page.getByTestId('add-term-text').fill('誤り');
  await page.getByTestId('add-term-text').press('Enter');
  await expect(item(page, '誤り')).toBeVisible();
  await expect(page.getByTestId('glossary-definition-second')).toBeFocused();
});
