// F8 swaps between a case's two languages (#1690): the diagram, the Argument
// Navigator and the panels together, as the panels' switch does, from
// wherever the focus is, with what is typed applied first; and nothing with
// one language, under an open dialog or menu, while an input method
// composes, or for a held key's repeats. It is a view: never an edit.

import { expect, test, type Page } from '@playwright/test';
import { middleOf } from './canvasPoint';
import { languageRadio, showLanguage } from './language-switch';
import { consequence } from './patterns';

const SAMPLE = 'export-reading.sacm.xmi';
const ENGLISH = 'Loss of braking is mitigated.';
const JAPANESE = '制動の喪失は緩和されている。';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const navigator = (page: Page) => page.getByRole('tree', { name: 'Argument Navigator' });
const statement = (page: Page) => page.getByTestId('element-statement');
const second = (page: Page) => page.getByTestId('element-statement-second');
const announced = (page: Page) => page.getByTestId('language-announced');
const drawn = async (page: Page, id: string) =>
  (await hook(page)).diagram!.diagram.nodes
    .find((node) => node.id === id)!
    .text.map((line) => line.text)
    .join('')
    .replaceAll(' ', '');
/** The diagram, the Navigator and the switch all show `language` for G2. */
async function shows(page: Page, language: 'EN' | 'JA', text = language === 'EN' ? ENGLISH : JAPANESE) {
  await expect.poll(() => drawn(page, 'G2')).toContain(text.replaceAll(' ', ''));
  await expect(navigator(page)).toContainText(text);
  await expect(languageRadio(page, language)).toBeChecked();
}

async function opened(page: Page, sample = SAMPLE, query = '') {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto(`/?sample=${sample}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

const nodeCentre = async (page: Page, id: string) => middleOf(page, (await hook(page)).diagram!.diagram.nodes.find((node) => node.id === id)!.bounds, id);

async function select(page: Page, id: string) {
  const at = await nodeCentre(page, id);
  await page.mouse.click(at.x, at.y);
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
}

test('F8 on the diagram swaps the diagram, the Navigator and the panels, and back, with the node selected and the zoom kept', async ({ page }) => {
  await opened(page);
  await select(page, 'G2');
  await shows(page, 'EN');
  // Zoomed in, so that the view is not the fit.
  await page.keyboard.press('+');
  const before = await nodeCentre(page, 'G2');
  const scale = (await hook(page)).viewport!.scale;
  const focused = await page.evaluate(() => document.activeElement?.className);

  await page.keyboard.press('F8');
  await shows(page, 'JA');
  await expect(second(page)).toHaveValue(JAPANESE);
  await expect(announced(page)).toHaveText('Texts in Japanese');
  const after = await hook(page);
  expect(after.selected).toBe('G2');
  expect(after.viewport!.scale).toBe(scale);
  expect(await page.evaluate(() => document.activeElement?.className)).toBe(focused);
  // The diagram's item is read as before, its text in its own language (WCAG 3.1.2).
  const item = page.locator('.af-canvas-items').getByRole('treeitem', { name: `${JAPANESE}, Goal G2, undeveloped, 1 warning`, exact: true });
  await expect(item.locator('[lang="ja"]')).toHaveText(JAPANESE);
  // A view: the case is as it was, with nothing to undo.
  expect(after.revision).toBe(1);
  await page.getByRole('menuitem', { name: 'Edit', exact: true }).click();
  await expect(page.getByRole('menuitem', { name: /^Undo/ })).toHaveAttribute('aria-disabled', 'true');
  await page.keyboard.press('Escape');
  await expect(page.getByRole('menu')).toHaveCount(0);

  await page.keyboard.press('F8');
  await shows(page, 'EN');
  await expect(announced(page)).toHaveText('Texts in English');
  expect((await nodeCentre(page, 'G2')).x).toBeCloseTo(before.x, 0);
});

test('the node selected stays where it is on the screen, though the other language lays the rest out otherwise', async ({ page }) => {
  await opened(page);
  await select(page, 'G4');
  const place = async () => {
    const state = await hook(page);
    const { bounds } = state.diagram!.diagram.nodes.find((node) => node.id === 'G4')!;
    const view = state.viewport!;
    return { x: bounds.x * view.scale + view.offsetX, y: bounds.y * view.scale + view.offsetY, laid: bounds.x };
  };
  const before = await place();
  await page.keyboard.press('F8');
  await shows(page, 'JA');
  const after = await place();
  // The layout did move it: the view moved with it.
  expect(Math.abs(after.laid - before.laid)).toBeGreaterThan(5);
  expect(Math.abs(after.x - before.x)).toBeLessThan(1);
  expect(Math.abs(after.y - before.y)).toBeLessThan(1);
});

test('the switch changes the diagram and the Navigator as the key does, and the two agree', async ({ page }) => {
  await opened(page);
  await select(page, 'G2');
  await showLanguage(page, 'JA');
  await shows(page, 'JA');
  // On the switch itself, the key leaves the focus on the language it chose.
  await languageRadio(page, 'JA').focus();
  await page.keyboard.press('F8');
  await shows(page, 'EN');
  await expect(languageRadio(page, 'EN')).toBeFocused();
});

test('the Glossary’s switch and the diagram agree too', async ({ page }) => {
  await opened(page, 'terms.sacm.xmi');
  await page.getByRole('button', { name: 'Glossary', exact: true }).click();
  await page.getByTestId('glossary-list').getByRole('treeitem', { name: /^ODD/ }).click();
  await page.keyboard.press('F8');
  await expect.poll(() => drawn(page, 'G2')).toContain('すべての危険源は特定され、制御されている。');
  await expect(page.getByTestId('glossary-definition-second')).toHaveValue('システムが動作するよう設計された条件。');
});

test('from the Navigator, its row keeps the focus', async ({ page }) => {
  await opened(page);
  await navigator(page).getByRole('treeitem', { name: /G2/ }).click();
  await page.keyboard.press('F8');
  await shows(page, 'JA');
  await expect(navigator(page).getByRole('treeitem', { name: /G2/ })).toBeFocused();
});

test('while typing, what is typed is applied and the same text goes on in the other language', async ({ page }) => {
  await opened(page);
  await select(page, 'G2');
  await statement(page).fill('Every hazard is controlled.');
  await page.keyboard.press('F8');
  await expect(second(page)).toBeFocused();
  await shows(page, 'JA');
  await expect.poll(async () => (await hook(page)).revision).toBe(2);
  // Typed on at its end, and swapped back: each is applied in its own language.
  await page.keyboard.type('以上。');
  await page.keyboard.press('F8');
  await expect(statement(page)).toBeFocused();
  await expect(statement(page)).toHaveValue('Every hazard is controlled.');
  await shows(page, 'EN', 'Every hazard is controlled.');
  await expect.poll(async () => (await hook(page)).revision).toBe(3);
  await page.keyboard.press('F8');
  await shows(page, 'JA', `${JAPANESE}以上。`);
  // The swaps are none of the steps undone.
  await canvas(page).focus();
  await page.keyboard.press('ControlOrMeta+z');
  await shows(page, 'JA');
});

test('a single line is applied too, and a field with no language of its own keeps the focus and its caret', async ({ page }) => {
  await opened(page);
  await select(page, 'G2');
  await page.getByTestId('element-identifier').fill('G22');
  await page.keyboard.press('ArrowLeft');
  await page.keyboard.press('F8');
  await expect(languageRadio(page, 'JA')).toBeChecked();
  await expect.poll(async () => (await hook(page)).revision).toBe(2);
  await expect(page.getByTestId('element-identifier')).toBeFocused();
  await expect(page.getByTestId('element-identifier')).toHaveValue('G22');
  expect(await page.getByTestId('element-identifier').evaluate((field: HTMLInputElement) => field.selectionStart)).toBe(2);
});

test('with one language F8 does nothing, and no key is shown', async ({ page }) => {
  await opened(page, 'languages-en.sacm.xmi');
  await select(page, 'G1');
  await expect(page.locator('.af-language-key')).toHaveCount(0);
  const { layout } = (await hook(page)).diagram!;
  await page.keyboard.press('F8');
  await statement(page).focus();
  await page.keyboard.press('F8');
  await expect(statement(page)).toBeFocused();
  await expect(announced(page)).toBeEmpty();
  expect((await hook(page)).diagram!.layout).toBe(layout);
});

test('under an open dialog or menu F8 does nothing', async ({ page }) => {
  await opened(page);
  await select(page, 'G2');
  await page.getByRole('menuitem', { name: 'Help', exact: true }).click();
  await page.keyboard.press('F8');
  await expect(page.getByRole('menu')).toBeVisible();
  await page.getByRole('menuitem', { name: 'Keyboard Shortcuts…' }).click();
  // It is listed there, as the switch shows it.
  const row = page.getByRole('dialog').locator('[data-does="language"]');
  await expect(row).toContainText('Swap the two languages of the texts');
  await expect(row).toContainText('F8');
  await page.keyboard.press('F8');
  await page.keyboard.press('Escape');
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await shows(page, 'EN');
  await expect(announced(page)).toBeEmpty();
  await expect(page.getByTestId('language-switch').locator('kbd')).toHaveText('F8');
  await expect(page.getByTestId('language-switch').getByRole('radiogroup')).toHaveAccessibleDescription('Shortcut: F8');
});

test('the focus stays with the switch, its (?) and a text’s menu', async ({ page }) => {
  await opened(page);
  await select(page, 'G2');
  const bar = page.getByTestId('language-switch');
  const about = bar.getByRole('button');
  await about.focus();
  await page.keyboard.press('F8');
  await shows(page, 'JA');
  await expect(about).toBeFocused();
  await page.getByRole('button', { name: /^Actions for Description/ }).first().focus();
  await page.keyboard.press('F8');
  await shows(page, 'EN');
  await expect(page.getByRole('button', { name: /^Actions for Description/ }).first()).toBeFocused();
  await languageRadio(page, 'EN').focus();
  await expect(announced(page)).toHaveText('Texts in English');
  await page.keyboard.press('F8');
  await shows(page, 'JA');
  await expect(languageRadio(page, 'JA')).toBeFocused();
  // The radio says its language: it is not said twice.
  await expect(announced(page)).toHaveText('Texts in English');
  // The key is right after the switch, not at the panel's far edge.
  const [group, key] = await Promise.all([bar.getByRole('radiogroup').boundingBox(), bar.locator('kbd').boundingBox()]);
  expect(key!.x - (group!.x + group!.width)).toBeLessThan(24);
});

test('pressed faster than the diagram is drawn, all end in the same language', async ({ page }) => {
  await opened(page);
  await select(page, 'G2');
  for (let press = 0; press < 5; press += 1) await page.keyboard.press('F8');
  await shows(page, 'JA');
  for (let press = 0; press < 4; press += 1) await page.keyboard.press('F8');
  await shows(page, 'JA');
  await expect(second(page)).toHaveValue(JAPANESE);
});

test('a held key swaps once, and none while an input method composes', async ({ page, browserName }) => {
  await opened(page);
  await select(page, 'G2');
  await page.keyboard.down('F8');
  // Playwright says a key already down again as a repeat.
  await page.keyboard.down('F8');
  await page.keyboard.up('F8');
  await shows(page, 'JA');
  await second(page).focus();
  await page.keyboard.press('ControlOrMeta+End');
  if (browserName === 'chromium') {
    const session = await page.context().newCDPSession(page);
    await session.send('Input.imeSetComposition', { text: 'かん', selectionStart: 2, selectionEnd: 2 });
    await session.send('Input.dispatchKeyEvent', { type: 'rawKeyDown', key: 'F8', code: 'F8', windowsVirtualKeyCode: 229 });
    // Half-width katakana is F8 in a Japanese input method: the key is its own.
    await session.send('Input.insertText', { text: '管' });
    await expect(second(page)).toBeFocused();
    await expect(second(page)).toHaveValue(`${JAPANESE}管`);
  } else {
    await second(page).dispatchEvent('keydown', { key: 'F8', isComposing: true, bubbles: true, cancelable: true });
  }
  await expect(languageRadio(page, 'JA')).toBeChecked();
});

test('the diagram keeps its language as the interface changes, and a case opens in it as the switch does', async ({ page }) => {
  await opened(page, SAMPLE, '&lang=ja');
  await expect.poll(() => drawn(page, 'G2')).toContain(JAPANESE);
  await page.keyboard.press('F8');
  await expect.poll(() => drawn(page, 'G2')).toContain(ENGLISH.replaceAll(' ', ''));
  await expect(announced(page)).toHaveText('英語のテキストを表示');
  await page.getByRole('menuitem', { name: '表示', exact: true }).click();
  await page.getByRole('menuitem', { name: '外観' }).click();
  await page.getByRole('menuitem', { name: '言語' }).click();
  await page.getByRole('menuitemradio', { name: 'English' }).click();
  await expect(navigator(page)).toBeVisible();
  await expect.poll(() => drawn(page, 'G2')).toContain(ENGLISH.replaceAll(' ', ''));
  await page.keyboard.press('F8');
  await expect.poll(() => drawn(page, 'G2')).toContain(JAPANESE);
  // Another file starts by its own rule, not where the last was left.
  await page.goto(`/?sample=${SAMPLE}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(() => drawn(page, 'G2')).toContain(ENGLISH.replaceAll(' ', ''));
});

test('a name replaced from the other language is swapped too: said, with the focus on its command', async ({ page }) => {
  await opened(page, 'terms.sacm.xmi');
  await page.getByRole('button', { name: 'Glossary', exact: true }).click();
  await page.getByTestId('glossary-list').getByRole('treeitem', { name: /^CoreTerms/ }).click();
  await page.getByTestId('glossary-package-name').focus();
  await page.keyboard.press('F8');
  await expect(page.getByTestId('glossary-package-name-replace')).toBeFocused();
  await expect(consequence(page)).toHaveCount(0);
  await page.keyboard.press('F8');
  await expect(page.getByTestId('glossary-package-name')).toBeFocused();
  expect((await hook(page)).revision).toBe(1);
});
