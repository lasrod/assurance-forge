// Text typed in Element Properties and not yet applied is kept when the
// window narrows (#1251): DATUM's Workspace draws its panels anew when the
// width changes its tier, as 200% zoom does too, and the field goes with the
// focus in it. What was typed is applied once, as when the field is left,
// and never to another file.

import { expect, test, type Page } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { wait } from './waits';

const ENGLISH_ONLY = 'languages-en.sacm.xmi';
const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const revision = async (page: Page) => (await hook(page))?.revision;
const resize = (page: Page, width: number) => page.setViewportSize({ width, height: 900 });

/** Selects a node by a click on its centre, as drawn. */
async function pick(page: Page, id: string) {
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  const box = (await page.locator('canvas.af-canvas').boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
  const view = state.viewport!;
  await page.mouse.click(box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY);
  await expect(page.getByTestId('element-identifier')).toHaveValue(id);
}

async function selected(page: Page, sample: string, id: string, language: 'en' | 'ja' = 'en', more = '') {
  await resize(page, 1280);
  await page.goto(`/?sample=${sample}&lang=${language}${more}`);
  await expect.poll(() => revision(page)).toBe(1);
  await pick(page, id);
}

/** Types ` DRAFT` at the end of a field, the focus left in it, and answers the whole text. */
async function typeAtEnd(page: Page, testId: string) {
  const field = page.getByTestId(testId);
  await field.click();
  await field.press('ControlOrMeta+End');
  await field.press('End');
  await page.keyboard.type(' DRAFT');
  await expect(field).toHaveValue(/ DRAFT$/);
  await expect(field).toBeFocused();
  return field.inputValue();
}

/** The window narrowed, which takes the panel away, and widened again. */
async function narrowAndWiden(page: Page, testId: string) {
  await resize(page, 640);
  await expect(page.getByTestId(testId)).toHaveCount(0);
  await expect.poll(() => revision(page)).toBe(2);
  await resize(page, 1280);
}

for (const field of ['element-statement', 'element-name']) {
  test(`${field}: what is typed is applied once when the window narrows, and is there when it widens`, async ({ page }) => {
    await selected(page, 'prechecks.sacm.xmi', 'G3');
    const text = await typeAtEnd(page, field);
    expect(await revision(page)).toBe(1);
    await narrowAndWiden(page, field);
    await expect(page.getByTestId(field)).toHaveValue(text);
    expect(await revision(page)).toBe(2);
  });
}

test('a name with its language is applied with it, once', async ({ page }) => {
  await selected(page, ENGLISH_ONLY, 'G1', 'ja');
  const choice = page.getByRole('radiogroup', { name: '名前の言語' });
  await choice.getByRole('radio', { name: '日本語' }).check();
  const name = page.getByTestId('element-name');
  await name.fill('制動は十分に安全である');
  expect(await revision(page)).toBe(1);
  await narrowAndWiden(page, 'element-name');
  await expect(name).toHaveValue('制動は十分に安全である');
  await expect(name).toHaveAttribute('lang', 'ja');
  expect(await revision(page)).toBe(2);
});

test('a text put back with Escape is not applied when the window narrows', async ({ page }) => {
  await selected(page, 'prechecks.sacm.xmi', 'G3');
  await typeAtEnd(page, 'element-statement');
  await page.keyboard.press('Escape');
  await resize(page, 640);
  await expect(page.getByTestId('element-statement')).toHaveCount(0);
  await resize(page, 1280);
  await expect(page.getByTestId('element-statement')).not.toHaveValue(/DRAFT/);
  expect(await revision(page)).toBe(1);
});

/** The English case again under another name, so it holds a G1 a text could be written to. */
async function openNext(page: Page) {
  const buffer = readFileSync(new URL(`../../testdata/sacm/${ENGLISH_ONLY}`, import.meta.url));
  await page.getByTestId('open-file').setInputFiles({ name: 'next.sacm.xmi', mimeType: 'application/xml', buffer });
}

const sent = (page: Page, from = 0) => page.evaluate((at) => (window.__assuranceForgeSent ?? []).slice(at).map((call) => call.method), from);

test('text typed in one file is never applied to the file opened after it', async ({ page }) => {
  await selected(page, ENGLISH_ONLY, 'G1');
  await typeAtEnd(page, 'element-statement');
  await openNext(page);
  await expect(page.getByText('next.sacm.xmi').first()).toBeVisible();
  await expect(page.getByTestId('element-statement')).toHaveCount(0);
  await pick(page, 'G1');
  await expect(page.getByTestId('element-statement')).not.toHaveValue(/DRAFT/);
  // No text was sent to the core; opening the file made the revision.
  expect(await sent(page)).not.toContain('setText');
});

test('text typed is not applied to a file still being opened, which the core holds before the page shows it', async ({ page }) => {
  test.slow();
  await selected(page, ENGLISH_ONLY, 'G1', 'en', '&slowOpen=600');
  await typeAtEnd(page, 'element-statement');
  const before = (await sent(page)).length;
  await openNext(page);
  await expect.poll(() => sent(page, before), { intervals: [10] }).toContain('open');
  await resize(page, 640);
  await expect(page.getByTestId('element-statement')).toHaveCount(0);
  await expect(page.getByText('next.sacm.xmi').first()).toBeAttached({ timeout: wait(20_000) });
  expect(await sent(page)).not.toContain('setText');
});
