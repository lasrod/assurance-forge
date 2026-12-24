// Instantiate… (pattern templates plan, T10; TP17; W90 of the mapping
// record): the 99-command argument drawn as a pattern inside a case
// (testdata/sacm/pattern.sacm.xmi, #670). From a node of pattern notation,
// the menu offers Instantiate…, which opens Use pattern…'s dialog on the
// Goal above the pattern, with no other file to choose; the answers given,
// Apply moves the branch into a pattern package of the case and builds the
// instances where it was, one undo step.

import { expect, test, type Page } from '@playwright/test';
import { subItem } from './patterns';
import { wholeCase } from './wholeCase';

const PATTERN = 'pattern.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const dialog = (page: Page) => page.getByRole('dialog');
const counts = async (page: Page) => {
  const { diagram } = await hook(page);
  return diagram ? { nodes: diagram.diagram.nodes.length, edges: diagram.diagram.edges.length } : null;
};

async function opened(page: Page, sample = PATTERN) {
  await page.goto(`/?sample=${sample}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

async function nodeMenu(page: Page, id: string) {
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
  const view = state.viewport!;
  await page.mouse.click(box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY, {
    button: 'right',
  });
  const menu = page.getByRole('menu').first();
  await expect(menu).toBeVisible();
  return menu;
}

const shot = (page: Page, name: string) => page.screenshot({ path: test.info().outputPath(name) });

test('Instantiate… on pattern notation in a case asks its balls on the Goal above and builds the instances as one undo step', async ({ page }) => {
  await opened(page);
  expect(await counts(page)).toEqual({ nodes: 8, edges: 7 });

  // Offered on a node of the pattern and on the Goal above it; not on a
  // node that is neither.
  // It is under Add ▸ (#1450), which a context, taking nothing under it, does not have.
  let menu = await nodeMenu(page, 'C1');
  await expect(menu.getByRole('menuitem', { name: 'Add', exact: true })).toHaveCount(0);
  await expect(page.getByRole('menuitem', { name: 'Instantiate…' })).toHaveCount(0);
  await page.keyboard.press('Escape');
  menu = await nodeMenu(page, 'G1');
  await expect(await subItem(menu, 'Add', 'Instantiate…')).toBeVisible();
  await page.keyboard.press('Escape');
  await page.keyboard.press('Escape');
  await expect(page.getByRole('menu')).toHaveCount(0);
  menu = await nodeMenu(page, 'G2');
  const instantiate = await subItem(menu, 'Add', 'Instantiate…');
  await expect(instantiate).toBeVisible();
  await shot(page, 'instantiate-menu.png');
  await instantiate.click();

  // Use pattern…'s dialog, on G1: the pattern the branch makes, named by
  // G1's identifier at version 1, with no other file to choose and G1
  // keeping its statement.
  await expect(dialog(page)).toHaveAccessibleName('Instantiate pattern G1');
  await expect(page.getByTestId('use-pattern-goal')).toContainText('G1');
  await expect(page.getByTestId('use-pattern-take')).toHaveCount(0);
  const apply = page.getByTestId('use-pattern-apply');
  await expect(apply).toHaveAccessibleDescription('List the instances of G2');

  await dialog(page).getByTestId('use-pattern-list-G2').fill('open_case\nsave_case');
  const open = dialog(page).getByRole('group', { name: 'G2 open_case', exact: true });
  const save = dialog(page).getByRole('group', { name: 'G2 save_case', exact: true });
  await open.getByTestId('use-pattern-list-C2').fill('path traversal');
  await open.getByTestId('use-pattern-list-Sn1').fill('refusal tests');
  await open.getByRole('radio', { name: 'Include' }).check();
  await save.getByTestId('use-pattern-list-C2').fill('overwrite');
  await save.getByTestId('use-pattern-list-Sn1').fill('one\ntwo');
  await save.getByRole('radio', { name: 'Leave out' }).check();
  await expect(apply).not.toHaveAttribute('aria-disabled', 'true');

  // G1, S1, C1; open_case: G2, C2, G3, G4, Sn1; save_case: G2, C2, G3,
  // 2 × Sn1. Nothing of the case changes before Apply.
  const picture = page.getByTestId('use-pattern-picture');
  await expect(picture).toHaveAttribute('data-nodes', '13');
  await expect(picture).toHaveAttribute('data-added', '12');
  expect(await counts(page)).toEqual({ nodes: 8, edges: 7 });
  await shot(page, 'instantiate-dialog.png');

  await apply.click();
  await expect(dialog(page)).toBeHidden();
  await expect.poll(() => counts(page)).toEqual({ nodes: 13, edges: 12 });
  // No pattern notation is left in the case: no uninstantiated mark, no ball.
  const { diagram } = await hook(page);
  expect(diagram!.diagram.nodes.some((node) => node.decorators.some((decorator) => decorator.type === 'uninstantiated'))).toBe(false);
  expect(diagram!.diagram.edges.some((edge) => edge.multiplicity !== null)).toBe(false);
  await shot(page, 'instantiate-result.png');

  // One undo step takes back the use and the move.
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => counts(page)).toEqual({ nodes: 8, edges: 7 });
});

test('an assurance claim point on a line of the pattern goes with it, each instance of the line with its own (#962)', async ({ page }) => {
  await opened(page, 'pattern-acps.sacm.xmi');
  // It opens on its modules: the confidence argument has one of its own.
  await wholeCase(page);
  const labels = async () => (await hook(page)).diagram!.diagram.edges.flatMap((edge) => edge.acps.map((acp) => acp.label.text)).sort();
  const before = await labels();
  expect(before).toEqual(['ACP1', 'ACP2', 'ACP3[Confidence ACP3]', 'ACP4']);
  await shot(page, 'instantiate-acps-before.png');
  const menu = await nodeMenu(page, 'G2');
  await (await subItem(menu, 'Add', 'Instantiate…')).click();
  await dialog(page).getByTestId('use-pattern-list-G2').fill('open_case\nsave_case');
  for (const command of ['open_case', 'save_case']) {
    const row = dialog(page).getByRole('group', { name: `G2 ${command}`, exact: true });
    await row.getByTestId('use-pattern-list-C2').fill('path traversal');
    await row.getByTestId('use-pattern-list-Sn1').fill('refusal tests');
    await row.getByRole('radio', { name: 'Leave out' }).check();
  }
  const apply = page.getByTestId('use-pattern-apply');
  await expect(apply).not.toHaveAttribute('aria-disabled', 'true');
  // G1, S1, C1, and per command G2, C2, G3 and Sn1, the points on their
  // lines: the preview shows G1's branch, not the confidence arguments.
  await expect(page.getByTestId('use-pattern-picture')).toHaveAttribute('data-nodes', '11');
  await shot(page, 'instantiate-acps-dialog.png');
  await apply.click();
  await expect(dialog(page)).toBeHidden();
  await expect.poll(labels).toEqual(['ACP1[Confidence ACP1]', 'ACP2[Confidence ACP2]', 'ACP3', 'ACP4', 'ACP5', 'ACP6', 'ACP7']);
  await shot(page, 'instantiate-acps-result.png');
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(labels).toEqual(before);
});
