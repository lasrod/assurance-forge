// #1294 (WCAG 1.1.1, 1.3.1): the Argument Navigator is the diagram's text
// alternative, so a row's name says what the diagram draws of its node: its
// text, its kind and identifier, then its marks, the line to its parent and
// its errors and warnings. Typeahead finds a row by the text it shows first.

import { expect, test, type Page } from '@playwright/test';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);

async function opened(page: Page, sample: string, query = '') {
  await page.goto(`/?sample=${sample}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

/** The values of a tree's rows, in order. */
const words = async (page: Page, tree: string) =>
  (await page.getByRole('tree', { name: tree }).getByRole('treeitem').evaluateAll((rows) => rows.map((row) => row.getAttribute('data-value'))))
    .filter((value): value is string => value !== null);

/** Each row's accessible name, with the spaces before a separator taken out. */
async function names(page: Page, tree: string): Promise<Record<string, string>> {
  const rows = page.getByRole('tree', { name: tree }).getByRole('treeitem');
  const said: Record<string, string> = {};
  for (const value of await words(page, tree)) {
    const row = rows.and(page.locator(`[data-value="${value}"]`));
    const name = (await row.ariaSnapshot()).match(/treeitem "(.*)"/)?.[1] ?? '';
    said[value] = name.replace(/ ([,、])/g, '$1');
  }
  return said;
}

test('a row names its kind, its marks, the line to its parent and its problems, in English', async ({ page }) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi');
  // The problems the diagram marks are counted once the case is checked.
  await expect.poll(async () => (await names(page, 'Argument Navigator')).cl_sub_1).toMatch(/1 error$/);
  expect(await names(page, 'Argument Navigator')).toEqual({
    cl_top: 'TopClaim, Goal cl_top',
    ctx_1: 'OperationalDesignDomainContext, Context ctx_1, in context of its parent',
    // Support, the usual line, goes unsaid; an assumption that supports says so.
    ar_1: 'Reasoning_ArchitectureAndVerification, Strategy ar_1',
    cl_sub_1: 'SubClaim_Architecture, Goal cl_sub_1, 1 error',
    cl_assumption_1: 'Assumption_Environment, Assumption cl_assumption_1, supports its parent, 1 error',
    ev_1: 'BrakeFMEAReference, Solution ev_1',
    cl_sub_2: 'SubClaim_Verification, Goal cl_sub_2, undeveloped, 1 warning',
    ev_2: 'BrakeVerificationReportReference, Solution ev_2',
  });
  // The row shows only its text and identifier, as before: the other words take no room.
  const row = page.getByRole('tree', { name: 'Argument Navigator' }).locator('[data-value="cl_sub_2"]');
  const unseen = await row.locator('.af-visually-hidden').evaluateAll((spans) => spans.map((span) => span.getBoundingClientRect().width));
  expect(unseen).toHaveLength(2);
  for (const width of unseen) expect(width).toBeLessThanOrEqual(1);
});

test('a row names the public and away marks and a challenge, and says it in Japanese', async ({ page }) => {
  await opened(page, 'modular-public.sacm.xmi', '&lang=ja');
  const modular = await names(page, '論証ナビゲーター');
  expect(modular.away_through).toBe('DriverAttentive、仮定 BA1、公開、外部（BrakingInterface）、親の文脈');
  expect(modular.BG1).toBe('BrakingSafe、ゴール BG1、公開');
  await opened(page, 'challenges.sacm.xmi');
  const challenges = await names(page, 'Argument Navigator');
  expect(challenges.ce_audit).toBe('PolicyAudit, Solution ce_audit, challenges its parent');
  expect(challenges.cg_scope).toBe('ScopeOutdated, Goal cg_scope, challenges the line to its parent');
});

test('typeahead in the Navigator finds a row by the name it shows', async ({ page }) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi');
  const tree = page.getByRole('tree', { name: 'Argument Navigator' });
  await tree.locator('[data-value="cl_top"]').click();
  await expect.poll(async () => (await hook(page)).selected).toBe('cl_top');
  // "b" reaches BrakeFMEAReference, whose identifier is ev_1.
  await page.keyboard.press('b');
  await expect(tree.locator('[data-value="ev_1"]')).toBeFocused();
  await expect.poll(async () => (await hook(page)).selected).toBe('ev_1');
  // An identifier no row shows first is not matched: "c" goes to no
  // cl_* row by its identifier, but to the next name that starts with it.
  await page.keyboard.press('Escape');
  await tree.locator('[data-value="cl_top"]').click();
  await page.waitForTimeout(600);
  await page.keyboard.press('s');
  await expect(tree.locator('[data-value="cl_sub_1"]')).toBeFocused();
});

test('after an edit a row keeps its problems until the new revision’s arrive', async ({ page }) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi');
  const tree = page.getByRole('tree', { name: 'Argument Navigator' });
  await expect.poll(async () => (await names(page, 'Argument Navigator')).cl_sub_1).toMatch(/1 error$/);
  // Watch cl_sub_1's row, which the edit leaves as it is, for a moment
  // without its error: its name would change twice, gone and back.
  await tree.evaluate((root) => {
    const record = { lost: 0, seen: 0 };
    (window as unknown as { rowWatch: typeof record }).rowWatch = record;
    new MutationObserver(() => {
      record.seen += 1;
      const row = root.querySelector('[data-value="cl_sub_1"]');
      if (row && !(row.textContent ?? '').includes('1 error')) record.lost += 1;
    }).observe(root, { subtree: true, childList: true, characterData: true });
  });
  // Delete removes ev_2, under cl_sub_2, from the canvas.
  const box = (await page.locator('canvas.af-canvas').boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === 'ev_2')!.bounds;
  const view = state.viewport!;
  await page.mouse.click(box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY);
  await expect.poll(async () => (await hook(page)).selected).toBe('ev_2');
  await page.keyboard.press('Delete');
  await expect.poll(async () => (await hook(page)).revision).toBe(2);
  await expect(tree.locator('[data-value="ev_2"]')).toHaveCount(0);
  await expect.poll(async () => (await names(page, 'Argument Navigator')).cl_sub_1).toMatch(/1 error$/);
  const watched = await page.evaluate(() => (window as unknown as { rowWatch: { lost: number; seen: number } }).rowWatch);
  expect(watched.seen).toBeGreaterThan(0);
  expect(watched.lost).toBe(0);
});
