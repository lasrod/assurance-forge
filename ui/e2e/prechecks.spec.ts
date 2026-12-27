// SCCG's pre-checks (milestone 3, step 5, G4; SG6, SG7): their candidates
// listed as information in the Problems panel, by the check's id and its
// guideline, each check a kind hidden on its own (PF2), and in Element Properties for the node
// selected, each guideline opening in the Guidelines tab.

import { expect, test, type Page } from '@playwright/test';
import { toggletipSaid } from './patterns';

const SAMPLE = 'prechecks.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const list = (page: Page, name = 'Problems') => page.getByRole('listbox', { name });
const row = (page: Page, text: string | RegExp, name?: string) => list(page, name).getByRole('option').filter({ hasText: text });

async function opened(page: Page, query = '&lang=en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

test('the candidates are information, by check and guideline, each check a kind hidden on its own', async ({ page }) => {
  await opened(page);
  await page.getByTestId('problem-counts').click();
  // Sn5, "Engineering judgement", cites nothing: under SCCG 0.12.0 a candidate for EV.4 and EV.7 too.
  await expect(row(page, 'candidate for')).toHaveCount(7);
  await expect(row(page, 'Goal G2 is supported directly by a sub-claim')).toContainText('check-explicit-strategy · AR.2');
  await expect(row(page, 'Goal G3 has no evidence below it')).toContainText('check-evidence-trace · EV.1');
  await expect(row(page, 'Solution Sn2 cites a whole artifact')).toContainText('EV.4');
  await expect(row(page, 'Solution Sn2 gives no owner, version, status, date or location')).toContainText('EV.7');
  await expect(row(page, 'Solution Sn3 cites content that may change')).toContainText('EV.8');
  await expect(row(page, 'candidate for').first().getByRole('img', { name: 'Information' })).toBeVisible();
  // Information: the status bar's counts and the diagram's marks are not theirs.
  await expect(page.getByTestId('problem-counts')).toHaveText('0 errors, 0 warnings');
  // A check's kind hides its candidates alone (PF2), under the catalogue's name for it.
  await row(page, 'Goal G3 has no evidence below it').click({ button: 'right' });
  await page.getByRole('menuitem', { name: /Hide problems like this/ }).click();
  await expect(row(page, 'candidate for')).toHaveCount(6);
  await expect(row(page, 'candidate for EV.1')).toHaveCount(0);
  await page.getByTestId('problems-hidden-kinds').click();
  await expect(page.getByRole('menuitem', { name: /^Claim has no evidence path \(EV\.1 candidate\)/ })).toContainText('check-evidence-trace · 1 problem');
});

test('evidence whose text restates its work product is a candidate for EV.10 (#1397)', async ({ page }) => {
  await opened(page);
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /\bSn1( ?[,、]|$)/ }).click();
  await expect.poll(async () => (await hook(page)).selected).toBe('Sn1');
  await expect(page.getByTestId('element-sccg-candidates')).toHaveCount(0);
  // Two requirement identifiers beside a file path: two of EV.10's three signals.
  await page.getByTestId('element-statement').fill('Validation report VR-04, section 6.3, for BR-1 and BR-2 (reports/vr-04.pdf).');
  await page.locator('.af-canvas-host').focus();
  await expect.poll(async () => (await hook(page))?.revision).toBe(2);
  const candidates = page.getByTestId('element-sccg-candidates');
  await expect(candidates.getByRole('listitem')).toHaveCount(1);
  await expect(candidates).toContainText('Restates its work product, with identifiers, a file path or numbers, instead of naming and locating it.');
  await page.getByTestId('problem-counts').click();
  await expect(row(page, 'candidate for')).toHaveCount(8);
  await expect(row(page, 'Solution Sn1 restates its work product')).toContainText('check-evidence-restated · EV.10');
});

test('a goal that says what is required is a candidate for CL.1, and not when it quotes a requirement (#1179)', async ({ page }) => {
  await opened(page);
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /\bG1( ?[,、]|$)/ }).click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G1');
  await page.getByTestId('element-statement').fill('The brake shall engage within 0.5 s.');
  await page.locator('.af-canvas-host').focus();
  await expect.poll(async () => (await hook(page))?.revision).toBe(2);
  await expect(page.getByTestId('element-sccg-candidates')).toContainText('States what is required, with “shall”, “must”, “is required to” or “needs to”, instead of what holds.');
  await page.getByTestId('problem-counts').click();
  await expect(row(page, 'Goal G1 states what is required')).toContainText('check-claim-requirement-phrasing · CL.1');
  await page.getByTestId('element-statement').fill('The requirement “The brake shall engage” is satisfied.');
  await page.locator('.af-canvas-host').focus();
  await expect.poll(async () => (await hook(page))?.revision).toBe(3);
  await expect(row(page, 'candidate for CL.1')).toHaveCount(0);
});

test('choosing a candidate selects its node, says what it means, and opens its guideline', async ({ page }) => {
  await opened(page);
  await page.getByTestId('problem-counts').click();
  await row(page, 'Goal G3 has no evidence below it').click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
  const note = page.getByTestId('problem-precheck');
  await expect(note).toContainText('Candidate finding only; reviewer or AI judgment is still required.');
  await note.getByRole('button', { name: 'Open EV.1 in Guidelines' }).click();
  await expect(page.getByTestId('guideline-detail').getByRole('heading', { level: 3 })).toContainText('EV.1');
  // Another kind of problem has no such note.
  await page.getByRole('tab', { name: /^Problems/ }).click();
  await row(page, 'has no location').first().click();
  await expect(page.getByTestId('problem-precheck')).toHaveCount(0);
});

test('Element Properties lists the selected node’s candidates, each guideline opening in the Guidelines tab', async ({ page }) => {
  await opened(page);
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /\bSn2( ?[,、]|$)/ }).click();
  const candidates = page.getByTestId('element-sccg-candidates');
  await expect(candidates.getByRole('listitem')).toHaveCount(2);
  // The catalogue's interpretation goes with them, as published, behind a (?) on the heading (EP19).
  await expect(candidates).not.toContainText('Candidate finding only; reviewer or AI judgment is still required.');
  await candidates.getByRole('button', { name: 'About the pre-check' }).click();
  const interpretation = await toggletipSaid(page.getByTestId('element-sccg-interpretation'));
  await expect(interpretation).toContainText('Candidate finding only; reviewer or AI judgment is still required.');
  await expect(interpretation.locator('[lang="en"]')).toHaveCount(1);
  await candidates.getByRole('button', { name: 'EV.7', exact: true }).click();
  await expect(page.getByTestId('guideline-detail').getByRole('heading', { level: 3 })).toContainText('EV.7');
  // A node with none has no such list.
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /\bSn1( ?[,、]|$)/ }).click();
  await expect(page.getByTestId('element-sccg-role')).toHaveText('Evidence');
  await expect(page.getByTestId('element-sccg-candidates')).toHaveCount(0);
});

test('in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja');
  await page.getByTestId('problem-counts').click();
  await expect(row(page, '（EV.1 の候補）', '問題')).toHaveCount(1);
  await expect(row(page, '（AR.2 の候補）', '問題')).toHaveCount(1);
});
