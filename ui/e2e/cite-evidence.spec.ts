// Cite existing evidence… (#1380, W101): a Solution cites an Artifact or a
// Resource the file holds already, chosen from a filtered table, from the
// end of its Evidence section, from its menu on the canvas and from its row's
// menu in the Evidence register. A citation is one undo step and the status
// names who else cites it; what the Solution cites already is listed,
// unavailable, saying so. "Shared with" names each other citer as a link
// that selects it.

import { expect, test, type Page } from '@playwright/test';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const revision = async (page: Page) => (await hook(page))?.revision;
const selected = async (page: Page) => (await hook(page))?.selected ?? null;
const table = (page: Page, name = 'Evidence') => page.getByRole('grid', { name });
const row = (page: Page, id: string, name = 'Evidence') => table(page, name).locator(`tbody tr[data-id="${id}"]`);
const status = (page: Page) => page.getByTestId('status');
const dialog = (page: Page) => page.getByRole('dialog');
const listed = (page: Page) => page.getByTestId('cite-elements').locator('tbody tr[data-id]');
const listedIds = (page: Page) => listed(page).evaluateAll((each) => each.map((element) => element.getAttribute('data-id')));

async function opened(page: Page, query = '', tab = 'Evidence') {
  await page.goto(`/?sample=evidence.sacm.xmi${query}`);
  await expect.poll(() => revision(page)).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  await page.getByRole('button', { name: tab, exact: true }).click();
  await expect(page.getByTestId('evidence-panel')).toBeVisible();
}

async function choose(page: Page, id: string, name = 'Evidence') {
  await row(page, id, name).evaluate((element) => element.scrollIntoView({ block: 'center' }));
  await row(page, id, name).click();
  await expect.poll(() => selected(page)).toBe(id);
}

test('a Solution cites an artifact another cites, from its Evidence section, and Undo takes it back', async ({ page }) => {
  await opened(page);
  await choose(page, 'Sn2');
  const button = page.getByTestId('cite-existing');
  await expect(button).toHaveText('Cite existing evidence…');
  await button.click();
  await expect(dialog(page)).toHaveAccessibleName('Cite existing evidence for Sn2');
  // Focus starts in the filter; every Artifact and Resource of the file is listed.
  await expect(page.getByTestId('cite-filter')).toBeFocused();
  await expect(page.getByTestId('cite-count')).toHaveText('10 artifacts and resources');
  await expect(listed(page).first()).toContainText(['Artifact']);
  const report = page.getByTestId('cite-elements').locator('tbody tr[data-id="ART_report"]');
  await expect(report.locator('td, th')).toHaveText(['Artifact', 'Brake test report, issue 3', '', '', 'Sn1']);
  const uncited = page.getByTestId('cite-elements').locator('tbody tr[data-id="RES_review"]');
  await expect(uncited.locator('td, th').nth(4)).toHaveText('Sn6');
  // Narrowed by the filter; Enter in it cites the row chosen.
  await page.getByTestId('cite-filter').fill('brake test');
  await expect.poll(() => listedIds(page)).toEqual(['ART_report']);
  await expect(page.getByTestId('cite-count')).toHaveText('1 of 10 artifacts and resources');
  await page.getByTestId('cite-filter').press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(dialog(page)).toHaveCount(0);
  await expect(status(page)).toHaveText('Sn2 now cites artifact “Brake test report, issue 3”, shared with Sn1.');
  await expect(page.getByTestId('element-cites')).toHaveText('Resource; Artifact “Brake test report, issue 3”');
  // Focus is back on the button, the new fields above it.
  await expect(button).toBeFocused();
  await expect(page.getByTestId('artifact-shared')).toHaveText('Shared with Sn1');
  // The citer is a link that selects it.
  await page.getByTestId('artifact-shared').getByRole('button', { name: 'Sn1' }).click();
  await expect.poll(() => selected(page)).toBe('Sn1');
  await expect(page.getByTestId('artifact-shared')).toHaveText('Shared with Sn2');
  // One undo step.
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => revision(page)).toBe(3);
  await expect(page.getByTestId('artifact-shared')).toHaveCount(0);
});

test('what the Solution cites already is listed, unavailable, and Escape cites nothing', async ({ page }) => {
  await opened(page);
  await choose(page, 'Sn1');
  await page.getByTestId('cite-existing').click();
  await expect(page.getByTestId('cite-filter')).toBeFocused();
  // The first row it may cite is chosen, not one it cites already.
  await expect(page.getByTestId('cite-elements').locator('tbody tr[aria-selected="true"]')).toHaveAttribute('data-id', 'ART_audit');
  // Into the table, one stop; the arrow keys choose the row it cites.
  await page.keyboard.press('Tab');
  await page.keyboard.press('ArrowUp');
  await expect(page.getByTestId('cite-elements').locator('tbody tr[aria-selected="true"]')).toHaveAttribute('data-id', 'ART_report');
  await expect(page.getByTestId('cite-confirm')).toHaveAttribute('aria-disabled', 'true');
  await page.keyboard.press('Enter');
  await expect(page.getByTestId('cite-refusal')).toHaveText('Already cited by Sn1');
  await expect.poll(() => revision(page)).toBe(1);
  await page.keyboard.press('Escape');
  await expect(dialog(page)).toHaveCount(0);
  await expect(page.getByTestId('cite-existing')).toBeFocused();
  await expect.poll(() => revision(page)).toBe(1);
});

test('the Evidence register row’s menu and the canvas menu open it too', async ({ page }) => {
  await opened(page);
  await row(page, 'Sn4').evaluate((element) => element.scrollIntoView({ block: 'center' }));
  await row(page, 'Sn4').click({ button: 'right' });
  const menu = page.getByRole('menu');
  await menu.getByRole('menuitem', { name: 'Cite existing evidence…' }).click();
  await expect(dialog(page)).toHaveAccessibleName('Cite existing evidence for Sn4');
  // A Resource is cited as an artifact is.
  await page.getByTestId('cite-filter').fill('fta');
  await expect.poll(() => listedIds(page)).toEqual(['RES_tree', 'RES_review']);
  await page.getByTestId('cite-confirm').click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText('Sn4 now cites resource “Fault tree”, shared with Sn6.');
  // On the canvas: the selected Solution's menu, from the keyboard.
  await choose(page, 'Sn7');
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ContextMenu');
  await page.getByRole('menu').getByRole('menuitem', { name: 'Cite existing evidence…' }).click();
  await expect(dialog(page)).toHaveAccessibleName('Cite existing evidence for Sn7');
  await page.getByTestId('cite-filter').fill('audit');
  await page.getByTestId('cite-filter').press('Enter');
  await expect.poll(() => revision(page)).toBe(3);
  await expect(status(page)).toHaveText('Sn7 now cites artifact “Independent audit”, shared with CE1.');
});

test('in Japanese, the dialog and what it says are in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja', '証拠');
  await choose(page, 'Sn2', '証拠');
  await page.getByTestId('cite-existing').click();
  await expect(dialog(page)).toHaveAccessibleName('Sn2 に既存の証拠を引用');
  await expect(page.getByTestId('cite-elements').getByRole('columnheader')).toHaveText(['種類', '名前または場所', '版', '日付', '引用元']);
  await page.getByTestId('cite-filter').fill('Brake test');
  await page.getByTestId('cite-filter').press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText('Sn2 が成果物「Brake test report, issue 3」を引用しました。Sn1 と共有しています。');
  await expect(page.getByTestId('artifact-shared')).toHaveText('Sn1 と共有');
});
