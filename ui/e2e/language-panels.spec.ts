// The language switch in the Glossary and in Pattern Properties (#1570): the
// one choice Element Properties' switch makes (#1454), so that a text is
// shown and edited in the same language wherever it is.

import { readFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const revision = async (page: Page) => (await hook(page))?.revision;
const status = (page: Page) => page.getByTestId('status');
const list = (page: Page) => page.getByTestId('glossary-list');
const item = (page: Page, name: string) => list(page).getByRole('treeitem', { name: new RegExp(`^${name}`) });
const radio = (page: Page, panel: string, code: string) => page.getByTestId(panel).getByRole('radio', { name: new RegExp(`^${code}\\b`) });
const GLOSSARY = 'glossary-language-switch';
const PATTERN = 'pattern-language-switch';

async function opened(page: Page, sample: string, query = '') {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto(`/?sample=${sample}${query}`);
  await expect.poll(() => revision(page)).toBe(1);
}

async function glossary(page: Page, query = '', tab = 'Glossary') {
  await opened(page, 'terms.sacm.xmi', query);
  await page.getByRole('button', { name: tab, exact: true }).click();
  await expect(page.getByTestId('glossary-panel')).toBeVisible();
}

test('a term’s definition is one field, in the language the switch is on, and what is typed is applied in its own', async ({ page }) => {
  await glossary(page);
  // Nothing selected, nothing to switch.
  await expect(page.getByTestId(GLOSSARY)).toHaveCount(0);
  await item(page, 'ODD').click();
  await expect(radio(page, GLOSSARY, 'EN')).toBeChecked();
  const english = page.getByTestId('glossary-definition');
  const japanese = page.getByTestId('glossary-definition-second');
  await expect(japanese).toHaveCount(0);
  await english.fill('Where the system is meant to work.');
  await radio(page, GLOSSARY, 'JA').check();
  await expect(japanese).toHaveValue('システムが動作するよう設計された条件。');
  await expect(english).toHaveCount(0);
  await expect.poll(() => revision(page)).toBe(2);
  await radio(page, GLOSSARY, 'EN').check();
  await expect(english).toHaveValue('Where the system is meant to work.');
  // Scrolled, it stays at the very top of the detail, with nothing seen over it.
  const detail = page.getByTestId('glossary-detail');
  await detail.evaluate((at) => at.scrollTo(0, 60));
  expect(await detail.evaluate((at) => at.scrollTop)).toBeGreaterThan(20);
  const over = await detail.evaluate((at, id) => at.querySelector(`[data-testid="${id}"]`)!.getBoundingClientRect().top - at.getBoundingClientRect().top, GLOSSARY);
  expect(Math.abs(over)).toBeLessThan(1);
  // It is a view: moving it is no edit.
  expect(await revision(page)).toBe(2);
});

test('in the narrow Properties panel the switch stays beside its label, on the edge of the fields below it', async ({ page }) => {
  await opened(page, 'pattern-file.sacm.xmi');
  await page.getByRole('tab', { name: 'Pattern', exact: true }).click();
  const group = (await page.getByTestId(PATTERN).locator('.datum-segmented').boundingBox())!;
  const label = (await page.getByTestId(PATTERN).getByText('Language', { exact: true }).boundingBox())!;
  const version = (await page.getByRole('textbox', { name: 'Version' }).boundingBox())!;
  expect(label.y).toBeGreaterThan(group.y);
  expect(label.y + label.height).toBeLessThan(group.y + group.height);
  // The input is inside its field's 1px border.
  expect(Math.abs(group.x - version.x)).toBeLessThanOrEqual(1);
});

test('the Glossary and Element Properties show the same language', async ({ page }) => {
  await glossary(page);
  await item(page, 'ODD').click();
  const goal = (await hook(page)).diagram!.diagram.nodes.find((node) => node.id === 'G1')!.shape.rect;
  const view = (await hook(page)).viewport!;
  const box = (await page.locator('canvas.af-canvas').boundingBox())!;
  await page.mouse.click(box.x + (goal.x + goal.width / 2) * view.scale + view.offsetX, box.y + (goal.y + goal.height / 2) * view.scale + view.offsetY);
  await expect(page.getByTestId('language-switch')).toBeVisible();
  await radio(page, GLOSSARY, 'JA').check();
  await expect(radio(page, 'language-switch', 'JA')).toBeChecked();
  await radio(page, 'language-switch', 'EN').check();
  await expect(radio(page, GLOSSARY, 'EN')).toBeChecked();
  await expect(page.getByTestId('glossary-definition')).toBeVisible();
});

test('a name in the other language is read only until it is replaced, and F2 goes to it in its own', async ({ page }) => {
  await glossary(page);
  await item(page, 'CoreTerms').click();
  await radio(page, GLOSSARY, 'JA').check();
  await expect(page.getByTestId('glossary-package-name-held')).toContainText('CoreTerms');
  await expect(page.getByTestId('glossary-package-name')).toHaveCount(0);
  // Renamed from its row, the switch follows the name.
  await item(page, 'CoreTerms').focus();
  await page.keyboard.press('F2');
  await expect(page.getByTestId('glossary-package-name')).toBeFocused();
  await expect(radio(page, GLOSSARY, 'EN')).toBeChecked();
  // Replaced with a Japanese one: one edit, said with Undo.
  await radio(page, GLOSSARY, 'JA').check();
  await page.getByTestId('glossary-package-name-replace').click();
  await page.getByTestId('glossary-package-name').fill('基礎用語');
  await page.keyboard.press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(item(page, '基礎用語')).toBeVisible();
  await expect(page.getByTestId('glossary-package-name')).toHaveValue('基礎用語');
});

test('a category is added in the language the switch is on, in words of it, ready to type over', async ({ page }) => {
  await glossary(page);
  await page.getByRole('radio', { name: 'Categories' }).click();
  await item(page, 'CoreTerms').click();
  await radio(page, GLOSSARY, 'JA').check();
  await page.getByTestId('glossary-add').click();
  const name = page.getByTestId('glossary-category-name');
  await expect(name).toBeFocused();
  await expect(name).toHaveValue('カテゴリ');
  await expect(status(page)).toHaveText('Category カテゴリ added.');
  await expect(status(page).locator('[lang="ja"]')).toHaveText('カテゴリ');
  await page.keyboard.type('手法');
  await page.keyboard.press('Enter');
  await expect(item(page, '手法')).toBeVisible();
  await expect(name).toHaveValue('手法');
});

test('Pattern Properties shows every topic and parameter in one language, and keeps the switch in view', async ({ page }) => {
  await opened(page, 'pattern-file.sacm.xmi');
  await page.getByRole('tab', { name: 'Pattern', exact: true }).click();
  await expect(page.getByTestId('pattern-topic-intent')).toHaveValue('Argue that each command of a shell is safe by one branch per command.');
  await expect(page.getByTestId('pattern-topic-intent-second')).toHaveCount(0);
  await radio(page, PATTERN, 'JA').check();
  await expect(page.getByTestId('pattern-topic-intent-second')).toHaveValue('シェルの各コマンドが安全であることを、コマンドごとに 1 つの枝で論証する。');
  await expect(page.getByTestId('pattern-topic-intent')).toHaveCount(0);
  await expect(page.getByTestId('pattern-parameter-0-second')).toHaveValue('デスクトップシェルがインターフェースに提供するコマンド。');
  const last = page.getByTestId('pattern-topic-relatedPatterns-second');
  await last.focus();
  await expect(page.getByTestId(PATTERN)).toBeInViewport();
  // Going back up by the keyboard, what is focused is never under the switch (WCAG 2.4.11).
  for (let step = 0; step < 24; step += 1) {
    await page.keyboard.press('Shift+Tab');
    const clear = await page.evaluate((id) => {
      const bar = document.querySelector(`[data-testid="${id}"]`)!;
      const at = document.activeElement!;
      if (!bar.parentElement!.contains(at) || bar.contains(at)) return true;
      return at.getBoundingClientRect().top >= bar.getBoundingClientRect().bottom - 1;
    }, PATTERN);
    expect(clear, `step ${step}`).toBe(true);
  }
});

test('a pattern’s name and the replacement typed over it are nearer to each other than to the Identifier (#1612)', async ({ page }) => {
  await opened(page, 'pattern-file.sacm.xmi');
  await page.getByRole('tab', { name: 'Pattern', exact: true }).click();
  await radio(page, PATTERN, 'JA').check();
  await page.getByTestId('pattern-topic-name-replace').click();
  await expect(page.getByTestId('pattern-topic-name')).toBeFocused();
  const row = async (id: string) => (await page.locator('.af-text-property').filter({ has: page.getByTestId(id) }).boundingBox())!;
  const [typed, held, identifier] = [await row('pattern-topic-name'), await row('pattern-topic-name-held'), await row('pattern-topic-identifier')];
  expect(held.y - (typed.y + typed.height)).toBeCloseTo(8, 0);
  expect(identifier.y - (held.y + held.height)).toBeCloseTo(16, 0);
});

test('a parameter declared while the switch is on Japanese takes the focus to its Japanese definition', async ({ page }) => {
  await opened(page, 'pattern-file.sacm.xmi');
  const at = (await hook(page)).diagram!.diagram.nodes.find((node) => node.id === 'G2')!.shape.rect;
  const view = (await hook(page)).viewport!;
  const box = (await page.locator('canvas.af-canvas').boundingBox())!;
  await page.mouse.click(box.x + (at.x + at.width / 2) * view.scale + view.offsetX, box.y + (at.y + at.height / 2) * view.scale + view.offsetY);
  await page.getByTestId('element-statement').fill('{item} is checked.');
  await page.getByTestId('element-statement').press('ControlOrMeta+Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await page.getByRole('tab', { name: 'Pattern', exact: true }).click();
  await radio(page, PATTERN, 'JA').check();
  const row = page.getByTestId(/^pattern-parameter-row-/).filter({ hasText: '{item}' });
  await row.getByRole('button').click();
  await expect(page.locator('textarea[data-testid^="pattern-parameter-"][data-testid$="-second"]:focus')).toBeVisible();
});

/** The terms sample as `change` leaves it, opened, with its Glossary shown. */
async function changed(page: Page, change: (text: string) => string) {
  const before = readFileSync('../testdata/sacm/terms.sacm.xmi', 'utf8');
  const text = change(before);
  expect(text).not.toBe(before);
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto('/');
  await page.getByTestId('open-file').setInputFiles({ name: 'changed.sacm.xmi', mimeType: 'application/xml', buffer: Buffer.from(text) });
  await expect.poll(() => revision(page)).toBe(1);
  await page.getByRole('button', { name: 'Glossary', exact: true }).click();
}

test('F2 on a glossary named in a third language goes to the command that replaces its name', async ({ page }) => {
  await changed(page, (text) => text.replace(/<name[^>]*content="CoreTerms"/, '<name lang="fr" content="CoreTerms"'));
  await item(page, 'CoreTerms').click();
  await page.keyboard.press('F2');
  await expect(page.getByTestId('glossary-package-name-replace')).toBeFocused();
});

test('with German as the second language, a category is added in English, and the switch moves to it', async ({ page }) => {
  await changed(page, (text) => text.replaceAll('lang="ja"', 'lang="de"'));
  await page.getByRole('radio', { name: 'Categories' }).click();
  await item(page, 'CoreTerms').click();
  await radio(page, GLOSSARY, 'DE').check();
  await page.getByTestId('glossary-add').click();
  await expect(page.getByTestId('glossary-category-name')).toBeFocused();
  await expect(page.getByTestId('glossary-category-name')).toHaveValue('Category');
  await expect(radio(page, GLOSSARY, 'EN')).toBeChecked();
});

test('a category’s name is marked with its own language, in the list and in the term’s detail', async ({ page }) => {
  await changed(page, (text) => text.replace('<name content="Scope" />', '<name lang="ja" content="範囲" />'));
  await expect(item(page, 'ODD').locator('[lang="ja"]')).toHaveText('範囲');
  await item(page, 'ODD').click();
  await expect(page.getByTestId('glossary-term-categories').locator('[lang="ja"]')).toHaveText('範囲');
});

test('one pane at a time, Escape on the switch goes back to the list, on the row it came from', async ({ page }) => {
  await page.setViewportSize({ width: 480, height: 900 });
  await page.goto('/?sample=terms.sacm.xmi');
  await expect.poll(() => revision(page)).toBe(1);
  await page.getByRole('button', { name: 'Glossary', exact: true }).click();
  await item(page, 'ODD').click();
  await page.keyboard.press('Enter');
  await expect(page.getByTestId('glossary-text')).toBeFocused();
  await expect(list(page)).toBeHidden();
  await radio(page, GLOSSARY, 'EN').focus();
  await page.keyboard.press('Escape');
  await expect(item(page, 'ODD')).toBeFocused();
  await page.keyboard.press('Enter');
  await page.getByRole('button', { name: 'Back to the list' }).click();
  await expect(item(page, 'ODD')).toBeFocused();
});

test('in a dock dragged as low as it goes, the switch scrolls away and the field typed in is seen', async ({ page }) => {
  await glossary(page);
  await item(page, 'ODD').click();
  const bar = page.getByTestId(GLOSSARY);
  await expect(bar).toHaveCSS('position', 'sticky');
  const top = (await page.getByTestId('glossary-panel').boundingBox())!.y;
  const handle = page.getByRole('separator').filter({ visible: true });
  // The dock's own separator: the one that lies across, nearest over the panel.
  const boxes = await Promise.all((await handle.all()).map(async (each) => ({ each, box: (await each.boundingBox())! })));
  const dock = boxes.filter(({ box }) => box.width > box.height && box.y < top).sort((a, b) => b.box.y - a.box.y)[0]!.each;
  await dock.focus();
  for (let step = 0; step < 60; step += 1) await page.keyboard.press('ArrowDown');
  await expect(bar).toHaveCSS('position', 'static');
  const definition = page.getByTestId('glossary-text');
  await definition.focus();
  // WebKit scrolls to the text typed, not to the field's edge: 4px of its 22 stay below.
  await expect(definition).toBeInViewport({ ratio: 0.8 });
});
