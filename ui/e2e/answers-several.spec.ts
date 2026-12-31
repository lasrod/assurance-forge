// A proposal that answers several findings (#1929): each is seen and ticked
// before it is accepted, those the user leaves open stay open, and Undo opens
// again what the accept resolved. The agent is the scripted one of
// `?agents=fake`, whose calls go to the core itself.

import { expect, test, type Page } from '@playwright/test';
import { reviewRow } from './reviewRow';

const panel = (page: Page) => page.getByTestId('review-panel');

interface Reply {
  answer: Record<string, unknown> | null;
  code: string | null;
  arguments: string[];
}

const call = async (page: Page, tool: string, args: Record<string, unknown> = {}) => {
  const reply = await page.evaluate(([tool, args]) => window.__assuranceForgeAgents!.call('Claude Code', 's1', tool, args) as Promise<Reply>, [tool, args] as const);
  expect(reply.code).toBeNull();
  return reply.answer!;
};

async function opened(page: Page, language: 'en' | 'ja') {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await page.addInitScript(() =>
    localStorage.setItem('assurance-forge.workspace.v3', JSON.stringify({ open: { start: true, end: true, bottom: true }, size: { bottom: 45 } })),
  );
  await page.setViewportSize({ width: 1280, height: 1000 });
  await page.goto(`/?sample=prechecks.sacm.xmi&lang=${language}&agents=fake`);
  await expect.poll(() => page.evaluate(() => window.__assuranceForge?.revision ?? null)).toBe(1);
}

/** Three findings on G3 by the agent: their ids. */
async function filed(page: Page): Promise<string[]> {
  const read = (await call(page, 'review_packet', { node: 'G3' })) as unknown as { packet_ref: string; packet: { passes: Array<{ id: string; guideline_ids: string[] }> } };
  const pass = read.packet.passes[0]!;
  const ids: string[] = [];
  for (const problem of ['Vague.', 'Names no road.', 'States no speed.']) {
    const made = await call(page, 'file_finding', { packet: read.packet_ref, pass: pass.id, guideline: pass.guideline_ids[0], problem });
    ids.push(made.finding as string);
  }
  return ids;
}

/** A proposal by the agent that rewords G3, answering `answers`: its id. */
async function proposed(page: Page, answers: string[], after?: string): Promise<string> {
  const { of } = (await call(page, 'review')) as unknown as { of: { state: string } };
  const made = await call(page, 'propose', {
    commands: [{ command: 'setText', element: 'G3', field: 'Statement', text: after ? 'The brake stops the car within 38 m.' : 'The brake stops the car within 40 m.', language: 'en' }],
    state: of.state,
    answers,
    ...(after && { after }),
    why: 'States the distance.',
  });
  return made.proposal as string;
}

async function openTab(page: Page) {
  const name = /^(Review|レビュー)/;
  await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
  await expect(panel(page)).toBeVisible();
}

/** The findings' statuses, as an agent reads them. */
const statuses = async (page: Page) => ((await call(page, 'review')).findings as Array<{ status: string }>).map((each) => each.status);

test('a proposal that answers three resolves them but the one left open, from the keyboard, and Undo opens them again', async ({ page }) => {
  await opened(page, 'en');
  const ids = await filed(page);
  const id = await proposed(page, ids);
  await openTab(page);
  // One row, under the first it answers, naming them all.
  const row = reviewRow(panel(page), id);
  await expect(row).toHaveCount(1);
  await expect(row).toContainText('for findings F1, F2, F3');
  await row.click();
  await expect(page.getByTestId('review-proposal-answers')).toHaveText('For findings F1, F2, F3');
  await expect(page.getByTestId('proposal-banner')).toContainText('for findings F1, F2, F3');
  const group = page.getByRole('group', { name: 'Findings that accepting resolves' });
  await expect(group.getByRole('checkbox')).toHaveCount(3);
  for (const box of await group.getByRole('checkbox').all()) await expect(box).toBeChecked();

  const second = group.getByRole('checkbox', { name: 'Resolve F2: Names no road.' });
  await second.focus();
  await page.keyboard.press('Space');
  await expect(second).not.toBeChecked();
  // Accepted from where the user is, and nothing asked.
  await page.keyboard.press('Control+Enter');
  await expect.poll(() => statuses(page)).toEqual(['resolved', 'open', 'resolved']);
  await expect(page.getByRole('dialog')).toHaveCount(0);
  // Accepted, there is nothing left to choose.
  await expect(group).toHaveCount(0);

  await page.keyboard.press('Control+z');
  await expect.poll(() => statuses(page)).toEqual(['open', 'open', 'open']);
});

test('accepting several asks about each finding they answer, as it was left beside its proposal', async ({ page }) => {
  await opened(page, 'ja');
  const ids = await filed(page);
  const first = await proposed(page, ids.slice(0, 2));
  await proposed(page, ids.slice(1), first);
  await openTab(page);
  await reviewRow(panel(page), first).click();
  await page.getByTestId('proposal-resolve-F1').uncheck();
  await page.getByTestId('review-proposal-accept-chain').click();
  const dialog = page.getByRole('dialog');
  const boxes = dialog.getByRole('group', { name: '承認すると解決済みになる指摘' }).getByRole('checkbox');
  // F2, which both answer, once.
  await expect(boxes).toHaveCount(3);
  await expect(boxes.nth(0)).not.toBeChecked();
  await expect(boxes.nth(1)).toBeChecked();
  await dialog.getByRole('checkbox', { name: 'F3 を解決済みにする：States no speed.' }).uncheck();
  await dialog.getByTestId('proposal-accept-confirm').click();
  await expect.poll(() => statuses(page)).toEqual(['open', 'resolved', 'open']);
});
