import { expect, test, type Page } from '@playwright/test';
import { wholeCase } from './wholeCase';

async function opened(page: Page, sample: string, query = '') {
  await page.goto(`/?sample=${sample}${query}`);
  await expect.poll(() => page.evaluate(() => window.__assuranceForge?.revision)).toBe(1);
  // A case of several modules opens on them (#1304): these tests work in the whole case.
  await wholeCase(page, { ifModules: true });
}

/** Every line of node text measured by the browser against the core's measurement. */
async function textErrors(page: Page) {
  return page.evaluate(() => {
    const state = window.__assuranceForge;
    const context = document.createElement('canvas').getContext('2d');
    if (!state?.diagram || !context) return null;
    // The canvas's stacks (DATUM decisions 0021 and 0027).
    const text = "'DATUM Measured Sans', 'DATUM Measured Sans JP'";
    const identifier = `'DATUM Measured Mono', ${text}`;
    // How much wider the browser draws a line than the core measured it, and
    // how much narrower, each with the line it is largest on.
    let wider = 0;
    let widest = '';
    let narrower = 0;
    let narrowest = '';
    let lines = 0;
    for (const node of state.diagram.diagram.nodes) {
      for (const line of node.text) {
        context.font = `${line.weight} ${line.size}px ${line.role === 'identifier' ? identifier : text}`;
        const difference = context.measureText(line.text).width - line.width;
        lines += 1;
        if (difference > wider) {
          wider = difference;
          widest = line.text;
        }
        if (-difference > narrower) {
          narrower = -difference;
          narrowest = line.text;
        }
      }
    }
    return { wider, widest, narrower, narrowest, lines };
  });
}

// The plan's budget: the browser's width within 1.5 px of the core's, for every
// line. Browsers kern Japanese three ways, so the core measures it on the safe
// side (#1015): no browser draws a line wider than measured, beyond the rounding
// of its Latin runs (Firefox's is up to 0.04 px), and none more than 3 px
// narrower. That holds this sample, whose tightest line is 2.1 px narrower in
// WebKit; a sample that kerns tighter may raise it, never the wider bound.
for (const [name, sample, query, wider, narrower] of [
  ['English', 'sacm_example_core_argument.sacm.xmi', '', 1.5, 1.5],
  ['English, the large case', 'safety-case-sanitized-strict.sacm.xmi', '', 1.5, 1.5],
  ['Japanese', 'oasc-ja.sacm.xmi', '&lang=ja', 0.25, 3],
] as const) {
  test(`text widths match the browser's: ${name}`, async ({ page }) => {
    await opened(page, sample, query);
    const result = await textErrors(page);
    expect(result).not.toBeNull();
    expect(result!.lines).toBeGreaterThan(10);
    expect(result!.wider, `widest line: ${result!.widest}`).toBeLessThanOrEqual(wider);
    expect(result!.narrower, `narrowest line: ${result!.narrowest}`).toBeLessThanOrEqual(narrower);
  });
}

for (const theme of ['light', 'dark']) {
  test(`the core sample is drawn as before, ${theme}`, async ({ page, browserName }) => {
    test.skip(browserName !== 'chromium', 'screenshots are compared in one browser');
    await page.setViewportSize({ width: 1280, height: 800 });
    await opened(page, 'sacm_example_core_argument.sacm.xmi', `&theme=${theme}&lang=en`);
    await expect(page.getByRole('img', { name: 'GSN diagram' })).toHaveScreenshot(`core-${theme}.png`, { maxDiffPixels: 20 });
  });
}

test('switching the theme draws the canvas again in its colours', async ({ page }) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi', '&theme=light');
  const ground = () =>
    page.getByRole('img', { name: 'GSN diagram' }).evaluate((canvas: HTMLCanvasElement) => {
      const pixel = canvas.getContext('2d')!.getImageData(2, 2, 1, 1).data;
      return pixel[0] + pixel[1] + pixel[2];
    });
  const light = await ground();
  const paints = await page.evaluate(() => window.__assuranceForge?.paints ?? 0);
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Appearance' }).click();
  await page.getByRole('menuitem', { name: 'Theme' }).click();
  await page.getByRole('menuitemradio', { name: 'Dark' }).click();
  await expect.poll(() => page.evaluate(() => window.__assuranceForge?.paints ?? 0)).toBeGreaterThan(paints);
  await expect.poll(ground).toBeLessThan(light - 200);
});

test('the diagram text follows the user\'s text size', async ({ page }) => {
  // A larger browser text size: DATUM's type tokens are in rem.
  await page.addInitScript(() => {
    document.addEventListener('DOMContentLoaded', () => {
      document.documentElement.style.fontSize = '20px';
    });
  });
  await opened(page, 'sacm_example_core_argument.sacm.xmi', '&lang=en');
  const size = () =>
    page.evaluate(() => window.__assuranceForge?.diagram?.diagram.nodes[0].text.find((line) => line.role === 'statement')?.size);
  // type.control is 0.875rem: 17.5 px at a 20 px root.
  await expect.poll(size).toBe(17.5);
});
