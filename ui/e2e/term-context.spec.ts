// A term of the glossary added as context (milestone 3, step 1, G5; L6, L7;
// T4 and W44 of docs/standards/sacm-gsn-mapping.md): Element Properties
// offers Add as Context for each term a statement uses; the Context is drawn
// with the term's name and definition while it has none of its own, each
// text on its own; the node stays selected, the Context shown and the focus
// on its link.

import { expect, test, type Page } from '@playwright/test';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const row = (page: Page, term: string) => page.getByTestId('element-terms').locator(`[data-term="${term}"]`);

async function opened(page: Page, query = '') {
  await page.goto(`/?sample=terms.sacm.xmi${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** The middle of `id`'s identifier, on the page. */
async function onIdentifier(page: Page, id: string) {
  const box = (await canvas(page).boundingBox())!;
  const { diagram, viewport } = await hook(page);
  const node = diagram!.diagram.nodes.find((each) => each.id === id)!;
  const line = node.text.find((each) => each.role === 'identifier')!;
  const x = line.x + line.width / 2;
  const y = line.baseline - line.size / 3;
  return { x: box.x + x * viewport!.scale + viewport!.offsetX, y: box.y + y * viewport!.scale + viewport!.offsetY };
}

async function select(page: Page, id: string) {
  const point = await onIdentifier(page, id);
  await page.mouse.click(point.x, point.y);
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
}

/** The drawn text of the node `id`, line by line, or null when it is not drawn. */
async function drawn(page: Page, id: string) {
  const node = (await hook(page)).diagram!.diagram.nodes.find((each) => each.id === id);
  return node ? node.text.map((line) => line.text).join(' ') : null;
}

/** Whether the node `id` is wholly on the canvas. */
async function inView(page: Page, id: string) {
  const box = (await canvas(page).boundingBox())!;
  const { diagram, viewport } = await hook(page);
  const node = diagram!.diagram.nodes.find((each) => each.id === id)!;
  const left = node.bounds.x * viewport!.scale + viewport!.offsetX;
  const top = node.bounds.y * viewport!.scale + viewport!.offsetY;
  return left >= 0 && top >= 0 && left + node.bounds.width * viewport!.scale <= box.width && top + node.bounds.height * viewport!.scale <= box.height;
}

test('a term is added as context of its node, which stays selected, the Context shown and focused', async ({ page }) => {
  await opened(page);
  await select(page, 'G1');
  const odd = row(page, 'term_odd');
  const add = odd.getByTestId('term-add-context');
  await expect(add).toHaveText('Add as Context');
  // Its name is its words (WCAG 2.5.3, #1215), and the term, beside it, describes it.
  await expect(add).toHaveAccessibleName('Add as Context');
  await expect(add).toHaveAccessibleDescription('ODD');
  await add.click();

  await expect(status(page)).toHaveText('Context C2 added.');
  const state = await hook(page);
  expect(state.revision).toBe(2);
  // The node it was asked for stays selected; the Context is in view.
  expect(state.selected).toBe('G1');
  const context = state.diagram!.diagram.nodes.find((node) => node.text.some((line) => line.text === 'C2'))!;
  expect(context.kind).toBe('context');
  expect(await drawn(page, context.id)).toMatch(/^C2 Operational design domain The conditions under which the system is designed to operate\.?/);
  expect(await inView(page, context.id)).toBe(true);
  // The button is now the Context's link, and has the focus.
  const link = odd.getByTestId('term-context');
  await expect(link).toHaveText('Context C2');
  await expect(link).toBeFocused();
  await expect(odd.getByTestId('term-add-context')).toHaveCount(0);
  // The other term is still offered.
  await expect(row(page, 'term_safety_case').getByTestId('term-add-context')).toBeVisible();

  // One undo step: the Context goes, and the button comes back.
  await page.keyboard.press('Control+z');
  await expect.poll(async () => (await hook(page))?.revision).toBe(3);
  expect(await drawn(page, context.id)).toBeNull();
  await expect(odd.getByTestId('term-add-context')).toBeVisible();
});

test('a term context shows the term in its properties, and a text of its own wins, each on its own', async ({ page }) => {
  await opened(page);
  // The sample's own: C1, of the hazard, on G2.
  await select(page, 'G2');
  const hazard = row(page, 'term_hazard');
  await expect(hazard.getByTestId('term-add-context')).toHaveCount(0);
  await expect(hazard.getByTestId('term-context')).toHaveAccessibleName('Context C1');
  await expect(hazard.getByTestId('term-context')).toHaveAccessibleDescription('hazard');
  await hazard.getByTestId('term-context').click();
  await expect.poll(async () => (await hook(page)).selected).toBe('C1');

  // Its own name and description are empty; the fields show the term's.
  await expect(page.getByTestId('element-term')).toContainText('Hazard');
  const name = page.getByTestId('element-name');
  const statement = page.getByTestId('element-statement');
  await expect(name).toHaveValue('');
  await expect(name).toHaveAttribute('placeholder', 'Hazard');
  await expect(statement).toHaveValue('');
  await expect(statement).toHaveAttribute('placeholder', 'A potential source of harm.');
  expect(await drawn(page, 'C1')).toBe('C1 Hazard A potential source of harm.');
  // The hint under them keeps to the fields' columns: the label column stays
  // the property grids' 7rem (#1408), so each field, inside the panel, is
  // wider than it.
  const panel = (await page.getByTestId('element-properties').boundingBox())!;
  for (const field of [page.getByTestId('element-identifier'), name, statement]) {
    const box = (await field.boundingBox())!;
    expect(box.x + box.width).toBeLessThanOrEqual(panel.x + panel.width + 1);
    expect(box.width).toBeGreaterThan(112);
  }

  // A name of its own: drawn, and the definition still the term's.
  await name.fill('Hazards of the site');
  await name.press('Enter');
  await expect(status(page)).toHaveText('Name changed.');
  // The diagram of the new revision may come after the status says so.
  await expect.poll(() => drawn(page, 'C1')).toBe('C1 Hazards of the site A potential source of harm.');
  // Emptied again: the term's name is back.
  await name.fill('');
  await name.press('Enter');
  await expect.poll(() => drawn(page, 'C1')).toBe('C1 Hazard A potential source of harm.');

  // The Term row opens the term in the Glossary tab.
  await page.getByTestId('element-term').getByRole('button', { name: 'Hazard' }).click();
  await expect(page.getByRole('tab', { name: /Glossary/ })).toHaveAttribute('aria-selected', 'true');
});

test('a leaf offers no term as context, and the keyboard adds one', async ({ page }) => {
  await opened(page);
  // A Context is a leaf: its statement uses a term, and nothing is offered.
  await select(page, 'C1');
  const statement = page.getByTestId('element-statement');
  await statement.fill('Every hazard of the site.');
  await statement.press('Control+Enter');
  await expect(status(page)).toHaveText('Description changed.');
  await expect(row(page, 'term_hazard')).toBeVisible();
  await expect(page.getByTestId('term-add-context')).toHaveCount(0);

  // G3's statement is the term ODD (L8): Tab reaches the button, Enter adds it.
  await select(page, 'G3');
  const add = row(page, 'term_odd').getByTestId('term-add-context');
  await row(page, 'term_odd').locator('dt .datum-reference').focus();
  await page.keyboard.press('Tab');
  await expect(add).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(status(page)).toHaveText('Context C2 added.');
  await expect(row(page, 'term_odd').getByTestId('term-context')).toBeFocused();
  expect((await hook(page)).selected).toBe('G3');
});

test('in Japanese, the button, the link and the definition drawn are in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja');
  await select(page, 'G1');
  const add = row(page, 'term_odd').getByTestId('term-add-context');
  await expect(add).toHaveText('コンテキストとして追加');
  await expect(add).toHaveAccessibleName('コンテキストとして追加');
  await expect(add).toHaveAccessibleDescription('ODD');
  await add.click();
  await expect(row(page, 'term_odd').getByTestId('term-context')).toHaveText('コンテキスト C2');
  const context = (await hook(page)).diagram!.diagram.nodes.find((node) => node.text.some((line) => line.text === 'C2'))!;
  // Wrapped where Japanese wraps: the start of the definition, on its first line.
  expect(await drawn(page, context.id)).toContain('システムが動作');
});

for (const ja of [false, true]) {
  test(`the Glossary adds a term G3 does not use, once, and Undo makes it available again (${ja ? 'ja' : 'en'})`, async ({ page }) => {
    await opened(page, ja ? '&lang=ja' : '');
    await select(page, 'G3');
    await expect(row(page, 'term_odd')).toBeVisible();
    await expect(row(page, 'term_safety')).toHaveCount(0);
    await page.getByRole('button', { name: ja ? '用語集' : 'Glossary', exact: true }).click();
    await page.getByTestId('glossary-list').locator('[data-value="t:term_safety"]').click();
    const add = page.getByTestId('glossary-add-context');
    await expect(add).toHaveAccessibleName(ja ? 'G3 のコンテキストとして追加' : 'Add as Context of G3');
    await add.focus();
    await page.keyboard.press('Enter');
    await expect.poll(async () => (await hook(page)).revision).toBe(2);
    await expect(add).toBeDisabled();
    await expect(add).toBeFocused();
    expect((await hook(page)).selected).toBe('G3');
    await page.keyboard.press('Control+z');
    await expect.poll(async () => (await hook(page)).revision).toBe(3);
    await expect(add).toBeEnabled();
  });
}
