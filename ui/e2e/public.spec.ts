// The public decorator (R26 and W67 of the mapping record; M7 of the modular
// plan, MX16 and MX6 c): set and cleared from a node's menu, drawn, said in
// Element Properties, taken back by one undo; not cleared while an away
// element cites it through the interface, the menu naming it; a removal
// saying the module shares everything again; and, with an interface, the
// add-away dialog offering only what it publishes; the first public mark of a
// module with no interface made at once and said at the node with Undo, and
// the last cleared sharing it again (MX16; R4, UT3); an agent's proposal that
// sets one said the same when it is accepted (#753).

import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

import { expect, test, type Page } from '@playwright/test';
import { consequence, menuReason, toggletipSaid, subItem } from './patterns';
import { reviewReady } from './reviewRow';
import { wholeCase } from './wholeCase';

// An agent's proposal, P1, that makes SSn1 public (written by the core's Save Review).
const REPORT = readFileSync(fileURLToPath(new URL('./fixtures/modular-public.review.json', import.meta.url)), 'utf-8');

const SAMPLE = 'modular-public.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const dialog = (page: Page) => page.getByRole('dialog');
const explorer = (page: Page) => page.getByRole('tree', { name: /^(Case Explorer|ケースエクスプローラー)$/ });
const shown = async (page: Page) => (await hook(page)).diagram?.package ?? null;
const revision = async (page: Page) => (await hook(page))?.revision;
const moduleField = (page: Page) => dialog(page).getByTestId('away-module').getByRole('button', { name: /(Module|モジュール)$/ });
const rows = (page: Page) => dialog(page).getByTestId('away-elements').getByRole('grid').locator('tbody [role="row"]');
const listbox = (page: Page) => page.getByRole('listbox');

async function opened(page: Page, language = 'en', sample = SAMPLE) {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}&theme=light&lang=${language}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  // A case of several modules opens on them (#1304): these tests work in the whole case.
  await wholeCase(page, { ifModules: true });
}

/** Shows the module named `name`, chosen in the Case Explorer. */
async function showModule(page: Page, name: string, id: string) {
  // The module's row: its name, then its kind ("Braking Argument"), not its interface's.
  await explorer(page).getByRole('treeitem', { name: new RegExp(`^${name} `) }).click();
  await expect.poll(() => shown(page)).toBe(id);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** Opens a node's menu by a right-click on its centre, as drawn. */
async function menuOf(page: Page, id: string) {
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
  const view = state.viewport!;
  await page.mouse.click(box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY, {
    button: 'right',
  });
  const menu = page.getByRole('menu');
  await expect(menu).toBeVisible();
  return menu;
}

/** Whether the node `id` is drawn with the public decorator. */
async function drawnPublic(page: Page, id: string) {
  const node = (await hook(page)).diagram!.diagram.nodes.find((candidate) => candidate.id === id);
  return node?.decorators.some((decorator) => decorator.type === 'public') ?? null;
}

test('a goal is made public from its menu, drawn and said so, cleared again, and taken back by one undo', async ({ page }) => {
  await opened(page);
  await showModule(page, 'Steering', 'pkg_steering');
  expect(await drawnPublic(page, 'SG1')).toBe(false);
  await (await menuOf(page, 'SG1')).getByRole('menuitem', { name: 'Make public' }).click();
  // Steering had no interface: it has one now, said at the node too (MX16, UT3).
  await expect(status(page)).toHaveText('SG1 made public: Steering now shares only its public elements.');
  await expect(consequence(page)).toContainText('SG1 made public: Steering now shares only its public elements.');
  await expect.poll(() => revision(page)).toBe(2);
  await expect.poll(() => drawnPublic(page, 'SG1')).toBe(true);
  // Element Properties says it: its Public checkbox is ticked (UT8).
  await expect(page.getByTestId('element-public').getByRole('checkbox', { name: 'Public' })).toBeChecked();
  // Cleared from the same item, now its other words.
  await (await menuOf(page, 'SG1')).getByRole('menuitem', { name: 'Clear the public mark' }).click();
  // The last mark of the interface the editor made: it goes too (MX16).
  await expect(status(page)).toHaveText('SG1 is no longer public: Steering shares all its elements again.');
  await expect.poll(() => drawnPublic(page, 'SG1')).toBe(false);
  await expect(page.getByTestId('element-public').getByRole('checkbox', { name: 'Public' })).not.toBeChecked();
  // One undo step each.
  await page.keyboard.press('Control+z');
  await expect.poll(() => drawnPublic(page, 'SG1')).toBe(true);
  await page.keyboard.press('Control+z');
  await expect.poll(() => drawnPublic(page, 'SG1')).toBe(false);
  await expect.poll(() => revision(page)).toBe(5);
});

test('a public mark raises no problem: the interface and its citation are drawn as the decorator (#1327)', async ({ page }) => {
  await opened(page);
  await page.getByTestId('problem-counts').click();
  const problems = page.getByRole('listbox', { name: 'Problems' }).getByRole('option');
  await expect(problems.first()).toBeVisible();
  // The file's interfaces and their citations: drawn as the public decorator, not "a kind the diagram does not draw".
  await expect(problems.filter({ hasText: 'AF-VIEW-006' })).toHaveCount(0);
  await showModule(page, 'Steering', 'pkg_steering');
  await (await menuOf(page, 'SG1')).getByRole('menuitem', { name: 'Make public' }).click();
  await expect.poll(() => drawnPublic(page, 'SG1')).toBe(true);
  // The interface and the citation the mark wrote are none either (W67),
  // once the list is of the revision the mark made.
  await expect.poll(() => page.evaluate(() => window.__assuranceForgeReads?.problems ?? null)).toBe(await revision(page));
  await expect(problems.first()).toBeVisible();
  await expect(problems.filter({ hasText: 'AF-VIEW-006' })).toHaveCount(0);
});

test('the mark is not cleared while an away element cites it through the interface, and the menu names it', async ({ page }) => {
  await opened(page);
  await showModule(page, 'Braking', 'pkg_braking');
  expect(await drawnPublic(page, 'BA1')).toBe(true);
  const item = (await menuOf(page, 'BA1')).getByRole('menuitem', { name: 'Clear the public mark' });
  await expect(item).toHaveAttribute('aria-disabled', 'true');
  await expect(item).toHaveAccessibleDescription('Cited by BA1 (Vehicle)');
  await item.click({ force: true });
  await expect((await menuReason(item)).shown).toHaveText('Cited by BA1 (Vehicle)');
  await page.keyboard.press('Escape');
  await page.keyboard.press('Escape');
  expect(await revision(page)).toBe(1);
  // A goal that is not public is offered to be made so.
  await expect((await menuOf(page, 'BG2')).getByRole('menuitem', { name: 'Make public' })).toBeEnabled();
  await page.keyboard.press('Escape');
});

test('removing the last public element of an interface the editor made says its module shares everything again', async ({ page }) => {
  await opened(page);
  await showModule(page, 'Steering', 'pkg_steering');
  await (await menuOf(page, 'SSn1')).getByRole('menuitem', { name: 'Make public' }).click();
  await expect.poll(() => drawnPublic(page, 'SSn1')).toBe(true);
  await (await menuOf(page, 'SSn1')).getByRole('menuitem', { name: 'Remove' }).click();
  // Removed at once (R4): its citation in the interface went with it, and
  // the interface made for it, left with nothing, too (MX16).
  await expect.poll(() => drawnPublic(page, 'SSn1')).toBeNull();
  await expect(page.getByRole('alertdialog')).toHaveCount(0);
  const said = 'Solution SSn1 removed. Removed from its interface too: SSn1. Steering shares all its elements again.';
  await expect(status(page)).toHaveText(said);
  await expect(consequence(page)).toContainText(said);
  await consequence(page).getByRole('button', { name: 'Undo' }).click();
  await expect.poll(() => drawnPublic(page, 'SSn1')).toBe(true);
  await expect(consequence(page)).toBeHidden();
});

test('removing a public element whose interface keeps others says its citation went with it', async ({ page }) => {
  await opened(page);
  await showModule(page, 'Steering', 'pkg_steering');
  await (await menuOf(page, 'SSn1')).getByRole('menuitem', { name: 'Make public' }).click();
  await expect.poll(() => drawnPublic(page, 'SSn1')).toBe(true);
  await (await menuOf(page, 'SG1')).getByRole('menuitem', { name: 'Make public' }).click();
  await expect.poll(() => drawnPublic(page, 'SG1')).toBe(true);
  await (await menuOf(page, 'SSn1')).getByRole('menuitem', { name: 'Remove' }).click();
  await expect.poll(() => drawnPublic(page, 'SSn1')).toBeNull();
  // Its citation in the interface went with it (MX16): said, not silent.
  const said = 'Solution SSn1 removed. Removed from its interface too: SSn1.';
  await expect(status(page)).toHaveText(said);
  await expect(consequence(page)).toContainText(said);
  await consequence(page).getByRole('button', { name: 'Undo' }).click();
  await expect.poll(() => drawnPublic(page, 'SSn1')).toBe(true);
});

test('the first public mark of a module with no interface is made at once, and the popup at the node names the away elements it narrows', async ({ page }) => {
  // MX16 (decided 6 December 2026): Vehicle's away goal cites SG1, which
  // Steering no longer publishes once SSn1 is made public.
  await opened(page);
  await showModule(page, 'Steering', 'pkg_steering');
  await (await menuOf(page, 'SSn1')).getByRole('menuitem', { name: 'Make public' }).click();
  await expect(page.getByRole('alertdialog')).toHaveCount(0);
  await expect.poll(() => drawnPublic(page, 'SSn1')).toBe(true);
  const said = 'SSn1 made public: Steering now shares only its public elements. Away elements reported: SG1 (Vehicle).';
  await expect(status(page)).toHaveText(said);
  await expect(consequence(page)).toContainText(said);
  // Its Undo takes it back, and only it.
  await consequence(page).getByRole('button', { name: 'Undo' }).click();
  await expect.poll(() => drawnPublic(page, 'SSn1')).toBe(false);
  await expect(consequence(page)).toBeHidden();
  await expect.poll(() => revision(page)).toBe(3);
  // Made again, the popup closed by Escape: the status line still says it, with Undo.
  await (await menuOf(page, 'SSn1')).getByRole('menuitem', { name: 'Make public' }).click();
  await expect(consequence(page)).toContainText(said);
  await page.keyboard.press('Escape');
  await expect(consequence(page)).toBeHidden();
  await expect(status(page)).toHaveText(said);
  await expect(page.getByTestId('status-undo')).toBeVisible();
  // Cleared again, Steering shares everything, said at the node too.
  await (await menuOf(page, 'SSn1')).getByRole('menuitem', { name: 'Clear the public mark' }).click();
  const shared = 'SSn1 is no longer public: Steering shares all its elements again.';
  await expect(status(page)).toHaveText(shared);
  await expect(consequence(page)).toContainText(shared);
  await expect.poll(() => drawnPublic(page, 'SSn1')).toBe(false);
});

test('the first public mark names the module references whose goals it changes (#1771)', async ({ page }) => {
  // Vehicle names Braking twice, which stands for its top goal, BG1 (V16): with
  // only BSn1 public it stands for none.
  await opened(page, 'en', 'modular-references.sacm.xmi');
  await showModule(page, 'Braking', 'pkg_braking');
  await (await menuOf(page, 'BSn1')).getByRole('menuitem', { name: 'Make public' }).click();
  await expect.poll(() => drawnPublic(page, 'BSn1')).toBe(true);
  const said =
    'BSn1 made public: Braking now shares only its public elements. Module references whose goals changed: Braking (Vehicle, SACM ID ref_braking), Braking (Vehicle, SACM ID ref_braking_context).';
  await expect(status(page)).toHaveText(said);
  await expect(consequence(page)).toContainText(said);
});

test('with an interface, the add-away dialog offers only what it publishes, and says so', async ({ page }) => {
  await opened(page);
  await (await subItem((await menuOf(page, 'G1')), 'Add', 'Away Goal…')).click();
  // The (?) is beside the select, not part of its name.
  await expect(moduleField(page)).toHaveAccessibleName('Braking Module');
  // BG1 is published; BG2 is not, so it is not listed.
  await expect(rows(page)).toHaveCount(1);
  await expect(rows(page).nth(0)).toContainText('BG1');
  // Said behind a (?) by Module, not under it (DA2).
  const published = dialog(page).getByTestId('away-published-hint');
  await published.getByRole('button', { name: 'About the elements listed' }).click();
  await expect(await toggletipSaid(published)).toHaveText('Only its public elements are listed.');
  await page.keyboard.press('Escape');
  // The label beside it is the select's own: pressed, it focuses the select.
  await dialog(page).getByTestId('away-module').locator('.datum-field-label').getByText('Module', { exact: true }).click();
  await expect(moduleField(page)).toBeFocused();
  // Steering has none: all its goals, and no word of an interface.
  await moduleField(page).click();
  await listbox(page).getByRole('option', { name: /^Steering/ }).click();
  await expect(rows(page)).toHaveCount(1);
  await expect(rows(page).nth(0)).toContainText('SG1');
  await expect(dialog(page).getByTestId('away-published-hint')).toHaveCount(0);
  await expect(moduleField(page)).toHaveAccessibleName('Steering Module');
  await dialog(page).getByRole('button', { name: 'Cancel' }).click();
  await expect(dialog(page)).toBeHidden();

  // Published, BG2 is offered too.
  await showModule(page, 'Braking', 'pkg_braking');
  await (await menuOf(page, 'BG2')).getByRole('menuitem', { name: 'Make public' }).click();
  await expect.poll(() => drawnPublic(page, 'BG2')).toBe(true);
  await showModule(page, 'Vehicle', 'pkg_vehicle');
  await (await subItem((await menuOf(page, 'G1')), 'Add', 'Away Goal…')).click();
  await expect(rows(page)).toHaveCount(2);
  await expect(rows(page).nth(1)).toContainText('BG2');
});

test('the menu and the dialog speak Japanese', async ({ page }) => {
  await opened(page, 'ja');
  await showModule(page, 'Steering', 'pkg_steering');
  // What the first mark narrows, in Japanese, then taken back.
  await (await menuOf(page, 'SSn1')).getByRole('menuitem', { name: '公開する' }).click();
  await expect(consequence(page)).toContainText('SSn1 を公開しました。Steering は公開要素だけを共有します。報告される外部要素: SG1 (Vehicle)。');
  await consequence(page).getByRole('button', { name: '元に戻す' }).click();
  await expect.poll(() => drawnPublic(page, 'SSn1')).toBe(false);
  await (await menuOf(page, 'SG1')).getByRole('menuitem', { name: '公開する' }).click();
  await expect(status(page)).toHaveText('SG1 を公開しました。Steering は公開要素だけを共有します。');
  await showModule(page, 'Vehicle', 'pkg_vehicle');
  await (await subItem((await menuOf(page, 'G1')), '追加', '外部ゴール…')).click();
  const published = dialog(page).getByTestId('away-published-hint');
  await published.getByRole('button', { name: '表示される要素について' }).click();
  await expect(await toggletipSaid(published)).toHaveText('公開されている要素だけを表示しています。');
});

test.describe('the Public checkbox in Element Properties (UT8, R2)', () => {
  const box = (page: Page) => page.getByTestId('element-public').getByRole('checkbox', { name: 'Public' });
  const popup = consequence;

  async function select(page: Page, id: string) {
    const area = (await canvas(page).boundingBox())!;
    const state = await hook(page);
    const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
    const view = state.viewport!;
    await page.mouse.click(area.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, area.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY);
    await expect.poll(async () => (await hook(page)).selected).toBe(id);
    await expect(page.getByTestId('element-identifier')).toHaveValue(id);
  }

  test('sets and clears the mark as the menu does; narrowing the module, and sharing it again, is said at the checkbox with Undo', async ({ page }) => {
    await opened(page);
    await showModule(page, 'Steering', 'pkg_steering');
    await select(page, 'SG1');
    await expect(box(page)).not.toBeChecked();
    // What Public means is behind the (?), not under the checkbox.
    await page.getByTestId('element-public').getByRole('button', { name: 'About Public' }).click();
    await expect(await toggletipSaid(page.getByTestId('element-public-tip'))).toHaveText('Other modules can cite it.');
    await page.keyboard.press('Escape');
    await box(page).check();
    await expect.poll(() => drawnPublic(page, 'SG1')).toBe(true);
    const narrowed = 'SG1 made public: Steering now shares only its public elements.';
    await expect(popup(page)).toContainText(narrowed);
    await expect(status(page)).toHaveText(narrowed);
    await expect(page.getByTestId('status-undo')).toBeVisible();
    await expect(box(page)).toBeChecked();
    // Cleared: the last mark, and Steering shares everything again.
    await box(page).uncheck();
    await expect.poll(() => drawnPublic(page, 'SG1')).toBe(false);
    const shared = 'SG1 is no longer public: Steering shares all its elements again.';
    await expect(popup(page)).toContainText(shared);
    await expect(status(page)).toHaveText(shared);
    // The popup's Undo takes that back, and only that.
    await popup(page).getByRole('button', { name: 'Undo' }).click();
    await expect.poll(() => drawnPublic(page, 'SG1')).toBe(true);
    await expect(popup(page)).toBeHidden();
    await expect(box(page)).toBeChecked();
    await expect.poll(() => revision(page)).toBe(4);
  });

  test('the first mark, which narrows what away elements cite, asks nothing: the popup names them, and Undo takes it back', async ({ page }) => {
    await opened(page);
    await showModule(page, 'Steering', 'pkg_steering');
    await select(page, 'SSn1');
    await box(page).check();
    await expect(page.getByRole('alertdialog')).toHaveCount(0);
    await expect.poll(() => drawnPublic(page, 'SSn1')).toBe(true);
    const said = 'SSn1 made public: Steering now shares only its public elements. Away elements reported: SG1 (Vehicle).';
    await expect(popup(page)).toContainText(said);
    await expect(status(page)).toHaveText(said);
    // From the status line, for whoever does not see the popup.
    await page.getByTestId('status-undo').click();
    await expect.poll(() => drawnPublic(page, 'SSn1')).toBe(false);
    await expect(box(page)).not.toBeChecked();
    await expect(page.getByTestId('status-undo')).toHaveCount(0);
    await expect.poll(() => revision(page)).toBe(3);
  });

  test('a mark that changes only the element is said in the status line alone', async ({ page }) => {
    await opened(page);
    await showModule(page, 'Braking', 'pkg_braking');
    // Braking has an interface already: making BG2 public only adds it.
    await select(page, 'BG2');
    await box(page).check();
    await expect.poll(() => drawnPublic(page, 'BG2')).toBe(true);
    await expect(status(page)).toHaveText('BG2 made public.');
    await expect(popup(page)).toBeHidden();
    // The status line offers Undo for it, as for any edit (UT3).
    await expect(page.getByTestId('status-undo')).toBeVisible();
    await box(page).uncheck();
    await expect.poll(() => drawnPublic(page, 'BG2')).toBe(false);
    await expect(popup(page)).toBeHidden();
  });

  test('is offered only where the menu offers it: not on a strategy, nor on an away element', async ({ page }) => {
    await opened(page);
    await showModule(page, 'Steering', 'pkg_steering');
    const strategy = (await hook(page)).diagram!.diagram.nodes.find((node) => node.kind === 'strategy');
    if (strategy) {
      await select(page, strategy.id);
      await expect(page.getByTestId('element-public')).toHaveCount(0);
    }
    await showModule(page, 'Vehicle', 'pkg_vehicle');
    const away = (await hook(page)).diagram!.diagram.nodes.find((node) => node.away);
    expect(away).toBeDefined();
    const area = (await canvas(page).boundingBox())!;
    const view = (await hook(page)).viewport!;
    await page.mouse.click(area.x + (away!.bounds.x + away!.bounds.width / 2) * view.scale + view.offsetX, area.y + (away!.bounds.y + away!.bounds.height / 2) * view.scale + view.offsetY);
    await expect.poll(async () => (await hook(page)).selected).toBe(away!.id);
    await expect(page.getByTestId('element-away-open')).toBeVisible();
    await expect(page.getByTestId('element-public')).toHaveCount(0);
  });

  test('speaks Japanese', async ({ page }) => {
    await opened(page, 'ja');
    await showModule(page, 'Steering', 'pkg_steering');
    await select(page, 'SG1');
    const ja = page.getByTestId('element-public').getByRole('checkbox', { name: '公開' });
    await ja.check();
    await expect(popup(page)).toContainText('SG1 を公開しました。Steering は公開要素だけを共有します。');
    await page.getByTestId('element-public').getByRole('button', { name: '公開について' }).click();
    await expect(await toggletipSaid(page.getByTestId('element-public-tip'))).toHaveText('他のモジュールから引用できます。');
  });
});

test.describe('accepting an agent’s proposal that sets a public mark (#753)', () => {
  const reviewTab = async (page: Page) => {
    const name = /^(Review|レビュー)( ?[(（]\d+[)）])?$/;
    await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
    await expect(page.getByTestId('review-panel')).toBeVisible();
  };

  /** The case with the agent's P1, chosen in the Review tab, which previews it (RT9). */
  async function chosen(page: Page, language = 'en') {
    await opened(page, language);
    await page.getByTestId('open-review-file').setInputFiles({ name: 'modular-public.review.json', mimeType: 'application/json', buffer: Buffer.from(REPORT) });
    await showModule(page, 'Steering', 'pkg_steering');
    await reviewTab(page);
    await page.getByTestId('review-panel').getByRole('option').first().click();
    await expect(page.getByTestId('proposal-banner')).toBeVisible();
    await reviewReady(page, 'P1');
  }

  async function accept(page: Page) {
    await page.getByTestId('review-proposal-accept').click();
    await page.getByTestId('proposal-accept-confirm').click();
  }

  test('says what it narrowed, as the menu does: in the status line and at the node, and Undo takes it back', async ({ page }) => {
    await chosen(page);
    const before = (await revision(page))!;
    await accept(page);
    await expect(page.getByTestId('proposal-banner')).toHaveCount(0);
    await expect.poll(() => drawnPublic(page, 'SSn1')).toBe(true);
    const said = 'Proposal P1 accepted. Steering now shares only its public elements. Away elements reported: SG1 (Vehicle).';
    await expect(status(page)).toHaveText(said);
    await expect(consequence(page)).toContainText(said);
    // One undo step: the popup's Undo takes the accept back.
    await consequence(page).getByRole('button', { name: 'Undo' }).click();
    await expect.poll(() => drawnPublic(page, 'SSn1')).toBe(false);
    await expect(consequence(page)).toBeHidden();
    expect(await revision(page)).toBeGreaterThan(before);
  });

  test('accepted with no preview open, says the same', async ({ page }) => {
    await chosen(page);
    await page.getByTestId('proposal-close').click();
    await expect(page.getByTestId('review-proposal').getByRole('heading', { level: 3 })).toContainText('Proposal P1 waiting');
    await expect(page.getByTestId('proposal-banner')).toHaveCount(0);
    await accept(page);
    await expect.poll(() => drawnPublic(page, 'SSn1')).toBe(true);
    await expect(status(page)).toHaveText('Proposal P1 accepted. Steering now shares only its public elements. Away elements reported: SG1 (Vehicle).');
    await expect(page.getByTestId('status-undo')).toBeVisible();
  });

  test('speaks Japanese', async ({ page }) => {
    await chosen(page, 'ja');
    await accept(page);
    const said = '提案 P1 を承認しました。Steering は公開要素だけを共有します。報告される外部要素: SG1 (Vehicle)。';
    await expect(status(page)).toHaveText(said);
    await expect(consequence(page)).toContainText(said);
  });
});

test.describe('Public in: a checkbox per module around the node (W107, #1361)', () => {
  const group = (page: Page) => page.getByRole('group', { name: 'Public in' });
  const at = (page: Page, name: string) => group(page).getByRole('checkbox', { name });

  async function chosen(page: Page, module: string, pkg: string, id: string) {
    await page.goto('/?sample=nested-modules.sacm.xmi');
    await wholeCase(page);
    await showModule(page, module, pkg);
    const area = (await canvas(page).boundingBox())!;
    const state = await hook(page);
    const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
    const view = state.viewport!;
    await page.mouse.click(area.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, area.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY);
    await expect.poll(async () => (await hook(page)).selected).toBe(id);
    await expect(group(page)).toBeVisible();
  }

  test('checking the outer module publishes every module between, said at the checkbox; one Undo takes it back', async ({ page }) => {
    await chosen(page, 'Braking', 'pkg_braking', 'BSn1');
    // In place of the one checkbox, its own module first.
    await expect(page.getByTestId('element-public')).toHaveCount(0);
    await expect(group(page).getByRole('checkbox')).toHaveCount(2);
    await expect(at(page, 'Braking')).not.toBeChecked();
    await page.getByRole('button', { name: 'About Public in' }).click();
    await expect(await toggletipSaid(page.getByTestId('element-public-in-tip'))).toHaveText('Modules outside a checked module can cite it.');
    await page.keyboard.press('Escape');
    // By the keyboard.
    await at(page, 'System').focus();
    await page.keyboard.press('Space');
    await expect(at(page, 'System')).toBeChecked();
    await expect(at(page, 'Braking')).toBeChecked();
    await expect.poll(() => drawnPublic(page, 'BSn1')).toBe(true);
    const said = 'BSn1 made public in Braking, System.';
    await expect(consequence(page)).toContainText(said);
    await expect(status(page)).toHaveText(said);
    await consequence(page).getByRole('button', { name: 'Undo' }).click();
    await expect.poll(() => drawnPublic(page, 'BSn1')).toBe(false);
    await expect(at(page, 'System')).not.toBeChecked();
    await expect(at(page, 'Braking')).not.toBeChecked();
    await expect.poll(() => revision(page)).toBe(3);
  });

  test('unchecking the outer module leaves the inner one; unchecking the inner one clears both', async ({ page }) => {
    await chosen(page, 'Vehicle', 'pkg_vehicle', 'G1');
    await expect(at(page, 'Vehicle')).toBeChecked();
    await at(page, 'System').check();
    await expect(status(page)).toHaveText('G1 made public in System.');
    // Nothing else changed: said in the status line alone.
    await expect(consequence(page)).toBeHidden();
    await at(page, 'System').uncheck();
    await expect(status(page)).toHaveText('G1 is no longer public in System.');
    await expect(at(page, 'Vehicle')).toBeChecked();
    await expect.poll(() => drawnPublic(page, 'G1')).toBe(true);
    await at(page, 'System').check();
    await expect(status(page)).toHaveText('G1 made public in System.');
    // By the keyboard: WebKit gives no focus to a checkbox that is clicked, so none would come back to it.
    await at(page, 'Vehicle').focus();
    await page.keyboard.press('Space');
    await expect(status(page)).toHaveText('G1 is no longer public in Vehicle, System.');
    await expect(at(page, 'System')).not.toBeChecked();
    await expect.poll(() => drawnPublic(page, 'G1')).toBe(false);
    // Undone by the keyboard, from the popup: the focus stays in the group.
    await page.keyboard.press('F6');
    await page.keyboard.press('Enter');
    await expect(at(page, 'System')).toBeChecked();
    await expect(group(page).locator('input:focus')).toHaveCount(1);
    // From the node's menu, every module is cleared, and named.
    await (await menuOf(page, 'G1')).getByRole('menuitem', { name: 'Clear the public mark' }).click();
    await expect(status(page)).toHaveText('G1 is no longer public in Vehicle, System.');
    await expect(consequence(page)).toContainText('G1 is no longer public in Vehicle, System.');
    await expect(at(page, 'Vehicle')).not.toBeChecked();
  });

  test('a module an away element cites it through is unavailable, naming it', async ({ page }) => {
    await chosen(page, 'Braking', 'pkg_braking', 'BG1');
    await expect(at(page, 'System')).toBeChecked();
    await expect(at(page, 'System')).toHaveAttribute('aria-disabled', 'true');
    await expect(group(page)).toContainText('Cited by BG1 (Operations)');
    await at(page, 'System').click({ force: true });
    await expect(at(page, 'System')).toBeChecked();
    await expect.poll(() => revision(page)).toBe(1);
  });
});
