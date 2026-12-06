// Proposals built on others (AU4 of docs/roadmap/agent-authoring.md): the
// Review tab says what each is built on, accepts a chain as one change and
// offers to reject those built on a proposal rejected; a proposal built on
// another, previewed, shows that one's changes as its. The chain comes from
// a review report (ui/e2e/fixtures/chain.review.json, written by the core's
// test `au4_the_interface_fixture_is_a_chain_of_three`): P1 a Goal under G3,
// P2 a Solution under it, P3 the Solution's statement.

import { expect, test, type Page } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { toggletipSaid } from './patterns';

const SAMPLE = 'prechecks.sacm.xmi';
const REPORT = readFileSync(fileURLToPath(new URL('./fixtures/chain.review.json', import.meta.url)), 'utf-8');

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const panel = (page: Page) => page.getByTestId('review-panel');
const rows = (page: Page) => panel(page).getByRole('listbox', { name: /^(Review|レビュー)$/ }).getByRole('option');
const banner = (page: Page) => page.getByTestId('proposal-banner');
/** The row of proposal `id`. */
const row = (page: Page, id: string) => rows(page).and(page.getByRole('option', { name: new RegExp(`^${id} ·`) }));
/** Chooses proposal `id`'s row, scrolled into the list's view first. */
async function choose(page: Page, id: string) {
  await row(page, id).scrollIntoViewIfNeeded();
  await row(page, id).click();
}

async function opened(page: Page) {
  await page.setViewportSize({ width: 1280, height: 1100 });
  // A dock tall enough to show the list beside the detail.
  await page.addInitScript(() =>
    localStorage.setItem('assurance-forge.workspace.v3', JSON.stringify({ open: { start: true, end: true, bottom: true }, size: { bottom: 26 } })),
  );
  await page.goto(`/?sample=${SAMPLE}&lang=en`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await page.getByTestId('open-review-file').setInputFiles({ name: 'prechecks.review.json', mimeType: 'application/json', buffer: Buffer.from(REPORT) });
  const name = /^Review( \(\d+\))?$/;
  await page.getByRole('tab', { name }).or(page.getByRole('button', { name })).filter({ visible: true }).first().click();
  await expect(panel(page)).toBeVisible();
  await expect(row(page, 'P3')).toHaveCount(1);
}

test('each says what it is built on, and the first accepts the chain as one change', async ({ page }) => {
  await opened(page);
  await expect(row(page, 'P2')).toContainText('after P1');
  await choose(page, 'P2');
  // Its tag says "after P1"; what that means is behind a (?) beside it (RV7).
  const detail = page.getByTestId('review-proposal');
  await expect(detail.getByRole('heading', { level: 3 })).toContainText('after P1');
  await expect(detail).not.toContainText('Built on P1');
  const about = page.getByTestId('review-proposal-after-tip').getByRole('button', { name: 'About after P1' });
  await about.click();
  await expect(await toggletipSaid(page.getByTestId('review-proposal-after-tip'))).toHaveText('Accepted with P1 or after it.');
  await page.keyboard.press('Escape');
  // Not on its own: with P1, or after it. Unavailable, saying why when tried (RV6).
  const accept = page.getByTestId('review-proposal-accept');
  await expect(accept).toHaveAttribute('aria-disabled', 'true');
  await expect(accept).toHaveAccessibleDescription('Accepted with P1, or once P1 is accepted.');
  await accept.click({ force: true });
  await expect(page.getByRole('tooltip').filter({ hasText: 'Accepted with P1, or once P1 is accepted.' })).toBeVisible();
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await expect(page.getByTestId('review-proposal-accept-chain')).toHaveCount(0);
  // The first, previewed as it is chosen, accepts the chain from the bar.
  await choose(page, 'P1');
  await expect(banner(page)).toContainText('Previewing P1');
  const chain = page.getByTestId('review-proposal-accept-chain');
  await expect(chain).toHaveText('Accept P1 and the 2 after it');
  await chain.click();
  const dialog = page.getByRole('dialog', { name: 'Accept P1 and the 2 after it' });
  await expect(dialog.getByTestId('proposal-accept-chain').getByRole('listitem')).toHaveText(['P1', 'P2', 'P3']);
  // Undo is said after, not before (DPr1, DPr2).
  await expect(dialog).not.toContainText('Undo');
  await dialog.getByTestId('proposal-accept-confirm').click();
  await expect(page.getByTestId('status')).toContainText('P1, P2, P3');
  // Accepted while previewed: it was closed first, and the case is shown.
  await expect(banner(page)).toHaveCount(0);
  for (const id of ['P1', 'P2', 'P3']) await expect(row(page, id)).toHaveCount(0);
  // One step: Undo takes the whole chain back.
  const before = (await hook(page)).revision;
  await page.keyboard.press('Control+z');
  await expect.poll(async () => (await hook(page)).revision).not.toBe(before);
});

test('rejecting one names those built on it and rejects them too when asked', async ({ page }) => {
  await opened(page);
  await choose(page, 'P1');
  await page.getByTestId('review-proposal-reject').click();
  const dialog = page.getByRole('dialog');
  await expect(dialog.getByTestId('proposal-reject-built-on')).toHaveText('Built on it: P2, P3.');
  await dialog.getByTestId('proposal-reject-those').check();
  await dialog.getByTestId('proposal-reject-confirm').click();
  await expect(page.getByTestId('status')).toContainText('P1, P2, P3');
  for (const id of ['P1', 'P2', 'P3']) await expect(row(page, id)).toHaveCount(0);
});

test('rejected alone, those built on it are stale and say why', async ({ page }) => {
  await opened(page);
  await choose(page, 'P1');
  await page.getByTestId('review-proposal-reject').click();
  await page.getByRole('dialog').getByTestId('proposal-reject-confirm').click();
  await choose(page, 'P2');
  await expect(page.getByTestId('review-proposal-held')).toHaveText('It is built on P1, which is rejected, removed or stale.');
});

test('previewed, one built on another shows that one changes as its, and is not accepted alone', async ({ page }) => {
  await opened(page);
  await choose(page, 'P2');
  await expect(banner(page)).toContainText('Previewing P2');
  await expect(page.getByTestId('proposal-legend-theirs')).toContainText('changed by P1, which it is built on');
  await expect(page.getByTestId('review-proposal-accept')).toBeDisabled();
  // The Goal P1 adds is marked as P1's, the Solution as P2's own.
  const drawn = await hook(page);
  expect(drawn.proposed?.theirs?.length ?? 0).toBeGreaterThan(0);
  expect(drawn.proposed?.added.length ?? 0).toBeGreaterThan(0);
});
