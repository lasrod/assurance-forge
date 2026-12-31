import { expect, test, type Page } from '@playwright/test';
import { wait } from './waits';

async function opened(page: Page, query = '') {
  await page.goto(`/?sample=sacm_example_core_argument.sacm.xmi${query}`);
  await expect.poll(() => page.evaluate(() => window.__assuranceForge?.drawn)).toEqual({ nodes: 8, edges: 7 });
}

const canvas = (page: Page) => page.locator('canvas.af-canvas');
// The bottom dock's views are tabs: Problems, with its count, and the Glossary.
const problemsTab = (page: Page) => page.getByRole('tabpanel', { name: /^Problems/ });

/** The canvas fills the centre's surface exactly: the centre, under its zoom bar. */
async function expectCanvasFillsCentre(page: Page) {
  const centre = await page.getByRole('region', { name: 'Diagram' }).locator('.datum-workspace-surface').boundingBox();
  const box = await canvas(page).boundingBox();
  expect(box).not.toBeNull();
  expect(box).toEqual(centre);
  return box!;
}

// The C++ application's arrangement (plan decision D9): the Case Explorer
// stacked above the Argument Navigator, Element Properties at the end,
// Problems at the bottom, with the Glossary as a tab beside it.
for (const dock of [
  { name: 'Element Properties', hide: 'Hide element properties', reopen: 'Element', grows: 'width' as const, startsClosed: false },
  // Problems starts closed while it has no problem list (src/shell/layout.ts).
  { name: 'Problems', hide: 'Hide problems, glossary, evidence, guidelines, review and patterns', reopen: 'Show problems, glossary, evidence, guidelines, review and patterns', grows: 'height' as const, startsClosed: true },
]) {
  test(`the ${dock.name} dock closes and reopens, and the canvas fills the centre`, async ({ page }) => {
    await opened(page);
    const region = dock.name === 'Problems' ? problemsTab(page) : page.getByRole('region', { name: dock.name });
    if (dock.startsClosed) {
      await expect(region).toBeHidden();
      await page.getByRole('button', { name: dock.reopen, exact: true }).click();
    }
    await expect(region).toBeVisible();
    const before = await expectCanvasFillsCentre(page);

    await page.getByRole('button', { name: dock.hide, exact: true }).click();
    await expect(region).toBeHidden();
    await expect.poll(async () => (await canvas(page).boundingBox())?.[dock.grows]).toBeGreaterThan(before[dock.grows]);
    await expectCanvasFillsCentre(page);
    // The diagram was drawn again at the new size.
    expect(await page.evaluate(() => window.__assuranceForge?.drawn)).toEqual({ nodes: 8, edges: 7 });

    await page.getByRole('button', { name: dock.reopen, exact: true }).click();
    await expect(region).toBeVisible();
    await expect.poll(async () => (await canvas(page).boundingBox())?.[dock.grows]).toBeCloseTo(before[dock.grows], 0);
    await expectCanvasFillsCentre(page);
  });
}

test('the Case Explorer is stacked above the Argument Navigator, and each hides on its own', async ({ page }) => {
  await opened(page);
  const explorer = page.getByRole('region', { name: 'Case Explorer' });
  const navigator = page.getByRole('region', { name: 'Argument Navigator' });
  const [above, below] = [await explorer.boundingBox(), await navigator.boundingBox()];
  expect(above && below && above.y + above.height <= below.y && Math.abs(above.x - below.x) < 1).toBe(true);
  const before = await expectCanvasFillsCentre(page);

  // Hiding one: the other takes the dock, and the canvas keeps its size.
  await page.getByRole('button', { name: 'Hide case explorer', exact: true }).click();
  await expect(explorer).toBeHidden();
  await expect(navigator).toBeVisible();
  // Polled a while, so a dock that wrongly closed or resized after the click would show.
  await expect
    .poll(async () => (await canvas(page).boundingBox())?.width, { intervals: [100, 100, 200], timeout: wait(1000) })
    .toBeCloseTo(before.width, 0);
  await page.waitForTimeout(300);
  expect((await canvas(page).boundingBox())?.width).toBeCloseTo(before.width, 0);

  // Hiding the last one closes the dock, and the canvas grows.
  await page.getByRole('button', { name: 'Hide argument navigator', exact: true }).click();
  await expect(navigator).toBeHidden();
  await expect.poll(async () => (await canvas(page).boundingBox())?.width).toBeGreaterThan(before.width);
  await expectCanvasFillsCentre(page);

  // The rail opens the dock on the view chosen, and it is kept.
  await page.getByRole('button', { name: 'Argument Navigator', exact: true }).click();
  await expect(navigator).toBeVisible();
  await expectCanvasFillsCentre(page);
  await page.reload();
  await expect(page.getByRole('region', { name: 'Argument Navigator' })).toBeVisible();
  await expect(page.getByRole('region', { name: 'Case Explorer' })).toBeHidden();
});

test('at the medium width the side panels are tabs in one dock, and the canvas fills the centre', async ({ page }) => {
  // 56rem: DATUM's medium tier merges the side docks, and a stacked dock's views become tabs.
  await page.setViewportSize({ width: 900, height: 800 });
  await opened(page);
  // A tab's label is a word or two (DATUM decision 0039): Element Properties' is Element.
  for (const tab of ['Element', 'Case Explorer', 'Argument Navigator']) {
    await expect(page.getByRole('tab', { name: tab, exact: true })).toBeVisible();
  }
  await page.getByRole('tab', { name: 'Argument Navigator' }).click();
  await expect(page.getByRole('tab', { name: 'Argument Navigator' })).toHaveAttribute('aria-selected', 'true');
  await expectCanvasFillsCentre(page);
});

// A resize that changes the workspace's tier keeps the focus in the panel
// that had it, on the same control, and that panel is the tab chosen in its
// new dock (#1118, WCAG 2.4.3; DATUM's Workspace, lasrod/datum-ui#153).
test('a resize that makes the side panels tabs keeps the focus on the navigator row, its tab chosen', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await opened(page);
  const tree = page.getByRole('tree', { name: 'Argument Navigator' });
  // Reached by the keyboard, which moves the tree's one Tab stop with it.
  await tree.getByRole('treeitem').first().focus();
  await page.keyboard.press('ArrowDown');
  const row = tree.getByRole('treeitem').nth(1);
  await expect(row).toBeFocused();
  await page.setViewportSize({ width: 820, height: 900 });
  await expect(page.getByRole('tab', { name: 'Argument Navigator', exact: true })).toHaveAttribute('aria-selected', 'true');
  await expect(row).toBeFocused();
  await expect(page.getByRole('tab', { name: 'Element', exact: true })).not.toBeFocused();
});

test('the Problems panel starts closed with its rail showing, and stays open once opened', async ({ page }) => {
  await opened(page);
  const problems = problemsTab(page);
  await expect(problems).toBeHidden();
  await page.getByRole('button', { name: 'Show problems, glossary, evidence, guidelines, review and patterns', exact: true }).click();
  await expect(problems).toBeVisible();
  await expectCanvasFillsCentre(page);
  // The layout is kept: the user's choice holds after a reload.
  await opened(page);
  await expect(problems).toBeVisible();
});

test('the panels carry the C++ application\'s names, in Japanese too', async ({ page }) => {
  // Every panel open, Problems too, so each shows its title.
  await page.addInitScript(() =>
    localStorage.setItem('assurance-forge.workspace.v3', JSON.stringify({ open: { start: true, end: true, bottom: true }, size: {} })),
  );
  await opened(page, '&lang=ja');
  for (const title of ['ケースエクスプローラー', '論証ナビゲーター', '要素プロパティ']) {
    await expect(page.getByRole('heading', { name: title, exact: true })).toBeVisible();
  }
  // Problems carries its count of errors and warnings: the sample breaks two GSN rules.
  await expect(page.getByRole('tab', { name: '問題 (2)', exact: true })).toBeVisible();
  await expect(page.getByRole('tab', { name: '用語集', exact: true })).toBeVisible();
  await expect(page.getByRole('menuitem', { name: 'ファイル', exact: true })).toBeVisible();
  await expect(page.getByTestId('status')).toContainText('ノード 8 個、エッジ 7 本');

  await page.getByRole('menuitem', { name: '表示', exact: true }).click();
  await page.getByRole('menuitem', { name: '外観' }).click();
  await page.getByRole('menuitem', { name: '言語' }).click();
  await page.getByRole('menuitemradio', { name: 'English' }).click();
  for (const title of ['Case Explorer', 'Argument Navigator', 'Element Properties']) {
    await expect(page.getByRole('heading', { name: title, exact: true })).toBeVisible();
  }
  await expect(page.getByRole('tab', { name: 'Problems (2)', exact: true })).toBeVisible();
  await expect(page.getByTestId('status')).toContainText('8 nodes, 7 edges');
  await expect.poll(() => page.evaluate(() => document.documentElement.lang)).toBe('en');
});

test('the bottom dock opens tall enough for the Review tab, and a reset is that height again', async ({ page }) => {
  await page.addInitScript(() =>
    localStorage.setItem('assurance-forge.workspace.v3', JSON.stringify({ open: { start: true, end: true, bottom: true }, size: {} })),
  );
  await page.goto('/?sample=prechecks.sacm.xmi&lang=en');
  await expect.poll(() => page.evaluate(() => window.__assuranceForge?.revision)).toBe(1);
  const dock = page.locator('.datum-workspace-dock[data-dock="bottom"]');
  const rem = await page.evaluate(() => parseFloat(getComputedStyle(document.documentElement).fontSize));
  await expect.poll(async () => (await dock.boundingBox())?.height).toBeCloseTo(18 * rem, 0);
  // The default is shown, not kept as the user's height.
  const kept = async () => JSON.parse((await page.evaluate(() => localStorage.getItem('assurance-forge.workspace.v3'))) ?? '{}').size?.bottom ?? null;
  expect(await kept()).toBeNull();
  // Reset by the splitter: the default height again, at once.
  await page.getByRole('separator', { name: /^Resize problems/ }).dblclick();
  await expect.poll(async () => (await dock.boundingBox())?.height).toBeCloseTo(18 * rem, 0);
  expect(await kept()).toBeNull();
});

// #1198: 1280×900 at 200% zoom is 640×450, and back. The bottom dock is
// closed, as it starts, so at 640×450 the panel with the focus is behind the
// dock's button; widened again, the focus is in that panel, not on the
// canvas's zoom field, where the next arrow key zoomed (WCAG 2.4.3; DATUM's
// Workspace, lasrod/datum-ui#200).
for (const place of ['a row of the Argument Navigator', 'a field of Element Properties'] as const) {
  test(`zooming to 200% and back gives the focus back to ${place}, with the bottom dock closed (#1198)`, async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 900 });
    await opened(page);
    const row = page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /\bcl_sub_2\b/ });
    await row.click();
    await expect(page.getByTestId('element-identifier')).toHaveValue('cl_sub_2');
    const field = page.getByTestId('element-statement');
    const had = place === 'a row of the Argument Navigator' ? row : field;
    await had.focus();
    await expect(had).toBeFocused();
    await page.setViewportSize({ width: 640, height: 450 });
    await expect(page.locator('.datum-workspace')).toHaveAttribute('data-tier', 'narrow');
    await expect(had).toBeHidden();
    // Not lost meanwhile: on a control, not on the page.
    await expect.poll(() => page.evaluate(() => document.activeElement?.tagName)).toBe('BUTTON');
    await page.setViewportSize({ width: 1280, height: 900 });
    await expect(page.locator('.datum-workspace')).toHaveAttribute('data-tier', 'wide');
    await expect(had).toBeFocused();
    const zoom = await page.getByTestId('zoom').textContent();
    await page.keyboard.press('ArrowDown');
    await expect(page.getByTestId('zoom')).toHaveText(zoom!);
  });
}

test('the closed bottom dock’s buttons have their whole focus ring in sight (#1989)', async ({ page }) => {
  await opened(page);
  const show = page.getByRole('button', { name: 'Show problems, glossary, evidence, guidelines, review and patterns', exact: true });
  await show.focus();
  await page.keyboard.press('Shift+Tab');
  await page.keyboard.press('Tab');
  await expect(show).toBeFocused();
  const room = await show.evaluate((button) => {
    const style = getComputedStyle(button);
    const reach = parseFloat(style.outlineOffset) + parseFloat(style.outlineWidth);
    const clip = button.closest('.af-workspace')!.getBoundingClientRect().bottom;
    return { drawn: style.outlineStyle, below: clip - button.getBoundingClientRect().bottom - reach };
  });
  expect(room.drawn).toBe('solid');
  expect(room.below).toBeGreaterThanOrEqual(0);
});
