// The contract table (GSN v3 Table 2:9-1; K5 of the modular contracts plan,
// CA14): a contract module shown as a table in place of its diagram, read
// from the case and nothing in it edited. Its four parts are the
// standard's; what needs attention says so in words; a row shows its element
// in the diagram.

import { expect, test, type Page } from '@playwright/test';

const SAMPLE = 'contract-table.sacm.xmi';
const TWO = 'contract.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const explorer = (page: Page, name = 'Case Explorer') => page.getByRole('tree', { name });
const shown = async (page: Page) => (await hook(page)).diagram?.package ?? null;
const form = (page: Page) => page.getByTestId('contract-form');
const table = (page: Page) => page.getByTestId('contract-table');
const grid = (page: Page, name: string) => table(page).getByRole('grid', { name, exact: true });

async function opened(page: Page, sample: string, query = '&lang=en') {
  await page.setViewportSize({ width: 1400, height: 900 });
  await page.goto(`/?sample=${sample}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** Opens the contract module from its Case Explorer row and shows its table. */
async function tableOf(page: Page, contract: RegExp, id: string, words = { explorer: 'Case Explorer', table: 'Table' }) {
  await explorer(page, words.explorer).getByRole('treeitem', { name: contract }).click();
  await expect.poll(() => shown(page)).toBe(id);
  await form(page).getByRole('radio', { name: words.table }).check();
  await expect(table(page)).toBeVisible();
}

/** Each row of a grid as the text of its cells. */
async function rows(page: Page, name: string) {
  const texts: string[][] = [];
  for (const row of await grid(page, name).locator('tbody tr').all()) {
    texts.push((await row.locator('.datum-table-cell-text').allTextContents()).map((text) => text.trim()));
  }
  return texts;
}

test('a contract module is shown as its contract table, in the four parts of GSN Table 2:9-1', async ({ page }) => {
  await opened(page, SAMPLE);
  // Only a contract module has the choice.
  await expect(form(page)).toHaveCount(0);
  await tableOf(page, /^VehicleContract/, 'contract_vehicle');
  await expect(table(page)).toHaveAccessibleName('Contract table of VehicleContract');
  expect(await rows(page, 'Participant modules')).toEqual([
    ['Vehicle', 'VehicleInterface'],
    ['Braking', 'BrakingInterface'],
    ['Sensing', 'SensingInterface'],
  ]);
  expect(await rows(page, 'Goals matched')).toEqual([
    ['G2 Braking is acceptably safe.', 'Vehicle', 'Braking', 'G1 The braking system stops the vehicle within the required distance.'],
    ['G2 Braking is acceptably safe.', 'Vehicle', 'Sensing', 'G1 Wheel speed is sensed accurately enough for braking.'],
    ['G3 Stability control is acceptably safe.', 'Vehicle', 'Not addressed', ''],
  ]);
  expect(await rows(page, 'Context and solutions held consistent')).toEqual([
    ['A1 The driver brakes when warned.', 'Assumption', 'Vehicle', 'G2'],
    ['C1 Public roads, dry and wet.', 'Context', 'Braking', 'G1'],
    ['Sn1 Brake test report.', 'Solution', 'Braking', 'G1'],
  ]);
  expect(await rows(page, 'References between participant modules')).toEqual([
    ['G1 The braking system stops the vehicle within the required distance.', 'Braking', 'Sensing', 'Published'],
    ['C1 Passenger cars sold in Europe.', 'Vehicle', 'Sensing', 'Not published'],
  ]);
  // What needs attention, counted in words that agree with the count.
  await expect(page.getByTestId('contract-unaddressed')).toHaveText('1 goal not addressed');
  await expect(page.getByTestId('contract-unpublished')).toHaveText('1 reference not published');
  // The (?) says what the table is.
  await page.getByTestId('contract-form-tip').getByRole('button').click();
  await expect(page.getByText(/^GSN Table 2:9-1, changed in the diagram\./)).toBeVisible();
  await page.keyboard.press('Escape');
  await page.screenshot({ path: test.info().outputPath('contract-table.png') });
});

test('a row of the table shows its element in the diagram, and another package goes back to the diagram', async ({ page }) => {
  await opened(page, SAMPLE);
  await tableOf(page, /^VehicleContract/, 'contract_vehicle');
  // A double click on a goal matched: the goal addressing it, selected in the contract's diagram.
  await grid(page, 'Goals matched').locator('tbody tr').nth(1).dblclick();
  await expect(table(page)).toHaveCount(0);
  await expect.poll(async () => (await hook(page)).selected).toBe('away_s_G1');
  expect(await shown(page)).toBe('contract_vehicle');
  await expect(form(page).getByRole('radio', { name: 'Diagram' })).toBeChecked();
  // The row went with the focus: the diagram has it (WCAG 2.4.3).
  await expect(page.locator('.af-canvas-host')).toBeFocused();
  // Enter on a reference: the away element in the module referring, which opens.
  await form(page).getByRole('radio', { name: 'Table' }).check();
  const reference = grid(page, 'References between participant modules').locator('tbody tr').nth(1);
  await reference.click();
  await page.keyboard.press('Enter');
  await expect.poll(() => shown(page)).toBe('pkg_sensing');
  await expect.poll(async () => (await hook(page)).selected).toBe('s_away_market');
  await expect(form(page)).toHaveCount(0);
  await expect(page.locator('.af-canvas-host')).toBeFocused();
  // Back to the contract module: its diagram first.
  await explorer(page).getByRole('treeitem', { name: /^VehicleContract/ }).click();
  await expect.poll(() => shown(page)).toBe('contract_vehicle');
  await expect(form(page).getByRole('radio', { name: 'Diagram' })).toBeChecked();
  await expect(table(page)).toHaveCount(0);
});

test('the table follows an edit and its undo', async ({ page }) => {
  await opened(page, TWO);
  await tableOf(page, /^BrakingContract/, 'contract_braking');
  expect(await rows(page, 'Goals matched')).toEqual([
    ['G2 Braking is acceptably safe.', 'Vehicle', 'Braking', 'BG1 The braking system stops the vehicle within the required distance.'],
  ]);
  // The vehicle module renamed from its row: the table, still shown, says the new name.
  await explorer(page).getByRole('treeitem', { name: 'Vehicle Argument' }).click({ button: 'right' });
  await page.getByRole('menu', { name: 'Case Explorer: Vehicle' }).getByRole('menuitem', { name: 'Rename Module…' }).click();
  const name = page.getByTestId('module-name');
  await expect(name).toHaveValue('Vehicle');
  await name.fill('Car');
  await page.keyboard.press('Enter');
  await expect.poll(async () => (await hook(page))?.revision).toBe(2);
  expect(await shown(page)).toBe('contract_braking');
  await expect.poll(() => rows(page, 'Goals matched')).toEqual([
    ['G2 Braking is acceptably safe.', 'Car', 'Braking', 'BG1 The braking system stops the vehicle within the required distance.'],
  ]);
  // And its undo.
  await table(page).click({ position: { x: 4, y: 4 } });
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(async () => (await hook(page))?.revision).toBe(3);
  await expect.poll(() => rows(page, 'Goals matched')).toEqual([
    ['G2 Braking is acceptably safe.', 'Vehicle', 'Braking', 'BG1 The braking system stops the vehicle within the required distance.'],
  ]);
});

test('the table is in Japanese', async ({ page }) => {
  await opened(page, SAMPLE, '&lang=ja');
  await tableOf(page, /^VehicleContract/, 'contract_vehicle', { explorer: 'ケースエクスプローラー', table: '表' });
  await expect(table(page)).toHaveAccessibleName('VehicleContract の契約表');
  expect((await rows(page, '照合したゴール'))[2]).toEqual(['G3 安定性制御は許容できる程度に安全である。', 'Vehicle', '対応なし', '']);
  await expect(page.getByTestId('contract-unaddressed')).toHaveText('対応のないゴール 1 件');
  await expect(page.getByTestId('contract-unpublished')).toHaveText('公開されていない参照 1 件');
  expect((await rows(page, '整合するとしたコンテキストとソリューション'))[0]).toEqual(['A1 運転者は警告を受けると制動する。', '仮定', 'Vehicle', 'G2']);
});

for (const [theme, lang, sample, contract, id] of [
  ['light', 'en', SAMPLE, /^VehicleContract/, 'contract_vehicle'],
  ['dark', 'en', SAMPLE, /^VehicleContract/, 'contract_vehicle'],
  ['light', 'ja', SAMPLE, /^VehicleContract/, 'contract_vehicle'],
  ['dark', 'ja', SAMPLE, /^VehicleContract/, 'contract_vehicle'],
  ['light', 'en', TWO, /^BrakingContract/, 'contract_braking'],
  ['dark', 'ja', TWO, /^BrakingContract/, 'contract_braking'],
] as const) {
  test(`the contract table of ${sample} in the ${theme} theme in ${lang}`, async ({ page, browserName }, info) => {
    test.skip(browserName !== 'chromium', 'screenshots are looked at in one browser');
    await opened(page, sample, `&theme=${theme}&lang=${lang}`);
    await tableOf(page, contract, id, lang === 'ja' ? { explorer: 'ケースエクスプローラー', table: '表' } : undefined);
    await page.screenshot({ path: info.outputPath(`contract-table-${sample.replace('.sacm.xmi', '')}-${theme}-${lang}.png`) });
  });
}

test('the diagram under the table takes no focus, and takes it again once shown (#1256)', async ({ page }) => {
  await opened(page, SAMPLE);
  await tableOf(page, /^VehicleContract/, 'contract_vehicle');
  const onCanvas = () => page.evaluate(() => document.activeElement?.matches('.af-canvas-host') ?? false);
  // Tab through the whole page, once round: never on the diagram.
  await form(page).getByRole('radio', { name: 'Table' }).focus();
  let inTable = false;
  for (let step = 0; step < 60; step += 1) {
    await page.keyboard.press('Tab');
    expect(await onCanvas()).toBe(false);
    inTable ||= await table(page).evaluate((element) => element.contains(document.activeElement));
  }
  expect(inTable).toBe(true);
  await page.evaluate(() => document.querySelector<HTMLElement>('.af-canvas-host')!.focus());
  expect(await onCanvas()).toBe(false);
  // The diagram again takes it.
  await form(page).getByRole('radio', { name: 'Diagram' }).check();
  await page.evaluate(() => document.querySelector<HTMLElement>('.af-canvas-host')!.focus());
  expect(await onCanvas()).toBe(true);
});

test('each table scrolls sideways by itself, its kept column at its edge, on its ground (#1998, #1999)', async ({ page }) => {
  await opened(page, SAMPLE);
  await tableOf(page, /^VehicleContract/, 'contract_vehicle');
  await page.setViewportSize({ width: 760, height: 900 });
  const matched = grid(page, 'Goals matched');
  await expect(matched).toHaveAttribute('data-pinned', /.*/);
  // Participant modules fits, so nothing in it is kept or covered.
  await expect(grid(page, 'Participant modules')).not.toHaveAttribute('data-more', /.*/);
  // The pane is no wider than its window; only the table's own part moves.
  expect(await table(page).evaluate((element) => element.scrollWidth - element.clientWidth)).toBe(0);
  const lefts = () => table(page).locator('.datum-section-title, .datum-table').evaluateAll((all) => all.map((each) => Math.round(each.getBoundingClientRect().left)));
  const before = await lefts();
  const seen = () =>
    matched.evaluate((element) => {
      const part = element.parentElement!;
      part.scrollLeft = part.scrollWidth;
      const cells = [...element.querySelectorAll('tr:not([aria-selected="true"]) > [data-pin]')];
      const ground = (each: Element) => getComputedStyle(each).backgroundColor;
      return {
        scrolled: part.scrollLeft > 0,
        gaps: [...new Set(cells.map((each) => Math.round(each.getBoundingClientRect().left - part.getBoundingClientRect().left)))],
        grounds: [...new Set([element.closest('.af-contract-table')!, ...cells].map(ground))].length,
      };
    });
  await expect.poll(seen).toEqual({ scrolled: true, gaps: [0], grounds: 1 });
  const after = await lefts();
  expect(after.filter((left, at) => left !== before[at])).toHaveLength(1);
});

test('with room for every table, a heading row stays in sight as the parts scroll down', async ({ page }) => {
  await opened(page, SAMPLE);
  await tableOf(page, /^VehicleContract/, 'contract_vehicle');
  await page.setViewportSize({ width: 1400, height: 420 });
  const matched = grid(page, 'Goals matched');
  await matched.locator('tbody tr').last().evaluate((element) => {
    const pane = element.closest('.af-contract-table')!;
    pane.scrollTop += element.getBoundingClientRect().top - pane.getBoundingClientRect().top - 40;
  });
  await expect(matched.getByRole('columnheader').first()).toBeInViewport({ ratio: 1 });
});
