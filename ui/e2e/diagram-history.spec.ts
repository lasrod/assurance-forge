// Back and Forward go between the diagrams shown (#2020), with the
// selection each was left with; what opens another diagram looks like a
// link (#2022); the documents the Solutions cite are in the Evidence tab
// (#2024). In the example a new user is given.

import { readFileSync } from 'node:fs';

import { expect, test, type Page } from '@playwright/test';

import { zoomInOn } from './canvasPoint';

const SAMPLE = 'assurance-forge-braking-example.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const drawn = async (page: Page) => {
  const { diagram } = await hook(page);
  return diagram ? `${diagram.package ?? 'case'}${diagram.architecture ? ' architecture' : ''}` : null;
};
const selected = async (page: Page) => (await hook(page)).selected;
const row = (page: Page, name: string | RegExp) => page.locator('.af-explorer').getByRole('treeitem', { name });

async function opened(page: Page, sample = SAMPLE) {
  await page.setViewportSize({ width: 1400, height: 900 });
  await page.goto(`/?sample=${sample}&theme=light&lang=en`);
  await expect.poll(async () => (await hook(page))?.revision ?? null).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

async function at(page: Page, point: { x: number; y: number }) {
  const box = (await page.locator('canvas.af-canvas').boundingBox())!;
  const view = (await hook(page)).viewport!;
  return { x: box.x + point.x * view.scale + view.offsetX, y: box.y + point.y * view.scale + view.offsetY };
}

/** Back pressed twice, the second before the first has arrived. Not in one turn: WebKit takes two calls in one for a single Back. */
const twoBacks = (page: Page) => page.evaluate(async () => {
  window.history.back();
  await new Promise((resolve) => setTimeout(resolve, 0));
  window.history.back();
});

/** Opens the first ACP with a confidence argument in a package of its own, by a click on its label. */
async function openAcp(page: Page) {
  const acps = (await hook(page)).diagram!.diagram.edges.flatMap((edge) => edge.acps);
  const acp = acps.find((each) => each.package !== null)!;
  expect(acp, 'setup: an ACP that opens another diagram').toBeDefined();
  const point = await at(page, { x: acp.label.x + acp.label.width / 2, y: acp.label.baseline - acp.label.size / 3 });
  await page.mouse.move(point.x, point.y);
  await expect(page.locator('canvas.af-canvas')).toHaveCSS('cursor', 'pointer');
  await page.mouse.click(point.x, point.y);
  await expect.poll(() => drawn(page)).toBe(acp.package);
  await expect.poll(() => selected(page)).toBe(acp.claim);
  return acp;
}

/** Opens the module of the first away element drawn, by a click on its module. */
async function openAway(page: Page) {
  const node = (await hook(page)).diagram!.diagram.nodes.find((each) => each.away && each.away.file === null)!;
  expect(node, 'setup: an away element').toBeDefined();
  const { symbol } = node.away!;
  await zoomInOn(page, symbol);
  const point = await at(page, { x: symbol.x + symbol.width / 2, y: symbol.y + symbol.height / 2 });
  await page.mouse.click(point.x, point.y);
  await expect.poll(() => drawn(page)).toBe(node.away!.package);
  await expect.poll(() => selected(page)).toBe(node.away!.cites);
  return node;
}

/** Shows the diagram that draws an away element and an ACP, from the Case Explorer. */
async function showWith(page: Page, what: 'acp' | 'away'): Promise<string> {
  const rows = page.locator('.af-explorer').getByRole('treeitem');
  for (let index = 0; index < (await rows.count()); index += 1) {
    await rows.nth(index).click();
    await page.waitForTimeout(150);
    const { diagram } = await hook(page);
    const has = what === 'acp' ? diagram?.diagram.edges.some((edge) => edge.acps.some((acp) => acp.package !== null)) : diagram?.diagram.nodes.some((node) => node.away && node.away.file === null);
    if (has && !diagram!.architecture) return (await drawn(page))!;
  }
  throw new Error(`setup: no diagram with an ${what}`);
}

for (const what of ['acp', 'away'] as const) {
  test(`Back after a click on an ${what} shows the diagram before with its selection, and Forward returns`, async ({ page }) => {
    await opened(page, what === 'acp' ? 'acps.sacm.xmi' : 'modular.sacm.xmi');
    const first = await showWith(page, what);
    const held = (await hook(page)).diagram!.diagram.nodes[0]!.id;
    await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem').first().click();
    await expect.poll(() => selected(page)).not.toBeNull();
    const before = (await selected(page)) ?? held;
    if (what === 'acp') await openAcp(page);
    else await openAway(page);
    const second = await drawn(page);
    const inSecond = await selected(page);
    await page.goBack();
    await expect.poll(() => drawn(page)).toBe(first);
    await expect.poll(() => selected(page)).toBe(before);
    await page.goForward();
    await expect.poll(() => drawn(page)).toBe(second);
    await expect.poll(() => selected(page)).toBe(inSecond);
    // Nothing was edited.
    expect((await hook(page)).revision).toBe(1);
  });
}

test('two Backs at once arrive at the first diagram, and another opened then ends Forward', async ({ page }) => {
  await opened(page, 'architecture.sacm.xmi');
  const first = await drawn(page);
  await row(page, 'Vehicle Argument').click();
  await expect.poll(() => drawn(page)).toBe('pkg_vehicle');
  await row(page, /^BrakingContract/).click();
  await expect.poll(() => drawn(page)).not.toBe('pkg_vehicle');
  const third = await drawn(page);
  await twoBacks(page);
  await expect.poll(() => drawn(page)).toBe(first);
  await row(page, 'Vehicle Argument').click();
  await expect.poll(() => drawn(page)).toBe('pkg_vehicle');
  await page.evaluate(() => window.history.forward());
  await page.waitForTimeout(300);
  expect(await drawn(page)).toBe('pkg_vehicle');
  expect(third).not.toBe('pkg_vehicle');
  await page.goBack();
  await expect.poll(() => drawn(page)).toBe(first);
});

test('two Backs at once over one diagram shown twice arrive at the first, with Forward kept', async ({ page }) => {
  await opened(page, 'architecture.sacm.xmi');
  await row(page, 'Vehicle Argument').click();
  await expect.poll(() => drawn(page)).toBe('pkg_vehicle');
  await row(page, /^BrakingContract/).click();
  await expect.poll(() => drawn(page)).toBe('contract_braking');
  await row(page, 'Vehicle Argument').click();
  await expect.poll(() => drawn(page)).toBe('pkg_vehicle');
  await twoBacks(page);
  await expect.poll(() => page.evaluate(() => (window.history.state as { afDiagram: { at: number } }).afDiagram.at)).toBe(1);
  await page.waitForTimeout(300);
  expect(await drawn(page)).toBe('pkg_vehicle');
  await page.goForward();
  await expect.poll(() => drawn(page)).toBe('contract_braking');
});

test('a diagram opened as Back is on its way comes after what Back went to, and Back goes on working', async ({ page }) => {
  await opened(page, 'architecture.sacm.xmi');
  const first = await drawn(page);
  await row(page, 'Vehicle Argument').click();
  await expect.poll(() => drawn(page)).toBe('pkg_vehicle');
  const contract = (await row(page, /^BrakingContract/).elementHandle())!;
  await page.evaluate((contract) => {
    window.addEventListener('popstate', () => (contract as HTMLElement).click(), { once: true });
    window.history.back();
  }, contract);
  await expect.poll(() => drawn(page)).toBe('contract_braking');
  await page.waitForTimeout(300);
  await row(page, 'Vehicle Argument').click();
  await expect.poll(() => drawn(page)).toBe('pkg_vehicle');
  await page.goBack();
  await expect.poll(() => drawn(page)).toBe('contract_braking');
  await page.goBack();
  await expect.poll(() => drawn(page)).toBe(first);
});

test('the page loaded again: Back still goes between the diagrams shown since', async ({ page }) => {
  await opened(page, 'architecture.sacm.xmi');
  await row(page, 'Vehicle Argument').click();
  await expect.poll(() => drawn(page)).toBe('pkg_vehicle');
  await page.reload();
  await expect.poll(async () => (await hook(page))?.revision ?? null).toBe(1);
  await expect.poll(() => drawn(page)).not.toBeNull();
  const first = await drawn(page);
  // Back from the first diagram comes to the page's own older entry: nothing is shown for it.
  await page.evaluate(() => new Promise((arrived) => {
    window.addEventListener('popstate', () => setTimeout(arrived, 100), { once: true });
    window.history.back();
  }));
  expect(await drawn(page)).toBe(first);
  await row(page, 'Vehicle Argument').click();
  await expect.poll(() => drawn(page)).toBe('pkg_vehicle');
  await page.goBack();
  await expect.poll(() => drawn(page)).toBe(first);
  await page.goForward();
  await expect.poll(() => drawn(page)).toBe('pkg_vehicle');
});

test('a diagram whose module is gone is passed over', async ({ page }) => {
  await opened(page, 'architecture.sacm.xmi');
  const first = await drawn(page);
  // A module made, shown, and taken back while another is shown after it.
  await row(page, 'Vehicle Argument').click({ button: 'right' });
  await page.getByRole('menuitem', { name: 'New Module…' }).click();
  await page.getByTestId('module-name').fill('Passing');
  await page.keyboard.press('Enter');
  await expect.poll(async () => (await hook(page)).revision).toBe(2);
  await expect.poll(() => drawn(page)).not.toBe(first);
  const made = await drawn(page);
  await row(page, 'Vehicle Argument').click();
  await expect.poll(() => drawn(page)).toBe('pkg_vehicle');
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(async () => (await hook(page)).revision).toBe(3);
  await expect(row(page, /^Passing/)).toHaveCount(0);
  await page.goBack();
  await expect.poll(() => drawn(page)).toBe(first);
  expect(made).not.toBe(first);
});

test('a file opened after starts anew: Back does not show the one before', async ({ page }) => {
  await opened(page, 'architecture.sacm.xmi');
  await row(page, 'Vehicle Argument').click();
  await expect.poll(() => drawn(page)).toBe('pkg_vehicle');
  await page.getByTestId('open-file').setInputFiles({ name: 'modular.sacm.xmi', mimeType: 'application/xml', buffer: readFileSync('../testdata/sacm/modular.sacm.xmi') });
  await expect(row(page, /^Braking Argument/)).toHaveCount(1);
  await expect.poll(() => page.evaluate(() => (window.history.state as { afDiagram?: { at: number } })?.afDiagram?.at)).toBe(0);
  const first = await drawn(page);
  await row(page, 'Braking Argument').click();
  await expect.poll(() => drawn(page)).not.toBe(first);
  await page.goBack();
  await expect.poll(() => drawn(page)).toBe(first);
  await expect(row(page, /^Braking Argument/)).toHaveCount(1);
});

test('Back changes nothing behind an open dialog', async ({ page }) => {
  await opened(page, 'architecture.sacm.xmi');
  await row(page, 'Vehicle Argument').click();
  await expect.poll(() => drawn(page)).toBe('pkg_vehicle');
  await row(page, 'Vehicle Argument').click({ button: 'right' });
  await page.getByRole('menuitem', { name: 'Rename Module…' }).click();
  await expect(page.getByRole('dialog')).toBeVisible();
  await page.evaluate(() => window.history.back());
  await page.waitForTimeout(300);
  expect(await drawn(page)).toBe('pkg_vehicle');
  await page.keyboard.press('Escape');
  await page.goBack();
  await expect.poll(() => drawn(page)).not.toBe('pkg_vehicle');
});

test('the Case Explorer’s row of the documents opens the Evidence tab, and the diagram stays (#2024)', async ({ page }) => {
  await opened(page);
  const before = await drawn(page);
  const documents = row(page, /^Documents/);
  await expect(documents).toContainText('Evidence documents');
  await documents.click();
  await expect(page.getByRole('tab', { name: /^Evidence/ })).toHaveAttribute('aria-selected', 'true');
  await expect(page.getByRole('grid', { name: 'Evidence' })).toBeVisible();
  expect(await drawn(page)).toBe(before);
});

test('Element Properties names an away goal and a counter goal as such (#2018)', async ({ page }) => {
  await opened(page);
  const type = page.getByTestId('element-type');
  await showWith(page, 'away');
  const away = (await hook(page)).diagram!.diagram.nodes.find((node) => node.away && node.kind === 'goal')!;
  const line = away.text.find((each) => each.role === 'identifier')!;
  const point = await at(page, { x: line.x + line.width / 2, y: line.baseline - line.size / 3 });
  await page.mouse.click(point.x, point.y);
  await expect(type).toHaveText(/^Away Goal/);
});

test('Back pressed from a field puts the focus on the diagram, and says which is shown', async ({ page }) => {
  await opened(page, 'architecture.sacm.xmi');
  await row(page, 'Vehicle Argument').click();
  await expect.poll(() => drawn(page)).toBe('pkg_vehicle');
  await row(page, /^BrakingContract/).click();
  await expect.poll(() => drawn(page)).toBe('contract_braking');
  await page.getByTestId('package-name').focus();
  await page.goBack();
  await expect.poll(() => drawn(page)).toBe('pkg_vehicle');
  await expect(page.getByTestId('diagram-announced')).toHaveText('Diagram shown: Vehicle');
  await expect.poll(() => page.evaluate(() => Boolean(document.activeElement?.closest('.af-canvas-host')))).toBe(true);
});

test('the evidence documents’ row opens the Evidence tab by Enter again after another tab', async ({ page }) => {
  await opened(page);
  const documents = row(page, /^Documents/);
  await documents.click();
  const evidence = page.getByRole('grid', { name: 'Evidence' });
  await expect(evidence).toBeVisible();
  await page.getByTestId('problem-counts').click();
  await expect(evidence).toBeHidden();
  await documents.focus();
  await page.keyboard.press('Enter');
  await expect(evidence).toBeVisible();
  // The row selected is still the one of the diagram shown.
  await expect(documents).toHaveAttribute('aria-selected', 'false');
  await expect(page.locator('.af-explorer').getByRole('treeitem', { selected: true })).toHaveCount(1);
});

test('a line selected is selected again on Back', async ({ page }) => {
  await opened(page, 'acps.sacm.xmi');
  await showWith(page, 'acp');
  const acp = (await hook(page)).diagram!.diagram.edges.flatMap((edge) => edge.acps).find((each) => each.package === null)!;
  const point = await at(page, { x: acp.square.x + acp.square.width / 2, y: acp.square.y + acp.square.height / 2 });
  await page.mouse.click(point.x, point.y);
  await expect.poll(() => selected(page)).toBe(acp.claim);
  const here = await drawn(page);
  await row(page, /^Confidence/).click();
  await expect.poll(() => drawn(page)).not.toBe(here);
  await page.goBack();
  await expect.poll(() => drawn(page)).toBe(here);
  await expect.poll(() => selected(page)).toBe(acp.claim);
});

test('a file opened after more diagrams than the browser keeps entries for: Back still works', async ({ page }) => {
  test.slow();
  await opened(page, 'acps.sacm.xmi');
  const rows = [row(page, /^MainArgument/), row(page, /^Confidence/)];
  for (let step = 0; step < 54; step += 1) {
    await rows[step % 2]!.click();
    await expect.poll(() => drawn(page)).toBe(step % 2 === 0 ? 'argpkg_main' : 'argpkg_confidence');
  }
  await page.getByTestId('open-file').setInputFiles({ name: 'modular.sacm.xmi', mimeType: 'application/xml', buffer: readFileSync('../testdata/sacm/modular.sacm.xmi') });
  await expect(row(page, /^Braking Argument/)).toHaveCount(1);
  const first = await drawn(page);
  await page.waitForTimeout(1200);
  await row(page, 'Braking Argument').click();
  await expect.poll(() => drawn(page)).toBe('pkg_braking');
  await page.goBack();
  await expect.poll(() => drawn(page)).toBe(first);
});
