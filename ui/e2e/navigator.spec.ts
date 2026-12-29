import { expect, test, type Page } from '@playwright/test';
import { wholeCase } from './wholeCase';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);

async function opened(page: Page, sample = 'sacm_example_core_argument.sacm.xmi', query = '') {
  await page.goto(`/?sample=${sample}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  // A case of several modules opens on them (#1304): these tests work in the whole case.
  await wholeCase(page, { ifModules: true });
}

const navigator = (page: Page) => page.getByRole('tree', { name: 'Argument Navigator' });
const explorer = (page: Page) => page.getByRole('tree', { name: 'Case Explorer' });

/** A node's centre on the page, from the diagram as drawn. */
async function nodeCentre(page: Page, id: string) {
  const box = (await page.locator('canvas.af-canvas').boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
  const view = state.viewport!;
  return {
    x: box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX,
    y: box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY,
  };
}

test('the Argument Navigator shows the argument as the diagram places it', async ({ page }) => {
  await opened(page);
  const rows = navigator(page).getByRole('treeitem');
  await expect(rows).toHaveCount(8);
  // Depth first: the context beside the top claim, then what supports it.
  await expect(rows.nth(0)).toContainText('TopClaim');
  await expect(rows.nth(1)).toContainText('OperationalDesignDomainContext');
  await expect(rows.nth(2)).toContainText('Reasoning_ArchitectureAndVerification');
  await expect(rows.nth(0)).toHaveAttribute('aria-level', '1');
  await expect(rows.nth(2)).toHaveAttribute('aria-level', '2');
  await expect(rows.nth(3)).toHaveAttribute('aria-level', '3');
  // Each row carries its GSN identifier.
  await expect(rows.nth(0)).toContainText('cl_top');
});

test('a row chosen in the tree is selected on the canvas and shown in Element Properties', async ({ page }) => {
  await opened(page);
  await navigator(page).getByRole('treeitem', { name: /SubClaim_Verification/ }).click();
  await expect.poll(async () => (await hook(page)).selected).toBe('cl_sub_2');
  const properties = page.getByTestId('element-properties');
  await expect(properties).toContainText('Goal, undeveloped');
  await expect(page.getByTestId('element-statement')).toHaveValue('Verification activities demonstrate braking requirements are satisfied.');
});

test('a node chosen on the canvas is the selected row of the tree, with its branch open', async ({ page }) => {
  await opened(page);
  // Close the branch that holds the node first.
  const branch = navigator(page).getByRole('treeitem', { name: /Reasoning_ArchitectureAndVerification/ });
  await branch.focus();
  await page.keyboard.press('ArrowLeft');
  await expect(navigator(page).getByRole('treeitem')).toHaveCount(3);

  const node = await nodeCentre(page, 'ev_2');
  await page.mouse.click(node.x, node.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('ev_2');
  const row = navigator(page).getByRole('treeitem', { name: /BrakeVerificationReportReference/ });
  await expect(row).toBeVisible();
  await expect(row).toHaveAttribute('aria-selected', 'true');
});

type Rect = { x: number; y: number; width: number; height: number };
type View = { scale: number; offsetX: number; offsetY: number };

/** A node's bounds on the canvas, in CSS px from its top left corner. */
const onCanvas = (bounds: Rect, view: View) => ({
  left: bounds.x * view.scale + view.offsetX,
  top: bounds.y * view.scale + view.offsetY,
  right: (bounds.x + bounds.width) * view.scale + view.offsetX,
  bottom: (bounds.y + bounds.height) * view.scale + view.offsetY,
});

/** The tree's row for the node `id`, by its identifier alone. */
const rowOf = (page: Page, id: string) => navigator(page).getByRole('treeitem', { name: new RegExp(`\\b${id}\\b`) });

/** Whether the node is wholly on a canvas of `size`. */
const wholly = (bounds: Rect, view: View, size: { width: number; height: number }) => {
  const at = onCanvas(bounds, view);
  return at.left >= 0 && at.top >= 0 && at.right <= size.width && at.bottom <= size.height;
};

test('a row chosen in the tree comes into view when the canvas does not show it', async ({ page }) => {
  await opened(page, 'safety-case-sanitized-strict.sacm.xmi');
  const size = (await page.locator('canvas.af-canvas').boundingBox())!;
  const before = (await hook(page)).viewport!;
  const rows = navigator(page).getByRole('treeitem');
  const last = rows.last();
  await last.scrollIntoViewIfNeeded();
  await last.click();
  await expect.poll(async () => (await hook(page)).selected).not.toBeNull();
  const state = await hook(page);
  expect(state.selected).not.toBeNull();
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === state.selected)!.bounds;
  expect(wholly(bounds, before, size)).toBe(false);
  await expect.poll(async () => wholly(bounds, (await hook(page)).viewport!, size)).toBe(true);
  // Moved no further than brings it in: on each axis that moved, it is 16 px
  // from the nearer edge, not centred (decided 7 December 2026).
  const view = (await hook(page)).viewport!;
  expect(view.scale).toBe(before.scale);
  const at = onCanvas(bounds, view);
  if (view.offsetX !== before.offsetX) expect(Math.min(Math.abs(at.left - 16), Math.abs(size.width - 16 - at.right))).toBeLessThan(0.5);
  if (view.offsetY !== before.offsetY) expect(Math.min(Math.abs(at.top - 16), Math.abs(size.height - 16 - at.bottom))).toBeLessThan(0.5);
});

/**
 * Pans the view right, by a drag on empty canvas, until the node furthest
 * right is just past the canvas's right edge and every other node is still
 * in view: what a small diagram shows after a pan, but for one node.
 */
async function panOnePast(page: Page) {
  const size = (await page.locator('canvas.af-canvas').boundingBox())!;
  const fitted = await hook(page);
  const nodes = fitted.diagram!.diagram.nodes;
  // The node furthest right, and how far right the next one reaches.
  const byRight = [...nodes].sort((a, b) => onCanvas(b.bounds, fitted.viewport!).right - onCanvas(a.bounds, fitted.viewport!).right);
  const [edge, next] = byRight;
  const gap = onCanvas(edge.bounds, fitted.viewport!).right - onCanvas(next.bounds, fitted.viewport!).right;
  expect(gap).toBeGreaterThan(4);
  const past = Math.min(8, gap / 2);
  const by = size.width - onCanvas(edge.bounds, fitted.viewport!).right + past;
  await page.mouse.move(size.x + 6, size.y + 6);
  await page.mouse.down();
  await page.mouse.move(size.x + 6 + by, size.y + 6, { steps: 5 });
  await page.mouse.up();
  await expect.poll(async () => (await hook(page)).viewport!.offsetX).toBeGreaterThan(fitted.viewport!.offsetX + by - 1);
  const panned = (await hook(page)).viewport!;
  expect(wholly(edge.bounds, panned, size)).toBe(false);
  for (const node of nodes) if (node.id !== edge.id) expect(wholly(node.bounds, panned, size), node.id).toBe(true);
  return { size, nodes, edge, past, panned };
}

test('a row chosen in the tree for a node just past an edge moves the view no further than brings it in, the rest staying in view', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  await opened(page);
  const { size, nodes, edge, past, panned } = await panOnePast(page);

  // Chosen in the tree: brought in to 16 px from the right edge, at the same
  // zoom, and not centred, so every other node stays in view, each moved by
  // the same few pixels.
  await rowOf(page, edge.id).click();
  await expect.poll(async () => (await hook(page)).selected).toBe(edge.id);
  await expect.poll(async () => (await hook(page)).viewport!.offsetX).not.toBe(panned.offsetX);
  const shown = (await hook(page)).viewport!;
  expect(shown.scale).toBe(panned.scale);
  expect(shown.offsetY).toBe(panned.offsetY);
  expect(Math.abs(onCanvas(edge.bounds, shown).right - (size.width - 16))).toBeLessThan(0.5);
  const moved = shown.offsetX - panned.offsetX;
  expect(moved).toBeLessThan(0);
  expect(-moved).toBeLessThanOrEqual(past + 16 + 0.5);
  for (const node of nodes) expect(wholly(node.bounds, shown, size), node.id).toBe(true);
});

test('a node chosen in the tree stays in view when a dock then opens beside the canvas', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  await opened(page);
  const canvas = page.locator('canvas.af-canvas');
  const wide = (await canvas.boundingBox())!.width;
  await page.getByRole('button', { name: 'Hide element properties' }).click();
  await expect.poll(async () => (await canvas.boundingBox())!.width).toBeGreaterThan(wide + 100);
  const { edge } = await panOnePast(page);
  await rowOf(page, edge.id).click();
  await expect.poll(async () => (await hook(page)).selected).toBe(edge.id);
  // Element Properties shown again: the canvas narrows, and the node chosen
  // is kept in view, which keeping the view's centre alone would not do.
  await page.getByRole('button', { name: 'Element', exact: true }).click();
  await expect(page.getByTestId('element-properties')).toBeVisible();
  await expect.poll(async () => (await canvas.boundingBox())!.width).toBeLessThan(wide + 1);
  const size = (await canvas.boundingBox())!;
  await expect.poll(async () => wholly(edge.bounds, (await hook(page)).viewport!, size)).toBe(true);
  expect(Math.abs(onCanvas(edge.bounds, (await hook(page)).viewport!).right - (size.width - 16))).toBeLessThan(0.5);
});

test('a row chosen in the tree for a node in view leaves the view where it is', async ({ page }) => {
  await opened(page);
  const size = (await page.locator('canvas.af-canvas').boundingBox())!;
  // From the fit, and from a view the user moved.
  for (const step of ['fit', 'moved']) {
    if (step === 'moved') {
      await page.mouse.move(size.x + 6, size.y + 6);
      await page.mouse.down();
      await page.mouse.move(size.x + 26, size.y + 16, { steps: 3 });
      await page.mouse.up();
    }
    const before = await hook(page);
    const id = step === 'fit' ? 'cl_sub_1' : 'ar_1';
    expect(wholly(before.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds, before.viewport!, size)).toBe(true);
    await rowOf(page, id).click();
    await expect.poll(async () => (await hook(page)).selected).toBe(id);
    expect((await hook(page)).viewport).toEqual(before.viewport);
  }
});

test('the Case Explorer shows the file and its packages, in words', async ({ page }) => {
  await opened(page);
  const rows = explorer(page).getByRole('treeitem');
  await expect(rows).toHaveCount(3);
  await expect(rows.nth(0)).toContainText('sacm_example_core_argument.sacm.xmi');
  await expect(rows.nth(1)).toContainText('Assurance case');
  await expect(rows.nth(2)).toContainText('BrakingArgumentPackage');
  await expect(rows.nth(2)).toContainText('Argument');
  await expect(rows.nth(2)).toHaveAttribute('aria-level', '3');
});

test('the trees follow the language', async ({ page }) => {
  await opened(page, 'oasc-ja.sacm.xmi', '&lang=ja');
  const tree = page.getByRole('tree', { name: '論証ナビゲーター' });
  const rows = await tree.getByRole('treeitem').count();
  expect(rows).toBeGreaterThan(8);
  await expect(page.getByRole('tree', { name: 'ケースエクスプローラー' }).getByRole('treeitem').nth(1)).toContainText('アシュアランスケース');
  await page.getByRole('menuitem', { name: '表示', exact: true }).click();
  await page.getByRole('menuitem', { name: '外観' }).click();
  await page.getByRole('menuitem', { name: '言語' }).click();
  await page.getByRole('menuitemradio', { name: 'English' }).click();
  // The same tree, named and worded in English.
  await expect(navigator(page).getByRole('treeitem')).toHaveCount(rows);
  await expect(explorer(page).getByRole('treeitem').nth(1)).toContainText('Assurance case');
});

test('a branch closed in the tree stays closed when the language changes', async ({ page }) => {
  await opened(page);
  const branch = navigator(page).getByRole('treeitem', { name: /Reasoning_ArchitectureAndVerification/ });
  await branch.focus();
  await page.keyboard.press('ArrowLeft');
  await expect(navigator(page).getByRole('treeitem')).toHaveCount(3);
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Appearance' }).click();
  await page.getByRole('menuitem', { name: 'Language' }).click();
  await page.getByRole('menuitemradio', { name: '日本語' }).click();
  const tree = page.getByRole('tree', { name: '論証ナビゲーター' });
  await expect(page.getByTestId('status')).toContainText('ノード 8 個');
  await expect(tree.getByRole('treeitem')).toHaveCount(3);
});

async function theme(page: Page, name: string) {
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Appearance' }).click();
  await page.getByRole('menuitem', { name: 'Theme' }).click();
  await page.getByRole('menuitemradio', { name }).click();
}

test('a new file is fitted to the text sizes it is drawn with, until the view is moved', async ({ page }) => {
  await opened(page);
  /** Whether the diagram as it is now drawn is fitted: the whole of it in view, centred. */
  const isFitted = async () => {
    // The canvas is measured each time: the text size changes the bars around it.
    const size = (await page.locator('canvas.af-canvas').boundingBox())!;
    const { diagram, viewport: view } = await hook(page);
    const bounds = diagram!.diagram.bounds;
    const left = bounds.x * view!.scale + view!.offsetX;
    const right = size.width - (left + bounds.width * view!.scale);
    const top = bounds.y * view!.scale + view!.offsetY;
    const bottom = size.height - (top + bounds.height * view!.scale);
    return left >= -1 && right >= -1 && top >= -1 && bottom >= -1 && (Math.abs(left - right) < 2 || Math.abs(top - bottom) < 2);
  };
  await expect.poll(isFitted).toBe(true);

  // The text sizes change before the user has moved the view, as the first
  // ones do when the canvas says them after the file is drawn: the diagram
  // is laid out again and fitted again. The canvas reads the sizes again
  // when the theme changes.
  const before = (await hook(page)).diagram!.layout;
  await page.evaluate(() => (document.documentElement.style.fontSize = '24px'));
  await theme(page, 'Dark');
  await expect.poll(async () => (await hook(page)).diagram!.layout).toBeGreaterThan(before);
  await expect.poll(isFitted).toBe(true);

  // A view the user moved keeps their zoom; the resize only keeps its centre.
  const fittedScale = (await hook(page)).viewport!.scale;
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('+');
  await expect.poll(async () => (await hook(page)).viewport!.scale).toBeGreaterThan(fittedScale);
  const moved = (await hook(page)).viewport!.scale;
  const after = (await hook(page)).diagram!.layout;
  await page.evaluate(() => (document.documentElement.style.fontSize = '16px'));
  await theme(page, 'Light');
  await expect.poll(async () => (await hook(page)).diagram!.layout).toBeGreaterThan(after);
  expect((await hook(page)).viewport!.scale).toBe(moved);
});

test('the zoom field above the canvas shows the zoom and sets it', async ({ page }) => {
  await opened(page);
  const field = page.getByRole('region', { name: 'Diagram' }).getByLabel('Zoom', { exact: true });
  const fitted = Math.round((await hook(page)).viewport!.scale * 100);
  await expect(field).toHaveValue(String(fitted));
  await field.fill('200');
  await field.press('Enter');
  await expect(page.getByTestId('zoom')).toHaveText('Zoom 200%');
  expect((await hook(page)).viewport!.scale).toBeCloseTo(2, 5);
});

test('View ▸ Panels turns a panel off and on', async ({ page }) => {
  await opened(page);
  // Problems starts in a closed dock while it has no problem list
  // (src/shell/layout.ts), and is on all the same: View ▸ Panels says which panels
  // are on, not which shows (e2e/panels.spec.ts).
  const problems = page.getByRole('tabpanel', { name: /^Problems/ });
  await expect(problems).toBeHidden();
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  const item = page.getByRole('menuitemcheckbox', { name: 'Problems' });
  await expect(item).toHaveAttribute('aria-checked', 'true');
  await item.click();
  // A menu of options stays open, and says what is on now.
  await expect(item).toHaveAttribute('aria-checked', 'false');
  await expect(page.getByRole('tab', { name: /^Problems/ })).toHaveCount(0);
  // Its dock is closed: its rail does not offer it either.
  await expect(page.getByRole('button', { name: /^Problems/ })).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Glossary', exact: true })).toBeVisible();
  await item.click();
  await expect(item).toHaveAttribute('aria-checked', 'true');
  // Turned on, it shows, its dock open.
  await expect(problems).toBeVisible();
});

test('a file with no argument elements says so in each panel, in a few words', async ({ page }) => {
  const xml = `<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/></argumentPackage>
</sacm:AssuranceCasePackage>`;
  for (const [language, said] of [
    ['en', ['The file has no argument elements to show.', 'Assurance case', 'The case has no terms.', 'The case has no evidence.', 'Nothing to review yet.']],
    ['ja', ['このファイルに表示できる論証要素はありません。', 'アシュアランスケース', 'このケースに用語はありません。', 'このケースには証拠がありません。', 'レビューするものはまだありません。']],
  ] as const) {
    await page.goto(`/?lang=${language}`);
    await page.getByTestId('open-file').setInputFiles({ name: 'empty.sacm.xmi', mimeType: 'application/xml', buffer: Buffer.from(xml) });
    await expect.poll(async () => (await hook(page))?.revision).toBe(1);
    const [navigatorEmpty, nothingSelected, noTerms, noEvidence, noReview] = said;
    await expect(page.locator('.af-dock-empty').filter({ hasText: navigatorEmpty })).toBeVisible();
    await expect(page.getByRole('tree', { name: /^(Argument Navigator|論証ナビゲーター)$/ })).toHaveCount(0);
    // Nothing selected: the case open, whose description may be written (#1358).
    await expect(page.getByTestId('package-type')).toHaveText(nothingSelected);
    // The bottom tabs: each says it is empty, and nothing more.
    for (const [tab, text] of [
      [/^(Glossary|用語集)$/, noTerms],
      [/^(Evidence|証拠)$/, noEvidence],
      [/^(Review|レビュー)$/, noReview],
    ] as const) {
      await page.getByRole('tab', { name: tab }).or(page.locator('.datum-rail').getByRole('button', { name: tab })).filter({ visible: true }).first().click();
      await expect(page.getByText(text, { exact: true })).toBeVisible();
    }
  }
});

test("a row has its element's menu, from the pointer and the keyboard, and Escape comes back to the row (#1299)", async ({ page }) => {
  await page.goto('/?sample=sacm_example_core_argument.sacm.xmi');
  const row = page.getByRole('tree', { name: 'Argument Navigator' }).locator('[role="treeitem"][data-value="cl_sub_1"]');
  await row.click({ button: 'right' });
  const menu = page.getByRole('menu');
  await expect(menu.getByRole('menuitem', { name: 'Add Goal' })).toBeVisible();
  await expect.poll(() => page.evaluate(() => window.__assuranceForge?.selected)).toBe('cl_sub_1');
  await page.keyboard.press('Escape');
  await expect(menu).toBeHidden();
  await row.focus();
  await page.keyboard.press('ContextMenu');
  await expect(menu.getByRole('menuitem', { name: 'Add Goal' })).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(menu).toBeHidden();
  await expect(row).toBeFocused();
});
