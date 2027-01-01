// GSN's choice in the pattern editor (pattern plan G5; R37, E14 and W83 to
// W85 of the mapping record): added from a Goal's menu over its support
// lines, drawn as a solid diamond with its label beside it and no
// arrowhead into it, labelled "1 of 3" in Element Properties, and each one
// undo step; in a case only removed.

import { readFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';
import { toPage, zoomInOn } from './canvasPoint';

const SAMPLE = 'pattern-choice.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const revision = async (page: Page) => (await hook(page))?.revision;

/** The fixture opened as it is, a pattern file, or as a case: its root not abstract. */
async function opened(page: Page, asCase = false, edit: (text: string) => string = (text) => text) {
  const text = edit(readFileSync(`../testdata/sacm/${SAMPLE}`, 'utf8'));
  const file = asCase ? text.replace(' isAbstract="true"', '') : text;
  await page.goto('/');
  await page.getByTestId('open-file').setInputFiles({ name: SAMPLE, mimeType: 'application/xml', buffer: Buffer.from(file) });
  await expect.poll(async () => (await page.evaluate(() => window.__assuranceForge))?.revision ?? null).toBe(1);
  await expect.poll(async () => (await page.evaluate(() => window.__assuranceForge!)).viewport?.scale ?? null).not.toBeNull();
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

/** The choices drawn: each one's id, the Goal above it and its label. */
async function choices(page: Page) {
  const { diagram } = await hook(page);
  return diagram!.diagram.nodes
    .filter((node) => node.kind === 'choice')
    .map((node) => ({
      id: node.id,
      shape: node.shape.type,
      above: diagram!.diagram.edges.find((edge) => edge.to === node.id)?.from ?? null,
      arrowhead: diagram!.diagram.edges.find((edge) => edge.to === node.id)?.arrowhead ?? null,
      label: node.decorators.flatMap((decorator) => (decorator.type === 'choiceLabel' ? [decorator.label.text] : []))[0] ?? null,
    }));
}

test('a choice is added below a goal, labelled 1 of 3, drawn as a diamond, and each step undone', async ({ page }, info) => {
  await opened(page);
  expect(await choices(page)).toEqual([{ id: 'Ch1', shape: 'diamond', above: 'G1', arrowhead: 'none', label: '1 of 3' }]);

  // G3's one line goes to evidence: offered, unavailable, with why.
  let menu = await menuOf(page, 'G3');
  await expect(menu.getByRole('menuitem', { name: /Add choice/ })).toHaveAttribute('aria-disabled', 'true');
  await expect(menu.getByRole('menuitem', { name: /Add choice/ })).toContainText('Only Goals can be below it');
  await page.keyboard.press('Escape');
  await expect(menu).toBeHidden();

  // G2 is over G5, G6 and G7: one step makes the choice over them, selected.
  menu = await menuOf(page, 'G2');
  await menu.getByRole('menuitem', { name: 'Add choice' }).click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText('Choice added below G2: its support lines are its alternatives.');
  const added = (await choices(page)).find((choice) => choice.above === 'G2')!;
  expect(added).toMatchObject({ shape: 'diamond', arrowhead: 'none', label: null });
  const { diagram } = await hook(page);
  const below = diagram!.diagram.edges.filter((edge) => edge.from === added.id).map((edge) => [edge.to, edge.arrowhead]);
  expect(below.sort()).toEqual([
    ['G5', 'filled'],
    ['G6', 'filled'],
    ['G7', 'filled'],
  ]);

  // Its label in Element Properties: "1 of 3", the bound 1.
  await expect(page.getByTestId('element-choice-bound')).toContainText('Any number, from one to all');
  const label = page.getByTestId('element-choice-label');
  await expect(label).toHaveValue('');
  await label.fill('1 of 3');
  await label.press('Enter');
  await expect.poll(() => revision(page)).toBe(3);
  await expect.poll(async () => (await choices(page)).find((choice) => choice.id === added.id)?.label).toBe('1 of 3');
  await expect(page.getByTestId('element-choice-bound')).toContainText('1');
  // Its (?) says what the label is.
  await page.getByTestId('element-choice-label-tip').click();
  await expect(page.getByText('"m of n" sets the bound to m')).toBeVisible();
  await page.keyboard.press('Escape');
  await page.screenshot({ path: info.outputPath('choice-diamond-and-properties.png') });
  await canvas(page).screenshot({ path: info.outputPath('choice-diamond.png') });
  await page.getByTestId('element-properties').screenshot({ path: info.outputPath('choice-element-properties.png') });

  // A choice is not moved, connected or removed as a node: Remove choice.
  menu = await menuOf(page, added.id);
  await expect(menu.getByRole('menuitem', { name: 'Move', exact: true })).toHaveCount(0);
  await expect(menu.getByRole('menuitem', { name: 'Connect', exact: true })).toHaveCount(0);
  await expect(menu.getByRole('menuitem', { name: 'Mark as uninstantiated' })).toHaveCount(0);
  await expect(menu.getByRole('menuitem', { name: 'Remove', exact: true })).toHaveCount(0);
  await expect(menu.getByRole('menuitem', { name: 'Remove choice' })).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(menu).toBeHidden();

  // One undo step each: the label, then the choice.
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => revision(page)).toBe(4);
  expect((await choices(page)).find((choice) => choice.id === added.id)?.label).toBeNull();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => revision(page)).toBe(5);
  expect(await choices(page)).toEqual([{ id: 'Ch1', shape: 'diamond', above: 'G1', arrowhead: 'none', label: '1 of 3' }]);
});

test('Add choice is beside the elements a pattern’s Goal adds, and says it needs two Goals until they are there (#1576)', async ({ page }, info) => {
  await opened(page);
  // G5 has nothing under it: offered, unavailable, with what it needs.
  let menu = await menuOf(page, 'G5');
  const add = menu.getByRole('menuitem', { name: /^Add choice/ });
  await expect(add).toHaveAttribute('aria-disabled', 'true');
  await expect(add).toHaveAccessibleDescription('Needs two Goals or more below it');
  // After the elements added, before Add ▸ and the marks.
  const names = (await menu.getByRole('menuitem').allInnerTexts()).map((text) => text.split('\n')[0]!.trim());
  // WebKit's text runs the hidden reason on after the name.
  const at = names.findIndex((name) => name.startsWith('Add choice'));
  expect(names.slice(0, at)).toEqual(['Add Goal', 'Add Strategy', 'Add Solution', 'Add Context']);
  expect(names[at + 1]).toBe('Add');
  expect(names.filter((name) => name.startsWith('Add choice'))).toHaveLength(1);
  await page.screenshot({ path: info.outputPath('add-choice-unavailable.png') });

  for (const count of [1, 2]) {
    if (count === 2) menu = await menuOf(page, 'G5');
    await menu.getByRole('menuitem', { name: 'Add Goal', exact: true }).click();
    await expect.poll(async () => (await hook(page)).diagram!.diagram.edges.filter((edge) => edge.from === 'G5').length).toBe(count);
  }
  // `add` looks in the menu as the page has it now: only opened again here.
  await menuOf(page, 'G5');
  await expect(add).not.toHaveAttribute('aria-disabled', 'true');
  await add.click();
  await expect(status(page)).toHaveText('Choice added below G5: its support lines are its alternatives.');
  expect((await choices(page)).some((choice) => choice.above === 'G5')).toBe(true);
});

test('a choice is removed from its menu or by Delete, its alternatives kept, and undo brings it back', async ({ page }) => {
  await opened(page);
  const menu = await menuOf(page, 'Ch1');
  await menu.getByRole('menuitem', { name: 'Remove choice' }).click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText('Choice removed: its alternatives stay under the Goal.');
  expect(await choices(page)).toEqual([]);
  const { diagram } = await hook(page);
  const under = diagram!.diagram.edges.filter((edge) => edge.from === 'G1').map((edge) => edge.to);
  expect(under.sort()).toEqual(['G2', 'G3', 'G4']);
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => revision(page)).toBe(3);
  expect(await choices(page)).toHaveLength(1);
  // Delete on the selected choice removes it as Remove choice does.
  const point = await nodeCentre(page, 'Ch1');
  await page.mouse.click(point.x, point.y);
  await expect(page.getByTestId('element-choice-label')).toHaveValue('1 of 3');
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('Delete');
  await expect.poll(() => revision(page)).toBe(4);
  await expect(status(page)).toHaveText('Choice removed: its alternatives stay under the Goal.');
  expect(await choices(page)).toEqual([]);
});

test('in a case no choice is added, and one the file has is only removed', async ({ page }) => {
  await opened(page, true);
  let menu = await menuOf(page, 'G2');
  await expect(menu.getByRole('menuitem', { name: /Add choice/ })).toHaveCount(0);
  await page.keyboard.press('Escape');
  await expect(menu).toBeHidden();
  // Its label: shown with Remove label, not typed.
  const point = await nodeCentre(page, 'Ch1');
  await page.mouse.click(point.x, point.y);
  await expect(page.getByTestId('element-choice-label-case')).toContainText('1 of 3');
  await expect(page.getByTestId('element-choice-label')).toHaveCount(0);
  menu = await menuOf(page, 'Ch1');
  await menu.getByRole('menuitem', { name: 'Remove choice' }).click();
  await expect.poll(() => revision(page)).toBe(2);
  expect(await choices(page)).toEqual([]);
});

test('a label held only untagged is the English one (#1307), and emptied it goes with its bound (LG1, W84)', async ({ page }) => {
  await opened(page, false, (text) =>
    text
      .replace('<value lang="en" content="1 of 3" />', '<value content="2 of 3" />')
      .replace('<value content="1" /></content></taggedValue>', '<value content="2" /></content></taggedValue>'),
  );
  const point = await nodeCentre(page, 'Ch1');
  await page.mouse.click(point.x, point.y);
  // The untagged value is read as English: in the English field, not a row read only.
  const label = page.getByTestId('element-choice-label');
  await expect(label).toHaveValue('2 of 3');
  await expect(page.getByTestId('element-choice-label-other')).toHaveCount(0);
  await expect(page.getByTestId('element-choice-label-remove')).toHaveCount(0);
  await expect(page.getByTestId('element-choice-bound')).toContainText('2');
  await expect.poll(() => revision(page)).toBe(1);
  await label.fill('');
  await label.press('Tab');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(label).toHaveValue('');
  await expect(page.getByTestId('element-choice-bound')).toContainText('Any number, from one to all');
});

/** The middle of the line `relationship` draws into `to`, a third of the way along its last segment: clear of a ball near its end. */
async function onLine(page: Page, relationship: string, to: string) {
  const state = await hook(page);
  const edge = state.diagram!.diagram.edges.find((candidate) => candidate.relationship === relationship && candidate.to === to)!;
  const [a, b] = edge.points.slice(-2);
  return toPage(page, { x: a!.x + (b!.x - a!.x) / 3, y: a!.y + (b!.y - a!.y) / 3 });
}

/** The ball the line into `to` carries, as drawn: its kind and its label. */
async function ballInto(page: Page, to: string) {
  const { diagram } = await hook(page);
  const edge = diagram!.diagram.edges.find((candidate) => candidate.to === to && candidate.multiplicity !== null);
  return edge?.multiplicity ? { kind: edge.multiplicity.kind, label: edge.multiplicity.label?.text ?? null } : null;
}

// G5-Q1, decided 13 December 2026 (option a): a ball on the line into a
// choice is the choice's (GSN v3 §2:8.1.6: for each of n items, choose m of
// the alternatives), set from the line's menu, labelled in Element
// Properties of the choice, and removed with None; no triangle is drawn on
// the diamond, and each is one undo step.
test('a ball is set on the line into a choice, labelled, and removed, each one undo step (G5-Q1)', async ({ page }, info) => {
  await opened(page);
  const multiplicity = async () => {
    const at = await onLine(page, 'I1', 'Ch1');
    await page.mouse.click(at.x, at.y, { button: 'right' });
    const menu = page.getByRole('menu').first();
    await expect(menu).toBeVisible();
    await menu.getByRole('menuitem', { name: 'Multiplicity' }).click();
  };
  await multiplicity();
  await expect(page.getByRole('menuitemradio', { name: 'Many (solid ball)' })).not.toHaveAttribute('aria-disabled', 'true');
  await page.getByRole('menuitemradio', { name: 'Many (solid ball)' }).click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText('The line to G1’s choice has a solid ball: many.');
  expect(await ballInto(page, 'Ch1')).toEqual({ kind: 'many', label: null });
  // The diamond carries no uninstantiated triangle (E14).
  const decorators = async () => (await hook(page)).diagram!.diagram.nodes.find((node) => node.id === 'Ch1')!.decorators.map((decorator) => decorator.type);
  expect(await decorators()).not.toContain('uninstantiated');

  // The label, in Element Properties of the choice.
  const point = await nodeCentre(page, 'Ch1');
  await page.mouse.click(point.x, point.y);
  await expect(page.getByTestId('element-multiplicity')).toContainText('Many (solid ball)');
  const label = page.getByTestId('element-multiplicity-label');
  await label.fill('one per hazard');
  await label.press('Enter');
  await expect.poll(() => revision(page)).toBe(3);
  expect(await ballInto(page, 'Ch1')).toEqual({ kind: 'many', label: 'one per hazard' });
  // The choice's own label is untouched.
  expect((await choices(page)).find((choice) => choice.id === 'Ch1')?.label).toBe('1 of 3');
  await canvas(page).screenshot({ path: info.outputPath('ball-before-choice.png') });

  // None takes the ball and its label.
  await multiplicity();
  await page.getByRole('menuitemradio', { name: 'None' }).click();
  await expect.poll(() => revision(page)).toBe(4);
  expect(await ballInto(page, 'Ch1')).toBeNull();
  // The choice's mark, which only its ball needed, goes with it, and the status says so (W91).
  await expect(status(page)).toHaveText('The ball on the line to G1’s choice is removed. Its label is removed. Uninstantiated mark of G1’s choice cleared.');

  // One undo step each.
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => ballInto(page, 'Ch1')).toEqual({ kind: 'many', label: 'one per hazard' });
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => ballInto(page, 'Ch1')).toEqual({ kind: 'many', label: null });
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => ballInto(page, 'Ch1')).toBeNull();
});

test('in a case a ball on the line into a choice is only removed (G5-Q1, W65)', async ({ page }) => {
  await opened(page, true, (text) =>
    text
      .replace('<argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="Ch1">', '<argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="Ch1" isAbstract="true">')
      .replace(
        '<taggedValue xmi:id="tv_Ch1_upper">',
        '<taggedValue xmi:id="tv_Ch1_ball"><key><value content="assuranceForge.gsn.multiplicity" /></key><content><value content="many" /></content></taggedValue><taggedValue xmi:id="tv_Ch1_upper">',
      ),
  );
  expect(await ballInto(page, 'Ch1')).toEqual({ kind: 'many', label: null });
  const at = await onLine(page, 'I1', 'Ch1');
  await page.mouse.click(at.x, at.y, { button: 'right' });
  await page.getByRole('menu').first().getByRole('menuitem', { name: 'Multiplicity' }).click();
  await expect(page.getByRole('menuitemradio', { name: 'Many (solid ball)' })).toHaveCount(0);
  await page.getByRole('menuitemradio', { name: 'None' }).click();
  await expect.poll(() => revision(page)).toBe(2);
  expect(await ballInto(page, 'Ch1')).toBeNull();
  // In a case too the choice's mark goes with its ball, and the status says so (W91).
  await expect(status(page)).toHaveText('The ball on the line to G1’s choice is removed. Uninstantiated mark of G1’s choice cleared.');
});

// Another tool's pattern: a ball on a choice it did not mark (AF-GSN-012).
// A label typed for the ball marks the choice, which is not said or drawn,
// a choice's mark being its ball's (W91); the choice's menu never offers
// the mark.
test('a label on the ball before an unmarked choice says no mark, and the choice offers none (G5-Q1, W91)', async ({ page }) => {
  await opened(page, false, (text) =>
    text.replace(
      '<taggedValue xmi:id="tv_Ch1_upper">',
      '<taggedValue xmi:id="tv_Ch1_ball"><key><value content="assuranceForge.gsn.multiplicity" /></key><content><value content="many" /></content></taggedValue><taggedValue xmi:id="tv_Ch1_upper">',
    ),
  );
  expect(await ballInto(page, 'Ch1')).toEqual({ kind: 'many', label: null });
  const point = await nodeCentre(page, 'Ch1');
  await page.mouse.click(point.x, point.y, { button: 'right' });
  const menu = page.getByRole('menu').first();
  await expect(menu).toBeVisible();
  await expect(menu.getByRole('menuitem', { name: 'Mark as uninstantiated' })).toHaveCount(0);
  await page.keyboard.press('Escape');
  await page.mouse.click(point.x, point.y);
  const label = page.getByTestId('element-multiplicity-label');
  await label.fill('one per hazard');
  await label.press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  expect(await ballInto(page, 'Ch1')).toEqual({ kind: 'many', label: 'one per hazard' });
  await expect(status(page)).toHaveText('Multiplicity label changed.');
});

/** The colour the canvas painted at a diagram point, as [r, g, b]. */
async function paintedAt(page: Page, point: { x: number; y: number }) {
  return canvas(page).evaluate((element: HTMLCanvasElement, at) => {
    const view = window.__assuranceForge!.viewport!;
    const ratio = element.width / element.getBoundingClientRect().width;
    const x = Math.round((at.x * view.scale + view.offsetX) * ratio);
    const y = Math.round((at.y * view.scale + view.offsetY) * ratio);
    return [...element.getContext('2d')!.getImageData(x, y, 1, 1).data.slice(0, 3)];
  }, point);
}

const apart = (a: number[], b: number[]) => Math.max(...a.map((value, at) => Math.abs(value - b[at])));

for (const theme of ['light', 'dark'] as const) {
  test(`a selected choice has a second line outside it, the ground between, not marked by colour alone, ${theme} (WCAG 1.4.1, #1353, #1425)`, async ({ page, browserName }) => {
    await page.setViewportSize({ width: 1280, height: 900 });
    await page.goto(`/?theme=${theme}&lang=en`);
    await page.getByTestId('open-file').setInputFiles({ name: SAMPLE, mimeType: 'application/xml', buffer: readFileSync(`../testdata/sacm/${SAMPLE}`) });
    await expect.poll(() => revision(page)).toBe(1);
    await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
    const rect = (await hook(page)).diagram!.diagram.nodes.find((node) => node.id === 'Ch1')!.shape.rect;
    await zoomInOn(page, rect, 48);
    const scale = (await hook(page)).viewport!.scale;
    // Off the diamond's top-right side, at its middle, along its outward
    // normal: the 1px line's middle 2 CSS px out, the ground 1 px out,
    // and nothing where the ring was before, 4 px out.
    const a = rect.width / 2;
    const b = rect.height / 2;
    const side = Math.hypot(a, b);
    const middle = { x: rect.x + a + a / 2, y: rect.y + b / 2 };
    const out = (px: number) => ({ x: middle.x + ((b / side) * px) / scale, y: middle.y - ((a / side) * px) / scale });
    const ground = await paintedAt(page, out(20));
    const away = async () => {
      const box = (await canvas(page).boundingBox())!;
      await page.mouse.move(box.x + 4, box.y + 4);
    };
    await away();
    // Unselected: ground where the ring would be.
    expect(apart(await paintedAt(page, out(2)), ground)).toBeLessThan(8);

    const centre = await toPage(page, { x: rect.x + a, y: rect.y + b });
    await page.mouse.click(centre.x, centre.y);
    await expect.poll(async () => (await hook(page)).selected).toBe('Ch1');
    await away();
    // Selected: the ring, and the ground still between it and the diamond.
    // On a slope the line's strength varies along it and the ground is a
    // pixel wide, so each is the most and the least over a few places.
    const along = async (px: number) => {
      const seen: number[] = [];
      for (let step = -4; step <= 4; step += 1) {
        const at = out(px);
        seen.push(apart(await paintedAt(page, { x: at.x + ((a / side) * step) / scale, y: at.y + ((b / side) * step) / scale }), ground));
      }
      return seen;
    };
    await expect.poll(async () => Math.max(...(await along(2)))).toBeGreaterThan(60);
    expect(Math.min(...(await along(1)))).toBeLessThan(Math.max(...(await along(2))) / 2);
    expect(Math.max(...(await along(4)))).toBeLessThan(8);

    if (browserName === 'chromium') {
      const box = (await canvas(page).boundingBox())!;
      const view = (await hook(page)).viewport!;
      const clip = {
        x: box.x + (rect.x - rect.width) * view.scale + view.offsetX,
        y: box.y + (rect.y - rect.height * 2) * view.scale + view.offsetY,
        width: rect.width * 4 * view.scale,
        height: rect.height * 5 * view.scale,
      };
      await page.screenshot({ path: `test-results/choice-selected/choice-selected-${theme}.png`, clip });
      await page.screenshot({ path: `test-results/choice-selected/choice-selected-${theme}-page.png` });
      // Back near 100%, as a diagram is mostly read.
      for (let step = 0; step < 20 && (await hook(page)).viewport!.scale > 1.1; step += 1) {
        const at = await toPage(page, { x: rect.x + a, y: rect.y + b });
        await page.mouse.move(at.x, at.y);
        await page.keyboard.down('Control');
        await page.mouse.wheel(0, 50);
        await page.keyboard.up('Control');
      }
      await away();
      const near = (await hook(page)).viewport!;
      const nearClip = { x: box.x + (rect.x - 60) * near.scale + near.offsetX, y: box.y + (rect.y - 60) * near.scale + near.offsetY, width: 200 * near.scale, height: 140 * near.scale };
      await page.screenshot({ path: `test-results/choice-selected/choice-selected-${theme}-100.png`, clip: nearClip });
      // And unselected, to compare.
      await page.keyboard.press('Escape');
      await expect.poll(async () => (await hook(page)).selected).toBeNull();
      await page.screenshot({ path: `test-results/choice-selected/choice-unselected-${theme}-100.png`, clip: nearClip });
    }
  });
}
