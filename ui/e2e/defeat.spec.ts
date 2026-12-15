// Defeat read and drawn (DF3, DF4, DF7; G5 of the challenges plan): GSN's
// defeated decorator, a cross over a defeated node and one across a
// defeated line's first edge, in the core's one geometry, and a defeated
// Claim whose kind the file does not record said in the Problems panel in
// English and Japanese, and a defeat no challenge targets a warning there
// (G7, DF6). Screenshots for the pull request go to
// test-results/defeat/, which is not committed.

import { expect, test, type Page } from '@playwright/test';
import { zoomInOn } from './canvasPoint';
import { wholeCase } from './wholeCase';

const SAMPLE = 'defeat.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const revision = async (page: Page) => (await hook(page))?.revision;
const canvas = (page: Page) => page.locator('canvas.af-canvas');

async function opened(page: Page, query: string) {
  await page.setViewportSize({ width: 1600, height: 1000 });
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(() => revision(page)).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  // A case of several modules opens on them (#1304): these tests work in the whole case.
  await wholeCase(page, { ifModules: true });
}

/** The colour the canvas painted at a diagram point, as r + g + b. */
async function painted(page: Page, point: { x: number; y: number }) {
  return canvas(page).evaluate((element: HTMLCanvasElement, at) => {
    const view = window.__assuranceForge!.viewport!;
    const ratio = element.width / element.getBoundingClientRect().width;
    const x = Math.round((at.x * view.scale + view.offsetX) * ratio);
    const y = Math.round((at.y * view.scale + view.offsetY) * ratio);
    if (x < 0 || y < 0 || x >= element.width || y >= element.height) return null;
    const pixel = element.getContext('2d')!.getImageData(x, y, 1, 1).data;
    return pixel[0] + pixel[1] + pixel[2];
  }, point);
}

test('a defeated node and a defeated line are drawn with the cross', async ({ page, browserName }) => {
  await opened(page, '&theme=light&lang=en');
  const { diagram } = await hook(page);
  const crossed = diagram!.diagram.nodes
    .filter((node) => node.decorators.some((decorator) => decorator.type === 'defeated'))
    .map((node) => node.id)
    .sort();
  expect(crossed).toEqual(['A1', 'AA1', 'AG2', 'AG3', 'G2', 'G3', 'G4', 'G5', 'J1']);
  const lines = diagram!.diagram.edges.filter((edge) => edge.cross);
  expect(lines.map((edge) => edge.relationship).sort()).toEqual(['CH4', 'E1', 'I2', 'X1']);
  // A defeated line keeps its kind: support, context and challenge.
  expect(Object.fromEntries(lines.map((edge) => [edge.relationship, edge.kind]))).toEqual({
    CH4: 'challenge',
    E1: 'supportedBy',
    I2: 'supportedBy',
    X1: 'inContextOf',
  });

  // The canvas paints each line's cross: near the end of a stroke, off the
  // line itself, the line's colour where the ground is otherwise.
  const bounds = diagram!.diagram.bounds;
  const ground = await painted(page, { x: bounds.x + 2, y: bounds.y + 2 });
  expect(ground).not.toBeNull();
  for (const edge of lines) {
    const [[a, b]] = edge.cross!.strokes;
    const near = { x: a.x + (b.x - a.x) * 0.15, y: a.y + (b.y - a.y) * 0.15 };
    const at = await painted(page, near);
    expect(at, edge.relationship).not.toBeNull();
    expect(at!, edge.relationship).toBeLessThan(ground! - 200);
  }

  if (browserName === 'chromium') {
    await canvas(page).screenshot({ path: 'test-results/defeat/defeat-light.png' });
    await page.screenshot({ path: 'test-results/defeat/defeat-light-page.png' });
    // Near enough to read: G6 with its defeated evidence and challenge.
    const g6 = diagram!.diagram.nodes.find((node) => node.id === 'G6')!;
    await zoomInOn(page, g6.shape.rect, 90);
    await canvas(page).screenshot({ path: 'test-results/defeat/defeat-light-near.png' });
  }
});

test('the cross is drawn in the dark theme too', async ({ page, browserName }) => {
  await opened(page, '&theme=dark&lang=en');
  const { diagram } = await hook(page);
  const bounds = diagram!.diagram.bounds;
  const ground = await painted(page, { x: bounds.x + 2, y: bounds.y + 2 });
  for (const edge of diagram!.diagram.edges.filter((line) => line.cross)) {
    const [[a, b]] = edge.cross!.strokes;
    const at = await painted(page, { x: a.x + (b.x - a.x) * 0.15, y: a.y + (b.y - a.y) * 0.15 });
    expect(at!, edge.relationship).toBeGreaterThan(ground! + 200);
  }
  if (browserName === 'chromium') await canvas(page).screenshot({ path: 'test-results/defeat/defeat-dark.png' });
});

test('a defeated claim of no recorded kind is said in the Problems panel', async ({ page }) => {
  await opened(page, '&lang=en');
  await page.getByTestId('problem-counts').click();
  const rows = page.getByRole('listbox', { name: 'Problems' }).getByRole('option');
  await expect(rows.filter({ hasText: /G5 is drawn neutral: it is defeated with no record of its kind/ })).toHaveCount(1);
  // AF-VIEW-011 is retired: no defeated line is reported as not drawn.
  await expect(rows.filter({ hasText: /AF-VIEW-011/ })).toHaveCount(0);
});

test('a defeat no challenge targets is a warning in the Problems panel', async ({ page }) => {
  // G7 (DF6): each defeated node, then each defeated line, that no challenge
  // targets; G2, I2 and E1 are challenged, and an away element shows a
  // defeat without being defeated on its own (DF7).
  await opened(page, '&lang=en');
  await page.getByTestId('problem-counts').click();
  const rows = page.getByRole('listbox', { name: 'Problems' }).getByRole('option');
  const unchallenged = rows.filter({ hasText: /is marked defeated, but no challenge targets it\./ });
  await expect(unchallenged).toHaveCount(7);
  await expect(rows.filter({ hasText: 'Assumption A1 is marked defeated, but no challenge targets it.' })).toHaveCount(1);
  await expect(rows.filter({ hasText: 'The line from Goal G1 to Context C1 is marked defeated, but no challenge targets it.' })).toHaveCount(1);
  await expect(unchallenged.filter({ hasText: /\b(G2|AG2|AG3|AA1)\b/ })).toHaveCount(0);
  // The challenged lines I2 and E1 are not reported.
  await expect(unchallenged.filter({ hasText: /The line from Goal G1 to Goal G4|The line from Goal G6 to Solution Sn1/ })).toHaveCount(0);
  // A warning, under the defeated decorator's requirement.
  await expect(unchallenged.first()).toContainText('AF-GSN-034');
  await expect(unchallenged.first()).toContainText('GSN3-DIA-007');
});

test('the Problems panel says it in Japanese', async ({ page, browserName }) => {
  await opened(page, '&lang=ja&theme=light');
  await page.getByTestId('problem-counts').click();
  const rows = page.getByRole('listbox', { name: '問題' }).getByRole('option');
  await expect(rows.filter({ hasText: /G5 は反駁済みで元の要素の種類がファイルに記録されていない/ })).toHaveCount(1);
  await expect(rows.filter({ hasText: /反駁済みですが、これを対象とする異議がありません。/ })).toHaveCount(7);
  if (browserName === 'chromium') await page.screenshot({ path: 'test-results/defeat/defeat-ja-problems.png' });
});
