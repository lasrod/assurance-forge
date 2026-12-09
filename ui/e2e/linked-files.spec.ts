// Linked files (SF-1 of docs/roadmap/modular-files.md): a case that cites
// other files by `href` says how many are not read; File ▸ Linked Files…
// and that status open a dialog listing each; in the browser the user picks
// each file, or drops it on its row, and only a file of the name the case
// cites is read. Nothing is read without that choice.

import { expect, test, type Page } from '@playwright/test';

const SAMPLE = 'linked-case.sacm.xmi';
const LINKED = '../testdata/sacm/linked-steering.sacm.xmi';
const SHOTS = 'test-results/sf';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const rows = (page: Page) => page.getByTestId('linked-file');
const row = (page: Page, document: string) => page.locator(`[data-testid="linked-file"][data-document="${document}"]`);

async function opened(page: Page, language = 'en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}&theme=light&lang=${language}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

test('a case that cites other files says so, and reads one only once the user picks it', async ({ page }) => {
  await opened(page);
  const status = page.getByTestId('linked-status');
  await expect(status).toHaveText('2 linked files not read');
  await status.click();
  const dialog = page.getByRole('dialog', { name: 'Linked files' });
  await expect(dialog).toBeVisible();
  await expect(rows(page)).toHaveCount(2);
  await expect(row(page, 'linked-steering.sacm.xmi').getByTestId('linked-state')).toHaveText('Not read');
  await expect(row(page, 'linked-steering.sacm.xmi')).toContainText('6 citations');
  // The browser knows no folder: each is chosen, none read from a path.
  await expect(dialog.getByTestId('linked-read')).toHaveCount(0);
  await page.screenshot({ path: `${SHOTS}/web-linked-files-ask.png` });

  // A file of another name is not read.
  let chooser = page.waitForEvent('filechooser');
  await row(page, 'linked-steering.sacm.xmi').getByTestId('linked-choose').click();
  await (await chooser).setFiles('../testdata/sacm/sample.sacm.xmi');
  await expect(page.getByTestId('status')).toHaveText('The file chosen is named sample.sacm.xmi, not linked-steering.sacm.xmi: it was not read.');
  await expect(row(page, 'linked-steering.sacm.xmi').getByTestId('linked-state')).toHaveText('Not read');

  // The file it names is.
  chooser = page.waitForEvent('filechooser');
  await row(page, 'linked-steering.sacm.xmi').getByTestId('linked-choose').click();
  await (await chooser).setFiles(LINKED);
  await expect(row(page, 'linked-steering.sacm.xmi').getByTestId('linked-state')).toHaveText('Read');
  await expect(row(page, 'linked-steering.sacm.xmi').getByTestId('linked-choose')).toHaveCount(0);
  await expect(page.getByTestId('status')).toHaveText('Read linked-steering.sacm.xmi, read-only.');
  await page.screenshot({ path: `${SHOTS}/web-linked-files-read.png` });

  // The other is still not read; closing leaves the status saying so.
  await dialog.getByTestId('linked-close').click();
  await expect(status).toHaveText('1 linked file not read');

  // Opened again, it asks again: nothing is kept.
  await page.reload();
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect(page.getByTestId('linked-status')).toHaveText('2 linked files not read');
});

test('a file dropped on its row is read, and File ▸ Linked Files… opens the list', async ({ page }) => {
  await opened(page);
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Linked Files…' }).click();
  await expect(page.getByRole('dialog', { name: 'Linked files' })).toBeVisible();
  const bytes = await page.evaluate(async () => Array.from(new Uint8Array(await (await fetch('/samples/linked-steering.sacm.xmi')).arrayBuffer())));
  const transfer = await page.evaluateHandle((data) => {
    const dropped = new DataTransfer();
    dropped.items.add(new File([new Uint8Array(data)], 'linked-steering.sacm.xmi', { type: 'application/xml' }));
    return dropped;
  }, bytes);
  await row(page, 'linked-steering.sacm.xmi').dispatchEvent('drop', { dataTransfer: transfer });
  await expect(row(page, 'linked-steering.sacm.xmi').getByTestId('linked-state')).toHaveText('Read');
  // The case open is still the case: the drop opened nothing.
  expect((await hook(page)).revision).toBe(1);
  // Nor does a drop on a row already read, which takes none, or between rows.
  await row(page, 'linked-steering.sacm.xmi').dispatchEvent('drop', { dataTransfer: transfer });
  await page.getByTestId('linked-files').dispatchEvent('drop', { dataTransfer: transfer });
  await page.waitForTimeout(300);
  expect((await hook(page)).revision).toBe(1);
  await expect(page.getByRole('dialog', { name: 'Linked files' })).toBeVisible();
});

test('the list in Japanese', async ({ page }) => {
  await opened(page, 'ja');
  await expect(page.getByTestId('linked-status')).toHaveText('未読のリンクされたファイル 2 件');
  await page.getByTestId('linked-status').click();
  await expect(page.getByRole('dialog', { name: 'リンクされたファイル' })).toBeVisible();
  await expect(row(page, 'linked-absent.sacm.xmi').getByTestId('linked-state')).toHaveText('未読');
  await page.screenshot({ path: `${SHOTS}/web-linked-files-ask-ja.png` });
});

test('a case that cites no other file has nothing to list', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto('/?sample=sample.sacm.xmi&theme=light&lang=en');
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect(page.getByTestId('linked-status')).toHaveCount(0);
});
