// Node outlines on whole device pixels (#1090; DATUM's Diagram canvas): a
// vertical side of a node's outline is whole columns of the line's colour,
// as many as a 1px line takes at the device pixel ratio, never two columns
// of half its colour, at a fitted zoom and at others, at ratios 1, 1.5 and 2.

import { expect, test, type Page } from '@playwright/test';
import { wholeCase } from './wholeCase';

async function opened(page: Page) {
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto('/?sample=sacm_example_core_argument.sacm.xmi&theme=light&lang=en');
  await expect.poll(() => page.evaluate(() => window.__assuranceForge?.revision)).toBe(1);
  await wholeCase(page, { ifModules: true });
}

async function zoomTo(page: Page, percent: number) {
  const field = page.getByRole('region', { name: 'Diagram' }).getByLabel('Zoom', { exact: true });
  await field.fill(String(percent));
  await field.press('Enter');
  await expect.poll(() => page.evaluate(() => window.__assuranceForge!.viewport!.scale)).toBeCloseTo(percent / 100, 5);
}

/**
 * For each rectangle node whose left side is in view, the columns about it,
 * a quarter of the way down (clear of the lines that meet a side's middle),
 * each with how much of the line's colour it has: 1 the line's, 0 the
 * node's fill. Each column is the least of three rows, so a grid dot beside
 * the side is not read as the line.
 */
async function leftSides(page: Page) {
  return page.evaluate(() => {
    const state = window.__assuranceForge!;
    const canvas = document.querySelector<HTMLCanvasElement>('canvas.af-canvas')!;
    const context = canvas.getContext('2d')!;
    const dpr = canvas.width / canvas.getBoundingClientRect().width;
    const { scale, offsetX, offsetY } = state.viewport!;
    const hex = getComputedStyle(canvas).getPropertyValue('--af-diagram-line').trim();
    const line = [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16));
    const lum = (r: number, g: number, b: number) => 0.2126 * r + 0.7152 * g + 0.0722 * b;
    const white = lum(255, 255, 255);
    const ink = (r: number, g: number, b: number) => (white - lum(r, g, b)) / (white - lum(line[0], line[1], line[2]));
    const image = context.getImageData(0, 0, canvas.width, canvas.height);
    const sides: { id: string; columns: number[] }[] = [];
    for (const node of state.diagram!.diagram.nodes) {
      if (node.shape.type !== 'rectangle') continue;
      const { x, y, width, height } = node.shape.rect;
      const left = (x * scale + offsetX) * dpr;
      const top = (y * scale + offsetY) * dpr;
      if (height * scale < 24 || width * scale < 24) continue;
      const row = Math.round(top + height * scale * dpr * 0.25);
      if (left < 8 || left > canvas.width - 8 || row < 8 || row > canvas.height - 8) continue;
      const columns: number[] = [];
      for (let column = Math.floor(left) - 3; column <= Math.floor(left) + 3; column += 1) {
        let least = Infinity;
        for (const r of [row - 2, row, row + 2]) {
          const at = (r * canvas.width + column) * 4;
          least = Math.min(least, ink(image.data[at], image.data[at + 1], image.data[at + 2]));
        }
        columns.push(Math.round(least * 100) / 100);
      }
      sides.push({ id: node.id, columns });
    }
    return { dpr, sides };
  });
}

/**
 * The device columns across the left side of the node `id`, a quarter of
 * the way down, from 3 outside to `inside` in, each with how much of the
 * selection's line colour it has: 1 the line's, 0 the selected fill's.
 */
async function selectedSide(page: Page, id: string, inside: number) {
  return page.evaluate(
    ({ id, inside }) => {
      const state = window.__assuranceForge!;
      const canvas = document.querySelector<HTMLCanvasElement>('canvas.af-canvas')!;
      const context = canvas.getContext('2d')!;
      const dpr = canvas.width / canvas.getBoundingClientRect().width;
      const { scale, offsetX, offsetY } = state.viewport!;
      const colour = (name: string) => {
        const hex = getComputedStyle(canvas).getPropertyValue(name).trim();
        return [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16));
      };
      const lum = ([r, g, b]: number[]) => 0.2126 * r + 0.7152 * g + 0.0722 * b;
      const [line, fill] = [lum(colour('--af-diagram-selected-line')), lum(colour('--af-diagram-selected-fill'))];
      const node = state.diagram!.diagram.nodes.find((each) => each.id === id)!;
      const { x, y, height } = node.shape.rect;
      const left = Math.floor((x * scale + offsetX) * dpr);
      const row = Math.round((y * scale + offsetY) * dpr + height * scale * dpr * 0.25);
      const image = context.getImageData(0, 0, canvas.width, canvas.height);
      const columns: number[] = [];
      for (let column = left - 3; column <= left + inside; column += 1) {
        let least = Infinity;
        for (const r of [row - 2, row, row + 2]) {
          const at = (r * canvas.width + column) * 4;
          least = Math.min(least, (fill - lum([image.data[at], image.data[at + 1], image.data[at + 2]])) / (fill - line));
        }
        columns.push(Math.round(least * 100) / 100);
      }
      return columns;
    },
    { id, inside },
  );
}

for (const dpr of [1, 1.5, 2]) {
  test.describe(`at a device pixel ratio of ${dpr}`, () => {
    test.use({ deviceScaleFactor: dpr });

    test('a selected node is outlined twice, a 1px line, 1px of ground and a 1px line, each whole device columns (#1391)', async ({ page, browserName }) => {
      test.skip(browserName !== 'chromium', 'pixels are read in one browser');
      await opened(page);
      // A rectangle wholly in view, selected by a click inside its bottom left corner, clear of its text.
      const target = await page.evaluate(() => {
        const state = window.__assuranceForge!;
        const canvas = document.querySelector<HTMLCanvasElement>('canvas.af-canvas')!.getBoundingClientRect();
        const { scale, offsetX, offsetY } = state.viewport!;
        const node = state.diagram!.diagram.nodes.find((each) => {
          const { x, y, width, height } = each.shape.rect;
          const [left, top] = [x * scale + offsetX, y * scale + offsetY];
          return each.shape.type === 'rectangle' && left > 16 && top > 16 && left + width * scale < canvas.width - 16 && top + height * scale < canvas.height - 16;
        })!;
        const { x, y, height } = node.shape.rect;
        return { id: node.id, at: { x: canvas.left + x * scale + offsetX + 4, y: canvas.top + (y + height) * scale + offsetY - 4 } };
      });
      await page.mouse.click(target.at.x, target.at.y);
      await expect.poll(() => page.evaluate(() => window.__assuranceForge!.selected)).toBe(target.id);
      // A 1px line's device columns: one CSS px rounded to whole columns, at least one; as many of ground between.
      const rows = Math.max(1, Math.round(dpr));
      const columns = await selectedSide(page, target.id, 4 * rows + 3);
      const what = columns.join(' ');
      const ink = columns.map((each) => (each >= 0.85 ? 'l' : each <= 0.15 ? '.' : '?'));
      expect(ink.filter((each) => each === '?').length, what).toBe(0);
      // Outside, then the outline, the ground, the line inside, then the fill.
      expect(ink.join('').replace(/^\.+/, '').replace(/\.+$/, ''), what).toBe(`${'l'.repeat(rows)}${'.'.repeat(rows)}${'l'.repeat(rows)}`);
    });

    test('a node outline is whole device columns of the line colour, not two half ones', async ({ page, browserName }) => {
      test.skip(browserName !== 'chromium', 'pixels are read in one browser');
      await opened(page);
      // A 1px line: one CSS px rounded to whole device columns, at least one.
      const rows = Math.max(1, Math.round(dpr));
      for (const percent of [null, 51, 100, 137]) {
        if (percent !== null) await zoomTo(page, percent);
        const read = await leftSides(page);
        expect(read.dpr).toBeCloseTo(dpr, 5);
        expect(read.sides.length, `nodes read at ${percent ?? 'fit'}%`).toBeGreaterThan(0);
        for (const side of read.sides) {
          const what = `${side.id} at ${percent ?? 'fit'}%: ${side.columns.join(' ')}`;
          expect(side.columns.filter((ink) => ink >= 0.85).length, what).toBe(rows);
          expect(side.columns.filter((ink) => ink > 0.2 && ink < 0.85).length, what).toBe(0);
        }
      }
    });
  });
}
