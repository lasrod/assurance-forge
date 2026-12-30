// The Find panel (#1918, step 3 of docs/roadmap/find.md): what is typed is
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
const row = (page: Page, id: string) => rows(page).filter({ hasText: new RegExp(`^${id}\\b`) });
const outcome = (page: Page) => page.getByTestId('find-outcome');
const said = (page: Page) => page.getByTestId('find-said');
const canvas = (page: Page) => page.locator('.af-canvas-host');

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
  await expect(outcome(page)).toHaveText(/21 results\s*No element has all the words\./);
  await expect(rows(page).first()).toContainText('C3');
  await expect(rows(page).first()).toContainText('Lacks: failure');
  await expect(rows(page).first()).toContainText('Under G1');
  await expect(rows(page).first().locator('mark')).toHaveText('sensor');
  await expect(said(page)).toHaveText('21 results. No element has all the words.');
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
  await opened(page);
  await found(page, 'sensor failure');
  await page.keyboard.press('Enter');
  await expect.poll(() => selected(page)).toBe('C3');
  await page.keyboard.press('Escape');
  await expect(canvas(page)).toBeFocused();
  await page.keyboard.press('F3');
  await expect(said(page)).toHaveText('2 of 21');
  await expect.poll(() => selected(page)).toBe('A1');
  await expect(canvas(page)).toBeFocused();
  await page.keyboard.press('Shift+F3');
  await expect(said(page)).toHaveText('1 of 21');
  await page.keyboard.press('Shift+F3');
  await expect(said(page)).toHaveText('First result');
  for (let place = 2; place <= 21; place += 1) {
    await page.keyboard.press('F3');
    await expect(said(page)).toHaveText(`${place} of 21`);
  }
  await page.keyboard.press('F3');
  await expect(said(page)).toHaveText('Last result');
});

test('Back returns to the places the user chose, not to the results between them', async ({ page }) => {
  await opened(page);
  // From the modules' view, to a result and on to another.
  const before = await hook(page);
  expect(before.diagram?.architecture).toBe(true);
  await found(page, 'failure');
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
  await found(page, 'failure');
  await page.keyboard.press('Escape');
  await expect(from).toBeFocused();
  await page.keyboard.press('Control+f');
  await expect(field(page)).toHaveValue('failure');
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
  await found(page, 'failure');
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
  await expect(said(page)).toHaveText('Opened A1, 2 of 21');
});

test('what was found is readable in forced colours, whichever theme the application has', async ({ page, browserName }) => {
  test.skip(browserName !== 'chromium', 'forced colours are emulated in Chromium');
  for (const [scheme, theme] of [['dark', 'light'], ['light', 'dark']] as const) {
    await page.emulateMedia({ forcedColors: 'active', colorScheme: scheme });
    await opened(page, `&theme=${theme}`);
    await found(page, 'sensor failure');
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
