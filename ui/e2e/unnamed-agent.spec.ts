// An agent whose MCP client gives no name (#965): what it proposes is an
// agent's, worded as one with no name, listed under From agents, and its why
// is not offered to change. The agent is the scripted one of `?agents=fake`,
// whose calls go to the core itself with an empty client name.

import { expect, test, type Page } from '@playwright/test';

const SAMPLE = 'prechecks.sacm.xmi';
const WHY = 'The test report gives 38 m.';
// Screenshots for the pull request, not compared: under test-results, which is not committed.
const SHOTS = 'test-results/965';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const panel = (page: Page) => page.getByTestId('review-panel');

interface Reply {
  answer: Record<string, unknown> | null;
  code: string | null;
  arguments: string[];
}

/** A call of the scripted agent with no name, answered on the core. */
const call = (page: Page, tool: string, args: Record<string, unknown> = {}) =>
  page.evaluate(([tool, args]) => window.__assuranceForgeAgents!.call('', 's1', tool, args) as Promise<Reply>, [tool, args] as const);

async function opened(page: Page, language: 'en' | 'ja') {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await page.addInitScript(() =>
    localStorage.setItem('assurance-forge.workspace.v3', JSON.stringify({ open: { start: true, end: true, bottom: true }, size: { bottom: 26 } })),
  );
  await page.setViewportSize({ width: 1280, height: 1000 });
  await page.goto(`/?sample=${SAMPLE}&lang=${language}&agents=fake`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

for (const [language, made, tag, agents] of [
  ['en', 'Made by the agent with no name', 'by the agent with no name', /^From agents 1$/],
  ['ja', 'エージェント （名前なし） が', 'エージェント （名前なし）', /^エージェントから 1$/],
] as const) {
  test(`a proposal from an agent with no name is an agent's (${language})`, async ({ page }, info) => {
    await opened(page, language);
    const read = await call(page, 'element', { id: 'G3' });
    const state = (read.answer as { of: { state: string } }).of.state;
    const proposed = await call(page, 'propose', {
      commands: [{ command: 'setText', element: 'G3', field: 'Statement', text: 'The brake stops the car within 40 m.', language: 'en' }],
      state,
      why: WHY,
    });
    expect(proposed.code).toBeNull();
    const name = /^(Review|レビュー)( ?[(（]\d+[)）])?$/;
    await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
    await expect(panel(page)).toBeVisible();
    // Listed as an agent's, never as a person's.
    const row = panel(page).getByRole('option', { name: /^P1 ·/ });
    await expect(row).toContainText(tag);
    await row.click();
    const detail = page.getByTestId('review-proposal');
    await expect(detail).toContainText(made);
    await panel(page).getByRole('radio', { name: agents }).click();
    await expect(row).toHaveCount(1);
    // Its why is the agent's: not offered to change.
    await page.getByTestId('review-proposal-more').click();
    await expect(page.getByRole('menuitem', { name: /Remove|削除/ })).toBeVisible();
    await expect(page.getByTestId('review-proposal-why-edit')).toHaveCount(0);
    await page.keyboard.press('Escape');
    if (info.project.name === 'chromium') {
      await page.screenshot({ path: `${SHOTS}/unnamed-agent-${language}.png` });
      await detail.screenshot({ path: `${SHOTS}/unnamed-agent-detail-${language}.png` });
    }
  });
}
