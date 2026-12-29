// The challenge round in the interface (G3 of docs/roadmap/challenge-round.md):
// Ask an agent to challenge… where Ask an agent to review… is, one request
// active of either kind, its strip counting what was challenged and what is
// open (CR10); the Review tab's Challenges filter, done challenges grouped by
// how each ended; a challenge ended as fixed, refuted with a reason, or
// recorded in the case as a counter goal, which Undo takes back and which
// shows the challenge open again (CR7); a person's kind of doubt (CR4); and
// the setting for when an agent may challenge, in Agents (MCP) (CR11). The
// agent is the scripted one of `?agents=fake`, whose calls go to the core.

import { expect, test, type Page } from '@playwright/test';
import { reviewRow } from './reviewRow';
import { wholeCase } from './wholeCase';

const SAMPLE = 'prechecks.sacm.xmi';
// Screenshots for the pull request, not compared: under test-results, which is not committed.
const SHOTS = 'test-results/cr-g3';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const strip = (page: Page) => page.getByTestId('review-request');
const panel = (page: Page) => page.getByTestId('review-panel');

interface Reply {
  answer: Record<string, unknown> | null;
  code: string | null;
  arguments: string[];
}

/** A call of the scripted agent Claude Code, answered on the core. */
const call = (page: Page, tool: string, args: Record<string, unknown> = {}) =>
  page.evaluate(([tool, args]) => window.__assuranceForgeAgents!.call('Claude Code', 's1', tool, args) as Promise<Reply>, [tool, args] as const);

async function opened(page: Page, language: 'en' | 'ja' = 'en', theme: 'light' | 'dark' = 'light', sample = SAMPLE) {
  await page.addInitScript(() => {
    localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] }));
    localStorage.setItem('assurance-forge.reviewer.v1', 'Ada');
    localStorage.setItem('assurance-forge.workspace.v3', JSON.stringify({ open: { start: true, end: true, bottom: true }, size: { bottom: 34 } }));
  });
  await page.setViewportSize({ width: 1280, height: 1000 });
  await page.goto(`/?sample=${sample}&lang=${language}&theme=${theme}&agents=fake`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  await expect.poll(() => page.evaluate(() => window.__assuranceForgeAgents!.setting().on)).toBe(true);
  // A case of several modules opens on them (#1304): these tests work in the whole case.
  await wholeCase(page, { ifModules: true });
}

async function select(page: Page, name: RegExp, id: string) {
  await page.getByRole('tree', { name: /Argument Navigator|論証ナビゲーター/ }).getByRole('treeitem', { name }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
}

async function clickNode(page: Page, id: string, button: 'left' | 'right') {
  const node = (await hook(page)).diagram!.diagram.nodes.find((candidate) => candidate.id === id)!;
  const box = (await canvas(page).boundingBox())!;
  const view = (await hook(page)).viewport!;
  await page.mouse.click(
    box.x + (node.bounds.x + node.bounds.width / 2) * view.scale + view.offsetX,
    box.y + (node.bounds.y + node.bounds.height / 2) * view.scale + view.offsetY,
    { button },
  );
}

const rightClickNode = (page: Page, id: string) => clickNode(page, id, 'right');

async function reviewTab(page: Page) {
  const name = /^(Review|レビュー)( ?[(（]\d+[)）])?$/;
  await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
  await expect(panel(page)).toBeVisible();
}

/** The packet of `node`, and its pass with SU.1. */
async function packet(page: Page, node: string) {
  const read = await call(page, 'review_packet', { node });
  expect(read.code).toBeNull();
  const answer = read.answer as { packet_ref: string; packet: { passes: Array<{ id: string; guideline_ids: string[] }> } };
  return { ref: answer.packet_ref, pass: answer.packet.passes.find((each) => each.guideline_ids.includes('SU.1'))!.id };
}

/** A challenge on `node` by the scripted agent: its id, or the refusal's code. */
async function challenge(page: Page, node: string, doubt: string, problem: string): Promise<Reply> {
  const read = await packet(page, node);
  return call(page, 'file_finding', { packet: read.ref, pass: read.pass, guideline: 'SU.1', problem, repair: 'Show it holds.', doubt });
}

interface Read {
  id: string;
  guidelines: string[];
  status: string;
  reviewer: string | null;
  doubt?: string;
  outcome?: string;
  counter_goal?: string;
  counter_goal_gone?: boolean;
}

/** The review's findings, as an agent reads them. */
const findings = async (page: Page) => ((await call(page, 'review')).answer as { findings: Read[] }).findings;

const filed = (reply: Reply) => {
  expect(reply.code).toBeNull();
  return (reply.answer as { finding: string }).finding;
};

/** A challenge by the person on the node selected, from Element Properties, with a kind of doubt. */
async function fileChallenge(page: Page, doubt: RegExp, problem: string) {
  await page.getByTestId('element-review').getByTestId('element-review-file').click();
  const dialog = page.getByRole('dialog');
  const choose = async (name: RegExp) => {
    await dialog.getByTestId('finding-doubt').getByRole('button').first().click();
    await page.getByRole('listbox').getByRole('option', { name }).click();
  };
  // Backed out of, a kind of doubt takes back the SU.1 it cited.
  await choose(/^Rebutting/);
  await expect(dialog.getByRole('radio', { name: /^SU\.1 / })).toBeChecked();
  await choose(/^None$/);
  await expect(dialog.getByRole('radio', { name: /^SU\.1 / })).not.toBeChecked();
  await choose(doubt);
  // A kind of doubt cites SU.1 where nothing else is chosen.
  await expect(dialog.getByRole('radio', { name: /^SU\.1 / })).toBeChecked();
  await page.getByTestId('finding-problem').fill(problem);
  await page.getByTestId('finding-file').click();
  await expect(page.getByRole('dialog')).toHaveCount(0);
}

/** Ends the challenge `id` as the Review tab asks: fixed, refuted with `note`, or recorded. */
async function end(page: Page, id: string, ending: RegExp, note = '') {
  await reviewRow(panel(page), id).click();
  await page.getByTestId('review-resolve-start').click();
  const form = page.getByTestId('review-challenge-resolve');
  await form.getByRole('radio', { name: ending }).check({ force: true });
  if (note) await form.getByTestId('review-resolve-note').fill(note);
  await form.getByTestId('review-challenge-end').click();
  await expect(form).toHaveCount(0);
}

async function viewMenu(page: Page, item: RegExp) {
  await page.getByTestId('review-view').click();
  await page.getByRole('menu').getByRole('menuitemcheckbox', { name: item }).or(page.getByRole('menu').getByRole('menuitemradio', { name: item })).click();
  if (await page.getByRole('menu').isVisible()) await page.keyboard.press('Escape');
  await expect(page.getByRole('menu')).toHaveCount(0);
}

test('a challenge request: asked as a review is, its strip counting what was challenged and what is open', async ({ page }) => {
  await opened(page);
  // Offered where Ask an agent to review… is: the element's menu and Element Properties.
  await select(page, /\bG2( ?[,、]|$)/, 'G2');
  await expect(page.getByTestId('element-challenge-ask')).toBeVisible();
  await rightClickNode(page, 'G2');
  const menu = page.getByRole('menu');
  await expect(menu.getByRole('menuitem', { name: 'Ask an agent to review…' })).toBeVisible();
  await menu.getByRole('menuitem', { name: 'Ask an agent to challenge…' }).click();
  const dialog = page.getByRole('dialog', { name: 'Ask an agent to challenge Goal G2' });
  // The same scopes as a review.
  await dialog.getByRole('radio', { name: 'It and everything under it (7 more)' }).check();
  await dialog.getByTestId('ask-review-ask').click();
  await expect(dialog).toHaveCount(0);
  await expect(page.getByTestId('status')).toHaveText('Challenge request R1 recorded. Ask your agent to challenge it.');

  await expect(strip(page)).toHaveAttribute('data-kind', 'challenge');
  await expect(strip(page)).toContainText('Challenge request R1');
  await expect(strip(page).getByTestId('review-request-what')).toHaveText('Goal G2 and the 7 under it');
  await expect(strip(page).getByTestId('review-request-progress')).toHaveText('0 of 8 challenged');
  await expect(strip(page).getByTestId('review-request-open')).toHaveText('0 open');
  const request = await call(page, 'review_request');
  expect((request.answer as { request: { kind: string } }).request.kind).toBe('challenge');

  await expect(page.getByTestId('review-status')).toHaveAccessibleName('Challenge R1: started · 0 of 8 challenged');
  expect((await call(page, 'review_request', { request: 'R1', reading: 'Sn1' })).code).toBeNull();
  await expect(page.getByTestId('review-status')).toContainText('Agent reports reading file for Sn1');

  // The agent challenges two nodes and finds nothing on a third.
  filed(await challenge(page, 'G4', 'rebutting', 'The claim may not hold in rain.'));
  filed(await challenge(page, 'Sn1', 'undermining', 'The test ran on a dry track.'));
  const sn2 = await packet(page, 'Sn2');
  expect((await call(page, 'mark_nothing_found', { packet: sn2.ref, challenge: true })).code).toBeNull();
  await expect(strip(page).getByTestId('review-request-progress')).toHaveText('3 of 8 challenged');
  await expect(strip(page).getByTestId('review-request-open')).toHaveText('2 open');

  // One request at a time, of either kind: asking for a review replaces it.
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await page.getByTestId('element-review-ask').click();
  const replacing = page.getByRole('dialog', { name: 'Ask an agent to review Goal G3' });
  await expect(replacing.getByTestId('ask-review-replaces')).toHaveText('Replaces R1.');
  await replacing.getByTestId('ask-review-ask').click();
  await expect(strip(page)).toHaveAttribute('data-kind', 'review');
  await expect(strip(page).getByTestId('review-request-progress')).toHaveText('0 of 1 checked');
  await expect(strip(page).getByTestId('review-request-open')).toHaveCount(0);
});

test('a challenge is offered on a node whose profile has SU.1: a Context too (#1024)', async ({ page }) => {
  await opened(page, 'en', 'light', 'sacm_example_core_argument.sacm.xmi');
  // SCCG's context profile has no SU.1; the core adds it, so a Context is challenged.
  await clickNode(page, 'ctx_1', 'left');
  await expect.poll(async () => (await hook(page)).selected).toBe('ctx_1');
  await expect(page.getByTestId('element-review-ask')).toBeVisible();
  await expect(page.getByTestId('element-challenge-ask')).toBeVisible();
  await rightClickNode(page, 'ctx_1');
  await expect(page.getByRole('menu').getByRole('menuitem', { name: 'Ask an agent to review…' })).toBeVisible();
  await expect(page.getByRole('menu').getByRole('menuitem', { name: 'Ask an agent to challenge…' })).toBeVisible();
  await page.keyboard.press('Escape');
  // A claim is.
  await clickNode(page, 'cl_top', 'left');
  await expect.poll(async () => (await hook(page)).selected).toBe('cl_top');
  await expect(page.getByTestId('element-challenge-ask')).toBeVisible();
});

test('a counter goal is not offered a challenge: its profile has no SU.1 (CR6)', async ({ page }) => {
  await opened(page, 'en', 'light', 'defeat.sacm.xmi');
  // CG1 challenges G2; the core would refuse it (AF-REVIEW-048).
  await rightClickNode(page, 'CG1');
  await expect(page.getByRole('menu').getByRole('menuitem', { name: 'Ask an agent to review…' })).toBeVisible();
  await expect(page.getByRole('menu').getByRole('menuitem', { name: 'Ask an agent to challenge…' })).toHaveCount(0);
  await page.keyboard.press('Escape');
  // The goal it challenges is.
  await rightClickNode(page, 'G2');
  await expect(page.getByRole('menu').getByRole('menuitem', { name: 'Ask an agent to challenge…' })).toBeVisible();
});

test('the Challenges filter, the three endings, a counter goal that Undo takes back, and a person’s kind of doubt', async ({ page }) => {
  await opened(page);
  await select(page, /\bG2( ?[,、]|$)/, 'G2');
  await page.getByTestId('element-challenge-ask').click();
  await page.getByRole('dialog').getByRole('radio', { name: 'It and everything under it (7 more)' }).check();
  await page.getByTestId('ask-review-ask').click();
  const rain = filed(await challenge(page, 'G4', 'rebutting', 'The claim may not hold in rain.'));
  const dry = filed(await challenge(page, 'Sn1', 'undermining', 'The test ran on a dry track.'));
  const wet = filed(await challenge(page, 'Sn2', 'undermining', 'Wet roads were not tested.'));
  // A person's challenge: a kind of doubt chosen in the finding dialog.
  await select(page, /\bG2( ?[,、]|$)/, 'G2');
  await fileChallenge(page, /^Undercutting/, 'The decomposition by speed misses a case.');
  const own = (await findings(page)).find((finding) => finding.reviewer === 'Ada')!;
  expect(own.doubt).toBe('undercutting');
  expect(own.guidelines).toEqual(['SU.1']);
  // An ordinary finding: no kind of doubt, not counted as a challenge.
  await page.getByTestId('element-review').getByTestId('element-review-file').click();
  await page.getByRole('dialog').getByRole('radio', { name: /^CL\.1 / }).check({ force: true });
  await page.getByTestId('finding-problem').fill('Vague.');
  await page.getByTestId('finding-file').click();

  await reviewTab(page);
  const filter = panel(page).getByRole('radiogroup').first();
  await expect(filter.getByRole('radio', { name: 'Challenges 4' })).toBeVisible();
  await filter.getByRole('radio', { name: 'Challenges 4' }).click();
  const rows = panel(page).getByRole('listbox', { name: 'Review' }).getByRole('option');
  await expect(rows).toHaveCount(4);
  // By kind of doubt: rebutting, undercutting, undermining.
  await viewMenu(page, /^By kind of doubt/);
  await expect(rows).toHaveText([new RegExp(`${rain} · `), new RegExp(`${own.id} · `), /F\d+ · /, /F\d+ · /]);
  await expect(rows.first()).toContainText('rebutting');

  // Fixed, then refuted: a reason is needed before it is taken.
  await end(page, rain, /^Fixed$/);
  await reviewRow(panel(page), dry).click();
  await page.getByTestId('review-resolve-start').click();
  const form = page.getByTestId('review-challenge-resolve');
  await form.getByRole('radio', { name: /^Refuted$/ }).check({ force: true });
  await expect(form.getByTestId('review-challenge-end')).toHaveAttribute('aria-disabled', 'true');
  await form.getByTestId('review-resolve-note').fill('Rain is covered by test T7.');
  await form.getByTestId('review-challenge-end').click();
  await expect(form).toHaveCount(0);

  // Recorded in the case: a counter goal on Sn2, one edit, selected.
  const before = (await hook(page)).revision!;
  await end(page, wet, /^Recorded in the case$/);
  await expect.poll(async () => (await hook(page))?.revision).toBe(before + 1);
  const recorded = (await findings(page)).find((finding) => finding.id === wet)!;
  expect([recorded.status, recorded.outcome]).toEqual(['resolved', 'recorded']);
  const counter = recorded.counter_goal!;
  await expect.poll(async () => (await hook(page)).diagram!.diagram.nodes.some((node) => node.id === counter)).toBe(true);
  await expect(page.getByTestId('status')).toContainText(`${wet} recorded as counter goal`);
  await expect(filter.getByRole('radio', { name: 'Challenges 1' })).toBeVisible();

  // Show done: grouped by how each ended, each with its count.
  await viewMenu(page, /^Show done/);
  const groups = panel(page).getByTestId('review-challenge-group');
  await expect(groups.locator('h4')).toHaveText(['Open 1', 'Fixed 1', 'Refuted 1', 'Recorded 1']);
  await expect(groups.and(page.locator('[data-state="refuted"]')).getByRole('option')).toHaveText([new RegExp(`${dry} · `)]);
  await groups.and(page.locator('[data-state="recorded"]')).getByRole('option').click();
  await expect(page.getByTestId('review-finding-resolved')).toHaveAttribute('data-outcome', 'recorded');
  await expect(page.getByTestId('review-finding-counter-goal')).toBeVisible();
  await expect(page.getByTestId('review-finding-open-again')).toHaveCount(0);

  // Not removed while its counter goal stands, and it says what to do first (#1853).
  await page.getByTestId('review-more').click();
  await page.getByRole('menuitem', { name: 'Remove…' }).click();
  await page.getByTestId('review-remove-confirm').click();
  // By the name it is drawn with, not its SACM id.
  expect(counter).not.toBe('CG1');
  await expect(panel(page).getByRole('alert')).toHaveText(`${wet} is recorded as Goal CG1. Remove Goal CG1 first.`);
  await page.screenshot({ path: `${SHOTS}/1853-remove-refused.png` });
  expect((await findings(page)).some((finding) => finding.id === wet)).toBe(true);
  await page.getByTestId('review-detail').getByRole('button', { name: 'Cancel', exact: true }).click();

  // Undo takes the counter goal back: the challenge is open again, and
  // the mark its check was given meanwhile goes, which the status says (#1854).
  await page.getByTestId('element-review').getByRole('button', { name: 'Mark nothing found' }).click();
  await expect(page.getByTestId('element-review').getByRole('button', { name: 'Mark nothing found' })).toHaveCount(0);
  await page.keyboard.press('Control+z');
  await expect(page.getByTestId('status')).toHaveText(/^Undone\. .+ of Solution Sn2: mark removed, a finding is open\.$/);
  await expect(page.getByTestId('element-review')).toContainText('1 open finding');
  await page.screenshot({ path: `${SHOTS}/1854-undone.png` });
  await expect.poll(async () => (await hook(page)).diagram!.diagram.nodes.some((node) => node.id === counter)).toBe(false);
  await expect(groups.locator('h4')).toHaveText(['Open 2', 'Fixed 1', 'Refuted 1', 'Recorded 0']);
  await reviewRow(groups.and(page.locator('[data-state="open"]')), wet).click();
  await expect(page.getByTestId('review-finding-open-again')).toBeVisible();
  await expect(page.getByTestId('review-resolve-start')).toBeVisible();
  await expect(filter.getByRole('radio', { name: 'Challenges 2' })).toBeVisible();
  expect((await findings(page)).find((finding) => finding.id === wet)!.counter_goal_gone).toBe(true);
});

test('a challenge ended, or its ending cancelled, by keyboard leaves focus on what is still there (#1043)', async ({ page }) => {
  await opened(page);
  await select(page, /\bG2( ?[,、]|$)/, 'G2');
  await fileChallenge(page, /^Undercutting/, 'The decomposition by speed misses a case.');
  await reviewTab(page);
  await panel(page).getByRole('listbox', { name: 'Review' }).getByRole('option').first().click();
  const start = page.getByTestId('review-resolve-start');
  await start.focus();
  await page.keyboard.press('Enter');
  const form = page.getByTestId('review-challenge-resolve');
  await expect(form.getByRole('radio', { name: /^Fixed$/ })).toBeFocused();
  // Cancelled: back on Resolve…, which opened it.
  await form.getByRole('button', { name: 'Cancel' }).focus();
  await page.keyboard.press('Enter');
  await expect(form).toHaveCount(0);
  await expect(start).toBeFocused();
  // By mouse too, where a click focuses nothing (WebKit).
  await start.click();
  await form.getByRole('button', { name: 'Cancel' }).click();
  await expect(form).toHaveCount(0);
  await expect(start).toBeFocused();
  // Ended with Enter: on the finding's heading, which says how it ended.
  await page.keyboard.press('Enter');
  await form.getByTestId('review-resolve-note').focus();
  await page.keyboard.press('Enter');
  await expect(form).toHaveCount(0);
  const heading = page.getByTestId('review-finding').locator('h3');
  await expect(heading).toBeFocused();
  await expect(heading).toContainText('fixed');
  expect(await page.evaluate(() => document.activeElement?.tagName)).not.toBe('BODY');
});

test('when an agent may challenge is set in Agents (MCP), kept, and taken by the core', async ({ page }) => {
  await opened(page);
  await page.getByRole('menuitem', { name: 'Review', exact: true }).click();
  await page.getByRole('menu', { name: 'Review' }).getByRole('menuitem', { name: 'Agents…' }).click();
  const setting = page.getByRole('dialog', { name: 'Agents (MCP)' }).getByTestId('agents-challenges');
  await expect(setting.getByRole('radio', { name: 'When I ask' })).toBeChecked();
  // Without a request, an agent's challenge is refused.
  expect((await challenge(page, 'G3', 'rebutting', 'May not hold.')).arguments).toEqual(['whenAsked', 'G3']);
  // Shown once the core has it.
  await setting.getByRole('radio', { name: 'While it builds' }).click({ force: true });
  await expect(setting.getByRole('radio', { name: 'While it builds' })).toBeChecked();
  await expect.poll(() => page.evaluate(() => localStorage.getItem('assurance-forge.agent-challenges.v1'))).toBe('whileBuilding');
  filed(await challenge(page, 'G3', 'rebutting', 'May not hold.'));
  await setting.getByRole('radio', { name: 'Never' }).click({ force: true });
  await expect(setting.getByRole('radio', { name: 'Never' })).toBeChecked();
  expect((await challenge(page, 'G3', 'rebutting', 'Again.')).arguments).toEqual(['never', 'G3']);
  // Each choice says what it means behind its (?).
  await setting.getByTestId('agents-challenges-tip-never').click();
  await expect(page.getByText('An agent files no challenge and proposes no counter goal or counter evidence.', { exact: false })).toBeVisible();
  await page.keyboard.press('Escape');

  await page.reload();
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(() => page.evaluate(() => window.__assuranceForgeAgents!.setting().on)).toBe(true);
  expect((await challenge(page, 'G3', 'rebutting', 'Again.')).arguments).toEqual(['never', 'G3']);
});

for (const language of ['en', 'ja'] as const) {
  for (const theme of ['light', 'dark'] as const) {
    test(`screenshots for the pull request (${language}, ${theme})`, async ({ page }) => {
      const shot = (name: string) => `${SHOTS}/${name}-${language}-${theme}.png`;
      await opened(page, language, theme);
      await rightClickNode(page, 'G2');
      await page.getByRole('menu').screenshot({ path: shot('menu') });
      await page.keyboard.press('Escape');
      await select(page, /\bG2( ?[,、]|$)/, 'G2');
      await page.getByTestId('element-challenge-ask').click();
      await page.getByRole('dialog').getByRole('radio').nth(1).check({ force: true });
      await page.getByTestId('ask-review-ask').click();
      const rain = filed(await challenge(page, 'G4', 'rebutting', 'The claim may not hold in rain.'));
      const dry = filed(await challenge(page, 'Sn1', 'undermining', 'The test ran on a dry track.'));
      const wet = filed(await challenge(page, 'Sn2', 'undermining', 'Wet roads were not tested.'));
      filed(await challenge(page, 'Sn3', 'undermining', 'The sensor was not the production part.'));
      await reviewTab(page);
      await expect(strip(page).getByTestId('review-request-open')).toBeVisible();
      await strip(page).screenshot({ path: shot('strip') });

      await panel(page).getByRole('radiogroup').first().getByRole('radio').nth(3).click();
      const rows = panel(page).getByRole('listbox').getByRole('option');
      await expect(rows).toHaveCount(4);
      await rows.filter({ hasText: `${dry} ·` }).click();
      await page.getByTestId('review-resolve-start').click();
      const form = page.getByTestId('review-challenge-resolve');
      await form.getByRole('radio').nth(1).check({ force: true });
      await page.getByTestId('review-detail').screenshot({ path: shot('ending') });
      await form.getByTestId('review-resolve-note').fill(language === 'en' ? 'Rain is covered by test T7.' : '雨天は試験 T7 で確認済み。');
      await form.getByTestId('review-challenge-end').click();
      await rows.filter({ hasText: `${rain} ·` }).click();
      await page.getByTestId('review-resolve-start').click();
      await form.getByTestId('review-challenge-end').click();
      await rows.filter({ hasText: `${wet} ·` }).click();
      await page.getByTestId('review-resolve-start').click();
      await form.getByRole('radio').nth(2).check({ force: true });
      await form.getByTestId('review-challenge-end').click();
      await expect(form).toHaveCount(0);
      await reviewTab(page);
      await page.getByTestId('review-view').click();
      await page.getByRole('menu').getByRole('menuitemcheckbox').first().click();
      if (await page.getByRole('menu').isVisible()) await page.keyboard.press('Escape');
      await expect(panel(page).getByTestId('review-challenge-group')).toHaveCount(4);
      await panel(page).screenshot({ path: shot('groups') });

      await page.getByRole('menuitem', { name: language === 'en' ? 'Review' : 'レビュー', exact: true }).click();
      await page.getByRole('menu').getByRole('menuitem', { name: /^(Agents…|エージェント…)$/ }).click();
      await expect(page.getByTestId('agents-challenges')).toBeVisible();
      await page.getByRole('dialog').screenshot({ path: shot('setting') });
    });
  }
}
