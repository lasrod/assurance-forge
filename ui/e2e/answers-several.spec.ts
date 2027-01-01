// A proposal that answers several findings (#1929): each is seen and ticked
// before it is accepted, those the user leaves open stay open, and Undo opens
// again what the accept resolved. The agent is the scripted one of
// `?agents=fake`, whose calls go to the core itself.

import { expect, test, type Page } from '@playwright/test';
import { holdWorkerCalls, holdWorkerQueue } from './holdWorkerQueue';
import { REVIEWER } from './reviewer';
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

async function showDone(page: Page) {
  await page.getByTestId('review-view').click();
  await page.getByRole('menuitemcheckbox', { name: /^(Show done|完了も表示)/ }).click();
  await page.keyboard.press('Escape');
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

  // One the user resolved themselves is theirs: the accept leaves it, and so does its Undo.
  await reviewRow(panel(page), ids[0]!).click();
  await page.getByTestId('review-resolve-start').click();
  await page.getByTestId('review-resolve-note').fill('Checked by hand.');
  await page.getByTestId('review-resolve').click();
  await expect.poll(() => statuses(page)).toEqual(['resolved', 'open', 'open']);
  await reviewRow(panel(page), id).click();
  await expect(group.getByRole('checkbox')).toHaveCount(2);
  await page.getByTestId('review-proposal-accept').click();
  await expect.poll(() => statuses(page)).toEqual(['resolved', 'open', 'resolved']);
  await page.keyboard.press('Control+z');
  await expect.poll(() => statuses(page)).toEqual(['resolved', 'open', 'open']);
  await showDone(page);
  await reviewRow(panel(page), ids[0]!).click();
  await expect(page.getByTestId('review-finding-resolved')).toContainText(`Resolved by ${REVIEWER}`);
  await expect(page.getByTestId('review-finding')).toContainText('Checked by hand.');
});

test('a finding its agent amends after it is read refuses the accept, and is shown as it is now', async ({ page }) => {
  await opened(page, 'en');
  const ids = await filed(page);
  const id = await proposed(page, ids.slice(0, 2));
  await openTab(page);
  await reviewRow(panel(page), id).click();
  const boxes = page.getByRole('group', { name: 'Findings that accepting resolves' }).getByRole('checkbox');
  await expect(boxes).toHaveCount(2);
  await expect(page.getByTestId('review-proposal-accept')).not.toHaveAttribute('aria-disabled', 'true');
  // Amended in the turn of the page in which the user presses Accept: they have read what it said before.
  await page.evaluate((finding) => {
    void window.__assuranceForgeAgents!.call('Claude Code', 's1', 'amend_finding', { finding, problem: 'Names no kind of road.' });
    document.querySelector<HTMLElement>('[data-testid="review-proposal-accept"]')!.click();
  }, ids[1]!);
  await expect(page.getByTestId('status')).toHaveText(`${id} not accepted: ${ids[1]} has changed since you read it. Read it again before you accept.`);
  expect(await statuses(page)).toEqual(['open', 'open', 'open']);
  await expect(boxes.nth(1)).toHaveAccessibleName(`Resolve ${ids[1]}: Names no kind of road.`);
  // Read, it is accepted.
  await page.getByTestId('review-proposal-accept').click();
  await expect.poll(() => statuses(page)).toEqual(['resolved', 'resolved', 'open']);
});

test('a finding amended, and drawn so, before Accept is pressed refuses it once (#1929)', async ({ page }) => {
  await opened(page, 'en');
  const ids = await filed(page);
  const id = await proposed(page, ids.slice(0, 2));
  await openTab(page);
  await reviewRow(panel(page), id).click();
  const boxes = page.getByRole('group', { name: 'Findings that accepting resolves' }).getByRole('checkbox');
  await expect(boxes).toHaveCount(2);
  await call(page, 'amend_finding', { finding: ids[1], problem: 'Names no kind of road.' });
  await expect(boxes.nth(1)).toHaveAccessibleName(`Resolve ${ids[1]}: Names no kind of road.`);
  await page.getByTestId('review-proposal-accept').click();
  await expect(page.getByTestId('status')).toHaveText(`${id} not accepted: ${ids[1]} has changed since you read it. Read it again before you accept.`);
  expect(await statuses(page)).toEqual(['open', 'open', 'open']);
  // What is shown now is what counts.
  await page.getByTestId('review-proposal-accept').click();
  await expect.poll(() => statuses(page)).toEqual(['resolved', 'resolved', 'open']);
});

/** The statement of G1 as the user types it over, once applied. */
async function typed(page: Page, text: string) {
  await page.getByTestId('element-statement').fill(text);
  await page.locator('.af-canvas-host').focus();
}

test('Ctrl+Z is of what was last when it was pressed, whatever an agent files meanwhile (#1949)', async ({ page }) => {
  await opened(page, 'en');
  const [first] = await filed(page);
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('Home');
  const statement = page.getByTestId('element-statement');
  const applied = (revision: number) => expect.poll(() => page.evaluate(() => window.__assuranceForge?.revision)).toBe(revision);
  await typed(page, 'One.');
  await applied(2);
  await typed(page, 'Two.');
  await applied(3);

  // Pressed twice, two steps are undone, as in any editor. An agent amends
  // its finding while the second waits: it is no edit of the case.
  let answer = await holdWorkerQueue(page, 'setText');
  await typed(page, 'Three.');
  await page.keyboard.press('Control+z');
  await page.keyboard.press('Control+z');
  const amended = call(page, 'amend_finding', { finding: first, problem: 'Vague still.' });
  await answer();
  await amended;
  expect(((await call(page, 'review')).findings as Array<{ problem: string }>)[0]!.problem).toBe('Vague still.');
  await applied(6);
  await expect(statement).toHaveValue('One.');

  // An edit made while two presses wait for the one before it is kept, by
  // the second as by the first, and that nothing was undone is said.
  answer = await holdWorkerQueue(page, 'setText');
  await typed(page, 'Four.');
  await page.keyboard.press('Control+z');
  await page.keyboard.press('Control+z');
  await typed(page, 'Five.');
  await answer();
  await expect(page.getByTestId('status')).toHaveText('Nothing undone: something else was changed since.');
  await applied(8);
  await expect(statement).toHaveValue('Five.');
});

test('Undo pressed again while it is answered takes back the accept, and not the edit before it', async ({ page }) => {
  await opened(page, 'en');
  const [finding] = await filed(page);
  // An edit of the case before the accept, which the second press would take back.
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('Home');
  await page.getByTestId('element-statement').fill('Edited before.');
  await page.locator('.af-canvas-host').focus();
  await expect.poll(() => page.evaluate(() => window.__assuranceForge?.revision)).toBe(2);
  const id = await proposed(page, [finding!]);
  await openTab(page);
  await reviewRow(panel(page), id).click();
  await page.getByTestId('review-proposal-accept').click();
  await expect(page.getByTestId('status-undo')).toBeVisible();
  // Again and again while the first is being answered, at whatever point of it.
  await page.evaluate(async () => {
    const undo = document.querySelector<HTMLElement>('[data-testid="status-undo"]')!;
    for (let press = 0; press < 40 && undo.isConnected; press += 1) {
      undo.click();
      await new Promise((resolve) => setTimeout(resolve));
    }
  });
  await expect(page.getByTestId('status')).toHaveText(`Proposal ${id} is open again.`);
  await expect.poll(() => statuses(page)).toEqual(['open', 'open', 'open']);
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('Home');
  await expect(page.getByTestId('element-statement')).toHaveValue('Edited before.');
});

test('a finding left open in the dialog that accepts several stays open (#1929)', async ({ page }) => {
  await opened(page, 'en');
  const ids = await filed(page);
  const first = await proposed(page, ids.slice(0, 2));
  await proposed(page, ids.slice(1), first);
  await openTab(page);
  await reviewRow(panel(page), first).click();
  await page.getByTestId('review-proposal-accept-chain').click();
  const dialog = page.getByRole('dialog');
  await dialog.getByRole('checkbox', { name: 'Resolve F3: States no speed.' }).uncheck();
  // Unticked and ticked again, it is resolved.
  const second = dialog.getByRole('checkbox', { name: 'Resolve F2: Names no road.' });
  await second.uncheck();
  await second.check();
  await dialog.getByTestId('proposal-accept-confirm').click();
  await expect.poll(() => statuses(page)).toEqual(['resolved', 'resolved', 'open']);
});

test('accepting several asks about each finding they answer, as it was left beside its proposal', async ({ page }) => {
  await opened(page, 'ja');
  const ids = await filed(page);
  const first = await proposed(page, ids.slice(0, 2));
  const second = await proposed(page, ids.slice(1), first);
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
  await expect(dialog.getByRole('checkbox', { name: 'F3 を解決済みにする：States no speed.' })).toBeChecked();
  await dialog.getByTestId('proposal-accept-confirm').click();
  // F1 is left open. F2, which both answer, is the first's; F3, the second's alone.
  const made = async () => {
    const review = (await call(page, 'review')) as unknown as Record<'findings' | 'proposals', Array<{ status: string }>>;
    return [review.findings, review.proposals].map((all) => all.map((each) => each.status));
  };
  await expect.poll(made).toEqual([['open', 'resolved', 'resolved'], ['accepted', 'accepted']]);
  await showDone(page);
  for (const [finding, by] of [[ids[1]!, first], [ids[2]!, second]] as const) {
    await reviewRow(panel(page), finding).click();
    await expect(page.getByTestId('review-finding')).toContainText(`提案 ${by} `);
  }
  const element = async () => JSON.stringify(await call(page, 'element', { id: 'G3' }));
  await expect.poll(element).toContain('The brake stops the car within 38 m.');
  // One change: one Undo takes back both, and what each resolved.
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('Control+z');
  await expect.poll(made).toEqual([['open', 'open', 'open'], ['open', 'open']]);
  expect(await element()).not.toMatch(/38 m|40 m/);
});

/** Waits until the button `id` has been ready for a while: a proposal just shown is checked, and cannot be decided for a moment. */
const readyToDecide = (page: Page, id: string) =>
  expect
    .poll(() =>
      page.evaluate(async (id) => {
        for (let left = 10; left >= 0; left -= 1) {
          if (!document.querySelector(`[data-testid="${id}"]:not([aria-disabled="true"])`)) return false;
          await new Promise((resolve) => setTimeout(resolve, 50));
        }
        return true;
      }, id),
    )
    .toBe(true);
/** Two edits of G1, each applied: two changes for Undo to take back. */
async function editedTwice(page: Page) {
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('Home');
  const applied = (revision: number) => expect.poll(() => page.evaluate(() => window.__assuranceForge?.revision)).toBe(revision);
  await typed(page, 'One.');
  await applied(2);
  await typed(page, 'Two.');
  await applied(3);
}
const pressKey = (page: Page, key: string) => page.evaluate((key) => void document.body.dispatchEvent(new KeyboardEvent('keydown', { key, ctrlKey: true, bubbles: true, cancelable: true })), key);
const pressUndo = (page: Page) => pressKey(page, 'z');
/** The statement of G1, once it is selected again. */
async function statementOfG1(page: Page) {
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('Home');
  return page.getByTestId('element-statement');
}

test('Undo pressed for a decision that is refused before its turn does not take back the edit before it (#1997)', async ({ page }) => {
  await opened(page, 'en');
  const [finding] = await filed(page);
  await editedTwice(page);
  await openTab(page);
  await reviewRow(panel(page), finding!).click();
  await page.getByTestId('review-resolve-start').click();
  await page.getByTestId('review-resolve-note').fill('Checked by hand.');
  const diagrams = await holdWorkerCalls(page, 'diagram');
  await pressUndo(page);
  await expect.poll(diagrams.waiting).toBeGreaterThan(0);
  // The finding is amended, resolved as it was read, and Undo pressed, in one turn of the page.
  await page.evaluate((finding) => {
    void window.__assuranceForgeAgents!.call('Claude Code', 's1', 'amend_finding', { finding, problem: 'Vague still.' });
    document.querySelector<HTMLElement>('[data-testid="review-resolve"]')!.click();
    document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'z', ctrlKey: true, bubbles: true, cancelable: true }));
  }, finding!);
  await expect(panel(page).getByText(/has changed since/).first()).toBeVisible();
  await diagrams.release();
  await expect(page.getByTestId('status')).toHaveText('Nothing undone: the last decision on a finding was not made.');
  await expect.poll(() => page.evaluate(() => window.__assuranceForge?.revision)).toBe(4);
  await expect(await statementOfG1(page)).toHaveValue('One.');
});

test('Undo pressed on the case does not reach a proposal shown before its turn (#1997)', async ({ page }) => {
  await opened(page, 'en');
  const [finding] = await filed(page);
  await editedTwice(page);
  const id = await proposed(page, [finding!]);
  await openTab(page);
  await expect(reviewRow(panel(page), id)).toBeVisible();
  const diagrams = await holdWorkerCalls(page, 'diagram');
  await pressUndo(page);
  await pressUndo(page);
  await expect.poll(diagrams.waiting).toBe(1);
  await reviewRow(panel(page), id).click();
  await expect.poll(diagrams.waiting).toBeGreaterThan(1);
  await diagrams.release();
  await expect(page.getByTestId('status')).toHaveText('Nothing undone: the preview of a proposal was started or ended since.');
  await expect(page.getByTestId('proposal-banner')).toBeVisible();
  // The case has lost the first press's edit alone.
  await readyToDecide(page, 'review-proposal-accept');
  await page.getByTestId('proposal-close').click();
  await expect(page.getByTestId('proposal-banner')).toHaveCount(0);
  await expect(await statementOfG1(page)).toHaveValue('One.');
});

test('Undo and Redo pressed on the case before a proposal is shown leave both as they are (#1997)', async ({ page }) => {
  await opened(page, 'en');
  const [finding] = await filed(page);
  await editedTwice(page);
  const id = await proposed(page, [finding!]);
  await openTab(page);
  await expect(reviewRow(panel(page), id)).toBeVisible();
  const diagrams = await holdWorkerCalls(page, 'diagram');
  await pressUndo(page);
  await expect.poll(diagrams.waiting).toBe(1);
  await reviewRow(panel(page), id).click();
  await expect.poll(diagrams.waiting).toBeGreaterThan(1);
  // The core has the proposal open; the case is still on screen. One Redo for the Undo that does nothing, and one for the first.
  for (const key of ['z', 'y', 'y']) await pressKey(page, key);
  await diagrams.release();
  await expect(page.getByTestId('status')).toHaveText('Nothing redone: the preview of a proposal was started or ended since.');
  await readyToDecide(page, 'review-proposal-accept');
  await page.getByTestId('proposal-close').click();
  await expect(page.getByTestId('proposal-banner')).toHaveCount(0);
  await expect(await statementOfG1(page)).toHaveValue('One.');
});

test('Undo pressed twice after Reject and open next opens the rejected one again, and says that (#1997)', async ({ page }) => {
  await opened(page, 'en');
  const [first, second] = await filed(page);
  await editedTwice(page);
  const id = await proposed(page, [first!]);
  await proposed(page, [second!]);
  await openTab(page);
  await reviewRow(panel(page), id).click();
  await expect(page.getByTestId('status')).toContainText(`Previewing proposal ${id}`);
  await readyToDecide(page, 'review-proposal-reject-next');
  await page.getByTestId('review-proposal-reject-next').click();
  await expect(page.getByTestId('status')).toContainText('Previewing proposal P2');
  await pressUndo(page);
  await pressUndo(page);
  await expect(page.getByTestId('status')).toContainText(`Proposal ${id} is open again.`);
  await page.waitForTimeout(500);
  await expect(page.getByTestId('status')).toContainText(`Proposal ${id} is open again.`);
  await page.getByTestId('proposal-close').click();
  await expect(await statementOfG1(page)).toHaveValue('Two.');
});

test('Undo pressed on a proposal does not take back a decision made on the case before it (#1997)', async ({ page }) => {
  await opened(page, 'en');
  const [finding, second] = await filed(page);
  const id = await proposed(page, [second!]);
  await openTab(page);
  await reviewRow(panel(page), finding!).click();
  await page.getByTestId('review-resolve-start').click();
  await page.getByTestId('review-resolve-note').fill('Checked by hand.');
  await page.getByTestId('review-resolve').click();
  await expect.poll(async () => (await statuses(page))[0]).toBe('resolved');
  await reviewRow(panel(page), id).click();
  await expect(page.getByTestId('status')).toContainText(`Previewing proposal ${id}`);
  // Closed in the core, and still on screen.
  const diagrams = await holdWorkerCalls(page, 'diagram');
  await page.getByTestId('proposal-close').click();
  await expect.poll(diagrams.waiting).toBeGreaterThan(0);
  await pressUndo(page);
  await page.waitForTimeout(300);
  await diagrams.release();
  await expect(page.getByTestId('status')).toHaveText('Nothing undone: the preview of a proposal was started or ended since.');
  expect((await statuses(page))[0]).toBe('resolved');
});

test('Redo makes again what the Undo before it took back, whatever an earlier one did not (#1997)', async ({ page }) => {
  await opened(page, 'en');
  const [finding] = await filed(page);
  await editedTwice(page);
  await openTab(page);
  await reviewRow(panel(page), finding!).click();
  await page.getByTestId('review-resolve-start').click();
  await page.getByTestId('review-resolve-note').fill('Checked by hand.');
  // The first Undo is used up by the decision refused; the second takes back an edit, which Redo makes again.
  await page.evaluate((finding) => {
    void window.__assuranceForgeAgents!.call('Claude Code', 's1', 'amend_finding', { finding, problem: 'Vague still.' });
    document.querySelector<HTMLElement>('[data-testid="review-resolve"]')!.click();
    for (const key of ['z', 'z', 'y']) document.body.dispatchEvent(new KeyboardEvent('keydown', { key, ctrlKey: true, bubbles: true, cancelable: true }));
  }, finding!);
  await expect.poll(() => page.evaluate(() => window.__assuranceForge?.revision)).toBe(5);
  await expect(await statementOfG1(page)).toHaveValue('Two.');
});

test('Redo pressed after an Undo that did nothing, as something was done since, does nothing either (#1997)', async ({ page }) => {
  await opened(page, 'en');
  const [finding] = await filed(page);
  await editedTwice(page);
  await openTab(page);
  await reviewRow(panel(page), finding!).click();
  await page.getByTestId('review-resolve-start').click();
  await page.getByTestId('review-resolve-note').fill('Checked by hand.');
  const diagrams = await holdWorkerCalls(page, 'diagram');
  await pressUndo(page);
  await pressUndo(page);
  await expect.poll(diagrams.waiting).toBe(1);
  // Refused, so that it leaves what Redo has to make again.
  await page.evaluate((finding) => {
    void window.__assuranceForgeAgents!.call('Claude Code', 's1', 'amend_finding', { finding, problem: 'Vague still.' });
    document.querySelector<HTMLElement>('[data-testid="review-resolve"]')!.click();
    document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'y', ctrlKey: true, bubbles: true, cancelable: true }));
  }, finding!);
  await diagrams.release();
  // The agent's own notice may take the status line: what counts is the case, a while after all is drawn.
  await expect.poll(() => page.evaluate(() => window.__assuranceForge?.revision)).toBe(4);
  await page.waitForTimeout(500);
  expect(await page.evaluate(() => window.__assuranceForge?.revision)).toBe(4);
  await expect(await statementOfG1(page)).toHaveValue('One.');
});

test('Undo pressed twice after Accept and open next takes back the accept and the edit before it (#1997)', async ({ page }) => {
  await opened(page, 'en');
  const [first, second] = await filed(page);
  await editedTwice(page);
  const id = await proposed(page, [first!]);
  // Of another element, so that the accept leaves it as it can be previewed.
  const { of } = (await call(page, 'review')) as unknown as { of: { state: string } };
  await call(page, 'propose', { commands: [{ command: 'setText', element: 'G2', field: 'Statement', text: 'The brake holds the car.', language: 'en' }], state: of.state, answers: [second!], why: 'Says what it holds.' });
  await openTab(page);
  await reviewRow(panel(page), id).click();
  await expect(page.getByTestId('status')).toContainText(`Previewing proposal ${id}`);
  await readyToDecide(page, 'review-proposal-accept-next');
  await page.getByTestId('review-proposal-accept-next').click();
  await expect(page.getByTestId('status')).toContainText('Previewing proposal P2');
  await pressUndo(page);
  await pressUndo(page);
  await expect(await statementOfG1(page)).toHaveValue('One.');
  await expect.poll(() => statuses(page)).toEqual(['open', 'open', 'open']);
  await expect(page.getByTestId('proposal-banner')).toHaveCount(0);
});

test('Undo asking what is next as its proposal closes takes back no decision made on the case (#1997)', async ({ page }) => {
  await opened(page, 'en');
  const [finding, second] = await filed(page);
  const id = await proposed(page, [second!]);
  await openTab(page);
  await reviewRow(panel(page), finding!).click();
  await page.getByTestId('review-resolve-start').click();
  await page.getByTestId('review-resolve-note').fill('Checked by hand.');
  await page.getByTestId('review-resolve').click();
  await expect.poll(async () => (await statuses(page))[0]).toBe('resolved');
  await reviewRow(panel(page), id).click();
  await expect(page.getByTestId('status')).toContainText(`Previewing proposal ${id}`);
  await readyToDecide(page, 'review-proposal-accept');
  // Undo's question to the core waits, and the proposal is closed before it is answered.
  const asks = await holdWorkerCalls(page, 'history');
  await pressUndo(page);
  await expect.poll(asks.waiting).toBeGreaterThan(0);
  const before = await asks.waiting();
  await page.getByTestId('proposal-close').click();
  await expect.poll(asks.waiting).toBeGreaterThan(before);
  await asks.release();
  await expect(page.getByTestId('proposal-banner')).toHaveCount(0);
  await page.waitForTimeout(500);
  expect((await statuses(page))[0]).toBe('resolved');
});
