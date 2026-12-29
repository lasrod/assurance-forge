// The focus round a dialog, and in the panels it is opened from (#1241 to
// #1244, WCAG 2.4.3): where it goes as the dialog closes, whatever opened it
// and however it closes (src/design/returnFocus.ts); Enter with something
// missing, which says so in the interface's words; a dialog kept while the
// window's width moves its panel; and Repair, which keeps the focus at work.
// One test for each behaviour, on a dialog that shows it: they share the code.

import { expect, test, type Locator, type Page } from '@playwright/test';
import { subItem } from './patterns';
import { middleOf } from './canvasPoint';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const revision = async (page: Page) => (await hook(page))?.revision;
const dialog = (page: Page) => page.getByRole('dialog');
/** The Case Explorer's row of a package, by its id. */
const row = (page: Page, id: string) => page.locator(`.af-explorer [role="treeitem"][data-value="${id}"]`);

declare global {
  interface Window {
    /** The calls of the method held, until let go: as they were asked, or of a revision long past, which the core refuses. */
    __heldCalls?: { release: (refused: boolean) => void; count: () => number };
  }
}

/** Opens `sample`, where each call of `method` waits until it is let go. */
async function opened(page: Page, sample: string, { method = '', language = 'en' } = {}) {
  await page.addInitScript((method) => {
    const send = Worker.prototype.postMessage;
    let waiting: Array<(refused: boolean) => void> = [];
    let count = 0;
    window.__heldCalls = {
      release: (refused) => {
        const now = waiting;
        waiting = [];
        for (const each of now) each(refused);
      },
      count: () => count,
    };
    Worker.prototype.postMessage = function (this: Worker, ...args: unknown[]) {
      const message = args[0] as { method?: string; args?: unknown[] } | null;
      if (message?.method !== method) return Reflect.apply(send, this, args);
      count += 1;
      // The revision is the last argument of each call held here.
      waiting.push((refused) => Reflect.apply(send, this, refused ? [{ ...message, args: [...message.args!.slice(0, -1), 0] }, ...args.slice(1)] : args));
    } as typeof send;
  }, method);
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}&lang=${language}&theme=light`);
  await expect.poll(() => revision(page)).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

const held = (page: Page) => page.evaluate(() => window.__heldCalls!.count());
const release = (page: Page, refused = false) => page.evaluate((refused) => window.__heldCalls!.release(refused), refused);

/** Chooses `item` of the menu open, with the arrows and Enter, once the menu has the focus: an arrow before that is the row's. */
async function chooseByKey(page: Page, item: Locator) {
  await expect(item).toBeVisible();
  await expect.poll(() => page.evaluate(() => document.activeElement?.closest('[role="menu"]') !== null)).toBe(true);
  for (let presses = 0; presses < 30; presses += 1) {
    if (await item.evaluate((element) => element === document.activeElement)) break;
    await page.keyboard.press('ArrowDown');
  }
  await page.keyboard.press('Enter');
}

/** Types as a Japanese input method does: `text` being composed, which an Enter takes. */
async function composing(page: Page, text: string) {
  const session = await page.context().newCDPSession(page);
  await session.send('Input.imeSetComposition', { text, selectionStart: text.length, selectionEnd: text.length });
  // The Enter the input method keeps to itself, as the page hears it: key code 229, and no character.
  await session.send('Input.dispatchKeyEvent', { type: 'rawKeyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 229 });
  return async () => {
    await session.send('Input.insertText', { text });
    await session.send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13 });
  };
}

test('opened from a row’s menu, a dialog gives the focus back to the row: by keyboard and mouse, on Escape, Cancel and success', async ({ page }) => {
  await opened(page, 'modular.sacm.xmi');
  const vehicle = row(page, 'pkg_vehicle');
  const item = page.getByRole('menuitem', { name: 'Rename Module…' });
  await vehicle.click();
  await page.keyboard.press('Shift+F10');
  await chooseByKey(page, item);
  await expect(dialog(page).getByTestId('module-name')).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(dialog(page)).toBeHidden();
  await expect(vehicle).toBeFocused();

  await vehicle.click({ button: 'right' });
  await item.click();
  await dialog(page).getByRole('button', { name: 'Cancel' }).click();
  await expect(dialog(page)).toBeHidden();
  await expect(vehicle).toBeFocused();

  // Renamed, the row is the same one.
  await page.keyboard.press('Shift+F10');
  await chooseByKey(page, item);
  await dialog(page).getByTestId('module-name').fill('Car');
  await page.keyboard.press('Enter');
  await expect(dialog(page)).toBeHidden();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(vehicle).toContainText('Car');
  await expect(vehicle).toBeFocused();
});

test('opened from the diagram’s menu, a dialog gives the focus back to the diagram', async ({ page }) => {
  await opened(page, 'modular.sacm.xmi');
  await row(page, 'pkg_vehicle').click();
  await expect.poll(async () => (await hook(page)).diagram?.package).toBe('pkg_vehicle');
  const goal = (await hook(page)).diagram!.diagram.nodes.find((node) => node.text.some((line) => line.text === 'G1'))!;
  const point = await middleOf(page, goal.bounds, 'G1');
  for (const done of [false, true]) {
    await page.mouse.click(point.x, point.y, { button: 'right' });
    await (await subItem(page.getByRole('menu'), 'Add', 'Module Reference…')).click();
    await expect(dialog(page)).toBeVisible();
    if (done) await dialog(page).getByTestId('reference-confirm').click();
    else await page.keyboard.press('Escape');
    await expect(dialog(page)).toBeHidden();
    await expect(page.locator('.af-canvas-host')).toBeFocused();
  }
  await expect.poll(() => revision(page)).toBe(2);
});

test('a button pressed with the mouse gets the focus back, where Safari gives it none', async ({ page }) => {
  await opened(page, 'prechecks.sacm.xmi');
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /\bG3( ?[,、]|$)/ }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
  await page.getByTestId('element-review-file').click();
  await dialog(page).getByRole('button', { name: 'Cancel' }).click();
  await expect(dialog(page)).toBeHidden();
  await expect(page.getByTestId('element-review-file')).toBeFocused();
});

test('what opened it gone once it is done, the focus stays in its panel', async ({ page }) => {
  await opened(page, 'prechecks.sacm.xmi');
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /\bG3( ?[,、]|$)/ }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
  await page.getByTestId('element-review-propose').click();
  await expect(page.getByTestId('proposal-banner')).toBeVisible();
  await page.getByTestId('element-statement').fill('Unintended braking is detected within 50 ms.');
  await page.locator('.af-canvas-host').focus();
  await expect(page.getByTestId('proposal-commands')).toHaveText('Changes: 1');
  const name = /^Review( ?[(]\d+[)])?$/;
  await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
  const accept = page.getByTestId('review-proposal-accept');
  await accept.focus();
  await page.keyboard.press('Enter');
  await dialog(page).getByTestId('proposal-accept-confirm').click();
  await expect(dialog(page)).toBeHidden();
  // Accepted, it has no Accept once the review is read again.
  await expect(accept).toHaveCount(0);
  await expect(page.getByTestId('review-panel').locator(':focus')).toHaveCount(1);
});

test('Enter with something missing moves the focus to the action, which says what in the interface’s language, and submits nothing', async ({ page }) => {
  await opened(page, 'terms.sacm.xmi', { language: 'ja' });
  await page.getByRole('button', { name: '用語集', exact: true }).click();
  await page.getByTestId('glossary-add').click();
  const text = dialog(page).getByTestId('add-term-text');
  const add = dialog(page).getByTestId('add-term-confirm');
  await expect(text).toBeFocused();
  // Required and empty: not the browser's own bubble, in its own language, which keeps the focus in the field.
  await text.press('Enter');
  await expect(add).toBeFocused();
  await expect(add).toHaveAccessibleDescription('用語を入力');
  await expect(page.locator('.datum-tooltip')).toHaveText('用語を入力');
  // The text given, the package still to choose.
  await text.fill('fault');
  await text.press('Enter');
  await expect(add).toBeFocused();
  await expect(add).toHaveAccessibleDescription('用語集を選択');
  await expect(dialog(page)).toBeVisible();
  expect(await revision(page)).toBe(1);
});

test('the Enter that takes a word from a Japanese input method moves and submits nothing', async ({ page, browserName }) => {
  // Only Chromium lets a test compose as an input method does; the form hears the browser's submit, no key, in each.
  test.skip(browserName !== 'chromium', 'composing is Chromium’s to script');
  await opened(page, 'modular.sacm.xmi', { language: 'ja' });
  await row(page, 'pkg_vehicle').click({ button: 'right' });
  await page.getByRole('menuitem', { name: '新しいモジュール…', exact: true }).click();
  const name = dialog(page).getByTestId('module-name');
  await name.fill('');
  const take = await composing(page, 'ぶれーき');
  await expect(name).toBeFocused();
  await expect(dialog(page)).toBeVisible();
  await take();
  await expect(name).toHaveValue('ぶれーき');
  await expect(name).toBeFocused();
  await expect(dialog(page)).toBeVisible();
  expect(await revision(page)).toBe(1);
  // The next Enter is the person's.
  await name.press('Enter');
  await expect(dialog(page)).toBeHidden();
  await expect.poll(() => revision(page)).toBe(2);
});

test('Add term and what is typed in it stay while the window narrows to 640 px and widens again, and the term added is shown', async ({ page }) => {
  await opened(page, 'terms.sacm.xmi');
  await page.getByRole('button', { name: 'Glossary', exact: true }).click();
  await page.getByTestId('glossary-list').getByRole('treeitem', { name: /^Standards/ }).click();
  await page.getByTestId('glossary-add').click();
  const text = dialog(page).getByTestId('add-term-text');
  await text.fill('fault');
  await dialog(page).getByTestId('add-term-definition').fill('An abnormal condition.');
  const tier = (named: string) => expect(page.locator('.datum-workspace')).toHaveAttribute('data-tier', named);
  for (const [width, named] of [[640, 'narrow'], [1280, 'wide'], [640, 'narrow']] as const) {
    await page.setViewportSize({ width, height: 900 });
    await tier(named);
    await expect(text).toHaveValue('fault');
    await expect(dialog(page).getByTestId('add-term-definition')).toHaveValue('An abnormal condition.');
    await expect(dialog(page).getByTestId('add-term-definition')).toBeFocused();
  }
  // Added where its panel is another one's place now: the panel shows it, focused, with its definition.
  await dialog(page).getByTestId('add-term-confirm').click();
  await expect(dialog(page)).toBeHidden();
  await expect(page.getByTestId('glossary-definition')).toHaveValue('An abnormal condition.');
  await expect(page.getByTestId('glossary-text')).toHaveValue('fault');
});

test('its panel moved by the window’s width while a dialog is open, the focus goes to the same button there, or to the panel’s tab, never to another panel', async ({ page }) => {
  await opened(page, 'prechecks.sacm.xmi');
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /\bG3( ?[,、]|$)/ }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
  const file = page.getByTestId('element-review-file');
  const tier = (named: string) => expect(page.locator('.datum-workspace')).toHaveAttribute('data-tier', named);
  const tab = (name: string) => page.locator('.datum-workspace').getByRole('tab', { name, exact: true });
  /** A panel's tab, or its button where its dock is closed. */
  const shows = (name: string) => tab(name).or(page.locator('.datum-workspace .datum-rail').getByRole('button', { name, exact: true }));
  await page.setViewportSize({ width: 640, height: 900 });
  await tier('narrow');
  await shows('Element').click();
  await file.click();
  await expect(dialog(page)).toBeVisible();
  await page.setViewportSize({ width: 1280, height: 900 });
  await tier('wide');
  await page.keyboard.press('Escape');
  await expect(dialog(page)).toBeHidden();
  // The button, drawn in a dock of its own now; DATUM draws Problems in the place it had.
  await expect(file).toBeFocused();
  // Another panel chosen meanwhile at 640 px: this one is not shown there, and its tab is.
  await page.setViewportSize({ width: 640, height: 900 });
  await tier('narrow');
  await shows('Glossary').click();
  await page.setViewportSize({ width: 1280, height: 900 });
  await tier('wide');
  await file.click();
  await expect(dialog(page)).toBeVisible();
  await page.setViewportSize({ width: 640, height: 900 });
  await tier('narrow');
  await page.keyboard.press('Escape');
  await expect(dialog(page)).toBeHidden();
  await expect(file).toBeHidden();
  await expect(shows('Element')).toBeFocused();
  await page.setViewportSize({ width: 1280, height: 900 });
  await tier('wide');

  await page.setViewportSize({ width: 640, height: 900 });
  await tier('narrow');
  await shows('Glossary').click();
  await page.getByTestId('glossary-add').click();
  await expect(dialog(page)).toBeVisible();
  await page.setViewportSize({ width: 1280, height: 900 });
  await tier('wide');
  await page.keyboard.press('Escape');
  await expect(dialog(page)).toBeHidden();
  // Shown at both widths: the button itself.
  await expect(page.getByTestId('glossary-add')).toBeFocused();
});

test('a term added after its dialog was cancelled shows nothing and takes no focus', async ({ page }) => {
  await opened(page, 'terms.sacm.xmi', { method: 'addTerm' });
  await page.getByRole('button', { name: 'Glossary', exact: true }).click();
  await page.getByTestId('glossary-list').getByRole('treeitem', { name: /^Standards/ }).click();
  await page.getByTestId('glossary-add').click();
  await dialog(page).getByTestId('add-term-text').fill('fault');
  await page.keyboard.press('Enter');
  await expect.poll(() => held(page)).toBe(1);
  await page.keyboard.press('Escape');
  await expect(dialog(page)).toBeHidden();
  await expect(page.getByTestId('glossary-add')).toBeFocused();
  // The person has gone to another tab when the answer comes.
  await page.getByTestId('problem-counts').click();
  await expect(page.getByTestId('glossary-add')).toBeHidden();
  await page.locator('.af-canvas-host').focus();
  await release(page);
  await expect.poll(() => revision(page)).toBe(2);
  await expect(page.getByTestId('status')).toHaveText('Term fault added.');
  await expect(page.locator('.af-canvas-host')).toBeFocused();
  await expect(page.getByTestId('glossary-add')).toBeHidden();
});

test('Repair keeps the focus while it works and once it is refused', async ({ page }) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi', { method: 'repairJoin' });
  await page.getByTestId('problem-counts').click();
  const problems = page.getByRole('listbox', { name: 'Problems' }).getByRole('option');
  const repair = page.getByTestId('problem-repair').getByRole('button');
  // The worker can answer after the next row is chosen. Select the
  // diagnostic directly and wait for its own repair before testing focus.
  await problems.filter({ hasText: 'AF-GSN-004' }).click();
  await expect(repair).toHaveText('Join cl_assumption_1 as context');
  await repair.focus();
  await page.keyboard.press('Enter');
  await expect.poll(() => held(page)).toBe(1);
  await expect(repair).toHaveAttribute('aria-busy', 'true');
  await expect(repair).toBeFocused();
  // At work, it asks once.
  await page.keyboard.press('Enter');
  expect(await held(page)).toBe(1);
  await expect(repair).toHaveAccessibleDescription('');
  await release(page, true);
  await expect(repair).not.toHaveAttribute('aria-busy', 'true');
  await expect(page.getByTestId('status')).toContainText('changed');
  await expect(repair).toBeFocused();
  expect(await revision(page)).toBe(1);
});

test('a Repair menu keeps the focus while its repair works, and gives it to the list once it is made', async ({ page }) => {
  await opened(page, 'gallery-roots-and-cycle.sacm.xmi', { method: 'removeLine' });
  await page.getByTestId('problem-counts').click();
  await page.getByRole('listbox', { name: 'Problems' }).getByRole('option').filter({ hasText: 'AF-GSN-001' }).first().click();
  const repair = page.getByTestId('problem-repair').getByRole('button', { name: 'Repair' });
  await repair.focus();
  await page.keyboard.press('Enter');
  await chooseByKey(page, page.getByRole('menuitem', { name: 'Remove the line from Cb to Cc' }));
  await expect.poll(() => held(page)).toBe(1);
  await expect(repair).toHaveAttribute('aria-busy', 'true');
  await expect(repair).toBeFocused();
  await release(page);
  await expect.poll(() => revision(page)).toBe(2);
  await expect(page.getByRole('listbox', { name: 'Problems' }).getByRole('option').and(page.locator('[tabindex="0"]'))).toBeFocused();
});
