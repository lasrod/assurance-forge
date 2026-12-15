// A contract module (R30, R31 of the mapping record; K1 of the modular
// contracts plan): an argument package binding is a diagram of its own,
// opened from its Case Explorer row and from a contract reference naming it,
// its away elements citing the participants' interfaces; and what it may not
// hold is said in the Problems panel (AF-GSN-021 to 024).

import { expect, test, type Page } from '@playwright/test';
import { middleOf, toPage } from './canvasPoint';
import { wholeCase } from './wholeCase';

const SAMPLE = 'contract.sacm.xmi';
const CHECKS = 'contract-checks.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const explorer = (page: Page) => page.getByRole('tree', { name: 'Case Explorer' });
const row = (page: Page, name: string | RegExp) => explorer(page).getByRole('treeitem', { name });
const shown = async (page: Page) => (await hook(page)).diagram?.package ?? null;
const problems = (page: Page) => page.getByRole('listbox', { name: 'Problems' }).getByRole('option');

type Rect = { x: number; y: number; width: number; height: number };

async function opened(page: Page, sample: string, query = '&lang=en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  // A case of several modules opens on them (#1304): these tests work in the whole case.
  await wholeCase(page, { ifModules: true });
}

/** A diagram point of the node `id` on the canvas: `at` picks it from the node as drawn. */
async function pointOf(page: Page, id: string, at: (node: { shape: { tab?: Rect; bottomTab?: Rect }; bounds: Rect }) => { x: number; y: number }) {
  const state = await hook(page);
  const node = state.diagram!.diagram.nodes.find((candidate) => candidate.id === id)!;
  return toPage(page, at(node as never));
}

/** The middle of a tab of the reference `id` on the page, checked big enough to click first. */
async function tabOf(page: Page, id: string, which: 'tab' | 'bottomTab' = 'tab') {
  const node = (await hook(page)).diagram!.diagram.nodes.find((candidate) => candidate.id === id)!;
  return middleOf(page, (node.shape as { tab?: Rect; bottomTab?: Rect })[which]!, `${id}'s ${which}`);
}

const centre = (node: { bounds: Rect }) => ({ x: node.bounds.x + node.bounds.width / 2, y: node.bounds.y + node.bounds.height * 0.75 });

/** The away elements drawn: each one's id and the module it names. */
async function awayModules(page: Page) {
  const { diagram } = await hook(page);
  return Object.fromEntries(
    diagram!.diagram.nodes.flatMap((node) => (node.away ? [[node.id, node.away.label.map((line) => line.text).join(' ')]] : [])),
  );
}

test('a contract module opens from its Case Explorer row, drawn as away elements citing the interfaces taking part', async ({ page }) => {
  await opened(page, SAMPLE);
  const contract = row(page, /^BrakingContract/);
  await expect(contract).toContainText('Contract module');
  await contract.click();
  await expect.poll(() => shown(page)).toBe('contract_braking');
  await expect(contract).toHaveAttribute('aria-selected', 'true');
  const state = await hook(page);
  expect(state.diagram!.diagram.nodes.map((node) => node.id).sort()).toEqual(['away_assumption', 'away_context', 'away_provided', 'away_required']);
  expect(await awayModules(page)).toEqual({
    away_required: 'VehicleInterface',
    away_assumption: 'VehicleInterface',
    away_provided: 'BrakingInterface',
    away_context: 'BrakingInterface',
  });
  // Its lines are drawn: support between the away goals, context to each.
  expect(state.diagram!.diagram.edges.map((edge) => `${edge.from}>${edge.to}:${edge.kind}`).sort()).toEqual([
    'away_provided>away_context:inContextOf',
    'away_required>away_assumption:inContextOf',
    'away_required>away_provided:supportedBy',
  ]);
  await page.screenshot({ path: test.info().outputPath('contract-module.png') });

  // New Module from its row goes beside an argument package, not into it.
  await contract.click({ button: 'right' });
  await page.getByRole('menu', { name: 'Case Explorer: BrakingContract' }).getByRole('menuitem', { name: 'New Module…' }).click();
  await page.keyboard.type('Steering');
  await page.keyboard.press('Enter');
  await expect(page.getByTestId('status')).toHaveText('Module Steering added.');
  await expect(row(page, /^Steering/)).toContainText('Argument');
  await page.keyboard.press('ControlOrMeta+z');
  await expect(row(page, /^Steering/)).toHaveCount(0);
  await row(page, /^BrakingContract/).click();
  await expect.poll(() => shown(page)).toBe('contract_braking');

  // The file's row shows the modules (#1304); a module's row its module.
  await row(page, /contract\.sacm\.xmi/).click();
  await expect.poll(async () => (await hook(page)).diagram?.architecture).toBe(true);
  await expect.poll(() => shown(page)).toBeNull();
  await row(page, 'Vehicle Argument').click();
  await expect.poll(() => shown(page)).toBe('pkg_vehicle');
});

test('a contract reference opens its contract module from either tab and from Element Properties', async ({ page }) => {
  await opened(page, SAMPLE);
  const reference = (await hook(page)).diagram!.diagram.nodes.find((node) => node.id === 'ref_contract')!;
  expect(reference.kind).toBe('contractReference');
  expect(reference.opensModule).toBe('contract_braking');

  // Selected: Element Properties offers to open it.
  let point = await pointOf(page, 'ref_contract', centre);
  await page.mouse.click(point.x, point.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('ref_contract');
  await expect(page.getByTestId('element-type')).toHaveText('Contract Reference');
  await expect(page.getByTestId('element-reference-module')).toHaveText('BrakingContract');
  await expect(page.getByTestId('element-reference-open')).toHaveText('Open contract module');
  await page.getByTestId('element-reference-open').click();
  await expect.poll(() => shown(page)).toBe('contract_braking');

  // Its top tab, from the whole case.
  await wholeCase(page);
  point = await tabOf(page, 'ref_contract');
  await page.mouse.click(point.x, point.y);
  await expect.poll(() => shown(page)).toBe('contract_braking');

  // Its bottom tab, from the vehicle module.
  await row(page, 'Vehicle Argument').click();
  await expect.poll(() => shown(page)).toBe('pkg_vehicle');
  point = await tabOf(page, 'ref_contract', 'bottomTab');
  await page.mouse.click(point.x, point.y);
  await expect.poll(() => shown(page)).toBe('contract_braking');
});

test('what a contract module may not hold is said in the Problems panel', async ({ page }) => {
  await opened(page, CHECKS);
  await page.getByTestId('problem-counts').click();
  const published = problems(page).filter({ hasText: 'AF-GSN-023' });
  await expect(published).toHaveCount(1);
  await expect(published).toContainText('AF-GSN-023 · GSN3-MOD-012');
  await expect(published).toContainText('a contract module cannot publish public elements.');
  const outside = problems(page).filter({ hasText: 'AF-GSN-024' });
  await expect(outside).toHaveCount(2);
  await expect(outside.first()).toContainText('no interface taking part in its contract module publishes.');
  // In its place, not beside it: no AF-GSN-016 for an away element in a contract module.
  await expect(problems(page).filter({ hasText: 'AF-GSN-016' })).toHaveCount(0);
});
