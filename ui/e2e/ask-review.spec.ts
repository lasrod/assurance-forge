// Asking the user's own agent to review, and View ▸ Development mode
// (milestone 5, step 2; DL16 to DL18): the review packet is offered only in
// Development mode, kept per user; Ask an agent to review… is offered while
// Agents (MCP) is on, records a review request with the nodes it covers,
// hands it and the selection to the shell for `review_request`, and shows
// it in the Review tab, with how far it has come, and on the diagram, until
// it is cancelled. The review keeps it: a report saved and opened again
// brings it back. Asking copies nothing: Copy the request for your agent
// puts what to ask on the clipboard when the user chooses it (R9), and Turn
// on agents turns Agents (MCP) on from the strip (R10). A build for the
// tests stands a link in with `?agents=fake`.

import { expect, test, type Locator, type Page } from '@playwright/test';
import { readFileSync } from 'node:fs';

const SAMPLE = 'prechecks.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const told = (page: Page) => page.evaluate(() => window.__assuranceForgeAgents!.told());
const strip = (page: Page) => page.getByTestId('review-request');
const requested = async (page: Page) => (await hook(page)).requested ?? null;

declare global {
  interface Window {
    /** What the page wrote to the clipboard, where the test stands one in. */
    __copied?: string[];
  }
}

async function opened(page: Page, query = '&lang=en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** Agents (MCP) kept on, the fake link in, and a clipboard that records anything written to it. */
async function withAgents(page: Page, language = 'en', development = false) {
  await page.addInitScript((development) => {
    localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] }));
    if (development) localStorage.setItem('assurance-forge.development.v1', 'true');
    window.__copied = [];
    Object.defineProperty(navigator, 'clipboard', {
      configurable: true,
      value: {
        writeText: async (text: string) => {
          window.__copied!.push(text);
        },
      },
    });
  }, development);
  await opened(page, `&lang=${language}&agents=fake`);
}

async function select(page: Page, name: RegExp, id: string) {
  await page.getByRole('tree', { name: /Argument Navigator|論証ナビゲーター/ }).getByRole('treeitem', { name }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
}

async function toggleDevelopment(page: Page) {
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await page.getByRole('menuitemcheckbox', { name: 'Development mode', exact: true }).click();
  await page.keyboard.press('Escape');
}

/** Asks for the node selected, as the dialog's Ask does with its first choice: the element alone. */
async function askForSelected(page: Page) {
  await page.getByTestId('element-review-ask').click();
  await page.getByTestId('ask-review-ask').click();
  await expect(page.getByTestId('ask-review-ask')).toHaveCount(0);
}

/** Files a finding on the node selected, as the user does. */
async function fileFinding(page: Page) {
  await page.getByTestId('element-review-file').click();
  await page.getByRole('dialog').getByRole('radio', { name: /^CL\.1 / }).check({ force: true });
  await page.getByTestId('finding-problem').fill('Acceptably safe by whose measure?');
  await page.getByTestId('finding-file').click();
  await expect(page.getByTestId('finding-file')).toHaveCount(0);
}

async function rightClickNode(page: Page, id: string) {
  const node = (await hook(page)).diagram!.diagram.nodes.find((candidate) => candidate.id === id)!;
  const box = (await canvas(page).boundingBox())!;
  const view = (await hook(page)).viewport!;
  await page.mouse.click(
    box.x + (node.bounds.x + node.bounds.width / 2) * view.scale + view.offsetX,
    box.y + (node.bounds.y + node.bounds.height / 2) * view.scale + view.offsetY,
    { button: 'right' },
  );
}

test('the review packet is offered only in Development mode, which is kept per user', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  const review = page.getByTestId('element-review');
  // Off by default: the rest of the Review section stays.
  await expect(review.getByTestId('element-review-file')).toBeVisible();
  await expect(review.getByTestId('element-review-passes')).toBeVisible();
  await expect(review.getByTestId('element-review-packet')).toHaveCount(0);
  expect(await page.evaluate(() => localStorage.getItem('assurance-forge.development.v1'))).toBeNull();

  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  const item = page.getByRole('menuitemcheckbox', { name: 'Development mode', exact: true });
  await expect(item).toHaveAttribute('aria-checked', 'false');
  await item.click();
  await page.keyboard.press('Escape');
  await review.getByTestId('element-review-packet').click();
  await expect(page.getByTestId('packet-dialog')).toBeVisible();
  await page.getByRole('dialog').getByRole('button', { name: 'Close' }).click();

  // Kept: the next session has it on.
  await page.reload();
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await expect(review.getByTestId('element-review-packet')).toBeVisible();
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await expect(page.getByRole('menuitemcheckbox', { name: 'Development mode', exact: true })).toHaveAttribute('aria-checked', 'true');
  await page.keyboard.press('Escape');
  await toggleDevelopment(page);
  await expect(review.getByTestId('element-review-packet')).toHaveCount(0);
  expect(await page.evaluate(() => localStorage.getItem('assurance-forge.development.v1'))).toBe('false');
});

test('Ask an agent to review… is not offered while Agents (MCP) is off', async ({ page }) => {
  await opened(page, '&lang=en&agents=fake');
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await expect(page.getByTestId('element-review-file')).toBeVisible();
  await expect(page.getByTestId('element-review-ask')).toHaveCount(0);
  // Nothing is handed to the shell either.
  expect(await told(page)).toEqual({ asked: null, selected: null });
});

test('what is handed to an agent is grouped apart and carries the agent’s mark, here and in the node’s menu (#1305)', async ({ page }) => {
  await withAgents(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  const review = page.getByTestId('element-review');
  const byHand = review.getByRole('group', { name: 'By hand' });
  const toAgent = review.getByRole('group', { name: 'By an agent' });
  await expect(byHand.getByRole('button')).toHaveText(['New finding…', 'Propose a change…']);
  await expect(toAgent.getByRole('button')).toHaveText(['Ask an agent to review…', 'Ask an agent to challenge…']);
  // One mark, on each command that asks an agent, and on none done by hand; not part of the name.
  await expect(toAgent.locator('button svg.lucide-bot')).toHaveCount(2);
  await expect(review.locator('svg.lucide-bot')).toHaveCount(2);
  await expect(toAgent.getByRole('button', { name: 'Ask an agent to review…', exact: true })).toBeVisible();
  await rightClickNode(page, 'G3');
  const menu = page.getByRole('menu');
  await expect(menu.getByRole('menuitem', { name: 'Ask an agent to review…', exact: true }).locator('svg.lucide-bot')).toHaveCount(1);
  await expect(menu.getByRole('menuitem', { name: 'Ask an agent to challenge…', exact: true }).locator('svg.lucide-bot')).toHaveCount(1);
  await expect(menu.locator('svg.lucide-bot')).toHaveCount(2);
  await page.keyboard.press('Escape');
});

test('asking records the request, shows it in the Review tab and on the diagram, and copies nothing', async ({ page }) => {
  await withAgents(page);
  await select(page, /\bG2( ?[,、]|$)/, 'G2');
  // The selection is handed to the shell for review_request.
  await expect.poll(async () => (await told(page)).selected).toBe('G2');
  await expect(strip(page)).toHaveCount(0);
  expect(await requested(page)).toBeNull();
  await page.getByTestId('element-review-ask').click();
  const dialog = page.getByRole('dialog', { name: 'Ask an agent to review Goal G2' });
  // No standing sentences: Agents (MCP) says who reviews, and the status
  // line what to do next, once the request is recorded (DAR1, DAR2).
  await expect(dialog.locator('p')).toHaveCount(0);
  // None is active yet: nothing is replaced.
  await expect(dialog.getByTestId('ask-review-replaces')).toHaveCount(0);
  await expect(dialog).toHaveAccessibleDescription('');
  // G2 has G4 under it, and G4 its six Solutions.
  await dialog.getByRole('radio', { name: 'It and everything under it (7 more)' }).check();
  await dialog.getByTestId('ask-review-ask').click();
  await expect(dialog).toHaveCount(0);
  await expect(page.getByTestId('status')).toHaveText('Review request R1 recorded. Ask your agent to review it.');
  await expect.poll(async () => (await told(page)).asked?.nodes).toEqual(['G2', 'G4', 'Sn1', 'Sn2', 'Sn3', 'Sn4', 'Sn5', 'Sn6']);
  const asked = (await told(page)).asked!;
  expect(asked.id).toBe('R1');
  expect(asked.scope).toBe('branch');
  expect(asked.at).toBeGreaterThan(0);

  // Kept where the user can see it: the Review tab, shown, says what and how.
  await expect(strip(page)).toBeVisible();
  await expect(strip(page).getByTestId('review-request-what')).toHaveText('Goal G2 and the 7 under it');
  await expect(strip(page).getByTestId('review-request-progress')).toHaveText('0 of 8 checked');
  await expect(strip(page)).toContainText('Review request R1');
  // No sentence on how to start it: a button that copies what to ask (R9, RQ1).
  await expect(strip(page).locator('p')).toHaveText([/^Review request R1/, /^On the diagram/]);
  await expect(strip(page).getByTestId('review-request-copy')).toHaveText('Copy the request for your agent');
  await expect(strip(page).getByTestId('review-request-legend')).toContainText('To check');
  await expect(strip(page).getByTestId('review-request-turn-on')).toHaveCount(0);
  // Cancel review says what it is, with no tooltip (RQ4, RP4).
  await expect(strip(page).getByTestId('review-request-cancel')).toHaveText('Cancel review');
  await expect(strip(page).getByTestId('review-request-cancel')).not.toHaveAttribute('title');
  // The tab's name counts what waits on the user: the request is not that.
  await expect(page.getByRole('tab', { name: 'Review', exact: true }).or(page.locator('.datum-rail').getByRole('button', { name: 'Review', exact: true })).first()).toBeAttached();
  // Its nodes marked on the diagram, none checked yet.
  await expect.poll(() => requested(page)).toEqual({ nodes: ['G2', 'G4', 'Sn1', 'Sn2', 'Sn3', 'Sn4', 'Sn5', 'Sn6'], checked: [], being: [] });
  // Nothing written to the clipboard.
  expect(await page.evaluate(() => window.__copied)).toEqual([]);

  // The next request replaces it, and the dialog says so: from the node's menu, the whole case.
  await rightClickNode(page, 'G3');
  await page.getByRole('menu').getByRole('menuitem', { name: 'Ask an agent to review…' }).click();
  const second = page.getByRole('dialog', { name: 'Ask an agent to review Goal G3' });
  await expect(second.getByTestId('ask-review-replaces')).toHaveText('Replaces R1.');
  await expect(second).toHaveAccessibleDescription('Replaces R1.');
  // Escape on the (?) opened by pointing at it closes only its text (lasrod/datum-ui#222).
  await second.getByTestId('ask-review-tip').hover();
  const tip = page.getByText(/^A review takes about 2–3 minutes a claim/).filter({ visible: true });
  await expect(tip).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(tip).toHaveCount(0);
  await expect(second).toBeVisible();
  // Nothing is under G3: that choice says why it cannot be made.
  await expect(second.getByRole('radio', { name: /It and everything under it/ })).toBeDisabled();
  await second.getByRole('radio', { name: /^The whole case/ }).check();
  await second.getByTestId('ask-review-ask').click();
  await expect(page.getByTestId('status')).toHaveText('Review request R2 recorded. Ask your agent to review it.');
  await expect.poll(async () => (await told(page)).asked?.id).toBe('R2');
  const whole = (await told(page)).asked!;
  expect(whole.scope).toBe('case');
  expect(whole.nodes[0]).toBe('G1');
  expect(whole.nodes).toHaveLength(new Set(whole.nodes).size);
  expect((await told(page)).selected).toBe('G3');
  await expect(strip(page)).toContainText('Review request R2');
  await expect(strip(page).getByTestId('review-request-what')).toHaveText('the whole case');
  await expect(strip(page).getByTestId('review-request-progress')).toHaveText(`0 of ${whole.nodes.length} checked`);
  await expect.poll(async () => (await requested(page))?.nodes).toEqual(whole.nodes);
  expect(await page.evaluate(() => window.__copied)).toEqual([]);
});

test('a node is checked once every pass of its profile has filed since the request; once all are, Dismiss ends it', async ({ page }) => {
  await withAgents(page, 'en', true);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  // A finding filed before the request is not its progress.
  await fileFinding(page);
  await askForSelected(page);
  await expect(strip(page).getByTestId('review-request-what')).toHaveText('Goal G3');
  await expect(strip(page).getByTestId('review-request-progress')).toHaveText('0 of 1 checked');
  await expect.poll(() => requested(page)).toEqual({ nodes: ['G3'], checked: [], being: [] });
  // A finding filed since, by anyone, files its pass: a claim has more, so
  // it is not checked yet, and Dismiss is not offered (RP2).
  await fileFinding(page);
  await expect(page.getByTestId('review-status')).toContainText('Review R1');
  await expect(strip(page).getByTestId('review-request-progress')).toHaveText('0 of 1 checked');
  await expect(strip(page).getByTestId('review-request-cancel')).toBeVisible();
  await expect(strip(page).getByTestId('review-request-dismiss')).toHaveCount(0);
  // Each other pass marked as having found nothing: checked, and the request done.
  await page.getByTestId('element-review-packet').click();
  const marks = page.getByTestId('packet-dialog').getByTestId('packet-mark');
  await expect(marks).not.toHaveCount(0);
  while ((await marks.count()) > 0) {
    const left = await marks.count();
    await marks.first().click();
    await expect(marks).toHaveCount(left - 1);
  }
  await page.getByRole('dialog').getByRole('button', { name: 'Close' }).click();
  await expect(strip(page).getByTestId('review-request-progress')).toHaveText('1 of 1 checked');
  await expect(strip(page)).toHaveAttribute('data-done', 'true');
  // The count says it is done: no sentence, and nothing to copy (RQ2).
  await expect(strip(page).locator('p')).toHaveText([/^Review request R1/, /^On the diagram/]);
  await expect(strip(page).getByTestId('review-request-copy')).toHaveCount(0);
  await expect(strip(page).getByTestId('review-request-cancel')).toHaveCount(0);
  await expect.poll(() => requested(page)).toEqual({ nodes: ['G3'], checked: ['G3'], being: [] });
  await expect(strip(page).getByTestId('review-request-legend')).toContainText('Checked');
  await strip(page).getByTestId('review-request-dismiss').click();
  await expect(strip(page)).toHaveCount(0);
  await expect.poll(() => told(page)).toEqual({ asked: null, selected: 'G3' });
  expect(await requested(page)).toBeNull();

  // A node of a profile with no passes is checked at its first mark.
  await select(page, /\bSn1( ?[,、]|$)/, 'Sn1');
  await askForSelected(page);
  await expect(strip(page)).toContainText('Review request R2');
  await expect(strip(page).getByTestId('review-request-progress')).toHaveText('0 of 1 checked');
  await page.getByTestId('element-review-packet').click();
  await page.getByTestId('packet-dialog').getByTestId('packet-mark').first().click();
  await expect(page.getByTestId('packet-dialog').getByTestId('packet-pass-standing').first()).toHaveText('Nothing found');
  await page.getByRole('dialog').getByRole('button', { name: 'Close' }).click();
  await expect(strip(page).getByTestId('review-request-progress')).toHaveText('1 of 1 checked');
  await expect.poll(async () => (await requested(page))?.checked).toEqual(['Sn1']);
});

test('Cancel review ends the request at once while nothing is picked up: the shell is told none, and the marks go', async ({ page }) => {
  await withAgents(page);
  await select(page, /\bG2( ?[,、]|$)/, 'G2');
  await page.getByTestId('element-review-ask').click();
  await page.getByRole('dialog').getByRole('radio', { name: /^It and everything under it/ }).check();
  await page.getByTestId('ask-review-ask').click();
  await expect.poll(async () => (await told(page)).asked?.id).toBe('R1');
  await expect.poll(async () => (await requested(page))?.nodes.length).toBe(8);
  await strip(page).getByTestId('review-request-cancel').click();
  // Nothing was picked up: no question first (RP5).
  await expect(page.getByRole('dialog', { name: /^Cancel review R1/ })).toHaveCount(0);
  await expect(strip(page)).toHaveCount(0);
  await expect(page.getByTestId('status')).toHaveText('Review R1 cancelled. 0 findings kept.');
  await expect.poll(() => told(page)).toEqual({ asked: null, selected: 'G2' });
  await expect.poll(() => requested(page)).toBeNull();
  // The next is R2: an id is never given twice while the case is open.
  await askForSelected(page);
  await expect(strip(page)).toContainText('Review request R2');
});

test('Copy the request for your agent puts what to ask on the clipboard, and says so', async ({ page }) => {
  await withAgents(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await askForSelected(page);
  expect(await page.evaluate(() => window.__copied)).toEqual([]);
  await strip(page).getByTestId('review-request-copy').click();
  await expect.poll(() => page.evaluate(() => window.__copied)).toEqual(['Review my request R1 in Assurance Forge.']);
  await expect(page.getByTestId('status')).toHaveText("Copied: paste it into your agent's chat.");
  // Nothing else is sent: the shell is told only the request, as before.
  expect((await told(page)).asked?.id).toBe('R1');
});

test('with Agents (MCP) turned off, the strip offers to turn it on', async ({ page }) => {
  await withAgents(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await askForSelected(page);
  await expect(strip(page).getByTestId('review-request-turn-on')).toHaveCount(0);
  await page.getByRole('menuitem', { name: 'Review', exact: true }).click();
  await page.getByRole('menu', { name: 'Review' }).getByRole('menuitem', { name: 'Agents…' }).click();
  const agents = page.getByRole('dialog', { name: 'Agents (MCP)' });
  await agents.getByRole('checkbox', { name: 'Let my agents reach this case' }).uncheck();
  await agents.getByTestId('agents-close').click();
  await expect(agents).toHaveCount(0);
  // The request stays: a button turns agents on, in place of Copy, and no sentence stands (R10, RQ3).
  const turnOn = strip(page).getByTestId('review-request-turn-on');
  await expect(turnOn).toHaveText('Turn on agents');
  await expect(strip(page).getByTestId('review-request-copy')).toHaveCount(0);
  await expect(strip(page)).not.toContainText('cannot reach');
  await turnOn.click();
  await expect(page.getByTestId('status')).toHaveText('Agents (MCP) turned on.');
  await expect(turnOn).toHaveCount(0);
  await expect(strip(page).getByTestId('review-request-copy')).toBeVisible();
  // As the dialog's checkbox does: kept, and the dialog says it is on. No dialog opens here, with no code to pair.
  await expect(agents).toHaveCount(0);
  expect(JSON.parse((await page.evaluate(() => localStorage.getItem('assurance-forge.agents.v1')))!).on).toBe(true);
  await page.getByRole('menuitem', { name: 'Review', exact: true }).click();
  await page.getByRole('menu', { name: 'Review' }).getByRole('menuitem', { name: 'Agents…' }).click();
  await expect(agents.getByRole('checkbox', { name: 'Let my agents reach this case' })).toBeChecked();
  await agents.getByTestId('agents-close').click();
  await expect.poll(async () => (await told(page)).asked?.id).toBe('R1');
});

test('the marks are not drawn while a proposal is open, nor the legend shown; Cancel review still is', async ({ page }) => {
  await withAgents(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await askForSelected(page);
  await expect.poll(() => requested(page)).toEqual({ nodes: ['G3'], checked: [], being: [] });
  await page.getByTestId('element-review-propose').click();
  await expect(page.getByTestId('element-review-file')).toHaveAttribute('aria-disabled', 'true');
  await expect.poll(() => requested(page)).toBeNull();
  await expect(strip(page)).toBeVisible();
  await expect(strip(page).getByTestId('review-request-legend')).toHaveCount(0);
  // An agent still files while a proposal is open (AU5), so Cancel review
  // stays available (RP4), and ends the request with the proposal open.
  const cancel = strip(page).getByTestId('review-request-cancel');
  await expect(cancel).not.toHaveAttribute('aria-disabled', 'true');
  await expect(strip(page)).toContainText('Review request R1');
  await cancel.click();
  await expect(strip(page)).toHaveCount(0);
  await expect(page.getByTestId('status')).toHaveText('Review R1 cancelled. 0 findings kept.');
  await expect(page.getByTestId('proposal-banner')).toBeVisible();
});

test('not offered while a proposal is open, whose elements an agent does not read', async ({ page }) => {
  await withAgents(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await expect(page.getByTestId('element-review-ask')).toBeVisible();
  await page.getByTestId('element-review-propose').click();
  await expect(page.getByTestId('element-review-file')).toHaveAttribute('aria-disabled', 'true');
  await expect(page.getByTestId('element-review-ask')).toHaveCount(0);
  // Nor from the node's menu.
  await rightClickNode(page, 'G3');
  await expect(page.getByRole('menu').getByRole('menuitem', { name: 'Move…' })).toBeVisible();
  await expect(page.getByRole('menu').getByRole('menuitem', { name: 'Ask an agent to review…' })).toHaveCount(0);
});

test('closing the case drops the request, and the shell is told none', async ({ page }) => {
  await withAgents(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await askForSelected(page);
  await expect.poll(async () => (await told(page)).asked?.id).toBe('R1');
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name: 'Close' }).click();
  // The request is a change to the review: closing asks first.
  await expect(page.getByTestId('losing-text')).toHaveText('The review’s changes are not saved.');
  await page.getByTestId('losing-close').click();
  await expect.poll(async () => (await hook(page))?.revision ?? null).toBeNull();
  // Held for a moment: an effect that sends the old request again would land by now.
  await page.waitForTimeout(300);
  expect(await told(page)).toEqual({ asked: null, selected: null });
});

test('the review report keeps the request: opened again, it is shown, marked and told again', async ({ page }) => {
  await withAgents(page);
  await select(page, /\bG2( ?[,、]|$)/, 'G2');
  await page.getByTestId('element-review-ask').click();
  await page.getByRole('dialog').getByRole('radio', { name: /^It and everything under it/ }).check();
  await page.getByTestId('ask-review-ask').click();
  await expect.poll(async () => (await told(page)).asked?.id).toBe('R1');
  await askForSelected(page);
  await expect.poll(async () => (await told(page)).asked?.id).toBe('R2');
  // File ▸ Save Review: the browser downloads the report.
  const download = page.waitForEvent('download');
  await page.getByRole('menuitem', { name: 'Review', exact: true }).click();
  await page.getByRole('menu', { name: 'Review' }).getByRole('menuitem', { name: 'Save Review' }).click();
  const report = readFileSync((await (await download).path())!, 'utf-8');
  const saved = JSON.parse(report) as { version: number; requests: { id: string; status: { state: string } }[] };
  expect(saved.version).toBe(13);
  expect(saved.requests.map((each) => [each.id, each.status.state])).toEqual([
    ['R1', 'replaced'],
    ['R2', 'active'],
  ]);

  // The case opened again, with nothing asked, then its report.
  await page.reload();
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect(strip(page)).toHaveCount(0);
  await page.getByTestId('open-review-file').setInputFiles({ name: 'prechecks.review.json', mimeType: 'application/json', buffer: Buffer.from(report) });
  await page.getByRole('tab', { name: /^Review/ }).or(page.locator('.datum-rail').getByRole('button', { name: /^Review/ })).filter({ visible: true }).first().click();
  await expect(strip(page)).toContainText('Review request R2');
  await expect(strip(page).getByTestId('review-request-what')).toHaveText('Goal G2');
  await expect.poll(() => requested(page)).toEqual({ nodes: ['G2'], checked: [], being: [] });
  // The shell is told it again, so an agent's review_request reads it.
  await expect.poll(async () => (await told(page)).asked?.id).toBe('R2');
  // Numbering goes on from the report's.
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await askForSelected(page);
  await expect(strip(page)).toContainText('Review request R3');
});

test('a report opened in place whose request has the same id and time but other nodes shows and tells the new one', async ({ page }) => {
  await withAgents(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await askForSelected(page);
  await expect.poll(async () => (await told(page)).asked?.nodes).toEqual(['G3']);
  const download = page.waitForEvent('download');
  await page.getByRole('menuitem', { name: 'Review', exact: true }).click();
  await page.getByRole('menu', { name: 'Review' }).getByRole('menuitem', { name: 'Save Review' }).click();
  const saved = JSON.parse(readFileSync((await (await download).path())!, 'utf-8')) as {
    requests: { id: string; at: number; nodes: string[] }[];
  };
  // The same request, R1 at the same time, asked of another node.
  const [kept] = saved.requests;
  saved.requests = [{ ...kept, nodes: ['G2'] }];
  await page
    .getByTestId('open-review-file')
    .setInputFiles({ name: 'other.review.json', mimeType: 'application/json', buffer: Buffer.from(JSON.stringify(saved)) });
  await expect(strip(page).getByTestId('review-request-what')).toHaveText('Goal G2');
  await expect.poll(() => requested(page)).toEqual({ nodes: ['G2'], checked: [], being: [] });
  await expect.poll(async () => (await told(page)).asked).toMatchObject({ id: 'R1', at: kept.at, nodes: ['G2'] });
});

test('in Japanese', async ({ page }) => {
  await withAgents(page, 'ja');
  await select(page, /\bG2( ?[,、]|$)/, 'G2');
  await page.getByTestId('element-review-ask').click();
  const dialog = page.getByRole('dialog');
  await expect(dialog).toHaveAccessibleName('ゴール G2 のレビューをエージェントに依頼');
  await dialog.getByRole('radio', { name: /^この要素とその下のすべて/ }).check();
  await dialog.getByTestId('ask-review-ask').click();
  await expect(page.getByTestId('status')).toHaveText('レビュー依頼 R1 を記録しました。エージェントにレビューを頼んでください。');
  await expect(strip(page)).toContainText('レビュー依頼 R1');
  await expect(strip(page).getByTestId('review-request-what')).toHaveText('ゴール G2 とその下の 7 件');
  await expect(strip(page).getByTestId('review-request-progress')).toHaveText('8 件中 0 件を確認済み');
  await expect(strip(page).getByTestId('review-request-copy')).toHaveText('エージェント用に依頼をコピー');
  expect(await page.evaluate(() => window.__copied)).toEqual([]);
});

/**
 * How far a dialog's body is from its title and from its first button, as
 * drawn. The title is measured by its text, whether it is a block or flows
 * inline with a (?), so that the two are measured alike.
 */
function spacing(dialog: Locator) {
  return dialog.evaluate((element) => {
    const words = document.createRange();
    words.selectNodeContents(element.querySelector('.datum-dialog-title')!);
    const title = words.getBoundingClientRect();
    const blocks = [...element.querySelector('.datum-dialog-body')!.children].filter(
      (child) => child.getClientRects().length > 0,
    );
    const first = blocks[0]!.getBoundingClientRect();
    const last = blocks[blocks.length - 1]!.getBoundingClientRect();
    const button = element.querySelector('.datum-dialog-actions button')!.getBoundingClientRect();
    return { above: first.top - title.bottom, below: button.top - last.bottom };
  });
}

/** The spacing of the dialog `open` opens, which is then closed. */
async function spacingOf(page: Page, open: () => Promise<void>) {
  await open();
  const measured = await spacing(page.getByRole('dialog'));
  await page.keyboard.press('Escape');
  await expect(page.getByRole('dialog')).toHaveCount(0);
  return measured;
}

for (const language of ['en', 'ja']) {
  test(`the scopes are as far from the title and the buttons as in the other dialogs, in ${language} (#1170)`, async ({ page }) => {
    await withAgents(page, language, true);
    await select(page, /\bG2( ?[,、]|$)/, 'G2');
    const ask = await spacingOf(page, () => page.getByTestId('element-review-ask').click());
    // The review packet, another dialog with a (?) by its title, and File a finding, one without.
    const packet = await spacingOf(page, () => page.getByTestId('element-review-packet').click());
    const finding = await spacingOf(page, () => page.getByTestId('element-review-file').click());
    // DATUM's 12px gap above the actions and their 4px padding.
    for (const dialog of [ask, packet, finding]) expect(dialog.below).toBeCloseTo(16, 0);
    // The scopes sit on a line of text, 1 px down in it (1.5 in Firefox): what is looked for is the 8 px of an empty part above them.
    for (const dialog of [packet, finding]) expect(Math.abs(ask.above - dialog.above)).toBeLessThanOrEqual(2);
  });
}

test('in the browser, Turn on agents opens Agents (MCP) to show the code an agent pairs with', async ({ page }) => {
  // The page's own web link, not the stand-in: on, it has a pairing code.
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await askForSelected(page);
  await page.getByRole('menuitem', { name: 'Review', exact: true }).click();
  await page.getByRole('menu', { name: 'Review' }).getByRole('menuitem', { name: 'Agents…' }).click();
  const agents = page.getByRole('dialog', { name: 'Agents (MCP)' });
  // The web link answers after a moment: clicked, and waited for.
  await agents.getByRole('checkbox', { name: 'Let my agents reach this case' }).click();
  await expect(agents.getByRole('checkbox', { name: 'Let my agents reach this case' })).not.toBeChecked();
  await expect(agents.getByTestId('agents-pairing')).toHaveCount(0);
  await agents.getByTestId('agents-close').click();
  await expect(agents).toHaveCount(0);
  await strip(page).getByTestId('review-request-turn-on').click();
  await expect(agents).toBeVisible();
  await expect(agents.getByRole('checkbox', { name: 'Let my agents reach this case' })).toBeChecked();
  await expect(agents.getByTestId('agents-pairing-code')).not.toHaveText('');
  await agents.getByTestId('agents-close').click();
  await expect(strip(page).getByTestId('review-request-copy')).toBeVisible();
});

test('Review ▸ Ask an agent to review… and to challenge… ask on the element selected, and say why with none (#1453)', async ({ page }) => {
  await withAgents(page);
  const reviewMenu = async () => {
    await page.getByRole('menuitem', { name: 'Review', exact: true }).click();
    return page.getByRole('menu', { name: 'Review' });
  };
  // Nothing selected: unavailable, and why.
  let menu = await reviewMenu();
  await expect(menu.getByRole('menuitem', { name: /^Ask an agent to review…/ })).toHaveAccessibleDescription('Select an element of the argument first.');
  await expect(menu.getByRole('menuitem', { name: /^Ask an agent to challenge…/ })).toHaveAttribute('aria-disabled', 'true');
  await page.keyboard.press('Escape');

  await select(page, /\bG2( ?[,、]|$)/, 'G2');
  menu = await reviewMenu();
  await expect(menu.getByRole('menuitem', { name: /^Ask an agent to challenge…/ })).not.toHaveAttribute('aria-disabled', 'true');
  await menu.getByRole('menuitem', { name: /^Ask an agent to review…/ }).click();
  await expect(page.getByRole('dialog', { name: 'Ask an agent to review Goal G2' })).toBeVisible();
  await page.keyboard.press('Escape');

  // New finding… files on it, as Element Properties' button does.
  menu = await reviewMenu();
  await menu.getByRole('menuitem', { name: /^New finding…/ }).click();
  await expect(page.getByTestId('finding-file')).toBeVisible();
});
