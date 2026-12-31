// The Patterns tab (pattern templates plan, T6; TP9): the pattern library by
// where each pattern comes from, the pattern shipped with the application
// first; each with its name and version, and the one chosen with its
// identifier, what is wrong with it, its intent, applicability and consequences. In the browser the user adds
// pattern files, kept as copies in this browser until they remove them; two
// patterns with one identifier and version and other content are marked. A
// pattern opens from it, and Use pattern… builds from it on the Goal selected.

import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { wait } from './waits';

const PATTERN = fileURLToPath(new URL('../../testdata/sacm/pattern-use.sacm.xmi', import.meta.url));
const NOT_A_PATTERN = fileURLToPath(new URL('../../testdata/sacm/sacm_example_core_argument.sacm.xmi', import.meta.url));
const SHIPPED_FILE = fileURLToPath(new URL('../src/patterns/argument-over-each-item.sacm', import.meta.url));
const SHIPPED = 'Argument over each item';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const dialog = (page: Page) => page.getByRole('dialog');
const panel = (page: Page) => page.getByTestId('patterns-panel');
const list = (page: Page) => page.getByTestId('patterns-list');
const row = (page: Page, name: string) => list(page).getByRole('treeitem', { name: new RegExp(`^${name}`) });
const detail = (page: Page) => page.getByTestId('patterns-detail');
const nodes = async (page: Page) => (await hook(page)).diagram?.diagram.nodes.length ?? null;

/** A variant of the shipped pattern written for one test: `change` applied to its text. */
function variant(test: string, change: (text: string) => string): string {
  const folder = fileURLToPath(new URL(`../test-results/patterns-library/${test}/`, import.meta.url));
  mkdirSync(folder, { recursive: true });
  const text = readFileSync(SHIPPED_FILE, 'utf-8');
  const changed = change(text);
  expect(changed).not.toBe(text);
  const path = `${folder}variant.sacm`;
  writeFileSync(path, changed);
  return path;
}

/** A new case, its one Goal, G1. */
async function newCase(page: Page, address = '/'): Promise<string> {
  await page.goto(address);
  await page.getByTestId('welcome').getByRole('button', { name: 'New case' }).click();
  await expect.poll(() => nodes(page), { timeout: wait(15_000) }).toBe(1);
  return (await hook(page)).diagram!.diagram.nodes[0]!.id;
}

/** The bottom dock opened from its rail on the Patterns tab. */
async function openPatterns(page: Page) {
  // From the rail while the dock is closed, as it starts; else its tab.
  const tab = page.getByRole('tab', { name: 'Patterns', exact: true });
  if ((await tab.count()) > 0) await tab.click();
  else await page.getByRole('button', { name: 'Patterns', exact: true }).click();
  await expect(panel(page)).toBeVisible();
  await expect(row(page, SHIPPED)).toBeVisible();
}

async function select(page: Page, id: string) {
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
  const view = state.viewport!;
  await page.mouse.click(box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY);
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
}

/** Files chosen with Add Files…. */
async function addFiles(page: Page, ...files: string[]) {
  const chooser = page.waitForEvent('filechooser');
  await page.getByTestId('patterns-add').click();
  await (await chooser).setFiles(files);
}

test('the shipped pattern is listed and used on the Goal selected, as one undo step', async ({ page }) => {
  const goal = await newCase(page);
  await openPatterns(page);
  await expect(list(page).getByRole('treeitem')).toHaveText(['Shipped with Assurance Forge', /^Argument over each item\s*1\.0$/]);
  // The row's name says its language: the file gives it none, so English, as it is read (#1190, #1307).
  await expect(row(page, SHIPPED).getByText(SHIPPED, { exact: true })).toHaveAttribute('lang', 'en');
  await row(page, SHIPPED).click();
  const properties = page.getByTestId('patterns-properties');
  await expect(properties).toContainText('argument-over-each-item');
  await expect(properties).toContainText('Argue that a claim holds for every item of a list, with one branch for each item.');
  // When it can be used, and what it leaves open, before it is used (#1973).
  await expect(properties).toContainText('A claim about every item of a set that one list names in full');
  await expect(properties).toContainText('the claim that the list is complete is to be supported');
  await expect(page.getByTestId('patterns-problems')).toHaveCount(0);
  // Shipped, it stays.
  await expect(page.getByTestId('patterns-remove')).toHaveAttribute('aria-disabled', 'true');
  await expect(page.getByTestId('patterns-remove')).toHaveAccessibleDescription('Shipped with the application');

  await select(page, goal);
  await page.getByTestId('patterns-use').click();
  await expect(dialog(page)).toHaveAccessibleName(`Use pattern ${SHIPPED}`);
  await dialog(page).getByLabel('{list}', { exact: true }).fill('the command table');
  await dialog(page).getByLabel('{property}', { exact: true }).fill('is acceptably secure');
  await dialog(page).getByTestId('use-pattern-list-G2').fill('open_case\nsave_case');
  await expect(page.getByTestId('use-pattern-count-G2')).toContainText('one per item that {list} names');
  await page.getByTestId('use-pattern-take').check();
  await page.getByTestId('use-pattern-apply').click();
  await expect(dialog(page)).toBeHidden();
  // The Goal, the Strategy, its Context, two items and the list's completeness.
  await expect.poll(() => nodes(page)).toBe(6);
  await expect(status(page)).toContainText(`Pattern ${SHIPPED} used.`);
  // Each item's Goal says its value, wrapped as the diagram draws it.
  const texts = (await hook(page)).diagram!.diagram.nodes.map((node) => node.text.map((line) => line.text).join(' '));
  expect(texts.some((text) => text.includes('open_case is acceptably secure.'))).toBe(true);
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => nodes(page)).toBe(1);
});

test('a further pattern an application ships is listed with its own, and is used and opened as they are', async ({ page }) => {
  // src/testPatterns.ts, given at `?patterns=test`.
  const name = 'Further pattern';
  const goal = await newCase(page, '/?patterns=test');
  await openPatterns(page);
  await expect(list(page).getByRole('treeitem')).toHaveText(['Shipped with Assurance Forge', /^Argument over each item/, /^Further pattern\s*1\.0$/]);
  await row(page, name).click();
  await expect(page.getByTestId('patterns-remove')).toHaveAttribute('aria-disabled', 'true');
  await expect(page.getByTestId('patterns-remove')).toHaveAccessibleDescription('Shipped with the application');

  await select(page, goal);
  await page.getByTestId('patterns-use').click();
  await expect(dialog(page)).toHaveAccessibleName(`Use pattern ${name}`);
  await dialog(page).getByLabel('{list}', { exact: true }).fill('the list');
  await dialog(page).getByLabel('{property}', { exact: true }).fill('holds');
  await dialog(page).getByTestId('use-pattern-list-G2').fill('a');
  await page.getByTestId('use-pattern-apply').click();
  await expect(status(page)).toContainText(`Pattern ${name} used.`);
  await expect.poll(() => nodes(page)).toBe(5);

  await page.getByTestId('patterns-open').click();
  await page.getByRole('button', { name: 'Don’t save' }).click();
  await expect(page.getByTestId('pattern-mode')).toHaveText('Pattern further-pattern 1.0');
});

test('Use pattern… says why it is unavailable: a Goal with support, a pattern open', async ({ page }) => {
  const goal = await newCase(page);
  await openPatterns(page);
  await row(page, SHIPPED).click();
  const use = page.getByTestId('patterns-use');
  // A Goal with support below it.
  await select(page, goal);
  await page.getByTestId('patterns-use').click();
  await dialog(page).getByLabel('{list}', { exact: true }).fill('the list');
  await dialog(page).getByLabel('{property}', { exact: true }).fill('holds');
  await dialog(page).getByTestId('use-pattern-list-G2').fill('a');
  await page.getByTestId('use-pattern-apply').click();
  await expect.poll(() => nodes(page)).toBe(5);
  await select(page, goal);
  await expect(use).toHaveAttribute('aria-disabled', 'true');
  await expect(use).toHaveAccessibleDescription('It has support below it');

  // The pattern opened from the panel: a pattern uses no other.
  await page.getByTestId('patterns-open').click();
  // The case has changes: asked first, as any open asks.
  await page.getByRole('button', { name: 'Don’t save' }).click();
  await expect(page).toHaveTitle('argument-over-each-item.sacm – Pattern – Assurance Forge');
  await expect(page.getByTestId('pattern-mode')).toHaveText('Pattern argument-over-each-item 1.0');
  await expect.poll(() => nodes(page)).toBe(5);
  await row(page, SHIPPED).click();
  await expect(use).toHaveAttribute('aria-disabled', 'true');
  await expect(use).toHaveAccessibleDescription('Not in a pattern');
});

test('files added are kept in this browser until removed, and what is no pattern is refused', async ({ page }) => {
  await newCase(page);
  await openPatterns(page);
  await addFiles(page, PATTERN, NOT_A_PATTERN);
  await expect(page.getByTestId('patterns-refused')).toHaveText('sacm_example_core_argument.sacm.xmi is not a pattern file.');
  await expect(list(page).getByRole('treeitem')).toHaveText([
    'Shipped with Assurance Forge',
    /^Argument over each item/,
    'Added in this browser',
    /^Argument over each command\s*1\.1$/,
  ]);
  // The same file again is not kept twice.
  await addFiles(page, PATTERN);
  await expect(row(page, 'Argument over each command')).toHaveCount(1);

  // Kept after the page is loaded again.
  await page.reload();
  await page.getByTestId('welcome').getByRole('button', { name: 'New case' }).click();
  await expect.poll(() => nodes(page), { timeout: wait(15_000) }).toBe(1);
  await openPatterns(page);
  await expect(row(page, 'Argument over each command')).toBeVisible();

  // Opened from the library, as a pattern, with its own name.
  await row(page, 'Argument over each command').click();
  await page.getByTestId('patterns-open').click();
  await expect(page).toHaveTitle('pattern-use.sacm.xmi – Pattern – Assurance Forge');
  await expect(page.getByTestId('pattern-mode')).toHaveText('Pattern argument-over-each-command 1.1');

  // Removed, it is gone, and stays gone.
  await row(page, 'Argument over each command').click();
  await expect(page.getByTestId('patterns-remove')).toHaveText('Remove from Library');
  await page.getByTestId('patterns-remove').click();
  await expect(row(page, 'Argument over each command')).toHaveCount(0);
  await expect(list(page).getByRole('treeitem', { name: 'Added in this browser' })).toHaveCount(0);
  await page.reload();
  await page.getByTestId('welcome').getByRole('button', { name: 'New case' }).click();
  await expect.poll(() => nodes(page), { timeout: wait(15_000) }).toBe(1);
  await openPatterns(page);
  await expect(row(page, 'Argument over each command')).toHaveCount(0);
});

test('a pattern write rolled back after the last request is reported and can be retried', async ({ page }) => {
  await newCase(page);
  await openPatterns(page);
  await page.evaluate(() => {
    const put = IDBObjectStore.prototype.put;
    IDBObjectStore.prototype.put = function (this: IDBObjectStore, ...args: Parameters<IDBObjectStore['put']>) {
      const request = put.apply(this, args);
      if (this.transaction.db.name === 'assurance-forge-patterns') {
        IDBObjectStore.prototype.put = put;
        request.addEventListener('success', () => this.transaction.abort());
      }
      return request;
    };
  });
  await addFiles(page, PATTERN);
  await expect(page.getByTestId('patterns-refused')).toHaveText('This browser could not keep pattern-use.sacm.xmi.');
  await expect(list(page).getByRole('treeitem')).toHaveCount(2);
  await addFiles(page, PATTERN);
  await expect(row(page, 'Argument over each command')).toBeVisible();
});

test('a pattern removal that rolls back is announced and can be retried', async ({ page }) => {
  await newCase(page);
  await openPatterns(page);
  await addFiles(page, PATTERN);
  const pattern = row(page, 'Argument over each command');
  await pattern.click();
  await page.evaluate(() => {
    const remove = IDBObjectStore.prototype.delete;
    IDBObjectStore.prototype.delete = function (this: IDBObjectStore, ...args: Parameters<IDBObjectStore['delete']>) {
      const request = remove.apply(this, args);
      if (this.transaction.db.name === 'assurance-forge-patterns') {
        IDBObjectStore.prototype.delete = remove;
        request.addEventListener('success', () => this.transaction.abort());
      }
      return request;
    };
  });
  const button = page.getByTestId('patterns-remove');
  const status = page.getByTestId('patterns-refused');
  await button.click();
  await expect(status).toHaveText('Could not remove pattern-use.sacm.xmi from the library. Try again.');
  await expect(pattern).toBeVisible();
  // An add refused meanwhile is said beside it, and does not take it away.
  await addFiles(page, NOT_A_PATTERN);
  await expect(status.locator('p')).toHaveText(['Could not remove pattern-use.sacm.xmi from the library. Try again.', 'sacm_example_core_argument.sacm.xmi is not a pattern file.']);
  await button.click();
  await expect(pattern).toHaveCount(0);
  await expect(status).toHaveText('sacm_example_core_argument.sacm.xmi is not a pattern file.');
  await addFiles(page, PATTERN);
  await expect(status).toBeEmpty();
});

test('a pattern this browser cannot keep is said so, and nothing is listed', async ({ page }) => {
  // The library's own database refused, as a private window or blocked site data may.
  // On the prototype, not on `indexedDB` itself: WebKit drops a property set
  // on that object when the garbage collector takes its wrapper, and the
  // application then opens the database as if nothing were refused (#913).
  await page.addInitScript(() => {
    const open = IDBFactory.prototype.open;
    IDBFactory.prototype.open = function (this: IDBFactory, name: string, version?: number) {
      if (name === 'assurance-forge-patterns') throw new DOMException('refused', 'SecurityError');
      return open.call(this, name, version);
    };
  });
  await newCase(page);
  await openPatterns(page);
  await addFiles(page, PATTERN);
  await expect(page.getByTestId('patterns-refused')).toHaveText('This browser could not keep pattern-use.sacm.xmi.');
  await expect(list(page).getByRole('treeitem')).toHaveCount(2);
});

test('one identifier and version with other content is marked, and what is wrong is listed', async ({ page }) => {
  await newCase(page);
  await openPatterns(page);
  const clashing = variant('clash', (text) => text.replace('The items {list} names.', 'The items {list} lists.'));
  const unversioned = variant('unversioned', (text) =>
    text
      .replace(/<taggedValue xmi:id="tv_pattern_version">.*?<\/taggedValue>/, '')
      .replace('<name content="Argument over each item" />', '<name content="Unversioned" />'),
  );
  await addFiles(page, clashing, unversioned);
  const mark = (name: string) => row(page, name).getByRole('img');

  // Both patterns with one identifier and version are marked, each naming the other.
  await expect(mark(SHIPPED).first()).toHaveAccessibleName('Same identifier and version as another pattern');
  await row(page, SHIPPED).first().click();
  await expect(page.getByTestId('patterns-clash')).toHaveText(`Same identifier and version, other content: ${SHIPPED} in Added in this browser.`);
  // In sight in the low dock, whatever the length of the description.
  await expect(page.getByTestId('patterns-clash')).toBeInViewport({ ratio: 1 });
  await list(page).getByRole('treeitem', { name: new RegExp(`^${SHIPPED}`) }).nth(1).click();
  await expect(page.getByTestId('patterns-clash')).toHaveText(`Same identifier and version, other content: ${SHIPPED} in Shipped with Assurance Forge.`);

  // No version: its check's words, and Use pattern… refused for it.
  await expect(mark('Unversioned')).toHaveAccessibleName('Has warnings');
  await row(page, 'Unversioned').click();
  await expect(page.getByTestId('patterns-problems')).toHaveCount(1);
  await expect(page.getByTestId('patterns-problems').getByRole('listitem')).toHaveCount(1);
  await expect(detail(page).getByTestId('patterns-properties')).toContainText('None');
  await expect(page.getByTestId('patterns-use')).toHaveAttribute('aria-disabled', 'true');
});
