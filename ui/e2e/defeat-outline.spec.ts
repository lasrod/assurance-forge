// What a reader of the outline and the registers sees of defeat (DF10; G8 of
// the challenges plan): the Argument Navigator marks a defeated node with
// GSN's cross and says "defeated" to a screen reader, in English and
// Japanese; the Claims and evidence tab marks a defeated relationship and a
// defeated claim. Screenshots for the pull request go to
// test-results/defeat-g8/, which is not committed.

import { expect, test, type Page } from '@playwright/test';
import { listLines } from './patterns';

const SAMPLE = 'defeat.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const revision = async (page: Page) => (await hook(page))?.revision;
const navigator = (page: Page, name = 'Argument Navigator') => page.getByRole('tree', { name });

async function opened(page: Page, query: string) {
  await page.setViewportSize({ width: 1600, height: 1000 });
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(() => revision(page)).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

test('the Argument Navigator marks a defeated node and names it defeated', async ({ page, browserName }) => {
  await opened(page, '&theme=light&lang=en');
  const tree = navigator(page);
  await expect(tree).toBeVisible();
  // Defeated: goals (G2 to G5), an assumption (A1) and a justification
  // (J1); and the second module's away goals and away assumption, which show
  // the defeat of what they cite (DF7): two rows each.
  for (const [name, identifier, rows] of [
    ['ServiceBrakeSafe', 'G2', 2],
    ['ParkingBrakeSafe', 'G3', 2],
    ['DriversAttentive', 'A1', 2],
    ['FunctionsComplete', 'J1', 1],
    ['EmergencyBrakeSafe', 'G4', 1],
    ['HillHoldSafe', 'G5', 1],
  ] as const) {
    // Its name says it after the kind and identifier, with its other marks (#1294).
    const row = tree.getByRole('treeitem', { name: new RegExp(`^${name} ?, .+? ${identifier} ?, (.+, )?defeated(,|$)`) });
    await expect(row, name).toHaveCount(rows);
    for (let at = 0; at < rows; at += 1) {
      await expect(row.nth(at).locator('[data-defeated] .af-tree-defeated-mark svg').first(), name).toBeVisible();
    }
  }
  // Not defeated: no mark and no word, though lines from it are (X1, I2).
  await expect(tree.getByRole('treeitem', { name: /^BrakingSafe ?, Goal G1(?!.*defeated)/ })).toHaveCount(1);
  const anti = tree.getByRole('treeitem', { name: /^AbsSafe ?, Goal G6(?!.*defeated)/ });
  await expect(anti).toHaveCount(1);
  await expect(anti.locator('[data-defeated]').first()).not.toBeAttached();
  // The cross is drawn, and its tooltip says it.
  const mark = tree.getByRole('treeitem', { name: /^ServiceBrakeSafe ?, Goal G2 ?, (.+, )?defeated(,|$)/ }).first().locator('.af-tree-defeated-mark').first();
  await expect(mark).toHaveAttribute('title', 'defeated');
  const box = await mark.boundingBox();
  expect(box!.width).toBeGreaterThan(6);

  if (browserName === 'chromium') {
    await tree.screenshot({ path: 'test-results/defeat-g8/navigator-light.png' });
  }
});

test('the Navigator says defeated in Japanese, and in the dark theme', async ({ page, browserName }) => {
  await opened(page, '&theme=dark&lang=ja');
  const tree = navigator(page, '論証ナビゲーター');
  await expect(tree).toBeVisible();
  const row = tree.getByRole('treeitem', { name: /^ServiceBrakeSafe ?、ゴール G2 ?、(.+、)?反駁済み(、|$)/ });
  await expect(row).toHaveCount(2);
  await expect(row.first().locator('.af-tree-defeated-mark').first()).toHaveAttribute('title', '反駁済み');
  await expect(tree.getByRole('treeitem', { name: /^AbsSafe ?、ゴール G6(?!.*反駁済み)/ })).toHaveCount(1);
  if (browserName === 'chromium') {
    await tree.screenshot({ path: 'test-results/defeat-g8/navigator-dark-ja.png' });
  }
});

test('a Navigator row says when the line to its parent is defeated (#1294)', async ({ page }) => {
  await opened(page, '&theme=light&lang=en');
  const tree = navigator(page);
  await expect(tree).toBeVisible();
  // The lines GSN's cross is on: a context line (X1), the support line from
  // AbsSafe (E1), its defeated challenge (CH4) and an inference to a
  // defeated goal (I2). Support itself goes unsaid; the node's problems
  // follow. Chromium puts a space beside each unseen span (`\s`).
  for (const [value, said] of [
    ['C1', /^WinterConditions\s?, Context\s+C1\s?, in context of its parent, line defeated(, \d+ (error|warning)s?)*$/],
    ['Sn1', /^AbsTrials\s?, Solution\s+Sn1\s?, line defeated(, \d+ (error|warning)s?)*$/],
    ['CG3', /^AbsLocksOnIce\s?, Goal\s+CG3\s?, challenges its parent, line defeated(, \d+ (error|warning)s?)*$/],
    ['G4', /^EmergencyBrakeSafe\s?, .+?\s+G4\s?, defeated, line defeated(, \d+ (error|warning)s?)*$/],
  ] as const) {
    await expect(tree.locator(`[role="treeitem"][data-value="${value}"]`), value).toHaveAccessibleName(said);
  }
  // A line not defeated says nothing of it, though its node is (G2).
  await expect(tree.locator('[role="treeitem"][data-value="G2"]').first()).not.toHaveAccessibleName(/line defeated/);
});

test('a defeated line is said in Japanese', async ({ page }) => {
  await opened(page, '&theme=light&lang=ja');
  const tree = navigator(page, '論証ナビゲーター');
  await expect(tree.locator('[role="treeitem"][data-value="Sn1"]')).toHaveAccessibleName(/^AbsTrials\s?、ソリューション\s+Sn1\s?、線は反駁済み(、(エラー|警告) \d+ 件)*$/);
});

test('the Claims and evidence tab marks a defeated relationship and a defeated claim', async ({ page, browserName }) => {
  await opened(page, '&theme=light&lang=en');
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await page.getByRole('menuitemcheckbox', { name: 'Claims and evidence', exact: true }).click();
  await page.keyboard.press('Escape');
  const table = page.getByRole('grid', { name: 'Claims and evidence' });
  await expect(table).toBeVisible();
  const rows = table.locator('tbody tr[data-id]');
  await expect(rows).toHaveCount(2);
  // Sn1 supports G6 through E1, which is defeated; G6 is not.
  const support = table.locator('tbody tr[data-id="G6"]');
  await expect(support.getByTestId('cse-relationship-defeated')).toHaveCount(1);
  await expect(support.getByRole('button', { name: 'Sn1', exact: true })).toHaveAccessibleDescription(/^Relationship defeated\b/);
  await expect(support.getByRole('img', { name: 'Claim defeated' })).toHaveCount(0);
  // Listed, and counted neither for nor against: G6 has no live support.
  await expect(support.locator('[data-column="for"]')).toHaveText('0');
  await expect(support.locator('[data-column="against"]')).toHaveText('0');
  // CSn1 challenges the inference I2, the support of G1 by G4, which is defeated: in G1's row (#1330).
  const challenge = table.locator('tbody tr[data-id="G1"]');
  await expect.poll(() => listLines(challenge.getByTestId('cse-piece'))).toEqual(['CSn1 LatencyReport against the support by G4']);
  await expect(challenge.getByTestId('cse-support-defeated')).toHaveCount(1);
  await expect(challenge.getByRole('button', { name: 'CSn1', exact: true })).toHaveAccessibleDescription(/^Counter evidence, Support defeated\b/);
  await expect(challenge.getByTestId('cse-relationship-defeated')).toHaveCount(0);
  // The challenge that defeated it still counts against G1.
  await expect(challenge.locator('[data-column="against"]')).toHaveText('1');
  if (browserName === 'chromium') {
    await page.getByTestId('cse-panel').screenshot({ path: 'test-results/defeat-g8/claims-and-evidence.png' });
  }
});
