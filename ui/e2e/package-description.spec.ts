// The description of a module, a contract module and the case (#1358, W102,
// decided by the maintainer on 18 December 2026): with nothing selected,
// Element Properties shows the module, contract module or case whose diagram
// is open, its kind, its name with Rename…, and its description in English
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
  await expect(page.getByTestId('package-name')).toHaveText('Architecture');
  await expect(english(page)).toHaveValue(/^A case of modules for the architecture view/);
  await expect(english(page)).toHaveAttribute('lang', 'en');
  await showLanguage(page, 'JA');
  await expect(second(page)).toHaveValue(/^アーキテクチャ/);
  await expect(second(page)).toHaveAttribute('lang', 'ja');
  await expect(page.getByTestId('package-rename')).toHaveText('Rename Case…');

  let layout = (await hook(page)).diagram!.layout;
  await row(page, 'Vehicle Argument').click();
  await relaid(page, layout);
  await expect(page.getByTestId('package-type')).toHaveText('Module');
  await expect(page.getByTestId('package-name')).toHaveText('Vehicle');
  await expect(second(page)).toHaveValue('機能ごとに論証する車両。');
  await showLanguage(page, 'EN');
  await expect(english(page)).toHaveValue('The vehicle argued over its functions.');
  await expect(page.getByTestId('package-rename')).toHaveText('Rename Module…');

  layout = (await hook(page)).diagram!.layout;
  await row(page, /^BrakingContract/).click();
  await relaid(page, layout);
  await expect(page.getByTestId('package-type')).toHaveText('Contract Module');
  await expect(english(page)).toHaveValue('How braking supports the vehicle.');
  await expect(page.getByTestId('package-rename')).toHaveText('Rename Contract Module…');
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

test('Escape on the canvas clears the selection and the panel shows what is open, Enter reaches its description, and Rename… opens the dialog', async ({ page }) => {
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
  await expect(page.getByTestId('package-name')).toHaveText('Vehicle');
  // Enter on the canvas, as for a node (#1293): the first field, its description.
  await page.keyboard.press('Enter');
  await expect(english(page)).toBeFocused();
  await expect(english(page)).toHaveAccessibleName(/Description/);
  await page.getByTestId('package-rename').click();
  await expect(page.getByRole('dialog')).toHaveAccessibleName('Rename the module');
  await expect(page.getByTestId('module-name')).toHaveValue('Vehicle');
  await page.keyboard.press('Escape');
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await expect(page.getByTestId('package-rename')).toBeFocused();
});

test('in Japanese the case’s fields are labelled and say their language', async ({ page }) => {
  await opened(page, ARCHITECTURE, 'ja');
  await expect(page.getByTestId('package-type')).toHaveText('アシュアランスケース');
  await expect(page.getByTestId('package-rename')).toHaveText('ケース名を変更…');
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

for (const language of ['en', 'ja'] as const) {
  test(`each rename button is whole within its row at the panel’s first width, ${language} (#2000)`, async ({ page }) => {
    await opened(page, ARCHITECTURE, language);
    const rename = page.getByTestId('package-rename');
    const labels = new Set<string | null>();
    for (const name of [null, /^Vehicle /, /^BrakingContract/]) {
      if (name) {
        const { layout } = (await hook(page)).diagram!;
        await row(page, name).first().click();
        await relaid(page, layout);
      }
      await expect(rename).toBeVisible();
      labels.add(await rename.textContent());
      expect(await rename.evaluate((each) => each.getBoundingClientRect().right - each.parentElement!.getBoundingClientRect().right)).toBeLessThanOrEqual(0);
    }
    // The case's, the module's and the contract module's.
    expect(labels.size).toBe(3);
  });
}
