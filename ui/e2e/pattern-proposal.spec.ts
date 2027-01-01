// A new pattern an agent proposed (TP18 b; pattern templates plan, T8):
// the Review tab names it by what its file says of itself; accepted there,
// the case does not change, and once the case and its review are answered
// for, the pattern opens as a new pattern, not saved, in the pattern
// editor. The proposal comes from a review report of version 6, made here
// from chain.review.json's case and pattern-use.sacm.xmi's text.

import { expect, test, type Page } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { holdWorkerCalls } from './holdWorkerQueue';
import { wait } from './waits';

const SAMPLE = 'prechecks.sacm.xmi';
const read = (path: string) => readFileSync(fileURLToPath(new URL(path, import.meta.url)), 'utf-8');
const PATTERN = read('../../testdata/sacm/pattern-use.sacm.xmi');

/** chain.review.json's report of the same case, holding one proposal: a new pattern. */
function report(state: object = { state: 'open' }): string {
  const chain = JSON.parse(read('./fixtures/chain.review.json')) as Record<string, unknown>;
  return JSON.stringify({
    ...chain,
    version: 6,
    proposals: [
      {
        id: 'P1',
        answers: null,
        by: null,
        madeAt: 1764000000000.0,
        editedAt: null,
        status: state,
        against: null,
        commands: [],
        client: 'Claude Code',
        pattern: PATTERN,
      },
    ],
  });
}

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const panel = (page: Page) => page.getByTestId('review-panel');
const row = (page: Page) => panel(page).getByRole('listbox', { name: /^(Review|レビュー)/ }).getByRole('option', { name: /^P1 ·/ });

/** The question asked before the case closes, its review not saved. */
const asked = (page: Page) => page.getByRole('alertdialog', { name: 'Save the review first?' });
async function discard(page: Page) {
  await asked(page).getByRole('button', { name: 'Close without saving the review' }).click();
}

async function opened(page: Page, query = '&lang=en', state?: object) {
  await page.setViewportSize({ width: 1280, height: 1100 });
  await page.addInitScript(() =>
    localStorage.setItem('assurance-forge.workspace.v3', JSON.stringify({ open: { start: true, end: true, bottom: true }, size: { bottom: 26 } })),
  );
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await page.getByTestId('open-review-file').setInputFiles({ name: 'prechecks.review.json', mimeType: 'application/json', buffer: Buffer.from(report(state)) });
  const name = /^(Review|レビュー)( ?[(（]\d+[)）])?$/;
  await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
  await expect(panel(page)).toBeVisible();
  if (state) {
    await page.getByTestId('review-view').click();
    await page.getByRole('menuitemcheckbox', { name: /^Show done/ }).click();
    await page.keyboard.press('Escape');
  }
  await expect(row(page)).toHaveCount(1);
}

test('accepted in the Review tab, a new pattern opens as a new pattern, not saved', async ({ page }) => {
  await opened(page);
  await expect(row(page)).toContainText('New pattern: Argument over each command');
  // Its name in its language, here none, read as English (#1190, #1307).
  await expect(row(page).locator('span[lang="en"]')).toHaveText('Argument over each command');
  await row(page).click();
  // Named by what its file says of itself, in place of changes.
  const detail = page.getByTestId('review-proposal-pattern');
  await expect(detail.getByRole('heading')).toHaveText('New pattern');
  await expect(detail).toContainText('Argument over each command');
  await expect(detail).toContainText('argument-over-each-command, version 1.1');
  await expect(detail).toContainText('Argue that each command of a shell is safe by one branch per command.');
  // Its intent in its language; its name, untagged in the file, read as English (#1190, #1307).
  await expect(detail.locator('blockquote')).toHaveAttribute('lang', 'en');
  await expect(detail.locator('p[lang="en"]')).toHaveText('Argument over each command');
  // Nothing to preview: it changes nothing in the case.
  await expect(page.getByTestId('review-proposal-preview')).toHaveCount(0);
  await page.getByTestId('review-proposal-accept').click();
  // The review changed: asked about before the case closes.
  await discard(page);
  // Not saved: the title says so, as for any change not saved.
  await expect(page).toHaveTitle('● Argument over each command.sacm – Pattern – Assurance Forge', { timeout: wait(15_000) });
  await expect(page.getByTestId('pattern-mode')).toHaveText('Pattern argument-over-each-command 1.1');
  await expect(page.getByTestId('modified')).toHaveCount(1);
  const state = await hook(page);
  expect(state.diagram?.diagram.nodes.length ?? 0).toBeGreaterThan(3);
});

test('cancelled before it opens, nothing is accepted, and Ctrl+Enter accepts the last one (#1948, #1949)', async ({ page }) => {
  await opened(page);
  await row(page).click();
  await expect(page.getByTestId('review-proposal-accept')).toHaveAttribute('aria-keyshortcuts', /Enter/);
  await page.keyboard.press('ControlOrMeta+Enter');
  // The user keeps the case: nothing has been recorded.
  await expect(asked(page)).toBeVisible();
  await asked(page).getByRole('button', { name: 'Cancel' }).click();
  await expect(asked(page)).toBeHidden();
  await expect(page).toHaveTitle(/prechecks/);
  await expect(page.getByTestId('review-proposal-open-pattern')).toHaveCount(0);
  await expect(page.getByTestId('review-proposal-accept')).toBeVisible();
  await page.getByTestId('review-proposal-accept').click();
  await discard(page);
  await expect(page.getByTestId('pattern-mode')).toHaveText('Pattern argument-over-each-command 1.1', { timeout: wait(15_000) });
  await expect(page.getByTestId('modified')).toHaveCount(1);
});

test('the review saved before a pattern opens keeps the accept (#1949)', async ({ page }) => {
  await opened(page);
  await row(page).click();
  await page.getByTestId('review-proposal-accept').click();
  const download = page.waitForEvent('download');
  await asked(page).getByRole('button', { name: 'Save Review' }).click();
  const saved = JSON.parse(await readFile(await (await download).path(), 'utf-8')) as { proposals: { id: string; status: { state: string } }[] };
  expect(saved.proposals.map((each) => [each.id, each.status.state])).toEqual([['P1', 'accepted']]);
  await expect(page.getByTestId('pattern-mode')).toHaveText('Pattern argument-over-each-command 1.1', { timeout: wait(15_000) });
});

test('accepted in an earlier session, it is opened from the Review tab, or opened again (#1949)', async ({ page }) => {
  await opened(page, '&lang=en', { state: 'accepted', at: 1764000000000.0, by: 'Ana' });
  await expect(page.getByTestId('review-proposal-open-pattern')).toHaveCount(0);
  await row(page).click();
  await expect(page.getByTestId('review-proposal-open-pattern')).toBeVisible();
  await expect(page.getByTestId('review-proposal-accept')).toHaveCount(0);
  await page.getByTestId('review-proposal-reopen').click();
  await expect(page.getByTestId('review-proposal-accept')).toBeVisible();
});

test('the review saved with an accept that is then taken back says so (#1997)', async ({ page }) => {
  await opened(page);
  await row(page).click();
  await page.getByTestId('review-proposal-accept').click();
  // The case is edited once the report is written and before the save has ended.
  const saving = await holdWorkerCalls(page, 'reviewSaved');
  const download = page.waitForEvent('download');
  await asked(page).getByRole('button', { name: 'Save Review' }).click();
  const saved = JSON.parse(await readFile(await (await download).path(), 'utf-8')) as { proposals: { status: { state: string } }[] };
  expect(saved.proposals.map((each) => each.status.state)).toEqual(['accepted']);
  await expect.poll(saving.waiting).toBe(1);
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('Home');
  await page.getByTestId('element-statement').fill('Edited meanwhile.');
  await page.locator('.af-canvas-host').focus();
  await expect.poll(async () => (await hook(page)).revision).toBe(2);
  await saving.release();
  await expect(page.getByTestId('status')).toHaveText('Proposal P1 is waiting again, but the review file just saved has it as accepted. Save the review again.');
  // The case is asked about, as it has changed; kept, the proposal waits again.
  await page.getByRole('alertdialog').getByRole('button', { name: 'Cancel' }).click();
  await expect(page.getByTestId('review-proposal-accept')).toBeVisible();
  await expect(page).toHaveTitle(/prechecks/);
});
