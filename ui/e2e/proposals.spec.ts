// Making and deciding a proposal (milestone 4, step 2, G3; PP3, PP4, PP5,
// PP8): Propose a change… from a finding, a node and the Review tab; the
// banner; the case as the proposal leaves it, its changes marked; Undo
// inside it; findings waiting while it is open; Close, Accept with the
// finding resolved as one undo step, and Reject… with a note.

import { expect, test, type Page } from '@playwright/test';
import { showLanguage } from './language-switch';

const SAMPLE = 'prechecks.sacm.xmi';
const CASE_TEXT = 'Unintended braking is mitigated.';
const PROPOSED = 'Unintended braking is detected within 50 ms.';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const banner = (page: Page) => page.getByTestId('proposal-banner');
const statement = (page: Page) => page.getByTestId('element-statement');

async function opened(page: Page, query = '&lang=en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

async function select(page: Page, name: RegExp, id: string) {
  await page.getByRole('tree', { name: /Argument Navigator|論証ナビゲーター/ }).getByRole('treeitem', { name }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
}

/** Files F1 on the node selected, citing CL.1. */
async function file(page: Page) {
  await page.getByTestId('element-review-file').click();
  await page.getByRole('dialog').getByRole('radio', { name: /^CL\.1 / }).check({ force: true });
  await page.getByTestId('finding-problem').fill('Vague.');
  await page.getByTestId('finding-file').click();
  await expect(page.getByRole('dialog')).toHaveCount(0);
}

async function reviewTab(page: Page) {
  const name = /^(Review|レビュー)( ?[(（]\d+[)）])?$/;
  await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
  await expect(page.getByTestId('review-panel')).toBeVisible();
}

/** Sets G3's statement in Element Properties, G3 selected. */
async function setStatement(page: Page, text: string) {
  await statement(page).fill(text);
  await page.locator('.af-canvas-host').focus();
}

/** Starts a proposal answering F1 from the Review tab, G3 selected. */
async function proposeOnF1(page: Page) {
  await reviewTab(page);
  await page.getByTestId('review-panel').getByRole('listbox', { name: 'Review' }).getByRole('option').first().click();
  await page.getByTestId('review-propose').click();
  await expect(banner(page)).toContainText('Previewing P1 · for finding F1');
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
}

/** Turns an option of the Review tab's View menu on or off. */
async function viewOption(page: Page, name: RegExp) {
  await page.getByTestId('review-view').click();
  await page.getByRole('menuitemcheckbox', { name }).click();
  if (await page.getByRole('menu').isVisible()) await page.keyboard.press('Escape');
  await expect(page.getByRole('menu')).toHaveCount(0);
}

test('a proposal answering a finding shows the case as it leaves it, marked, and closing keeps the case as it was', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await file(page);
  await proposeOnF1(page);
  await expect(page.getByTestId('status')).toHaveText('Previewing proposal P1: your edits go into it, not the case.');
  // Findings wait while it is open: New finding… and Propose a change… are
  // there, unavailable, and say why when tried (EP18, UT4).
  for (const id of ['element-review-file', 'element-review-propose']) {
    await expect(page.getByTestId(id)).toHaveAttribute('aria-disabled', 'true');
    await expect(page.getByTestId(id)).toHaveAccessibleDescription('Not while a proposal is previewed.');
  }
  await page.getByTestId('element-review-file').click({ force: true });
  await expect(page.locator('.datum-tooltip').filter({ hasText: 'Not while a proposal is previewed.' })).toBeVisible();
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await expect(page.getByTestId('review-propose-new')).toHaveAttribute('aria-disabled', 'true');
  await expect(page.getByTestId('review-propose-new')).toHaveAccessibleDescription('Not while a proposal is previewed.');
  // The tab chooses the proposal started: its actions are in the bar (RT9).
  await expect(page.getByTestId('review-proposal')).toContainText('Proposal P1');
  await expect(page.getByTestId('review-actions')).toContainText('P1:');
  await expect(page.getByTestId('review-resolve-start')).toHaveCount(0);

  await setStatement(page, PROPOSED);
  await expect(page.getByTestId('proposal-commands')).toHaveText('Changes: 1');
  await expect.poll(async () => (await hook(page)).proposed?.changed).toEqual(['G3']);
  // The case is not changed: nothing to save.
  await expect(page.getByTestId('modified')).toBeHidden();

  // Undo takes back the proposal's change.
  await page.keyboard.press('Control+z');
  await expect(statement(page)).toHaveValue(CASE_TEXT);
  await expect.poll(async () => (await hook(page)).proposed?.changed).toEqual([]);
  await page.keyboard.press('Control+y');
  await expect(statement(page)).toHaveValue(PROPOSED);

  await page.getByTestId('proposal-close').click();
  await expect(banner(page)).toHaveCount(0);
  await expect(page.getByTestId('status')).toHaveText('Back to the case: proposal P1 is kept, waiting.');
  await expect(statement(page)).toHaveValue(CASE_TEXT);
  await expect.poll(async () => (await hook(page)).proposed ?? null).toBeNull();
  await expect(page.getByTestId('element-review-file')).toBeVisible();
});

test('accepting is one press, resolves the finding it answers, and Undo takes both back (#1949)', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await file(page);
  await proposeOnF1(page);
  await setStatement(page, PROPOSED);
  // Accepted beside the proposal in the Review tab, where it is chosen.
  await reviewTab(page);
  await page.getByTestId('review-proposal-accept').click();
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await expect(banner(page)).toHaveCount(0);
  await expect(page.getByTestId('status')).toHaveText('Proposal P1 accepted.');
  // One undo step, offered beside what it did (UT3).
  await expect(page.getByTestId('status-undo')).toBeVisible();
  await expect(statement(page)).toHaveValue(PROPOSED);
  // Nothing else opened: it was the last (#1948).
  await expect(page.getByTestId('review-proposal-all-decided')).toHaveText('Every proposal is decided.');
  // F1 is resolved: no longer a warning.
  await expect(page.getByTestId('problem-counts')).toHaveText(/^0 errors, 0 warnings/);
  await reviewTab(page);
  await viewOption(page, /^(Show done|完了も表示)/);
  await page.getByTestId('review-panel').getByRole('listbox', { name: 'Review' }).getByRole('option').first().click();
  await expect(page.getByTestId('review-finding-resolved')).toContainText('Proposal P1 accepted');

  // One undo takes the whole change back: the proposal is undecided, and chosen, and the finding open.
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('Control+z');
  await expect(page.getByTestId('status')).toHaveText('Proposal P1 is open again.');
  await expect(statement(page)).toHaveValue(CASE_TEXT);
  await expect(page.getByTestId('review-proposal')).toContainText('Proposal P1');
  await expect(page.getByTestId('review-proposal-accept')).toBeVisible();
  await expect(banner(page)).toHaveCount(0);
  await expect(page.getByTestId('problem-counts')).toHaveText(/^0 errors, 1 warning/);
  // Nor is it redone, both in the case and proposed; it is accepted again, and the status line's Undo does the same.
  await page.getByTestId('review-proposal-accept').click();
  await expect(statement(page)).toHaveValue(PROPOSED);
  await page.getByTestId('status-undo').click();
  await expect(page.getByTestId('status')).toHaveText('Proposal P1 is open again.');
  await expect(statement(page)).toHaveValue(CASE_TEXT);
});

test('a proposal on a node, rejected with a note, leaves the case as it was', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await page.getByTestId('element-review-propose').click();
  await expect(banner(page)).toContainText('Previewing P1');
  await expect(banner(page)).not.toContainText('answers');
  // A removal is said in the banner.
  await select(page, /\bSn1( ?[,、]|$)/, 'Sn1');
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('Delete');
  await expect(page.getByTestId('proposal-removes')).toContainText('Sn1');
  await reviewTab(page);
  await page.getByTestId('review-proposal-reject').click();
  // The note has room for what the agent needs to act on (#975): Enter starts a new line.
  const note = page.getByTestId('proposal-reject-note');
  await expect(note).toHaveJSProperty('tagName', 'TEXTAREA');
  await note.fill('Sn1 is needed.');
  await note.press('Enter');
  await note.pressSequentially('Keep the test report.');
  await expect(note).toHaveValue('Sn1 is needed.\nKeep the test report.');
  await page.getByTestId('proposal-reject-confirm').click();
  await expect(banner(page)).toHaveCount(0);
  await expect(page.getByTestId('status')).toHaveText('Proposal P1 rejected.');
  await expect(page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /\bSn1( ?[,、]|$)/ })).toHaveCount(1);
});

test('a new proposal from the Review tab, closed with no change, is dropped', async ({ page }) => {
  await opened(page);
  await reviewTab(page);
  await page.getByTestId('review-propose-new').click();
  await expect(banner(page)).toContainText('Previewing P1');
  await page.getByTestId('proposal-close').click();
  await expect(banner(page)).toHaveCount(0);
  // The next is P2: ids are not given twice, and P1 is gone.
  await page.getByTestId('review-propose-new').click();
  await expect(banner(page)).toContainText('Previewing P2');
});

test('in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja');
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await page.getByTestId('element-review-propose').click();
  await expect(banner(page)).toContainText('P1 をプレビュー中');
  // The Japanese interface shows the Japanese texts first (#1454).
  await showLanguage(page, 'EN');
  await setStatement(page, '検出される。');
  await expect(page.getByTestId('proposal-commands')).toHaveText('変更 1 件');
  await reviewTab(page);
  await page.getByTestId('review-proposal-accept').click();
  await expect(page.getByTestId('status')).toHaveText('提案 P1 を承認しました。');
  await expect(page.getByTestId('review-proposal-all-decided')).toHaveText('すべての提案が決定済みです。');
});

test('closing the file with a proposal asks first, counting it', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await page.getByTestId('element-review-propose').click();
  await expect(banner(page)).toContainText('Previewing P1');
  await setStatement(page, PROPOSED);
  await expect(page.getByTestId('proposal-commands')).toHaveText('Changes: 1');
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name: 'Close' }).click();
  await expect(page.getByTestId('losing-text')).toHaveText('1 proposal is not saved.');
  await page.getByRole('alertdialog').getByRole('button', { name: 'Cancel' }).click();
  await expect(banner(page)).toBeVisible();
});

test('rejecting a proposal that changes nothing closes it, and nothing is rejected', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await page.getByTestId('element-review-propose').click();
  await expect(banner(page)).toContainText('Previewing P1');
  await reviewTab(page);
  // Nothing to accept yet; it can be rejected.
  await expect(page.getByTestId('review-proposal-accept')).toBeDisabled();
  await page.getByTestId('review-proposal-reject').click();
  await page.getByTestId('proposal-reject-confirm').click();
  await expect(banner(page)).toHaveCount(0);
  await expect(page.getByTestId('status')).toHaveText('Back to the case: proposal P1 is kept, waiting.');
});

test('the buttons to the previous and next marked element say what they do to the keyboard too (#1989)', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await file(page);
  await proposeOnF1(page);
  await setStatement(page, PROPOSED);
  const next = page.getByTestId('proposal-step-next');
  const tip = (text: string) => page.getByRole('tooltip').filter({ hasText: text });
  await page.getByTestId('proposal-step-back').focus();
  await page.keyboard.press('Tab');
  await expect(next).toBeFocused();
  await expect(tip('Next marked element')).toBeVisible();
  await page.keyboard.press('Shift+Tab');
  await expect(tip('Previous marked element')).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(page.getByRole('tooltip')).toHaveCount(0);
  await expect(banner(page)).toBeVisible();
});
