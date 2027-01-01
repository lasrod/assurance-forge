// The Find panel (#1918; docs/architecture/find.md): what is typed is
// looked for in the whole case, a result opened in its module, and the place
// the user was at come back to.

import { createRequire } from 'node:module';

import { expect, test, type Page } from '@playwright/test';

const AXE = createRequire(import.meta.url).resolve('axe-core/axe.min.js');

const EXAMPLE = 'assurance-forge-braking-example.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const selected = async (page: Page) => (await hook(page)).selected;
const shown = async (page: Page) => (await hook(page)).diagram?.package ?? null;
const field = (page: Page) => page.getByRole('searchbox', { name: 'Find' });
const panel = (page: Page) => page.getByTestId('find');
const rows = (page: Page) => panel(page).getByRole('option');
const row = (page: Page, id: string) => rows(page).filter({ hasText: new RegExp(`^${id}(?![0-9])`) });
const outcome = (page: Page) => page.getByTestId('find-outcome');
const said = (page: Page) => page.getByTestId('find-said');
const canvas = (page: Page) => page.locator('.af-canvas-host');

/** What is chosen in a panel. */
const chosenIn = (page: Page, panel: string) => page.locator(`[data-af-panel="${panel}"] [aria-selected="true"]`);

async function opened(page: Page, search = '', sample = EXAMPLE) {
  await page.goto(`/?sample=${sample}${/lang=/.test(search) ? '' : '&lang=en'}${/theme=/.test(search) ? '' : '&theme=light'}${search}`);
  await expect.poll(async () => (await hook(page))?.viewport?.scale ?? null).not.toBeNull();
}

/** Find opened with its key, and `text` typed and answered. */
async function found(page: Page, text: string) {
  await page.keyboard.press('Control+f');
  await expect(field(page)).toBeFocused();
  await page.keyboard.type(text);
  await expect(outcome(page)).toContainText(/result|No match/);
  // Said only of the whole text: a slow answer to a part of it changes the list once more.
  await expect(said(page)).toContainText(/result|No match/);
}

test('Enter at once opens the first result of the text typed, in its module', async ({ page }) => {
  await opened(page);
  await page.keyboard.press('Control+f');
  await expect(field(page)).toBeFocused();
  // No wait for the answer: never a result of "G".
  await page.keyboard.type('G4');
  await page.keyboard.press('Enter');
  await expect.poll(() => selected(page)).toBe('G4');
  expect(await shown(page)).toBe('pkg_braking');
  await expect(field(page)).toBeFocused();
  await expect(said(page)).toHaveText('Opened G4, 1 of 1');
});

test('a result says why it is there: the word marked, those it lacks and where it stands', async ({ page }) => {
  await opened(page);
  await found(page, 'sensor failure');
  await expect(outcome(page)).toHaveText(/26 results\s*No result has all the words\./);
  await expect(rows(page).first()).toContainText('C3');
  await expect(rows(page).first()).toContainText('Lacks: failure');
  await expect(rows(page).first()).toContainText('Under G1');
  await expect(rows(page).first().locator('mark')).toHaveText('sensor');
  await expect(said(page)).toHaveText('26 results. No result has all the words.');
});

test('with nothing found, it says what was searched and what was not', async ({ page }) => {
  await opened(page);
  await found(page, 'xyzzy');
  await expect(outcome(page)).toHaveText('No match');
  await expect(page.getByTestId('find-scope')).toContainText('55 elements');
  await expect(page.getByTestId('find-scope')).toContainText('Contents of linked files');
  await expect(said(page)).toHaveText(/^No match\. Not searched: Contents of linked files/);
});

test('what cites a document is apart from what only mentions it', async ({ page }) => {
  await opened(page);
  await found(page, 'FR-118');
  const cites = panel(page).getByRole('group', { name: /^Cites this document/ });
  await expect(cites.getByRole('option')).toHaveCount(1);
  await expect(cites.getByRole('option')).toContainText(/^Sn5/);
  await expect(cites.locator('mark')).toHaveText('FR-118');
  await expect(panel(page).getByRole('group', { name: /^All the words/ }).getByRole('option')).toContainText([/^CG2/]);
});

test('the version of a document cited is said to be one, in the language on screen', async ({ page }) => {
  for (const [lang, version] of [['en', /· Version 5 · 2026-08-07/], ['ja', /· 第 5 版 · 2026-08-07/]] as const) {
    await opened(page, `&lang=${lang}`);
    await page.keyboard.press('Control+f');
    await page.keyboard.type('FMEA-BRK-12');
    await expect(rows(page).first()).toContainText(version);
    await expect(rows(page).first().locator('mark')).toHaveText('FMEA-BRK-12');
  }
});

test('the arrows only move along the results; Enter opens one and the focus stays', async ({ page }) => {
  await opened(page);
  await found(page, 'failure');
  await page.keyboard.press('ArrowDown');
  await expect(rows(page).nth(0)).toBeFocused();
  await page.keyboard.press('ArrowDown');
  await expect(rows(page).nth(1)).toBeFocused();
  expect(await selected(page)).toBeNull();
  expect(await shown(page)).toBeNull();
  await page.keyboard.press('Enter');
  await expect.poll(() => selected(page)).not.toBeNull();
  await expect(rows(page).nth(1)).toBeFocused();
  await expect(rows(page).nth(1)).toHaveAttribute('aria-selected', 'true');
  await page.keyboard.press('ArrowUp');
  await page.keyboard.press('ArrowUp');
  await expect(field(page)).toBeFocused();
});

test('F3 steps through the results from the diagram, over the groups, and stops at the ends', async ({ page }) => {
  // Every result is opened in turn, most of the time allowed in WebKit.
  test.slow();
  await opened(page);
  await found(page, 'sensor failure');
  await page.keyboard.press('Enter');
  await expect.poll(() => selected(page)).toBe('C3');
  await page.keyboard.press('Escape');
  await expect(canvas(page)).toBeFocused();
  // A term is read in the Glossary: the diagram stays as it is, and the focus on it.
  await page.keyboard.press('F3');
  await expect(said(page)).toHaveText('Opened single failure in Glossary, 2 of 26');
  await expect(chosenIn(page, 'glossary')).toContainText('single failure');
  expect(await selected(page)).toBe('C3');
  await expect(canvas(page)).toBeFocused();
  await page.keyboard.press('F3');
  await expect(said(page)).toHaveText('3 of 26');
  await expect.poll(() => selected(page)).toBe('A1');
  await expect(canvas(page)).toBeFocused();
  await page.keyboard.press('Shift+F3');
  await page.keyboard.press('Shift+F3');
  await expect(said(page)).toHaveText('1 of 26');
  await page.keyboard.press('Shift+F3');
  await expect(said(page)).toHaveText('First result');
  for (let place = 2; place <= 26; place += 1) {
    await page.keyboard.press('F3');
    await expect(said(page)).toHaveText(new RegExp(`(^|, )${place} of 26$`));
  }
  await page.keyboard.press('F3');
  await expect(said(page)).toHaveText('Last result');
});

test('Back returns to the places the user chose, not to the results between them', async ({ page }) => {
  await opened(page);
  // From the modules' view, to a result and on to another.
  const before = await hook(page);
  expect(before.diagram?.architecture).toBe(true);
  await found(page, 'failure analysis');
  await page.keyboard.press('Enter');
  await expect.poll(() => shown(page)).not.toBeNull();
  await page.keyboard.press('F3');
  await expect(said(page)).toHaveText(/ 2 of/);
  // A step of the user's own is a place.
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByText('Operating conditions').click();
  await expect.poll(() => selected(page)).toBe('C2');
  const chosen = await hook(page);
  await row(page, 'Sn3').click();
  await expect.poll(() => selected(page)).toBe('Sn3');

  await panel(page).getByRole('button', { name: 'Back to C2' }).click();
  await expect.poll(() => selected(page)).toBe('C2');
  expect((await hook(page)).viewport).toEqual(chosen.viewport);
  await expect(said(page)).toHaveText('Back at C2');
  await panel(page).getByRole('button', { name: 'Back', exact: true }).click();
  await expect.poll(async () => (await hook(page)).diagram?.architecture ?? false).toBe(true);
  await expect.poll(async () => (await hook(page)).viewport).toEqual(before.viewport);
  await expect(panel(page).getByRole('button', { name: 'Back', exact: true })).toHaveAttribute('aria-disabled', 'true');
});

test('Back returns to the overview it was asked from', async ({ page }) => {
  await opened(page);
  await page.getByRole('radio', { name: 'Overview', exact: true }).check();
  await expect(page.getByTestId('overview')).toBeVisible();
  await found(page, 'G4');
  await page.keyboard.press('Enter');
  await expect.poll(() => selected(page)).toBe('G4');
  await expect(page.getByTestId('overview')).toBeHidden();
  await panel(page).getByRole('button', { name: 'Back', exact: true }).click();
  await expect(page.getByTestId('overview')).toBeVisible();
});

test('from a field, Find applies what it holds first; in a dialog it does nothing', async ({ page }) => {
  await opened(page);
  await found(page, 'G4');
  await page.keyboard.press('Enter');
  await expect.poll(() => selected(page)).toBe('G4');
  const text = page.getByTestId('element-statement');
  await text.click();
  await page.keyboard.press('Control+a');
  await page.keyboard.insertText('The quince backup brakes the car.');
  await page.keyboard.press('Control+f');
  await expect(field(page)).toBeFocused();
  await expect.poll(async () => (await hook(page)).revision).toBe(2);
  await page.keyboard.type('quince');
  await expect(row(page, 'G4')).toBeVisible();

  await page.getByRole('menuitem', { name: 'Help', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Keyboard Shortcuts…' }).click();
  await expect(page.getByRole('dialog')).toBeVisible();
  await page.keyboard.press('Control+f');
  await expect(page.getByRole('dialog')).toBeVisible();
  await expect(field(page)).not.toBeFocused();
});

test('Escape leaves Find open: to where it was asked from, or to the diagram once a result was opened', async ({ page }) => {
  await opened(page);
  const from = page.getByRole('button', { name: 'Fit' }).first();
  await from.focus();
  await found(page, 'failure analysis');
  await page.keyboard.press('Escape');
  await expect(from).toBeFocused();
  await page.keyboard.press('Control+f');
  await expect(field(page)).toHaveValue('failure analysis');
  await page.keyboard.press('Enter');
  await expect.poll(() => selected(page)).not.toBeNull();
  await page.keyboard.press('Escape');
  await expect(canvas(page)).toBeFocused();
  await expect(rows(page).first()).toBeVisible();
});

test('the Edit menu has Find, its steps and Back, and none with no case open', async ({ page }) => {
  await page.goto('/?lang=en');
  await page.getByRole('menuitem', { name: 'Edit', exact: true }).click();
  await expect(page.getByRole('menuitem', { name: 'Find…' })).toHaveAttribute('aria-disabled', 'true');
  await opened(page);
  await page.getByRole('menuitem', { name: 'Edit', exact: true }).click();
  await expect(page.getByRole('menuitem', { name: 'Next Result' })).toHaveAttribute('aria-disabled', 'true');
  await page.getByRole('menuitem', { name: 'Find…' }).click();
  await expect(field(page)).toBeFocused();
  await page.keyboard.type('G4');
  await expect(rows(page)).toHaveCount(1);
  await page.getByRole('menuitem', { name: 'Edit', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Next Result' }).click();
  await expect.poll(() => selected(page)).toBe('G4');
  await page.getByRole('menuitem', { name: 'Edit', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Back', exact: true }).click();
  await expect.poll(() => selected(page)).toBeNull();
});

test('while an input method composes, nothing is looked for or opened', async ({ page, browserName }) => {
  test.skip(browserName !== 'chromium', 'composition is driven over the DevTools protocol');
  await opened(page);
  await page.keyboard.press('Control+f');
  await expect(field(page)).toBeFocused();
  const session = await page.context().newCDPSession(page);
  await session.send('Input.imeSetComposition', { text: '故障', selectionStart: 2, selectionEnd: 2 });
  await expect(field(page)).toHaveValue('故障');
  const asked = () => page.evaluate(() => (window.__assuranceForgeSent ?? []).filter((sent) => sent.method === 'find').length);
  // Longer than the typing rests before a search.
  await page.waitForTimeout(400);
  expect(await asked()).toBe(0);
  await session.send('Input.insertText', { text: '故障' });
  await expect(rows(page).first()).toBeVisible();
  expect(await selected(page)).toBeNull();
});

test('an edit looks again: a result removed is gone, and nothing is said of it', async ({ page }) => {
  await opened(page);
  await found(page, 'G4');
  await page.keyboard.press('Enter');
  await expect.poll(() => selected(page)).toBe('G4');
  await page.keyboard.press('Escape');
  await expect(canvas(page)).toBeFocused();
  await page.keyboard.press('Delete');
  await expect.poll(async () => (await hook(page)).revision).toBe(2);
  await expect(outcome(page)).toHaveText('No match');
  await page.keyboard.press('Control+z');
  await expect(rows(page)).toHaveCount(1);
});

test('another file starts Find anew', async ({ page }) => {
  await opened(page);
  await found(page, 'G4');
  await opened(page, '', 'defeat.sacm.xmi');
  await page.keyboard.press('Control+f');
  await expect(field(page)).toHaveValue('');
  await expect(rows(page)).toHaveCount(0);
});

for (const theme of ['light', 'dark'])
  test(`axe finds nothing in Find, ${theme}`, async ({ page }) => {
    await opened(page, `&theme=${theme}`);
    await found(page, 'sensor failure');
    await page.keyboard.press('ArrowDown');
    await page.keyboard.press('Enter');
    await expect.poll(() => selected(page)).toBe('C3');
    await page.addScriptTag({ path: AXE });
    const violations = await page.evaluate(async () => {
      const axe = (window as unknown as { axe: { run: (context: string, options: object) => Promise<{ violations: { id: string; nodes: { target: string[] }[] }[] }> } }).axe;
      const result = await axe.run('[data-testid="find"]', {
        runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'] },
        // It counts a row's description as part of its visible label: SC 2.5.3
        // is met, the name being heard as it is shown (as judged for FI15).
        rules: { 'label-content-name-mismatch': { enabled: false } },
      });
      return result.violations.map((each) => `${each.id}: ${each.nodes.map((node) => node.target.join(' ')).join(', ')}`);
    });
    expect(violations).toEqual([]);
  });

test('a mark is in the lines shown of its row, in Japanese in a narrow dock too', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await opened(page, '&lang=ja');
  await page.keyboard.press('Control+f');
  await page.getByRole('searchbox', { name: '検索' }).fill('ブレーキ');
  await expect(rows(page).first()).toBeVisible();
  const cut = await rows(page).evaluateAll((all) =>
    all
      .filter((row) => {
        const mark = row.querySelector('mark');
        if (!mark) return false;
        const lines = mark.closest('.datum-marked-text')!.parentElement!.getBoundingClientRect();
        const first = mark.getClientRects()[0]!;
        return first.bottom > lines.bottom + 1 || first.right > lines.right + 1;
      })
      .map((row) => row.textContent),
  );
  expect(cut).toEqual([]);
});

/** Whether `target` is wholly in sight in the results: not under the bar, nor past their end. */
const inSight = (page: Page, target: string) =>
  page.evaluate((selector) => {
    const box = document.querySelector('[data-testid="find-results"]')!.getBoundingClientRect();
    // None selected between one result and the next of another module.
    const row = document.querySelector(selector)?.getBoundingClientRect();
    return row !== undefined && row.top >= box.top - 1 && row.bottom <= box.bottom + 1;
  }, target);

test('the row with the focus, and the one opened, are never under the bar', async ({ page }) => {
  await opened(page);
  await found(page, 'failure');
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('End');
  for (let up = 0; up < 12; up += 1) {
    await page.keyboard.press('ArrowUp');
    expect(await inSight(page, '[data-testid="find"] [role="option"]:focus')).toBe(true);
  }
  // Opened further down, then stepped back to: in sight too.
  await page.keyboard.press('End');
  await page.keyboard.press('Enter');
  for (let step = 0; step < 6; step += 1) {
    await page.keyboard.press('Shift+F3');
    await expect.poll(() => inSight(page, '[data-testid="find"] [aria-selected="true"]')).toBe(true);
  }
  // Another search is read from its first result.
  await page.keyboard.press('Control+f');
  await page.keyboard.type('sensor failure');
  await expect(rows(page).first()).toContainText('C3');
  expect(await page.getByTestId('find-results').evaluate((results) => results.scrollTop)).toBe(0);
});

test('the focus is kept: on Back as its last place goes, and in the field as the last result does', async ({ page }) => {
  await opened(page);
  await found(page, 'G4');
  await page.keyboard.press('Enter');
  await expect.poll(() => selected(page)).toBe('G4');
  await page.keyboard.press('Control+a');
  await page.keyboard.type('failure');
  await expect(outcome(page)).toContainText('results');
  const back = panel(page).getByRole('button', { name: 'Back', exact: true });
  await back.focus();
  await page.keyboard.press('Enter');
  await expect(back).toHaveAttribute('aria-disabled', 'true');
  await expect(back).toBeFocused();

  // Removed, back by Undo, and removed again by Redo from its own row.
  await page.keyboard.press('Control+f');
  await page.keyboard.type('G4');
  await expect(rows(page)).toHaveCount(1);
  await page.keyboard.press('Enter');
  await expect.poll(() => selected(page)).toBe('G4');
  await page.keyboard.press('Escape');
  await page.keyboard.press('Delete');
  await expect(outcome(page)).toHaveText('No match');
  await page.keyboard.press('Control+z');
  await expect(rows(page)).toHaveCount(1);
  await page.keyboard.press('Control+f');
  await page.keyboard.press('ArrowDown');
  await expect(rows(page).first()).toBeFocused();
  await page.keyboard.press('Control+y');
  await expect(outcome(page)).toHaveText('No match');
  await expect(field(page)).toBeFocused();
});

test('with its panel hidden, F3 still says where it is, and an end shows the panel', async ({ page }) => {
  await opened(page);
  await found(page, 'failure analysis');
  await page.keyboard.press('Enter');
  await expect.poll(() => selected(page)).not.toBeNull();
  await page.getByRole('button', { name: 'Hide find' }).click();
  await expect(panel(page)).toBeHidden();
  await canvas(page).focus();
  await page.keyboard.press('F3');
  await expect(said(page)).toHaveText(/^2 of/);
  await page.keyboard.press('Shift+F3');
  await expect(said(page)).toHaveText(/^1 of/);
  await expect(panel(page)).toBeHidden();
  await page.keyboard.press('Shift+F3');
  await expect(said(page)).toHaveText('First result');
  await expect(outcome(page)).toContainText('First result');
  await expect(canvas(page)).toBeFocused();
});

test('a result looks selected only while it is, and its place is kept for F3', async ({ page }) => {
  await opened(page);
  await found(page, 'sensor failure');
  await page.keyboard.press('Enter');
  await expect(row(page, 'C3')).toHaveAttribute('aria-selected', 'true');
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByText('Operating conditions').click();
  await expect.poll(() => selected(page)).toBe('C2');
  await expect(row(page, 'C3')).toHaveAttribute('aria-selected', 'false');
  await page.keyboard.press('F3');
  // From the Navigator, which does not read it: named.
  await expect(said(page)).toHaveText('Opened single failure in Glossary, 2 of 26');
});

test('what was found is readable in forced colours, whichever theme the application has', async ({ page, browserName }) => {
  test.skip(browserName !== 'chromium', 'forced colours are emulated in Chromium');
  for (const [scheme, theme] of [['dark', 'light'], ['light', 'dark']] as const) {
    await page.emulateMedia({ forcedColors: 'active', colorScheme: scheme });
    await opened(page, `&theme=${theme}`);
    await found(page, 'sensor failure');
    await expect(rows(page).first().locator('mark')).toHaveText('sensor');
    const [mark, text] = await rows(page).first().evaluate((node) => {
      const probe = document.createElement('span');
      probe.style.cssText = 'color: CanvasText; forced-color-adjust: none';
      node.append(probe);
      const colours = [getComputedStyle(node.querySelector('mark')!).color, getComputedStyle(probe).color];
      probe.remove();
      return colours;
    });
    expect(mark, `${scheme} system, ${theme} application`).toBe(text);
  }
});

const bar = (page: Page) => page.getByTestId('find-filters');
const filterMenu = (page: Page) => bar(page).getByRole('button', { name: /^Filter/ });
const chosen = (page: Page) => bar(page).getByRole('button', { name: /remove filter$/ });

/** Opens a list of the filters' menu by keys, and goes to a value of it. */
async function listOf(page: Page, list: string) {
  await filterMenu(page).focus();
  await page.keyboard.press('Enter');
  await page.getByRole('menuitem', { name: list, exact: true }).focus();
  await page.keyboard.press('ArrowRight');
}

test('filters with no words list what they allow, and stay as results are opened', async ({ page }) => {
  await opened(page);
  await found(page, 'G7');
  await page.keyboard.press('Enter');
  await expect.poll(() => selected(page)).toBe('G7');
  await page.keyboard.press('Control+a');
  await page.keyboard.press('Delete');
  await listOf(page, 'Under');
  const under = page.getByRole('menuitemcheckbox', { name: /^Under G7 / });
  await expect(under).toBeFocused();
  await page.keyboard.press('Space');
  await expect(under).toHaveAttribute('aria-checked', 'true');
  await page.keyboard.press('ArrowLeft');
  await page.getByRole('menuitem', { name: 'State', exact: true }).focus();
  await page.keyboard.press('ArrowRight');
  await page.getByRole('menuitemcheckbox', { name: 'Undeveloped (1)' }).focus();
  await page.keyboard.press('Enter');
  await expect(page.getByRole('menu')).toHaveCount(0);
  await expect(filterMenu(page)).toHaveAccessibleName('Filter, 2 chosen');
  await expect(outcome(page)).toHaveText('1 result');
  await expect(rows(page)).toHaveCount(1);
  await expect(row(page, 'G9')).toHaveCount(1);
  await expect(said(page)).toHaveText('1 result.');

  // Another element is selected: the filter names the same one.
  await row(page, 'G9').click();
  await expect.poll(() => selected(page)).toBe('G9');
  await expect(chosen(page)).toHaveText([/^Undeveloped,/, /^Under G7,/]);
  await expect(rows(page)).toHaveCount(1);
});

test('the menu stays open for several values, each number is what its value gives, and the end is said once', async ({ page }) => {
  await opened(page);
  await found(page, 'braking');
  const total = Number(/^(\d+) results/.exec(await outcome(page).innerText())![1]);
  await listOf(page, 'Type');
  const goals = page.getByRole('menuitemcheckbox', { name: /^Goal \(/ });
  await expect(goals).toBeFocused();
  const count = Number(/\((\d+)\)/.exec(await goals.innerText())![1]);
  await page.keyboard.press('Space');
  await expect(outcome(page)).toContainText(`${count} of ${total} results`);
  // Choosing one leaves its neighbours their numbers.
  const contexts = page.getByRole('menuitemcheckbox', { name: /^Context \(/ });
  const more = Number(/\((\d+)\)/.exec(await contexts.innerText())![1]);
  expect(more).toBeGreaterThan(0);
  await contexts.focus();
  await page.keyboard.press('Space');
  await expect(outcome(page)).toContainText(`${count + more} of ${total} results`);
  await page.waitForTimeout(700);
  await expect(said(page)).toHaveText('');
  await page.keyboard.press('Escape');
  await page.keyboard.press('Escape');
  await expect(page.getByRole('menu')).toHaveCount(0);
  await expect(filterMenu(page)).toBeFocused();
  await expect(said(page)).toContainText(`${count + more} of ${total} results.`);
});

test('a filter removed gives the focus to the next, then to the one before, then to Filter', async ({ page }) => {
  await opened(page);
  await found(page, 'braking');
  await listOf(page, 'Type');
  for (const name of [/^Goal \(/, /^Strategy \(/, /^Solution \(/]) {
    await page.getByRole('menuitemcheckbox', { name }).focus();
    await page.keyboard.press('Space');
  }
  await page.keyboard.press('Escape');
  await page.keyboard.press('Escape');
  await expect(chosen(page)).toHaveText([/^Goal,/, /^Strategy,/, /^Solution,/]);
  await expect(filterMenu(page)).toBeFocused();
  await page.keyboard.press('ArrowRight');
  await expect(chosen(page).nth(0)).toBeFocused();
  await page.keyboard.press('ArrowRight');
  await expect(chosen(page).nth(1)).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(chosen(page)).toHaveText([/^Goal,/, /^Solution,/]);
  await expect(chosen(page).nth(1)).toBeFocused();
  await expect(said(page)).toHaveText(/^Strategy removed\. \d+ of \d+ results\./);
  await page.keyboard.press('Enter');
  await expect(chosen(page).nth(0)).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(chosen(page)).toHaveCount(0);
  await expect(filterMenu(page)).toBeFocused();
});

test('with many filters the button for them stays in sight, and each filter comes into it with the focus', async ({ page }) => {
  await opened(page);
  await found(page, 'braking');
  await listOf(page, 'Type');
  const kinds = page.getByRole('menuitemcheckbox');
  const count = await kinds.count();
  expect(count).toBeGreaterThan(5);
  for (let at = 0; at < count; at++) {
    await kinds.nth(at).focus();
    await page.keyboard.press('Space');
  }
  await page.keyboard.press('Escape');
  await page.keyboard.press('Escape');
  await expect(chosen(page)).toHaveCount(count);
  const scrolls = await chosen(page).first().evaluate((node) => node.parentElement!.scrollHeight > node.parentElement!.clientHeight);
  expect(scrolls, 'setup: they do not all fit').toBe(true);
  await page.keyboard.press('End');
  await expect(chosen(page).last()).toBeFocused();
  await expect(chosen(page).last()).toBeInViewport({ ratio: 1 });
  await expect(filterMenu(page)).toBeInViewport({ ratio: 1 });
});

test('what was done to the filters is said once, and not with what is done next', async ({ page }) => {
  await opened(page);
  await found(page, 'braking');
  await listOf(page, 'Type');
  await page.getByRole('menuitemcheckbox', { name: /^Goal \(/ }).focus();
  await page.keyboard.press('Enter');
  await expect(chosen(page)).toHaveText([/^Goal,/]);
  await chosen(page).click();
  await expect(said(page)).toHaveText(/^Goal removed\. \d+ results\.$/);
  // The menu opened and closed with nothing chosen.
  await page.keyboard.press('Enter');
  await expect(page.getByRole('menu')).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(page.getByRole('menu')).toHaveCount(0);
  await page.waitForTimeout(800);
  await expect(said(page)).toHaveText('');
  await found(page, 'pedal');
  await expect(said(page)).toHaveText(/^\d+ results?\.$/);

  // With no words nothing is left to count.
  await page.keyboard.press('Control+a');
  await page.keyboard.press('Delete');
  await listOf(page, 'Type');
  await page.getByRole('menuitemcheckbox', { name: /^Goal \(/ }).focus();
  await page.keyboard.press('Enter');
  await expect(rows(page).first()).toBeVisible();
  await filterMenu(page).click();
  await page.getByRole('menuitem', { name: 'Clear filters' }).click();
  await expect(rows(page)).toHaveCount(0);
  await expect(said(page)).toHaveText('Filters cleared.');
});

test('no filter is offered to be cleared where the words are nowhere without it too', async ({ page }) => {
  await opened(page);
  await found(page, 'braking');
  await listOf(page, 'Type');
  await page.getByRole('menuitemcheckbox', { name: /^Goal \(/ }).focus();
  await page.keyboard.press('Enter');
  await field(page).focus();
  await page.keyboard.press('Control+a');
  await page.keyboard.type('xyzzy');
  await expect(page.getByTestId('find-scope')).toBeVisible();
  await expect(outcome(page).getByRole('button')).toHaveCount(0);
});

test('an empty result of the filters says so, and how many there are without them', async ({ page }) => {
  await opened(page);
  await found(page, 'sensor');
  const before = await outcome(page).innerText();
  await listOf(page, 'Type');
  await page.getByRole('menuitemcheckbox', { name: 'Solution (0)' }).focus();
  await page.keyboard.press('Enter');
  await expect(outcome(page)).toContainText('No match with these filters');
  await expect(outcome(page)).toContainText('1 result without them');
  await expect(page.getByTestId('find-scope')).toHaveCount(0);
  await outcome(page).getByRole('button', { name: 'Clear filters' }).click();
  await expect(outcome(page)).toHaveText(before);
  await expect(field(page)).toBeFocused();
});

test('a filter under an element that is removed stays, says so and allows nothing, until Undo', async ({ page }) => {
  await opened(page);
  await found(page, 'G9');
  await page.keyboard.press('Enter');
  await expect.poll(() => selected(page)).toBe('G9');
  await listOf(page, 'Under');
  await expect(page.getByRole('menuitemcheckbox', { name: /^Under G9/ })).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(chosen(page)).toHaveText([/^Under G9,/]);
  await canvas(page).focus();
  await page.keyboard.press('Delete');
  await expect(chosen(page)).toHaveText([/^Under G9 \(removed\),/]);
  await expect(said(page)).toHaveText('G9 is no longer there.');
  await expect(outcome(page)).toContainText('G9 is no longer there.');
  await listOf(page, 'Under');
  await expect(page.getByRole('menuitemcheckbox', { name: 'Under G9 (removed) (0)' })).toHaveAttribute('aria-checked', 'true');
  await page.keyboard.press('Escape');
  await page.keyboard.press('Escape');
  await canvas(page).focus();
  await page.keyboard.press('Control+z');
  await expect(chosen(page)).toHaveText([/^Under G9,/]);
});

for (const language of ['en', 'ja'] as const) {
  test(`filters fit the panel in a narrow dock, and pass axe (${language})`, async ({ page }) => {
    await page.setViewportSize({ width: 900, height: 700 });
    await opened(page, `&lang=${language}`);
    await page.keyboard.press('Control+f');
    await expect(panel(page).getByRole('searchbox')).toBeFocused();
    await page.keyboard.type('brake');
    await expect(rows(page).first()).toBeVisible();
    const menu = bar(page).getByRole('button').first();
    await menu.click();
    await page.getByRole('menu').getByRole('menuitem').nth(2).hover();
    const items = page.getByRole('menuitemcheckbox');
    await expect(items.first()).toBeVisible();
    await items.first().click();
    await items.nth(1).click();
    await page.keyboard.press('Escape');
    await page.keyboard.press('Escape');
    await expect(page.getByRole('menu')).toHaveCount(0);
    expect(await panel(page).evaluate((node) => [...node.querySelectorAll('.datum-button')].filter((each) => each.scrollWidth > each.clientWidth + 1 || each.getBoundingClientRect().right > node.getBoundingClientRect().right).length)).toBe(0);
    await page.addScriptTag({ path: AXE });
    const violations = await page.evaluate(async () => {
      const run = (window as unknown as { axe: { run: (at: unknown, options: unknown) => Promise<{ violations: { id: string }[] }> } }).axe.run;
      return (await run('[data-testid="find"]', { rules: { 'label-content-name-mismatch': { enabled: false } } })).violations.map((each) => each.id);
    });
    expect(violations).toEqual([]);
  });
}

test('a term typed whole is first, opens in the Glossary, and Back closes what it opened', async ({ page }) => {
  await opened(page);
  const dock = page.locator('[data-af-panel="glossary"]');
  await expect(dock).toBeHidden();
  await found(page, 'asil');
  const before = await hook(page);
  await expect(rows(page).first()).toContainText('ASIL');
  await expect(rows(page).first()).toContainText('Term');
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('Enter');
  await expect(chosenIn(page, 'glossary')).toContainText('ASIL');
  await expect(rows(page).first()).toBeFocused();
  await expect(rows(page).first()).toHaveAttribute('aria-selected', 'true');
  await expect(said(page)).toHaveText('Opened ASIL in Glossary, 1 of 5');
  // The Glossary opens below the diagram, which keeps its centre and its size.
  const after = (await hook(page)).viewport;
  expect([after?.scale, after?.offsetX]).toEqual([before.viewport?.scale, before.viewport?.offsetX]);

  // Escape goes to where it is read.
  await page.keyboard.press('Escape');
  await expect(chosenIn(page, 'glossary')).toBeFocused();
  await panel(page).getByRole('button', { name: 'Back', exact: true }).click();
  await expect(dock).toBeHidden();
  // The diagram is where it was, though it was put back while the dock was open.
  await expect.poll(async () => Math.round(((await hook(page)).viewport?.offsetY ?? NaN) - (before.viewport?.offsetY ?? NaN))).toBe(0);
  const back = (await hook(page)).viewport;
  expect([back?.scale, Math.round(back?.offsetX ?? NaN)]).toEqual([before.viewport?.scale, Math.round(before.viewport?.offsetX ?? NaN)]);
});

test('a module opens as its diagram', async ({ page }) => {
  await opened(page);
  await found(page, 'hazard analysis');
  await expect(rows(page).first()).toContainText('Module');
  await page.keyboard.press('Enter');
  await expect.poll(() => shown(page)).toBe('pkg_hazards');
  await expect(rows(page).first()).toHaveAttribute('aria-selected', 'true');
  await expect(field(page)).toBeFocused();
});

interface Reply {
  answer: Record<string, unknown> | null;
  code: string | null;
}

const call = (page: Page, tool: string, args: Record<string, unknown> = {}) =>
  page.evaluate(([tool, args]) => window.__assuranceForgeAgents!.call('Claude Code', 's1', tool, args) as Promise<Reply>, [tool, args] as const);

test('findings and proposals are found as they are filed, and open in the Review tab with nothing previewed', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await opened(page, '&agents=fake');
  await found(page, 'aquaplaning');
  await expect(outcome(page)).toHaveText('No match');
  await expect(said(page)).toContainText('No match');
  const read = (await call(page, 'review_packet', { node: 'G9' })).answer as { packet_ref: string; packet: { passes: { id: string; guideline_ids: string[] }[] } };
  const pass = read.packet.passes[0]!;
  const filed = await call(page, 'file_finding', { packet: read.packet_ref, pass: pass.id, guideline: pass.guideline_ids[0], problem: 'It leaves out aquaplaning.' });
  expect(filed.code).toBeNull();
  const { state } = ((await call(page, 'element', { id: 'G9' })).answer as { of: { state: string } }).of;
  const proposed = await call(page, 'propose', { commands: [{ command: 'setText', element: 'G9', field: 'Statement', text: 'SG3 is met when aquaplaning.', language: 'en' }], state });
  expect(proposed.code).toBeNull();

  await expect(outcome(page)).toHaveText('2 results');
  // The last thing heard was that there is none.
  await expect(said(page)).toHaveText(/^\d results?\.$/);
  await expect(row(page, 'F1')).toContainText(/On G9 · Open[\s\S]*Finding/);
  await expect(row(page, 'P1')).toContainText(/On G9 · Undecided[\s\S]*Proposal/);
  await row(page, 'F1').click();
  await expect(chosenIn(page, 'review')).toContainText('It leaves out aquaplaning.');
  await expect.poll(() => selected(page)).toBe('G9');
  await expect(row(page, 'F1')).toBeFocused();
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('Enter');
  await expect(said(page)).toHaveText('Opened P1 in Review, 2 of 2');
  await expect(row(page, 'P1')).toHaveAttribute('aria-selected', 'true');
  await expect(page.getByText('Previewing P1')).toHaveCount(0);
});

for (const language of ['en', 'ja'] as const) {
  test(`a problem is found by a word of its message, and shown though the panel's filters hide it (${language})`, async ({ page }) => {
    await opened(page, `&lang=${language}`, 'problems-registers.sacm.xmi');
    const problems = page.locator('[data-af-panel="problems"]');
    await page.getByTestId('problem-counts').click();
    const listed = problems.getByRole('option');
    await expect(listed.first()).toBeVisible();
    const words = (await listed.first().innerText()).split('\n')[0]!.trim();
    for (const toggle of await problems.getByRole('toolbar').first().getByRole('button').all()) await toggle.click();
    await expect(listed).toHaveCount(0);
    await page.keyboard.press('Control+f');
    await page.keyboard.type(`"${words}"`);
    const first = rows(page).filter({ hasText: language === 'ja' ? '問題' : 'Problem' }).first();
    await expect(first).toBeVisible();
    await first.click();
    await expect(listed).toHaveCount(1);
    await expect(listed).toHaveAttribute('aria-selected', 'true');
    await expect(first).toBeFocused();
  });
}

test('a line and an ACP opened are what is selected, and a defeated line says so', async ({ page }) => {
  await opened(page, '', 'defeat.sacm.xmi');
  await found(page, 'G1');
  const line = rows(page).filter({ hasText: 'G1 → C1' }).filter({ hasText: 'Line' }).first();
  await expect(line).toContainText('Defeated');
  await line.click();
  await expect.poll(() => selected(page)).toMatch(/ G1 C1$/);
  const line1 = await selected(page);
  // Its module is shown first.
  const edges = () => page.evaluate(() => window.__assuranceForge!.diagram!.diagram.edges.map((edge) => `${edge.relationship} ${edge.from} ${edge.to}`));
  await expect.poll(edges).toContain(line1);
  await expect(line).toHaveAttribute('aria-selected', 'true');

  await opened(page, '', 'acps.sacm.xmi');
  // One with a text of its own: that is read in Element Properties.
  await found(page, 'ACP1');
  // Of the whole text, not of what was typed first.
  await expect(outcome(page)).toHaveText('1 result');
  await row(page, 'ACP1').click();
  await expect(page.locator('[data-af-panel="elementProperties"]')).toContainText('HAZOP');
  await expect(row(page, 'ACP1')).toHaveAttribute('aria-selected', 'true');
  // One whose claim is a goal: its line.
  await page.keyboard.press('Control+f');
  await page.keyboard.press('Control+a');
  await page.keyboard.type('ACP2');
  const second = rows(page).filter({ hasText: 'On G2' });
  await second.click();
  await expect.poll(() => selected(page)).toMatch(/ G2 Sn1$/);
  await expect(second).toHaveAttribute('aria-selected', 'true');
});

for (const width of [640, 480]) {
  test(`in a narrow window the focus goes with the panel that lies over Find (${width} px)`, async ({ page }) => {
    await page.setViewportSize({ width, height: 800 });
    await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
    await opened(page, '&agents=fake');
    const read = (await call(page, 'review_packet', { node: 'G9' })).answer as { packet_ref: string; packet: { passes: { id: string; guideline_ids: string[] }[] } };
    const pass = read.packet.passes[0]!;
    await call(page, 'file_finding', { packet: read.packet_ref, pass: pass.id, guideline: pass.guideline_ids[0], problem: 'It leaves out aquaplaning.' });
    const focusedPanel = () => page.evaluate(() => document.activeElement?.closest('[data-af-panel]')?.getAttribute('data-af-panel') ?? null);
    for (const [text, panelId] of [
      ['asil', 'glossary'],
      ['aquaplaning', 'review'],
    ] as const) {
      await page.keyboard.press('Control+f');
      await expect(field(page)).toBeFocused();
      await page.keyboard.press('Control+a');
      await page.keyboard.type(text);
      await expect(rows(page).first()).toContainText(text === 'asil' ? 'ASIL' : 'F1');
      // Said only of the whole text: an answer to a part of it is another search.
      await expect(said(page)).toContainText(/result/);
      await page.keyboard.press('ArrowDown');
      await page.keyboard.press('Enter');
      await expect.poll(focusedPanel).toBe(panelId);
      // Chosen there, which comes after the focus: before it nothing is the one opened.
      await expect(chosenIn(page, panelId)).toHaveCount(1);
      // Back in Find, the row is still the one opened.
      await page.keyboard.press('Control+f');
      await expect(field(page)).toBeFocused();
      await expect(rows(page).first()).toHaveAttribute('aria-selected', 'true');
    }
  });
}

test('Back brings back the panel that was in front, and leaves open the dock the user opened', async ({ page }) => {
  await opened(page);
  const dock = (id: string) => page.locator(`[data-af-panel="${id}"]`);
  await found(page, 'G9');
  await page.keyboard.press('Enter');
  await expect.poll(() => selected(page)).toBe('G9');
  await page.getByTestId('problem-counts').click();
  await expect(dock('problems')).toBeVisible();
  await page.keyboard.press('Control+f');
  await page.keyboard.press('Control+a');
  await page.keyboard.type('asil');
  await expect(rows(page).first()).toContainText('Term');
  await page.keyboard.press('Enter');
  await expect(dock('glossary')).toBeVisible();
  await expect(rows(page).first()).toHaveAttribute('aria-selected', 'true');
  await panel(page).getByRole('button', { name: /^Back/ }).click();
  await expect(dock('problems')).toBeVisible();
  await expect(dock('glossary')).toBeHidden();
});

test('a problem opened is the one marked, only while it is chosen there', async ({ page }) => {
  await opened(page, '', 'problems-registers.sacm.xmi');
  await found(page, 'goal');
  const problem = rows(page).filter({ hasText: 'SOTIF' });
  await problem.click();
  await expect(said(page)).toContainText('SOTIF');
  await expect(problem).toHaveAttribute('aria-selected', 'true');
  await chosenIn(page, 'problems').focus();
  await page.keyboard.press('ArrowUp');
  await expect(problem).toHaveAttribute('aria-selected', 'false');
});

test('Escape goes back to the diagram the user came from, though a term was opened before', async ({ page }) => {
  await opened(page);
  await found(page, 'asil');
  await page.keyboard.press('Enter');
  await expect(chosenIn(page, 'glossary')).toContainText('ASIL');
  await canvas(page).focus();
  await page.keyboard.press('Control+f');
  await expect(field(page)).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(canvas(page)).toBeFocused();
});

test('a word spelled wrong brings what is spelled nearly so, in a group of its own that says it', async ({ page }) => {
  await opened(page);
  await found(page, 'hydrualics');
  await expect(outcome(page)).toContainText('Not found: hydrualics');
  await expect(panel(page).getByRole('group', { name: /Similar spelling/ })).toBeVisible();
  await expect(rows(page).first()).toContainText('Similar: hydraulics');
  await expect(rows(page).first().locator('mark')).toHaveText('hydraulics');
  await expect(said(page)).toContainText('Only similar spelling');
  await page.keyboard.press('Enter');
  await expect(said(page)).toHaveText(/^Opened FG2, similar spelling, 1 of \d+$/);
});

test('nothing is like a number, a reference or a phrase', async ({ page }) => {
  await opened(page);
  for (const text of ['FR-119', '"hydrualics"']) {
    await found(page, text);
    await expect(outcome(page)).toHaveText('No match');
    await page.keyboard.press('Control+a');
    await page.keyboard.press('Delete');
    await expect(outcome(page)).toHaveText('');
  }
});

test('other forms of a word and what the glossary joins count as it, and say so', async ({ page }) => {
  await opened(page);
  await found(page, 'detecting');
  await expect(rows(page).first()).toContainText(/Other form: detect/);
  await page.keyboard.press('Control+a');
  await page.keyboard.type('failure mode and effects analysis');
  const joined = rows(page).filter({ hasText: 'Glossary: FMEA' });
  await expect(joined.first()).toBeVisible();
  await expect(joined.first().locator('mark').filter({ hasText: 'FMEA' }).first()).toBeVisible();
});

const connectionsOf = (page: Page, id: string) => page.getByRole('button', { name: `Connections of ${id}`, exact: true });
/** Those of the menus open, not of the menu bar. */
const items = (page: Page) => page.locator('[data-kind="menu"]').getByRole('menuitem');
const item = (page: Page, name: RegExp) => page.locator('[data-kind="menu"]').getByRole('menuitem', { name });

test('by keys alone, a connection is followed from its result, then another, and Back returns to the result', async ({ page }) => {
  await opened(page);
  await page.locator('.af-canvas-host').focus();
  const started = await selected(page);
  await found(page, 'G6');
  await page.keyboard.press('Enter');
  await expect.poll(async () => (await hook(page)).selected).not.toBe(started);
  const g6 = await selected(page);
  const listed = await rows(page).allTextContents();
  await page.keyboard.press('ArrowDown');
  await expect(row(page, 'G6')).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(connectionsOf(page, 'G6')).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(items(page)).toHaveText([/^Challenged by \(1\)/, /^Supports \(1\)/, /^Supported by \(1\)/]);
  await page.keyboard.press('ArrowRight');
  // The counter goal is defeated, and says so.
  await expect(item(page, /^CG1 /)).toBeFocused();
  await expect(item(page, /^CG1 /)).toHaveAccessibleDescription(/Defeated/);
  await page.keyboard.press('Enter');
  await expect.poll(() => selected(page)).not.toBe(g6);
  await expect(said(page)).toHaveText('Opened CG1, from G6');
  await expect(connectionsOf(page, 'G6')).toBeFocused();
  // The list is as it was, its result still marked: it is where the reader is.
  await expect(row(page, 'G6')).toHaveAttribute('aria-selected', 'true');
  expect(await rows(page).allTextContents()).toEqual(listed);

  await page.keyboard.press('Enter');
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('ArrowRight');
  await expect(item(page, /^S1 /)).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(said(page)).toHaveText('Opened S1, from G6');
  const back = panel(page).getByRole('button', { name: 'Back to G6' });
  await back.click();
  await expect.poll(() => selected(page)).toBe(g6);
  await expect(said(page)).toHaveText('Back at G6');
  await panel(page).getByRole('button', { name: /^Back/ }).click();
  await expect.poll(() => selected(page)).toBe(started);
  await expect(panel(page).getByRole('button', { name: /^Back/ })).toHaveAttribute('aria-disabled', 'true');
});

test('F3 goes on from the result a connection was followed from, and that is no place to come back to', async ({ page }) => {
  await opened(page);
  await found(page, 'sensor failure');
  await page.keyboard.press('Enter');
  const first = rows(page).nth(0);
  await expect(first).toHaveAttribute('aria-selected', 'true');
  const id = await first.locator('.af-find-id').textContent();
  await panel(page).getByRole('button', { name: `Connections of ${id}`, exact: true }).click();
  await item(page, /^In context of/).hover();
  await item(page, /^G1 /).click();
  await expect(said(page)).toHaveText(`Opened G1, from ${id}`);
  await page.keyboard.press('F3');
  await expect(said(page)).toHaveText(/, 2 of 26$/);
  await expect(rows(page).nth(1)).toHaveAttribute('aria-selected', 'true');
  await expect(panel(page).getByRole('button', { name: `Back to ${id}`, exact: true })).toHaveCount(0);
});

test('the pointer opens the connections of a row without opening the row, and a term has none', async ({ page }) => {
  await opened(page);
  await found(page, 'hazard');
  const before = await selected(page);
  await row(page, 'HG1').first().hover();
  // Another module repeats it: each says which it is.
  await panel(page).getByRole('button', { name: /^Connections of HG1 in / }).first().click();
  await expect(item(page, /^Supports \(1\)/)).toBeVisible();
  expect(await selected(page)).toBe(before);
  await page.keyboard.press('Escape');
  await expect(items(page)).toHaveCount(0);
  const other = rows(page).filter({ hasText: /Module/ }).first();
  await other.hover();
  await expect(panel(page).locator('.datum-list-row-action:visible')).toHaveCount(0);
});

test('a document cited opens in the Evidence tab, and what else cites it is an element away', async ({ page }) => {
  await opened(page);
  await found(page, 'Sn2');
  await page.keyboard.press('Enter');
  await connectionsOf(page, 'Sn2').click();
  await item(page, /^Cites \(1\)/).hover();
  await expect(item(page, /^Track test report TT-12$/)).toHaveAccessibleDescription('Version 3 · 2026-10-02');
  await item(page, /Track test report TT-12/).click();
  await expect(chosenIn(page, 'evidence')).toContainText('Sn2');
  await expect(said(page)).toHaveText('Opened what Sn2 cites, in Evidence');
  await connectionsOf(page, 'Sn2').click();
  await item(page, /^Cites the same document \(2\)/).hover();
  await item(page, /^Sn7 /).click();
  await expect(said(page)).toHaveText('Opened Sn7, from Sn2');
});

test('an away goal leads to the goal it repeats, in its module, and Back to where it was', async ({ page }) => {
  await opened(page);
  await found(page, 'HG1');
  const away = rows(page).filter({ hasText: 'Under S1' }).first();
  await away.click();
  await expect(away).toHaveAttribute('aria-selected', 'true');
  const at = await shown(page);
  await panel(page).locator('.datum-list-row-action:visible').first().click();
  await item(page, /^Cites \(1\)/).hover();
  await expect(item(page, /^HG1/)).toHaveAccessibleDescription('Hazard analysis');
  // The row stays marked while the other module's diagram is on its way: its menu's button would go, and the focus with it.
  await away.evaluate((node) => {
    const seen: string[] = [];
    Object.assign(window, { marks: seen });
    new MutationObserver(() => seen.push(node.getAttribute('aria-selected') ?? '')).observe(node, { attributeFilter: ['aria-selected'] });
  });
  await item(page, /^HG1/).click();
  await expect.poll(() => shown(page)).not.toBe(at);
  await expect(away).toHaveAttribute('aria-selected', 'true');
  expect(await page.evaluate(() => (window as unknown as { marks: string[] }).marks)).toEqual([]);
  await expect(said(page)).toHaveText('Opened HG1 in Hazard analysis, from HG1');
  await panel(page).getByRole('button', { name: 'Back to HG1 in Braking function', exact: true }).click();
  await expect.poll(() => shown(page)).toBe(at);
  await expect(said(page)).toHaveText('Back at HG1 in Braking function');
});

test('a connection removed by an edit is no longer offered', async ({ page }) => {
  await opened(page);
  await found(page, 'G6');
  await page.keyboard.press('Enter');
  await connectionsOf(page, 'G6').click();
  await item(page, /^Challenged by/).hover();
  await item(page, /^CG1 /).click();
  await expect(said(page)).toHaveText('Opened CG1, from G6');
  await canvas(page).focus();
  await page.keyboard.press('Delete');
  const dialog = page.getByRole('alertdialog').or(page.getByRole('dialog'));
  if (await dialog.isVisible().catch(() => false)) await dialog.getByRole('button', { name: /^Remove/ }).click();
  await row(page, 'G6').hover();
  await connectionsOf(page, 'G6').first().click();
  await expect(item(page, /^Supports \(1\)/)).toBeVisible();
  await expect(item(page, /^Challenged by/)).toHaveCount(0);
});

test('what is found is marked on the diagram while the panel is seen, in every module, and said of its element', async ({ page }) => {
  await opened(page);
  const marks = async () => (await hook(page)).found ?? null;
  expect(await marks()).toBeNull();
  await found(page, 'sensor failure');
  // Only in part: no element has both words.
  await expect.poll(async () => (await marks())?.whole).toEqual([]);
  const part = (await marks())!.part;
  expect(part.length).toBeGreaterThan(10);
  await page.keyboard.press('Control+a');
  await page.keyboard.type('G4');
  await expect.poll(async () => (await marks())?.whole).toContain('G4');
  await page.keyboard.press('Enter');
  await expect.poll(() => selected(page)).toBe('G4');
  expect((await marks())?.whole).toContain('G4');
  await expect(canvas(page).locator('[role="treeitem"][data-key^="G4"]').first()).toHaveAccessibleName(/, found$/);

  // With the panel hidden, or nothing looked for, no mark is left with nothing that explains it.
  await page.getByRole('button', { name: 'Hide find' }).click();
  await expect.poll(marks).toBeNull();
  await page.keyboard.press('Control+f');
  await expect.poll(async () => (await marks())?.whole).toContain('G4');
  await page.keyboard.press('Control+a');
  await page.keyboard.press('Delete');
  await expect.poll(marks).toBeNull();
});

test('a module and an ACP found are said to be, where the diagram has them', async ({ page }) => {
  await opened(page);
  await found(page, 'hazard analysis');
  await canvas(page).focus();
  await expect(canvas(page).getByRole('treeitem', { name: /Hazard analysis.*, found$/ }).first()).toBeAttached();

  await opened(page, '', 'acps.sacm.xmi');
  await found(page, 'ACP1');
  await expect(outcome(page)).toHaveText('1 result');
  await page.keyboard.press('Enter');
  await expect(page.locator('[data-af-panel="elementProperties"]')).toContainText('HAZOP');
  // The line it is on, from the Strategy below.
  await row(page, 'ACP1').click();
  await page.keyboard.press('Escape');
  await expect(canvas(page)).toBeFocused();
  await page.keyboard.press('Home');
  for (let step = 0; step < 20 && !(await hook(page)).active?.startsWith('S1'); step += 1) await page.keyboard.press('ArrowDown');
  await page.keyboard.press('Alt+ArrowUp');
  await expect(canvas(page).locator('[data-line]')).toHaveAccessibleName(/ACP1 found/);
});
