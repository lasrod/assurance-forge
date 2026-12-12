import { expect, test, type Page } from '@playwright/test';

async function opened(page: Page, query = '') {
  await page.goto(`/?sample=sacm_example_core_argument.sacm.xmi${query}`);
  await expect.poll(() => page.evaluate(() => window.__assuranceForge?.drawn)).toEqual({ nodes: 8, edges: 7 });
}

const canvas = (page: Page) => page.getByRole('img', { name: 'GSN diagram' });
// The bottom dock's views are tabs: Problems, with its count, and the Glossary.
const problemsTab = (page: Page) => page.getByRole('tabpanel', { name: /^Problems/ });

/**
 * The window resized to `width`×`height` and the workspace settled at its
 * tier: focus moved by a regrouping moves a moment after the resize, so a
 * check made at once could pass before it moves (#1118).
 */
async function resized(page: Page, width: number, height: number) {
  await page.setViewportSize({ width, height });
  const rem = await page.evaluate(() => parseFloat(getComputedStyle(document.documentElement).fontSize));
  const tier = width / rem >= 70 ? 'wide' : width / rem >= 44 ? 'medium' : 'narrow';
  await expect(page.locator('.datum-workspace')).toHaveAttribute('data-tier', tier);
  await page.waitForTimeout(400);
}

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
  // Problems starts closed while it has no problem list (src/layout.ts).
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
    .poll(async () => (await canvas(page).boundingBox())?.width, { intervals: [100, 100, 200], timeout: 1000 })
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
  // Problems carries its count: the sample breaks two GSN rules, and its two
  // pieces of evidence have no location.
  await expect(page.getByRole('tab', { name: '問題 (4)', exact: true })).toBeVisible();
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
  await expect(page.getByRole('tab', { name: 'Problems (4)', exact: true })).toBeVisible();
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

test('a resize that puts the side panels in one dock keeps focus on the tree item that held it, its tab chosen (#1118)', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await opened(page);
  const navigator = page.getByRole('tree', { name: 'Argument Navigator' });
  const item = navigator.getByRole('treeitem').nth(1);
  const name = (await item.getAttribute('aria-label')) ?? (await item.innerText());
  await item.click();
  await expect(item).toBeFocused();
  // 820px: DATUM's medium tier, the side docks one, Element Properties' tab chosen until now.
  await resized(page, 820, 900);
  await expect(page.getByRole('tab', { name: 'Argument Navigator', exact: true })).toHaveAttribute('aria-selected', 'true');
  const focused = page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name, exact: true }).first();
  await expect(focused).toBeFocused();
  // And back: the stacked dock shows it again, and focus stays.
  await resized(page, 1280, 900);
  await expect(page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name, exact: true }).first()).toBeFocused();
});

test('focus stays on a tree item through every regrouping, and on a second visit to a layout (#1118)', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await opened(page);
  // The bottom dock open: at the narrow width it holds every panel, and a closed one is not opened (below).
  await page.getByRole('button', { name: 'Show problems, glossary, evidence, guidelines, review and patterns', exact: true }).click();
  const item = page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem').nth(1);
  const name = (await item.getAttribute('aria-label')) ?? (await item.innerText());
  await item.click();
  const focused = page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name, exact: true }).first();
  for (const [width, height] of [[820, 900], [640, 450], [1280, 900], [820, 900], [1280, 900], [820, 900]]) {
    await resized(page, width, height);
    await expect(focused, `at ${width}×${height}`).toBeFocused();
  }
});

test('a resize that regroups the docks keeps focus and the caret in a text field (#1118)', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await opened(page);
  await page.getByRole('button', { name: 'Show problems, glossary, evidence, guidelines, review and patterns', exact: true }).click();
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem').first().click();
  const field = page.getByRole('region', { name: 'Element Properties' }).getByTestId('element-name');
  await field.click();
  await field.evaluate((input: HTMLInputElement | HTMLTextAreaElement) => input.setSelectionRange(2, 2));
  for (const [width, height] of [[820, 900], [640, 450], [1280, 900]]) {
    await resized(page, width, height);
    const now = page.getByTestId('element-name');
    await expect(now, `at ${width}×${height}`).toBeFocused();
    expect(await now.evaluate((input: HTMLInputElement | HTMLTextAreaElement) => input.selectionStart)).toBe(2);
  }
});

test('a resize that regroups the docks keeps focus on a tab that held it (#1118)', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto('/?sample=prechecks.sacm.xmi&lang=en');
  await expect.poll(() => page.evaluate(() => window.__assuranceForge?.revision)).toBe(1);
  await page.getByRole('button', { name: 'Show problems, glossary, evidence, guidelines, review and patterns', exact: true }).click();
  // Problems, whose list keeps a Tab stop the focus must not be moved to.
  const tab = page.getByRole('tab', { name: /^Problems \(\d+\)$/ });
  await tab.click();
  await expect(tab).toBeFocused();
  await resized(page, 640, 450);
  await expect(page.getByRole('tab', { name: /^Problems \(\d+\)$/ })).toBeFocused();
});

test('a resize does not open a dock the user closed to keep focus in it (#1118)', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await opened(page);
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem').nth(1).click();
  // The bottom dock is closed; at the narrow width it holds every panel.
  await expect(problemsTab(page)).toBeHidden();
  await resized(page, 600, 800);
  const open = async () => JSON.parse((await page.evaluate(() => localStorage.getItem('assurance-forge.workspace.v3'))) ?? '{}').open?.bottom ?? false;
  expect(await open()).toBe(false);
  await expect(page.getByRole('tree', { name: 'Argument Navigator' })).toBeHidden();
});

test('a resize does not show again a stacked panel the user hid to keep focus in it (#1118)', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await opened(page);
  await page.getByRole('button', { name: 'Hide case explorer', exact: true }).click();
  await expect(page.getByRole('region', { name: 'Case Explorer' })).toBeHidden();
  // At the medium width every side panel is a tab, the hidden one too: focus in it.
  await resized(page, 820, 900);
  await page.getByRole('tab', { name: 'Case Explorer', exact: true }).click();
  await page.getByRole('tree', { name: 'Case Explorer' }).getByRole('treeitem').first().click();
  await resized(page, 1280, 900);
  await expect(page.getByRole('region', { name: 'Case Explorer' })).toBeHidden();
  const hidden = async () => JSON.parse((await page.evaluate(() => localStorage.getItem('assurance-forge.workspace.v3'))) ?? '{}').hidden ?? [];
  expect(await hidden()).toContain('caseExplorer');
});
