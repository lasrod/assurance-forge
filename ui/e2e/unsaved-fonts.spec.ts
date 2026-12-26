// An edit in Japanese while the interface is in English (#1744): the core has
// it at once, and the page waits for the Japanese faces to draw it. Until they
// come, or when they never do, it is a change not saved as any other: marked,
// asked about before it is lost, and kept to recover.

import { readFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';
import { copies } from './recovery-copies';

const SAMPLE = 'sacm_example_core_argument.sacm.xmi';
const JAPANESE = /IBMPlexSansJP-(Regular|SemiBold)[^/]*\.(woff2|ttf)$/;
const STATEMENT = '制動機能は安全である';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const unsaved = (page: Page) => page.getByRole('alertdialog');

/** Opens the sample in English and types Japanese into the top claim's statement, not yet applied. */
async function typed(page: Page) {
  await page.goto(`/?sample=${SAMPLE}&lang=en`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem').first().click();
  await expect(page.getByTestId('element-identifier')).toHaveValue('cl_top');
  await page.getByTestId('element-statement').fill(STATEMENT);
}

/** The faces' files held on their way until the answer is called. */
async function held(page: Page): Promise<() => void> {
  let release = () => undefined as void;
  const released = new Promise<void>((resolve) => (release = resolve));
  await page.context().route(JAPANESE, async (route) => {
    await released;
    await route.continue();
  });
  return release;
}

async function file(page: Page, name: string | RegExp) {
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name }).click();
}

test('while the faces are on their way, the edit is marked, kept, and asked about by Close, Open and a dropped file', async ({ page }) => {
  const release = await held(page);
  await typed(page);
  await page.getByTestId('element-statement').press('Tab');
  await expect(page.getByTestId('modified')).toHaveText('Case not saved');
  // Not drawn yet: the faces are still held.
  expect((await hook(page)).diagram!.revision).toBe(1);
  await expect.poll(() => copies(page)).toEqual([SAMPLE]);

  await file(page, /^Close/);
  await expect(unsaved(page)).toBeVisible();
  await unsaved(page).getByRole('button', { name: 'Cancel' }).click();
  const chooser = page.waitForEvent('filechooser');
  await file(page, /^Open…/);
  await (await chooser).setFiles('../testdata/sacm/safety-case-sanitized-strict.sacm.xmi');
  await expect(unsaved(page)).toBeVisible();
  await unsaved(page).getByRole('button', { name: 'Cancel' }).click();
  await page.evaluate(() => {
    const data = new DataTransfer();
    data.items.add(new File(['<x/>'], 'other.sacm'));
    document.querySelector('.af-canvas-host')!.dispatchEvent(new DragEvent('drop', { bubbles: true, cancelable: true, dataTransfer: data }));
  });
  await expect(unsaved(page)).toBeVisible();
  await unsaved(page).getByRole('button', { name: 'Cancel' }).click();
  expect(await copies(page)).toEqual([SAMPLE]);

  release();
  await expect.poll(async () => (await hook(page)).diagram!.revision).toBe(2);
  await expect(page.getByTestId('modified')).toHaveText('Case not saved');
});

test('what is kept to recover while the faces are on their way holds the edit', async ({ page, context }) => {
  const release = await held(page);
  await typed(page);
  await page.getByTestId('element-statement').press('Tab');
  await expect.poll(() => copies(page)).toEqual([SAMPLE]);
  // Ended as a crash ends it.
  await page.close({ runBeforeUnload: false });
  release();
  const again = await context.newPage();
  await again.goto(`/?sample=${SAMPLE}&lang=en`);
  await again.getByRole('alertdialog').getByRole('button', { name: 'Restore' }).click();
  await expect.poll(async () => JSON.stringify((await hook(again))?.diagram?.diagram.nodes.find((node) => node.id === 'cl_top')?.text ?? null)).toContain('制動機能');
  await expect(again.getByTestId('modified')).toHaveText('Case not saved');
});

test('Close asks about an edit its own click applied, and Save there saves it with the faces still on their way', async ({ page }) => {
  await held(page);
  await typed(page);
  await file(page, /^Close/);
  await expect(unsaved(page)).toBeVisible();
  const download = page.waitForEvent('download');
  await unsaved(page).getByRole('button', { name: 'Save', exact: true }).click();
  expect((await download).suggestedFilename()).toBe(SAMPLE);
  expect(readFileSync(await (await download).path(), 'utf8')).toContain(STATEMENT);
  await expect(page.getByTestId('welcome')).toBeVisible();
});

test('when the faces cannot be fetched, that is said, and the edit is asked about and kept', async ({ page }) => {
  await page.context().route(JAPANESE, (route) => route.abort());
  await typed(page);
  await page.getByTestId('element-statement').press('Tab');
  await expect(page.getByTestId('status')).toContainText('The diagram could not be drawn: the Japanese fonts could not be loaded.');
  await expect(page.getByTestId('modified')).toHaveText('Case not saved');
  await expect.poll(() => copies(page)).toEqual([SAMPLE]);
  await file(page, /^Close/);
  await expect(unsaved(page)).toBeVisible();
  await unsaved(page).getByRole('button', { name: 'Cancel' }).click();
  await expect(page.getByTestId('element-statement')).toHaveValue(STATEMENT);
});
