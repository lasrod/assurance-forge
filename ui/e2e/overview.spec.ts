// The Assurance Overview (#1488): what is to be resolved, what is not
// finished and how much is reviewed with SCCG, each by itself, over
// pictures of the argument; an element chosen in it is shown in the
// diagram. The agent is the scripted one of `?agents=fake`, whose calls go
// to the core itself.

import { expect, test, type Page } from '@playwright/test';
import { createRequire } from 'node:module';
import { wait } from './waits';

const AXE = createRequire(import.meta.url).resolve('axe-core/axe.min.js');
const EXAMPLE = 'assurance-forge-braking-example.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const overview = (page: Page) => page.getByTestId('overview');
const group = (page: Page, name: string) => overview(page).getByRole('region', { name });
const choice = (page: Page, name: string) => page.getByRole('radio', { name, exact: true });
const pictures = (page: Page) => overview(page).getByTestId('overview-picture');

interface Reply {
  answer: Record<string, unknown> | null;
  code: string | null;
}
const call = (page: Page, tool: string, args: Record<string, unknown>) =>
  page.evaluate(([tool, args]) => window.__assuranceForgeAgents!.call('Claude Code', 's1', tool, args) as Promise<Reply>, [tool, args] as const);

async function opened(page: Page, sample = EXAMPLE) {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto(`/?sample=${sample}&lang=en&agents=fake`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** Every pass of the node's review is marked as having found nothing, but the first `leave`. */
async function review(page: Page, node: string, leave = 0) {
  const read = await call(page, 'review_packet', { node });
  expect(read.code, node).toBeNull();
  const packet = read.answer as { packet_ref: string; packet: { passes: { id: string }[] } };
  for (const pass of packet.packet.passes.slice(leave)) {
    expect((await call(page, 'mark_nothing_found', { packet: packet.packet_ref, pass: pass.id })).code).toBeNull();
  }
}

test('the overview says what is to be resolved, not finished and reviewed, and the case opens in its diagram', async ({ page }) => {
  await opened(page);
  await expect(choice(page, 'Diagram')).toBeChecked();
  await expect(overview(page)).toHaveCount(0);
  await choice(page, 'Overview').check();
  await expect(group(page, 'To resolve')).toContainText('Nothing found so far');
  await expect(group(page, 'Not finished')).toContainText('1 decided gap');
  await expect(group(page, 'Not finished').getByRole('listitem')).toHaveCount(1);
  await expect(group(page, 'Not finished').getByRole('button', { name: /^G9/ })).toBeVisible();
  await expect(group(page, 'Reviewed with SCCG')).toContainText('0 of 54 reviewed');
  await expect(group(page, 'Reviewed with SCCG')).toContainText('54 never reviewed');
  await expect(pictures(page)).toHaveCount(3);
  // The zoom acts on the diagram, which is covered.
  await expect(page.getByRole('button', { name: 'Zoom in' })).toHaveCount(0);
  await choice(page, 'Diagram').check();
  await expect(overview(page)).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Zoom in' })).toBeVisible();
});

test('the overview follows an agent’s review as it is filed', async ({ page }) => {
  await opened(page);
  await choice(page, 'Overview').check();
  const reviewed = group(page, 'Reviewed with SCCG');
  await expect(reviewed).toContainText('0 of 54 reviewed');
  await review(page, 'G1');
  await expect(reviewed).toContainText('1 of 54 reviewed');
  await review(page, 'G2', 1);
  await expect(reviewed).toContainText('1 of 54 reviewed');
  await expect(reviewed).toContainText('1 partly reviewed, 52 never reviewed');
  // The review filed takes the user nowhere.
  await expect(overview(page)).toBeVisible();
});

test('the focus stays in its group when a review takes the item that has it away', async ({ page }) => {
  await opened(page);
  await choice(page, 'Overview').check();
  const resolve = group(page, 'To resolve');
  const file = async (node: string) => {
    const read = await call(page, 'review_packet', { node });
    const packet = read.answer as { packet_ref: string; packet: { passes: { id: string; guideline_ids: string[] }[] } };
    const pass = packet.packet.passes[0]!;
    expect((await call(page, 'file_finding', { packet: packet.packet_ref, pass: pass.id, guideline: pass.guideline_ids[0], problem: `${node} names no speed.` })).code).toBeNull();
  };
  for (const node of ['G3', 'G4', 'G5', 'G6', 'G8']) await file(node);
  await expect(resolve.getByRole('listitem')).toHaveCount(5);
  const last = resolve.getByRole('listitem').last().getByRole('button');
  await last.focus();
  const was = await last.textContent();
  // Above them in the argument, so it takes the last one's place among the five.
  await file('G2');
  await expect(resolve).toContainText('6 open findings');
  await expect(resolve.getByRole('listitem').last().getByRole('button')).not.toHaveText(was!);
  await expect(resolve.getByRole('listitem').last().getByRole('button')).toBeFocused();
});

test('by keyboard, an element of the overview is shown in the diagram, which takes the focus', async ({ page }) => {
  await opened(page);
  await choice(page, 'Overview').focus();
  await page.keyboard.press('Space');
  const gap = group(page, 'Not finished').getByRole('button', { name: /^G9/ });
  await gap.focus();
  await page.keyboard.press('Enter');
  await expect(overview(page)).toHaveCount(0);
  await expect.poll(async () => (await hook(page)).selected).not.toBeNull();
  await expect(page.locator('.af-canvas-host')).toBeFocused();
});

test('an element chosen elsewhere brings the diagram back, and View has the overview too', async ({ page }) => {
  await opened(page);
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await page.getByRole('menuitemradio', { name: 'Overview' }).click();
  await expect(overview(page)).toBeVisible();
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem').nth(2).click();
  await expect(overview(page)).toHaveCount(0);
  await expect(choice(page, 'Diagram')).toBeChecked();
});

test('Ask an agent to review asks from the first claim never reviewed', async ({ page }) => {
  await opened(page);
  await choice(page, 'Overview').check();
  // The mark every command that asks an agent has (#1305, #1952), not part of its name.
  const ask = group(page, 'Reviewed with SCCG').getByRole('button', { name: 'Ask an agent to review…', exact: true });
  await expect(ask.locator('svg.lucide-bot')).toHaveCount(1);
  await ask.click();
  await expect(page.getByRole('dialog', { name: 'Ask an agent to review Goal G1' })).toBeVisible();
});

test('a node pressed in a picture is shown in the diagram', async ({ page }) => {
  await opened(page);
  await choice(page, 'Overview').check();
  const picture = pictures(page).first();
  await expect(picture).toHaveAccessibleName(/0 of \d+ reviewed/);
  // The top goal is at the top, over its strategy: found along the first row.
  const box = (await picture.boundingBox())!;
  await expect
    .poll(async () => {
      for (let x = 4; x < box.width; x += 8) {
        await page.mouse.move(box.x + x, box.y + 12);
        if ((await picture.evaluate((each) => each.style.cursor)) === 'pointer') return true;
      }
      return false;
    })
    .toBe(true);
  await page.mouse.down();
  await page.mouse.up();
  await expect(overview(page)).toHaveCount(0);
  await expect.poll(async () => (await hook(page)).selected).not.toBeNull();
});

test('the overview has no accessibility violation axe finds, in either theme, and fits a narrow window', async ({ page }) => {
  await opened(page);
  await choice(page, 'Overview').check();
  await expect(pictures(page)).toHaveCount(3);
  for (const colorScheme of ['light', 'dark'] as const) {
    await page.emulateMedia({ colorScheme });
    await page.addScriptTag({ path: AXE });
    const found = await page.evaluate(async () => {
      const axe = (window as unknown as { axe: { run: (context: string) => Promise<{ violations: { id: string; nodes: { target: string[] }[] }[] }> } }).axe;
      return (await axe.run('.af-overview')).violations.map((each) => [each.id, each.nodes.map((node) => node.target)]);
    });
    expect(found).toEqual([]);
  }
  // What the pictures' fills say is in words too.
  await expect(overview(page)).toContainText(/Never reviewed: G1, /);
  await page.setViewportSize({ width: 720, height: 700 });
  await expect.poll(() => overview(page).evaluate((each) => each.scrollWidth - each.clientWidth)).toBeLessThanOrEqual(0);
});

test('on a projector, 1280 px wide with every panel open, each of the example’s pictures is whole', async ({ page }) => {
  await opened(page);
  await page.setViewportSize({ width: 1280, height: 720 });
  await choice(page, 'Overview').click();
  await expect(pictures(page)).toHaveCount(3);
  const cut = () => pictures(page).evaluateAll((all) => all.map((picture) => picture.clientWidth - picture.parentElement!.clientWidth));
  await expect.poll(cut).toEqual([0, 0, 0]);
});

test('an element or a module shown already brings the diagram back too, over a contract table as well', async ({ page }) => {
  await opened(page, 'contract-table.sacm.xmi');
  await page.getByRole('tree', { name: 'Case Explorer' }).getByRole('treeitem', { name: /^VehicleContract/ }).click();
  await expect.poll(async () => (await hook(page)).diagram?.package).toBe('contract_vehicle');
  await page.getByTestId('contract-form').getByRole('radio', { name: 'Table' }).check();
  await expect(page.getByTestId('contract-table')).toBeVisible();
  await choice(page, 'Overview').check();
  await overview(page).getByRole('button', { name: 'VehicleContract' }).click();
  await expect(overview(page)).toHaveCount(0);
  await expect(page.getByTestId('contract-table')).toHaveCount(0);
  await expect(page.locator('.af-canvas-host')).toBeFocused();
  // The module shown, chosen again in the Case Explorer.
  await choice(page, 'Overview').check();
  await page.getByRole('tree', { name: 'Case Explorer' }).getByRole('treeitem', { name: /^VehicleContract/ }).click();
  await expect(overview(page)).toHaveCount(0);
});

test('choosing where an element moves uncovers the diagram', async ({ page }) => {
  await opened(page);
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /G9/ }).click();
  await choice(page, 'Overview').check();
  await page.getByRole('menuitem', { name: 'Element', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Move…', exact: true }).click();
  await expect(overview(page)).toHaveCount(0);
});

test('a large case is a table of modules that open into their claims, and a small claim into its picture', async ({ page }) => {
  await opened(page, 'modular-large.sacm.xmi');
  await choice(page, 'Overview').check();
  await expect(overview(page)).toHaveAttribute('data-form', 'table');
  const table = overview(page).getByRole('table', { name: 'The modules' });
  await expect(pictures(page)).toHaveCount(0);
  const rows = await table.getByRole('row').count();
  const toggles = table.getByRole('button', { expanded: false });
  // Opened one by one until a picture is small enough to show.
  for (let at = 0; at < 6 && (await pictures(page).count()) === 0; at += 1) {
    const depth = await table.locator('tr[data-depth]').evaluateAll((each) => Math.max(...each.map((row) => Number(row.getAttribute('data-depth')))));
    await table.locator(`tr[data-depth="${depth}"]`).getByRole('button', { expanded: false }).first().press('Enter');
    await expect(toggles.first()).toBeVisible();
    await page.waitForTimeout(wait(300));
  }
  expect(await table.getByRole('row').count()).toBeGreaterThan(rows);
  await expect(pictures(page)).toHaveCount(1);
  await table.getByRole('button', { name: /^Show (in the diagram|the module)$/ }).click();
  await expect(overview(page)).toHaveCount(0);
});

test('with little height left, the table of modules is whole and the overview scrolls to its end', async ({ page }) => {
  await page.addInitScript(() =>
    localStorage.setItem('assurance-forge.workspace.v3', JSON.stringify({ open: { start: true, end: true, bottom: true }, size: {} })),
  );
  await opened(page, 'modular-large.sacm.xmi');
  await choice(page, 'Overview').check();
  const table = overview(page).getByRole('table', { name: 'The modules' });
  await expect(table).toBeVisible();
  // The bottom panel, as high as it goes (#2001).
  await page.setViewportSize({ width: 1440, height: 800 });
  const edge = page.getByRole('separator', { name: /^Resize problems/ });
  await edge.focus();
  await page.keyboard.press('End');
  await expect.poll(() => overview(page).evaluate((each) => each.scrollHeight - each.clientHeight)).toBeGreaterThan(0);
  // No scrollbar of its own, up or down.
  await expect.poll(() => table.evaluate((each) => each.parentElement!.clientHeight - each.offsetHeight)).toBeGreaterThanOrEqual(0);
  await overview(page).evaluate((each) => each.scrollTo(0, each.scrollHeight));
  await expect(table.getByRole('row').last()).toBeInViewport({ ratio: 0.9 });
});
