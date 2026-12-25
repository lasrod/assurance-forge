// The architecture view (contracts plan K3: CA9, CA10, CA11, CA13): the
// whole case's from the case's row in the Case Explorer, a module of
// modules' from its row or its menu, drawn read-only; a click on a symbol
// opens its module's argument view, or a module of modules' architecture
// view; a module reference naming a module of modules opens its
// architecture view; and the words in Japanese.

import { expect, test, type Page } from '@playwright/test';
import { middleOf } from './canvasPoint';
import { wholeCase } from './wholeCase';

const ARCHITECTURE = 'architecture.sacm.xmi';
const NESTED = 'nested-modules.sacm.xmi';
const MIXED = 'nested-modules-mixed.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const explorer = (page: Page) => page.locator('.af-explorer').getByRole('tree');
const row = (page: Page, name: string | RegExp) => explorer(page).getByRole('treeitem', { name });
const shown = async (page: Page) => {
  const diagram = (await hook(page)).diagram;
  return diagram ? { package: diagram.package, architecture: diagram.architecture } : null;
};
const ids = async (page: Page) => (await hook(page)).diagram!.diagram.nodes.map((node) => node.id);

async function opened(page: Page, sample: string, query = '&lang=en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** Where on the page the middle of node `id`'s shape is, or a point `dy` from its top. */
async function at(page: Page, id: string, dy?: number) {
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const rect = state.diagram!.diagram.nodes.find((node) => node.id === id)!.shape.rect;
  const view = state.viewport!;
  return {
    x: box.x + (rect.x + rect.width / 2) * view.scale + view.offsetX,
    y: box.y + (rect.y + (dy ?? rect.height / 2)) * view.scale + view.offsetY,
  };
}

/** Waits for the layout `before` was not: the view asked for is drawn and fitted. */
async function relaid(page: Page, before: number) {
  await expect.poll(async () => (await hook(page)).diagram?.layout ?? 0).toBeGreaterThan(before);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

test('the case’s row shows the whole case’s architecture view, read-only, and a symbol opens its module', async ({ page }) => {
  // A case of several modules opens on them (#1304); the case's row shows the same view.
  await opened(page, ARCHITECTURE);
  expect(await shown(page)).toEqual({ package: null, architecture: true });
  await row(page, 'Architecture Assurance case').click();
  expect(await shown(page)).toEqual({ package: null, architecture: true });
  expect(await ids(page)).toEqual(['pkg_vehicle', 'pkg_steering', 'pkg_environment', 'pkg_platform', 'pkg_braking', 'contract_braking', 'pkg_confidence']);
  await expect(page.locator('.af-canvas-host')).toHaveAttribute('aria-label', 'GSN architecture view');
  await expect(row(page, 'Architecture Assurance case')).toHaveAttribute('aria-selected', 'true');

  // Nothing is edited in it (CA13): no menu on a symbol or on the canvas.
  const vehicle = await at(page, 'pkg_vehicle');
  await page.mouse.click(vehicle.x, vehicle.y, { button: 'right' });
  const box = (await canvas(page).boundingBox())!;
  await page.mouse.click(box.x + 8, box.y + box.height - 8, { button: 'right' });
  await expect(page.getByRole('menu')).toHaveCount(0);
  expect((await hook(page))?.revision).toBe(1);

  // A module of modules' symbol opens its architecture view.
  let layout = (await hook(page)).diagram!.layout;
  const platform = await at(page, 'pkg_platform');
  await page.mouse.click(platform.x, platform.y);
  await relaid(page, layout);
  expect(await shown(page)).toEqual({ package: 'pkg_platform', architecture: true });
  expect(await ids(page)).toEqual(['pkg_sensors', 'pkg_compute']);
  await expect(row(page, 'Platform Modules')).toHaveAttribute('aria-selected', 'true');

  // A module's symbol opens its argument view (CA13).
  layout = (await hook(page)).diagram!.layout;
  const compute = await at(page, 'pkg_compute');
  await page.mouse.click(compute.x, compute.y);
  await relaid(page, layout);
  expect(await shown(page)).toEqual({ package: 'pkg_compute', architecture: false });
  await expect(page.locator('.af-canvas-host')).toHaveAttribute('aria-label', 'GSN diagram');

  // The platform's row opens its architecture view, having no argument (MX21 a).
  layout = (await hook(page)).diagram!.layout;
  await row(page, 'Platform Modules').click();
  await relaid(page, layout);
  expect(await shown(page)).toEqual({ package: 'pkg_platform', architecture: true });

  // A contract's symbol opens its contract module (R30).
  layout = (await hook(page)).diagram!.layout;
  await row(page, 'Architecture Assurance case').click();
  await relaid(page, layout);
  layout = (await hook(page)).diagram!.layout;
  const contract = await at(page, 'contract_braking');
  await page.mouse.click(contract.x, contract.y);
  await relaid(page, layout);
  expect(await shown(page)).toEqual({ package: 'contract_braking', architecture: false });

  // The file's row shows the modules too (#1304).
  layout = (await hook(page)).diagram!.layout;
  await explorer(page).getByRole('treeitem').first().click();
  await relaid(page, layout);
  expect(await shown(page)).toEqual({ package: null, architecture: true });
});

test('the architecture view carries its interface connectors and every arrowhead', async ({ page }) => {
  await opened(page, ARCHITECTURE);
  expect(await shown(page)).toEqual({ package: null, architecture: true });
  const diagram = (await hook(page)).diagram!.diagram;
  const connectors = diagram.nodes.flatMap((node) => node.decorators.filter((each) => each.type === 'connector').map((each) => each.label.text));
  expect(connectors.sort()).toEqual(['BrakingInterface', 'EnvironmentInterface', 'PlatformInterface', 'VehicleInterface', 'VehicleInterface']);
  const composite = diagram.edges.find((edge) => edge.from === 'contract_braking' && edge.to === 'pkg_braking')!;
  expect(composite.arrowhead).toBe('open');
  expect(composite.heads.map((head) => head.arrowhead)).toEqual(['open']);
  // Context one way and support back: a hollow head at one end, a filled one at the other.
  const both = diagram.edges.find((edge) => edge.from === 'pkg_vehicle' && edge.to === 'pkg_environment')!;
  expect([both.arrowhead, ...both.heads.map((head) => head.arrowhead)]).toEqual(['hollow', 'filled']);
});

test('a mixed module’s row shows its argument, and its menu its architecture view', async ({ page }) => {
  await opened(page, MIXED);
  let layout = (await hook(page)).diagram!.layout;
  await row(page, 'System Argument and modules').click();
  await relaid(page, layout);
  expect(await shown(page)).toEqual({ package: 'pkg_system', architecture: false });
  layout = (await hook(page)).diagram!.layout;
  await row(page, 'System Argument and modules').click({ button: 'right' });
  const menu = page.getByRole('menu', { name: 'Case Explorer: System' });
  await menu.getByRole('menuitem', { name: 'Architecture View' }).click();
  await relaid(page, layout);
  expect(await shown(page)).toEqual({ package: 'pkg_system', architecture: true });
  expect(await ids(page)).toEqual(['pkg_braking']);
  await expect(row(page, 'System Argument and modules')).toHaveAttribute('aria-selected', 'true');
  // A module of arguments has no architecture view to offer.
  await row(page, 'Braking Argument').click({ button: 'right' });
  await expect(page.getByRole('menu', { name: 'Case Explorer: Braking' }).getByRole('menuitem', { name: 'Architecture View' })).toHaveCount(0);
  await page.keyboard.press('Escape');
});

test('a module reference naming a module of modules opens its architecture view', async ({ page }) => {
  await opened(page, NESTED);
  let layout = (await hook(page)).diagram!.layout;
  await row(page, 'Operations Argument').click();
  await relaid(page, layout);
  layout = (await hook(page)).diagram!.layout;
  // Its tab, at the top left of the reference.
  const state = await hook(page);
  const reference = state.diagram!.diagram.nodes.find((node) => node.id === 'ref_system')!;
  expect(reference.opensModule).toBe('pkg_system');
  const shape = reference.shape;
  if (shape.type !== 'moduleReference') throw new Error('a module reference');
  const tab = await middleOf(page, shape.tab, 'the reference tab');
  await page.mouse.click(tab.x, tab.y);
  await relaid(page, layout);
  expect(await shown(page)).toEqual({ package: 'pkg_system', architecture: true });
});

test('in Japanese: the menu item and the canvas’s name', async ({ page }) => {
  await opened(page, MIXED, '&lang=ja');
  await row(page, /^System 論証/).click({ button: 'right' });
  const item = page.getByRole('menu').getByRole('menuitem', { name: 'アーキテクチャビュー' });
  await expect(item).toBeVisible();
  const layout = (await hook(page)).diagram!.layout;
  await item.click();
  await relaid(page, layout);
  await expect(page.locator('.af-canvas-host')).toHaveAttribute('aria-label', 'GSN アーキテクチャビュー');
});

test('a move chosen in an argument view ends when the architecture view is shown', async ({ page }) => {
  await opened(page, ARCHITECTURE);
  await wholeCase(page);
  const goal = await at(page, 'G2');
  await page.mouse.click(goal.x, goal.y, { button: 'right' });
  await page.getByRole('menu').getByRole('menuitem', { name: 'Move…' }).click();
  const banner = page.locator('.af-move-banner');
  await expect(banner).toBeVisible();
  let layout = (await hook(page)).diagram!.layout;
  await row(page, 'Architecture Assurance case').click();
  await relaid(page, layout);
  await expect(banner).toBeHidden();
  // A click on a symbol opens it, as with no move chosen.
  layout = (await hook(page)).diagram!.layout;
  const vehicle = await at(page, 'pkg_vehicle');
  await page.mouse.click(vehicle.x, vehicle.y);
  await relaid(page, layout);
  expect(await shown(page)).toEqual({ package: 'pkg_vehicle', architecture: false });
  expect((await hook(page))?.revision).toBe(1);
});

/** Selects the line from `from` to `to` by a click on it, where it leaves its first symbol. */
async function selectLine(page: Page, from: string, to: string) {
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const edge = state.diagram!.diagram.edges.find((each) => each.from === from && each.to === to)!;
  const middle = Math.floor((edge.points.length - 1) / 2);
  const [a, b] = [edge.points[middle]!, edge.points[middle + 1]!];
  const view = state.viewport!;
  await page.mouse.click(box.x + ((a.x + b.x) / 2) * view.scale + view.offsetX, box.y + ((a.y + b.y) / 2) * view.scale + view.offsetY);
  await expect.poll(async () => (await hook(page)).selected).toBe(`${edge.relationship} ${from} ${to}`);
}

test('a line selected says its modules, what runs each way, and its interfaces (#1684)', async ({ page }) => {
  await opened(page, ARCHITECTURE);
  const panel = page.getByTestId('module-line-properties');
  const connection = panel.getByTestId('connection');
  const back = panel.getByTestId('connection-back');
  // One way, through no interface.
  await selectLine(page, 'pkg_vehicle', 'pkg_steering');
  await expect(connection).toHaveText('TypeSupported byFromVehicleToSteering');
  await expect(back).toHaveCount(0);
  await expect(panel.getByTestId('line-interfaces')).toHaveCount(0);
  await expect(page.getByText('Nothing is selected.')).toHaveCount(0);
  // Both ways: context one way, support back.
  await selectLine(page, 'pkg_vehicle', 'pkg_environment');
  await expect(connection).toHaveText('TypeIn context ofFromVehicleToEnvironment');
  await expect(back).toHaveText('TypeSupported byFromEnvironmentToVehicle');
  await expect(panel.getByTestId('line-interfaces')).toHaveText('VehicleVehicleInterfaceEnvironmentEnvironmentInterface');
  // The composite, from a contract.
  await selectLine(page, 'contract_braking', 'pkg_braking');
  await expect(connection).toHaveText('TypeSupported by and in context ofFromBrakingContractToBraking');
  await expect(back).toHaveCount(0);
  // Read only (CA13): no field in it.
  await expect(panel.locator('input, textarea, select')).toHaveCount(0);
  // Enter takes the focus there, as from any line.
  await page.keyboard.press('Enter');
  await expect.poll(() => panel.evaluate((element) => element.contains(document.activeElement))).toBe(true);
});

test('in Japanese: a line selected', async ({ page }) => {
  await opened(page, ARCHITECTURE, '&lang=ja');
  await selectLine(page, 'pkg_vehicle', 'pkg_environment');
  const panel = page.getByTestId('module-line-properties');
  await expect(panel.getByTestId('connection')).toContainText('コンテキスト関係（InContextOf）');
  await expect(panel.getByRole('button', { name: '逆方向の接続' })).toBeVisible();
  await expect(panel.getByTestId('connection-back')).toContainText('サポート関係（SupportedBy）');
});
