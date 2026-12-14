// A dialog's primary action while it cannot act, while it is at work and
// after a refusal (#1217): unavailable, never disabled, it keeps its Tab stop
// and says what is missing; at work, it keeps the focus; refused, the focus
// is on the field the refusal is about, else still on the action. One test
// for each behaviour, on the dialog that shows it; which reason each dialog
// gives is in its unit tests.

import { expect, test, type Page } from '@playwright/test';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const dialog = (page: Page) => page.getByRole('dialog');
const row = (page: Page, name: string | RegExp) => page.getByRole('tree', { name: 'Case Explorer' }).getByRole('treeitem', { name });
const TAKEN = 'Another module of this case has that name, or that identifier.';

declare global {
  interface Window {
    /** The calls of the method held, kept from the core until let go. */
    __held?: { release: () => void; count: () => number };
  }
}

/** Opens `sample`, where each call of `method` waits until `release`. */
async function opened(page: Page, sample: string, method = '') {
  await page.addInitScript((method) => {
    const send = Worker.prototype.postMessage;
    let waiting: Array<() => void> = [];
    let count = 0;
    window.__held = {
      release: () => {
        const now = waiting;
        waiting = [];
        for (const each of now) each();
      },
      count: () => count,
    };
    Worker.prototype.postMessage = function (this: Worker, ...args: unknown[]) {
      const go = () => Reflect.apply(send, this, args);
      if ((args[0] as { method?: string } | null)?.method !== method) return go();
      count += 1;
      waiting.push(go);
    } as typeof send;
  }, method);
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}&lang=en&theme=light`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

const release = (page: Page) => page.evaluate(() => window.__held!.release());
const held = (page: Page) => page.evaluate(() => window.__held!.count());

/** Tabs from the field with the focus, past Cancel, to the primary action. */
async function tabTo(page: Page, testId: string) {
  for (let presses = 0; presses < 12; presses += 1) {
    await page.keyboard.press('Tab');
    if (await page.getByTestId(testId).evaluate((button) => button === document.activeElement)) return;
  }
  throw new Error(`Tab does not reach ${testId}`);
}

test('an action that cannot be used yet is reached by Tab, says what is missing, and nothing is submitted', async ({ page }) => {
  await opened(page, 'modular.sacm.xmi');
  await row(page, 'Vehicle Argument').click({ button: 'right' });
  await page.getByRole('menuitem', { name: 'New Module…', exact: true }).click();
  const name = dialog(page).getByTestId('module-name');
  const add = dialog(page).getByTestId('module-confirm');
  await expect(name).toBeFocused();
  await expect(add).not.toHaveAttribute('aria-disabled', 'true');
  await expect(add).toHaveAccessibleDescription('');
  await name.fill('');
  // Enter in the field submits nothing: the focus goes to the action, which says why (dialog-focus.spec.ts).
  await name.press('Enter');
  await expect(add).toBeFocused();
  await name.focus();
  // The button has its Tab stop, its reason as its description, and shown.
  await tabTo(page, 'module-confirm');
  await expect(add).toHaveAttribute('aria-disabled', 'true');
  await expect(add).toHaveAccessibleDescription('Enter a name');
  await expect(page.locator('.datum-tooltip')).toHaveText('Enter a name');
  // Pressed, it keeps the focus, says it again, and does nothing else.
  await page.keyboard.press('Enter');
  await expect(dialog(page).getByRole('status').filter({ hasText: 'Enter a name' })).toHaveCount(1);
  await expect(add).toBeFocused();
  expect((await hook(page)).revision).toBe(1);
  // Escape is the reason's first; then the dialog is still there to finish.
  await page.keyboard.press('Escape');
  await expect(page.locator('.datum-tooltip')).toHaveCount(0);
  await expect(dialog(page)).toBeVisible();
  await name.fill('Steering');
  await expect(add).not.toHaveAttribute('aria-disabled', 'true');
  await name.press('Enter');
  await expect(dialog(page)).toBeHidden();
  await expect.poll(async () => (await hook(page)).revision).toBe(2);
});

test('at work the action keeps the focus and asks once; a refusal at a field gives the field the focus', async ({ page }) => {
  await opened(page, 'modular.sacm.xmi', 'renameModule');
  await row(page, 'Braking Argument').click({ button: 'right' });
  await page.getByRole('menuitem', { name: 'Rename Module…' }).click();
  const name = dialog(page).getByTestId('module-name');
  const rename = dialog(page).getByTestId('module-confirm');
  await name.fill('Vehicle');
  await tabTo(page, 'module-confirm');
  // Twice, the same refusal said at the field again: pressed from the keyboard, then with the mouse,
  // which in Safari gives the focus to the dialog, not the button.
  for (const asked of [1, 2]) {
    if (asked === 1) await page.keyboard.press('Enter');
    else await rename.click();
    await expect.poll(() => held(page)).toBe(asked);
    if (asked === 1) await expect(rename).toBeFocused();
    await expect(rename).toHaveAttribute('aria-busy', 'true');
    await page.keyboard.press('Enter');
    expect(await held(page)).toBe(asked);
    await release(page);
    await expect(rename).not.toHaveAttribute('aria-busy', 'true');
    await expect(name).toBeFocused();
    await expect(name).toHaveAccessibleDescription(`Error: ${TAKEN}`);
  }
  expect((await hook(page)).revision).toBe(1);
});

test('a refusal under the form leaves the focus on the action', async ({ page }) => {
  await opened(page, 'contract.sacm.xmi', 'addContractModule');
  await row(page, /^ContractModule/).click({ button: 'right' });
  await page.getByRole('menuitem', { name: 'New Contract Module…' }).click();
  await dialog(page).getByTestId('contract-module-participant-pkg_vehicle').check();
  await dialog(page).getByTestId('contract-module-participant-pkg_braking').check();
  // A name a module has already.
  await dialog(page).getByTestId('contract-module-name').fill('Vehicle');
  const create = dialog(page).getByTestId('contract-module-confirm');
  await create.focus();
  await page.keyboard.press('Enter');
  await expect.poll(() => held(page)).toBe(1);
  await expect(create).toBeFocused();
  await expect(create).toHaveAttribute('aria-busy', 'true');
  await release(page);
  await expect(dialog(page).getByRole('alert')).toHaveText(TAKEN);
  await expect(create).not.toHaveAttribute('aria-busy', 'true');
  await expect(create).toBeFocused();
});

test('a term added from a dialog cancelled meanwhile leaves the next one open, with what is typed in it', async ({ page }) => {
  await opened(page, 'terms.sacm.xmi', 'addTerm');
  await page.getByRole('button', { name: 'Glossary', exact: true }).click();
  await page.getByTestId('glossary-list').getByRole('treeitem', { name: /^Standards/ }).click();
  await page.getByTestId('glossary-add').click();
  const text = dialog(page).getByTestId('add-term-text');
  const add = dialog(page).getByTestId('add-term-confirm');
  await text.fill('fault');
  await add.click();
  await expect.poll(() => held(page)).toBe(1);
  await dialog(page).getByRole('button', { name: 'Cancel' }).click();
  await expect(dialog(page)).toBeHidden();
  await page.getByTestId('glossary-add').click();
  await expect(add).not.toHaveAttribute('aria-busy', 'true');
  await text.fill('failure');
  await release(page);
  await expect.poll(async () => (await hook(page)).revision).toBe(2);
  await expect(page.getByTestId('status')).toHaveText('Term fault added.');
  await expect(text).toHaveValue('failure');
  await expect(text).toBeFocused();
});
