// The Assurance Overview (#1488): what is to be resolved, what is not
// finished and how much is reviewed with SCCG, each by itself, over
// pictures of the argument; an element chosen in it is shown in the
// diagram. The agent is the scripted one of `?agents=fake`, whose calls go
// to the core itself.

import { expect, test, type Page } from '@playwright/test';
import { createRequire } from 'node:module';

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
  await expect(group(page, 'Reviewed with SCCG')).toContainText('0 of 52 reviewed');
  await expect(group(page, 'Reviewed with SCCG')).toContainText('52 never reviewed');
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
  await expect(reviewed).toContainText('0 of 52 reviewed');
  await review(page, 'G1');
  await expect(reviewed).toContainText('1 of 52 reviewed');
  await review(page, 'G2', 1);
  await expect(reviewed).toContainText('1 of 52 reviewed');
  await expect(reviewed).toContainText('1 partly reviewed, 50 never reviewed');
  // The review filed takes the user nowhere.
  await expect(overview(page)).toBeVisible();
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
  await group(page, 'Reviewed with SCCG').getByRole('button', { name: 'Ask an agent to review…' }).click();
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
  await page.setViewportSize({ width: 720, height: 700 });
  await expect.poll(() => overview(page).evaluate((each) => each.scrollWidth - each.clientWidth)).toBeLessThanOrEqual(0);
});
