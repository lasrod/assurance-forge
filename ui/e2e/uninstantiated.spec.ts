// The uninstantiated mark (W54, goal G1 of the pattern plan): set and
// cleared from a node's menu, drawn as GSN's hollow triangle at the bottom
// centre and overlaid on the undeveloped diamond (Table 1:3-2), one undo
// step each; and a mark another element needs, which is not cleared. The
// mark is set in a pattern file (W65): the sample is opened as one.

import { expect, test, type Page } from '@playwright/test';
import { openAsPattern } from './patternFile';

const SAMPLE = 'sacm_example_core_argument.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const revision = async (page: Page) => (await hook(page))?.revision;

async function opened(page: Page, query = '') {
  await openAsPattern(page, SAMPLE, query);
}

async function nodeCentre(page: Page, id: string) {
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const rect = state.diagram!.diagram.nodes.find((node) => node.id === id)!.shape.rect;
  const view = state.viewport!;
  return {
    x: box.x + (rect.x + rect.width / 2) * view.scale + view.offsetX,
    y: box.y + (rect.y + rect.height / 2) * view.scale + view.offsetY,
  };
}

async function menuOf(page: Page, id: string) {
  const point = await nodeCentre(page, id);
  await page.mouse.click(point.x, point.y, { button: 'right' });
  const menu = page.getByRole('menu');
  await expect(menu).toBeVisible();
  return menu;
}

/** The node's marks as drawn: the decorators other than the A and J. */
async function marks(page: Page, id: string) {
  const { diagram } = await hook(page);
  return diagram!.diagram.nodes
    .find((node) => node.id === id)!
    .decorators.filter((decorator) => decorator.type !== 'letter')
    .map((decorator) => decorator.type);
}

test('a goal is marked uninstantiated from its menu, drawn with the triangle, and undo takes it back', async ({ page }) => {
  await opened(page);
  expect(await marks(page, 'cl_top')).toEqual([]);
  let menu = await menuOf(page, 'cl_top');
  await menu.getByRole('menuitem', { name: 'Mark as uninstantiated' }).click();
  await expect.poll(() => revision(page)).toBe(2);
  expect(await marks(page, 'cl_top')).toEqual(['uninstantiated']);
  await expect(status(page)).toHaveText('cl_top marked as uninstantiated.');

  // At the bottom centre, its apex on the shape; the support line leaves
  // from its base.
  const state = await hook(page);
  const top = state.diagram!.diagram.nodes.find((node) => node.id === 'cl_top')!;
  const triangle = top.decorators.find((decorator) => decorator.type === 'uninstantiated')!;
  const rect = top.shape.rect;
  expect(triangle.type === 'uninstantiated' && Math.abs(triangle.centre.x - (rect.x + rect.width / 2))).toBeLessThan(0.01);
  expect(triangle.type === 'uninstantiated' && Math.abs(triangle.centre.y - triangle.half - (rect.y + rect.height))).toBeLessThan(0.01);
  const below = state.diagram!.diagram.edges.find((edge) => edge.from === 'cl_top' && edge.kind === 'supportedBy')!;
  expect(triangle.type === 'uninstantiated' && Math.abs(below.points[0].y - triangle.centre.y)).toBeLessThan(0.05);

  menu = await menuOf(page, 'cl_top');
  await expect(menu.getByRole('menuitem', { name: 'Clear the uninstantiated mark' })).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(menu).toBeHidden();

  // One undo step.
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => revision(page)).toBe(3);
  expect(await marks(page, 'cl_top')).toEqual([]);
  await page.keyboard.press('ControlOrMeta+Shift+z');
  await expect.poll(() => revision(page)).toBe(4);
  expect(await marks(page, 'cl_top')).toEqual(['uninstantiated']);

  // Cleared from the same menu.
  menu = await menuOf(page, 'cl_top');
  await menu.getByRole('menuitem', { name: 'Clear the uninstantiated mark' }).click();
  await expect.poll(() => revision(page)).toBe(5);
  expect(await marks(page, 'cl_top')).toEqual([]);
  await expect(status(page)).toHaveText('Uninstantiated mark of cl_top cleared.');
});

test('an undeveloped goal takes the combined mark, and a strategy, a solution and a context the triangle', async ({ page }) => {
  await opened(page);
  let expected = 1;
  for (const id of ['cl_sub_2', 'ar_1', 'ev_1', 'ctx_1']) {
    const menu = await menuOf(page, id);
    await menu.getByRole('menuitem', { name: 'Mark as uninstantiated' }).click();
    expected += 1;
    await expect.poll(() => revision(page)).toBe(expected);
  }
  // The diamond and the triangle about one centre: the bisected diamond.
  expect(await marks(page, 'cl_sub_2')).toEqual(['undeveloped', 'uninstantiated']);
  const sub = (await hook(page)).diagram!.diagram.nodes.find((node) => node.id === 'cl_sub_2')!;
  const centres = sub.decorators.flatMap((decorator) =>
    decorator.type === 'undeveloped' || decorator.type === 'uninstantiated' ? [decorator.centre] : [],
  );
  expect(centres[0]).toEqual(centres[1]);
  for (const id of ['ar_1', 'ev_1', 'ctx_1']) expect(await marks(page, id)).toEqual(['uninstantiated']);
  // The undeveloped mark stays the user's to clear, apart from this one.
  const menu = await menuOf(page, 'cl_sub_2');
  await expect(menu.getByRole('menuitem', { name: 'Clear the uninstantiated mark' })).toBeVisible();
  await page.keyboard.press('Escape');
});

test('the menu and the status are worded in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja');
  const menu = await menuOf(page, 'cl_top');
  await menu.getByRole('menuitem', { name: '未具体化にする' }).click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText('cl_top を未具体化にしました。');
  await expect((await menuOf(page, 'cl_top')).getByRole('menuitem', { name: '未具体化の印を外す' })).toBeVisible();
});

/** A pattern goal with an implementation constraint, which only an abstract element has (§8.6). */
const CONSTRAINED = `<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="pattern" isAbstract="true"><name content="pattern"/>
      <implementationConstraint xmi:id="rule"><content><value lang="en" content="one per command (99)"/></content></implementationConstraint>
    </argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>`;

test('a mark an implementation constraint needs is not cleared, and the menu says why', async ({ page }) => {
  await page.goto('/');
  await page.getByTestId('open-file').setInputFiles({ name: 'pattern.sacm.xmi', mimeType: 'application/xml', buffer: Buffer.from(CONSTRAINED) });
  await expect.poll(async () => (await hook(page))?.viewport?.scale ?? null).not.toBeNull();
  const opened = await revision(page);
  // Drawn from the file, with no code saying it is not.
  expect(await marks(page, 'pattern')).toEqual(['uninstantiated']);
  const menu = await menuOf(page, 'pattern');
  await menu.getByRole('menuitem', { name: 'Clear the uninstantiated mark' }).click();
  await expect(status(page)).toHaveText(
    'Nothing changed. This element has an implementation constraint, which only an uninstantiated element can have, so the mark stays.',
  );
  expect(await revision(page)).toBe(opened);
  expect(await marks(page, 'pattern')).toEqual(['uninstantiated']);
});
