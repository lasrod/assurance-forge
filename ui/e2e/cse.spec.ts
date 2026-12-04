// The Claims and evidence tab (milestone 3, step 3, G2; CS1 to CS7, CS9,
// CS11): the CSE register, off until the user turns it on from View ▸ Panels,
// remembered for the user and never in the file. Each pairing of a
// piece of evidence with a claim it supports or challenges is a row; choosing
// one selects the line it is drawn as, and selecting a line chooses its row.

import { expect, test, type Page } from '@playwright/test';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const revision = async (page: Page) => (await hook(page))?.revision;
const selected = async (page: Page) => (await hook(page))?.selected ?? null;
const table = (page: Page, name = 'Claims and evidence') => page.getByRole('grid', { name });
const rows = (page: Page, name?: string) => table(page, name).locator('tbody tr[data-id]');
const row = (page: Page, id: string, name?: string) => table(page, name).locator(`tbody tr[data-id="${id}"]`);
const cells = (page: Page, id: string, name?: string) => row(page, id, name).locator('td, th');
const ids = (page: Page) => rows(page).evaluateAll((each) => each.map((element) => element.getAttribute('data-id')));
const canvas = (page: Page) => page.getByRole('img', { name: 'GSN diagram' });

// A row's id is its line (relationship, from, to), then its claim.
const SN1 = 'AE1 G2 Sn1 G2';
const SN2 = 'AE1 G2 Sn2 G2';
const SN3 = 'AE2 G4 Sn3 G4';
const SN4 = 'I1 S1 Sn4 G1';
const CE1 = 'K1 CE1 G2 G2';
const CE2 = 'K2 CE2 AE1 AE1';

async function opened(page: Page, sample = 'cse.sacm.xmi', query = '') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}${query}`);
  await expect.poll(() => revision(page)).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

const viewMenu = (page: Page, name = 'View') => page.getByRole('menuitem', { name, exact: true });
const choice = (page: Page, name = 'Claims and evidence') => page.getByRole('menuitemcheckbox', { name, exact: true });

/** View ▸ Claims and evidence, from the menu as the user does it. */
async function toggle(page: Page, menu = 'View', name = 'Claims and evidence') {
  await viewMenu(page, menu).click();
  await choice(page, name).click();
  await page.keyboard.press('Escape');
}

/** Turned on: its tab shows, with the register read. */
async function turnedOn(page: Page, sample?: string, query?: string) {
  await opened(page, sample, query);
  await toggle(page);
  await expect(page.getByTestId('cse-panel')).toBeVisible();
}

/** Clicks a row brought into the middle of the dock first, as the Evidence tests do. */
async function choose(page: Page, id: string) {
  await row(page, id).evaluate((element) => element.scrollIntoView({ block: 'center' }));
  await row(page, id).click();
}

/** A point in the middle of a line's first segment, in page coordinates. */
async function onLine(page: Page, relationship: string, from: string, to: string) {
  const state = await hook(page);
  const box = (await canvas(page).boundingBox())!;
  const edge = state.diagram!.diagram.edges.find((each) => each.relationship === relationship && each.from === from && each.to === to)!;
  const [a, b] = edge.points;
  const view = state.viewport!;
  return { x: box.x + ((a.x + b.x) / 2) * view.scale + view.offsetX, y: box.y + ((a.y + b.y) / 2) * view.scale + view.offsetY };
}

test('it is off at first: no tab, no rail button, and View offers it unchecked', async ({ page }) => {
  await opened(page);
  await expect(page.getByRole('tab', { name: 'Claims and evidence' })).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Claims and evidence', exact: true })).toHaveCount(0);
  await expect(page.getByTestId('cse-panel')).toHaveCount(0);
  // A choice not made is not written.
  expect(await page.evaluate(() => localStorage.getItem('assurance-forge.panels.v1'))).toBeNull();
  // The other tabs are as they were.
  await page.getByRole('button', { name: 'Evidence', exact: true }).click();
  await expect(page.getByRole('tab')).toHaveText([/^Problems/, 'Glossary', 'Evidence', 'Guidelines', 'Review']);
  await viewMenu(page).click();
  await expect(choice(page)).toHaveAttribute('aria-checked', 'false');
  // One of the panels, as the others are (CS11 as amended on 4 December 2026).
  await expect(page.getByRole('menu', { name: 'View' }).getByRole('group', { name: 'Panels' }).getByRole('menuitemcheckbox', { name: 'Claims and evidence' })).toBeVisible();
  await expect(page.getByRole('menu', { name: 'View' }).getByRole('group', { name: 'Optional panels' })).toHaveCount(0);
});

test('View turns it on and shows its tab; the choice is kept for the user, and turning it off takes the tab away', async ({ page }) => {
  await turnedOn(page);
  await expect(page.getByRole('tab', { name: 'Claims and evidence' })).toHaveAttribute('aria-selected', 'true');
  await expect.poll(() => ids(page)).toEqual([SN1, SN2, SN3, SN4, CE1, CE2]);
  // Kept as the layout is, in the user's own settings.
  expect(await page.evaluate(() => localStorage.getItem('assurance-forge.panels.v1'))).toBe('{"cse":true}');
  await page.reload();
  await expect.poll(() => revision(page)).toBe(1);
  await expect(page.getByRole('tab', { name: 'Claims and evidence' })).toHaveCount(1);
  await viewMenu(page).click();
  await expect(choice(page)).toHaveAttribute('aria-checked', 'true');
  await choice(page).click();
  await page.keyboard.press('Escape');
  await expect(page.getByRole('tab', { name: 'Claims and evidence' })).toHaveCount(0);
  await expect(page.getByTestId('cse-panel')).toHaveCount(0);
  await page.reload();
  await expect.poll(() => revision(page)).toBe(1);
  await expect(page.getByRole('tab', { name: 'Claims and evidence' })).toHaveCount(0);
});

test('turned on before every panel could be turned off, it is on still', async ({ page }) => {
  await opened(page);
  await expect(page.getByRole('tab', { name: 'Claims and evidence' })).toHaveCount(0);
  // As the View menu's Optional panels kept it until 4 December 2026.
  await page.evaluate(() => localStorage.setItem('assurance-forge.optional.v1', '{"cse":true}'));
  await page.reload();
  await expect.poll(() => revision(page)).toBe(1);
  await expect(page.getByRole('button', { name: 'Claims and evidence', exact: true })).toHaveCount(1);
  await viewMenu(page).click();
  await expect(choice(page)).toHaveAttribute('aria-checked', 'true');
  // A change is kept the new way, and the earlier choice goes.
  await choice(page, 'Glossary').click();
  await page.keyboard.press('Escape');
  expect(await page.evaluate(() => localStorage.getItem('assurance-forge.panels.v1'))).toBe('{"cse":true,"glossary":false}');
  expect(await page.evaluate(() => localStorage.getItem('assurance-forge.optional.v1'))).toBeNull();
});

test('turning it on writes nothing to the file', async ({ page }) => {
  await turnedOn(page);
  // No edit was made: the case is as it was opened.
  expect(await revision(page)).toBe(1);
  await expect(page).not.toHaveTitle(/^●/);
});

test('each pairing is a row: its claim, its evidence, for or against, its ACPs and the pairings it shares its relationship with', async ({ page }) => {
  await turnedOn(page);
  await expect(table(page).getByRole('columnheader')).toHaveText(['Claim', 'Evidence', 'For or against', 'ACPs', 'Shares its relationship with']);
  // One relationship, two pieces of evidence, and its ACP (CS4).
  await expect(cells(page, SN1)).toHaveText(['G2 Loss of steering assist is mitigated.', 'Sn1 Fault injection results', 'Supports', 'ACP1', 'Sn2']);
  await expect(cells(page, SN2).nth(4)).toHaveText('Sn1');
  await expect(cells(page, SN3)).toHaveText(['G4 The torque sensor is diagnosed.', 'Sn3 Torque sensor FMEDA', 'Supports', 'None', 'None']);
  // Through the Strategy: the Goal is the claim (CS3).
  await expect(cells(page, SN4).nth(0)).toHaveText('G1 The steering function is acceptably safe.');
  await expect(cells(page, SN4).nth(2)).toHaveText('Supports through S1');
  // Counter evidence of a node and of a line, marked (CS2).
  await expect(cells(page, CE1).nth(2)).toHaveText('Challenges');
  await expect(row(page, CE1).getByRole('img', { name: 'Counter evidence' })).toBeVisible();
  await expect(row(page, SN1).getByRole('img', { name: 'Counter evidence' })).toHaveCount(0);
  await expect(cells(page, CE2).nth(0)).toHaveText('the line from G2 to Sn1');
  // Linked to nothing (Sn9): no pairing.
  expect((await ids(page)).some((id) => id?.includes('Sn9'))).toBe(false);
});

test('a heading sorts the rows, and again the other way', async ({ page }) => {
  await turnedOn(page);
  const heading = table(page).getByRole('columnheader', { name: 'Evidence' });
  await heading.getByRole('button').click();
  await expect(heading).toHaveAttribute('aria-sort', 'ascending');
  await expect.poll(() => ids(page)).toEqual([CE1, CE2, SN1, SN2, SN3, SN4]);
  await heading.getByRole('button').click();
  await expect.poll(() => ids(page)).toEqual([SN4, SN3, SN2, SN1, CE2, CE1]);
  // A row with no ACP goes last, whichever the direction.
  const acps = table(page).getByRole('columnheader', { name: 'ACPs' });
  await acps.getByRole('button').click();
  await expect.poll(async () => (await ids(page)).slice(0, 2)).toEqual([SN1, SN2]);
  await acps.getByRole('button').click();
  await expect.poll(async () => (await ids(page)).slice(0, 2)).toEqual([SN1, SN2]);
});

test('choosing a row selects its line, and selecting a line chooses its row', async ({ page }) => {
  await turnedOn(page);
  await choose(page, SN1);
  await expect.poll(() => selected(page)).toBe('AE1 G2 Sn1');
  await expect(row(page, SN1)).toHaveAttribute('aria-selected', 'true');
  // Element Properties shows the line and its relationship.
  await expect(page.getByRole('region', { name: 'Element Properties' })).toContainText('AE1');
  // The arrows move the choice, and the selection with it.
  await page.keyboard.press('ArrowDown');
  await expect.poll(() => selected(page)).toBe('AE1 G2 Sn2');
  // The line from the Strategy, for a Solution under it (CS7).
  await choose(page, SN4);
  await expect.poll(() => selected(page)).toBe('I1 S1 Sn4');
  // A line clicked on the diagram chooses its row.
  const at = await onLine(page, 'K1', 'CE1', 'G2');
  await page.mouse.click(at.x, at.y);
  await expect.poll(() => selected(page)).toBe('K1 CE1 G2');
  await expect(row(page, CE1)).toHaveAttribute('aria-selected', 'true');
  await expect(row(page, SN4)).toHaveAttribute('aria-selected', 'false');
  // A node is no row: none is chosen.
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /\bSn1$/ }).click();
  await expect.poll(() => selected(page)).toBe('Sn1');
  await expect(table(page).locator('tbody tr[aria-selected="true"]')).toHaveCount(0);
});

test('a row of a package not shown opens the whole case', async ({ page }) => {
  await turnedOn(page, 'oasc-ja.sacm.xmi');
  await page.getByRole('tree', { name: 'Case Explorer' }).getByRole('treeitem', { name: /Vehicle Safety/ }).click();
  await expect.poll(async () => (await hook(page)).diagram?.package ?? null).toBe('ARG_VehicleSafety');
  // A row whose line this package does not draw.
  const drawn = new Set((await hook(page)).diagram!.diagram.edges.map((edge) => `${edge.relationship} ${edge.from} ${edge.to}`));
  const other = (await ids(page)).find((id) => id !== null && !drawn.has(id.split(' ').slice(0, 3).join(' ')));
  expect(other).toBeDefined();
  await choose(page, other!);
  await expect.poll(async () => (await hook(page)).diagram?.package ?? null).toBeNull();
  await expect.poll(() => selected(page)).toBe(other!.split(' ').slice(0, 3).join(' '));
  await expect(row(page, other!)).toHaveAttribute('aria-selected', 'true');
});

test('in Japanese: the menu, the tab, the headings and the words', async ({ page }) => {
  await opened(page, 'cse.sacm.xmi', '&lang=ja');
  await toggle(page, '表示', '主張と証拠');
  await expect(page.getByRole('tab', { name: '主張と証拠' })).toHaveAttribute('aria-selected', 'true');
  const name = '主張と証拠';
  await expect(table(page, name).getByRole('columnheader')).toHaveText(['主張', '証拠', '支持・異議', 'ACP', '関係を共有する組']);
  await expect(cells(page, SN4, name).nth(2)).toHaveText('S1 を通じて支持');
  await expect(cells(page, CE1, name).nth(2)).toHaveText('異議');
  await expect(cells(page, SN3, name).nth(3)).toHaveText('なし');
  await expect(cells(page, CE2, name).nth(0)).toHaveText('G2 から Sn1 への線');
});

test('a case with no evidence says so', async ({ page }) => {
  await turnedOn(page, 'terms.sacm.xmi');
  await expect(rows(page)).toHaveCount(0);
  await expect(table(page)).toContainText('No evidence in the case supports or challenges a claim.');
});
