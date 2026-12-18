// The problem marks on the diagram (milestone 3, step 4, G3; PL4 to PL6): a
// node with an error or a warning the Problems panel's filters show has a
// mark in its worst severity on the top right corner of its shape; turning a
// kind off takes its marks away; pointing at a mark says what is wrong; a
// click chooses that problem in the Problems panel, which opens. Information
// marks nothing.

import { join } from 'node:path';

import { expect, test, type Page } from '@playwright/test';
import { problemMarkCentre } from '../src/canvas/draw';
import { wholeCase } from './wholeCase';

const SAMPLE = 'sacm_example_core_argument.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const list = (page: Page) => page.getByRole('listbox', { name: 'Problems' });
const toggle = (page: Page, name: string) => page.getByRole('toolbar', { name: 'Problem filters' }).getByRole('button', { name: new RegExp(`^${name} \\d+$`) });

async function opened(page: Page, query = '&lang=en&theme=light', sample = SAMPLE) {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  // A case of several modules opens on them (#1304): these tests work in the whole case.
  await wholeCase(page, { ifModules: true });
}

/** Where a node's mark is on the page: the top right corner of its shape, on the curve of an ellipse. */
async function markOf(page: Page, id: string) {
  const state = await hook(page);
  const node = state.diagram!.diagram.nodes.find((each) => each.id === id)!;
  const box = (await canvas(page).boundingBox())!;
  const view = state.viewport!;
  const { rect } = node.shape;
  const round = node.shape.type === 'ellipse' || node.shape.type === 'circle';
  const x = round ? rect.x + (rect.width / 2) * (1 + Math.SQRT1_2) : rect.x + rect.width;
  const y = round ? rect.y + (rect.height / 2) * (1 - Math.SQRT1_2) : rect.y;
  return { x: box.x + x * view.scale + view.offsetX, y: box.y + y * view.scale + view.offsetY };
}

/** The canvas's colour at a page point. */
async function colour(page: Page, at: { x: number; y: number }) {
  return canvas(page).evaluate((element: HTMLCanvasElement, point) => {
    const rect = element.getBoundingClientRect();
    const scale = element.width / rect.width;
    const [r, g, b] = element.getContext('2d')!.getImageData(Math.round((point.x - rect.x) * scale), Math.round((point.y - rect.y) * scale), 1, 1).data;
    return { r, g, b };
  }, at);
}

/** The canvas's colours at page points, read at once. */
async function colours(page: Page, at: { x: number; y: number }[]) {
  return canvas(page).evaluate((element: HTMLCanvasElement, points) => {
    const rect = element.getBoundingClientRect();
    const scale = element.width / rect.width;
    const context = element.getContext('2d')!;
    return points.map((point) => {
      const [r, g, b] = context.getImageData(Math.round((point.x - rect.x) * scale), Math.round((point.y - rect.y) * scale), 1, 1).data;
      return { r, g, b };
    });
  }, at);
}

/** The most red, as red less green, of the points `offsets` away from `at` along each axis. */
async function reddest(page: Page, at: { x: number; y: number }, offsets: number[]) {
  let most = -255;
  for (const dx of offsets) {
    for (const point of [{ x: at.x + dx, y: at.y }, { x: at.x, y: at.y + dx }]) {
      const { r, g } = await colour(page, point);
      most = Math.max(most, r - g);
    }
  }
  return most;
}

/** A point a little in from the mark's edge, on its fill rather than its glyph. */
const onFill = (at: { x: number; y: number }, dy = 5) => ({ x: at.x - 5, y: at.y + dy });

test('a node with an error or a warning is marked in its worst severity; information marks nothing', async ({ page }) => {
  await opened(page);
  // AF-GSN-004 names cl_sub_1 and the Assumption: errors, in red.
  for (const id of ['cl_sub_1', 'cl_assumption_1']) {
    const { r, g } = await colour(page, onFill(await markOf(page, id), 0));
    expect(r - g, id).toBeGreaterThan(60);
  }
  // AF-GSN-010 on cl_sub_2: a warning, in amber (red and green, little blue).
  const warning = await colour(page, onFill(await markOf(page, 'cl_sub_2'), 4));
  expect(warning.r - warning.b).toBeGreaterThan(60);
  expect(warning.g - warning.b).toBeGreaterThan(30);
  // ev_1 has only "no location", information: no mark, the ground or the line.
  const none = await colour(page, onFill(await markOf(page, 'ev_1'), 0));
  expect(Math.abs(none.r - none.g)).toBeLessThan(40);
  // cl_top has no problem.
  const top = await colour(page, onFill(await markOf(page, 'cl_top'), 0));
  expect(Math.abs(top.r - top.g)).toBeLessThan(40);
});

test('pointing at a mark says what is wrong', async ({ page }) => {
  await opened(page);
  const at = await markOf(page, 'cl_sub_2');
  await page.mouse.move(at.x, at.y);
  await expect(page.getByTestId('problem-mark-tip')).toContainText('Goal cl_sub_2 is marked undeveloped but is supported');
  await page.mouse.move(at.x - 200, at.y + 200);
  await expect(page.getByTestId('problem-mark-tip')).toBeHidden();
});

test('a click on a mark chooses its problem in the Problems panel, which opens, and selects the node', async ({ page }) => {
  await opened(page);
  await expect(list(page)).toBeHidden();
  const at = await markOf(page, 'cl_sub_2');
  await page.mouse.click(at.x, at.y);
  await expect(list(page)).toBeVisible();
  await expect(list(page).getByRole('option', { selected: true })).toContainText('Goal cl_sub_2 is marked undeveloped');
  await expect.poll(async () => (await hook(page)).selected).toBe('cl_sub_2');
});

test('the marks follow the filters: a kind turned off takes its marks away', async ({ page }) => {
  await opened(page);
  await page.getByTestId('problem-counts').click();
  const red = async (id: string) => {
    const { r, g } = await colour(page, onFill(await markOf(page, id), 0));
    return r - g;
  };
  const amber = async (id: string) => {
    const { r, b } = await colour(page, onFill(await markOf(page, id), 4));
    return r - b;
  };
  expect(await red('cl_sub_1')).toBeGreaterThan(60);
  expect(await red('cl_assumption_1')).toBeGreaterThan(60);
  expect(await amber('cl_sub_2')).toBeGreaterThan(60);
  // Errors off: their marks go; the warning's stays.
  await toggle(page, 'Errors').click();
  await expect.poll(() => red('cl_sub_1')).toBeLessThan(40);
  await expect.poll(() => red('cl_assumption_1')).toBeLessThan(40);
  expect(await amber('cl_sub_2')).toBeGreaterThan(60);
  // A click on the mark left chooses its problem, which the list shows.
  const at = await markOf(page, 'cl_sub_2');
  await page.mouse.click(at.x, at.y);
  await expect(list(page).getByRole('option', { selected: true })).toContainText('Goal cl_sub_2 is marked undeveloped');
  await expect(toggle(page, 'Errors')).toHaveAttribute('aria-pressed', 'false');
  // The warning's kind hidden (PF2): no mark at all; shown again, they are back.
  await list(page).getByRole('option').filter({ hasText: 'AF-GSN-010' }).click({ button: 'right' });
  await page.getByRole('menuitem', { name: /Hide problems like this/ }).click();
  await expect.poll(() => amber('cl_sub_2')).toBeLessThan(40);
  await page.getByTestId('problems-filtered').getByRole('button', { name: 'Show all' }).click();
  await expect.poll(() => red('cl_sub_1')).toBeGreaterThan(60);
  await expect.poll(() => amber('cl_sub_2')).toBeGreaterThan(60);
});

test('the marks shrink zoomed far out, and follow an edit', async ({ page }) => {
  await opened(page);
  await page.locator('.af-canvas-host').focus();
  for (let step = 0; step < 6; step += 1) await page.keyboard.press('-');
  await expect.poll(async () => (await hook(page)).viewport!.scale).toBeLessThan(0.25);
  // 8 px across: red within 3 px of its centre, and none 6 px out.
  const small = await markOf(page, 'cl_sub_1');
  expect(await reddest(page, small, [-3, -2, 2, 3])).toBeGreaterThan(60);
  expect(await reddest(page, small, [-7, -6, 6, 7])).toBeLessThan(40);
  // Clearing the undeveloped mark of cl_sub_2 takes its warning, and its mark, away.
  await opened(page);
  const before = await colour(page, onFill(await markOf(page, 'cl_sub_2'), 4));
  expect(before.r - before.b).toBeGreaterThan(60);
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /SubClaim_Verification/ }).click();
  await page.getByTestId('element-support').getByRole('radio', { name: 'None' }).click();
  await expect.poll(async () => (await hook(page))?.revision).toBe(2);
  await expect.poll(async () => {
    const after = await colour(page, onFill(await markOf(page, 'cl_sub_2'), 4));
    return after.r - after.b;
  }).toBeLessThan(40);
});

// The tip is placed in the window's coordinates, at the mark: nothing between
// it and the window may become its containing block, move it with a scroll or
// clip it, as a size container round the workspace would (#1132).
test('the tip of a mark sits at the mark, where it was placed in the window', async ({ page }) => {
  await opened(page);
  const at = await markOf(page, 'cl_sub_2');
  await page.mouse.move(at.x, at.y);
  const tip = page.getByTestId('problem-mark-tip');
  await expect(tip).toBeVisible();
  const placed = await tip.evaluate((element: HTMLElement) => {
    const box = element.getBoundingClientRect();
    return { left: box.left, top: box.top, width: box.width, x: parseFloat(element.style.left), y: parseFloat(element.style.top) };
  });
  expect(Math.abs(placed.left - placed.x)).toBeLessThan(0.5);
  expect(Math.abs(placed.top - placed.y)).toBeLessThan(0.5);
  // Below the mark, a few px from it, and across it.
  expect(placed.top).toBeGreaterThan(at.y);
  expect(placed.top - at.y).toBeLessThan(24);
  expect(placed.left).toBeLessThanOrEqual(at.x);
  expect(placed.left + placed.width).toBeGreaterThan(at.x);
});

test('a press on a mark takes its tip away', async ({ page }) => {
  await opened(page);
  const at = await markOf(page, 'cl_sub_2');
  await page.mouse.move(at.x - 2, at.y + 2);
  await expect(page.getByTestId('problem-mark-tip')).toBeVisible();
  // Pressed, before any move: the tip goes, and stays gone through the drag.
  await page.mouse.down();
  await expect(page.getByTestId('problem-mark-tip')).toBeHidden();
  await page.mouse.move(at.x - 120, at.y + 120, { steps: 5 });
  await expect(page.getByTestId('problem-mark-tip')).toBeHidden();
  await page.mouse.up();
});

test('a mark whose problem is far down a long list brings it into view', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto('/?sample=safety-case-sanitized-strict.sacm.xmi&lang=en&theme=light');
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  await wholeCase(page, { ifModules: true });
  await page.getByTestId('problem-counts').click();
  // The last warning in the list that names a node of the diagram.
  const drawn = new Set((await hook(page)).diagram!.diagram.nodes.map((node) => node.id));
  const texts = await list(page).getByRole('option').allTextContents();
  const named = texts
    .filter((text) => text.includes('SACM-MULT-001'))
    .map((text) => /id: ([\w-]+)/.exec(text)?.[1])
    .filter((id): id is string => id !== undefined && drawn.has(id));
  // Of those, the last whose mark is in the canvas's view: the dock covers its foot.
  const area = (await canvas(page).boundingBox())!;
  let at: { x: number; y: number } | null = null;
  for (const id of named.reverse()) {
    const mark = await markOf(page, id);
    if (mark.x > area.x + 8 && mark.x < area.x + area.width - 8 && mark.y > area.y + 8 && mark.y < area.y + area.height - 8) {
      at = mark;
      break;
    }
  }
  expect(at).not.toBeNull();
  // The list at its top; the mark clicked.
  await list(page).getByRole('option').first().scrollIntoViewIfNeeded();
  await expect(list(page).getByRole('option').last()).not.toBeInViewport();
  await page.mouse.click(at!.x, at!.y);
  const chosen = list(page).getByRole('option', { selected: true });
  await expect(chosen).toHaveCount(1);
  await expect(chosen).toBeInViewport();
});

test('a filter that takes away the mark under the pointer takes its tip away too', async ({ page }) => {
  await opened(page);
  await page.getByTestId('problem-counts').click();
  const at = await markOf(page, 'cl_sub_2');
  await page.mouse.move(at.x, at.y);
  await expect(page.getByTestId('problem-mark-tip')).toBeVisible();
  // From the keyboard, the pointer still where it was.
  await toggle(page, 'Warnings').focus();
  await page.keyboard.press('Space');
  await expect(page.getByTestId('problem-mark-tip')).toBeHidden();
  // Turned on again, it does not come back on its own.
  await page.keyboard.press('Space');
  await expect(toggle(page, 'Warnings')).toHaveAttribute('aria-pressed', 'true');
  await page.waitForTimeout(600);
  await expect(page.getByTestId('problem-mark-tip')).toBeHidden();
});

test('a public node keeps its decorator clear of its mark, near and far, on a box and on round shapes (#1022)', async ({ page, browserName }) => {
  // Each node of the sample is public and has an error: the goal's
  // decorator inside its box, the others' outside their curve.
  await opened(page, '&lang=en&theme=light', 'public-problems.sacm.xmi');
  // Wide enough for the whole argument at 100%.
  await page.setViewportSize({ width: 1800, height: 900 });
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('Shift+Digit0');
  await expect.poll(async () => (await hook(page)).viewport!.scale).toBeCloseTo(1, 3);
  for (const [zoom, presses] of [
    ['100', 0],
    ['50', 3],
    ['far', 4],
  ] as const) {
    for (let step = 0; step < presses; step += 1) await page.keyboard.press('-');
    const scale = zoom === '100' ? 1 : zoom === '50' ? 0.512 : 0.2097;
    await expect.poll(async () => (await hook(page)).viewport!.scale).toBeCloseTo(scale, 3);
    const state = await hook(page);
    const view = state.viewport!;
    const box = (await canvas(page).boundingBox())!;
    const onPage = (x: number, y: number) => ({ x: box.x + x * view.scale + view.offsetX, y: box.y + y * view.scale + view.offsetY });
    // For the pull request, looked at in one browser.
    if (browserName === 'chromium') {
      const { bounds } = state.diagram!.diagram;
      const corner = onPage(bounds.x, bounds.y);
      const clip = { x: corner.x - 24, y: corner.y - 24, width: bounds.width * view.scale + 48, height: bounds.height * view.scale + 48 };
      await page.screenshot({ path: join(test.info().project.outputDir, '1022', `public-problems-${zoom}.png`), clip });
    }
    for (const id of ['G1', 'Sn1', 'A1', 'J1']) {
      const node = state.diagram!.diagram.nodes.find((each) => each.id === id)!;
      const decorator = node.decorators.find((each) => each.type === 'public');
      if (decorator?.type !== 'public') throw new Error(`${id} is not drawn public`);
      // The mark is drawn where the canvas says it is, in red.
      const centre = problemMarkCentre(node, view, state.diagram!.diagram.edges);
      expect(await reddest(page, { x: box.x + centre.x, y: box.y + centre.y }, [-2, 0, 2]), `${id} at ${zoom}`).toBeGreaterThan(60);
      // No point of the decorator is under it: its corners, a pixel in, and its middle.
      for (const part of [decorator.symbol, decorator.tab]) {
        const inset = Math.min(1, (part.width * view.scale) / 3, (part.height * view.scale) / 3) / view.scale;
        const points = [
          onPage(part.x + inset, part.y + inset),
          onPage(part.x + part.width - inset, part.y + inset),
          onPage(part.x + inset, part.y + part.height - inset),
          onPage(part.x + part.width - inset, part.y + part.height - inset),
          onPage(part.x + part.width / 2, part.y + part.height / 2),
        ];
        for (const point of points) {
          const { r, g } = await colour(page, point);
          expect(r - g, `${id} at ${zoom}`).toBeLessThan(40);
        }
      }
    }
  }
});

for (const once of [false, true]) {
  test(`a defeated node's mark keeps clear of its cross and its lines, near and far, and the cross is whole (#1035)${once ? ', shared elements drawn once' : ''}`, async ({ page, browserName }) => {
    // Each defeated node of the sample has a warning, G3 an error; G4 and A2
    // are public as well; A3 is in the context of G1 and G3, drawn under
    // each or, drawn once, with both lines arriving at it. GSN's cross runs
    // from corner to corner, where the mark would be.
    if (once) await page.addInitScript(() => localStorage.setItem('assurance-forge.shared-once.v1', 'true'));
    await opened(page, '&lang=en&theme=light', 'defeated-problems.sacm.xmi');
    // Wide enough for the whole argument at 100%.
    await page.setViewportSize({ width: 2400, height: 900 });
    await page.locator('.af-canvas-host').focus();
    await page.keyboard.press('Shift+Digit0');
    await expect.poll(async () => (await hook(page)).viewport!.scale).toBeCloseTo(1, 3);
    for (const [zoom, presses] of [
      ['100', 0],
      ['51', 3],
      ['far', 4],
    ] as const) {
      for (let step = 0; step < presses; step += 1) await page.keyboard.press('-');
      const scale = zoom === '100' ? 1 : zoom === '51' ? 0.512 : 0.2097;
      await expect.poll(async () => (await hook(page)).viewport!.scale).toBeCloseTo(scale, 3);
      const state = await hook(page);
      const view = state.viewport!;
      const box = (await canvas(page).boundingBox())!;
      const onPage = (x: number, y: number) => ({ x: box.x + x * view.scale + view.offsetX, y: box.y + y * view.scale + view.offsetY });
      // For the pull request, looked at in one browser.
      if (browserName === 'chromium') {
        const { bounds } = state.diagram!.diagram;
        const corner = onPage(bounds.x, bounds.y);
        const clip = { x: corner.x - 24, y: corner.y - 24, width: bounds.width * view.scale + 48, height: bounds.height * view.scale + 48 };
        await page.screenshot({ path: join(test.info().project.outputDir, '1035', `defeated-problems-${once ? 'once-' : ''}${zoom}.png`), clip });
      }
      if (once) expect(state.diagram!.diagram.edges.filter((edge) => edge.to === 'A3')).toHaveLength(2);
      for (const id of ['G2', 'G3', 'G4', 'A1', 'A2', 'J1', 'A3']) {
        const node = state.diagram!.diagram.nodes.find((each) => each.id === id)!;
        const defeated = node.decorators.find((each) => each.type === 'defeated');
        if (defeated?.type !== 'defeated') throw new Error(`${id} is not drawn defeated`);
        // The mark is drawn where the canvas says it is, in its colour: an
        // error's red or a warning's amber, more red than blue.
        const centre = problemMarkCentre(node, view, state.diagram!.diagram.edges);
        const half = (zoom === 'far' ? 8 : 16) / 2;
        let most = -255;
        for (const [dx, dy] of [
          [-0.3, 0.3],
          [0.3, 0.3],
          [-0.2, 0.6],
          [0.2, 0.6],
        ]) {
          const { r, b } = await colour(page, { x: box.x + centre.x + dx * half, y: box.y + centre.y + dy * half });
          most = Math.max(most, r - b);
        }
        expect(most, `${id}'s mark at ${zoom}`).toBeGreaterThan(60);
        // No point of either stroke is under it: every page pixel along each
        // is the line's colour or the node's, never the mark's.
        for (const [from, to] of defeated.cross.strokes) {
          const [a, b] = [onPage(from.x, from.y), onPage(to.x, to.y)];
          const steps = Math.ceil(Math.hypot(b.x - a.x, b.y - a.y));
          const along = Array.from({ length: steps + 1 }, (_, step) => ({ x: a.x + ((b.x - a.x) * step) / steps, y: a.y + ((b.y - a.y) * step) / steps }));
          for (const end of [a, b]) {
            expect(end.x > box.x && end.x < box.x + box.width && end.y > box.y && end.y < box.y + box.height, `${id}'s stroke in view at ${zoom}`).toBe(true);
          }
          const seen = await colours(page, along);
          seen.forEach(({ r, b: blue }, index) => expect(r - blue, `${id}'s stroke at ${zoom}, ${along[index]!.x}, ${along[index]!.y}`).toBeLessThan(40));
          // The cross is whole: drawn to its ends, 4 px in, where a stroke
          // ended short of the mark would leave the node's fill. The darkest
          // pixel within one of the point, for the stroke's antialiasing.
          for (const [end, other] of [
            [a, b],
            [b, a],
          ]) {
            const length = Math.hypot(other.x - end.x, other.y - end.y);
            const at = { x: end.x + ((other.x - end.x) / length) * 4, y: end.y + ((other.y - end.y) / length) * 4 };
            const around = [-1, 0, 1].flatMap((dy) => [-1, 0, 1].map((dx) => ({ x: at.x + dx, y: at.y + dy })));
            const darkest = Math.min(...(await colours(page, around)).map(({ r, g, b: blue }) => r + g + blue));
            expect(darkest, `${id}'s stroke's end at ${zoom}, ${at.x}, ${at.y}`).toBeLessThan(3 * 200);
          }
        }
        // Nor is any point of a line that meets the node, or of its arrowhead.
        for (const edge of state.diagram!.diagram.edges) {
          const arrives = edge.to === id && !edge.toRelationship;
          if (!arrives && edge.from !== id) continue;
          const corners = [...edge.points, ...(arrives ? [...edge.head, edge.head[0]!] : [])].map((point) => onPage(point.x, point.y));
          const along = corners.slice(1).flatMap((to, index) => {
            const from = corners[index]!;
            const steps = Math.max(1, Math.ceil(Math.hypot(to.x - from.x, to.y - from.y)));
            return Array.from({ length: steps + 1 }, (_, step) => ({ x: from.x + ((to.x - from.x) * step) / steps, y: from.y + ((to.y - from.y) * step) / steps }));
          });
          const near = along.filter((point) => Math.hypot(point.x - box.x - centre.x, point.y - box.y - centre.y) < 3 * half);
          (await colours(page, near)).forEach(({ r, b: blue }, index) => expect(r - blue, `${id}'s ${edge.relationship} at ${zoom}, ${near[index]!.x}, ${near[index]!.y}`).toBeLessThan(40));
        }
      }
    }
  });
}
