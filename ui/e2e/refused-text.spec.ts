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
  await expect(question(page)).toHaveAccessibleName('Open without the text that was not applied?');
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
  await expect(question(page)).toHaveAccessibleName('Open without the text that was not applied and the unsaved changes to modules-numbered-per-module.sacm.xmi?');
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
  await expect(question(page)).toHaveAccessibleName('Close without the text that was not applied?');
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
  await expect(german).toHaveAccessibleDescription(/Error: /);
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
  await expect(definition).toHaveAttribute('aria-invalid', 'true');
  await expect(definition).toHaveAccessibleDescription(/Error: /);
});

/** Shows the case's modules, a diagram that draws none of its elements. */
async function showModules(page: Page) {
  await page.locator('.af-explorer').getByRole('treeitem', { name: /^IdentifiersPerModule/ }).click();
  await expect.poll(async () => (await hook(page)).diagram?.architecture ?? null).not.toBeNull();
}

test('a text refused in an element moved to another module since is asked about, and gone back to there', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto('/?sample=modular-public.sacm.xmi');
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await page.locator('.af-explorer').getByRole('treeitem', { name: 'Braking Argument', exact: true }).click();
  await expect.poll(async () => (await hook(page)).diagram?.package ?? null).toBe('pkg_braking');
  // The last of each, after the away ones that cite them.
  const own = (name: string) => page.locator('[role="treeitem"]').filter({ hasText: name }).last();
  await own('BSn1').click();
  await expect.poll(async () => (await hook(page)).diagram?.package ?? null).toBe('pkg_braking');
  await expect(id(page)).toHaveValue('BSn1');
  await id(page).fill('BG1');
  await id(page).press('Enter');
  await expect(id(page)).toHaveAttribute('aria-invalid', 'true');
  await own('BG2').click({ button: 'right' });
  await page.getByRole('menuitem', { name: 'Move to Module…' }).click();
  await page.getByTestId('move-module-select').getByRole('button').click();
  await page.getByRole('option', { name: /^Steering/ }).click();
  await page.getByTestId('move-module-confirm').click();
  await expect.poll(async () => (await hook(page)).revision).toBe(2);
  await expect.poll(async () => (await hook(page)).diagram!.diagram.nodes.map((node) => node.id)).not.toContain('BSn1');
  await fileMenu(page, 'New Case');
  await expect(question(page)).toHaveAccessibleName('Open without the text that was not applied and the unsaved changes to modular-public.sacm.xmi?');
  await question(page).getByRole('button', { name: 'Go back' }).click();
  await expect(id(page)).toBeFocused();
  await expect(id(page)).toHaveValue('BG1');
  await expect(id(page)).toHaveAccessibleDescription(/Error: /);
  expect((await hook(page)).selected).toBe('BSn1');
  expect((await hook(page)).diagram?.package).toBe('pkg_steering');
});

test('an element that is gone has no text to ask about, until an Undo brings it back', async ({ page }) => {
  await refused(page);
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('Delete');
  await expect.poll(async () => (await hook(page)).revision).toBe(2);
  await showModules(page);
  await fileMenu(page, 'New Case');
  await expect(question(page)).toHaveAccessibleName('Save the changes to modules-numbered-per-module.sacm.xmi?');
  await page.keyboard.press('Escape');
  await expect(question(page)).toHaveCount(0);
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(async () => (await hook(page)).revision).toBe(3);
  await expect(page.getByTestId('modified')).toHaveCount(0);
  await fileMenu(page, 'New Case');
  await expect(question(page)).toHaveAccessibleName('Open without the text that was not applied?');
  await question(page).getByRole('button', { name: 'Go back' }).click();
  await backInField(page);
});

test('a refused text is kept where its element’s own text has changed since', async ({ page }) => {
  await refused(page, '', false);
  await id(page).fill('Sn9');
  await id(page).press('Enter');
  await expect.poll(async () => (await hook(page)).revision).toBe(2);
  await id(page).fill('G3');
  await id(page).press('Enter');
  await expect(id(page)).toHaveAttribute('aria-invalid', 'true');
  await row(page, /\[Vehicle\]G1/).click();
  await expect(id(page)).toHaveValue('G1');
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(async () => (await hook(page)).revision).toBe(3);
  await fileMenu(page, 'New Case');
  await question(page).getByRole('button', { name: 'Go back' }).click();
  await backInField(page);
  await id(page).press('Escape');
  await expect(id(page)).toHaveValue('Sn1');
});

test('a name refused in one language outlives the other language’s field, and is gone back to in its own', async ({ page }) => {
  await refuseTexts(page, 'setText', 0);
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto('/?sample=languages.sacm.xmi');
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await row(page, /G1/).click();
  await expect(id(page)).toHaveValue('G1');
  const name = page.getByTestId('element-name');
  await showLanguage(page, 'EN');
  await expect(name).not.toHaveValue('');
  await name.fill('Refused name');
  await name.press('Enter');
  await expect(name).toHaveAttribute('aria-invalid', 'true');
  await showLanguage(page, 'DE');
  // The name's field in German, opened in place of the English one, and left as it was.
  await page.getByTestId('element-name-replace').click();
  await expect(name).toHaveValue('');
  await page.getByTestId('element-statement-second').click();
  await expect(name).toHaveCount(0);
  await drop(page);
  await question(page).getByRole('button', { name: 'Go back' }).click();
  await expect(name).toBeFocused();
  await expect(name).toHaveValue('Refused name');
  await expect(name).toHaveAccessibleDescription(/Error: /);
  await expect(page.getByTestId('language-switch').getByRole('radio', { name: /^EN\b/ })).toBeChecked();
});

for (const [what, method, tree, field] of [
  ['a glossary’s name', 'setGlossaryName', 0, 'glossary-package-name'],
  ['a category’s name', 'setCategoryName', 1, 'glossary-category-name'],
] as const) {
  test(`${what} refused is gone back to in the Glossary`, async ({ page }) => {
    await refuseTexts(page, method, 0);
    await page.setViewportSize({ width: 1280, height: 900 });
    await page.goto('/?sample=terms.sacm.xmi');
    await expect.poll(async () => (await hook(page))?.revision).toBe(1);
    await page.getByRole('button', { name: 'Glossary', exact: true }).click();
    const rows = page.getByTestId('glossary-list').getByRole('treeitem');
    await rows.nth(tree).click();
    const name = page.getByTestId(field);
    await name.fill('Refused name');
    await name.press('Enter');
    await expect(name).toHaveAttribute('aria-invalid', 'true');
    await rows.last().click();
    await expect(name).toHaveCount(0);
    await drop(page);
    await question(page).getByRole('button', { name: 'Go back' }).click();
    await expect(name).toBeFocused();
    await expect(name).toHaveValue('Refused name');
    await expect(name).toHaveAccessibleDescription(/Error: /);
  });
}

test('a term’s text the case does not take is kept, with why, and asked about', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto('/?sample=terms.sacm.xmi');
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await page.getByRole('button', { name: 'Glossary', exact: true }).click();
  const list = page.getByTestId('glossary-list');
  await list.getByRole('treeitem', { name: /^hazard/i }).first().click();
  const text = page.getByTestId('glossary-text');
  await text.fill('');
  await text.press('Enter');
  await expect(text).toHaveAttribute('aria-invalid', 'true');
  await expect(text).toHaveValue('');
  await expect(text).toHaveAccessibleDescription(/Error: /);
  await drop(page);
  await question(page).getByRole('button', { name: 'Go back' }).click();
  await expect(text).toBeFocused();
});

test('a text the core did not answer for is asked about too', async ({ page }) => {
  await page.addInitScript(() => {
    const listen = Worker.prototype.postMessage;
    Worker.prototype.postMessage = function (this: Worker, ...args: unknown[]) {
      const message = args[0] as { method?: string; args?: unknown[] } | null;
      // An argument the core cannot read: the call throws.
      if (message?.method === 'setText') return Reflect.apply(listen, this, [{ ...message, args: [{}, {}, {}, {}] }, ...args.slice(1)]);
      return Reflect.apply(listen, this, args);
    } as typeof listen;
  });
  await refused(page, '', false);
  await page.keyboard.press('Escape');
  const statement = page.getByTestId('element-statement');
  await statement.fill('Not answered.');
  await statement.press('Tab');
  await drop(page);
  await expect(question(page)).toHaveAccessibleName('Open without the text that was not applied?');
  await question(page).getByRole('button', { name: 'Go back' }).click();
  await expect(statement).toBeFocused();
  await expect(statement).toHaveValue('Not answered.');
});

test('one still being typed as the file is left is asked about, and the browser asks before the page goes', async ({ page }) => {
  await refused(page, '', false);
  await drop(page);
  await expect(question(page)).toHaveAccessibleName('Open without the text that was not applied?');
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
