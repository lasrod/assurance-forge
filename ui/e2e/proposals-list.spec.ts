// Listing and keeping proposals (milestone 4, step 2, G4; PP6, PP7, PP9,
// PP11): the Review tab's proposals, with their changes in words; opening a
// kept one again; one made again on each change of the case, current or
// stale with why (AU2); a stale one made again, and refused when a change no
// longer applies; Remove; a finding's proposals; Element Properties'
// proposals; and a recovery copy restored with its proposals.

import { expect, test, type Page } from '@playwright/test';
import { copies } from './recovery-copies';
import { showLanguage } from './language-switch';

const SAMPLE = 'prechecks.sacm.xmi';
const CASE_TEXT = 'Unintended braking is mitigated.';
const PROPOSED = 'Unintended braking is detected within 50 ms.';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const banner = (page: Page) => page.getByTestId('proposal-banner');
const statement = (page: Page) => page.getByTestId('element-statement');
const panel = (page: Page) => page.getByTestId('review-panel');
const detail = (page: Page) => page.getByTestId('review-proposal');

async function opened(page: Page, query = '&lang=en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

async function select(page: Page, name: RegExp, id: string) {
  await page.getByRole('tree', { name: /Argument Navigator|論証ナビゲーター/ }).getByRole('treeitem', { name }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
}

async function reviewTab(page: Page) {
  const name = /^(Review|レビュー)( ?[(（]\d+[)）])?$/;
  await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
  await expect(panel(page)).toBeVisible();
}

/** Shows the Review tab's proposals. */
async function proposalsShown(page: Page) {
  await reviewTab(page);
  await panel(page).getByRole('radio', { name: /^(Proposals|提案) / }).click();
}

/** Chooses the proposal `id` in the Review tab's list. */
async function choose(page: Page, id: string) {
  await panel(page).getByTestId('review-list').getByRole('option', { name: new RegExp(`^${id} `) }).click();
  await expect(detail(page)).toBeVisible();
}

/** Makes P1 on G3, setting its statement, and closes it: kept, current. */
async function keptProposal(page: Page) {
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await page.getByTestId('element-review-propose').click();
  await expect(banner(page)).toContainText('Previewing P1');
  await statement(page).fill(PROPOSED);
  await page.locator('.af-canvas-host').focus();
  await expect(page.getByTestId('proposal-commands')).toHaveText('Changes: 1');
  await page.getByTestId('proposal-close').click();
  await expect(banner(page)).toHaveCount(0);
}

/** Files F1 on G3, citing CL.1. */
async function file(page: Page) {
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await page.getByTestId('element-review-file').click();
  await page.getByRole('dialog').getByRole('radio', { name: /^CL\.1 / }).check({ force: true });
  await page.getByTestId('finding-problem').fill('Vague.');
  await page.getByTestId('finding-file').click();
  await expect(page.getByRole('dialog')).toHaveCount(0);
}

/** Turns an option of the Review tab's View menu on or off. */
async function viewOption(page: Page, name: RegExp) {
  await page.getByTestId('review-view').click();
  await page.getByRole('menuitemcheckbox', { name }).click();
  if (await page.getByRole('menu').isVisible()) await page.keyboard.press('Escape');
  await expect(page.getByRole('menu')).toHaveCount(0);
}

test('the Review tab lists a kept proposal with its changes in words, and opens it again', async ({ page }) => {
  await opened(page);
  await keptProposal(page);
  await proposalsShown(page);
  await expect(panel(page).getByTestId('review-list').getByRole('option')).toHaveText([/^P1 · Sets the statement of G3/]);
  // Chosen, it is previewed on the diagram at once (RT9).
  await choose(page, 'P1');
  await expect(banner(page)).toContainText('Previewing P1');
  await expect(page.getByTestId('status')).toHaveText('Previewing proposal P1: your edits go into it, not the case.');
  // The change in words, its node a link, and the words it writes quoted.
  await expect(page.getByTestId('review-proposal-changes').getByRole('listitem')).toHaveText([/^Sets the statement of G3/]);
  await expect(page.getByTestId('review-proposal-quote')).toHaveText([PROPOSED]);
  await expect(detail(page)).toContainText('previewing');
  // Its node is selected, as the proposal leaves it.
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
  await expect(statement(page)).toHaveValue(PROPOSED);
  // What can be done to it is in the tab's bar, under its id.
  await expect(page.getByTestId('review-actions')).toContainText('P1:');
  await expect(page.getByTestId('review-actions').getByRole('button')).toHaveText(['Accept…', 'Reject…', 'More']);
  await page.getByTestId('proposal-close').click();
  await expect(statement(page)).toHaveValue(CASE_TEXT);
  await expect(detail(page)).toContainText('waiting');
  // Chosen again, previewed again.
  await choose(page, 'P1');
  await expect(banner(page)).toContainText('Previewing P1');
});

test('an edit elsewhere keeps a proposal current; one to its node holds it stale with why, and it is made again on the case as it is', async ({ page }) => {
  await opened(page);
  await keptProposal(page);
  // The case changes elsewhere: G1's statement. P1, which sets G3's, is
  // made again on it and stays current (AU2).
  await select(page, /\bG1( ?[,、]|$)/, 'G1');
  await statement(page).fill('The brake is acceptably safe.');
  await page.locator('.af-canvas-host').focus();
  await proposalsShown(page);
  await choose(page, 'P1');
  await expect(page.getByTestId('review-proposal-stale')).toHaveCount(0);
  await expect(banner(page)).toContainText('Previewing P1');
  await page.getByTestId('proposal-close').click();

  // The case changes G3's statement too: stale, saying why.
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await statement(page).fill('Unintended braking is monitored.');
  await page.locator('.af-canvas-host').focus();
  await proposalsShown(page);
  await choose(page, 'P1');
  // In a few words, with the change that holds it (RV8).
  await expect(page.getByTestId('review-proposal-stale')).toContainText('The case changed since. G3 changed');
  await expect(page.getByTestId('review-proposal-held')).toHaveText('G3 changed in the case after this was proposed, and this proposal changes it too.');
  // Stale, it is not previewed, and is not accepted.
  await expect(banner(page)).toHaveCount(0);
  await expect(page.getByTestId('review-proposal-accept')).toHaveCount(0);

  // Checked against the case as it is, it is previewed at once.
  await expect(page.getByTestId('review-proposal-remake')).toHaveText('Check against the case now');
  await page.getByTestId('review-proposal-remake').click();
  await expect(banner(page)).toContainText('Previewing P1');
  await expect(page.getByTestId('review-proposal-stale')).toHaveCount(0);
  await select(page, /\bG1( ?[,、]|$)/, 'G1');
  await expect(statement(page)).toHaveValue('The brake is acceptably safe.');
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await expect(statement(page)).toHaveValue(PROPOSED);
});

test('Make again refuses, naming the change that no longer applies, and changes nothing', async ({ page }) => {
  await opened(page);
  // P1 sets Sn1's statement; then the case removes Sn1.
  await reviewTab(page);
  await page.getByTestId('review-propose-new').click();
  await expect(banner(page)).toContainText('Previewing P1');
  await select(page, /\bSn1( ?[,、]|$)/, 'Sn1');
  await statement(page).fill('Brake test report, revision B.');
  await page.locator('.af-canvas-host').focus();
  await expect(page.getByTestId('proposal-commands')).toHaveText('Changes: 1');
  await page.getByTestId('proposal-close').click();
  await select(page, /\bSn1( ?[,、]|$)/, 'Sn1');
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('Delete');
  await expect(page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /\bSn1( ?[,、]|$)/ })).toHaveCount(0);

  await proposalsShown(page);
  await choose(page, 'P1');
  await page.getByTestId('review-proposal-remake').click();
  await expect(detail(page).getByRole('alert')).toContainText('Change 1 of the proposal, “Sets the statement of a node the case does not have”, no longer applies');
  await expect(page.getByTestId('review-proposal-stale')).toBeVisible();
  await expect(page.getByTestId('review-proposal-held')).toHaveText('Change 1 can no longer be made on the case.');
});

test('a rejected proposal is removed after asking; an accepted one cannot be', async ({ page }) => {
  await opened(page);
  await keptProposal(page);
  await proposalsShown(page);
  await choose(page, 'P1');
  await page.getByTestId('review-proposal-reject').click();
  await page.getByTestId('proposal-reject-note').fill('Not now.');
  await page.getByTestId('proposal-reject-confirm').click();
  await expect(page.getByTestId('status')).toHaveText('Proposal P1 rejected.');
  // Decided, it is hidden until asked for.
  await expect(panel(page).getByTestId('review-list').getByRole('option')).toHaveCount(0);
  await viewOption(page, /^(Show done|完了も表示)/);
  await choose(page, 'P1');
  await expect(page.getByTestId('review-proposal-rejected')).toContainText('Not now.');
  await expect(banner(page)).toHaveCount(0);
  await page.getByTestId('review-proposal-more').click();
  await page.getByRole('menuitem', { name: 'Remove…' }).click();
  await page.getByTestId('review-proposal-remove-confirm').click();
  await expect(page.getByTestId('status')).toHaveText('Proposal P1 removed.');
  await expect(panel(page)).toContainText('Nothing to review yet.');

  // P2, accepted from the list, is kept with no Remove.
  await page.getByTestId('review-propose-new').click();
  await expect(banner(page)).toContainText('Previewing P2');
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await statement(page).fill(PROPOSED);
  await page.locator('.af-canvas-host').focus();
  await expect(page.getByTestId('proposal-commands')).toHaveText('Changes: 1');
  await page.getByTestId('proposal-close').click();
  await choose(page, 'P2');
  await page.getByTestId('review-proposal-accept').click();
  await page.getByTestId('proposal-accept-confirm').click();
  await expect(page.getByTestId('status')).toHaveText('Proposal P2 accepted.');
  await expect(statement(page)).toHaveValue(PROPOSED);
  await choose(page, 'P2');
  await expect(page.getByTestId('review-proposal-accepted')).toBeVisible();
  await expect(page.getByTestId('review-proposal-more')).toHaveCount(0);
});

test('a finding names the proposals answering it, and Element Properties those touching the node', async ({ page }) => {
  await opened(page);
  await file(page);
  await reviewTab(page);
  await panel(page).getByRole('listbox', { name: 'Review' }).getByRole('option').first().click();
  await page.getByTestId('review-propose').click();
  await expect(banner(page)).toContainText('Previewing P1 · for finding F1');
  await statement(page).fill(PROPOSED);
  await page.locator('.af-canvas-host').focus();
  await expect(page.getByTestId('proposal-commands')).toHaveText('Changes: 1');
  await page.getByTestId('proposal-close').click();

  // In the finding's detail, a link to the proposal.
  await panel(page).getByRole('radio', { name: /^Findings / }).click();
  await panel(page).getByRole('listbox', { name: 'Review' }).getByRole('option').first().click();
  await expect(page.getByTestId('review-finding-proposals')).toContainText('P1');
  await page.getByTestId('review-finding-proposals').getByRole('button', { name: 'P1' }).click();
  await expect(detail(page)).toContainText('Proposal P1');
  await expect(page.getByTestId('review-proposal-answers')).toContainText('F1');
  // Chosen from the link, it is previewed too.
  await expect(banner(page)).toContainText('Previewing P1');
  await page.getByTestId('proposal-close').click();

  // In Element Properties, G3's proposals; the link shows it in the Review tab.
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  const listed = page.getByTestId('element-review-proposals');
  await expect(listed).toContainText('Proposals (1)');
  await expect(listed).toContainText('P1 Sets the statement of G3');
  await panel(page).getByRole('radio', { name: /^Findings / }).click();
  await listed.getByRole('button', { name: 'P1' }).click();
  await expect(detail(page)).toContainText('Proposal P1');
  // None on a node it does not touch.
  await select(page, /\bG1( ?[,、]|$)/, 'G1');
  await expect(page.getByTestId('element-review-proposals')).toHaveCount(0);
});

test('a recovery copy is restored with its proposals', async ({ page, context }) => {
  await opened(page);
  await keptProposal(page);
  // No change of the document: the copy is for the proposal.
  await expect.poll(() => copies(page)).toEqual([SAMPLE]);
  await page.close({ runBeforeUnload: false });

  const again = await context.newPage();
  await opened(again);
  await expect(again.getByRole('alertdialog')).toBeVisible();
  await expect(again.getByTestId('recovery-also')).toHaveText('Also 1 proposal.');
  await again.getByTestId('recovery-restore').click();
  await proposalsShown(again);
  await choose(again, 'P1');
  // Current: the case is the one it was made against, and it is previewed.
  await expect(again.getByTestId('proposal-banner')).toContainText('Previewing P1');
  await select(again, /\bG3( ?[,、]|$)/, 'G3');
  await expect(statement(again)).toHaveValue(PROPOSED);
});

test('in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja');
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await page.getByTestId('element-review-propose').click();
  await expect(banner(page)).toContainText('P1 をプレビュー中');
  // The Japanese interface shows the Japanese texts first (#1454).
  await showLanguage(page, 'EN');
  await statement(page).fill('検出される。');
  await page.locator('.af-canvas-host').focus();
  await expect(page.getByTestId('proposal-commands')).toHaveText('変更 1 件');
  await page.getByTestId('proposal-close').click();
  await proposalsShown(page);
  await expect(panel(page).getByTestId('review-list').getByRole('option')).toHaveText([/^P1 · G3 の記述を設定/]);
  await choose(page, 'P1');
  await expect(page.getByTestId('review-proposal-changes')).toContainText('G3 の記述を設定');
  await expect(banner(page)).toContainText('P1 をプレビュー中');
  await expect(page.getByTestId('review-proposal-accept')).toHaveText('承認…');
});
