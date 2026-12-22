// A change file and what it affects, in the overview (#1489): opened from
// the Review menu, shown over the pictures, followed by edits, and closed.

import { expect, test, type Page } from '@playwright/test';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const AXE = createRequire(import.meta.url).resolve('axe-core/axe.min.js');
const BASELINE = fileURLToPath(new URL('../../testdata/changes/braking-baseline-4.3.changes.json', import.meta.url));

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const overview = (page: Page) => page.getByTestId('overview');
const group = (page: Page, name: string) => overview(page).getByRole('region', { name, exact: true });
const choice = (page: Page, name: string) => page.getByRole('radio', { name, exact: true });

async function opened(page: Page, lang = 'en') {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto(`/?sample=assurance-forge-braking-example.sacm.xmi&lang=${lang}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** Review ▸ Open Change File…, and the file chosen. */
async function change(page: Page, file: Parameters<ReturnType<Page['getByTestId']>['setInputFiles']>[0] = BASELINE) {
  const chooser = page.waitForEvent('filechooser');
  await page.getByRole('menuitem', { name: 'Review', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Open Change File…' }).click();
  await (await chooser).setFiles(file);
}

test('a change file shows the reports to look at again, why, and what is not known', async ({ page }) => {
  await opened(page);
  await change(page);
  const head = group(page, 'What changed: Design baseline 4.3');
  await expect(head).toContainText('Made 2027-02-09');
  await expect(head.getByRole('heading')).toBeFocused();
  await expect(group(page, 'Changed').getByRole('listitem').first()).toContainText('4.2 → 4.3');
  const again = group(page, 'Evidence to look at again');
  await expect(again).toContainText('4 reports, under 11 goals');
  await expect(group(page, 'Not known')).toContainText('2 reports');
  await expect(group(page, 'Not known')).toContainText('Nothing says what they cover');
  await expect(overview(page)).toContainText('Rests on it: G1');
  await expect(page.getByText('Design baseline 4.3: 4 reports to look at again, 2 reports not known.')).toBeAttached();

  // A report says what of it changed, and leads to the evidence that cites it.
  const report = again.getByRole('button', { name: /FIT-07/ });
  await expect(report).toContainText('for G3, G6');
  await report.click();
  await expect(again).toContainText('New processor and its software');
  await again.getByRole('button', { name: /^Sn1/ }).click();
  await expect(overview(page)).toHaveCount(0);
  await expect.poll(async () => (await hook(page)).selected).toBe('Sn1');

  // It is held still, and the case has nothing to save.
  await choice(page, 'Overview').check();
  await expect(again).toBeVisible();
  await choice(page, 'Review').check();
  await expect(group(page, 'Reviewed with SCCG')).toBeVisible();
  await expect(again).toHaveCount(0);
  await choice(page, 'What changed').check();
  await expect(again).toBeVisible();

  await page.getByRole('button', { name: 'Close Change File' }).click();
  await expect(head).toHaveCount(0);
  await expect(overview(page).getByRole('heading', { name: 'To resolve' })).toBeFocused();
});

test('a file that is not a change file is refused with why, and leaves the one held', async ({ page }) => {
  await opened(page);
  await change(page, { name: 'other.json', mimeType: 'application/json', buffer: Buffer.from('{"format":"other"}') });
  await expect(page.getByText('The change file was not opened. It is another kind of file.')).toBeVisible();
  await expect(overview(page)).toHaveCount(0);
  await change(page);
  await expect(group(page, 'Evidence to look at again')).toBeVisible();
  await change(page, { name: 'later.json', mimeType: 'application/json', buffer: Buffer.from('{"format":"assurance-forge-changes","version":2}') });
  await expect(page.getByText('It is of a version of the format that is not supported: 2.')).toBeVisible();
  await expect(group(page, 'Evidence to look at again')).toContainText('4 reports');
});

for (const theme of ['light', 'dark'] as const) {
  test(`what a change affects has no accessibility violation, ${theme}`, async ({ page }) => {
    await page.emulateMedia({ colorScheme: theme });
    await opened(page);
    await change(page);
    await group(page, 'Evidence to look at again').getByRole('button', { name: /FIT-07/ }).click();
    await page.addScriptTag({ path: AXE });
    const found = await page.evaluate(async () => {
      const axe = (window as unknown as { axe: { run: (on: string) => Promise<{ violations: { id: string; nodes: { html: string }[] }[] }> } }).axe;
      return (await axe.run('[data-testid="overview"]')).violations.map((each) => `${each.id}: ${each.nodes.map((node) => node.html).join(' ')}`);
    });
    expect(found).toEqual([]);
  });
}
