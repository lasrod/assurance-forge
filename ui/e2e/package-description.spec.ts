// The description of a module, a contract module and the case (#1358, W102,
// decided by the maintainer on 18 December 2026): with nothing selected,
// Element Properties shows the module, contract module or case whose diagram
// is open, its kind, its name, a field (#2016), and its description in English
// and the case's second language, the fields a statement uses. A package
// with none shows the empty fields. Each text applied is one edit and one
// undo step; a module's is drawn on its symbol in the architecture view.

import { expect, test, type Page } from '@playwright/test';
import { showLanguage } from './language-switch';

const ARCHITECTURE = 'architecture.sacm.xmi';
const MODULAR = 'modular.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const revision = async (page: Page) => (await hook(page))?.revision;
const status = (page: Page) => page.getByTestId('status');
const row = (page: Page, name: string | RegExp) => page.locator('.af-explorer').getByRole('tree').getByRole('treeitem', { name });
const panel = (page: Page) => page.getByTestId('package-properties');
const english = (page: Page) => page.getByTestId('package-description');
const second = (page: Page) => page.getByTestId('package-description-second');

async function opened(page: Page, sample: string, language: 'en' | 'ja' = 'en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}&theme=light&lang=${language}`);
  await expect.poll(() => revision(page)).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** Waits for a layout after `before`: the view asked for is drawn. */
async function relaid(page: Page, before: number) {
  await expect.poll(async () => (await hook(page)).diagram?.layout ?? 0).toBeGreaterThan(before);
}

/** The text the diagram shown draws on the symbol `id`. */
async function drawn(page: Page, id: string) {
  const node = (await hook(page)).diagram!.diagram.nodes.find((each) => each.id === id);
  return node ? node.text.map((line) => line.text).join(' ') : null;
}

test('the case’s architecture view shows the case, a module’s the module, and a contract module’s the contract module', async ({ page }) => {
  await opened(page, ARCHITECTURE);
  // A case of modules opens on their architecture view: the case is what is open.
  await expect(panel(page)).toBeVisible();
  await expect(page.getByTestId('package-type')).toHaveText('Assurance case');
  await expect(page.getByTestId('package-name')).toHaveValue('Architecture');
  await expect(english(page)).toHaveValue(/^A case of modules for the architecture view/);
  await expect(english(page)).toHaveAttribute('lang', 'en');
  await showLanguage(page, 'JA');
  await expect(second(page)).toHaveValue(/^アーキテクチャ/);
  await expect(second(page)).toHaveAttribute('lang', 'ja');

  let layout = (await hook(page)).diagram!.layout;
  await row(page, 'Vehicle Argument').click();
  await relaid(page, layout);
  await expect(page.getByTestId('package-type')).toHaveText('Module');
  await expect(page.getByTestId('package-name')).toHaveValue('Vehicle');
  await expect(second(page)).toHaveValue('機能ごとに論証する車両。');
  await showLanguage(page, 'EN');
  await expect(english(page)).toHaveValue('The vehicle argued over its functions.');

  layout = (await hook(page)).diagram!.layout;
  await row(page, /^BrakingContract/).click();
  await relaid(page, layout);
  await expect(page.getByTestId('package-type')).toHaveText('Contract Module');
  await expect(english(page)).toHaveValue('How braking supports the vehicle.');
});

test('a module’s description is written in one edit, drawn on its symbol, and taken back by one undo', async ({ page }) => {
  await opened(page, ARCHITECTURE);
  const layout = (await hook(page)).diagram!.layout;
  await row(page, 'Vehicle Argument').click();
  await relaid(page, layout);
  await english(page).fill('The vehicle, function by function.');
  // Leaving the field applies it, as a statement's.
  await english(page).press('Tab');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText('Description changed.');
  await expect(english(page)).toHaveValue('The vehicle, function by function.');
  await showLanguage(page, 'JA');
  await expect(second(page)).toHaveValue('機能ごとに論証する車両。');
  await showLanguage(page, 'EN');

  // The case's architecture view draws it on the module's symbol, in the language shown (#1690).
  const before = (await hook(page)).diagram!.layout;
  await row(page, 'Architecture Assurance case').click();
  await relaid(page, before);
  await expect.poll(() => drawn(page, 'pkg_vehicle')).toContain('The vehicle, function by function.');

  // One undo takes it back.
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => revision(page)).toBe(3);
  await expect.poll(() => drawn(page, 'pkg_vehicle')).toContain('The vehicle argued over its functions.');
});

test('a module with no description shows the empty fields, ready to type; the text made is its description', async ({ page }) => {
  await opened(page, MODULAR);
  const layout = (await hook(page)).diagram!.layout;
  await row(page, 'Braking Argument').click();
  await relaid(page, layout);
  await expect(page.getByTestId('package-type')).toHaveText('Module');
  await expect(english(page)).toHaveValue('');
  await expect(english(page)).toBeEditable();
  await expect(page.getByRole('button', { name: /^Add/ })).toHaveCount(0);
  await english(page).fill('The braking system, by its functions.');
  await english(page).press('ControlOrMeta+Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(english(page)).toHaveValue('The braking system, by its functions.');
  // Emptied, the description goes again.
  await english(page).fill('');
  await english(page).press('ControlOrMeta+Enter');
  await expect.poll(() => revision(page)).toBe(3);
  await expect(english(page)).toHaveValue('');
});

test('Escape on the canvas clears the selection and the panel shows what is open, Enter reaches its name', async ({ page }) => {
  await opened(page, MODULAR);
  const layout = (await hook(page)).diagram!.layout;
  await row(page, 'Vehicle Argument').click();
  await relaid(page, layout);
  // A node selected shows the node.
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem').first().click();
  await expect(page.getByTestId('element-properties')).toBeVisible();
  await expect(panel(page)).toHaveCount(0);
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('Escape');
  await expect.poll(async () => (await hook(page)).selected).toBeNull();
  await expect(panel(page)).toBeVisible();
  await expect(page.getByTestId('package-name')).toHaveValue('Vehicle');
  // Enter on the canvas, as for a node (#1293): the first field, its name.
  await page.keyboard.press('Enter');
  await expect(page.getByTestId('package-name')).toBeFocused();
  await expect(page.getByTestId('package-name')).toHaveAccessibleName(/Name/);
});

test('in Japanese the case’s fields are labelled and say their language', async ({ page }) => {
  await opened(page, ARCHITECTURE, 'ja');
  await expect(page.getByTestId('package-type')).toHaveText('アシュアランスケース');
  await expect(second(page)).toHaveAttribute('lang', 'ja');
  await second(page).fill('モジュールで構成したケース。');
  await second(page).press('ControlOrMeta+Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(second(page)).toHaveValue('モジュールで構成したケース。');
  await showLanguage(page, 'EN');
  await expect(english(page)).toHaveValue(/^A case of modules for the architecture view/);
});

test('in a pattern file, Enter on the canvas with nothing selected leaves a hidden Element Properties hidden', async ({ page }) => {
  await opened(page, 'pattern-file.sacm.xmi');
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  const shown = page.getByRole('menu', { name: 'View' }).getByRole('group', { name: 'Panels' }).getByRole('menuitemcheckbox', { name: 'Element Properties', exact: true });
  await expect(shown).toHaveAttribute('aria-checked', 'true');
  await shown.click();
  await page.keyboard.press('Escape');
  const region = page.getByRole('region', { name: 'Element Properties' });
  await expect(region).toHaveCount(0);
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('Escape');
  await expect.poll(async () => (await hook(page)).selected).toBeNull();
  await page.keyboard.press('Enter');
  // The frames the description would be waited for pass: nothing comes back.
  await page.evaluate(() => new Promise((done) => setTimeout(done, 300)));
  await expect(region).toHaveCount(0);
});

test('the name of a module, a contract module and the case is changed in its field, one undo step each (#2016)', async ({ page }) => {
  await opened(page, ARCHITECTURE);
  const name = page.getByTestId('package-name');
  await expect(page.getByRole('button', { name: /^Rename/ })).toHaveCount(0);
  await name.fill('Architecture, renamed');
  await name.press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(row(page, /^Architecture, renamed/)).toHaveCount(1);
  let at = 2;
  for (const [of, to, said] of [
    [/^Vehicle /, 'Vehicle2', 'Module Vehicle2 renamed.'],
    [/^BrakingContract/, 'Contract2', null],
  ] as const) {
    const { layout } = (await hook(page)).diagram!;
    await row(page, of).first().click();
    await relaid(page, layout);
    const before = await name.inputValue();
    await name.fill(to);
    await name.press('Enter');
    await expect.poll(() => revision(page)).toBe((at += 1));
    await expect(name).toHaveValue(to);
    await expect(row(page, new RegExp(`^${to}`))).toHaveCount(1);
    if (said) await expect(status(page)).toContainText(to);
    await page.locator('.af-canvas-host').focus();
    await page.keyboard.press('ControlOrMeta+z');
    await expect.poll(() => revision(page)).toBe((at += 1));
    await expect(name).toHaveValue(before);
    await expect(status(page)).toContainText(/^Undone: /);
  }
  // One the core refuses stays in the field, which says why.
  await name.fill(' ');
  await name.press('Enter');
  await page.waitForTimeout(200);
  expect(await revision(page)).toBe(at);
});
