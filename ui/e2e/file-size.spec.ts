import { expect, test, type Page } from '@playwright/test';

// #910 (SD14, ASVS V5.2.1): a file dropped or chosen over its cap is
// refused by its size, as the core refuses it, and never read whole into
// the tab. The files are made in the page, of zeros, rather than kept in
// the repository.

/** libSACM's 32 MiB, and the review report's 64 MiB. */
const CASE_BYTES_MAX = 32 * 1024 * 1024;
const REPORT_BYTES_MAX = 64 * 1024 * 1024;

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge);

/** Counts each read of a blob larger than `over` bytes, in the page. */
async function countLargeReads(page: Page, over: number) {
  await page.evaluate((over) => {
    const read = Blob.prototype.arrayBuffer;
    const counted = window as unknown as { largeReads: number };
    counted.largeReads = 0;
    Blob.prototype.arrayBuffer = function (this: Blob) {
      if (this.size > over) counted.largeReads += 1;
      return read.call(this);
    };
  }, over);
}

const largeReads = (page: Page) => page.evaluate(() => (window as unknown as { largeReads: number }).largeReads);

/** A file of `size` zeros named `name`, made in the page, in a DataTransfer. */
function files(page: Page, name: string, size: number) {
  return page.evaluateHandle(
    ({ name, size }) => {
      const data = new DataTransfer();
      data.items.add(new File([new Uint8Array(size)], name, { type: 'application/xml' }));
      return data;
    },
    { name, size },
  );
}

test('a case dropped over its cap is refused by its size, unread, and nothing is open after it', async ({ page }) => {
  // Something is open and drawn first, so the refusal must clear it.
  await page.goto('/?sample=sacm_example_core_argument.sacm.xmi');
  await expect.poll(async () => (await hook(page))?.drawn).toEqual({ nodes: 8, edges: 7 });
  await countLargeReads(page, CASE_BYTES_MAX);
  const dropped = await files(page, 'huge.sacm.xmi', CASE_BYTES_MAX + 1);
  await page.locator('.af-workspace').dispatchEvent('drop', { dataTransfer: dropped });
  await expect(page.getByTestId('status')).toContainText(
    'Not opened: The file passes a limit of what this version reads: its size, depth, elements, namespaces, attributes, or what reading it reports. (size: 33554433, max: 33554432) [SACM-SEC-003]',
  );
  await expect.poll(async () => (await hook(page))?.drawn).toEqual({ nodes: 0, edges: 0 });
  await expect(page.getByTestId('welcome')).toBeVisible();
  expect(await largeReads(page)).toBe(0);
});

test('a case at its cap is read, and refused by what it holds', async ({ page }) => {
  await page.goto('/');
  await countLargeReads(page, CASE_BYTES_MAX - 1);
  const dropped = await files(page, 'zeros.sacm.xmi', CASE_BYTES_MAX);
  await page.locator('.af-workspace').dispatchEvent('drop', { dataTransfer: dropped });
  await expect(page.getByTestId('status')).toContainText('Not opened:');
  await expect(page.getByTestId('status')).not.toContainText('size: ');
  expect(await largeReads(page)).toBe(1);
});

test('the refusal is in Japanese in the Japanese interface', async ({ page }) => {
  await page.goto('/?lang=ja');
  const dropped = await files(page, 'huge.sacm.xmi', CASE_BYTES_MAX + 1);
  await page.locator('.af-workspace').dispatchEvent('drop', { dataTransfer: dropped });
  await expect(page.getByTestId('status')).toContainText(
    '開けませんでした: ファイルがこのバージョンで読める上限（大きさ、深さ、要素・名前空間・属性の数、読み込みで報告する量）を超えています。 (size: 33554433, max: 33554432) [SACM-SEC-003]',
  );
});

test('a review report chosen over its cap is refused by its size, unread', async ({ page }) => {
  await page.goto('/?sample=sacm_example_core_argument.sacm.xmi');
  await expect.poll(async () => (await hook(page))?.drawn).toEqual({ nodes: 8, edges: 7 });
  await countLargeReads(page, REPORT_BYTES_MAX);
  const chosen = await files(page, 'huge.review.json', REPORT_BYTES_MAX + 1);
  await page.getByTestId('open-review-file').evaluate((input: HTMLInputElement, data: DataTransfer) => {
    input.files = data.files;
    input.dispatchEvent(new Event('change', { bubbles: true }));
  }, chosen);
  await expect(page.getByTestId('status')).toContainText(
    'The review report was not opened. The report is too large to read. Its size in bytes is 67108865; the limit is 67108864.',
  );
  // The case stays open: only the report was refused.
  await expect.poll(async () => (await hook(page))?.drawn).toEqual({ nodes: 8, edges: 7 });
  expect(await largeReads(page)).toBe(0);
});

// #1681: a small file can ask for gigabytes, and ended the core in the page.
// Each is made in the page, so that no such file is in the repository.
const HEAD =
  '<?xml version="1.0" encoding="UTF-8"?><sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case"><name content="Case"/>';
const END = '</argumentPackage></sacm:AssuranceCasePackage>';
const HUNGRY: Record<string, { code: string; made: () => string }> = {
  'more lines than the limit': {
    code: 'AF-OPEN-008',
    made: () => {
      // 244,650 lines, over the limit of 200,000. Not more: the WebKit of
      // Playwright 1.61 took 40 s to read 2,000 goals so linked, which that of
      // 1.66 reads in 2 s (#1912).
      const goals = 700;
      let xml = `${HEAD}<argumentPackage xmi:id="arg"><name content="A"/>`;
      for (let at = 0; at < goals; at += 1) xml += `<argumentElement xmi:type="sacm:Claim" xmi:id="c${at}"/>`;
      const below = Array.from({ length: goals }, (_, at) => `c${at}`);
      for (let at = 0; at < goals - 1; at += 1)
        xml += `<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i${at}" source="${below.slice(at + 1).join(' ')}" target="c${at}"/>`;
      return xml + END;
    },
  },
  'a long id kept at each element': {
    code: 'AF-OPEN-009',
    made: () => {
      let xml = `${HEAD}<argumentPackage xmi:id="${'p'.repeat(600_000)}"><name content="A"/>`;
      for (let at = 0; at < 20_000; at += 1) xml += `<argumentElement xmi:type="sacm:Claim" xmi:id="c${at}"/>`;
      return xml + END;
    },
  },
};

for (const [what, { code, made }] of Object.entries(HUNGRY)) {
  test(`a small case that asks for too much is refused, and the next case opens: ${what}`, async ({ page }) => {
    await page.goto('/');
    const dropped = await page.evaluateHandle((text) => {
      const data = new DataTransfer();
      data.items.add(new File([text], 'hungry.sacm', { type: 'application/xml' }));
      return data;
    }, made());
    await page.locator('.af-workspace').dispatchEvent('drop', { dataTransfer: dropped });
    await expect(page.getByTestId('status')).toContainText(`[${code}]`);
    await expect(page.getByTestId('welcome')).toBeVisible();
    // The core goes on: an ordinary case opens in the same page.
    const small = `${HEAD}<argumentPackage xmi:id="arg"><name content="A"/><argumentElement xmi:type="sacm:Claim" xmi:id="c0"/>${END}`;
    const next = await page.evaluateHandle((text) => {
      const data = new DataTransfer();
      data.items.add(new File([text], 'small.sacm', { type: 'application/xml' }));
      return data;
    }, small);
    await page.locator('.af-workspace').dispatchEvent('drop', { dataTransfer: next });
    await expect.poll(async () => (await hook(page))?.drawn).toEqual({ nodes: 1, edges: 0 });
  });
}
