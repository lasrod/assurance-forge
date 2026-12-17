// Identifiers per module (MX22 of the modular plan, M11): a file whose
// modules each number from G1 opens with no shared identifier (AF-GSN-009);
// the whole case shows each shared identifier with its module, as
// `[Vehicle]G1` (GSN v3 §2:9.6.4), in the diagram and the Argument
// Navigator, a module's own diagram shows `G1`; and Element Properties
// refuses an identifier of the same module only.

import { expect, test, type Page } from '@playwright/test';
import { wholeCase } from './wholeCase';

const PER_MODULE = 'modules-numbered-per-module.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const status = (page: Page) => page.getByTestId('status');
const explorer = (page: Page) => page.locator('.af-explorer').getByRole('tree');
const shown = async (page: Page) => (await hook(page)).diagram?.package ?? null;
const problems = (page: Page, name: string) => page.getByRole('listbox', { name }).getByRole('option');

async function opened(page: Page, query: string) {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${PER_MODULE}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  // A case of several modules opens on them (#1304): these tests work in the whole case.
  await wholeCase(page, { ifModules: true });
}

/** The identifier line the diagram draws on the node `id`. */
const drawn = async (page: Page, id: string) =>
  (await hook(page)).diagram?.diagram.nodes.find((node) => node.id === id)?.text.find((line) => line.role === 'identifier')?.text ?? null;

async function perModule(page: Page, language: 'en' | 'ja', navigatorName: string, problemsName: string) {
  await opened(page, `&lang=${language}`);
  // No AF-GSN-009: each module has its own namespace (§1:4.2.2).
  await page.getByTestId('problem-counts').click();
  await expect(page.getByRole('listbox', { name: problemsName })).toBeVisible();
  await expect(problems(page, problemsName).filter({ hasText: 'AF-GSN-009' })).toHaveCount(0);

  // The whole case: the diagram and the Navigator tell the two G1 apart.
  expect(await shown(page)).toBeNull();
  expect(await drawn(page, 'v_G1')).toBe('[Vehicle]G1');
  expect(await drawn(page, 'b_G1')).toBe('[Braking]G1');
  // One only the braking module has, and the away goal, are as they are.
  expect(await drawn(page, 'b_Sn2')).toBe('Sn2');
  expect(await drawn(page, 'v_away_G1')).toBe('G1');
  const navigator = page.getByRole('tree', { name: navigatorName });
  await expect(navigator.getByRole('treeitem', { name: /\[Vehicle\]G1/ })).toHaveCount(1);
  await expect(navigator.getByRole('treeitem', { name: /\[Braking\]G1/ })).toHaveCount(1);

  // A module's own diagram draws G1 alone.
  await explorer(page).getByRole('treeitem', { name: /^Vehicle/ }).click();
  await expect.poll(() => shown(page)).toBe('pkg_vehicle');
  await expect.poll(() => drawn(page, 'v_G1')).toBe('G1');
}

test('a file numbered per module opens with no shared identifier, and the whole case shows each G1 with its module', async ({ page }) => {
  await perModule(page, 'en', 'Argument Navigator', 'Problems');
});

test('in Japanese, the same file opens with no shared identifier and the same [Module] form', async ({ page }) => {
  await perModule(page, 'ja', '論証ナビゲーター', '問題');
});

test('Element Properties refuses an identifier of the same module and takes one of another module', async ({ page }) => {
  await opened(page, '&lang=en');
  const navigator = page.getByRole('tree', { name: 'Argument Navigator' });
  await navigator.getByRole('treeitem', { name: /\[Vehicle\]Sn1/ }).click();
  await expect.poll(async () => (await hook(page)).selected).toBe('v_Sn1');
  const id = page.getByTestId('element-identifier');
  // Element Properties shows the identifier itself.
  await expect(id).toHaveValue('Sn1');
  // The vehicle module's G3: refused (W15, AF-EDIT-013), and kept, marked,
  // with the reason beside it, to be corrected (#1300).
  await id.fill('G3');
  await id.press('Enter');
  await expect(status(page)).toHaveText('Nothing changed. Another element of this module has that ID.');
  await expect(id).toHaveValue('G3');
  await expect(id).toHaveAttribute('aria-invalid', 'true');
  await expect(id).toHaveAccessibleDescription(/Error: Another element of this module has that ID\./);
  expect((await hook(page))?.revision).toBe(1);
  // The braking module's Sn2, which the vehicle module does not have: taken, and the error goes.
  await id.fill('Sn2');
  await id.press('Enter');
  await expect(status(page)).toHaveText('ID changed.');
  await expect(id).not.toHaveAttribute('aria-invalid');
  await expect(id).not.toHaveAccessibleDescription(/Error/);
  await expect.poll(async () => (await hook(page))?.revision).toBe(2);
  // Now both modules have an Sn2, each told apart; Sn1 is the braking module's alone.
  await expect.poll(() => drawn(page, 'v_Sn1')).toBe('[Vehicle]Sn2');
  expect(await drawn(page, 'b_Sn2')).toBe('[Braking]Sn2');
  expect(await drawn(page, 'b_Sn1')).toBe('Sn1');
});
