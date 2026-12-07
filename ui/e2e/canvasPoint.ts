// Diagram points on the page, as a click reaches the canvas in every
// browser (#852). Firefox and WebKit give a pointer event's position in
// whole CSS pixels, cutting the fraction off, and Chromium keeps it: a
// fitted case is often drawn at a quarter of its size or less, where a point
// meant a unit inside a small target can be cut to a pixel outside it. So a
// point is taken to the nearest whole pixel, the same one in each browser;
// a click there is within half a pixel of the point meant.

import { expect, type Page } from '@playwright/test';

export interface Point {
  x: number;
  y: number;
}

export interface Rect {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** The smallest target a spec clicks, in CSS px on screen each way. */
export const SMALLEST = 2;

/** The diagram point on the page, at the nearest whole CSS pixel. */
export async function toPage(page: Page, point: Point): Promise<Point> {
  const box = (await page.locator('canvas.af-canvas').boundingBox())!;
  const view = (await page.evaluate(() => window.__assuranceForge!.viewport))!;
  return { x: Math.round(box.x + point.x * view.scale + view.offsetX), y: Math.round(box.y + point.y * view.scale + view.offsetY) };
}

/**
 * Asserts the diagram rectangle `rect` is at least {@link SMALLEST} px each
 * way on screen, before a click on it: a fit that shrinks it fails here, the
 * same in every browser, not as a click that misses in some of them.
 */
export async function clickable(page: Page, rect: Rect, what: string): Promise<void> {
  const view = (await page.evaluate(() => window.__assuranceForge!.viewport))!;
  expect(rect.width * view.scale, `${what}: width on screen`).toBeGreaterThanOrEqual(SMALLEST);
  expect(rect.height * view.scale, `${what}: height on screen`).toBeGreaterThanOrEqual(SMALLEST);
}

/** The middle of `rect`. */
export const middle = (rect: Rect): Point => ({ x: rect.x + rect.width / 2, y: rect.y + rect.height / 2 });

/** The middle of `rect` on the page, once it is checked big enough to click ({@link clickable}). */
export async function middleOf(page: Page, rect: Rect, what: string): Promise<Point> {
  await clickable(page, rect, what);
  return toPage(page, middle(rect));
}

/**
 * Zooms in about the middle of `rect`, as Ctrl and the wheel do, until it is
 * at least `px` CSS px each way on screen: for a target the fitted view
 * draws too small to click, such as a module symbol.
 */
export async function zoomInOn(page: Page, rect: Rect, px = 8): Promise<void> {
  const scale = async () => (await page.evaluate(() => window.__assuranceForge!.viewport))!.scale;
  for (let step = 0; step < 10; step += 1) {
    const before = await scale();
    if (Math.min(rect.width, rect.height) * before >= px) return;
    const at = await toPage(page, middle(rect));
    await page.mouse.move(at.x, at.y);
    await page.keyboard.down('Control');
    await page.mouse.wheel(0, -50);
    await page.keyboard.up('Control');
    await expect.poll(scale).toBeGreaterThan(before);
  }
}
