// The review with linked files (SF-4 of docs/roadmap/modular-files.md, SF6):
// a proposal made with a linked file read is current only while that file is
// read with the same content. The report (ui/e2e/fixtures/linked.review.json,
// written by the core's test
// `sf6_a_review_report_records_the_linked_files_and_their_digests`) holds P1,
// made with linked-steering.sacm.xmi read; opened again, P1 waits until that
// file is read, and a file read with other content is said to have changed.

import { expect, test, type Page } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const SAMPLE = 'linked-case.sacm.xmi';
const STEERING = 'linked-steering.sacm.xmi';
const REPORT = readFileSync(fileURLToPath(new URL('./fixtures/linked.review.json', import.meta.url)), 'utf-8');
const STEERING_BYTES = readFileSync(fileURLToPath(new URL(`../../testdata/sacm/${STEERING}`, import.meta.url)), 'utf-8');
const SHOTS = 'test-results/sf4';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const panel = (page: Page) => page.getByTestId('review-panel');
const row = (page: Page, document: string) => page.locator(`[data-testid="linked-file"][data-document="${document}"]`);

async function opened(page: Page, language: 'en' | 'ja') {
  await page.setViewportSize({ width: 1280, height: 1000 });
  await page.addInitScript(() =>
    localStorage.setItem('assurance-forge.workspace.v3', JSON.stringify({ open: { start: true, end: true, bottom: true }, size: { bottom: 30 } })),
  );
  await page.goto(`/?sample=${SAMPLE}&theme=light&lang=${language}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await page.getByTestId('open-review-file').setInputFiles({ name: 'linked-case.review.json', mimeType: 'application/json', buffer: Buffer.from(REPORT) });
  const name = /^(Review|レビュー)( ?[(（]\d+[)）])?$/;
  await page.getByRole('tab', { name }).or(page.getByRole('button', { name })).filter({ visible: true }).first().click();
  await expect(panel(page)).toBeVisible();
}

/** Reads the steering file through the Linked Files dialog, with `text` as its content. */
async function read(page: Page, text: string) {
  await page.getByTestId('linked-status').click();
  const chooser = page.waitForEvent('filechooser');
  await row(page, STEERING).getByTestId('linked-choose').click();
  await (await chooser).setFiles({ name: STEERING, mimeType: 'application/xml', buffer: Buffer.from(text) });
}

async function chooseP1(page: Page) {
  const p1 = panel(page)
    .getByRole('listbox', { name: /^(Review|レビュー)$/ })
    .getByRole('option', { name: /^P1 ·/ });
  await p1.scrollIntoViewIfNeeded();
  await p1.click();
}

test('a proposal made with a linked file waits until it is read as it was, and says which file', async ({ page }) => {
  await opened(page, 'en');
  await chooseP1(page);
  const held = page.getByTestId('review-proposal-held');
  const words = 'It was made with linked-steering.sacm.xmi, which is not read now as it was: it changed, is missing, or has not been read again.';
  await expect(held).toHaveText(words);

  // Read with other content: still stale, and the file is said to have changed.
  await read(page, STEERING_BYTES.replace('The steering system is acceptably safe.', 'The steering system is safe.'));
  await expect(row(page, STEERING).getByTestId('linked-state')).toHaveText('Read, changed since the review or recovery copy recorded it');
  await page.screenshot({ path: `${SHOTS}/linked-changed-en.png` });
  await page.getByTestId('linked-close').click();
  await chooseP1(page);
  await expect(held).toHaveText(words);
  // The case did not change: only the file is said.
  await expect(page.getByTestId('review-proposal-stale')).toHaveText(words);
  await expect(page.getByTestId('review-proposal')).toContainText('linked file changed');
  await page.screenshot({ path: `${SHOTS}/proposal-stale-linked-en.png` });

  // Opened again and read as it was: current, and nothing is said.
  await opened(page, 'en');
  await read(page, STEERING_BYTES);
  await expect(row(page, STEERING).getByTestId('linked-state')).toHaveText('Read');
  await page.getByTestId('linked-close').click();
  await chooseP1(page);
  await expect(held).toHaveCount(0);
});

test('the same in Japanese', async ({ page }) => {
  await opened(page, 'ja');
  await read(page, STEERING_BYTES.replace('The steering system is acceptably safe.', 'The steering system is safe.'));
  await expect(row(page, STEERING).getByTestId('linked-state')).toHaveText('読み込み済み (レビューまたは復旧用コピーの記録時から変更あり)');
  await page.screenshot({ path: `${SHOTS}/linked-changed-ja.png` });
  await page.getByTestId('linked-close').click();
  await chooseP1(page);
  await expect(page.getByTestId('review-proposal-held')).toContainText('linked-steering.sacm.xmi');
  await page.screenshot({ path: `${SHOTS}/proposal-stale-linked-ja.png` });
});
