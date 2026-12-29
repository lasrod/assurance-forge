// Follows docs/user-guide/first-case.md step by step, so that the page
// says what the application does (#1278): change both together. With
// AF_DOC_IMAGES set to a folder, it writes the page's pictures there:
//   AF_DOC_IMAGES=../docs/images/first-case pnpm exec playwright test first-case --project=chromium

import { expect, test, type Page } from '@playwright/test';

const description = (page: Page) => page.getByTestId('element-statement');
const picture = async (page: Page, name: string) => {
  const folder = process.env.AF_DOC_IMAGES;
  if (folder) await page.screenshot({ path: `${folder}/${name}.png`, animations: 'disabled', style: '.af-build { visibility: hidden }' });
};

/** Element ▸ `item`, then the new element's description. */
async function add(page: Page, item: string, id: string, text: string) {
  await page.getByRole('menuitem', { name: 'Element', exact: true }).click();
  await page.getByRole('menuitem', { name: item, exact: true }).click();
  await expect(page.getByTestId('element-identifier')).toHaveValue(id);
  await write(page, text);
}

async function write(page: Page, text: string) {
  // As a person does: click it, and type.
  await description(page).click();
  await page.keyboard.insertText(text);
  await description(page).press('Control+Enter');
  await expect(page.getByTestId('status')).toContainText('Description changed.');
}

test('the first case of the user guide is built as the page says', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 860 });
  await page.goto('/');
  // 1. The claim: the cursor is in its description.
  await page.getByRole('button', { name: /^New case/ }).click();
  await expect(description(page)).toBeFocused();
  await write(page, 'The kettle’s surface stays below 90 °C when the kettle boils dry.');
  await picture(page, '1-claim');
  // 2. The strategy.
  await add(page, 'Add Strategy', 'S1', 'Argument over the two devices that cut the heating: the thermostat and the thermal fuse');
  // 3. A goal and its evidence.
  await add(page, 'Add Goal', 'G2', 'The thermostat keeps the surface below 90 °C when the kettle boils dry.');
  await add(page, 'Add Solution', 'Sn1', 'Boil-dry test report KT-04, table 2');
  for (const [label, value] of [['Location', 'reports/KT-04.pdf'], ['Version', '1.2']] as const) {
    const field = page.getByRole('textbox', { name: label, exact: true });
    await field.fill(value);
    await field.press('Enter');
    await expect(field).toHaveValue(value);
  }
  // 4. The gap left on purpose.
  await page.getByRole('treeitem', { name: /Argument over the two devices/ }).first().click();
  await add(page, 'Add Goal', 'G3', 'The thermal fuse keeps the surface below 90 °C when the kettle boils dry and the thermostat fails.');
  await page.getByRole('radio', { name: 'Undeveloped', exact: true }).check();
  await expect(page.getByTestId('status')).toContainText('G3 marked as undeveloped.');
  await page.getByRole('button', { name: 'Fit to view' }).click();
  await picture(page, '2-argument');
  // 5. What is left.
  await page.getByRole('radio', { name: 'Overview', exact: true }).check();
  await expect(page.getByText('1 decided gap', { exact: false }).first()).toBeVisible();
  await expect(page.getByText('0 of 5 reviewed').first()).toBeVisible();
  await expect(page.getByText('Evidence with no location')).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Ask an agent to review…' }).first()).toBeVisible();
  await picture(page, '3-overview');
  // 6. Save the new case. In the browser, open the download under a
  // distinct name so subsequent changes can have a recovery copy.
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  const [file] = await Promise.all([
    page.waitForEvent('download'),
    page.getByRole('menuitem', { name: 'Save', exact: true }).click(),
  ]);
  expect(file.suggestedFilename()).toMatch(/\.sacm$/);
  const name = 'kettle.sacm';
  const path = test.info().outputPath(name);
  await file.saveAs(path);
  await page.getByTestId('open-file').setInputFiles(path);
  await expect(page).toHaveTitle(name + ' – Assurance Forge');
  await page.getByRole('radio', { name: 'Overview', exact: true }).check();
  await expect(page.getByText('1 decided gap', { exact: false }).first()).toBeVisible();
  await expect(page.getByText('0 of 5 reviewed').first()).toBeVisible();
  await expect(page.getByText('Evidence with no location')).toHaveCount(0);
});
