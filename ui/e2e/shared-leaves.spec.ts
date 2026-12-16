// Shared leaves (#996, decided by the maintainer on 10 December 2026): a
// Solution, Context, Assumption or Justification with nothing under it that
// several Goals use is drawn once under each of them, with the same
// identifier; selecting one marks every copy, and they are one element. A
// shared Goal with a subtree is drawn once. View ▸ Draw shared elements once
// draws each shared leaf once instead, kept per user. GSN v3 §1:2.2.2,
// §1:2.2.20, §2:8.2.5.

import { expect, test, type Page } from '@playwright/test';
import type { DiagramNode } from '../src/core/Core';
import { middleOf } from './canvasPoint';

const SAMPLE = 'shared-leaves.sacm.xmi';
const KEY = 'assurance-forge.shared-once.v1';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const status = (page: Page) => page.getByTestId('status');

async function opened(page: Page, language = 'en') {
  await page.goto(`/?sample=${SAMPLE}&lang=${language}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

/** Every node drawn for `id`, in the diagram's order. */
async function drawn(page: Page, id: string): Promise<DiagramNode[]> {
  return (await hook(page)).diagram!.diagram.nodes.filter((node) => node.id === id);
}

/** Whether `point` is in `box`, to a pixel. */
const within = (point: { x: number; y: number }, box: { x: number; y: number; width: number; height: number }) =>
  point.x >= box.x - 1 && point.x <= box.x + box.width + 1 && point.y >= box.y - 1 && point.y <= box.y + box.height + 1;

async function clickNode(page: Page, node: DiagramNode) {
  const point = await middleOf(page, node.shape.rect, `${node.id} under ${node.copyUnder}`);
  await page.mouse.click(point.x, point.y);
}

/**
 * The colour most of the node's shape is painted, as the canvas shows it:
 * its fill, which the selection changes. Read from the canvas's pixels over
 * the middle half of its shape, every other pixel.
 */
async function fill(page: Page, node: DiagramNode): Promise<string> {
  const view = (await hook(page)).viewport!;
  const { rect } = node.shape;
  return page.evaluate(
    ({ rect, view }) => {
      const canvas = document.querySelector<HTMLCanvasElement>('canvas.af-canvas')!;
      const dpr = canvas.width / canvas.getBoundingClientRect().width;
      const x = Math.round((rect.x + rect.width / 4) * view.scale + view.offsetX) * dpr;
      const y = Math.round((rect.y + rect.height / 4) * view.scale + view.offsetY) * dpr;
      const width = Math.max(1, Math.round((rect.width / 2) * view.scale * dpr));
      const height = Math.max(1, Math.round((rect.height / 2) * view.scale * dpr));
      const data = canvas.getContext('2d')!.getImageData(x, y, width, height).data;
      const counts = new Map<string, number>();
      for (let at = 0; at < data.length; at += 8) {
        const colour = `${data[at]},${data[at + 1]},${data[at + 2]}`;
        counts.set(colour, (counts.get(colour) ?? 0) + 1);
      }
      return [...counts].sort((a, b) => b[1] - a[1])[0][0];
    },
    { rect, view },
  );
}

async function toggleOnce(page: Page) {
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await page.getByRole('menuitemcheckbox', { name: 'Draw shared elements once', exact: true }).click();
  await page.keyboard.press('Escape');
}

test('a Solution five Goals use is drawn under each, and selecting one marks every copy as the one element', async ({ page }) => {
  await opened(page);
  const copies = await drawn(page, 'Sn1');
  expect(copies.map((copy) => copy.copyUnder)).toEqual(['G2', 'G3', 'G4', 'G5', 'G6']);
  // The same identifier on each: one element.
  for (const copy of copies) expect(copy.text.find((line) => line.role === 'identifier')?.text).toBe('Sn1');
  // Each line into Sn1 is from the Goal its copy is under, and ends at that
  // copy, below the Goal.
  const { nodes, edges } = (await hook(page)).diagram!.diagram;
  const lines = edges.filter((edge) => edge.to === 'Sn1');
  expect(lines.map((edge) => edge.from).sort()).toEqual(['G2', 'G3', 'G4', 'G5', 'G6']);
  for (const line of lines) {
    const copy = copies.find((each) => each.copyUnder === line.from)!;
    const parent = nodes.find((each) => each.id === line.from)!;
    expect(within(line.head[0], copy.bounds), line.from).toBe(true);
    expect(copy.bounds.y).toBeGreaterThanOrEqual(parent.bounds.y + parent.bounds.height);
  }

  const goal = (await drawn(page, 'G1'))[0];
  const before = await Promise.all(copies.map((copy) => fill(page, copy)));
  const goalBefore = await fill(page, goal);
  expect(new Set(before).size).toBe(1);

  // A click on the third copy selects the element: every copy is marked.
  await clickNode(page, copies[2]);
  await expect.poll(async () => (await hook(page)).selected).toBe('Sn1');
  await expect(page.getByTestId('element-identifier')).toHaveValue('Sn1');
  // The pointer off the diagram: what is marked is the selection, not the hover.
  const area = (await page.locator('canvas.af-canvas').boundingBox())!;
  await page.mouse.move(area.x + 2, area.y + 2);
  await expect.poll(async () => (await hook(page)).hovered).toBeNull();
  await expect.poll(async () => Promise.all(copies.map((copy) => fill(page, copy)))).toEqual(copies.map(() => expect.not.stringMatching(`^${before[0]}$`)));
  const after = await Promise.all(copies.map((copy) => fill(page, copy)));
  expect(new Set(after).size).toBe(1);
  expect(await fill(page, goal)).toBe(goalBefore);

  // Another copy's click selects the same element.
  await page.mouse.click(5, 5);
  await clickNode(page, copies[4]);
  await expect.poll(async () => (await hook(page)).selected).toBe('Sn1');
});

test('an edit of a shared Solution’s text shows on every copy, at one revision', async ({ page }) => {
  await opened(page);
  await clickNode(page, (await drawn(page, 'Sn1'))[1]);
  const name = page.getByTestId('element-name');
  await expect(name).toHaveValue('FuzzReport');
  await name.fill('Fuzzing');
  await name.press('Enter');
  await expect(status(page)).toHaveText('Name changed.');
  expect((await hook(page))?.revision).toBe(2);
  const texts = (await drawn(page, 'Sn1')).map((copy) => copy.text.map((line) => line.text).join(' '));
  expect(texts).toHaveLength(5);
  for (const text of texts) expect(text).toContain('Fuzzing');
  expect((await hook(page)).selected).toBe('Sn1');
});

test('a shared Context and Assumption are drawn beside each Goal; a shared Goal with a subtree once', async ({ page }) => {
  await opened(page);
  expect((await drawn(page, 'C1')).map((copy) => copy.copyUnder)).toEqual(['G2', 'G3']);
  expect((await drawn(page, 'A1')).map((copy) => copy.copyUnder)).toEqual(['G4', 'G5']);
  // G7 is under G5 and G6 with its own Solution: one node, no subtree repeated.
  expect((await drawn(page, 'G7')).map((copy) => copy.copyUnder)).toEqual([null]);
  expect((await drawn(page, 'Sn3')).map((copy) => copy.copyUnder)).toEqual([null]);
  const intoG7 = (await hook(page)).diagram!.diagram.edges.filter((edge) => edge.to === 'G7');
  expect(intoG7.map((edge) => edge.from).sort()).toEqual(['G5', 'G6']);
});

test('View ▸ Draw shared elements once draws each shared leaf once, at the same revision, and is kept per user', async ({ page }) => {
  await opened(page);
  expect(await page.evaluate((key) => localStorage.getItem(key), KEY)).toBeNull();
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await expect(page.getByRole('menuitemcheckbox', { name: 'Draw shared elements once', exact: true })).toHaveAttribute('aria-checked', 'false');
  await page.keyboard.press('Escape');

  await toggleOnce(page);
  await expect.poll(async () => (await drawn(page, 'Sn1')).length).toBe(1);
  expect((await drawn(page, 'Sn1'))[0].copyUnder).toBeNull();
  expect((await drawn(page, 'C1')).length).toBe(1);
  // A view of the same case: nothing changed in it.
  expect((await hook(page))?.revision).toBe(1);
  // Five lines into the one Solution.
  const one = (await drawn(page, 'Sn1'))[0];
  const lines = (await hook(page)).diagram!.diagram.edges.filter((edge) => edge.to === 'Sn1');
  expect(lines).toHaveLength(5);
  for (const line of lines) expect(within(line.head[0], one.bounds), line.from).toBe(true);
  expect(await page.evaluate((key) => localStorage.getItem(key), KEY)).toBe('true');

  // Kept: the next session draws it once from the start.
  await page.reload();
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  expect((await drawn(page, 'Sn1')).length).toBe(1);
  await toggleOnce(page);
  await expect.poll(async () => (await drawn(page, 'Sn1')).length).toBe(5);
  expect(await page.evaluate((key) => localStorage.getItem(key), KEY)).toBe('false');
});

test('the menu item is worded in Japanese', async ({ page }) => {
  await opened(page, 'ja');
  await page.getByRole('menuitem', { name: '表示', exact: true }).click();
  await expect(page.getByRole('menuitemcheckbox', { name: '共有要素を一度だけ描く', exact: true })).toBeVisible();
});

test('a drag of a copy is a move of the element, which is under several Goals: it says why and nothing moves', async ({ page }) => {
  await opened(page);
  const copy = (await drawn(page, 'Sn1'))[3];
  for (let step = 0; step < 10 && (await hook(page)).viewport!.scale < 0.6; step += 1) {
    const before = (await hook(page)).viewport!.scale;
    const at = await middleOf(page, copy.shape.rect, 'Sn1');
    await page.mouse.move(at.x, at.y);
    await page.keyboard.down('Control');
    await page.mouse.wheel(0, -50);
    await page.keyboard.up('Control');
    await expect.poll(async () => (await hook(page)).viewport!.scale).toBeGreaterThan(before);
  }
  const start = await middleOf(page, (await drawn(page, 'Sn1'))[3].shape.rect, 'Sn1');
  await page.mouse.move(start.x, start.y);
  await page.mouse.down();
  await page.mouse.move(start.x + 30, start.y + 30, { steps: 4 });
  await expect(status(page)).toHaveText('Nothing changed. This element is under more than one element, so there is no single line to move.');
  await page.mouse.up();
  expect((await hook(page))?.revision).toBe(1);
});

test('the copy in view is the one shown: Fit selection, the Navigator, a narrower centre and the menu key keep to it', async ({ page }) => {
  await opened(page);
  const last = (await drawn(page, 'Sn1')).find((copy) => copy.copyUnder === 'G6')!;
  const first = (await drawn(page, 'Sn1')).find((copy) => copy.copyUnder === 'G2')!;
  await clickNode(page, last);
  await expect.poll(async () => (await hook(page)).selected).toBe('Sn1');
  // Fit selection fits the copy clicked, not the first.
  await page.keyboard.press('Shift+Digit2');
  const canvasBox = async () => (await page.locator('canvas.af-canvas').boundingBox())!;
  const onScreen = async (node: DiagramNode) => {
    const view = (await hook(page)).viewport!;
    const box = await canvasBox();
    const { rect } = node.shape;
    return { x: box.x + rect.x * view.scale + view.offsetX, y: box.y + rect.y * view.scale + view.offsetY, width: rect.width * view.scale, height: rect.height * view.scale };
  };
  const inView = async (node: DiagramNode) => {
    const at = await onScreen(node);
    const box = await canvasBox();
    return at.x >= box.x - 1 && at.y >= box.y - 1 && at.x + at.width <= box.x + box.width + 1 && at.y + at.height <= box.y + box.height + 1;
  };
  await expect.poll(() => inView(last)).toBe(true);
  expect(await inView(first)).toBe(false);
  // Chosen in the Navigator, with a copy in view: the view stays.
  const fitted = (await hook(page)).viewport;
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /\bSn1( ?[,、]|$)/ }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe('Sn1');
  expect((await hook(page)).viewport).toEqual(fitted);
  // A narrower centre keeps that copy in view, not the first.
  const size = page.viewportSize()!;
  await page.setViewportSize({ width: size.width - 240, height: size.height });
  await expect.poll(async () => (await hook(page)).viewport?.offsetX).not.toBe(fitted?.offsetX);
  await expect.poll(() => inView(last)).toBe(true);
  expect(await inView(first)).toBe(false);
  // The menu key opens the menu at the copy in view.
  await page.locator('canvas.af-canvas').focus();
  await page.keyboard.press('ContextMenu');
  const menu = page.getByRole('menu');
  await expect(menu).toBeVisible();
  const placed = (await menu.boundingBox())!;
  const at = await onScreen(last);
  expect(within({ x: placed.x, y: placed.y }, { x: at.x - 2, y: at.y - 2, width: at.width + 4, height: at.height + 4 })).toBe(true);
});
