// The Review tab (milestone 4, step 1, G4; FI5, FI9 to FI12): every finding
// listed, chosen to select its node and shown whole; resolved with a note,
// reopened, edited, said to still apply after its node changed, removed;
// opened from the Problems panel; the reviewer's name kept; and the question
// before findings are lost.

import { expect, test, type Page } from '@playwright/test';
import { toggletipSaid } from './patterns';
import { copies } from './recovery-copies';

const SAMPLE = 'prechecks.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const panel = (page: Page) => page.getByTestId('review-panel');
const rows = (page: Page) => panel(page).getByRole('listbox', { name: 'Review' }).getByRole('option');
const detail = (page: Page) => page.getByTestId('review-finding');

async function opened(page: Page, query = '&lang=en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

async function select(page: Page, name: RegExp, id: string) {
  await page.getByRole('tree', { name: /Argument Navigator|論証ナビゲーター/ }).getByRole('treeitem', { name }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
}

/** Files a finding on the node selected, citing `guideline`, from Element Properties. */
async function file(page: Page, guideline: string, problem: string) {
  await page.getByTestId('element-review').getByTestId('element-review-file').click();
  await page.getByRole('dialog').getByRole('checkbox', { name: new RegExp(`^${guideline.replace('.', '\\.')} `) }).check();
  await page.getByTestId('finding-problem').fill(problem);
  await page.getByTestId('finding-file').click();
  await expect(page.getByRole('dialog')).toHaveCount(0);
}

async function reviewTab(page: Page) {
  // A button while the dock is closed, a tab once it is open.
  const name = /^Review( \(\d+\))?$/;
  await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
  await expect(panel(page)).toBeVisible();
}

/** Sets the user's name for reviews in Edit ▸ Your name for reviews… (RT10). */
async function setName(page: Page, name: string) {
  await page.getByRole('menuitem', { name: 'Edit', exact: true }).click();
  await page.getByRole('menu', { name: 'Edit' }).getByRole('menuitem', { name: 'Your name for reviews…' }).click();
  const dialog = page.getByRole('dialog', { name: 'Your name for reviews' });
  await dialog.getByTestId('reviewer-name').fill(name);
  await dialog.getByTestId('reviewer-name-save').click();
  await expect(dialog).toHaveCount(0);
}

/** Turns an option of the Review tab's View menu on or off. */
async function viewOption(page: Page, name: RegExp) {
  await page.getByTestId('review-view').click();
  await page.getByRole('menuitemcheckbox', { name }).click();
  if (await page.getByRole('menu').isVisible()) await page.keyboard.press('Escape');
  await expect(page.getByRole('menu')).toHaveCount(0);
}

test('the tab lists the findings by node, under the reviewer’s name, and choosing one selects its node', async ({ page }) => {
  await opened(page);
  await reviewTab(page);
  await expect(panel(page)).toContainText('Nothing to review yet.');
  await setName(page, 'Ana');
  await select(page, /\bG3$/, 'G3');
  await file(page, 'CL.1', 'Vague.\nAnd unbounded.');
  await select(page, /\bG2$/, 'G2');
  await file(page, 'CL.2', 'Two claims in one.');
  await reviewTab(page);
  await expect(page.getByRole('tab', { name: 'Review (2)' })).toBeVisible();
  // In the argument's order: G2 is above G3.
  await expect(rows(page)).toHaveCount(2);
  // Named by its id, as people refer to it, then its summary (#1104); the summary alone is shown.
  await expect(rows(page).first()).toHaveAccessibleName('F2: Two claims in one.');
  await expect(rows(page).first().locator('.datum-list-item-label')).toHaveText(/^F2: Two claims in one\.$/);
  // The id is heard, not shown: drawn in no room, and within its row, so that it scrolls with it, never past the list (#1104).
  const heard = rows(page).first().getByText('F2:', { exact: true });
  expect((await heard.boundingBox())?.width ?? 0).toBeLessThanOrEqual(1);
  expect(await heard.evaluate((span) => (span as HTMLElement).offsetParent?.hasAttribute('data-row-key') ?? false)).toBe(true);
  // Found by its id, as speech input says it.
  await expect(panel(page).getByRole('option', { name: /^F2\b/ })).toHaveCount(1);
  // Said once: its marks, its description, start after it, while they show it (#1117).
  await expect(rows(page).first()).toHaveAccessibleDescription(/^CL\.2$/);
  await expect(rows(page).first().locator('.datum-list-item-description')).toHaveText('F2 · CL.2');
  await expect(panel(page).getByRole('listbox', { name: 'Review' }).getByRole('group').first()).toHaveAccessibleName('Goal G2');
  await rows(page).nth(1).click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
  await expect(detail(page)).toContainText('F1 on Goal G3');
  await expect(page.getByTestId('review-finding-problem')).toHaveText('Vague.\nAnd unbounded.');
  await expect(detail(page)).toContainText('Filed by Ana');
  // By guideline: CL.1 first.
  await page.getByTestId('review-view').click();
  await page.getByRole('menuitemradio', { name: 'By guideline' }).click();
  await expect(rows(page).first()).toContainText('F1');
  // The name is kept for the next visit; the findings come back from the
  // recovery copy, offered first.
  await expect.poll(() => copies(page)).toEqual([SAMPLE]);
  await page.reload();
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await page.getByTestId('recovery-restore').click();
  await select(page, /\bG3$/, 'G3');
  await page.getByTestId('element-review-file').click();
  await expect(page.getByRole('dialog').getByTestId('recorded-as')).toHaveText('Recorded as Ana. Change');
});

test('resolved with a note, hidden until asked for, and reopened; edited through the dialog', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3$/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  await reviewTab(page);
  await rows(page).first().click();
  await page.getByTestId('review-resolve-start').click();
  await page.getByTestId('review-resolve-note').fill('Reworded with a measure.');
  await page.getByTestId('review-resolve').click();
  await expect(rows(page)).toHaveCount(0);
  await expect(page.getByTestId('problem-counts')).toHaveText(/^0 errors, 0 warnings/);
  await viewOption(page, /^(Show done|完了も表示)/);
  await rows(page).first().click();
  await expect(page.getByTestId('review-finding-resolved')).toContainText('Reworded with a measure.');
  await page.getByTestId('review-reopen').click();
  await expect(page.getByTestId('problem-counts')).toHaveText('0 errors, 1 warning');

  await page.getByTestId('review-more').click();
  await page.getByRole('menuitem', { name: 'Edit…' }).click();
  await expect(page.getByRole('dialog')).toContainText('Edit F1 on Goal G3');
  await expect(page.getByTestId('finding-problem')).toHaveValue('Vague.');
  await page.getByTestId('finding-problem').fill('Vague: mitigated by how much?');
  await page.getByTestId('finding-file').click();
  await expect(page.getByTestId('review-finding-problem')).toHaveText('Vague: mitigated by how much?');
});

test('your name for reviews says where it is used, and each place it is recorded says it and changes it (RT10)', async ({ page }) => {
  await opened(page);
  await reviewTab(page);
  // No longer in the tab's bar.
  await expect(panel(page)).not.toContainText('Reviewing as');
  await page.getByRole('menuitem', { name: 'Edit', exact: true }).click();
  await page.getByRole('menu', { name: 'Edit' }).getByRole('menuitem', { name: 'Your name for reviews…' }).click();
  const dialog = page.getByRole('dialog', { name: 'Your name for reviews' });
  // Where it is used: behind a (?) by the field, not under it (DRv1, DRv2).
  const where = dialog.getByTestId('reviewer-name-where');
  await expect(dialog).not.toContainText('sign-in');
  await expect(dialog.locator('.datum-meta')).toHaveCount(0);
  await where.getByRole('button', { name: 'About the name' }).click();
  await expect(await toggletipSaid(where)).toHaveText('Written in the review with what you file and decide.');
  // The first Escape closes the tip, the next the dialog.
  await page.keyboard.press('Escape');
  await expect(dialog).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(dialog).toHaveCount(0);

  // Filing says no name is recorded, and Change sets one over the dialog.
  await select(page, /\bG3$/, 'G3');
  await page.getByTestId('element-review-file').click();
  const filing = page.getByRole('dialog', { name: /^File a finding/ });
  await expect(filing.getByTestId('recorded-as')).toHaveText('Recorded with no name. Change');
  await filing.getByTestId('recorded-as-change').click();
  await dialog.getByTestId('reviewer-name').fill('Ana');
  await dialog.getByTestId('reviewer-name').press('Enter');
  await expect(dialog).toHaveCount(0);
  await expect(filing.getByTestId('recorded-as')).toHaveText('Recorded as Ana. Change');
  await filing.getByRole('checkbox', { name: /^CL\.1 / }).check();
  await page.getByTestId('finding-problem').fill('Vague.');
  await page.getByTestId('finding-file').click();
  await expect(filing).toHaveCount(0);

  // Resolving says it too, at the top of the finding's detail.
  await reviewTab(page);
  await rows(page).first().click();
  await expect(detail(page)).toContainText('Filed by Ana');
  await page.getByTestId('review-resolve-start').click();
  await expect(detail(page).getByTestId('recorded-as')).toHaveText('Recorded as Ana. Change');
  await page.getByTestId('review-resolve').click();
  await viewOption(page, /^Show done/);
  await rows(page).first().click();
  await expect(page.getByTestId('review-finding-resolved')).toContainText('Resolved by Ana');
});

test('a finding whose node changed is stale until it still applies; one filed by mistake is removed', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3$/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  const statement = page.getByTestId('element-statement');
  await statement.fill('Unintended braking is detected within 50 ms.');
  await page.locator('canvas.af-canvas').focus();
  await expect.poll(async () => (await hook(page)).revision).toBe(2);
  await expect(page.getByTestId('element-finding-status')).toBeVisible();
  await reviewTab(page);
  await rows(page).first().click();
  await expect(rows(page).first()).toContainText('element changed since');
  await expect(page.getByTestId('review-finding-stale')).toContainText('Unintended braking is mitigated.');
  // What Still applies does is said once it is done (RV5), not in a tooltip before.
  await expect(page.getByTestId('review-confirm')).not.toHaveAttribute('title');
  await page.getByTestId('review-confirm').click();
  await expect(page.getByTestId('status')).toHaveText('F1 still applies.');
  await expect(page.getByTestId('review-finding-stale')).toHaveCount(0);
  await expect(rows(page).first()).not.toContainText('element changed since');

  await page.getByTestId('review-more').click();
  await page.getByRole('menuitem', { name: 'Remove…' }).click();
  await page.getByTestId('review-remove-confirm').click();
  await expect(panel(page)).toContainText('Nothing to review yet.');
  // Only that: how to file one is Element Properties' to show (RV2).
  await expect(panel(page)).not.toContainText('Select an element');
});

test('a finding resolved or removed by keyboard, or either cancelled, leaves focus on what is still there (#1043)', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3$/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  await select(page, /\bG2$/, 'G2');
  await file(page, 'CL.2', 'Two claims in one.');
  await reviewTab(page);
  await rows(page).first().click();
  const focusedTag = () => page.evaluate(() => document.activeElement?.tagName);

  // Remove…, cancelled: back on More, which opened it.
  const more = page.getByTestId('review-more');
  await more.click();
  await page.getByRole('menuitem', { name: 'Remove…' }).click();
  // Asked, from its Cancel.
  await expect(page.getByTestId('review-detail').getByRole('button', { name: 'Cancel' })).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(page.getByTestId('review-remove-confirm')).toHaveCount(0);
  await expect(more).toBeFocused();
  // Removed: on the row left in the list.
  await more.click();
  await page.getByRole('menuitem', { name: 'Remove…' }).click();
  await page.getByTestId('review-remove-confirm').focus();
  await page.keyboard.press('Enter');
  await expect(rows(page)).toHaveCount(1);
  await expect(rows(page).first()).toBeFocused();
  expect(await focusedTag()).not.toBe('BODY');

  // Resolve…, cancelled: back on Resolve….
  await rows(page).first().click();
  const start = page.getByTestId('review-resolve-start');
  await start.focus();
  await page.keyboard.press('Enter');
  const note = page.getByTestId('review-resolve-note');
  await expect(note).toBeFocused();
  await page.getByTestId('review-detail').getByRole('button', { name: 'Cancel' }).focus();
  await page.keyboard.press('Enter');
  await expect(note).toHaveCount(0);
  await expect(start).toBeFocused();
  // Resolved with Enter: on the finding's heading.
  await page.keyboard.press('Enter');
  await note.fill('Reworded with a measure.');
  await note.press('Enter');
  await expect(note).toHaveCount(0);
  await expect(detail(page).locator('h3')).toBeFocused();
  expect(await focusedTag()).not.toBe('BODY');
});

test('while only the detail is shown, a finding removed by keyboard shows the list, with focus on the row now in its place (#1043, #1054)', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3$/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  await select(page, /\bG2$/, 'G2');
  await file(page, 'CL.2', 'Two claims in one.');
  await page.setViewportSize({ width: 820, height: 900 });
  await reviewTab(page);
  await rows(page).first().click();
  await page.keyboard.press('Enter');
  await expect(panel(page)).toHaveAttribute('data-pane', 'detail');
  await page.getByTestId('review-more').click();
  await page.getByRole('menuitem', { name: 'Remove…' }).click();
  await page.getByTestId('review-remove-confirm').focus();
  await page.keyboard.press('Enter');
  await expect(page.getByTestId('review-remove-confirm')).toHaveCount(0);
  // The detail of what is gone has nothing to show: the list, on the row now where it was.
  await expect(panel(page)).toHaveAttribute('data-pane', 'list');
  await expect(rows(page)).toHaveCount(1);
  await expect(rows(page).first()).toBeFocused();
  await expect(rows(page).first()).toHaveAttribute('aria-selected', 'true');
  await expect(page.getByTestId('status')).toHaveText('Finding F2 removed.');
});

/** Files F1 on G3, then F2 and F3 on G2: by element, the list is F2, F3, F1. */
async function threeFindings(page: Page) {
  await opened(page);
  await select(page, /\bG3$/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  await select(page, /\bG2$/, 'G2');
  await file(page, 'CL.2', 'Two claims in one.');
  await file(page, 'CL.1', 'Unbounded.');
  await reviewTab(page);
  await expect(rows(page)).toHaveCount(3);
  await expect(rows(page).nth(0)).toHaveAccessibleName(/^F2: /);
  await expect(rows(page).nth(1)).toHaveAccessibleName(/^F3: /);
  await expect(rows(page).nth(2)).toHaveAccessibleName(/^F1: /);
}

test('a finding removed from the middle of the list leaves focus on the row now in its place, and says it was removed (#1054)', async ({ page }) => {
  await threeFindings(page);
  await rows(page).nth(0).click();
  await page.getByTestId('review-more').click();
  await page.getByRole('menuitem', { name: 'Remove…' }).click();
  await page.getByTestId('review-remove-confirm').focus();
  await page.keyboard.press('Enter');
  await expect(rows(page)).toHaveCount(2);
  // F3, next in F2's group, is where F2 was: focused and chosen, its detail shown.
  await expect(rows(page).nth(0)).toHaveAccessibleName(/^F3: /);
  await expect(rows(page).nth(0)).toBeFocused();
  await expect(rows(page).nth(0)).toHaveAttribute('aria-selected', 'true');
  await expect(detail(page)).toContainText('F3 on Goal G2');
  await expect(page.getByTestId('status')).toHaveText('Finding F2 removed.');
  // The keyboard goes on from there.
  await page.keyboard.press('ArrowDown');
  await expect(rows(page).nth(1)).toBeFocused();
  await expect(detail(page)).toContainText('F1 on Goal G3');
});

test('while only one pane is shown, Enter shows the detail with focus on its heading, and Escape or Back the list with focus on the row (#1054)', async ({ page }) => {
  await threeFindings(page);
  await page.setViewportSize({ width: 820, height: 900 });
  await rows(page).nth(1).click();
  await page.keyboard.press('Enter');
  await expect(panel(page)).toHaveAttribute('data-pane', 'detail');
  await expect(detail(page).locator('h3')).toBeFocused();
  await expect(detail(page).locator('h3')).toContainText('F3 on Goal G2');
  // Escape: back on the row chosen.
  await page.keyboard.press('Escape');
  await expect(panel(page)).toHaveAttribute('data-pane', 'list');
  await expect(rows(page).nth(1)).toBeFocused();
  // Back, by keyboard: the same.
  await page.keyboard.press('Enter');
  await expect(detail(page).locator('h3')).toBeFocused();
  await page.getByTestId('review-detail').getByRole('button', { name: 'Back to the list' }).focus();
  await page.keyboard.press('Enter');
  await expect(panel(page)).toHaveAttribute('data-pane', 'list');
  await expect(rows(page).nth(1)).toBeFocused();
});

test('Escape cancels what a finding’s detail asks, leaving focus on what opened it (#1054)', async ({ page }) => {
  await threeFindings(page);
  await page.setViewportSize({ width: 820, height: 900 });
  await rows(page).nth(0).click();
  await page.keyboard.press('Enter');
  const start = page.getByTestId('review-resolve-start');
  await start.focus();
  await page.keyboard.press('Enter');
  const note = page.getByTestId('review-resolve-note');
  await expect(note).toBeFocused();
  await note.fill('Half written.');
  // An input method's Escape, composing, drops what it has not converted: the ask stays, with the note.
  await note.dispatchEvent('keydown', { key: 'Escape', isComposing: true, bubbles: true, cancelable: true });
  await note.dispatchEvent('keydown', { key: 'Escape', keyCode: 229, bubbles: true, cancelable: true });
  await expect(note).toHaveValue('Half written.');
  // From the field: cancelled, and the detail stays shown.
  await page.keyboard.press('Escape');
  await expect(note).toHaveCount(0);
  await expect(start).toBeFocused();
  await expect(panel(page)).toHaveAttribute('data-pane', 'detail');
  // Remove…, from its Cancel: back on More.
  const more = page.getByTestId('review-more');
  await more.click();
  await page.getByRole('menuitem', { name: 'Remove…' }).click();
  await expect(page.getByTestId('review-remove-confirm')).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(page.getByTestId('review-remove-confirm')).toHaveCount(0);
  await expect(more).toBeFocused();
  await expect(panel(page)).toHaveAttribute('data-pane', 'detail');
  // Nothing was removed.
  await expect(detail(page).locator('h3')).toContainText('F2 on Goal G2');
});

test('the last finding removed while only the detail is shown leaves focus in the tab’s bar, not the page (#1054)', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3$/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  await page.setViewportSize({ width: 820, height: 900 });
  await reviewTab(page);
  await rows(page).first().click();
  await page.keyboard.press('Enter');
  await expect(panel(page)).toHaveAttribute('data-pane', 'detail');
  await page.getByTestId('review-more').click();
  await page.getByRole('menuitem', { name: 'Remove…' }).click();
  await page.getByTestId('review-remove-confirm').focus();
  await page.keyboard.press('Enter');
  await expect(panel(page)).toContainText('Nothing to review yet.');
  await expect(page.getByTestId('status')).toHaveText('Finding F1 removed.');
  // On the filter chosen, in the bar that is still there.
  await expect(panel(page).getByRole('radio', { name: /^All/ })).toBeFocused();
});

test('Enter on a row focused but not yet chosen chooses it and shows its detail (#1054)', async ({ page }) => {
  await threeFindings(page);
  await page.setViewportSize({ width: 820, height: 900 });
  // Nothing chosen: Tab reaches the first row, the list's stop.
  await rows(page).first().focus();
  await expect(rows(page).first()).toHaveAttribute('aria-selected', 'false');
  await page.keyboard.press('Enter');
  await expect(panel(page)).toHaveAttribute('data-pane', 'detail');
  await expect(detail(page).locator('h3')).toBeFocused();
  await expect(detail(page).locator('h3')).toContainText('F2 on Goal G2');
});

test('while only the detail is shown, Escape on its actions, or Back clicked, shows the list with focus on the row (#1054)', async ({ page }) => {
  await threeFindings(page);
  await page.setViewportSize({ width: 820, height: 900 });
  await rows(page).nth(1).click();
  await page.keyboard.press('Enter');
  await page.getByTestId('review-resolve-start').focus();
  await page.keyboard.press('Escape');
  await expect(panel(page)).toHaveAttribute('data-pane', 'list');
  await expect(rows(page).nth(1)).toBeFocused();
  // Back by the mouse, which focuses nothing in WebKit.
  await page.keyboard.press('Enter');
  await expect(detail(page).locator('h3')).toBeFocused();
  await page.getByTestId('review-detail').getByRole('button', { name: 'Back to the list' }).click();
  await expect(panel(page)).toHaveAttribute('data-pane', 'list');
  await expect(rows(page).nth(1)).toBeFocused();
});

test('the dock made one pane by a resize shows the pane that holds focus, which keeps it (#1102)', async ({ page }) => {
  await threeFindings(page);
  // Wide: both panes. Focus in the detail, on the node it is on.
  await rows(page).nth(1).click();
  const node = page.getByTestId('review-finding-node');
  await node.focus();
  await expect(node).toBeFocused();
  // Narrowed to one pane: the detail, which holds focus, is the one shown.
  await page.setViewportSize({ width: 820, height: 900 });
  await expect(panel(page)).toHaveAttribute('data-pane', 'detail');
  await expect(node).toBeFocused();
  await expect(page.getByTestId('review-detail').getByRole('button', { name: 'Back to the list' })).toBeVisible();
  // Escape in a wide dock names the list, unseen, while focus stays in the detail.
  await page.setViewportSize({ width: 1280, height: 900 });
  await node.focus();
  await page.keyboard.press('Escape');
  await expect(panel(page)).toHaveAttribute('data-pane', 'list');
  await expect(node).toBeFocused();
  await page.setViewportSize({ width: 820, height: 900 });
  await expect(panel(page)).toHaveAttribute('data-pane', 'detail');
  await expect(node).toBeFocused();
  // And the list, when it holds focus while the detail is named.
  await page.setViewportSize({ width: 1280, height: 900 });
  await rows(page).nth(1).focus();
  await page.keyboard.press('Enter');
  await expect(panel(page)).toHaveAttribute('data-pane', 'detail');
  await expect(rows(page).nth(1)).toBeFocused();
  await page.setViewportSize({ width: 820, height: 900 });
  await expect(panel(page)).toHaveAttribute('data-pane', 'list');
  await expect(rows(page).nth(1)).toBeFocused();
});

test('the dock made one pane by a resize keeps focus too when the tab was opened before its findings (#1102)', async ({ page }) => {
  await opened(page);
  await reviewTab(page);
  await expect(panel(page)).toContainText('Nothing to review yet.');
  await select(page, /\bG3$/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  await select(page, /\bG2$/, 'G2');
  await file(page, 'CL.2', 'Two claims in one.');
  await reviewTab(page);
  await rows(page).nth(1).click();
  const node = page.getByTestId('review-finding-node');
  await node.focus();
  await page.keyboard.press('Escape');
  await expect(panel(page)).toHaveAttribute('data-pane', 'list');
  await page.setViewportSize({ width: 820, height: 900 });
  await expect(panel(page)).toHaveAttribute('data-pane', 'detail');
  await expect(node).toBeFocused();
});

test('a resize does not take focus back into the tab once the user has clicked away (#1102)', async ({ page }) => {
  await threeFindings(page);
  await rows(page).nth(1).click();
  const node = page.getByTestId('review-finding-node');
  await node.focus();
  await page.keyboard.press('Escape');
  await expect(panel(page)).toHaveAttribute('data-pane', 'list');
  // A click on words, which takes focus to the page.
  await page.getByTestId('element-sccg-profile').click();
  await expect(node).not.toBeFocused();
  await page.setViewportSize({ width: 820, height: 900 });
  await expect(panel(page)).toHaveAttribute('data-pane', 'list');
  await expect(node).not.toBeFocused();
});

test('the focus ring on the detail heading’s node link stays clear of the word before it (#1120)', async ({ page }) => {
  await threeFindings(page);
  await rows(page).nth(1).click();
  const node = page.getByTestId('review-finding-node');
  // By the keyboard, so that the ring is drawn (:focus-visible).
  await node.focus();
  await page.keyboard.press('Shift+Tab');
  await page.keyboard.press('Tab');
  await expect(node).toBeFocused();
  const { ring, before } = await node.evaluate((link) => {
    const style = getComputedStyle(link);
    const outside = parseFloat(style.outlineOffset) + parseFloat(style.outlineWidth);
    // The right edge of the last letter before the link: "on" of "F3 on Goal G2".
    let right = -Infinity;
    const walker = document.createTreeWalker(link.closest('h3')!, NodeFilter.SHOW_TEXT);
    for (let text = walker.nextNode(); text && !link.contains(text); text = walker.nextNode()) {
      const at = text.textContent!.trimEnd().length;
      if (at === 0) continue;
      const range = document.createRange();
      range.setStart(text, at - 1);
      range.setEnd(text, at);
      right = Math.max(right, range.getBoundingClientRect().right);
    }
    return { ring: link.getBoundingClientRect().left - Math.max(0, outside), before: right };
  });
  expect(ring).toBeGreaterThanOrEqual(before + 1);
});

test('a resize to the compact layout keeps the Review tab chosen and focus on the row that held it (#1118)', async ({ page }) => {
  await threeFindings(page);
  await rows(page).nth(1).click();
  await expect(rows(page).nth(1)).toBeFocused();
  // 640×450, 1280 at 200%: every panel in one dock, Element Properties' tab chosen until now.
  await page.setViewportSize({ width: 640, height: 450 });
  // Settled: focus a regrouping moves, moves a moment after the resize.
  await expect(page.locator('.datum-workspace')).toHaveAttribute('data-tier', 'narrow');
  await page.waitForTimeout(400);
  await expect(page.getByRole('tab', { name: /^Review \(\d+\)$/ })).toHaveAttribute('aria-selected', 'true');
  await expect(rows(page).nth(1)).toBeFocused();
  await expect(rows(page).nth(1)).toHaveAccessibleName(/^F3: /);
});

test('a finding whose node is gone counts apart, and says why it cannot be edited', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3$/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  await page.locator('canvas.af-canvas').focus();
  await page.keyboard.press('Delete');
  await expect.poll(async () => (await hook(page)).revision).toBe(2);
  await reviewTab(page);
  // Not counted in the tab, not listed until asked for.
  await expect(page.getByRole('tab', { name: 'Review', exact: true })).toBeVisible();
  await expect(rows(page)).toHaveCount(0);
  await viewOption(page, /^(Show done|完了も表示)/);
  await rows(page).first().click();
  await expect(page.getByTestId('review-finding-orphaned')).toHaveText('Its element was removed.');
  await page.getByTestId('review-more').click();
  await page.getByRole('menuitem', { name: 'Edit…' }).click();
  await expect(detail(page).getByRole('alert')).toHaveText('Its node is gone, or has no review profile now: the finding can be resolved or removed.');
  await expect(page.getByRole('dialog')).toHaveCount(0);
  // Undo brings the node back, and the finding with it.
  await page.locator('canvas.af-canvas').focus();
  await page.keyboard.press('Control+z');
  await expect(page.getByRole('tab', { name: 'Review (1)' })).toBeVisible();
});

test('a finding in the Problems panel opens in the Review tab', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3$/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  await page.getByTestId('problem-counts').click();
  await page.getByRole('listbox', { name: 'Problems' }).getByRole('option').filter({ hasText: 'Finding F1' }).click();
  await page.getByTestId('problem-finding').getByRole('button', { name: 'Open F1 in Review' }).click();
  await expect(detail(page)).toContainText('F1 on Goal G3');
});

test('closing a file with findings asks first; the recovery copy offers them back (FI11, FI12)', async ({ page, context }) => {
  await opened(page);
  await select(page, /\bG3$/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name: 'Close' }).click();
  const asking = page.getByRole('alertdialog');
  await expect(asking.getByTestId('losing-text')).toHaveText('1 finding is not saved.');
  // Cancel keeps it all.
  await asking.getByRole('button', { name: 'Cancel' }).click();
  await expect(page.getByTestId('element-review-findings')).toContainText('F1');

  // A crash instead: the copy offers the findings, and they come back.
  await expect.poll(() => copies(page)).toEqual([SAMPLE]);
  await page.close({ runBeforeUnload: false });
  const again = await context.newPage();
  await opened(again);
  await expect(again.getByTestId('recovery-also')).toHaveText('Also 1 finding.');
  await again.getByTestId('recovery-restore').click();
  await expect(again.getByTestId('status')).toHaveText('The review restored: what it held is back.');

  // Closing for good loses them, once the user says so.
  await again.getByRole('menuitem', { name: 'File', exact: true }).click();
  await again.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name: 'Close' }).click();
  await again.getByTestId('losing-close').click();
  await expect(again.getByTestId('element-review')).toHaveCount(0);
  await expect.poll(() => copies(again)).toEqual([]);
});

test('in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja');
  await select(page, /\bG3$/, 'G3');
  await page.getByTestId('element-review-file').click();
  await page.getByRole('dialog').getByRole('checkbox', { name: /^CL\.1 / }).check();
  await page.getByTestId('finding-problem').fill('曖昧です。');
  await page.getByTestId('finding-file').click();
  await page.getByRole('button', { name: 'レビュー（1）' }).click();
  await expect(panel(page).getByRole('listbox', { name: 'レビュー' }).getByRole('option')).toHaveAccessibleName(/^F1： ?曖昧です。$/);
});
