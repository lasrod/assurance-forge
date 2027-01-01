// A finding its agent amended or withdrew while the review was under way
// (#997): the list says amended, the detail keeps what it said before, and a
// withdrawn one is done, under Show done with the other withdrawn ones,
// never counted open. The agent is the scripted one of `?agents=fake`, whose
// calls go to the core itself.

import { expect, test, type Page } from '@playwright/test';
import { reviewRow } from './reviewRow';

const SAMPLE = 'prechecks.sacm.xmi';
// Screenshots for the pull request, not compared: under test-results, which is not committed.
const SHOTS = 'test-results/997';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const panel = (page: Page) => page.getByTestId('review-panel');

interface Reply {
  answer: Record<string, unknown> | null;
  code: string | null;
  arguments: string[];
}

/** A call of the scripted agent Claude Code, answered on the core. */
const call = (page: Page, tool: string, args: Record<string, unknown> = {}) =>
  page.evaluate(([tool, args]) => window.__assuranceForgeAgents!.call('Claude Code', 's1', tool, args) as Promise<Reply>, [tool, args] as const);

async function opened(page: Page, language: 'en' | 'ja') {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await page.addInitScript(() =>
    localStorage.setItem('assurance-forge.workspace.v3', JSON.stringify({ open: { start: true, end: true, bottom: true }, size: { bottom: 30 } })),
  );
  await page.setViewportSize({ width: 1280, height: 1000 });
  await page.goto(`/?sample=${SAMPLE}&lang=${language}&agents=fake`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

/** A finding on G3 in its packet's first pass, by the scripted agent: its id. */
async function filed(page: Page, problem: string): Promise<string> {
  const read = await call(page, 'review_packet', { node: 'G3' });
  expect(read.code).toBeNull();
  const packet = read.answer as { packet_ref: string; packet: { passes: Array<{ id: string; guideline_ids: string[] }> } };
  const pass = packet.packet.passes[0];
  const reply = await call(page, 'file_finding', { packet: packet.packet_ref, pass: pass.id, guideline: pass.guideline_ids[0], problem, repair: 'Cite clippy.toml.' });
  expect(reply.code).toBeNull();
  return (reply.answer as { finding: string }).finding;
}

/** The finding `id` as the review has it, read by the agent. */
const kept = async (page: Page, id: string) => ((await call(page, 'review')).answer as { findings: Array<{ id: string }> }).findings.find((each) => each.id === id);

async function reviewTab(page: Page) {
  const name = /^(Review|レビュー)( ?[(（]\d+[)）])?$/;
  await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
  await expect(panel(page)).toBeVisible();
}

for (const [language, amendedTag, earlier, withdrawnTag, withdrawnBy, showDone] of [
  ['en', 'amended', 'History', 'withdrawn', 'Withdrawn by the agent Claude Code', /^Show done/],
  ['ja', '訂正済み', '履歴', '取り下げ済み', 'エージェント Claude Code が', /^完了も表示/],
] as const) {
  test(`a finding its agent amended keeps what it said, and one withdrawn is done (${language})`, async ({ page }, info) => {
    await opened(page, language);
    const first = await filed(page, 'Cites crates/sacm/clippy.toml.');
    const second = await filed(page, 'Filed by mistake.');
    const amended = await call(page, 'amend_finding', { finding: first, problem: 'Cites clippy.toml at the repository root.' });
    expect(amended.code).toBeNull();
    const withdrawn = await call(page, 'withdraw_finding', { finding: second });
    expect(withdrawn.code).toBeNull();
    await reviewTab(page);

    // The amended finding waits, tagged amended; the withdrawn one is not listed.
    const row = reviewRow(panel(page), first);
    await expect(row).toContainText(amendedTag);
    await expect(reviewRow(panel(page), second)).toHaveCount(0);
    await row.click();
    const detail = page.getByTestId('review-finding');
    await expect(page.getByTestId('review-finding-problem')).toHaveText('Cites clippy.toml at the repository root.');
    // Its history, collapsed (#1031), opened.
    const before = page.getByTestId('review-finding-amended');
    const history = before.getByRole('button', { name: earlier });
    await expect(history).toHaveAttribute('aria-expanded', 'false');
    await history.click();
    await expect(history).toHaveAttribute('aria-expanded', 'true');
    await expect(before).toContainText('Cites crates/sacm/clippy.toml.');
    await expect(page.getByTestId('review-finding-earlier')).toHaveCount(1);
    if (info.project.name === 'chromium') {
      await detail.screenshot({ path: `${SHOTS}/amended-detail-${language}.png` });
    }

    // Under Show done: the withdrawn one, last, tagged and said as withdrawn.
    await page.getByTestId('review-view').click();
    await page.getByRole('menuitemcheckbox', { name: showDone }).click();
    if (await page.getByRole('menu').isVisible()) await page.keyboard.press('Escape');
    const gone = reviewRow(panel(page), second);
    await expect(gone).toContainText(withdrawnTag);
    const options = panel(page).getByRole('option');
    await expect(options.last()).toHaveAccessibleName(new RegExp(`^${second}(: ?|： ?)`));
    await gone.click();
    await expect(page.getByTestId('review-finding-withdrawn')).toContainText(withdrawnBy);
    // Its withdrawal stays: the person does not reopen it.
    await expect(page.getByTestId('review-reopen')).toHaveCount(0);
    await expect(page.getByTestId('review-finding-problem')).toHaveText('Filed by mistake.');
    if (info.project.name === 'chromium') {
      await page.screenshot({ path: `${SHOTS}/withdrawn-${language}.png` });
      await page.getByTestId('review-finding').screenshot({ path: `${SHOTS}/withdrawn-detail-${language}.png` });
    }
  });
}

test('a finding the person resolved is not amended by its agent', async ({ page }) => {
  await opened(page, 'en');
  const id = await filed(page, 'Vague.');
  await reviewTab(page);
  await reviewRow(panel(page), id).click();
  await page.getByTestId('review-resolve-start').click();
  await page.getByTestId('review-resolve-note').fill('Reworded.');
  await page.getByTestId('review-resolve').click();
  await expect.poll(async () => (await call(page, 'amend_finding', { finding: id, problem: 'Too late.' })).code).toBe('AF-REVIEW-055');
});

test('a finding amended while its Resolve form is open is not resolved until it is read as it is (#1800)', async ({ page }) => {
  await opened(page, 'en');
  const id = await filed(page, 'Cites crates/sacm/clippy.toml.');
  await reviewTab(page);
  await reviewRow(panel(page), id).click();
  await page.getByTestId('review-resolve-start').click();
  await page.getByTestId('review-resolve-note').fill('Cited.');
  const amended = await call(page, 'amend_finding', { finding: id, problem: 'Cites a file there is not.' });
  expect(amended.code).toBeNull();
  await expect(page.getByTestId('review-finding-problem')).toHaveText('Cites a file there is not.');
  await page.getByTestId('review-resolve').click();
  await expect(panel(page).getByRole('alert')).toHaveText(`${id} has changed since you opened this form. Read it again before you decide.`);
  expect(await kept(page, id)).toMatchObject({ status: 'open' });
  // What was typed is kept, and pressing again resolves it as it is now.
  await expect(page.getByTestId('review-resolve-note')).toHaveValue('Cited.');
  await page.getByTestId('review-resolve').click();
  await expect(page.getByTestId('review-resolve')).toHaveCount(0);
  await expect(panel(page).getByRole('alert')).toHaveCount(0);
  expect(await kept(page, id)).toMatchObject({ problem: 'Cites a file there is not.', status: 'resolved' });
  await expect(page.getByTestId('review-finding')).toContainText('Cited.');
});

test('a finding amended while it is edited keeps the amendment until it is saved again (#1800)', async ({ page }) => {
  await opened(page, 'en');
  const id = await filed(page, 'Vague.');
  await reviewTab(page);
  await reviewRow(panel(page), id).click();
  await page.getByTestId('review-more').click();
  await page.getByRole('menuitem', { name: 'Edit…', exact: true }).click();
  const dialog = page.getByRole('dialog');
  await dialog.locator('textarea[data-testid="finding-repair"]').fill('Mine.');
  expect((await call(page, 'amend_finding', { finding: id, problem: 'Cites a file there is not.' })).code).toBeNull();
  await page.getByTestId('finding-file').click();
  await expect(page.getByTestId('finding-refusal')).toHaveText(`${id} has changed since you opened this form. Read it again before you decide.`);
  expect(await kept(page, id)).toMatchObject({ problem: 'Cites a file there is not.' });
  // What was typed is kept, and saving again is of the finding as it is now.
  await expect(dialog.locator('textarea[data-testid="finding-repair"]')).toHaveValue('Mine.');
  await expect(page.getByTestId('review-finding-problem')).toHaveText('Cites a file there is not.');
  await page.getByTestId('finding-file').click();
  await expect(dialog).toHaveCount(0);
  expect(await kept(page, id)).toMatchObject({ problem: 'Vague.', repair: 'Mine.' });
});
