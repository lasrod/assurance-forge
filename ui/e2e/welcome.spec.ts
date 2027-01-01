import { createRequire } from 'node:module';
import { expect, test, type Page } from '@playwright/test';
import { announced, announcedCount, recordAnnouncements } from './announcements';
import { toggletipSaid } from './patterns';
import { wait } from './waits';
import { wholeCase } from './wholeCase';

const AXE = createRequire(import.meta.url).resolve('axe-core/axe.min.js');
const SAMPLE = 'sacm_example_core_argument.sacm.xmi';
/** The example the welcome page opens (testdata/sacm/assurance-forge-braking-example.sacm.xmi). */
const EXAMPLE = 'assurance-forge-braking-example.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge);
const welcome = (page: Page) => page.getByTestId('welcome');
const recent = (page: Page) => page.getByRole('listbox', { name: 'Recent files' });

async function fileMenu(page: Page, item: string | RegExp) {
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menuitem', { name: item }).click();
}

/**
 * Opens the two samples, so both are recent files, the core sample last. A
 * copy is written after its file is drawn: this waits until both are listed.
 */
async function twoRecent(page: Page) {
  await page.goto('/');
  await page.getByTestId('open-file').setInputFiles('../testdata/sacm/sample.sacm.xmi');
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await page.getByTestId('open-file').setInputFiles(`../testdata/sacm/${SAMPLE}`);
  await expect.poll(async () => (await hook(page))?.drawn).toEqual({ nodes: 8, edges: 7 });
  await fileMenu(page, 'Open Recent');
  await expect(page.getByRole('menu', { name: 'Open Recent' }).getByRole('menuitem')).toHaveText([SAMPLE, 'sample.sacm.xmi']);
  await page.keyboard.press('Escape');
  await page.keyboard.press('Escape');
  await expect(page.getByRole('menu', { name: 'Open Recent' })).toBeHidden();
}

test('with nothing open the window shows the welcome page, and no empty panels', async ({ page }) => {
  await page.goto('/');
  await expect(welcome(page)).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Assurance Forge' })).toBeVisible();
  // The shield beside it, hidden: the heading names the product (#563).
  await expect(welcome(page).getByTestId('brand-mark')).toBeVisible();
  await expect(welcome(page).getByTestId('brand-mark')).toHaveAttribute('aria-hidden', 'true');
  await expect(page.getByRole('button', { name: 'Open a file…' })).toBeVisible();
  // With no recent file there is no section for them, empty or not (#1486).
  await expect(welcome(page).getByRole('heading', { name: 'Recent files' })).toHaveCount(0);
  await expect(page.getByRole('region', { name: 'Diagram' })).toHaveCount(0);
  await expect(page.getByRole('region', { name: 'Case Explorer' })).toHaveCount(0);
  // What it is, and what it is for (#1486).
  await expect(welcome(page)).toContainText('Build better assurance cases.');
  await expect(welcome(page).getByRole('region', { name: 'What you can do' }).getByRole('heading', { level: 3 })).toHaveText(['Build', 'Review', 'Challenge']);
  await expect(welcome(page)).toContainText('GSN v3 · SACM 2.3 · SCCG · MCP · Open source');
  // The version, the commit's date and the commit (#562).
  await expect(welcome(page).getByTestId('welcome-build')).toHaveText(/^\d+\.\d+\.\d+\S* · \d{4}-\d{2}-\d{2} · [0-9a-f]{7}$/);
});

test('what a pattern is is behind a (?) beside New pattern (W3)', async ({ page }) => {
  await page.goto('/');
  const tip = page.getByTestId('welcome-new-pattern-tip');
  const about = tip.getByRole('button', { name: 'About New pattern' });
  await expect(about).toBeVisible();
  // Not part of the button's name.
  await expect(page.getByTestId('welcome-new-pattern')).toHaveAccessibleName('New pattern…');
  await about.click();
  await expect(await toggletipSaid(tip)).toHaveText('A reusable argument with pattern notation.');
  await page.keyboard.press('Escape');
  await expect(await toggletipSaid(tip)).toHaveText('');
});

test('a file dragged over the page outlines it, which takes the drop (R11)', async ({ page }) => {
  await page.goto('/');
  const block = welcome(page).locator('.af-welcome-block');
  await expect(block).not.toHaveAttribute('data-dropping');
  const files = await page.evaluateHandle(() => {
    const data = new DataTransfer();
    data.items.add(new File(['<x/>'], 'case.sacm.xmi', { type: 'application/xml' }));
    return data;
  });
  await welcome(page).dispatchEvent('dragenter', { dataTransfer: files });
  await expect(block).toHaveAttribute('data-dropping', 'true');
  await expect(block).toHaveCSS('outline-style', 'dashed');
  // Crossing a child keeps it; leaving the page ends it.
  await page.getByRole('heading', { name: 'Assurance Forge' }).dispatchEvent('dragenter', { dataTransfer: files });
  await welcome(page).dispatchEvent('dragleave', { dataTransfer: files });
  await expect(block).toHaveAttribute('data-dropping', 'true');
  await page.getByRole('heading', { name: 'Assurance Forge' }).dispatchEvent('dragleave', { dataTransfer: files });
  await expect(block).not.toHaveAttribute('data-dropping');
  // Text dragged over it is not a file: no outline.
  const text = await page.evaluateHandle(() => {
    const data = new DataTransfer();
    data.setData('text/plain', 'G1');
    return data;
  });
  await welcome(page).dispatchEvent('dragenter', { dataTransfer: text });
  await expect(block).not.toHaveAttribute('data-dropping');
});

test('the welcome page opens a file from the chooser', async ({ page }) => {
  await page.goto('/');
  const chooser = page.waitForEvent('filechooser');
  await page.getByRole('button', { name: 'Open a file…' }).click();
  await (await chooser).setFiles(`../testdata/sacm/${SAMPLE}`);
  await expect.poll(async () => (await hook(page))?.drawn).toEqual({ nodes: 8, edges: 7 });
  await expect(welcome(page)).toBeHidden();
  await expect(page).toHaveTitle(`${SAMPLE} – Assurance Forge`);
});

for (const by of ['keyboard', 'mouse'] as const) {
  test(`a file opened from the welcome page by the ${by} leaves focus on the canvas, not the page (#1060)`, async ({ page }) => {
    await page.goto('/');
    const open = page.getByRole('button', { name: 'Open a file…' });
    await expect(open).not.toHaveAttribute('aria-disabled', 'true');
    const chooser = page.waitForEvent('filechooser');
    // A click in WebKit leaves the button unfocused, so the page has no focus to go by.
    if (by === 'mouse') await open.click();
    else {
      await open.focus();
      await page.keyboard.press('Enter');
    }
    await (await chooser).setFiles(`../testdata/sacm/${SAMPLE}`);
    await expect.poll(async () => (await hook(page))?.drawn).toEqual({ nodes: 8, edges: 7 });
    await expect(welcome(page)).toBeHidden();
    // The button that had focus is gone with the welcome page: focus goes to the diagram.
    await expect(page.locator('.af-canvas-host')).toBeFocused();
  });
}

test('an open started with focus on the page leaves it there, though a control that had focus earlier is gone', async ({ page }) => {
  // Enable file chooser interception before the shortcut can run.
  const chooser = page.waitForEvent('filechooser');
  await page.goto(`/?sample=${SAMPLE}`);
  await expect.poll(async () => (await hook(page))?.drawn).toEqual({ nodes: 8, edges: 7 });
  // A control focused, then gone long before the open: focus is on the page.
  await page.evaluate(() => {
    const control = document.createElement('button');
    document.body.append(control);
    control.focus();
    control.remove();
  });
  expect(await page.evaluate(() => document.activeElement === document.body)).toBe(true);
  await page.keyboard.press('ControlOrMeta+o');
  await (await chooser).setFiles('../testdata/sacm/prechecks.sacm.xmi');
  await expect(page).toHaveTitle('prechecks.sacm.xmi – Assurance Forge');
  expect(await page.evaluate(() => document.activeElement === document.body)).toBe(true);
});

test('a file the page starts with, and no question, leaves focus where it was', async ({ page }) => {
  await page.goto(`/?sample=${SAMPLE}`);
  await expect.poll(async () => (await hook(page))?.drawn).toEqual({ nodes: 8, edges: 7 });
  // Nothing had focus, and nothing is given it.
  expect(await page.evaluate(() => document.activeElement === document.body)).toBe(true);
});

test('the example opens, File ▸ Close returns to the welcome page, and the file is recent', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Explore an example' }).click();
  // A case of three modules: it opens on them (#1304), and its file's row's menu draws the whole case.
  await expect.poll(async () => (await hook(page))?.diagram?.architecture).toBe(true);
  await wholeCase(page);
  await expect.poll(async () => (await hook(page))?.drawn).toEqual({ nodes: 55, edges: 52 });

  await fileMenu(page, 'Close');
  await expect(welcome(page)).toBeVisible();
  await expect.poll(async () => (await hook(page))?.drawn).toEqual({ nodes: 0, edges: 0 });
  await expect(page).toHaveTitle('Assurance Forge');
  await expect(recent(page).getByRole('option')).toHaveCount(1);
  await expect(recent(page).getByRole('option')).toContainText(EXAMPLE);
  await expect(recent(page).getByRole('option')).toContainText('55 nodes, 52 edges');
  // The browser keeps a copy, and says so behind a (?) by the heading (W5).
  await expect(welcome(page)).not.toContainText('This browser keeps a copy');
  const tip = page.getByTestId('welcome-recent-tip');
  await tip.getByRole('button', { name: 'About recent files' }).click();
  await expect(await toggletipSaid(tip)).toHaveText('This browser keeps a copy of each. Nothing is sent.');
  // Beside the heading, not in it.
  await expect(page.getByRole('heading', { name: 'Recent files', exact: true })).toBeVisible();
});

test('a recent file opens again after the page is loaded again, most recent first', async ({ page }) => {
  await twoRecent(page);

  await page.goto('/');
  await expect(recent(page).getByRole('option')).toHaveCount(2);
  await expect(recent(page).getByRole('option').first()).toContainText(SAMPLE);
  await recent(page).getByRole('option', { name: /sample\.sacm\.xmi/ }).last().click();
  await expect(welcome(page)).toBeHidden();
  await expect(page).toHaveTitle('sample.sacm.xmi – Assurance Forge');

  // File ▸ Open Recent lists them too, the one just opened first.
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Open Recent' }).click();
  await expect(page.getByRole('menu', { name: 'Open Recent' }).getByRole('menuitem')).toHaveText(['sample.sacm.xmi', SAMPLE]);
  await page.getByRole('menuitem', { name: SAMPLE }).click();
  await expect.poll(async () => (await hook(page))?.drawn).toEqual({ nodes: 8, edges: 7 });
});

/** A long folder, as a desktop's can be: the browser tests stand it in for each recent file's (#1078). */
const FOLDER = 'C:\\Users\\reviewer\\Documents\\Projects\\Automatic emergency braking\\Safety case\\Release 2026-12\\Arguments';

/** The recent files in any language. */
const files = (page: Page) => welcome(page).getByRole('listbox');

/** The welcome page with the two samples listed, each in FOLDER as the desktop lists them. */
async function twoInFolder(page: Page, query = '') {
  await twoRecent(page);
  await page.goto(`/?recentFolder=${encodeURIComponent(FOLDER)}${query}`);
  await expect(files(page).getByRole('option')).toHaveCount(2);
}

/**
 * The lines `selector`'s text takes in each recent file's row, as drawn: its
 * own text, not the pause a screen reader hears after it.
 */
const lineTexts = (page: Page, selector: string) =>
  files(page)
    .locator(selector)
    .evaluateAll((all) =>
      all.map((element) => {
        const lines = new Map<number, string>();
        const walker = document.createTreeWalker(element, NodeFilter.SHOW_TEXT);
        for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
          if (node.parentElement?.closest('.af-visually-hidden')) continue;
          const text = node.textContent ?? '';
          for (let at = 0; at < text.length; at += 1) {
            const range = document.createRange();
            range.setStart(node, at);
            range.setEnd(node, at + 1);
            const rect = range.getClientRects()[0];
            if (!rect) continue;
            const top = Math.round(rect.top);
            lines.set(top, (lines.get(top) ?? '') + text[at]);
          }
        }
        return [...lines.entries()].sort(([a], [b]) => a - b).map(([, line]) => line);
      }),
    );
const lines = async (page: Page, selector: string) => (await lineTexts(page, selector)).map((each) => each.length);

for (const [size, large] of [
  [{ width: 320, height: 800 }, false],
  [{ width: 1280, height: 800 }, true],
] as const) {
  test(`a recent file's folder is shown whole, in a window ${size.width} px wide${large ? ' with text at 200%' : ''}, and its name is not broken inside a word (#1078)`, async ({ page }) => {
    await page.setViewportSize(size);
    await twoInFolder(page);
    if (large) await page.addStyleTag({ content: 'html { font-size: 200% !important; }' });
    const where = files(page).locator('.af-recent-where');
    // The folder, not the path again with the file's name (#1079).
    for (const each of await where.all()) {
      await expect(each).toContainText(FOLDER);
      await expect(each).not.toContainText('.sacm.xmi');
    }
    // None of it is cut: it wraps, as the name does.
    for (const cut of await where.evaluateAll((all) => all.map((element) => element.scrollWidth - element.clientWidth))) expect(cut).toBeLessThanOrEqual(0);
    // Broken between its folders, not inside a folder's name.
    for (const folder of await lineTexts(page, '.af-recent-where')) {
      const whole = folder.join('');
      let at = 0;
      for (const line of folder.slice(0, -1)) {
        at += line.length;
        expect(`${line}|${whole.slice(at, at + 8)}`).toMatch(/[\\ ]\||\| /);
      }
    }
    // sample.sacm.xmi, short enough for its line, is not broken inside a word.
    expect((await lines(page, '.af-recent-name'))[1]).toBe(1);
  });
}

test(`a recent file's counts give way before its name in Japanese, a word a line at most (#1078)`, async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 800 });
  await twoInFolder(page, '&lang=ja');
  expect((await lines(page, '.af-recent-name'))[1]).toBe(1);
  // "ノード 8 個、エッジ 7 本" on a line or two, between the counts, not a word a line.
  for (const count of await lines(page, '.datum-list-item-meta')) expect(count).toBeLessThanOrEqual(2);
});

/** A name heard as `parts`, the pauses between them as each browser spaces them. */
const heard = (...parts: string[]) =>
  new RegExp(`^${parts.map((part) => part.replace(/[.*+?^${}()|[\]\\]/g, '\\$&').replaceAll(' ', '[\\s\\u00a0]+')).join('\\s*')}$`);

test(`a recent file is named by its name, then when it was opened and its counts, each part apart (#1079)`, async ({ page }) => {
  await twoRecent(page);
  await page.goto('/?lang=en');
  const options = files(page).getByRole('option');
  await expect(options).toHaveCount(2);
  const date = new Intl.DateTimeFormat('en', { dateStyle: 'medium' }).format(new Date());
  await expect(options.first()).toHaveAccessibleName(heard(SAMPLE, ',', `Opened ${date}`, ',', '8 nodes, 7 edges'));
  await page.goto('/?lang=ja');
  const ja = new Intl.DateTimeFormat('ja', { dateStyle: 'medium' }).format(new Date());
  await expect(page.getByRole('listbox', { name: '最近使ったファイル' }).getByRole('option').first()).toHaveAccessibleName(heard(SAMPLE, '、', `${ja}に開いた`, '、', 'ノード 8 個、エッジ 7 本'));
});

test(`a desktop's recent file is named by its name, then its folder and its counts, the name said once (#1079)`, async ({ page }) => {
  await twoInFolder(page, '&lang=en');
  await expect(files(page).getByRole('option').first()).toHaveAccessibleName(heard(SAMPLE, ',', FOLDER, ',', '8 nodes, 7 edges'));
});

/**
 * Counts the copies of recent files read from IndexedDB: one each time a
 * recent file is opened. Before the page loads, so every read is counted.
 */
async function countRecentReads(page: Page) {
  await page.addInitScript(() => {
    const get = IDBObjectStore.prototype.get;
    const counted = window as { recentReads?: number };
    counted.recentReads = 0;
    IDBObjectStore.prototype.get = function (this: IDBObjectStore, ...args: Parameters<IDBObjectStore['get']>) {
      if (this.name === 'recent-bytes') counted.recentReads = (counted.recentReads ?? 0) + 1;
      return get.apply(this, args);
    };
  });
}
const recentReads = (page: Page) => page.evaluate(() => (window as { recentReads?: number }).recentReads ?? 0);

/** The welcome page with the two samples listed, the core sample first, and nothing read yet. */
async function welcomeWithTwo(page: Page) {
  await twoRecent(page);
  await page.goto('/');
  await expect(recent(page).getByRole('option')).toHaveCount(2);
  await expect(recent(page).getByRole('option').first()).not.toHaveAttribute('aria-disabled', 'true');
  expect(await recentReads(page)).toBe(0);
}

test('the arrows, Home and End move through the recent files and open none (#1066)', async ({ page }) => {
  await countRecentReads(page);
  await welcomeWithTwo(page);
  const options = recent(page).getByRole('option');
  await options.first().focus();
  await page.keyboard.press('ArrowDown');
  await expect(options.last()).toBeFocused();
  await page.keyboard.press('Home');
  await expect(options.first()).toBeFocused();
  await page.keyboard.press('End');
  await expect(options.last()).toBeFocused();
  await page.keyboard.press('ArrowUp');
  await expect(options.first()).toBeFocused();
  // Nothing is selected by moving: no option says so.
  await expect(options.first()).toHaveAttribute('aria-selected', 'false');
  await expect(options.last()).toHaveAttribute('aria-selected', 'false');
  // Long after the moves, nothing was opened.
  await page.waitForTimeout(500);
  expect(await recentReads(page)).toBe(0);
  await expect(welcome(page)).toBeVisible();
  await expect(page).toHaveTitle('Assurance Forge');
});

for (const key of ['Enter', 'Space'] as const) {
  test(`${key} opens the recent file that has the focus (#1066)`, async ({ page }) => {
    await countRecentReads(page);
    await welcomeWithTwo(page);
    await recent(page).getByRole('option').last().focus();
    await page.keyboard.press(key);
    await expect(welcome(page)).toBeHidden();
    await expect(page).toHaveTitle('sample.sacm.xmi – Assurance Forge');
    expect(await recentReads(page)).toBe(1);
  });
}

test('a click opens a recent file, and a double click opens it once (#1066)', async ({ page }) => {
  await countRecentReads(page);
  await welcomeWithTwo(page);
  // Moved to by the keyboard first, which opens nothing, then double-clicked.
  const options = recent(page).getByRole('option');
  await options.first().focus();
  await page.keyboard.press('ArrowDown');
  await expect(options.last()).toBeFocused();
  expect(await recentReads(page)).toBe(0);
  await options.last().dblclick();
  await expect(welcome(page)).toBeHidden();
  await expect(page).toHaveTitle('sample.sacm.xmi – Assurance Forge');
  await page.waitForTimeout(500);
  expect(await recentReads(page)).toBe(1);

  // A single click, from the welcome page again.
  await fileMenu(page, 'Close');
  await expect(welcome(page)).toBeVisible();
  await recent(page).getByRole('option', { name: new RegExp(SAMPLE) }).click();
  await expect(page).toHaveTitle(`${SAMPLE} – Assurance Forge`);
  expect(await recentReads(page)).toBe(2);
});

test('Tab comes back to the recent file last focused, which is not drawn chosen (#1066)', async ({ page }) => {
  await countRecentReads(page);
  await welcomeWithTwo(page);
  const options = recent(page).getByRole('option');
  await options.first().focus();
  await page.keyboard.press('ArrowDown');
  await expect(options.last()).toBeFocused();
  // Out of the list to Clear recent files, and back.
  await page.keyboard.press('Tab');
  await expect(page.getByRole('button', { name: 'Clear recent files' })).toBeFocused();
  await page.keyboard.press('Shift+Tab');
  await expect(options.last()).toBeFocused();
  // Into the list from before it, too: Open a file… is the stop before the list.
  await page.getByRole('button', { name: 'Open a file…' }).focus();
  await page.keyboard.press('Tab');
  await expect(options.last()).toBeFocused();
  await expect(options.last()).toHaveAttribute('aria-selected', 'false');
  expect(await recentReads(page)).toBe(0);
  await expect(welcome(page)).toBeVisible();
});

async function openRecent(page: Page, name: string) {
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Open Recent' }).click();
  await page.getByRole('menuitem', { name }).click();
}

test('an unreadable date on a recent file still lets the user open its copy', async ({ page }) => {
  await twoRecent(page);
  await page.evaluate(
    (id) =>
      new Promise<void>((resolve, reject) => {
        const opening = indexedDB.open('assurance-forge');
        opening.onsuccess = () => {
          const transaction = opening.result.transaction('recent', 'readwrite');
          const store = transaction.objectStore('recent');
          const file = store.get(id);
          file.onsuccess = () => store.put({ ...file.result, openedAt: Number.MAX_SAFE_INTEGER });
          transaction.oncomplete = () => resolve();
          transaction.onabort = () => reject(transaction.error);
          opening.result.close();
        };
        opening.onerror = () => reject(opening.error);
      }),
    SAMPLE,
  );
  await page.goto('/');
  const files = recent(page).getByRole('option');
  await expect(files).toHaveCount(2);
  const dated = files.filter({ hasText: 'Date unavailable' });
  await expect(dated).toContainText(SAMPLE);
  await dated.click();
  await expect(page).toHaveTitle(`${SAMPLE} – Assurance Forge`);
});

test('a recent file that is gone is said so, and the file that is open stays open', async ({ page }) => {
  await twoRecent(page);
  // Take its copy away, as clearing site data elsewhere would, but leave it listed.
  await page.evaluate(
    () =>
      new Promise<void>((resolve, reject) => {
        const opening = indexedDB.open('assurance-forge');
        opening.onsuccess = () => {
          const transaction = opening.result.transaction('recent-bytes', 'readwrite');
          transaction.objectStore('recent-bytes').delete('sample.sacm.xmi');
          transaction.oncomplete = () => {
            opening.result.close();
            resolve();
          };
          transaction.onerror = () => reject(transaction.error);
        };
        opening.onerror = () => reject(opening.error);
      }),
  );
  await openRecent(page, 'sample.sacm.xmi');
  await expect(page.getByTestId('status')).toContainText('That file is no longer there');
  await expect(page).toHaveTitle(`${SAMPLE} – Assurance Forge`);
  expect((await hook(page))?.drawn).toEqual({ nodes: 8, edges: 7 });
  await expect(page.getByRole('region', { name: 'Diagram' })).toBeVisible();
  await fileMenu(page, 'Open Recent');
  await expect(page.getByRole('menu', { name: 'Open Recent' }).getByRole('menuitem')).toHaveText([SAMPLE]);
});

test('a recent file still being read does not replace a file chosen after it', async ({ page }) => {
  // This browser's IndexedDB answers late, so the copy is still being read
  // when the next file is chosen.
  await page.addInitScript(() => {
    const open = IDBFactory.prototype.open;
    IDBFactory.prototype.open = function (this: IDBFactory, ...args: Parameters<IDBFactory['open']>) {
      const opening = open.apply(this, args);
      if (!(window as { slowRecent?: boolean }).slowRecent) return opening;
      let handler: ((event: Event) => void) | null = null;
      Object.defineProperty(opening, 'onsuccess', {
        configurable: true,
        get: () => handler,
        set: (next: (event: Event) => void) => (handler = next),
      });
      opening.addEventListener('success', (event) => setTimeout(() => handler?.call(opening, event), 1500));
      return opening;
    };
  });
  await twoRecent(page);
  await page.evaluate(() => ((window as { slowRecent?: boolean }).slowRecent = true));
  await openRecent(page, 'sample.sacm.xmi');
  await page.getByTestId('open-file').setInputFiles({
    name: 'chosen-last.sacm.xmi',
    mimeType: 'application/xml',
    buffer: await import('node:fs').then((fs) => fs.readFileSync(`../testdata/sacm/${SAMPLE}`)),
  });
  await expect(page).toHaveTitle('chosen-last.sacm.xmi – Assurance Forge');
  const revision = (await hook(page))!.revision;
  // Long after the copy was read: nothing else reached the core. A node of
  // the file on screen is still the core's.
  await page.waitForTimeout(2500);
  await expect(page).toHaveTitle('chosen-last.sacm.xmi – Assurance Forge');
  expect((await hook(page))!.revision).toBe(revision);
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /TopClaim/ }).click();
  await expect(page.getByTestId('element-identifier')).toHaveValue('cl_top');
});

test('a copy another tab clears during open stays off the recent list', async ({ page }) => {
  await twoRecent(page);
  await page.evaluate(() => {
    const get = IDBObjectStore.prototype.get;
    IDBObjectStore.prototype.get = function (this: IDBObjectStore, key) {
      const reading = get.call(this, key);
      if (this.name === 'recent-bytes') {
        IDBObjectStore.prototype.get = get;
        // Queue the other writer immediately after the read, before the
        // worker answers and the page updates the recent list.
        const clear = this.transaction.db.transaction(['recent', 'recent-bytes'], 'readwrite');
        clear.objectStore('recent').clear();
        clear.objectStore('recent-bytes').clear();
      }
      return reading;
    };
  });
  await openRecent(page, 'sample.sacm.xmi');
  await expect(page).toHaveTitle('sample.sacm.xmi – Assurance Forge');
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await expect(page.getByRole('menuitem', { name: 'Open Recent' })).toBeDisabled();
});

test('a clear that rolls back keeps the recent files and says it failed until a retry succeeds', async ({ page }) => {
  await twoRecent(page);
  await page.goto('/');
  await expect(recent(page).getByRole('option')).toHaveCount(2);
  // Both requests succeed but the browser rolls back the transaction at commit.
  await page.evaluate(() => {
    const clear = IDBObjectStore.prototype.clear;
    IDBObjectStore.prototype.clear = function (this: IDBObjectStore) {
      const request = clear.call(this);
      if (this.name === 'recent-bytes') {
        IDBObjectStore.prototype.clear = clear;
        request.addEventListener('success', () => this.transaction.abort());
      }
      return request;
    };
  });
  const button = page.getByRole('button', { name: 'Clear recent files' });
  await button.click();
  await expect(page.getByTestId('status')).toHaveText('Could not clear recent files. Try again.');
  await expect(recent(page).getByRole('option')).toHaveCount(2);
  await button.click();
  await expect(page.getByTestId('status')).toHaveText('Recent files cleared.');
  await expect(recent(page)).toHaveCount(0);
});

test('Clear recent files empties the list, and it stays empty', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Explore an example' }).click();
  // A case of three modules: it opens on them (#1304), and its file's row's menu draws the whole case.
  await expect.poll(async () => (await hook(page))?.diagram?.architecture).toBe(true);
  await wholeCase(page);
  await expect.poll(async () => (await hook(page))?.drawn).toEqual({ nodes: 55, edges: 52 });
  await fileMenu(page, 'Close');
  await page.getByRole('button', { name: 'Clear recent files' }).click();
  await expect(welcome(page).getByRole('heading', { name: 'Recent files' })).toHaveCount(0);
  await page.goto('/');
  await expect(welcome(page).getByRole('heading', { name: 'Recent files' })).toHaveCount(0);
});

test('Clear recent files by the keyboard leaves focus on Open, and says the list is cleared (#1065)', async ({ page }) => {
  await recordAnnouncements(page);
  await twoRecent(page);
  await page.goto('/');
  await expect(recent(page).getByRole('option')).toHaveCount(2);
  const from = await announcedCount(page);
  await page.getByRole('button', { name: 'Clear recent files' }).focus();
  await page.keyboard.press('Enter');
  await expect(welcome(page).getByRole('heading', { name: 'Recent files' })).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Clear recent files' })).toHaveCount(0);
  // The button went with the list: focus is on Open, which stays, not on the page.
  await expect(page.getByRole('button', { name: 'Open a file…' })).toBeFocused();
  expect(await page.evaluate(() => document.activeElement === document.body)).toBe(false);
  // Said by the status line, not by a sentence on the page.
  await expect(page.getByTestId('status')).toHaveText('Recent files cleared.');
  await expect.poll(async () => (await announced(page, from)).map((each) => each.text)).toContain('Recent files cleared.');
});

test('Clear recent files keeps why an open was refused on the status line', async ({ page }) => {
  await twoRecent(page);
  await page.goto('/');
  await expect(recent(page).getByRole('option')).toHaveCount(2);
  await page.getByTestId('open-file').setInputFiles({
    name: 'broken.sacm.xmi',
    mimeType: 'application/xml',
    buffer: Buffer.from('<?xml version="1.0"?>\n<sacm:AssuranceCasePackage\n  oops'),
  });
  await expect(page.getByTestId('status')).toContainText('SACM-XML-001');
  await page.getByRole('button', { name: 'Clear recent files' }).click();
  await expect(welcome(page).getByRole('heading', { name: 'Recent files' })).toHaveCount(0);
  // The list goes after the clear is done: the refusal is still what the line says.
  await expect(page.getByTestId('status')).toContainText('SACM-XML-001');
});

test('a clear that fails is said over why an open was refused', async ({ page }) => {
  await twoRecent(page);
  await page.goto('/');
  await expect(recent(page).getByRole('option')).toHaveCount(2);
  await page.getByTestId('open-file').setInputFiles({ name: 'broken.sacm.xmi', mimeType: 'application/xml', buffer: Buffer.from('<oops') });
  await expect(page.getByTestId('status')).toContainText('SACM-XML-001');
  await page.evaluate(() => {
    const clear = IDBObjectStore.prototype.clear;
    IDBObjectStore.prototype.clear = function (this: IDBObjectStore) {
      const request = clear.call(this);
      request.addEventListener('success', () => this.transaction.abort());
      return request;
    };
  });
  await page.getByRole('button', { name: 'Clear recent files' }).click();
  await expect(page.getByTestId('status')).toHaveText('Could not clear recent files. Try again.');
  await expect(recent(page).getByRole('option')).toHaveCount(2);
});

test('a refused file is not a recent file, and the welcome page shows why it did not open', async ({ page }) => {
  await page.goto('/');
  await expect(welcome(page)).toBeVisible();
  await page.getByTestId('open-file').setInputFiles({
    name: 'broken.sacm.xmi',
    mimeType: 'application/xml',
    buffer: Buffer.from('<?xml version="1.0"?>\n<sacm:AssuranceCasePackage\n  oops'),
  });
  await expect(page.getByTestId('status')).toContainText('SACM-XML-001');
  await expect(welcome(page)).toBeVisible();
  await expect(welcome(page).getByRole('heading', { name: 'Recent files' })).toHaveCount(0);
});

test('the welcome page follows the language', async ({ page }) => {
  await page.goto('/?lang=ja');
  await expect(page.getByRole('button', { name: 'ファイルを開く…' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'AI エージェントを接続…' })).toBeVisible();
  await expect(page.getByTestId('welcome-new-pattern-tip').getByRole('button', { name: '新しいパターンについて' })).toBeVisible();
});

/** The names of the welcome page's buttons, in the order Tab reaches them. */
const buttons = (page: Page) =>
  welcome(page)
    .getByRole('button')
    .evaluateAll((all) => all.map((each) => each.getAttribute('aria-label') ?? each.textContent?.trim()));

test('a first-time user is led to the example and to their own agent, a returning one to their files (#1486)', async ({ page }) => {
  await page.goto('/');
  const example = page.getByRole('button', { name: 'Explore an example' });
  await expect(example).toHaveAccessibleDescription('A fictional braking system’s safety case, ready to look through.');
  // Nothing suggests a model of its own.
  await expect(page.getByRole('button', { name: 'Connect an AI agent…' })).toHaveAccessibleDescription(
    'Your own agent, such as Claude Code, over MCP. No AI model is built in.',
  );
  expect(await buttons(page)).toEqual(['Explore an example', 'Connect an AI agent…', 'New case', 'Open a file…', 'New pattern…', 'About New pattern']);

  await welcomeWithTwo(page);
  expect(await buttons(page)).toEqual([
    'About recent files',
    'Open a file…',
    'Clear recent files',
    'New case',
    'New pattern…',
    'About New pattern',
    'Explore an example',
    'Connect an AI agent…',
  ]);
});

test('Connect an AI agent opens the agents dialog, and closing it comes back to the button (#1486)', async ({ page }) => {
  await page.goto('/');
  const connect = page.getByRole('button', { name: 'Connect an AI agent…' });
  await connect.focus();
  await page.keyboard.press('Enter');
  await expect(page.getByRole('dialog', { name: 'Agents (MCP)' })).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(page.getByRole('dialog', { name: 'Agents (MCP)' })).toBeHidden();
  await expect(connect).toBeFocused();
});

for (const language of ['en', 'ja'] as const) {
  test(`the welcome page fits its window, wide, short and narrow, in ${language} (#1486)`, async ({ page }) => {
    for (const files of [false, true]) {
      if (files) await welcomeWithTwo(page);
      await page.goto(`/?lang=${language}`);
      await expect(welcome(page).getByRole('option')).toHaveCount(files ? 2 : 0);
      for (const [width, height] of [
        [1440, 900],
        [1024, 700],
        [640, 900],
        [360, 640],
      ] as const) {
        await page.setViewportSize({ width, height });
        // Nothing is cut or scrolled sideways.
        await expect.poll(() => welcome(page).evaluate((element) => element.scrollWidth - element.clientWidth), `${width}`).toBeLessThanOrEqual(0);
        // Every action is in sight where there are two columns.
        if (width >= 1024) for (const button of await welcome(page).getByRole('button').all()) await expect(button).toBeInViewport({ ratio: 1 });
      }
    }
  });
}

test('a shortcut and a (?) stay beside their button, and Recent files on one line, at every width (#1486)', async ({ page }) => {
  await welcomeWithTwo(page);
  await page.goto('/?lang=ja');
  await expect(welcome(page).getByRole('option')).toHaveCount(2);
  // The desktop shows Ctrl+N beside New case, which the browser keeps for itself: put there, to be measured.
  await welcome(page)
    .getByRole('button', { name: '新しいケース' })
    .evaluate((button) => button.insertAdjacentHTML('afterend', '<kbd class="af-welcome-shortcut">Ctrl+N</kbd>'));
  const wrapped: string[] = [];
  for (let width = 320; width <= 1440; width += 10) {
    await page.setViewportSize({ width, height: 900 });
    wrapped.push(
      ...(await welcome(page).evaluate((element, at) => {
        const said: string[] = [];
        for (const action of element.querySelectorAll('.af-welcome-actions .af-welcome-action')) {
          const [button, beside] = [action.children[0], action.children[1]].map((each) => each?.getBoundingClientRect());
          if (button && beside && beside.top >= button.bottom) said.push(`${at}: ${action.textContent}`);
        }
        // One width, so they read as a set, where the longest label has the room.
        const widths = [...element.querySelectorAll('.af-welcome-actions .datum-button:not(.af-help-tip *)')].map((each) => Math.round(each.getBoundingClientRect().width));
        if (at >= 360 && Math.max(...widths) - Math.min(...widths) > 4) said.push(`${at}: ${widths.join(' ')}`);
        const heading = element.querySelector('#af-welcome-recent')!;
        if (heading.getBoundingClientRect().height > 40) said.push(`${at}: ${heading.textContent}`);
        return said;
      }, width)),
    );
  }
  expect(wrapped).toEqual([]);
});

test('the actions show when the recent files never come (#1486)', async ({ page }) => {
  await page.addInitScript(() => {
    // Every database asked for never answers.
    IDBFactory.prototype.open = () => ({}) as IDBOpenDBRequest;
  });
  await page.goto('/');
  await expect(page.getByRole('button', { name: 'Explore an example' })).toBeVisible({ timeout: wait(15_000) });
});

test('the welcome page has no accessibility violation axe finds, first time and returning, light and dark (#1486)', async ({ page }) => {
  for (const files of [false, true]) {
    if (files) await welcomeWithTwo(page);
    for (const theme of ['light', 'dark']) {
      await page.goto(`/?theme=${theme}`);
      await expect(welcome(page).getByRole('option')).toHaveCount(files ? 2 : 0);
      await expect(page.getByRole('button', { name: 'Explore an example' })).not.toHaveAttribute('aria-disabled', 'true');
      await page.addScriptTag({ path: AXE });
      const found = await page.evaluate(async () => {
        const axe = (window as unknown as { axe: { run: (context: string) => Promise<{ violations: { id: string }[] }> } }).axe;
        return (await axe.run('[data-testid=welcome]')).violations.map((each) => each.id);
      });
      expect(found).toEqual([]);
    }
  }
});

test('a file that does not open leaves the focus on what was chosen (#1571)', async ({ page }) => {
  await page.route('**/assets/*.xmi', (route) => route.fulfill({ status: 404 }));
  await page.goto('/');
  const example = page.getByRole('button', { name: 'Explore an example' });
  await example.focus();
  await page.keyboard.press('Enter');
  await expect(page.getByTestId('status')).not.toHaveText('');
  await expect(example).toBeFocused();
  // Through the chooser too: Open, which was pressed.
  const open = welcome(page).getByRole('button', { name: /^Open a file/ });
  const chooser = page.waitForEvent('filechooser');
  await open.press('Enter');
  await (await chooser).setFiles({ name: 'broken.sacm.xmi', mimeType: 'application/xml', buffer: Buffer.from('<?xml version="1.0"?><a') });
  await expect(page.getByTestId('status')).toContainText('SACM-XML');
  await expect(open).toBeFocused();
  // Ctrl+O, pressed on another button: the file was Open's.
  const again = page.waitForEvent('filechooser');
  await example.focus();
  await page.keyboard.press('ControlOrMeta+o');
  await (await again).setFiles({ name: 'broken.sacm.xmi', mimeType: 'application/xml', buffer: Buffer.from('<?xml version="1.0"?><b') });
  await expect(open).toBeFocused();
});

test('a recent file that does not open keeps the focus on it (#1571)', async ({ page }) => {
  await twoRecent(page);
  await page.goto('/');
  // Its copy no longer reads as a case, and it stays listed.
  await page.evaluate(
    () =>
      new Promise<void>((resolve, reject) => {
        const opening = indexedDB.open('assurance-forge');
        opening.onerror = () => reject(opening.error);
        opening.onsuccess = () => {
          const transaction = opening.result.transaction('recent-bytes', 'readwrite');
          const store = transaction.objectStore('recent-bytes');
          const read = store.get('sample.sacm.xmi');
          read.onsuccess = () => {
            const held = read.result as { bytes?: unknown };
            const broken = new TextEncoder().encode('<?xml version="1.0"?><a');
            const value = held instanceof Uint8Array ? broken : held instanceof ArrayBuffer ? broken.buffer : { ...held, bytes: held.bytes instanceof ArrayBuffer ? broken.buffer : broken };
            if (store.keyPath === null) store.put(value, 'sample.sacm.xmi');
            else store.put(value);
          };
          transaction.oncomplete = () => {
            opening.result.close();
            resolve();
          };
        };
      }),
  );
  const file = recent(page).getByRole('option', { name: /sample\.sacm\.xmi/ }).last();
  await file.focus();
  await page.keyboard.press('Enter');
  await expect(page.getByTestId('status')).toContainText('SACM-XML');
  await expect(file).toBeFocused();
});

test('the icons of what it does take the system’s text colour in forced colours, whichever theme (#1989)', async ({ page, browserName }) => {
  test.skip(browserName !== 'chromium', 'forced colours are emulated in Chromium');
  for (const [scheme, theme] of [['dark', 'light'], ['light', 'dark']] as const) {
    await page.emulateMedia({ forcedColors: 'active', colorScheme: scheme });
    await page.goto(`/?theme=${theme}`);
    const items = page.locator('.af-welcome-capabilities li');
    await expect(items).toHaveCount(3);
    for (const [icon, text] of await items.evaluateAll((all) =>
      all.map((item) => [getComputedStyle(item.querySelector('svg')!).color, getComputedStyle(item.querySelector('h3')!).color]),
    ))
      expect(icon, `${scheme} system, ${theme} application`).toBe(text);
  }
});

test('every icon has DATUM’s line, 1.5 (#1952)', async ({ page }) => {
  await page.goto('/?lang=en');
  const icons = page.locator('svg.lucide');
  await expect(welcome(page)).toBeVisible();
  const lines = await icons.evaluateAll((all) => all.map((icon) => getComputedStyle(icon).strokeWidth));
  expect(lines.length).toBeGreaterThan(5);
  expect([...new Set(lines)]).toEqual(['1.5px']);
});
