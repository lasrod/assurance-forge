// A review names who made it (#1925): with no name set, the user is asked for
// one before anything is recorded, and giving none records nothing. The name
// is shown and changed at the top of the Review tab, and those already in the
// open review are offered. An agent with no name to give is recorded alone.

import { readFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';
import { NO_REVIEWER } from './reviewer';
import { reviewRow } from './reviewRow';

test.use({ storageState: NO_REVIEWER });

const panel = (page: Page) => page.getByTestId('review-panel');
const naming = (page: Page) => page.getByRole('dialog', { name: 'Your name for reviews' });
const as = (page: Page) => page.getByTestId('reviewing-as');

async function opened(page: Page, query = '') {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await page.addInitScript(() =>
    localStorage.setItem('assurance-forge.workspace.v3', JSON.stringify({ open: { start: true, end: true, bottom: true }, size: { bottom: 45 } })),
  );
  await page.setViewportSize({ width: 1280, height: 1000 });
  await page.goto(`/?sample=prechecks.sacm.xmi&lang=en${query}`);
  await expect.poll(() => page.evaluate(() => window.__assuranceForge?.revision ?? null)).toBe(1);
}

async function reviewTab(page: Page) {
  const name = /^Review( \(.*\))?$/;
  await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
  await expect(panel(page)).toBeVisible();
}

async function select(page: Page, name: RegExp) {
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name }).first().click();
}


/** The review `why.review.json`: P1 with no name, as an earlier release recorded it, and P2 by Ana. */
async function openReview(page: Page) {
  await page.getByTestId('open-review-file').setInputFiles({
    name: 'prechecks.review.json',
    mimeType: 'application/json',
    buffer: readFileSync(new URL('./fixtures/why.review.json', import.meta.url)),
  });
}

test('the name is asked for before a finding is filed, and giving none files nothing', async ({ page }) => {
  await opened(page);
  await reviewTab(page);
  await expect(as(page)).toHaveText('Reviewing as: no name set');
  await select(page, /\bG3( ?[,、]|$)/);
  await page.getByTestId('element-review-file').click();
  const filing = page.getByRole('dialog', { name: /^File a finding/ });
  await expect(filing.getByTestId('recorded-as')).toHaveText('No name is set. Set your name');
  await filing.getByRole('radio', { name: /^CL\.1 / }).check({ force: true });
  await filing.getByTestId('finding-problem').fill('Vague.');
  await filing.getByTestId('finding-file').click();

  // An empty name, or one of only spaces, is not saved: by the button, or by Enter.
  await expect(naming(page)).toBeVisible();
  const save = naming(page).getByTestId('reviewer-name-save');
  await expect(naming(page).getByTestId('reviewer-name')).toBeFocused();
  await expect(save).toHaveAttribute('aria-disabled', 'true');
  await naming(page).getByTestId('reviewer-name').fill('   ');
  await page.keyboard.press('Enter');
  await expect(save).toBeFocused();
  await expect(save).toHaveAccessibleDescription('Type your name, or choose one.');
  await expect(naming(page)).toBeVisible();
  // Given none, nothing is filed, and what was written is there still.
  await naming(page).getByRole('button', { name: 'Cancel' }).click();
  await expect(naming(page)).toHaveCount(0);
  await expect(filing).toBeVisible();
  await expect(filing.getByTestId('finding-problem')).toHaveValue('Vague.');
  await expect(filing.getByTestId('finding-refusal')).toHaveCount(0);
  await expect(panel(page).getByRole('option', { includeHidden: true })).toHaveCount(0);

  await filing.getByTestId('finding-file').click();
  await naming(page).getByTestId('reviewer-name').fill('  Bo ');
  await page.keyboard.press('Enter');
  await expect(filing).toHaveCount(0);
  await expect(as(page)).toHaveText('Reviewing as: Bo');
  await reviewRow(panel(page), 'F1').click();
  await expect(page.getByTestId('review-finding')).toContainText('Filed by Bo');
  // Kept, and not asked again.
  await page.getByTestId('review-resolve-start').click();
  await page.getByTestId('review-resolve-note').fill('Reworded.');
  await page.getByTestId('review-resolve').click();
  await expect(naming(page)).toHaveCount(0);
  await expect(panel(page).getByRole('option')).toHaveCount(0);
});

test('Resolve, Accept and Mark nothing found ask first too, and Cancel leaves each as it was', async ({ page }) => {
  await opened(page, '&agents=fake');
  const call = (tool: string, args: Record<string, unknown>) =>
    page.evaluate(([tool, args]) => window.__assuranceForgeAgents!.call('Claude Code', 's1', tool, args) as Promise<{ answer: Record<string, unknown>; code: string | null }>, [tool, args] as const);
  const read = (await call('review_packet', { node: 'G3' })).answer as { packet_ref: string; packet: { passes: Array<{ id: string; guideline_ids: string[] }> } };
  const pass = read.packet.passes[0]!;
  // No name is needed of an agent: nothing is asked, and it is recorded alone.
  expect((await call('file_finding', { packet: read.packet_ref, pass: pass.id, guideline: pass.guideline_ids[0], problem: 'Vague.' })).code).toBeNull();
  const { of } = (await call('review', {})).answer as { of: { state: string } };
  const commands = [{ command: 'setText', element: 'G3', field: 'Statement', text: 'The brake stops the car within 40 m.', language: 'en' }];
  expect((await call('propose', { commands, state: of.state })).code).toBeNull();
  await expect(naming(page)).toHaveCount(0);
  await reviewTab(page);
  await expect(as(page)).toHaveText('Reviewing as: no name set');
  await reviewRow(panel(page), 'F1').click();
  await expect(page.getByTestId('review-finding')).toContainText('Filed by the agent Claude Code');

  await page.getByTestId('review-resolve-start').click();
  await page.getByTestId('review-resolve-note').fill('Reworded.');
  await page.keyboard.press('Enter');
  await naming(page).getByRole('button', { name: 'Cancel' }).click();
  // The form stays, with what was written and the focus.
  await expect(page.getByTestId('review-resolve-note')).toHaveValue('Reworded.');
  await expect(page.getByTestId('review-resolve-note')).toBeFocused();
  await expect(page.getByTestId('review-finding-resolved')).toHaveCount(0);

  await reviewRow(panel(page), 'P1').click();
  await page.getByTestId('review-proposal-accept').click();
  await naming(page).getByRole('button', { name: 'Cancel' }).click();
  // The button pressed has the focus again, to be pressed once more.
  await expect(page.getByTestId('review-proposal-accept')).toBeFocused();
  const status = async () => (((await call('review', {})).answer.proposals as Array<{ status: string }>)[0] ?? { status: '' }).status;
  expect(await status()).toBe('open');

  await page.getByTestId('proposal-close').click();
  await select(page, /\bG2( ?[,、]|$)/);
  const mark = page.getByTestId('element-review-pass').first();
  await mark.getByRole('button', { name: /^Mark/ }).click();
  await naming(page).getByRole('button', { name: 'Cancel' }).click();
  await expect(mark).toHaveAttribute('data-standing', 'notReviewed');
  await expect(mark.getByRole('alert')).toHaveCount(0);

  // Given at last, what was asked is done, and the focus goes where it goes when nothing was asked.
  await reviewRow(panel(page), 'F1').click();
  await page.getByTestId('review-resolve-start').click();
  await page.getByTestId('review-resolve-note').fill('Reworded.');
  await page.keyboard.press('Enter');
  await naming(page).getByTestId('reviewer-name').fill('Bo');
  await naming(page).getByTestId('reviewer-name-save').click();
  await expect(page.getByTestId('review-finding-resolved')).toContainText('Resolved by Bo');
  await expect(page.getByTestId('review-finding').getByRole('heading', { level: 3 })).toBeFocused();
});

test('the line at the top of the tab opens the dialog, which offers the names in the review; an entry with no name keeps none', async ({ page }) => {
  await opened(page);
  await openReview(page);
  await reviewTab(page);
  await as(page).focus();
  await page.keyboard.press('Enter');
  const used = naming(page).getByRole('listbox', { name: 'Names in this review' });
  await expect(used.getByRole('option')).toHaveText(['Ana']);
  await used.getByRole('option', { name: 'Ana' }).click();
  await expect(naming(page).getByTestId('reviewer-name')).toHaveValue('Ana');
  await naming(page).getByTestId('reviewer-name-save').click();
  await expect(as(page)).toHaveText('Reviewing as: Ana');
  await expect(as(page)).toBeFocused();

  await reviewRow(panel(page), 'P1').click();
  await expect(page.getByTestId('review-proposal')).toContainText('P1');
  await expect(page.getByTestId('review-proposal')).not.toContainText('Ana');
});
