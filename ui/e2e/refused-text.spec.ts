// A text the core refused is in its field alone, so a save cannot keep it:
// leaving the open file asks once, and Go back returns to it (S11, #1775).

import { expect, test, type Page } from '@playwright/test';
import { showLanguage } from './language-switch';
import { wholeCase } from './wholeCase';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const question = (page: Page) => page.getByRole('alertdialog');
const id = (page: Page) => page.getByTestId('element-identifier');
const row = (page: Page, name: RegExp) => page.locator('[role="treeitem"]').filter({ hasText: name }).first();

/** The vehicle module's Sn1 selected, and an ID another element of its module has typed over its own. */
async function refused(page: Page, query = '', leave = true) {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=modules-numbered-per-module.sacm.xmi${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await wholeCase(page, { ifModules: true });
  await row(page, /\[Vehicle\]Sn1/).click();
  await expect(id(page)).toHaveValue('Sn1');
  await id(page).fill('G3');
  if (!leave) return;
  await id(page).press('Enter');
  await expect(id(page)).toHaveAttribute('aria-invalid', 'true');
}

async function fileMenu(page: Page, item: string) {
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name: item, exact: true }).click();
}

/** Its field has the focus again, with what was typed and why it was refused. */
async function backInField(page: Page) {
  await expect(question(page)).toHaveCount(0);
  await expect(id(page)).toBeFocused();
  await expect(id(page)).toHaveValue('G3');
  await expect(id(page)).toHaveAttribute('aria-invalid', 'true');
  await expect(id(page)).toHaveAccessibleDescription(/Error: Another element of this module has that ID\./);
}

/** The core refuses each call of `method`: its argument `at` names nothing there is. */
const refuseTexts = (page: Page, method: string, at: number) =>
  page.addInitScript(
    ([refused, at]) => {
      const send = Worker.prototype.postMessage;
      Worker.prototype.postMessage = function (this: Worker, ...args: unknown[]) {
        const message = args[0] as { method?: string; args?: unknown[] } | null;
        if (message?.method !== refused) return Reflect.apply(send, this, args);
        return Reflect.apply(send, this, [{ ...message, args: message.args!.map((each, index) => (index === at ? 'no-such' : each)) }, ...args.slice(1)]);
      } as typeof send;
    },
    [method, at] as const,
  );

const drop = (page: Page) =>
  page.evaluate(async () => {
    const text = await (await fetch('/samples/sacm_example_core_argument.sacm.xmi')).text();
    const data = new DataTransfer();
    data.items.add(new File([text], 'next.sacm.xmi'));
    document.querySelector('.af-canvas-host')!.dispatchEvent(new DragEvent('drop', { bubbles: true, cancelable: true, dataTransfer: data }));
  });

test('opening another case asks about a refused text, and Go back or Escape returns to its field', async ({ page }) => {
  await refused(page);
  await fileMenu(page, 'New Case');
  await expect(question(page)).toHaveAccessibleName('Open without the refused text?');
  await expect(question(page).getByRole('button')).toHaveText(['Go back', 'Open without it']);
  await question(page).getByRole('button', { name: 'Go back' }).click();
  await backInField(page);

  await fileMenu(page, 'New Case');
  await expect(question(page)).toBeVisible();
  await page.keyboard.press('Escape');
  await backInField(page);

  await fileMenu(page, 'New Case');
  await question(page).getByRole('button', { name: 'Open without it' }).click();
  await expect.poll(async () => (await hook(page)).diagram?.diagram.nodes.length).toBe(1);
  await expect(question(page)).toHaveCount(0);
});

test('with changes not saved too there is one question, which offers no save', async ({ page }) => {
  await refused(page, '', false);
  await page.keyboard.press('Escape');
  await page.getByTestId('element-statement').fill('Stopping distances were measured.');
  await page.getByTestId('element-statement').press('Tab');
  await expect.poll(async () => (await hook(page)).revision).toBe(2);
  await id(page).fill('G3');
  await id(page).press('Enter');
  await expect(id(page)).toHaveAttribute('aria-invalid', 'true');

  await drop(page);
  await expect(question(page)).toHaveAccessibleName('Open without the refused text and the unsaved changes to modules-numbered-per-module.sacm.xmi?');
  await expect(question(page).getByRole('button')).toHaveText(['Go back', 'Open without them']);
  await question(page).getByRole('button', { name: 'Go back' }).click();
  await backInField(page);

  await drop(page);
  await question(page).getByRole('button', { name: 'Open without them' }).click();
  await expect(page).toHaveTitle(/next\.sacm\.xmi/);
  await expect(question(page)).toHaveCount(0);
});

test('a text refused in an element no longer shown is asked about, and Go back shows the element', async ({ page }) => {
  await refused(page);
  await row(page, /\[Vehicle\]G1/).click();
  await expect(id(page)).toHaveValue('G1');
  await fileMenu(page, 'Close');
  await expect(question(page)).toHaveAccessibleName('Close without the refused text?');
  await question(page).getByRole('button', { name: 'Go back' }).click();
  await backInField(page);
  expect((await hook(page)).selected).toBe('v_Sn1');
});

test('Go back shows Element Properties where it is turned off', async ({ page }) => {
  await refused(page);
  await page.setViewportSize({ width: 640, height: 900 });
  await expect(id(page)).toHaveCount(0);
  await drop(page);
  await question(page).getByRole('button', { name: 'Go back' }).click();
  await backInField(page);
});

test('a text refused in one language is gone back to from the other', async ({ page }) => {
  await refuseTexts(page, 'setText', 0);
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto('/?sample=languages.sacm.xmi');
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await page.locator('[role="treeitem"]').filter({ hasText: 'G1' }).first().click();
  await expect(id(page)).toHaveValue('G1');
  await showLanguage(page, 'DE');
  const german = page.getByTestId('element-statement-second');
  await german.fill('Der Wagen ist sicher.');
  await german.press('Tab');
  await expect(german).toHaveAttribute('aria-invalid', 'true');
  await showLanguage(page, 'EN');
  await expect(german).toHaveCount(0);
  await drop(page);
  await question(page).getByRole('button', { name: 'Go back' }).click();
  await expect(german).toBeFocused();
  await expect(german).toHaveValue('Der Wagen ist sicher.');
  await expect(german).toHaveAttribute('aria-invalid', 'true');
});

test('a definition refused in the Glossary is gone back to, its tab and term shown', async ({ page }) => {
  await refuseTexts(page, 'setTermText', 0);
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto('/?sample=terms.sacm.xmi');
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await page.getByRole('button', { name: 'Glossary', exact: true }).click();
  const list = page.getByTestId('glossary-list');
  await list.getByRole('treeitem', { name: /^hazard/i }).first().click();
  const definition = page.getByTestId('glossary-definition');
  await definition.fill('What can hurt someone.');
  await definition.press('Tab');
  await expect(definition).toHaveAttribute('aria-invalid', 'true');
  await page.getByRole('tab', { name: 'Evidence', exact: true }).click();
  await expect(definition).toHaveCount(0);
  await drop(page);
  await question(page).getByRole('button', { name: 'Go back' }).click();
  await expect(definition).toBeFocused();
  await expect(definition).toHaveValue('What can hurt someone.');
});

test('one still being typed as the file is left is asked about, and the browser asks before the page goes', async ({ page }) => {
  await refused(page, '', false);
  await drop(page);
  await expect(question(page)).toHaveAccessibleName('Open without the refused text?');
  await page.keyboard.press('Escape');
  await backInField(page);
  const leaving = () => page.evaluate(() => !window.dispatchEvent(new Event('beforeunload', { cancelable: true })));
  expect(await leaving()).toBe(true);
  await id(page).press('Escape');
  expect(await leaving()).toBe(false);
});

test('in Japanese', async ({ page }) => {
  await refused(page, '&lang=ja');
  await drop(page);
  await expect(question(page)).toHaveAccessibleName('適用できなかったテキスト 1 件を破棄して開きますか？');
  await expect(question(page).getByRole('button')).toHaveText(['戻る', '破棄して開く']);
});
