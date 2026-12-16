// A proposal changes the case only when the user accepts it (GP12, SR11 of
// the security plan; DL9, RA10, PP3, RT9). Previewing one, a person's or one
// an agent filed, and closing the preview leaves the case as it was: its
// text, as the page shows it and as an agent reads it, its revision, and
// whether it is saved. Only Accept applies it. The agent is the scripted one
// of `?agents=fake`, whose calls go to the core itself, in its worker, as
// af-mcp's do over either link.
//
// The case's revision is the core's state of the case (`Session::state`),
// which an agent's answers carry as `of.state` (MF13): opening, editing and
// closing a proposal does not move it. The revision the page draws, the
// test hook's, counts every document shown, a preview's too, and only goes
// up: it is not the case's.

import { expect, test, type Page } from '@playwright/test';

const SAMPLE = 'prechecks.sacm.xmi';
const AGENT = 'Claude Code';
const CASE_TEXT = 'Unintended braking is mitigated.';
const PROPOSED = 'Unintended braking is detected within 50 ms.';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const banner = (page: Page) => page.getByTestId('proposal-banner');
const statement = (page: Page) => page.getByTestId('element-statement');

interface Reply {
  answer: Record<string, unknown> | null;
  code: string | null;
  arguments: string[];
}

/** A call of the scripted agent, answered on the core. */
const call = (page: Page, tool: string, args: Record<string, unknown> = {}) =>
  page.evaluate(([client, tool, args]) => window.__assuranceForgeAgents!.call(client, 's1', tool, args) as Promise<Reply>, [AGENT, tool, args] as const);

/** Agents (MCP) kept on, the case open with the scripted agent's link in, G3 selected. */
async function opened(page: Page) {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}&lang=en&agents=fake`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /\bG3( ?[,、]|$)/ }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
}

/** G3 as an agent reads it from the core: the case's text and its state, whatever the page previews. */
async function agentReads(page: Page) {
  const read = await call(page, 'element', { id: 'G3' });
  expect(read.code).toBeNull();
  const answer = read.answer as { statement: string; of: { state: string } };
  return { statement: answer.statement, state: answer.of.state };
}

/** The case as it is: as an agent reads it, with its revision, and whether it is saved. */
async function theCase(page: Page) {
  return {
    ...(await agentReads(page)),
    modified: await page.getByTestId('modified').isVisible(),
  };
}

async function reviewTab(page: Page) {
  const name = /^Review( \(\d+\))?$/;
  await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
  await expect(page.getByTestId('review-panel')).toBeVisible();
}

/** Chooses P1 in the Review tab, which previews it (RT9). */
async function chooseP1(page: Page) {
  await reviewTab(page);
  await page.getByTestId('review-list').getByRole('option', { name: /^P1\b/ }).click();
  await expect(banner(page)).toContainText('Previewing P1');
}

/** Closes the preview: the case is shown again, as it was. */
async function closePreview(page: Page) {
  await page.getByTestId('proposal-close').click();
  await expect(banner(page)).toHaveCount(0);
  await expect(statement(page)).toHaveValue(CASE_TEXT);
  // Waited for: a change marked a render later would be missed by a read.
  await expect(page.getByTestId('modified')).toBeHidden();
}

/** Accepts P1, chosen in the Review tab. */
async function accept(page: Page) {
  await chooseP1(page);
  await page.getByTestId('review-proposal-accept').click();
  await expect(page.getByRole('dialog')).toContainText('Accept proposal P1');
  await page.getByTestId('proposal-accept-confirm').click();
  await expect(banner(page)).toHaveCount(0);
  await expect(page.getByTestId('status')).toHaveText('Proposal P1 accepted.');
}

/** What only Accept does: the case changed, and modified, as an agent reads it too. */
async function acceptedOver(page: Page, before: Awaited<ReturnType<typeof theCase>>) {
  await expect(statement(page)).toHaveValue(PROPOSED);
  await expect(page.getByTestId('modified')).toBeVisible();
  const after = await theCase(page);
  expect(after.statement).toBe(PROPOSED);
  expect(after.state).not.toBe(before.state);
  expect(after.modified).toBe(true);
}

test("a person's proposal, previewed and closed, leaves the case as it was, and only Accept applies it", async ({ page }) => {
  await opened(page);
  const before = await theCase(page);
  expect(before).toMatchObject({ statement: CASE_TEXT, modified: false });

  await page.getByTestId('element-review-propose').click();
  await expect(banner(page)).toContainText('Previewing P1');
  await statement(page).fill(PROPOSED);
  await page.locator('canvas.af-canvas').focus();
  await expect(page.getByTestId('proposal-commands')).toHaveText('Changes: 1');
  await expect.poll(async () => (await hook(page)).proposed?.changed).toEqual(['G3']);
  // Previewed, the page shows the proposal; the case is not changed.
  await expect(statement(page)).toHaveValue(PROPOSED);
  await expect(page.getByTestId('modified')).toBeHidden();
  expect(await agentReads(page)).toEqual({ statement: CASE_TEXT, state: before.state });

  await closePreview(page);
  expect(await theCase(page)).toEqual(before);

  // Chosen again in the Review tab, it is previewed again; closed, the same.
  await chooseP1(page);
  await expect(statement(page)).toHaveValue(PROPOSED);
  expect(await agentReads(page)).toEqual({ statement: CASE_TEXT, state: before.state });
  await closePreview(page);
  expect(await theCase(page)).toEqual(before);

  await accept(page);
  await acceptedOver(page, before);
});

test('a proposal an agent filed, previewed and closed, leaves the case as it was, and only Accept applies it', async ({ page }) => {
  await opened(page);
  const before = await theCase(page);
  expect(before).toMatchObject({ statement: CASE_TEXT, modified: false });

  // Filed by the agent: a proposal in the review; the case not changed.
  const proposed = await call(page, 'propose', {
    commands: [{ command: 'setText', element: 'G3', field: 'Statement', text: PROPOSED, language: 'en' }],
    state: before.state,
  });
  expect(proposed.code).toBeNull();
  expect(proposed.answer?.proposal).toBe('P1');
  const notice = page.getByRole('region', { name: 'Agent notice' });
  await expect(notice).toHaveText(/Claude Code proposed P1 for you to review\. View it now\?/);
  await expect(statement(page)).toHaveValue(CASE_TEXT);
  expect(await theCase(page)).toEqual(before);

  // Viewed, it is previewed on the diagram, as intended (RT9): the page
  // shows the case as it would leave it, and the case is not changed.
  await notice.getByRole('button', { name: 'View' }).click();
  await expect(banner(page)).toContainText('Previewing P1');
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
  await expect(statement(page)).toHaveValue(PROPOSED);
  await expect.poll(async () => (await hook(page)).proposed?.changed).toEqual(['G3']);
  await expect(page.getByTestId('modified')).toBeHidden();
  expect(await agentReads(page)).toEqual({ statement: CASE_TEXT, state: before.state });

  await closePreview(page);
  expect(await theCase(page)).toEqual(before);

  // Chosen again and closed: the same.
  await chooseP1(page);
  await expect(statement(page)).toHaveValue(PROPOSED);
  await closePreview(page);
  expect(await theCase(page)).toEqual(before);

  await accept(page);
  await acceptedOver(page, before);
});
