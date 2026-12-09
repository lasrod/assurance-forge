// The review of an agent's proposal says which relationship it gives
// other premises keeps its description (#945), as the agent's answer lists
// it (#936, AF-REVIEW-042) and the status line says it after a removal
// (#929): in the banner of the proposal previewed, and in its detail in the
// Review tab, with why it matters behind a (?). The agent is the scripted
// one of `?agents=fake`, whose calls go to the core itself.

import { expect, test, type Page } from '@playwright/test';

const SAMPLE = 'removal-described.sacm.xmi';
const AGENT = 'Claude Code';
const KEPT = 'Keeps the description of the relationship to G1';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const banner = (page: Page) => page.getByTestId('proposal-banner');

interface Reply {
  answer: Record<string, unknown> | null;
  code: string | null;
  arguments: string[];
}

/** A call of the scripted agent, answered on the core. */
const call = (page: Page, tool: string, args: Record<string, unknown> = {}) =>
  page.evaluate(([client, tool, args]) => window.__assuranceForgeAgents!.call(client, 's1', tool, args) as Promise<Reply>, [AGENT, tool, args] as const);

async function opened(page: Page) {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}&lang=en&agents=fake`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

/** The agent proposes `commands`, and the user views the proposal from its notice. */
async function proposedAndViewed(page: Page, commands: Record<string, unknown>[]) {
  const read = await call(page, 'element', { id: 'G1' });
  const state = (read.answer as { of: { state: string } }).of.state;
  const proposed = await call(page, 'propose', { commands, state });
  expect(proposed.code).toBeNull();
  await page.getByRole('region', { name: 'Agent notice' }).getByRole('button', { name: 'View' }).click();
  await expect(banner(page)).toContainText('Previewing P1');
}

async function reviewTab(page: Page) {
  const name = /^Review( ?\(\d+\))?$/;
  await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
  await expect(page.getByTestId('review-panel')).toBeVisible();
}

test('a proposal removing a premise of a described relationship says, where it is reviewed, that it keeps its description', async ({ page }) => {
  await opened(page);
  await proposedAndViewed(page, [{ command: 'remove', element: 'G3' }]);
  await expect(banner(page).getByTestId('proposal-removes')).toHaveText('Removes Goal G3');
  await expect(banner(page).getByTestId('proposal-described')).toHaveText(KEPT);

  await reviewTab(page);
  const detail = page.getByTestId('review-proposal');
  await expect(detail).toContainText('Proposal P1');
  const notice = detail.getByTestId('review-proposal-described');
  await expect(notice).toContainText(KEPT);
  // Why it matters, behind the (?), not in a sentence under it.
  await notice.getByRole('button', { name: 'About the description kept' }).click();
  await expect(page.getByText('The relationship gets other premises and keeps its description', { exact: false })).toBeVisible();

  // Back to the case: nothing is previewed, so nothing is said.
  await page.getByTestId('proposal-close').click();
  await expect(banner(page)).toHaveCount(0);
  await expect(detail.getByTestId('review-proposal-described')).toHaveCount(0);
});

test('a proposal that leaves every premise where it was says nothing of a description', async ({ page }) => {
  await opened(page);
  await proposedAndViewed(page, [{ command: 'setText', element: 'G2', field: 'Statement', text: 'Hardware faults are detected.', language: 'en' }]);
  await expect(banner(page).getByTestId('proposal-described')).toHaveCount(0);
  await reviewTab(page);
  await expect(page.getByTestId('review-proposal')).toContainText('Proposal P1');
  await expect(page.getByTestId('review-proposal-described')).toHaveCount(0);
});
