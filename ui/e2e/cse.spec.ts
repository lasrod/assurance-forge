// The Claims and evidence tab (milestone 3, step 3, G2; CS9, CS11; and #1330,
// CA-2 to CA-6 of docs/roadmap/cse-assessment.md): the CSE register, off
// until the user turns it on from View ▸ Panels, remembered for the user and
// never in the file. A row is a claim, with its evidence for and against it
// and the argument the case gives for it; choosing one selects the claim in
// the module that draws it, a piece's button selects its line, and selecting
// the claim or one of its lines on the diagram chooses its row. Its bar
// exports the register as CSV.

import { readFile } from 'node:fs/promises';
import { expect, test, type Page } from '@playwright/test';
import { listLines } from './patterns';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const revision = async (page: Page) => (await hook(page))?.revision;
const selected = async (page: Page) => (await hook(page))?.selected ?? null;
const shownPackage = async (page: Page) => (await hook(page))?.diagram?.package ?? null;
const table = (page: Page, name = 'Claims and evidence') => page.getByRole('grid', { name });
const rows = (page: Page, name?: string) => table(page, name).locator('tbody tr[data-id]');
const row = (page: Page, id: string, name?: string) => table(page, name).locator(`tbody tr[data-id="${id}"]`);
const cells = (page: Page, id: string, name?: string) => row(page, id, name).locator('td, th');
const ids = (page: Page, name?: string) => rows(page, name).evaluateAll((each) => each.map((element) => element.getAttribute('data-id')));
const canvas = (page: Page) => page.locator('canvas.af-canvas');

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

/** Clicks a row's claim cell, the row brought into the middle of the dock first, as the Evidence tests do. */
async function choose(page: Page, id: string, name?: string) {
  await row(page, id, name).evaluate((element) => element.scrollIntoView({ block: 'center' }));
  await cells(page, id, name).first().click();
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
  await expect(page.getByRole('tab')).toHaveText([/^Problems/, 'Glossary', 'Evidence', 'Guidelines', 'Review', 'Patterns']);
  await viewMenu(page).click();
  await expect(choice(page)).toHaveAttribute('aria-checked', 'false');
  // One of the panels, as the others are (CS11 as amended on 4 December 2026).
  await expect(page.getByRole('menu', { name: 'View' }).getByRole('group', { name: 'Panels' }).getByRole('menuitemcheckbox', { name: 'Claims and evidence' })).toBeVisible();
  await expect(page.getByRole('menu', { name: 'View' }).getByRole('group', { name: 'Optional panels' })).toHaveCount(0);
});

test('View turns it on and shows its tab; the choice is kept for the user, and turning it off takes the tab away', async ({ page }) => {
  await turnedOn(page);
  await expect(page.getByRole('tab', { name: 'Claims and evidence' })).toHaveAttribute('aria-selected', 'true');
  await expect.poll(() => ids(page)).toEqual(['G1', 'G2', 'G4']);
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

test('a row is a claim: its evidence, one line per piece, its argument, and the count for and against it (CA-2, CA-3)', async ({ page }) => {
  await turnedOn(page);
  // One module: no Module column.
  await expect(table(page).getByRole('columnheader')).toHaveText(['Claim', 'Evidence', 'Argument', 'For', 'Against']);
  await expect(page.getByTestId('cse-count')).toHaveText('3 claims, 6 pieces of evidence');
  // G2: both pieces of one relationship, then the counter evidence of G2 and of the line to Sn1.
  await expect(cells(page, 'G2').first()).toHaveText('G2 Loss of steering assist is mitigated.');
  await expect.poll(() => listLines(row(page, 'G2').getByTestId('cse-piece'))).toEqual([
    'Sn1 Fault injection results',
    'Sn2 Vehicle test results',
    'CE1 Field report of assist loss against G2',
    'CE2 Rig not representative against the support by Sn1, Sn2',
  ]);
  await expect(row(page, 'G2').getByTestId('cse-counter-mark')).toHaveCount(2);
  await expect(row(page, 'G2').getByTestId('cse-counter-mark').first()).toHaveAttribute('title', 'Counter evidence');
  await expect.poll(() => listLines(row(page, 'G2').getByTestId('cse-justification'))).toEqual(['J1 on G2']);
  await expect.poll(() => listLines(row(page, 'G2').getByTestId('cse-acp'))).toEqual(['ACP1 on Sn1, Sn2']);
  await expect(cells(page, 'G2').nth(3)).toHaveText('2');
  await expect(cells(page, 'G2').nth(4)).toHaveText('2');
  // Through the Strategy: the Goal is the claim, and the Strategy's Justification is its argument.
  await expect.poll(() => listLines(row(page, 'G1').getByTestId('cse-piece'))).toEqual(['Sn4 Hazard log through S1']);
  await expect.poll(() => listLines(row(page, 'G1').getByTestId('cse-justification'))).toEqual(['J2 on S1']);
  // No argument beyond the link itself.
  await expect(cells(page, 'G4').nth(2)).toHaveText('None');
  // Each piece is a button that names it, described by its marks and its text (WCAG 1.3.1, lasrod/datum-ui#322).
  await expect(row(page, 'G2').getByRole('button', { name: 'CE2', exact: true })).toHaveAccessibleDescription('Counter evidence Rig not representative against the support by Sn1, Sn2');
  await expect(row(page, 'G2').getByRole('button', { name: 'Sn1', exact: true })).toHaveAccessibleDescription('Fault injection results');
  await expect(row(page, 'G2').getByRole('button', { name: 'J1', exact: true })).toHaveAccessibleDescription('on G2');
  // A list a screen reader counts: the pieces of G2.
  await expect(row(page, 'G2').getByRole('list').first().getByRole('listitem')).toHaveCount(4);
});

test('a heading sorts the rows, and again the other way', async ({ page }) => {
  await turnedOn(page);
  const heading = table(page).getByRole('columnheader', { name: 'Against' });
  await heading.getByRole('button').click();
  await expect(heading).toHaveAttribute('aria-sort', 'ascending');
  await expect.poll(() => ids(page)).toEqual(['G1', 'G4', 'G2']);
  await heading.getByRole('button').click();
  await expect.poll(() => ids(page)).toEqual(['G2', 'G1', 'G4']);
  // A claim with no argument goes last, whichever the direction.
  const argument = table(page).getByRole('columnheader', { name: 'Argument' });
  await argument.getByRole('button').click();
  await expect.poll(() => ids(page)).toEqual(['G2', 'G1', 'G4']);
  await argument.getByRole('button').click();
  await expect.poll(() => ids(page)).toEqual(['G1', 'G2', 'G4']);
});

test('choosing a row selects its claim; a piece selects its line and the row stays chosen; the diagram chooses the row back (CA-4)', async ({ page }) => {
  await turnedOn(page);
  await choose(page, 'G2');
  await expect.poll(() => selected(page)).toBe('G2');
  await expect(row(page, 'G2')).toHaveAttribute('aria-selected', 'true');
  // The arrows move the choice, and the selection with it; the focus stays in the table.
  await page.keyboard.press('ArrowDown');
  await expect.poll(() => selected(page)).toBe('G4');
  expect(await page.evaluate(() => document.activeElement?.closest('[role="grid"]') !== null)).toBe(true);
  await expect(row(page, 'G4')).toHaveAttribute('aria-selected', 'true');
  // A piece's button selects its line; the row it is in is chosen and stays so.
  await row(page, 'G2').getByRole('button', { name: 'Sn1', exact: true }).click();
  await expect.poll(() => selected(page)).toBe('AE1 G2 Sn1');
  await expect(row(page, 'G2')).toHaveAttribute('aria-selected', 'true');
  // The piece is the row's current item (#1444): its reference says so, and no other does.
  const current = row(page, 'G2').locator('[aria-current="true"]');
  await expect(current).toHaveText(['Sn1']);
  await row(page, 'G2').getByRole('button', { name: 'CE2', exact: true }).click();
  await expect.poll(() => selected(page)).toBe('K2 CE2 AE1');
  await expect(row(page, 'G2')).toHaveAttribute('aria-selected', 'true');
  await expect(current).toHaveText(['CE2']);
  // A Justification: selected, Element Properties shows it, the row stays chosen.
  await row(page, 'G2').getByRole('button', { name: 'J1', exact: true }).click();
  await expect.poll(() => selected(page)).toBe('J1');
  await expect(row(page, 'G2')).toHaveAttribute('aria-selected', 'true');
  await expect(current).toHaveText(['J1']);
  // A line clicked on the diagram chooses the row of the claim it supports.
  await choose(page, 'G1');
  await expect.poll(() => selected(page)).toBe('G1');
  // The claim is selected, not an item: none is current.
  await expect(table(page).locator('[aria-current="true"]')).toHaveCount(0);
  const at = await onLine(page, 'K1', 'CE1', 'G2');
  await page.mouse.click(at.x, at.y);
  await expect.poll(() => selected(page)).toBe('K1 CE1 G2');
  await expect(row(page, 'G2')).toHaveAttribute('aria-selected', 'true');
  await expect(row(page, 'G1')).toHaveAttribute('aria-selected', 'false');
  // A node the row does not name (the Context C1): none is chosen.
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /\bC1( ?[,、]|$)/ }).click();
  await expect.poll(() => selected(page)).toBe('C1');
  await expect(table(page).locator('tbody tr[aria-selected="true"]')).toHaveCount(0);
  // A Solution alone chooses no row (it can support several claims), so no item of a row is current.
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /\bSn1( ?[,、]|$)/ }).click();
  await expect.poll(() => selected(page)).toBe('Sn1');
  await expect(table(page).locator('tbody tr[aria-selected="true"]')).toHaveCount(0);
  await expect(table(page).locator('[aria-current="true"]')).toHaveCount(0);
});

test('a challenge of a challenge counters it: neither for nor against the claim (GSN v3 §1:6.3.14)', async ({ page }) => {
  await turnedOn(page, 'evidence.sacm.xmi', '&lang=en');
  // CE3 challenges K2, CE2's challenge of the support by Sn2.
  const pieces = row(page, 'G2').getByTestId('cse-piece');
  const piece = (name: string) => pieces.filter({ has: page.getByRole('button', { name, exact: true }) });
  await expect.poll(async () => (await listLines(piece('CE2')))[0]).toMatch(/^CE2 RigCalibrationExpired against the support by\sSn2$/);
  await expect.poll(async () => (await listLines(piece('CE3')))[0]).toMatch(/^CE3 CalibrationRenewed against the challenge by\sCE2$/);
  await expect(row(page, 'G2').getByRole('button', { name: 'CE3', exact: true })).toHaveAccessibleDescription(/^Counter evidence countering a challenge /);
  await expect(row(page, 'G2').getByRole('button', { name: 'CE2', exact: true })).toHaveAccessibleDescription(/^Counter evidence RigCalibrationExpired /);
  await expect(row(page, 'G2').getByTestId('cse-counter-mark')).toHaveCount(2);
  // Five pieces for G2, CE2 against it; CE3 in neither count.
  await expect(cells(page, 'G2').nth(3)).toHaveText('5');
  await expect(cells(page, 'G2').nth(4)).toHaveText('1');
});

test('a row chosen here, then another claim selected and the table scrolled away: selecting the first claim again brings its row back into view', async ({ page }) => {
  await turnedOn(page, 'evidence.sacm.xmi', '&lang=en');
  // The dock made short, so the table scrolls in it.
  const scroller = row(page, 'G2').evaluateHandle((element) => {
    let each = element.parentElement!;
    while (getComputedStyle(each).overflowY !== 'auto') each = each.parentElement!;
    return each;
  });
  await page.getByRole('separator', { name: /problems, glossary/i }).focus();
  for (let step = 0; step < 30 && (await (await scroller).evaluate((element) => element.clientHeight)) > 160; step += 1) {
    await page.keyboard.press('ArrowDown');
  }
  await choose(page, 'G2');
  await expect.poll(() => selected(page)).toBe('G2');
  const navigator = page.getByRole('tree', { name: 'Argument Navigator' });
  await navigator.getByRole('treeitem', { name: /\bG3( ?[,、]|$)/ }).click();
  await expect.poll(() => selected(page)).toBe('G3');
  await expect(row(page, 'G3')).toBeInViewport();
  // The table scrolled to its end: G2's row starts out of sight, above.
  const top = () => row(page, 'G2').evaluate((element) => element.getBoundingClientRect().top);
  const shown = async () => (await scroller).evaluate((element) => ({ top: element.getBoundingClientRect().top, scrolled: element.scrollTop }));
  await (await scroller).evaluate((element) => element.scrollTo({ top: element.scrollHeight }));
  const before = await shown();
  expect(await top()).toBeLessThan(before.top);
  await navigator.getByRole('treeitem', { name: /\bG2( ?[,、]|$)/ }).click();
  await expect.poll(() => selected(page)).toBe('G2');
  // Brought back: the table scrolled up to it, though the tab asked for G2 before.
  await expect.poll(async () => (await shown()).scrolled).toBeLessThan(before.scrolled);
  await expect(row(page, 'G2')).toBeInViewport();
});

test('in a case with modules, a row shows its module, and choosing it shows its claim in that module, never the whole case (CA-4)', async ({ page }) => {
  await turnedOn(page, 'modular.sacm.xmi', '&lang=en');
  await expect(table(page).getByRole('columnheader')).toHaveText(['Claim', 'Module', 'Evidence', 'Argument', 'For', 'Against']);
  await expect.poll(() => ids(page)).toEqual(['G1', 'BG1']);
  await expect(cells(page, 'G1').nth(1)).toHaveText('Vehicle');
  // One piece cited through two away solutions: two lines, each marked as away.
  await expect.poll(() => listLines(row(page, 'G1').getByTestId('cse-piece'))).toEqual(['BSn1 BrakeTestReport away, from Braking', 'BSn1 BrakeTestReport away, from BrakingInterface']);
  await expect(cells(page, 'G1').nth(4)).toHaveText('2');
  await choose(page, 'BG1');
  await expect.poll(() => shownPackage(page)).toBe('pkg_braking');
  await expect.poll(() => selected(page)).toBe('BG1');
  // ↑ moves to a claim of another module: that module is shown.
  await page.keyboard.press('ArrowUp');
  await expect.poll(() => shownPackage(page)).toBe('pkg_vehicle');
  await expect.poll(() => selected(page)).toBe('G1');
  // A piece through an away solution: its line, in the claim's module.
  await row(page, 'G1').getByRole('button', { name: 'BSn1' }).nth(1).click();
  await expect.poll(() => selected(page)).toBe('ev_vehicle G1 away_solution_interface');
  expect(await shownPackage(page)).toBe('pkg_vehicle');
});

test('a confidence argument makes no case of modules: no Module column, and choosing a row leaves the diagram where it was (CA-4)', async ({ page }) => {
  // The welcome example: one argument module, and a confidence argument about it (A11).
  await turnedOn(page, 'assurance-forge-example.sacm.xmi', '&lang=en');
  await expect(table(page).getByRole('columnheader')).toHaveText(['Claim', 'Evidence', 'Argument', 'For', 'Against']);
  await page.locator('.af-explorer').getByRole('tree').getByRole('treeitem', { name: /^BrakingArgument/ }).click();
  await expect.poll(() => shownPackage(page)).toBe('pkg_braking');
  await expect.poll(() => ids(page)).toContain('G2');
  await choose(page, 'G2');
  await expect.poll(() => selected(page)).toBe('G2');
  expect(await shownPackage(page)).toBe('pkg_braking');
  expect((await hook(page)).diagram?.architecture).toBe(false);
});

test('Export as CSV… downloads the register as the tab shows it, a line per claim and piece (CA-5)', async ({ page }) => {
  await turnedOn(page);
  const heading = table(page).getByRole('columnheader', { name: 'Against' });
  await heading.getByRole('button').click();
  await heading.getByRole('button').click();
  await expect.poll(() => ids(page)).toEqual(['G2', 'G1', 'G4']);
  const [download] = await Promise.all([page.waitForEvent('download'), page.getByTestId('cse-export').click()]);
  expect(download.suggestedFilename()).toBe('cse.claims-and-evidence.csv');
  const text = await readFile((await download.path())!, 'utf8');
  expect(text.startsWith('\uFEFFClaim identifier,Claim,Claim SACM ID,Module,')).toBe(true);
  const lines = text.slice(1).trimEnd().split('\r\n');
  // The header, then G2's four pieces, G1's and G4's: in the order the table shows.
  expect(lines.slice(1).map((line) => line.split(',')[0])).toEqual(['G2', 'G2', 'G2', 'G2', 'G1', 'G4']);
  expect(lines[4]).toContain('CE2,Rig not representative,CE2,,Challenges,"the support by Sn1, Sn2"');
  await expect(page.getByText('Downloaded cse.claims-and-evidence.csv.')).toBeVisible();
});

test('in Japanese: the menu, the tab, the headings and the words', async ({ page }) => {
  await opened(page, 'cse.sacm.xmi', '&lang=ja');
  await toggle(page, '表示', '主張と証拠');
  await expect(page.getByRole('tab', { name: '主張と証拠' })).toHaveAttribute('aria-selected', 'true');
  const name = '主張と証拠';
  await expect(table(page, name).getByRole('columnheader')).toHaveText(['主張', '証拠', '論証', '支持', '異議']);
  await expect(page.getByTestId('cse-count')).toHaveText('主張 3 件、証拠 6 件');
  await expect.poll(() => listLines(row(page, 'G1', name).getByTestId('cse-piece'))).toEqual(['Sn4 Hazard log S1 を通じて']);
  await expect.poll(async () => (await listLines(row(page, 'G2', name).getByTestId('cse-piece')))[3]).toBe('CE2 Rig not representative Sn1、Sn2 による支持への異議');
  await expect(cells(page, 'G4', name).nth(2)).toHaveText('なし');
  await expect(page.getByTestId('cse-export')).toHaveText('CSV として書き出し…');
});

test('a case with no evidence says so, and has nothing to export', async ({ page }) => {
  await turnedOn(page, 'terms.sacm.xmi');
  await expect(rows(page)).toHaveCount(0);
  await expect(table(page)).toContainText('No claim has evidence.');
  await expect(page.getByTestId('cse-count')).toHaveText('0 claims, 0 pieces of evidence');
  await expect(page.getByTestId('cse-export')).toHaveAttribute('aria-disabled', 'true');
});

test('a long ACP label wraps beside its note, which keeps its width (#1447)', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await turnedOn(page, 'assurance-forge-example.sacm.xmi', '&lang=en');
  const acp = row(page, 'G2').getByTestId('cse-acp');
  await expect.poll(() => listLines(acp)).toEqual(['ACP2[FmeaConfidence] on Sn1']);
  // The note is one line at least 10ch wide, not a letter a line; the label wraps before its bracket instead.
  const box = await acp.evaluate((item) => {
    const text = item.querySelector('.datum-table-list-text')!;
    const style = getComputedStyle(text);
    return { width: text.getBoundingClientRect().width, height: text.getBoundingClientRect().height, line: parseFloat(style.lineHeight), ch: parseFloat(style.fontSize) * 0.5 };
  });
  expect(box.width).toBeGreaterThanOrEqual(box.ch * 10);
  expect(box.height).toBeLessThanOrEqual(box.line * 1.5);
});
