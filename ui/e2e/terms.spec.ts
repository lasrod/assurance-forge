// Terms on the canvas and in Element Properties (milestone 3, step 1, G4;
// L5, L6; docs/spikes/term-canvas.md): the canvas underlines each use of a
// term, pointing at one shows its definition after 300 ms, and a click opens
// it in the Glossary tab; Element Properties lists the terms a statement
// uses, each opening the term.

import { expect, test, type Page } from '@playwright/test';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const definition = (page: Page) => page.getByTestId('term-definition');
const terms = (page: Page) => page.getByTestId('element-terms');

async function opened(page: Page, query = '') {
  await page.goto(`/?sample=terms.sacm.xmi${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** A point of the canvas, in diagram units, on the page. */
async function onPage(page: Page, x: number, y: number) {
  const box = (await canvas(page).boundingBox())!;
  const view = (await hook(page)).viewport!;
  return { x: box.x + x * view.scale + view.offsetX, y: box.y + y * view.scale + view.offsetY };
}

/** The middle of `id`'s identifier: on the node, and on no term. */
async function onIdentifier(page: Page, id: string) {
  const node = (await hook(page)).diagram!.diagram.nodes.find((each) => each.id === id)!;
  const line = node.text.find((each) => each.role === 'identifier')!;
  return onPage(page, line.x + line.width / 2, line.baseline - line.size / 3);
}

/** The middle of the `index`th mark of the term `term` on `id`. */
async function onTerm(page: Page, id: string, term: string, index = 0) {
  const node = (await hook(page)).diagram!.diagram.nodes.find((each) => each.id === id)!;
  const mark = node.terms.filter((each) => each.term === term)[index];
  if (!mark) throw new Error(`no mark of ${term} on ${id}`);
  return onPage(page, mark.x + mark.width / 2, mark.baseline - mark.size / 3);
}

/**
 * Moves the pointer to `point` and answers how long after the canvas last
 * saw it move the definition showed `text`, timed in the page, so that a
 * slow test run does not count.
 */
async function shownAfter(page: Page, point: { x: number; y: number }, text: string) {
  await page.evaluate((text) => {
    const times = window as unknown as { moved: number; shown: number | null };
    times.shown = null;
    document.querySelector('canvas.af-canvas')!.addEventListener('pointermove', () => (times.moved = performance.now()));
    const watch = new MutationObserver(() => {
      if (document.querySelector('[data-testid="term-definition"]')?.textContent !== text) return;
      times.shown = performance.now();
      watch.disconnect();
    });
    watch.observe(document.body, { childList: true, subtree: true, characterData: true });
  }, text);
  await page.mouse.move(point.x, point.y);
  await expect(definition(page)).toHaveText(text);
  return page.evaluate(() => {
    const times = window as unknown as { moved: number; shown: number };
    return times.shown - times.moved;
  });
}

async function select(page: Page, id: string) {
  const point = await onIdentifier(page, id);
  await page.mouse.click(point.x, point.y);
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
}

test('Element Properties lists the terms a statement uses, each once, with its definition', async ({ page }) => {
  await opened(page);
  // "Hazard analysis found every hazard, and each hazard is controlled to
  // ISO 26262.": hazard twice, and not "Hazard" (L3).
  await select(page, 'G2');
  const entries = terms(page).locator('.af-term');
  await expect(entries).toHaveCount(2);
  await expect(entries.nth(0).locator('dt')).toHaveText(/^hazard\s*Hazard$/);
  await expect(entries.nth(0).locator('.af-term-definition')).toHaveText('A potential source of harm.');
  // An expression with no name and no definition says so.
  await expect(entries.nth(1).locator('dt')).toHaveText('ISO 26262');
  await expect(entries.nth(1).locator('.af-term-definition')).toHaveText('No definition');
  // G1 uses "safety case" and ODD, not ODD in ODDS.
  await select(page, 'G1');
  await expect(terms(page).locator('dt .datum-reference')).toHaveText(['safety case', 'ODD']);
});

test('a statement that uses no term has no list, and nor does a case with no terms', async ({ page }) => {
  await opened(page);
  // The statement edited to use none, then taken back.
  await select(page, 'G2');
  const statement = page.getByTestId('element-statement');
  await statement.fill('Every risk is controlled.');
  await statement.press(process.platform === 'darwin' ? 'Meta+Enter' : 'Control+Enter');
  // No standing sentence: the section is not shown (EP15).
  await expect(page.getByTestId('element-terms')).toHaveCount(0);
  await expect(page.getByTestId('element-properties')).not.toContainText('Terms in the description');
  await page.getByRole('menuitem', { name: 'Edit', exact: true }).click();
  await page.getByRole('menu', { name: 'Edit' }).getByRole('menuitem', { name: 'Undo' }).click();
  await expect(terms(page).locator('.af-term')).toHaveCount(2);

  await page.goto('/?sample=sacm_example_core_argument.sacm.xmi');
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  await select(page, 'cl_top');
  await expect(page.getByTestId('element-properties')).toBeVisible();
  await expect(page.getByText('Terms in the description')).toHaveCount(0);
});

test('a term in the list opens it in the Glossary tab, its package opened, the focus on it', async ({ page }) => {
  await opened(page);
  // The Glossary tab open, the term's package closed.
  await page.getByRole('button', { name: 'Glossary', exact: true }).click();
  const core = page.getByTestId('glossary-list').getByRole('treeitem', { name: /^CoreTerms/ });
  await core.click();
  await page.keyboard.press('ArrowLeft');
  await expect(page.getByTestId('glossary-list').getByRole('treeitem', { name: /^Hazard/i })).toHaveCount(0);

  await select(page, 'G2');
  await terms(page).getByRole('button', { name: 'hazard', exact: true }).focus();
  await page.keyboard.press('Enter');
  const row = page.getByTestId('glossary-list').getByRole('treeitem', { name: /^Hazard/i });
  await expect(row).toHaveAttribute('aria-selected', 'true');
  await expect(row).toBeFocused();
  await expect(page.getByTestId('glossary-text')).toHaveValue('hazard');
});

test('pointing at a term shows its definition after 300 ms, until the pointer leaves it', async ({ page }) => {
  await opened(page);
  const odd = await onTerm(page, 'G1', 'term_odd');
  // Not at once: after 300 ms.
  expect(await shownAfter(page, odd, 'The conditions under which the system is designed to operate.')).toBeGreaterThanOrEqual(290);
  await expect(definition(page)).toHaveAttribute('role', 'tooltip');
  await expect.poll(async () => (await hook(page)).selected).toBeNull();

  // It stays while the pointer is on it.
  const tip = (await definition(page).boundingBox())!;
  await page.mouse.move(odd.x, tip.y + 2, { steps: 4 });
  await page.mouse.move(tip.x + tip.width / 2, tip.y + tip.height / 2, { steps: 2 });
  await page.waitForTimeout(400);
  await expect(definition(page)).toBeVisible();

  // Off it and off the term, it closes.
  const away = await onIdentifier(page, 'G2');
  await page.mouse.move(away.x, away.y, { steps: 4 });
  await expect(definition(page)).toHaveCount(0);

  // Escape closes it and leaves the selection as it was.
  await select(page, 'G2');
  const hazard = await onTerm(page, 'G2', 'term_hazard');
  await page.mouse.move(hazard.x, hazard.y);
  await expect(definition(page)).toHaveText('A potential source of harm.');
  await page.keyboard.press('Escape');
  await expect(definition(page)).toHaveCount(0);
  expect((await hook(page)).selected).toBe('G2');
});

test('a term with no definition says so, and the next term shows at once', async ({ page }) => {
  await opened(page);
  const iso = await onTerm(page, 'G2', 'expr_iso26262');
  await page.mouse.move(iso.x, iso.y);
  await expect(definition(page)).toHaveText('No definition');
  // From one term straight to another: no wait.
  const hazard = await onTerm(page, 'G2', 'term_hazard');
  expect(await shownAfter(page, hazard, 'A potential source of harm.')).toBeLessThan(150);
});

test('a click on a term selects its node and opens the term, the focus staying on the canvas', async ({ page }) => {
  await opened(page);
  const odd = await onTerm(page, 'G1', 'term_odd');
  await page.mouse.move(odd.x, odd.y);
  await expect(definition(page)).toBeVisible();
  await page.mouse.click(odd.x, odd.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('G1');
  // The bottom dock was closed: the Glossary tab opens, with the term.
  const row = page.getByTestId('glossary-list').getByRole('treeitem', { name: /^ODD/ });
  await expect(row).toHaveAttribute('aria-selected', 'true');
  await expect(page.locator('.af-canvas-host')).toBeFocused();
  // The dock opening moved the view: once the pointer has left the term and
  // come back to where it is now, the definition shows again.
  const off = await onIdentifier(page, 'G2');
  await page.mouse.move(off.x, off.y, { steps: 3 });
  const moved = await onTerm(page, 'G1', 'term_odd');
  await page.mouse.move(moved.x, moved.y, { steps: 3 });
  await expect(definition(page)).toHaveText('The conditions under which the system is designed to operate.');
  // With the dock open, the view stays: the definition of a term clicked
  // does not show again while the pointer rests on it.
  const hazard = await onTerm(page, 'G2', 'term_hazard');
  await page.mouse.move(hazard.x, hazard.y);
  await expect(definition(page)).toBeVisible();
  await page.mouse.click(hazard.x, hazard.y);
  await expect(page.getByTestId('glossary-list').getByRole('treeitem', { name: /^Hazard/i })).toHaveAttribute('aria-selected', 'true');
  await page.mouse.move(hazard.x + 1, hazard.y);
  await page.waitForTimeout(500);
  await expect(definition(page)).toHaveCount(0);

  // With Ctrl or ⌘ the click is the node's, and opens nothing.
  await page.getByTestId('glossary-list').getByRole('treeitem', { name: /^Safety case/i }).click();
  const g2 = await onTerm(page, 'G2', 'term_hazard');
  const modifier = process.platform === 'darwin' ? 'Meta' : 'Control';
  await page.keyboard.down(modifier);
  await page.mouse.click(g2.x, g2.y);
  await page.keyboard.up(modifier);
  await expect.poll(async () => (await hook(page)).selected).toBe('G2');
  await expect(page.getByTestId('glossary-list').getByRole('treeitem', { name: /^Safety case/i })).toHaveAttribute('aria-selected', 'true');
});

test('far out, where only identifiers are drawn, a term shows nothing', async ({ page }) => {
  await opened(page);
  const before = await onTerm(page, 'G1', 'term_odd');
  // Zoom out about the term until only identifiers are drawn.
  await page.mouse.move(before.x, before.y);
  await page.keyboard.down('Control');
  for (let i = 0; i < 4; i++) await page.mouse.wheel(0, 50);
  await page.keyboard.up('Control');
  await expect.poll(async () => (await hook(page)).viewport!.scale).toBeLessThan(0.45);
  const odd = await onTerm(page, 'G1', 'term_odd');
  await page.mouse.move(odd.x + 1, odd.y);
  await page.mouse.move(odd.x, odd.y);
  await page.waitForTimeout(500);
  await expect(definition(page)).toHaveCount(0);
});

test('in Japanese, the list and the definition are in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja');
  await select(page, 'G2');
  await expect(page.getByText('説明に使われている用語')).toBeVisible();
  await expect(terms(page).locator('dt .datum-reference')).toHaveText(['危険源']);
  await expect(terms(page).locator('.af-term-definition')).toHaveText(['危害を引き起こす潜在的な源。']);
  const kiken = await onTerm(page, 'G2', 'term_kiken');
  await page.mouse.move(kiken.x, kiken.y);
  await expect(definition(page)).toHaveText('危害を引き起こす潜在的な源。');
});

test('Escape in a field closes the definition and still puts back the field', async ({ page }) => {
  await opened(page);
  await select(page, 'G2');
  const statement = page.getByTestId('element-statement');
  const before = await statement.inputValue();
  await statement.fill('A draft not applied.');
  const hazard = await onTerm(page, 'G2', 'term_hazard');
  await page.mouse.move(hazard.x, hazard.y);
  await expect(definition(page)).toBeVisible();
  await expect(statement).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(definition(page)).toHaveCount(0);
  await expect(statement).toHaveValue(before);
});

test('a term opened from the list is not opened again when the Glossary tab is shown again', async ({ page }) => {
  await opened(page);
  await select(page, 'G2');
  await terms(page).getByRole('button', { name: 'hazard', exact: true }).click();
  const row = page.getByTestId('glossary-list').getByRole('treeitem', { name: /^Hazard/i });
  await expect(row).toBeFocused();
  // Another term chosen, the Problems tab shown, then the Glossary again.
  await page.getByTestId('glossary-list').getByRole('treeitem', { name: /^Safety case/i }).click();
  await page.getByRole('tab', { name: /^Problems/ }).click();
  await page.getByRole('tab', { name: 'Glossary' }).click();
  await expect(page.getByTestId('glossary-list').getByRole('treeitem', { name: /^Safety case/i })).toHaveAttribute('aria-selected', 'true');
  await expect(row).not.toBeFocused();
  await expect(page.getByRole('tab', { name: 'Glossary' })).toBeFocused();
});

test.describe('by touch', () => {
  test.use({ hasTouch: true });

  test('a tap beside a term opens it, and one farther off selects the element (#1587)', async ({ page }) => {
    await opened(page);
    const odd = await onTerm(page, 'G1', 'term_odd');
    // A finger's width above the line's middle: outside the line itself.
    const above = 16;
    await page.touchscreen.tap(odd.x, odd.y - above);
    await expect(page.getByTestId('glossary-text')).toHaveValue('ODD');
    await expect.poll(async () => (await hook(page)).selected).toBe('G1');
    const id = await onIdentifier(page, 'G2');
    await page.touchscreen.tap(id.x, id.y);
    await expect.poll(async () => (await hook(page)).selected).toBe('G2');
    await expect(page.getByTestId('glossary-text')).toHaveValue('ODD');
  });
});

test('in the module view, a term of a module’s description is underlined, shows its definition and opens in the Glossary', async ({ page }) => {
  // The example opens on its modules (#1586): "Why the FMEA can be relied on."
  await page.goto('/?sample=assurance-forge-braking-example.sacm.xmi');
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  const marked = (await hook(page)).diagram!.diagram.nodes.filter((node) => node.terms.length > 0);
  expect(marked).toHaveLength(1);
  const at = await onTerm(page, marked[0]!.id, 'term_fmea');
  await page.mouse.move(at.x, at.y);
  await expect(definition(page)).toContainText('An analysis of how each part can fail');
  await page.mouse.click(at.x, at.y);
  await expect(page.getByTestId('glossary-text')).toHaveValue('FMEA');
  await expect(page.getByTestId('glossary-name')).toHaveValue('Failure mode and effects analysis');
});
