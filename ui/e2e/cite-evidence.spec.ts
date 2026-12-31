// Cite existing evidence… (#1380, W101): a Solution cites an Artifact or a
// Resource the file holds already, chosen from a filtered table, from the
// end of its Evidence section, from its menu on the canvas and from its row's
// menu in the Evidence register. A citation is one undo step and the status
// names who else cites it; what the Solution cites already is listed,
// unavailable, saying so. "Shared with" names each other citer as a link
// that selects it. Stop citing ends one citation, the element kept (W104).

import { readFileSync } from 'node:fs';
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
  // No version or date says so, as no citer does.
  await expect(report.locator('td, th')).toHaveText(['Brake test report, issue 3', 'Artifact', 'none', 'none', 'Sn1']);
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
  // The citer is a link that selects it; the diagram, where it is shown selected, takes the focus.
  await page.getByTestId('artifact-shared').getByRole('button', { name: 'Sn1' }).click();
  await expect.poll(() => selected(page)).toBe('Sn1');
  await expect(page.getByTestId('artifact-shared')).toHaveText('Shared with Sn2');
  await expect(page.locator('.af-canvas-host')).toBeFocused();
  await expect(page.locator('.af-canvas-host')).toHaveAttribute('role', 'tree');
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
  // The first row it may cite is chosen, not one it cites already; those are last, saying so.
  await expect(page.getByTestId('cite-elements').locator('tbody tr[aria-selected="true"]')).toHaveAttribute('data-id', 'ART_audit');
  await expect(listed(page).last().locator('td, th').nth(4)).toContainText('this Solution');
  await expect.poll(async () => (await listedIds(page)).slice(-2).sort()).toEqual(['ART_report', 'RES_report']);
  // Narrowed to the one it cites; into the table, one stop, where it is chosen.
  await page.getByTestId('cite-filter').fill('brake test');
  await page.keyboard.press('Tab');
  await expect(page.getByTestId('cite-elements').locator('tbody tr[aria-selected="true"]')).toHaveAttribute('data-id', 'ART_report');
  await expect(page.getByTestId('cite-confirm')).toHaveAttribute('aria-disabled', 'true');
  // Enter says why, as a status, not an error.
  await page.keyboard.press('Enter');
  await expect(page.getByTestId('cite-unavailable')).toHaveText('Already cited by Sn1');
  await expect(page.getByTestId('cite-unavailable')).toHaveAttribute('role', 'status');
  await expect(page.getByTestId('cite-refusal')).toHaveCount(0);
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
  await expect(page.getByTestId('cite-elements').getByRole('columnheader')).toHaveText(['名前または場所', '種類', '版', '日付', '引用元']);
  await page.getByTestId('cite-filter').fill('Brake test');
  await page.getByTestId('cite-filter').press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText('Sn2 が成果物「Brake test report, issue 3」を引用しました。Sn1 と共有しています。');
  await expect(page.getByTestId('artifact-shared')).toHaveText('Sn1 と共有');
});

test('asked just after a field is typed in, it opens once the field’s edit is made', async ({ page }) => {
  await opened(page);
  await choose(page, 'Sn1');
  // Across the section's grid, not in its label column.
  const box = async (selector: string) => (await page.locator(selector).boundingBox())!;
  const label = await box('[data-testid="element-evidence"] > :first-child');
  const value = await box('[data-testid="element-cites"]');
  const wrapper = await box('.af-cite-existing');
  expect(Math.abs(wrapper.x - label.x)).toBeLessThan(1);
  expect(wrapper.x + wrapper.width).toBeGreaterThan(value.x + 1);
  // The version's edit is sent as the field is left, by the click.
  await page.getByTestId('element-version').fill('7');
  await page.getByTestId('cite-existing').click();
  await expect(dialog(page)).toHaveAccessibleName('Cite existing evidence for Sn1');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(page.getByTestId('cite-elements').locator('tbody tr[data-id="ART_report"] td').nth(1)).toHaveText('7');
});

test('"and N more" opens every citer, and choosing one selects it in the diagram', async ({ page }) => {
  await opened(page);
  // Eight Solutions cite the report, Sn1 first.
  for (const id of ['Sn2', 'Sn3', 'Sn4', 'Sn5', 'Sn6', 'Sn7', 'Sn8']) {
    await choose(page, id);
    await page.getByTestId('cite-existing').click();
    await page.getByTestId('cite-filter').fill('brake test');
    await page.getByTestId('cite-filter').press('Enter');
    await expect(dialog(page)).toHaveCount(0);
  }
  await choose(page, 'Sn8');
  const shared = page.getByTestId('artifact-shared');
  await expect(shared.getByTestId('shared-citer')).toHaveCount(5);
  await shared.getByTestId('shared-more').click();
  const all = page.getByTestId('shared-all');
  await expect(all.getByRole('button')).toHaveText(['Sn1', 'Sn2', 'Sn3', 'Sn4', 'Sn5', 'Sn6', 'Sn7']);
  await all.getByRole('button', { name: 'Sn6' }).click();
  await expect.poll(() => selected(page)).toBe('Sn6');
  await expect(page.locator('.af-canvas-host')).toBeFocused();
});

test('another file opened while the dialog is open takes the dialog with it', async ({ page }) => {
  await opened(page);
  await choose(page, 'Sn2');
  await page.getByTestId('cite-existing').click();
  await expect(dialog(page)).toBeVisible();
  // Its elements have the first's ids: a citation meant for the first must not reach it.
  const other = readFileSync('../testdata/sacm/evidence.sacm.xmi', 'utf8').replaceAll('content="EvidenceCase"', 'content="SecondCase"');
  await page.getByTestId('open-file').setInputFiles({ name: 'second.sacm', mimeType: 'application/xml', buffer: Buffer.from(other) });
  await expect(page.getByText('SecondCase').first()).toBeVisible();
  await expect(dialog(page)).toHaveCount(0);
});

test('a location typed on a Solution that cited nothing, then a Resource cited: each field keeps its own text', async ({ page }) => {
  await opened(page);
  await choose(page, 'Sn9');
  const fields = page.getByTestId('element-location');
  await expect(fields).toHaveCount(1);
  await fields.first().fill('reports/new.pdf');
  await fields.first().press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  // Cited with the Solution still selected.
  await page.getByTestId('cite-existing').click();
  await page.getByTestId('cite-filter').fill('Field data');
  await page.getByTestId('cite-filter').press('Enter');
  await expect.poll(() => revision(page)).toBe(3);
  await expect(fields).toHaveCount(2);
  const values = () => fields.evaluateAll((each) => each.map((field) => (field as HTMLInputElement).value));
  await expect.poll(values).toEqual(expect.arrayContaining(['reports/new.pdf', 'field/2026/braking-events.csv']));
  const cited = (await values()).indexOf('field/2026/braking-events.csv');
  const own = 1 - cited;
  await fields.nth(cited).fill('field/2026/changed.csv');
  await fields.nth(cited).press('Enter');
  await expect.poll(() => revision(page)).toBe(4);
  await expect(fields.nth(own)).toHaveValue('reports/new.pdf');
  await expect(fields.nth(cited)).toHaveValue('field/2026/changed.csv');
  // A draft in one stays in it.
  await fields.nth(own).fill('reports/newer.pdf');
  await fields.nth(cited).focus();
  await expect.poll(() => revision(page)).toBe(5);
  await expect(fields.nth(own)).toHaveValue('reports/newer.pdf');
  await expect(fields.nth(cited)).toHaveValue('field/2026/changed.csv');
});

// Stop citing (#1380, W104): the command at the end of each cited element's
// first field's label row (DATUM's FieldCommand, lasrod/datum-ui#309) ends this
// Solution's citation of it alone, never the element, as one undo step. The focus goes to the next cited element's first field, else
// the one before it, else to Cite existing evidence…; then the status names
// who cites it still, said after the focus has moved.

const stopCommand = (page: Page, field: string) => page.getByTestId(`stop-citing-${field}`);

test('a Solution stops citing a resource another cites: the other keeps it, and Undo takes it back', async ({ page }) => {
  await opened(page);
  await choose(page, 'Sn4');
  const command = stopCommand(page, 'Location');
  await expect(command).toHaveCount(1);
  // Named by what it does, described by the field it is on.
  await expect(command).toHaveAccessibleName('Stop citing');
  await expect(command).toHaveAccessibleDescription(/^Location/);
  // One Tab stop, just before the field it is on.
  await page.getByTestId('element-location').focus();
  await page.keyboard.press('Shift+Tab');
  await expect(command).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(page.getByTestId('element-location')).toBeFocused();
  // Enter on it stops the citation.
  await page.keyboard.press('Shift+Tab');
  await page.keyboard.press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  // Nothing is left cited: Cite existing evidence… takes the focus, then the status is said.
  await expect(page.getByTestId('cite-existing')).toBeFocused();
  await expect(status(page)).toHaveText('Sn4 no longer cites resource “Field data”, still cited by Sn5.');
  await expect(command).toHaveCount(0);
  await expect(page.getByTestId('element-location')).toHaveValue('');
  // Sn5 still cites it, shared with no one now.
  await choose(page, 'Sn5');
  await expect(page.getByTestId('element-location')).toHaveValue('field/2026/braking-events.csv');
  await expect(page.getByTestId('location-shared')).toHaveCount(0);
  // One undo step.
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => revision(page)).toBe(3);
  await expect(page.getByTestId('location-shared')).toHaveText('Shared with Sn4');
});

test('stopping the first of two citations moves the focus to the next one’s field, the last to the one before', async ({ page }) => {
  await opened(page);
  await choose(page, 'Sn1');
  await expect(stopCommand(page, 'Location')).toHaveCount(1);
  // A name in a case of two languages has a menu, which holds the command (#1454).
  const nameMenu = page.locator('.af-text-property', { has: page.getByTestId('element-artifact-name') }).locator('.datum-field-label-action');
  await expect(stopCommand(page, 'Artifact name')).toHaveCount(0);
  await stopCommand(page, 'Location').click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(page.getByTestId('element-artifact-name')).toBeFocused();
  await expect(status(page)).toHaveText('Sn1 no longer cites resource “Report file”; no Solution in this file cites it now.');
  await expect(page.getByTestId('element-cites')).toHaveText('Artifact “Brake test report, issue 3”');
  // Kept in the file: listed to cite again, cited by nothing.
  await page.getByTestId('cite-existing').click();
  const kept = page.getByTestId('cite-elements').locator('tbody tr[data-id="RES_report"]');
  await expect(kept.locator('td, th').nth(4)).toHaveText('nothing');
  // Cited again, drawn first: stopping the Artifact, last, moves the focus back to the location.
  await page.getByTestId('cite-filter').fill('Report file');
  await page.getByTestId('cite-filter').press('Enter');
  await expect.poll(() => revision(page)).toBe(3);
  await nameMenu.click();
  await expect(page.getByRole('menu').getByRole('menuitem')).toHaveText(['Mark as Japanese', 'Stop citing']);
  await page.getByRole('menuitem', { name: 'Stop citing', exact: true }).click();
  await expect.poll(() => revision(page)).toBe(4);
  await expect(page.getByTestId('element-location')).toBeFocused();
  await expect(status(page)).toHaveText('Sn1 no longer cites artifact “Brake test report, issue 3”; no Solution in this file cites it now.');
});

test('in Japanese, the command and what it says are in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja', '証拠');
  await choose(page, 'Sn4', '証拠');
  const command = page.getByRole('button', { name: '引用をやめる', exact: true });
  await expect(command).toHaveCount(1);
  await command.click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText('Sn4 はリソース「Field data」の引用をやめました。Sn5 は引き続き引用しています。');
});

test('the names kept in place as the table scrolls sideways stand on the dialog table’s own ground (#1998)', async ({ page }) => {
  await opened(page);
  await choose(page, 'Sn2');
  await page.getByTestId('cite-existing').click();
  await expect(listed(page).first()).toBeVisible();
  // Narrow enough for its columns not to fit: the names' column is kept.
  await page.setViewportSize({ width: 600, height: 800 });
  const grid = page.getByTestId('cite-elements').getByRole('grid');
  await expect(grid).toHaveAttribute('data-pinned', /.*/);
  const grounds = await grid.evaluate((element) => {
    let around: Element = element;
    while (getComputedStyle(around).backgroundColor === 'rgba(0, 0, 0, 0)') around = around.parentElement!;
    const ground = (each: Element) => getComputedStyle(each).backgroundColor;
    return { table: ground(around), kept: [...element.querySelectorAll('tr:not([aria-selected="true"]) > [data-pin]')].map(ground) };
  });
  expect(grounds.kept.length).toBeGreaterThan(1);
  expect(new Set(grounds.kept)).toEqual(new Set([grounds.table]));
  // The radio mark stays with the name it chooses (#1999).
  await page.getByTestId('cite-elements').evaluate((element) => (element.scrollLeft = element.scrollWidth));
  await expect.poll(() => page.getByTestId('cite-elements').evaluate((element) => element.scrollLeft)).toBeGreaterThan(0);
  await expect(listed(page).first().locator('.af-away-radio')).toBeInViewport({ ratio: 1 });
  // Its heading starts where the names do.
  const start = (selector: string) =>
    grid.locator(selector).first().evaluate((element) => {
      const text = document.createRange();
      text.selectNodeContents(element);
      return text.getBoundingClientRect().left;
    });
  expect(Math.abs((await start('thead [data-pin]')) - (await start('tbody [data-pin] .datum-table-cell-text')))).toBeLessThan(1);
});
