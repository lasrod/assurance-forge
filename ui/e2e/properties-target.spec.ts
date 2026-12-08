// Element Properties changes the element it shows, and only once it shows the
// one selected (#737). In a build that holds the core's worker in every
// derived read (`slowChecks`), as a long check holds the core, the details of
// a node just picked come late: until they do, the panel still shows the node
// selected before, and nothing in it can be typed in or clicked, so nothing
// typed for the node picked goes to the one left.

import { expect, test, type Page } from '@playwright/test';

// Each derived read holds the core this long.
const SLOW = 1000;
const SAMPLE = 'sacm_example_core_argument.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const revision = async (page: Page) => (await hook(page))?.revision;
const row = (page: Page, identifier: string) =>
  page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: new RegExp(`\\b${identifier}\\b`) });
const sent = (page: Page) => page.evaluate(() => (window.__assuranceForgeSent ?? []).map((call) => `${call.lane}:${call.method}`));

/** Every read the page shows is of the revision on screen. */
async function settled(page: Page, at: number) {
  await expect
    .poll(() => page.evaluate(() => window.__assuranceForgeReads ?? null), { timeout: 20 * SLOW })
    .toMatchObject({ problems: at, evidence: null, glossary: at, termUses: at });
}

/** A node's centre on the page, from the diagram as drawn. */
async function nodeCentre(page: Page, id: string) {
  const box = (await page.locator('canvas.af-canvas').boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
  const view = state.viewport!;
  return {
    x: box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX,
    y: box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY,
  };
}

/**
 * The core sample, slowed, with cl_sub_2 selected and renamed First: the
 * checks of revision 2 are being made, the first of them sent, so the
 * details of a node picked now wait behind it.
 */
async function checking(page: Page) {
  await page.goto(`/?sample=${SAMPLE}&slowChecks=${SLOW}`);
  await expect.poll(() => revision(page), { timeout: 20 * SLOW }).toBe(1);
  await settled(page, 1);
  await row(page, 'cl_sub_2').click();
  await expect(page.getByTestId('element-identifier')).toHaveValue('cl_sub_2');
  await page.evaluate(() => {
    window.__assuranceForgeSent = [];
  });
  const name = page.getByTestId('element-name');
  await name.fill('First');
  await name.press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect.poll(() => sent(page), { intervals: [10] }).toContain('second:problems');
}

/** Types `name` into Element Properties' name at once, and applies it. */
async function rename(page: Page, name: string) {
  const field = page.getByTestId('element-name');
  await field.fill(name);
  await field.press('Enter');
}

/** Both names once every read is of revision `at`: the navigator's rows. */
async function names(page: Page, at: number) {
  await expect.poll(() => revision(page), { timeout: 20 * SLOW }).toBe(at);
  await settled(page, at);
  await expect(row(page, 'cl_sub_2')).toContainText('First');
  await expect(row(page, 'cl_sub_1')).toContainText('Second');
}

test('a name typed at once after a node is picked in the navigator goes to that node, not to the one shown before it', async ({ page }) => {
  await checking(page);
  await row(page, 'cl_sub_1').click();
  await expect.poll(async () => (await hook(page)).selected).toBe('cl_sub_1');
  await rename(page, 'Second');
  await names(page, 3);
  // The name typed is the node picked's, and the panel shows it.
  await expect(page.getByTestId('element-identifier')).toHaveValue('cl_sub_1');
  await expect(page.getByTestId('element-name')).toHaveValue('Second');
});

test('a name typed at once after a node is picked on the diagram goes to that node', async ({ page }) => {
  await checking(page);
  const point = await nodeCentre(page, 'cl_sub_1');
  await page.mouse.click(point.x, point.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('cl_sub_1');
  await rename(page, 'Second');
  await names(page, 3);
});

test('until the details of the node picked are shown, the panel showing the node before it is read-only and its undeveloped mark cannot be changed', async ({ page }) => {
  await checking(page);
  await row(page, 'cl_sub_1').click();
  // cl_sub_2's details, still shown: nothing in them can be changed.
  const properties = page.getByTestId('element-properties');
  await expect(page.getByTestId('element-identifier')).toHaveValue('cl_sub_2');
  await expect(properties).toHaveAttribute('aria-busy', 'true');
  for (const field of ['element-identifier', 'element-name', 'element-statement']) await expect(page.getByTestId(field)).not.toBeEditable();
  // Its stale undeveloped mark, which None would clear: the click does nothing.
  const support = page.getByTestId('element-support');
  await expect(support.getByRole('radio', { name: 'Undeveloped' })).toBeChecked();
  await support.getByRole('radio', { name: 'None' }).click({ force: true });
  // Once cl_sub_1's details come, they are shown and can be changed.
  await expect(page.getByTestId('element-identifier')).toHaveValue('cl_sub_1', { timeout: 20 * SLOW });
  await expect(properties).not.toHaveAttribute('aria-busy');
  await expect(page.getByTestId('element-name')).toBeEditable();
  await settled(page, 2);
  expect(await revision(page)).toBe(2);
  await row(page, 'cl_sub_2').click();
  await expect(page.getByTestId('element-identifier')).toHaveValue('cl_sub_2', { timeout: 20 * SLOW });
  await expect(page.getByTestId('element-type')).toHaveText('Goal, undeveloped');
});

test('a name typed and not yet applied when another node is selected, before the field is left, is applied once to its own node', async ({ page }) => {
  await checking(page);
  const name = page.getByTestId('element-name');
  await name.fill('Draft');
  await page.evaluate(() => {
    window.__assuranceForgeSent = [];
  });
  // A press on the diagram that keeps the focus where it is: the node is
  // selected while the field still has it, and the panel waits.
  await page.locator('canvas.af-canvas').evaluate((canvas) => canvas.addEventListener('mousedown', (event) => event.preventDefault()));
  // Whether the panel was waiting when the field lost the focus.
  await name.evaluate((field) =>
    field.addEventListener('blur', () => {
      (window as unknown as { blurredWaiting: boolean }).blurredWaiting = document.querySelector('[data-testid="element-properties"]')!.hasAttribute('aria-busy');
    }),
  );
  const point = await nodeCentre(page, 'cl_sub_1');
  await page.mouse.click(point.x, point.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('cl_sub_1');
  await expect(page.getByTestId('element-identifier')).toHaveValue('cl_sub_1', { timeout: 20 * SLOW });
  expect(await page.evaluate(() => (window as unknown as { blurredWaiting?: boolean }).blurredWaiting ?? null)).toBe(true);
  await expect.poll(() => revision(page), { timeout: 20 * SLOW }).toBe(3);
  await settled(page, 3);
  await expect(row(page, 'cl_sub_2')).toContainText('Draft');
  await expect(row(page, 'cl_sub_1')).not.toContainText('Draft');
  await expect(page.getByTestId('element-name')).not.toHaveValue('Draft');
  expect((await sent(page)).filter((call) => call === 'first:setText')).toHaveLength(1);
});

test('the Guidelines tab files on the node shown only once it is the one selected', async ({ page }) => {
  const dialog = page.getByRole('dialog');
  const file = page.getByTestId('guideline-file');
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=prechecks.sacm.xmi&slowChecks=${SLOW}`);
  await expect.poll(() => revision(page), { timeout: 20 * SLOW }).toBe(1);
  await expect(page.getByTestId('problem-counts')).toHaveText(/\d+ errors?, \d+ warnings?/, { timeout: 20 * SLOW });
  await row(page, 'G3').click();
  await expect(page.getByTestId('element-identifier')).toHaveValue('G3');
  await page.getByRole('button', { name: 'Guidelines', exact: true }).click();
  await page.getByRole('tree', { name: 'Guidelines' }).getByRole('treeitem', { name: /^CL\.1 / }).click();
  await expect(file).toHaveText(/G3$/);
  await page.evaluate(() => {
    window.__assuranceForgeSent = [];
  });
  // The page itself picks G2 as soon as the first check of revision 2 is
  // sent, and tries to file while G3's details are still shown. The core is
  // held only SLOW: in WebKit on CI, Playwright's own round trips (the poll
  // for the revision, the click on G2, the reads of the page between) took
  // longer than that, and G2's details had come before the first look (#913).
  const navigatorTree = await page.getByRole('tree', { name: 'Argument Navigator' }).elementHandle();
  const meanwhile = page.evaluate(
    async ({ tree, wait }) => {
      const frame = () => new Promise((resolve) => requestAnimationFrame(resolve));
      const until = async (what: string, holds: () => boolean) => {
        const end = performance.now() + wait;
        while (!holds()) {
          if (performance.now() > end) throw new Error(`waited ${wait} ms for ${what}`);
          await frame();
        }
      };
      await until('the first check of revision 2', () => window.__assuranceForge?.revision === 2 && (window.__assuranceForgeSent ?? []).some((call) => call.lane === 'second' && call.method === 'problems'));
      // As a click does: the focus leaves the name field for the row.
      const g2 = tree!.querySelector<HTMLElement>('[role=treeitem][data-value="G2"]')!;
      g2.focus();
      g2.click();
      await until('G2 selected', () => window.__assuranceForge?.selected === 'G2');
      const button = document.querySelector<HTMLElement>('[data-testid="guideline-file"]')!;
      const shown = { text: button.textContent, unavailable: button.getAttribute('aria-disabled') };
      button.click();
      await frame();
      await frame();
      return { ...shown, dialogs: document.querySelectorAll('[role=dialog]').length };
    },
    { tree: navigatorTree, wait: 20 * SLOW },
  );
  // Handled now, so that a failure before it is awaited is not unhandled; awaited below.
  meanwhile.catch(() => undefined);
  // A change, so the checks of revision 2 hold the core.
  const name = page.getByTestId('element-name');
  await name.fill('Renamed');
  await name.press('Enter');
  const seen = await meanwhile;
  expect(await revision(page)).toBe(2);
  // G3's details are still shown: filing on G3 is unavailable, and a click does nothing.
  expect(seen.text).toMatch(/G3$/);
  expect(seen.unavailable).toBe('true');
  expect(seen.dialogs).toBe(0);
  // G2's come: it is filed on G2.
  await expect(file).toHaveText(/G2$/, { timeout: 20 * SLOW });
  await expect(dialog).toHaveCount(0);
  await expect(file).not.toHaveAttribute('aria-disabled', 'true');
  await file.click();
  await expect(dialog).toContainText('File a finding on Goal G2');
});
