import { expect, test, type Page } from '@playwright/test';
import { announced, announcedCount, recordAnnouncements } from './announcements';
import { toggletipSaid } from './patterns';
import { wholeCase } from './wholeCase';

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
  await expect(welcome(page)).toContainText('No recent files');
  await expect(page.getByRole('region', { name: 'Diagram' })).toHaveCount(0);
  await expect(page.getByRole('region', { name: 'Case Explorer' })).toHaveCount(0);
  // No sentence under the buttons (W1 to W4 of docs/roadmap/ui-text.md):
  // the tagline and the empty list are the page's only lines, beside the
  // build's name, which is a fact and no sentence (#562): its version, the
  // commit's date and the commit.
  await expect(welcome(page).locator('p:not([data-testid=welcome-build])')).toHaveText(['Forge Confidence in Safety', 'No recent files']);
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
  const chooser = page.waitForEvent('filechooser');
  await page.keyboard.press('Control+o');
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
  await page.getByRole('button', { name: 'Open the example' }).click();
  // A case of three modules: it opens on them (#1304), and its file's row's menu draws the whole case.
  await expect.poll(async () => (await hook(page))?.diagram?.architecture).toBe(true);
  await wholeCase(page);
  await expect.poll(async () => (await hook(page))?.drawn).toEqual({ nodes: 54, edges: 51 });

  await fileMenu(page, 'Close');
  await expect(welcome(page)).toBeVisible();
  await expect.poll(async () => (await hook(page))?.drawn).toEqual({ nodes: 0, edges: 0 });
  await expect(page).toHaveTitle('Assurance Forge');
  await expect(recent(page).getByRole('option')).toHaveCount(1);
  await expect(recent(page).getByRole('option')).toContainText(EXAMPLE);
  await expect(recent(page).getByRole('option')).toContainText('54 nodes, 51 edges');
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
  // Into the list from before it, too.
  await page.getByRole('button', { name: 'Open the example' }).focus();
  await page.keyboard.press('Tab');
  // The (?) of what the browser keeps comes first, then the list.
  if (await page.getByRole('button', { name: 'About recent files' }).evaluate((button) => button === document.activeElement)) await page.keyboard.press('Tab');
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

test('Clear recent files empties the list, and it stays empty', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Open the example' }).click();
  // A case of three modules: it opens on them (#1304), and its file's row's menu draws the whole case.
  await expect.poll(async () => (await hook(page))?.diagram?.architecture).toBe(true);
  await wholeCase(page);
  await expect.poll(async () => (await hook(page))?.drawn).toEqual({ nodes: 54, edges: 51 });
  await fileMenu(page, 'Close');
  await page.getByRole('button', { name: 'Clear recent files' }).click();
  await expect(welcome(page)).toContainText('No recent files');
  await page.goto('/');
  await expect(welcome(page)).toContainText('No recent files');
});

test('Clear recent files by the keyboard leaves focus on Open, and says the list is cleared (#1065)', async ({ page }) => {
  await recordAnnouncements(page);
  await twoRecent(page);
  await page.goto('/');
  await expect(recent(page).getByRole('option')).toHaveCount(2);
  const from = await announcedCount(page);
  await page.getByRole('button', { name: 'Clear recent files' }).focus();
  await page.keyboard.press('Enter');
  await expect(welcome(page)).toContainText('No recent files');
  await expect(page.getByRole('button', { name: 'Clear recent files' })).toHaveCount(0);
  // The button went with the list: focus is on Open, which stays, not on the page.
  await expect(page.getByRole('button', { name: 'Open a file…' })).toBeFocused();
  expect(await page.evaluate(() => document.activeElement === document.body)).toBe(false);
  // Said by the status line, not by a sentence on the page (W1 to W5).
  await expect(page.getByTestId('status')).toHaveText('Recent files cleared.');
  await expect.poll(async () => (await announced(page, from)).map((each) => each.text)).toContain('Recent files cleared.');
  await expect(welcome(page).locator('p:not([data-testid=welcome-build])')).toHaveText(['Forge Confidence in Safety', 'No recent files']);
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
  await expect(welcome(page)).toContainText('No recent files');
  // The list goes after the clear is done: the refusal is still what the line says.
  await expect(page.getByTestId('status')).toContainText('SACM-XML-001');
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
  await expect(welcome(page)).toContainText('No recent files');
});

test('the welcome page follows the language', async ({ page }) => {
  await page.goto('/?lang=ja');
  await expect(page.getByRole('button', { name: 'ファイルを開く…' })).toBeVisible();
  await expect(welcome(page)).toContainText('最近使ったファイルはありません');
  await expect(page.getByTestId('welcome-new-pattern-tip').getByRole('button', { name: '新しいパターンについて' })).toBeVisible();
});
