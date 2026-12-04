// Multiplicity and optionality read and drawn (R18, E13; goal G2 of the
// pattern plan): GSN's solid and hollow balls on their lines just before
// the arrowhead, a solid ball's label beside it, in the core's one
// geometry, and what the file records that is not drawn said in the
// Problems panel in English and Japanese.

import { expect, test, type Page } from '@playwright/test';

const PATTERN = 'pattern.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const revision = async (page: Page) => (await hook(page))?.revision;
const canvas = (page: Page) => page.locator('canvas.af-canvas');

async function opened(page: Page, sample: string, query = '') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}${query}`);
  await expect.poll(() => revision(page)).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** The balls as the core lays them out: from, to, kind and label. */
async function balls(page: Page) {
  const { diagram } = await hook(page);
  return diagram!.diagram.edges
    .flatMap((edge) => (edge.multiplicity ? [[edge.from, edge.to, edge.multiplicity.kind, edge.multiplicity.label?.text ?? null]] : []))
    .sort((a, b) => `${a[0]} ${a[1]}`.localeCompare(`${b[0]} ${b[1]}`));
}

/**
 * The colour the canvas painted at a diagram point, as r + g + b; null when
 * the point is not on the canvas, where nothing is read.
 */
async function painted(page: Page, point: { x: number; y: number }) {
  return canvas(page).evaluate((element: HTMLCanvasElement, at) => {
    const state = window.__assuranceForge!;
    const view = state.viewport!;
    const ratio = element.width / element.getBoundingClientRect().width;
    const x = Math.round((at.x * view.scale + view.offsetX) * ratio);
    const y = Math.round((at.y * view.scale + view.offsetY) * ratio);
    if (x < 0 || y < 0 || x >= element.width || y >= element.height) return null;
    const pixel = element.getContext('2d')!.getImageData(x, y, 1, 1).data;
    return pixel[0] + pixel[1] + pixel[2];
  }, point);
}

test('the 99-command pattern draws a solid ball with its label, and a hollow ball without', async ({ page }) => {
  await opened(page, PATTERN, '&theme=light&lang=en');
  expect(await balls(page)).toEqual([
    ['G2', 'C2', 'many', 'one per threat'],
    ['G2', 'G4', 'optional', null],
    ['G3', 'Sn1', 'many', null],
    ['S1', 'G2', 'many', 'one per command (99)'],
  ]);
  // The labels are measured by the browser as the core measured them.
  const widths = await page.evaluate(() => {
    const context = document.createElement('canvas').getContext('2d')!;
    const identifier = "'DATUM Measured Mono', 'DATUM Measured Sans', 'DATUM Measured Sans JP'";
    return window.__assuranceForge!.diagram!.diagram.edges.flatMap((edge) => {
      const label = edge.multiplicity?.label;
      if (!label) return [];
      context.font = `${label.weight} ${label.size}px ${identifier}`;
      return [Math.abs(context.measureText(label.text).width - label.width)];
    });
  });
  expect(widths).toHaveLength(2);
  for (const error of widths) expect(error).toBeLessThanOrEqual(1.5);

  // The diagram opens fitted, every ball in view: read the canvas. The
  // solid ball is painted in the line's colour at its centre, the hollow
  // one in the ground's.
  const { diagram } = await hook(page);
  const ground = await painted(page, { x: diagram!.diagram.bounds.x + 2, y: diagram!.diagram.bounds.y + 2 });
  const solid = diagram!.diagram.edges.find((edge) => edge.from === 'S1' && edge.to === 'G2')!.multiplicity!;
  const hollow = diagram!.diagram.edges.find((edge) => edge.from === 'G2' && edge.to === 'G4')!.multiplicity!;
  const [atGround, atSolid, atHollow] = [ground, await painted(page, solid.centre), await painted(page, hollow.centre)];
  expect([atGround, atSolid, atHollow]).not.toContain(null);
  expect(atSolid!).toBeLessThan(atGround! - 300);
  expect(atHollow!).toBeGreaterThan(atGround! - 60);
});

for (const theme of ['light', 'dark']) {
  test(`the pattern is drawn in the ${theme} theme`, async ({ page, browserName }, info) => {
    test.skip(browserName !== 'chromium', 'screenshots are looked at in one browser');
    await opened(page, PATTERN, `&theme=${theme}&lang=en`);
    // Something was drawn, in the theme's ground.
    await expect.poll(async () => (await hook(page)).paints).toBeGreaterThan(0);
    await canvas(page).screenshot({ path: info.outputPath(`pattern-${theme}.png`) });
  });
}

test('the label follows the language shown', async ({ page, browserName }, info) => {
  await opened(page, PATTERN, '&theme=light&lang=ja');
  expect(await balls(page)).toContainEqual(['S1', 'G2', 'many', 'コマンドごとに 1 つ (99)']);
  if (browserName === 'chromium') await canvas(page).screenshot({ path: info.outputPath('pattern-ja.png') });
});

test('what the file records and the diagram does not draw is said in the Problems panel', async ({ page }) => {
  await opened(page, 'multiplicity.sacm.xmi', '&lang=en');
  await page.getByTestId('problem-counts').getByRole('button').click();
  const rows = page.getByRole('listbox', { name: 'Problems' }).getByRole('option');
  await expect(rows.filter({ hasText: /The multiplicity of .*Unknown is not drawn: its value/ })).toHaveCount(1);
  await expect(rows.filter({ hasText: /The multiplicity of .*Shared is not drawn: several lines reach it/ })).toHaveCount(1);
  await expect(rows.filter({ hasText: /The multiplicity label of .*TwoLabels is not drawn/ })).toHaveCount(1);
});

test('the Problems panel says it in Japanese', async ({ page }) => {
  await opened(page, 'multiplicity.sacm.xmi', '&lang=ja');
  await page.getByTestId('problem-counts').getByRole('button').click();
  const rows = page.getByRole('listbox', { name: '問題' }).getByRole('option');
  await expect(rows.filter({ hasText: /Shared の多重度は描いていません/ })).toHaveCount(1);
});
