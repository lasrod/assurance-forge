// A review in progress, and cancelling it (step 1 of
// docs/roadmap/review-progress.md, RP1 to RP13): the status bar says the
// active request's state whatever panel is open, and opens the Review tab
// at it; a node is checked once every pass of its profile has filed;
// Cancel review asks first only once something was picked up, with focus on
// Keep reviewing, and the core then refuses the agent's next filing
// (AF-MCP-024); a run that finishes is announced by one Notice, the notices
// of each filing held while it ran and let go when it goes quiet. The
// scripted agent's calls go to the core itself, in its worker
// (`?agents=fake`, `window.__assuranceForgeAgents.call`), as af-mcp's do.

import { expect, test, type Page } from '@playwright/test';
import { reviewRow } from './reviewRow';

const SAMPLE = 'prechecks.sacm.xmi';
const AGENT = 'Claude Code';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const strip = (page: Page) => page.getByTestId('review-request');
const reviewStatus = (page: Page) => page.getByTestId('review-status');
const agentNotice = (page: Page) => page.getByRole('region', { name: 'Agent notice' });
/**
 * Focus is not lost to the page: in the Review tab, where the strip was, or
 * where it was if the strip never had it (WebKit leaves a button pressed
 * with the mouse unfocused).
 */
const focusKept = (page: Page) =>
  page.evaluate(() => document.activeElement != null && document.activeElement !== document.body && !document.activeElement.closest('[data-testid="review-request"]'));

interface Reply {
  answer: Record<string, unknown> | null;
  code: string | null;
  arguments: string[];
}

/** A call of the scripted agent, in the af-mcp session `session`, answered on the core. */
const call = (page: Page, tool: string, args: Record<string, unknown> = {}, session = 's1') =>
  page.evaluate(([client, session, tool, args]) => window.__assuranceForgeAgents!.call(client, session, tool, args) as Promise<Reply>, [AGENT, session, tool, args] as const);

/** Agents (MCP) kept on, the case open with the fake link in. */
async function opened(page: Page, language = 'en') {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}&lang=${language}&agents=fake`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** Asks for a review of G3 alone, as the dialog's Ask does with its first choice. */
async function askForG3(page: Page) {
  await page.getByRole('tree', { name: /Argument Navigator|論証ナビゲーター/ }).getByRole('treeitem', { name: /\bG3( ?[,、]|$)/ }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
  await page.getByTestId('element-review-ask').click();
  await page.getByTestId('ask-review-ask').click();
  await expect(page.getByTestId('ask-review-ask')).toHaveCount(0);
  await expect(strip(page)).toBeVisible();
  // The shell is told the request before the agent reads it.
  await expect.poll(() => page.evaluate(() => window.__assuranceForgeAgents!.told().asked?.id ?? null)).toBe('R1');
}

/** G3's packet as the agent reads it: its reference and passes. */
async function g3Packet(page: Page, session = 's1') {
  const read = await call(page, 'review_packet', { node: 'G3' }, session);
  expect(read.code).toBeNull();
  const answer = read.answer as { packet_ref: string; packet: { passes: Array<{ id: string; guideline_ids: string[] }> } };
  return { ref: answer.packet_ref, passes: answer.packet.passes };
}

/** Files a finding in G3's pass at `index`: its reply. */
async function fileIn(page: Page, index: number, session = 's1') {
  const { ref, passes } = await g3Packet(page, session);
  const pass = passes[index]!;
  return call(page, 'file_finding', { packet: ref, pass: pass.id, guideline: pass.guideline_ids[0], problem: `Found in pass ${index + 1}.` }, session);
}

/** Marks G3's pass at `index` as having found nothing: its reply. */
async function markIn(page: Page, index: number, session = 's1') {
  const { ref, passes } = await g3Packet(page, session);
  return call(page, 'mark_nothing_found', { packet: ref, pass: passes[index]!.id }, session);
}

test('the status bar says the request is waiting, in progress, quiet, without agents or finished, and opens the Review tab', async ({ page }) => {
  await page.clock.install();
  await opened(page);
  await expect(reviewStatus(page)).toHaveCount(0);
  await askForG3(page);

  // Waiting: said in words, neutral.
  await expect(reviewStatus(page)).toHaveAttribute('data-state', 'waiting');
  await expect(reviewStatus(page)).toHaveText('Review R1: waiting for your agent');
  await expect(reviewStatus(page)).not.toHaveAttribute('data-tone');
  await expect(page.getByTestId('review-announced')).toHaveText('Review R1: waiting for your agent');

  // Whatever panel is open: from the Problems panel, it opens the Review tab at the request.
  await page.getByTestId('problem-counts').click();
  await expect(strip(page)).toBeHidden();
  await reviewStatus(page).click();
  await expect(strip(page)).toBeVisible();

  // Picked up: in progress, the count in an inline bar.
  expect((await call(page, 'review_request')).code).toBeNull();
  await expect(reviewStatus(page)).toHaveAttribute('data-state', 'working');
  await expect(reviewStatus(page)).toHaveAccessibleName('Review R1: started · 0 of 1 checked');
  await expect(reviewStatus(page).locator('.datum-progress-track')).toBeVisible();
  // One pass filed of a claim's: being checked, not checked (RP2).
  expect((await fileIn(page, 0)).code).toBeNull();
  await expect(strip(page).getByTestId('review-request-progress')).toHaveText('0 of 1 checked');

  // Quiet once the last call is more than two minutes ago, without a warning tone.
  await page.clock.fastForward('02:30');
  await expect(reviewStatus(page)).toHaveAttribute('data-state', 'quiet');
  await expect(reviewStatus(page)).toHaveText('Review R1: 0 of 1 checked, last activity 2 min ago · Checking G3');
  await expect(reviewStatus(page)).not.toHaveAttribute('data-tone', 'warning');
  await expect(page.getByTestId('review-announced')).toHaveText('Review R1: 0 of 1 checked, last activity 2 min ago · Checking G3');

  // Disconnected, as known: the link not listening, the pairing lost, agents off.
  await page.evaluate(() => window.__assuranceForgeAgents!.link({ listening: false, failed: 'AF-LINK-001' }));
  await expect(reviewStatus(page)).toHaveText("Review R1: agents can't connect");
  await expect(reviewStatus(page)).toHaveAttribute('data-tone', 'warning');
  // Paired once, then dialing again: lost. Before it was ever paired, the browser
  // dials until the agent is given the code, and that is waiting.
  await page.evaluate(() => window.__assuranceForgeAgents!.link({ listening: true, failed: null, pairing: { code: 'K7QM4TXD9PWRH2FB3NCE6V8GJA', state: 'connected', refused: null } }));
  await expect(reviewStatus(page)).toHaveAttribute('data-state', 'quiet');
  await page.evaluate(() => window.__assuranceForgeAgents!.link({ listening: true, failed: null, pairing: { code: 'K7QM4TXD9PWRH2FB3NCE6V8GJA', state: 'dialing', refused: null } }));
  await expect(reviewStatus(page)).toHaveText('Review R1: pairing lost');
  await page.evaluate(() => window.__assuranceForgeAgents!.link({ pairing: null }));
  await page.getByRole('menuitem', { name: 'Review', exact: true }).click();
  await page.getByRole('menu', { name: 'Review' }).getByRole('menuitem', { name: 'Agents…' }).click();
  const agents = page.getByRole('dialog', { name: 'Agents (MCP)' });
  const reach = agents.getByRole('checkbox', { name: 'Let my agents reach this case' });
  await reach.click();
  await expect(reach).not.toBeChecked();
  await expect(reviewStatus(page)).toHaveText('Review R1: agents are off');
  await expect(reviewStatus(page)).toHaveAttribute('data-tone', 'warning');
  await reach.click();
  await expect(reach).toBeChecked();
  await agents.getByTestId('agents-close').click();
  await expect(reviewStatus(page)).toHaveAttribute('data-state', 'quiet');

  // Every pass filed: finished, neutral.
  await expect.poll(() => page.evaluate(() => window.__assuranceForgeAgents!.told().asked?.id ?? null)).toBe('R1');
  const { passes } = await g3Packet(page);
  for (let index = 1; index < passes.length; index += 1) expect((await markIn(page, index)).code).toBeNull();
  await expect(reviewStatus(page)).toHaveAttribute('data-state', 'done');
  await expect(reviewStatus(page)).toHaveText('Review R1 finished: 1 of 1 checked');
  await expect(reviewStatus(page)).not.toHaveAttribute('data-tone');
  await expect(strip(page).getByTestId('review-request-dismiss')).toBeVisible();
});

test('the Review tab’s Checked counts as the request strip does (#850)', async ({ page }) => {
  await opened(page);
  await askForG3(page);
  expect((await call(page, 'review_request')).code).toBeNull();
  const checkedFilter = (name: string) => page.getByTestId('review-panel').getByRole('radio', { name, exact: true });
  const marked = async () => (await hook(page)).requested?.checked ?? null;
  const listed = page.getByTestId('review-panel').getByRole('listbox').getByRole('option');
  // Two passes of the claim's four filed, a finding and a mark: checked in
  // none, nor on the diagram; the mark listed under Checked as being checked.
  expect((await fileIn(page, 0)).code).toBeNull();
  expect((await markIn(page, 1)).code).toBeNull();
  await expect(strip(page).getByTestId('review-request-progress')).toHaveText('0 of 1 checked');
  await checkedFilter('Checked 0/12').click();
  await expect(page.getByTestId('review-coverage')).toHaveText('Checked: 0 of 12 elements · with findings: 1 · changed since: 0');
  await expect(listed).toHaveCount(1);
  await expect(listed.first()).toContainText('being checked');
  expect(await marked()).toEqual([]);
  await page.screenshot({ path: test.info().outputPath('checked-agrees-0.png') });
  // Every pass filed: checked in all three.
  const { passes } = await g3Packet(page);
  for (let index = 2; index < passes.length; index += 1) expect((await markIn(page, index)).code).toBeNull();
  await expect(strip(page).getByTestId('review-request-progress')).toHaveText('1 of 1 checked');
  await expect.poll(marked).toEqual(['G3']);
  await expect(checkedFilter('Checked 1/12')).toBeVisible();
  await expect(page.getByTestId('review-coverage')).toHaveText('Checked: 1 of 12 elements · with findings: 1 · changed since: 0');
  await expect(listed.first()).not.toContainText('being checked');
  await page.screenshot({ path: test.info().outputPath('checked-agrees.png') });

  // Asked for again (R2): what R1 filed is not R2's, so G3 is checked in
  // none of the three until every pass files again.
  await page.getByTestId('element-review-ask').click();
  await expect(page.getByTestId('ask-review-replaces')).toHaveText('Replaces R1.');
  await page.getByTestId('ask-review-ask').click();
  await expect(page.getByTestId('ask-review-ask')).toHaveCount(0);
  await expect(strip(page)).toContainText('Review request R2');
  await expect(strip(page).getByTestId('review-request-progress')).toHaveText('0 of 1 checked');
  await expect(checkedFilter('Checked 0/12')).toBeVisible();
  await expect(page.getByTestId('review-coverage')).toHaveText('Checked: 0 of 12 elements · with findings: 1 · changed since: 0');
  await expect(listed).toHaveCount(0);
  await expect(page.getByTestId('review-panel')).toContainText('No element has been checked yet.');
  await expect.poll(async () => (await hook(page)).requested).toEqual({ nodes: ['G3'], checked: [], being: [] });
  await page.screenshot({ path: test.info().outputPath('checked-agrees-r2.png') });
});

test('Cancel review acts at once while nothing is picked up, and says so', async ({ page }) => {
  await opened(page);
  await askForG3(page);
  await strip(page).getByTestId('review-request-cancel').click();
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await expect(strip(page)).toHaveCount(0);
  await expect(reviewStatus(page)).toHaveCount(0);
  await expect(page.getByTestId('status')).toHaveText('Review R1 cancelled. 0 findings kept.');
  // Said for a screen reader by the status line, a polite region, once; and focus is not lost to the page.
  await expect(page.getByTestId('status').locator('xpath=ancestor::*[@role="status"][1]')).toHaveText('Review R1 cancelled. 0 findings kept.');
  await expect(page.getByTestId('review-announced')).not.toHaveText('Review R1 cancelled. 0 findings kept.');
  await expect.poll(() => focusKept(page)).toBe(true);
  // Refused to the agent all the same.
  const refused = await call(page, 'review_packet', { node: 'G3' });
  expect([refused.code, refused.arguments]).toEqual(['AF-MCP-024', ['R1']]);
});

test('once picked up, Cancel review asks first with focus on Keep reviewing; then the next filing is refused and what was filed stays', async ({ page }) => {
  await opened(page);
  await askForG3(page);
  expect((await call(page, 'review_request')).code).toBeNull();
  const filed = await fileIn(page, 0);
  expect(filed.code).toBeNull();
  const kept = await g3Packet(page);

  const cancel = strip(page).getByTestId('review-request-cancel');
  await cancel.click();
  const ask = page.getByRole('dialog', { name: 'Cancel review R1? Nothing more is filed. 1 finding stays. Stop your agent in its own chat.' });
  await expect(ask).toBeVisible();
  await expect(ask.getByRole('button', { name: 'Keep reviewing' })).toBeFocused();
  // Keep reviewing keeps it, and focus goes back to the button.
  await ask.getByRole('button', { name: 'Keep reviewing' }).click();
  await expect(ask).toHaveCount(0);
  await expect(strip(page)).toBeVisible();
  await expect(cancel).toBeFocused();
  // Escape keeps it too.
  await cancel.click();
  await expect(ask).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(ask).toHaveCount(0);
  await expect(strip(page)).toBeVisible();

  await cancel.click();
  await ask.getByRole('button', { name: 'Cancel review' }).click();
  await expect(strip(page)).toHaveCount(0);
  await expect(page.getByTestId('status')).toHaveText('Review R1 cancelled. 1 finding kept.');
  await expect(reviewStatus(page)).toHaveCount(0);
  await expect.poll(() => focusKept(page)).toBe(true);

  // The agent's next filing fails, from the packet it already holds (RP6).
  const next = await call(page, 'mark_nothing_found', { packet: kept.ref, pass: kept.passes[1]!.id });
  expect([next.code, next.arguments]).toEqual(['AF-MCP-024', ['R1']]);
  // A plain read is answered; calling review_request does not lift it.
  expect((await call(page, 'element', { id: 'G3' })).code).toBeNull();
  expect((await call(page, 'review_request')).code).toBeNull();
  expect((await call(page, 'review_packet', { node: 'G3' })).code).toBe('AF-MCP-024');
  // The user sees the refusal with its code among the agent's requests.
  await page.getByRole('menuitem', { name: 'Review', exact: true }).click();
  await page.getByRole('menu', { name: 'Review' }).getByRole('menuitem', { name: 'Agents…' }).click();
  const listed = page.getByRole('dialog', { name: 'Agents (MCP)' }).getByTestId('agents-client');
  await expect(listed.locator('li').first()).toContainText('review_packet');
  await expect(listed.locator('li').first()).toContainText('refused (AF-MCP-024)');
  await page.getByRole('dialog', { name: 'Agents (MCP)' }).getByTestId('agents-close').click();
  // What was filed stays (RP9), in the core and in the Review tab.
  const id = filed.answer!.finding as string;
  const review = (await call(page, 'review')).answer as { findings: Array<{ id: string; status: string }> };
  expect(review.findings.map((finding) => finding.id)).toEqual([id]);
  const rows = page.getByTestId('review-panel').getByRole('listbox', { name: 'Review' }).getByRole('option');
  await expect(rows.and(reviewRow(page, id))).toHaveCount(1);
});

test('a run that finishes is announced by one Notice; the notices of its filings are held while it runs', async ({ page }) => {
  await opened(page);
  await askForG3(page);
  expect((await call(page, 'review_request')).code).toBeNull();
  const filed = await fileIn(page, 0);
  expect(filed.code).toBeNull();
  await expect(page.getByTestId('status')).toHaveText(`Claude Code filed ${filed.answer!.finding} on Goal G3`);
  // Held: no notice asks to view it while the review runs.
  await expect(agentNotice(page)).toHaveCount(0);
  const { passes } = await g3Packet(page);
  for (let index = 1; index < passes.length; index += 1) expect((await markIn(page, index)).code).toBeNull();
  // Finished: one Notice, with View.
  await expect(agentNotice(page)).toHaveCount(1);
  await expect(agentNotice(page)).toContainText('Review R1 finished: 1 of 1 checked');
  await expect(agentNotice(page)).not.toContainText('View it now?');
  await page.getByTestId('problem-counts').click();
  await agentNotice(page).getByRole('button', { name: 'View' }).click();
  await expect(agentNotice(page)).toHaveCount(0);
  await expect(strip(page)).toBeVisible();
  await expect(strip(page).getByTestId('review-request-dismiss')).toBeVisible();
});

test('the held notices are let go when the agent goes quiet', async ({ page }) => {
  await page.clock.install();
  await opened(page);
  await askForG3(page);
  expect((await call(page, 'review_request')).code).toBeNull();
  const filed = await fileIn(page, 0);
  expect(filed.code).toBeNull();
  await expect(agentNotice(page)).toHaveCount(0);
  await page.clock.fastForward('02:30');
  await expect(reviewStatus(page)).toHaveAttribute('data-state', 'quiet');
  await expect(agentNotice(page)).toContainText(`Claude Code filed ${filed.answer!.finding} on Goal G3. View it now?`);
});
