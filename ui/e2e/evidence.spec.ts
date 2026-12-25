// The Evidence tab (milestone 3, step 2, G2; EV1 to EV6, EV11): each node
// drawn as a Solution is a row, counter evidence marked, with what it cites,
// where it is and what it supports or challenges. The table sorts by a
// heading; choosing a row selects its Solution as choosing a problem does
// (M4), and selecting a Solution chooses its row.

import { expect, test, type Page } from '@playwright/test';
import { showLanguage } from './language-switch';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const revision = async (page: Page) => (await hook(page))?.revision;
const selected = async (page: Page) => (await hook(page))?.selected ?? null;
const table = (page: Page, name = 'Evidence') => page.getByRole('grid', { name });
const rows = (page: Page) => table(page).locator('tbody tr[data-id]');
const row = (page: Page, id: string) => table(page).locator(`tbody tr[data-id="${id}"]`);
const cells = (page: Page, id: string) => row(page, id).locator('td, th');
const ids = (page: Page) => rows(page).evaluateAll((each) => each.map((element) => element.getAttribute('data-id')));

/**
 * Clicks a row brought into the middle of the dock first. The dock is short,
 * and a row a few pixels of which show at its edge is clicked on its border
 * with the next one: in Firefox the press and the release then land on two
 * rows, and no click is made.
 */
async function choose(page: Page, id: string) {
  await row(page, id).evaluate((element) => element.scrollIntoView({ block: 'center' }));
  await row(page, id).click();
}

async function opened(page: Page, sample = 'evidence.sacm.xmi', query = '', tab = 'Evidence') {
  await page.goto(`/?sample=${sample}${query}`);
  await expect.poll(() => revision(page)).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  // The dock starts closed: its rail opens the tab.
  await page.getByRole('button', { name: tab, exact: true }).click();
  await expect(page.getByTestId('evidence-panel')).toBeVisible();
}

test('each Solution is a row, counter evidence marked, with what it cites, where it is and what it argues', async ({ page }) => {
  await opened(page);
  // In document order (EV11); a reference linked to nothing (X1) and the
  // Contexts (C1, C2) are not evidence (EV3).
  await expect.poll(() => ids(page)).toEqual(['Sn1', 'Sn2', 'Sn3', 'Sn4', 'Sn5', 'Sn6', 'Sn7', 'Sn8', 'CE1', 'CE2', 'CE3', 'Sn9']);
  // Identifier, evidence, cites, location, supports or challenges (EV4).
  await expect(cells(page, 'Sn1')).toHaveText([
    'Sn1',
    'BrakeTestReport',
    'Artifact “Brake test report, issue 3”; Resource “Report file”',
    // A web address, a link that says where it opens (#1038).
    'https://example.org/reports/brake-0412.pdf (opens in a new tab)',
    'G2',
  ]);
  // Two Goals supported; cites nothing, so has no location.
  await expect(cells(page, 'Sn3').nth(4)).toHaveText('G2, G3');
  await expect(cells(page, 'Sn7').nth(2)).toHaveText('Cites nothing');
  await expect(cells(page, 'Sn7').nth(3)).toHaveText('None');
  // Recorded as a Solution and linked to nothing (R1).
  await expect(cells(page, 'Sn9').nth(4)).toHaveText('Linked to nothing');
  // Counter evidence: marked, and what it challenges, a node or a line,
  // or a challenge of a line in turn (EV2).
  await expect(row(page, 'CE1').getByRole('img', { name: 'Counter evidence' })).toBeVisible();
  await expect(row(page, 'Sn1').getByRole('img', { name: 'Counter evidence' })).toHaveCount(0);
  await expect(cells(page, 'CE1').nth(4)).toHaveText('Challenges G1');
  await expect(cells(page, 'CE2').nth(4)).toHaveText('Challenges the line from G2 to Sn2');
  await expect(cells(page, 'CE3').nth(4)).toHaveText('Challenges the line from CE2 to the line from G2 to Sn2');
  // A name that is a term reads as the term; a location in the interface language.
  await expect(cells(page, 'CE2').nth(2)).toHaveText('Artifact “rigs/hil-04”');
  await expect(cells(page, 'Sn3').nth(3)).toHaveText('manuals/en/esc-controller.pdf');
});

test('a heading sorts the rows, and again the other way', async ({ page }) => {
  await opened(page);
  const heading = table(page).getByRole('columnheader', { name: 'Identifier' });
  await heading.getByRole('button').click();
  await expect(heading).toHaveAttribute('aria-sort', 'ascending');
  // Numbers in identifiers by their value.
  await expect.poll(() => ids(page)).toEqual(['CE1', 'CE2', 'CE3', 'Sn1', 'Sn2', 'Sn3', 'Sn4', 'Sn5', 'Sn6', 'Sn7', 'Sn8', 'Sn9']);
  await heading.getByRole('button').click();
  await expect(heading).toHaveAttribute('aria-sort', 'descending');
  await expect.poll(async () => (await ids(page))[0]).toBe('Sn9');
  // A row with no location goes last, whichever the direction.
  const location = table(page).getByRole('columnheader', { name: 'Location' });
  await location.getByRole('button').click();
  await expect.poll(async () => (await ids(page)).slice(-5)).toEqual(['Sn7', 'CE1', 'CE2', 'CE3', 'Sn9']);
  await location.getByRole('button').click();
  await expect.poll(async () => (await ids(page)).slice(-5)).toEqual(['Sn7', 'CE1', 'CE2', 'CE3', 'Sn9']);
  // The sort stays while another tab is shown.
  await page.getByRole('tab', { name: 'Glossary' }).click();
  await page.getByRole('tab', { name: 'Evidence' }).click();
  await expect(location).toHaveAttribute('aria-sort', 'descending');
});

test('choosing a row selects its Solution, and selecting a Solution chooses its row', async ({ page }) => {
  await opened(page);
  await choose(page, 'Sn4');
  await expect.poll(() => selected(page)).toBe('Sn4');
  await expect(row(page, 'Sn4')).toHaveAttribute('aria-selected', 'true');
  // The arrows move the choice, and the selection with it.
  await page.keyboard.press('ArrowDown');
  await expect.poll(() => selected(page)).toBe('Sn5');
  await expect(row(page, 'Sn5')).toBeFocused();
  // From the Argument Navigator: the row follows.
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /FaultTree/ }).click();
  await expect.poll(() => selected(page)).toBe('Sn6');
  await expect(row(page, 'Sn6')).toHaveAttribute('aria-selected', 'true');
  await expect(row(page, 'Sn5')).toHaveAttribute('aria-selected', 'false');
  // A Goal is no row: none is chosen.
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /BrakingSafe/ }).click();
  await expect.poll(() => selected(page)).toBe('G1');
  await expect(table(page).locator('tbody tr[aria-selected="true"]')).toHaveCount(0);
});

test('a row follows the revision: a name changed is shown, and taken back', async ({ page }) => {
  await opened(page);
  await choose(page, 'Sn7');
  const name = page.getByTestId('element-name');
  await name.fill('ExpertReview');
  await name.press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(cells(page, 'Sn7').nth(1)).toHaveText('ExpertReview');
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => revision(page)).toBe(3);
  await expect(cells(page, 'Sn7').nth(1)).toHaveText('EngineeringJudgement');
});

test('a row of a package not shown opens the whole case, as a problem does', async ({ page }) => {
  await opened(page, 'oasc-ja.sacm.xmi');
  await page.getByRole('tree', { name: 'Case Explorer' }).getByRole('treeitem', { name: /Vehicle Safety/ }).click();
  await expect.poll(async () => (await hook(page)).diagram?.package ?? null).toBe('ARG_VehicleSafety');
  // A row whose Solution this package does not draw.
  const drawn = new Set((await hook(page)).diagram!.diagram.nodes.map((node) => node.id));
  const other = (await ids(page)).find((id) => id !== null && !drawn.has(id));
  expect(other).toBeDefined();
  await choose(page, other!);
  await expect.poll(async () => (await hook(page)).diagram?.package ?? null).toBeNull();
  await expect.poll(() => selected(page)).toBe(other);
  await expect(row(page, other!)).toHaveAttribute('aria-selected', 'true');
});

test('in Japanese: the headings, the words, and each location in the interface language', async ({ page }) => {
  await opened(page, 'evidence.sacm.xmi', '&lang=ja', '証拠');
  await expect(table(page, '証拠').getByRole('columnheader')).toHaveText(['識別子', '証拠', '引用', '場所', '支持・異議']);
  const ja = (id: string) => table(page, '証拠').locator(`tbody tr[data-id="${id}"]`).locator('td, th');
  await expect(ja('Sn3').nth(3)).toHaveText('manuals/ja/esc-controller.pdf');
  await expect(ja('Sn7').nth(2)).toHaveText('引用なし');
  await expect(ja('CE1').nth(4)).toHaveText('G1 に異議');
  // A location with no Japanese value is read as T3 reads a text.
  await expect(ja('Sn1').nth(3)).toHaveText('https://example.org/reports/brake-0412.pdf（新しいタブで開きます）');
});

test('a case with no evidence says so', async ({ page }) => {
  await opened(page, 'terms.sacm.xmi');
  await expect(rows(page)).toHaveCount(0);
  await expect(table(page)).toContainText('The case has no evidence.');
});

// G4: the location in Element Properties (EV10; W45, W46).
const location = (page: Page) => page.getByTestId('element-location');
const status = (page: Page) => page.getByTestId('status');

test('a location is changed in Element Properties, the row follows, and Undo takes it back', async ({ page }) => {
  await opened(page);
  await choose(page, 'Sn1');
  await expect(location(page)).toHaveValue('https://example.org/reports/brake-0412.pdf');
  await expect(page.getByTestId('element-cites')).toHaveText('Artifact “Brake test report, issue 3”; Resource “Report file”');
  await location(page).fill('https://example.org/reports/brake-0413.pdf');
  await location(page).press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText('Location changed.');
  await expect(cells(page, 'Sn1').nth(3)).toHaveText('https://example.org/reports/brake-0413.pdf (opens in a new tab)');
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => revision(page)).toBe(3);
  await expect(cells(page, 'Sn1').nth(3)).toHaveText('https://example.org/reports/brake-0412.pdf (opens in a new tab)');
  await expect(location(page)).toHaveValue('https://example.org/reports/brake-0412.pdf');
});

test('the register is read only while its tab shows or a Solution is selected (RS11)', async ({ page }) => {
  const reads = () => page.evaluate(() => window.__assuranceForgeReads?.evidence ?? null);
  await page.goto('/?sample=evidence.sacm.xmi');
  await expect.poll(() => revision(page)).toBe(1);
  // The dock starts closed and nothing is selected: the core is not asked.
  await expect.poll(() => reads()).toBeNull();
  // A Solution selected: Element Properties shows its location, from the register.
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /BrakeTestReport/ }).click();
  await expect.poll(() => selected(page)).toBe('Sn1');
  await expect(location(page)).toHaveValue('https://example.org/reports/brake-0412.pdf');
  await expect.poll(() => reads()).toBe(1);
  // Another kind selected, the tab still closed: no longer read.
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem').first().click();
  await expect.poll(() => selected(page)).not.toBe('Sn1');
  await expect.poll(() => reads()).toBeNull();
  // The tab shown: read, and its rows there.
  await page.getByRole('button', { name: 'Evidence', exact: true }).click();
  await expect(page.getByTestId('evidence-panel')).toBeVisible();
  await expect.poll(() => reads()).toBe(1);
  await expect(rows(page)).toHaveCount(12);
});

test('evidence with no location is given one, and clearing it keeps what it cites', async ({ page }) => {
  await opened(page);
  await choose(page, 'Sn7');
  await expect(location(page)).toHaveValue('');
  await expect(page.getByTestId('element-cites')).toHaveText('Cites nothing');
  await location(page).fill('reviews/judgement.md');
  await location(page).press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  // A new Resource, which it now cites (EV7); the field keeps the focus.
  await expect(cells(page, 'Sn7').nth(3)).toHaveText('reviews/judgement.md');
  await expect(cells(page, 'Sn7').nth(2)).toHaveText('Resource');
  await expect(location(page)).toBeFocused();
  // Cleared: the location goes, the Resource stays cited (EV9).
  await location(page).fill('');
  await location(page).press('Enter');
  await expect.poll(() => revision(page)).toBe(3);
  await expect(cells(page, 'Sn7').nth(3)).toHaveText('None');
  await expect(cells(page, 'Sn7').nth(2)).toHaveText('Resource');
  // Given again, into that Resource.
  await location(page).fill('reviews/judgement-2.md');
  await location(page).press('Enter');
  await expect.poll(() => revision(page)).toBe(4);
  await expect(cells(page, 'Sn7').nth(3)).toHaveText('reviews/judgement-2.md');
  await expect(cells(page, 'Sn7').nth(2)).toHaveText('Resource');
});

test('a location other evidence shares says so, and changes for it too, which is said when it is made', async ({ page }) => {
  await opened(page);
  await choose(page, 'Sn4');
  await expect(page.getByTestId('location-shared')).toHaveText('Shared with Sn5');
  await location(page).fill('field/2027/braking-events.csv');
  await location(page).press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText('Location changed for Sn4 and Sn5.');
  await expect(cells(page, 'Sn4').nth(3)).toHaveText('field/2027/braking-events.csv');
  await expect(cells(page, 'Sn5').nth(3)).toHaveText('field/2027/braking-events.csv');
  // Evidence citing two Resources has a field for each.
  await choose(page, 'Sn6');
  await expect(location(page)).toHaveCount(2);
  await expect(location(page).nth(1)).toHaveValue('reviews/fta-esc.md');
});

test('a location that is a term of the glossary is not changed as text, and says why', async ({ page }) => {
  await opened(page);
  await choose(page, 'Sn8');
  await expect(location(page)).toHaveValue('rigs/hil-04');
  await location(page).fill('rigs/hil-05');
  await location(page).press('Enter');
  await expect(status(page)).toContainText('This text is a term of the glossary');
  expect(await revision(page)).toBe(1);
  await expect(cells(page, 'Sn8').nth(3)).toHaveText('rigs/hil-04');
});

test('Enter on a row puts the focus in its location, ready to type', async ({ page }) => {
  await opened(page);
  // Said when the table is entered (not on a read-only file, #972).
  await expect(table(page)).toHaveAccessibleDescription(/Enter edits the location in Element Properties\./);
  await choose(page, 'Sn3');
  await page.keyboard.press('Enter');
  await expect(location(page)).toBeFocused();
  await expect(location(page)).toHaveValue('manuals/en/esc-controller.pdf');
  // Typed over, as a field made ready is.
  await page.keyboard.type('manuals/en/esc-controller-v2.pdf');
  await page.keyboard.press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(cells(page, 'Sn3').nth(3)).toHaveText('manuals/en/esc-controller-v2.pdf');
});

test('Enter on a row of a package not shown opens the whole case with the location ready', async ({ page }) => {
  await opened(page, 'oasc-ja.sacm.xmi');
  await page.getByRole('tree', { name: 'Case Explorer' }).getByRole('treeitem', { name: /Vehicle Safety/ }).click();
  await expect.poll(async () => (await hook(page)).diagram?.package ?? null).toBe('ARG_VehicleSafety');
  const drawn = new Set((await hook(page)).diagram!.diagram.nodes.map((node) => node.id));
  const other = (await ids(page)).find((id) => id !== null && !drawn.has(id))!;
  await row(page, other).evaluate((element) => element.scrollIntoView({ block: 'center' }));
  await row(page, other).focus();
  await page.keyboard.press('Enter');
  await expect.poll(async () => (await hook(page)).diagram?.package ?? null).toBeNull();
  await expect.poll(() => selected(page)).toBe(other);
  await expect(location(page)).toBeFocused();
});

test('in Japanese, the location changed is the Japanese one, the English kept', async ({ page }) => {
  await opened(page, 'evidence.sacm.xmi', '&lang=ja', '証拠');
  await table(page, '証拠').locator('tbody tr[data-id="Sn3"]').evaluate((element) => element.scrollIntoView({ block: 'center' }));
  await table(page, '証拠').locator('tbody tr[data-id="Sn3"]').click();
  // The Japanese location is its own, shown first as the file holds Japanese (LG2, #1454).
  const japanese = page.getByTestId('element-location-second');
  await showLanguage(page, 'EN');
  await expect(location(page)).toHaveValue('manuals/en/esc-controller.pdf');
  await showLanguage(page, 'JA');
  await expect(japanese).toHaveValue('manuals/ja/esc-controller.pdf');
  await japanese.fill('manuals/ja/esc-controller-v2.pdf');
  await japanese.press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText('場所を変更しました。');
  // The other language is untouched.
  await page.getByRole('menuitem', { name: '表示', exact: true }).click();
  await page.getByRole('menuitem', { name: '外観' }).click();
  await page.getByRole('menuitem', { name: '言語' }).click();
  await page.getByRole('menuitemradio', { name: 'English' }).click();
  await expect(page.getByTestId('language-switch')).toContainText('Language');
  // The register is in the language the case is read in, not the interface's (#1690).
  await expect(cells(page, 'Sn3').nth(3)).toHaveText('manuals/ja/esc-controller-v2.pdf');
  await showLanguage(page, 'EN');
  await expect(cells(page, 'Sn3').nth(3)).toHaveText('manuals/en/esc-controller.pdf');
});

test('clearing one of two locations leaves the other, and the Resource cleared keeps its field', async ({ page }) => {
  await opened(page);
  await choose(page, 'Sn6');
  await expect(location(page)).toHaveCount(2);
  await location(page).first().fill('');
  await location(page).first().press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(cells(page, 'Sn6').nth(3)).toHaveText('reviews/fta-esc.md');
  // Both fields stay, each on its own Resource: leaving the first sends nothing for the second.
  await expect(location(page)).toHaveCount(2);
  await expect(location(page).nth(0)).toHaveValue('');
  await expect(location(page).nth(1)).toHaveValue('reviews/fta-esc.md');
  await location(page).nth(1).focus();
  await page.locator('.af-canvas-host').focus();
  await expect(cells(page, 'Sn6').nth(3)).toHaveText('reviews/fta-esc.md');
  expect(await revision(page)).toBe(2);
  // Given again, into the Resource cleared, not a new one.
  await location(page).nth(0).fill('safety/fta/esc-v2.fta');
  await location(page).nth(0).press('Enter');
  await expect.poll(() => revision(page)).toBe(3);
  await expect(cells(page, 'Sn6').nth(3)).toHaveText('safety/fta/esc-v2.fta; reviews/fta-esc.md');
  await expect(cells(page, 'Sn6').nth(2)).toHaveText('Resource “Fault tree”; Resource “Fault tree review”; standards.sacm.xmi#iso26262');
});

// The version and the date of what the evidence cites (W53; issue #671).
const version = (page: Page) => page.getByTestId('element-version');
const date = (page: Page) => page.getByTestId('element-date');

test('a version and a date are given to the artifact the evidence cites, and Undo takes one back', async ({ page }) => {
  await opened(page);
  await choose(page, 'Sn1');
  await expect(version(page)).toHaveValue('');
  await expect(date(page)).toHaveValue('');
  await expect(date(page)).toHaveAttribute('placeholder', 'YYYY-MM-DD');
  // No other evidence cites ART_report (X1 is not evidence).
  await expect(page.getByTestId('artifact-shared')).toHaveCount(0);
  await version(page).fill('issue 3 (abc1234)');
  await version(page).press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText('Version changed.');
  await date(page).fill('2026-12-03');
  await date(page).press('Enter');
  await expect.poll(() => revision(page)).toBe(3);
  await expect(status(page)).toHaveText('Date changed.');
  // Nothing new is cited: both went into the Artifact it cites.
  await expect(page.getByTestId('element-cites')).toHaveText('Artifact “Brake test report, issue 3”; Resource “Report file”');
  await expect(version(page)).toHaveCount(1);
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => revision(page)).toBe(4);
  await expect(date(page)).toHaveValue('');
  await expect(version(page)).toHaveValue('issue 3 (abc1234)');
});

test('evidence citing no artifact is given one by its version, and the date typed meanwhile goes to it too', async ({ page }) => {
  await opened(page);
  await choose(page, 'Sn7');
  await expect(page.getByTestId('element-cites')).toHaveText('Cites nothing');
  await version(page).fill('rev C');
  // Leaving the version for the date sets it, making the Artifact (EV7);
  // the date field keeps the focus, and what is typed goes to that Artifact.
  await date(page).click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(cells(page, 'Sn7').nth(2)).toHaveText('Artifact');
  await expect(date(page)).toBeFocused();
  await page.keyboard.type('2026-11-30');
  await page.keyboard.press('Enter');
  await expect.poll(() => revision(page)).toBe(3);
  await expect(cells(page, 'Sn7').nth(2)).toHaveText('Artifact');
  await expect(version(page)).toHaveCount(1);
  await expect(version(page)).toHaveValue('rev C');
  await expect(date(page)).toHaveValue('2026-11-30');
  // Cleared, the Artifact stays cited (EV9).
  await version(page).fill('');
  await version(page).press('Enter');
  await expect.poll(() => revision(page)).toBe(4);
  await expect(version(page)).toHaveValue('');
  await expect(date(page)).toHaveValue('2026-11-30');
  await expect(cells(page, 'Sn7').nth(2)).toHaveText('Artifact');
});

test('in Japanese, the version is labelled and said in Japanese', async ({ page }) => {
  await opened(page, 'evidence.sacm.xmi', '&lang=ja', '証拠');
  await table(page, '証拠').locator('tbody tr[data-id="Sn1"]').evaluate((element) => element.scrollIntoView({ block: 'center' }));
  await table(page, '証拠').locator('tbody tr[data-id="Sn1"]').click();
  await expect(page.getByText('版', { exact: true })).toBeVisible();
  await version(page).fill('第3版');
  await version(page).press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText('版を変更しました。');
  await expect(version(page)).toHaveValue('第3版');
});

// Who is responsible for what the evidence cites, and whether it is approved (W112, #1416).
const owner = (page: Page) => page.getByTestId('element-owner');
const approval = (page: Page) => page.getByTestId('element-status');

test('an owner is typed and a status chosen from the suggestions or typed, and Undo takes one back', async ({ page }) => {
  await opened(page);
  await choose(page, 'Sn1');
  await expect(owner(page)).toHaveAccessibleName('Owner');
  await expect(approval(page)).toHaveAccessibleName('Status');
  await owner(page).fill('Brake test team');
  await owner(page).press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText('Owner changed.');
  // The usual statuses, by keyboard; the choice is written as it reads.
  const suggested = page.getByRole('button', { name: 'Suggested statuses' });
  await suggested.focus();
  await page.keyboard.press('Enter');
  await expect(page.getByRole('menu', { name: 'Suggested statuses' }).getByRole('menuitemradio')).toHaveText(['Draft', 'In review', 'Approved', 'Released']);
  await page.getByRole('menuitemradio', { name: 'Approved' }).press('Enter');
  await expect.poll(() => revision(page)).toBe(3);
  await expect(status(page)).toHaveText('Approval status changed.');
  await expect(approval(page)).toHaveValue('Approved');
  await expect(suggested).toBeFocused();
  // The menu marks the one that stands, and none for words of one's own.
  const checked = page.getByRole('menuitemradio', { checked: true });
  await suggested.click();
  await expect(checked).toHaveText('Approved');
  await page.keyboard.press('Escape');
  // An organisation's own words are as good.
  await approval(page).fill('Baselined');
  await approval(page).press('Enter');
  await expect.poll(() => revision(page)).toBe(4);
  await expect(approval(page)).toHaveValue('Baselined');
  await suggested.click();
  await expect(page.getByRole('menuitemradio')).toHaveCount(4);
  await expect(checked).toHaveCount(0);
  await page.keyboard.press('Escape');
  // Nothing new is cited: both are of the Artifact it cites.
  await expect(page.getByTestId('element-cites')).toHaveText('Artifact “Brake test report, issue 3”; Resource “Report file”');
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => revision(page)).toBe(5);
  await expect(approval(page)).toHaveValue('Approved');
  await expect(owner(page)).toHaveValue('Brake test team');
  // Cite existing evidence… tells the two apart by them, once a document has one.
  await choose(page, 'Sn7');
  await page.getByTestId('cite-existing').click();
  const listed = page.getByRole('dialog').getByRole('row', { name: /Brake test report, issue 3/ });
  await expect(listed).toContainText('Approved');
  // The last column stays in view beside it, and an owner is found by the filter.
  await expect(page.getByRole('dialog').getByRole('columnheader', { name: 'Cited by' })).toBeInViewport({ ratio: 1 });
  await page.getByRole('dialog').getByRole('textbox').fill('brake test team');
  await expect(page.getByRole('dialog').locator('tbody tr')).toHaveCount(1);
});

test('evidence citing no artifact is given one by a status chosen, over a word being typed', async ({ page }) => {
  await opened(page);
  await choose(page, 'Sn7');
  await expect(page.getByTestId('element-cites')).toHaveText('Cites nothing');
  // Typed and not applied, then the menu: the choice is what stands, in one Artifact.
  await approval(page).fill('Dra');
  await page.getByRole('button', { name: 'Suggested statuses' }).click();
  await page.getByRole('menuitemradio', { name: 'In review' }).click();
  await expect(approval(page)).toHaveValue('In review');
  await expect(approval(page)).toHaveCount(1);
  await expect(cells(page, 'Sn7').nth(2)).toHaveText('Artifact');
});

test('in Japanese, the owner and the statuses suggested are in Japanese', async ({ page }) => {
  await opened(page, 'evidence.sacm.xmi', '&lang=ja', '証拠');
  await table(page, '証拠').locator('tbody tr[data-id="Sn1"]').evaluate((element) => element.scrollIntoView({ block: 'center' }));
  await table(page, '証拠').locator('tbody tr[data-id="Sn1"]').click();
  await expect(owner(page)).toHaveAccessibleName('責任者');
  await page.getByRole('button', { name: '承認状況の候補' }).click();
  await page.getByRole('menuitemradio', { name: '承認済み' }).click();
  await expect(approval(page)).toHaveValue('承認済み');
  await expect(status(page)).toHaveText('承認状況を変更しました。');
});

// The name of what the evidence cites (#1362): the Artifact's own, which a
// name typed makes as a version does (W53), read back in what it cites.
const artifactName = (page: Page) => page.getByTestId('element-artifact-name');

test('evidence citing no artifact is given one by its name, which it then cites by name, and clearing the name keeps it', async ({ page }) => {
  await opened(page);
  await choose(page, 'Sn7');
  await expect(page.getByTestId('element-cites')).toHaveText('Cites nothing');
  await expect(artifactName(page)).toHaveValue('');
  await expect(page.getByTestId('element-artifact-name-tip')).toHaveCount(1);
  await artifactName(page).fill('Independent Assessment 13');
  // Leaving the name for the version sets it, making the Artifact; the
  // version typed meanwhile goes to that Artifact.
  await version(page).click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText('Artifact name changed.');
  await expect(page.getByTestId('element-cites')).toHaveText('Artifact “Independent Assessment 13”');
  await expect(cells(page, 'Sn7').nth(2)).toHaveText('Artifact “Independent Assessment 13”');
  await expect(version(page)).toBeFocused();
  await page.keyboard.type('2.1');
  await page.keyboard.press('Enter');
  await expect.poll(() => revision(page)).toBe(3);
  await expect(artifactName(page)).toHaveCount(1);
  await expect(artifactName(page)).toHaveValue('Independent Assessment 13');
  await expect(version(page)).toHaveValue('2.1');
  // Cleared, the Artifact stays cited, with its version (EV9).
  await artifactName(page).fill('');
  await artifactName(page).press('Enter');
  await expect.poll(() => revision(page)).toBe(4);
  await expect(artifactName(page)).toHaveValue('');
  await expect(version(page)).toHaveValue('2.1');
  await expect(cells(page, 'Sn7').nth(2)).toHaveText('Artifact');
});

test('the artifact the evidence cites is renamed, read back as cited, and Undo takes it back', async ({ page }) => {
  await opened(page);
  await choose(page, 'Sn1');
  // Its own name, not the Solution's ("BrakeTestReport").
  await expect(artifactName(page)).toHaveValue('Brake test report, issue 3');
  await artifactName(page).fill('Brake test report, issue 4');
  await artifactName(page).press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(page.getByTestId('element-cites')).toHaveText('Artifact “Brake test report, issue 4”; Resource “Report file”');
  await expect(page.getByTestId('element-name')).toHaveValue('BrakeTestReport');
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => revision(page)).toBe(3);
  await expect(artifactName(page)).toHaveValue('Brake test report, issue 3');
  await expect(page.getByTestId('element-cites')).toHaveText('Artifact “Brake test report, issue 3”; Resource “Report file”');
});

test('in Japanese, the artifact name is labelled and said in Japanese', async ({ page }) => {
  await opened(page, 'evidence.sacm.xmi', '&lang=ja', '証拠');
  await table(page, '証拠').locator('tbody tr[data-id="Sn7"]').evaluate((element) => element.scrollIntoView({ block: 'center' }));
  await table(page, '証拠').locator('tbody tr[data-id="Sn7"]').click();
  await expect(artifactName(page)).toHaveAccessibleName(/^成果物名/);
  await artifactName(page).fill('独立評価13');
  await artifactName(page).press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText('成果物名を変更しました。');
  await expect(page.getByTestId('element-cites')).toHaveText('成果物「独立評価13」');
});
