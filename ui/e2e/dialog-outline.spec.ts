// What a screen reader meets as a dialog opens and as it is read by heading:
// its sections are headings one level under its title, the h2 DATUM names it
// by (#1146), and it is described by a sentence about it or by nothing, never
// by its whole body, controls and lists and all (#1148; the APG's dialog
// pattern).

import { expect, test, type Locator, type Page } from '@playwright/test';
import { createRequire } from 'node:module';

const AXE = createRequire(import.meta.url).resolve('axe-core/axe.min.js');

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);

async function opened(page: Page, sample: string, development = false) {
  await page.setViewportSize({ width: 1280, height: 900 });
  // The packet is offered in View ▸ Development mode (DL18).
  if (development) await page.addInitScript(() => localStorage.setItem('assurance-forge.development.v1', 'true'));
  await page.goto(`/?sample=${sample}&lang=en`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

async function select(page: Page, name: RegExp, id: string) {
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
}

async function menu(page: Page, path: readonly string[]) {
  await page.getByRole('menuitem', { name: path[0], exact: true }).click();
  for (const item of path.slice(1, -1)) await page.getByRole('menu').getByRole('menuitem', { name: item, exact: true }).last().click();
  await page.getByRole('menuitem', { name: path[path.length - 1], exact: true }).click();
}

/** axe-core's heading-order violations inside the dialog open. */
async function headingOrder(dialog: Locator) {
  await dialog.page().addScriptTag({ path: AXE });
  return dialog.evaluate(async (element) => {
    const axe = (window as unknown as { axe: { run: (context: Element, options: object) => Promise<{ violations: { id: string; nodes: { target: string[] }[] }[] }> } }).axe;
    const result = await axe.run(element, { runOnly: { type: 'rule', values: ['heading-order'] } });
    return result.violations.map((violation) => ({ id: violation.id, targets: violation.nodes.map((node) => node.target.join(' ')) }));
  });
}

test('a dialog’s sections are headings one level under its title (#1146)', async ({ page }) => {
  await opened(page, 'review-packets.sacm.xmi', true);
  // Agents (MCP): its setup and the agents that have called.
  await menu(page, ['View', 'Agents (MCP)…']);
  let dialog = page.getByRole('dialog', { name: 'Agents (MCP)' });
  await expect(dialog.getByRole('heading', { level: 2, name: 'Agents (MCP)' })).toBeVisible();
  await expect(dialog.getByRole('heading', { level: 3, name: 'Set up your agent' })).toBeVisible();
  await expect(dialog.getByRole('heading', { level: 3, name: 'Agents that have called' })).toBeVisible();
  expect(await headingOrder(dialog)).toEqual([]);
  await dialog.getByTestId('agents-close').click();
  await expect(dialog).toHaveCount(0);

  // A review packet: its passes, packages and pre-checks.
  await select(page, /\bG1( ?[,、]|$)/, 'G1');
  await page.getByTestId('element-review-packet').click();
  dialog = page.getByTestId('packet-dialog');
  await expect(dialog.getByTestId('packet-profile')).toBeVisible();
  await expect(dialog.getByRole('heading', { level: 3 })).toHaveText(['Passes', 'Data packages', 'Pre-checks']);
  await expect(dialog.getByRole('heading', { level: 4 })).toHaveCount(0);
  expect(await headingOrder(dialog)).toEqual([]);
});

test('a form is described by nothing, not by its fields and lists (#1148)', async ({ page }) => {
  await opened(page, 'prechecks.sacm.xmi');
  // File a finding… from a pre-check candidate: the picker, the doubt, the problem, the repairs.
  await select(page, /\bSn2( ?[,、]|$)/, 'Sn2');
  await page.getByTestId('element-sccg-candidates').getByRole('button', { name: 'New finding…' }).first().click();
  let dialog = page.getByRole('dialog', { name: 'File a finding on Solution Sn2' });
  await expect(dialog.getByTestId('finding-repairs')).toBeVisible();
  await expect(dialog).toHaveAccessibleDescription('');
  await dialog.getByRole('button', { name: 'Cancel' }).click();
  await expect(dialog).toHaveCount(0);

  // Export the diagram as SVG: three choices.
  await menu(page, ['File', 'Export', 'Diagram as SVG…']);
  dialog = page.getByRole('dialog', { name: 'Export the diagram as SVG' });
  await expect(dialog.getByRole('radio', { name: 'Light' })).toBeVisible();
  await expect(dialog).toHaveAccessibleDescription('');
});

test('a dialog with a sentence about it is described by that sentence, not by the list under it (#1148)', async ({ page }) => {
  await opened(page, 'linked-case.sacm.xmi');
  await page.keyboard.press('Control+s');
  const dialog = page.getByRole('dialog', { name: 'Files this file cites' });
  await expect(dialog.getByTestId('linked-save-files').getByRole('listitem')).toHaveCount(2);
  await expect(dialog).toHaveAccessibleDescription('This file cites these files by a path from its folder. Keep them in the same place from the file saved:');
});
