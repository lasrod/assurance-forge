// An agent of a later review says an open prior finding no longer applies,
// and why (#832): the finding stays open, the list tags it, its detail says
// who said it, when and why, and the person resolves it as any finding. The
// agent is the scripted one of `?agents=fake`, whose calls go to the core
// itself; the finding is another session's, so prior to the one that says it.

import { expect, test, type Page } from '@playwright/test';
import { holdWorkerQueue } from './holdWorkerQueue';
import { reviewRow } from './reviewRow';

const SAMPLE = 'prechecks.sacm.xmi';
// Screenshots for the pull request, not compared: under test-results, which is not committed.
const SHOTS = 'test-results/832';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const panel = (page: Page) => page.getByTestId('review-panel');

interface Reply {
  answer: Record<string, unknown> | null;
  code: string | null;
  arguments: string[];
}

/** A call of the scripted agent Claude Code in `session`, answered on the core. */
const call = (page: Page, session: string, tool: string, args: Record<string, unknown> = {}) =>
  page.evaluate(([session, tool, args]) => window.__assuranceForgeAgents!.call('Claude Code', session, tool, args) as Promise<Reply>, [session, tool, args] as const);

async function opened(page: Page, language: 'en' | 'ja', theme: 'light' | 'dark' = 'light', size = { width: 1280, height: 1000 }) {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await page.addInitScript(() =>
    localStorage.setItem('assurance-forge.workspace.v3', JSON.stringify({ open: { start: true, end: true, bottom: true }, size: { bottom: 30 } })),
  );
  await page.setViewportSize(size);
  await page.goto(`/?sample=${SAMPLE}&lang=${language}&theme=${theme}&agents=fake`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

/** G3's packet for `session`: its reference and its first pass. */
async function packet(page: Page, session: string) {
  const read = await call(page, session, 'review_packet', { node: 'G3' });
  expect(read.code).toBeNull();
  const packet = read.answer as { packet_ref: string; packet: { passes: Array<{ id: string; guideline_ids: string[] }> } };
  return { ref: packet.packet_ref, pass: packet.packet.passes[0] };
}

/** A finding on G3 by session s1, `problem`; then session s2 says it no longer applies. Its id. */
async function saidNoLonger(page: Page, problem = 'Vague.'): Promise<string> {
  const first = await packet(page, 's1');
  const filed = await call(page, 's1', 'file_finding', { packet: first.ref, pass: first.pass.id, guideline: first.pass.guideline_ids[0], problem });
  expect(filed.code).toBeNull();
  const id = (filed.answer as { finding: string }).finding;
  // Its own session withdraws it instead.
  expect((await call(page, 's1', 'no_longer_applies', { packet: first.ref, pass: first.pass.id, finding: id, reason: 'Fixed.' })).code).toBe('AF-MCP-023');
  const later = await packet(page, 's2');
  const said = await call(page, 's2', 'no_longer_applies', {
    packet: later.ref,
    pass: later.pass.id,
    finding: id,
    reason: 'G3 now states the stopping distance and the road it holds on.',
  });
  expect(said.code).toBeNull();
  return id;
}

async function reviewTab(page: Page) {
  const name = /^(Review|レビュー)( ?[(（]\d+( \+ (確認待ち )?\d+( to confirm)?)?[)）])?$/;
  await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
  await expect(panel(page)).toBeVisible();
}

for (const [language, theme, tag, line, statusLine] of [
  ['en', 'light', 'said no longer to apply', 'No longer applies, said by the agent Claude Code, ', 'Claude Code said F1 on Goal G3 no longer applies'],
  ['en', 'dark', 'said no longer to apply', 'No longer applies, said by the agent Claude Code, ', 'Claude Code said F1 on Goal G3 no longer applies'],
  ['ja', 'light', 'もう該当しないとの報告', 'エージェント Claude Code が ', 'もう該当しないと報告しました'],
] as const) {
  test(`an agent's word that a finding no longer applies is shown on it, for the person to resolve (${language}, ${theme})`, async ({ page }, info) => {
    await opened(page, language, theme);
    const id = await saidNoLonger(page);
    await expect(page.getByTestId('status')).toContainText(statusLine);
    await reviewTab(page);

    // Still open, waiting on the person, tagged with the agent's word.
    const row = reviewRow(panel(page), id);
    await expect(row).toContainText(tag);
    await row.click();
    const said = page.getByTestId('review-finding-no-longer-applies');
    await expect(said).toContainText(line);
    await expect(page.getByTestId('review-finding-no-longer-reason')).toHaveText('G3 now states the stopping distance and the road it holds on.');
    await expect(page.getByTestId('review-confirm-gone')).toBeVisible();
    if (info.project.name === 'chromium') {
      await page.getByTestId('review-finding').screenshot({ path: `${SHOTS}/detail-${language}-${theme}.png` });
      await panel(page).screenshot({ path: `${SHOTS}/panel-${language}-${theme}.png` });
    }
    if (language === 'ja' || theme === 'dark') return;

    // An agent reading the review sees the word, with why.
    const review = await call(page, 's3', 'review');
    const findings = (review.answer as { findings: Array<{ id: string; status: string; no_longer_applies?: { reason: string } }> }).findings;
    expect(findings.find((each) => each.id === id)).toMatchObject({ status: 'open', no_longer_applies: { reason: 'G3 now states the stopping distance and the road it holds on.' } });

    // The person resolves it otherwise, as any finding: the word stays as what it was resolved on.
    await page.getByTestId('review-more').click();
    await page.getByRole('menuitem', { name: 'Resolve another way…' }).click();
    await page.getByTestId('review-resolve-note').fill('G3 was reworded.');
    await page.getByTestId('review-resolve').click();
    await expect
      .poll(async () => {
        const after = (await call(page, 's3', 'review')).answer as { findings: Array<{ id: string; status: string; no_longer_applies?: { reason: string } }> };
        const resolved = after.findings.find((each) => each.id === id);
        return [resolved?.status, resolved?.no_longer_applies?.reason ?? null];
      })
      .toEqual(['resolved', 'G3 now states the stopping distance and the road it holds on.']);
    const again = await packet(page, 's2');
    expect((await call(page, 's2', 'no_longer_applies', { packet: again.ref, pass: again.pass.id, finding: id, reason: 'Again.' })).code).toBe('AF-REVIEW-038');
  });
}

test('the person who disagrees says the finding still applies, and the word goes', async ({ page }) => {
  await opened(page, 'en');
  const id = await saidNoLonger(page);
  await reviewTab(page);
  await reviewRow(panel(page), id).click();
  await expect(page.getByTestId('review-finding-no-longer-applies')).toBeVisible();
  // Its node unchanged, Still applies is offered for the agent's word.
  // From the keyboard: the button takes itself away, and focus goes to the finding's heading.
  await page.getByTestId('review-confirm').focus();
  await page.keyboard.press('Enter');
  await expect(page.getByTestId('status')).toHaveText(`${id} still applies.`);
  await expect(page.getByTestId('review-finding-no-longer-applies')).toHaveCount(0);
  await expect(reviewRow(panel(page), id)).not.toContainText('said no longer to apply');
  await expect(page.getByTestId('review-confirm')).toHaveCount(0);
  await expect(page.getByTestId('review-resolve-start')).toBeVisible();
  await expect(page.getByTestId('review-finding').getByRole('heading', { level: 3 })).toBeFocused();
});

test('what is said no longer to apply is confirmed one after another from the keyboard, and Undo takes a decision back with the word (#1929)', async ({ page }) => {
  await opened(page, 'en');
  const ids = [await saidNoLonger(page, 'Vague.'), await saidNoLonger(page, 'Two claims in one.')];
  const work = await packet(page, 's1');
  const filed = await call(page, 's1', 'file_finding', { packet: work.ref, pass: work.pass.id, guideline: work.pass.guideline_ids[0], problem: 'No measure.' });
  const open = (filed.answer as { finding: string }).finding;
  await reviewTab(page);
  const tab = (name: string) => page.getByRole('tab', { name, exact: true }).or(page.locator('.datum-rail').getByRole('button', { name, exact: true })).filter({ visible: true });
  const group = (name: string) => panel(page).getByRole('group', { name, exact: true }).getByRole('option');
  const heading = page.getByTestId('review-finding').getByRole('heading', { level: 3 });
  await expect(tab('Review (1 + 2 to confirm)')).toBeVisible();
  await expect(group('Needs work (1)')).toHaveCount(1);
  await expect(group('To confirm (2)')).toHaveCount(2);

  // Down the list by the arrows, from what needs work into what is to be confirmed.
  await reviewRow(panel(page), open).click();
  await expect(page.getByTestId('review-confirm-gone')).toHaveCount(0);
  await page.keyboard.press('ArrowDown');
  await expect(heading).toContainText(ids[0]!);
  await page.keyboard.press('Control+Enter');
  await expect(heading).toContainText(ids[1]!);
  await expect(heading).toBeFocused();
  await expect(page.getByTestId('status')).toHaveText(`${ids[0]} confirmed as no longer applying. 1 left to confirm.`);
  await expect(tab('Review (1 + 1 to confirm)')).toBeVisible();
  // The last: nothing is left to open, so nothing more than itself is confirmed.
  await expect(page.getByTestId('review-confirm-next')).toHaveCount(0);
  await page.keyboard.press('Control+Enter');
  await expect(tab('Review (1)')).toBeVisible();
  await expect(page.getByTestId('review-finding-resolved')).toContainText('Confirmed as no longer applying');

  // Undo, one step: it is back with the agent's word, where the user was.
  await expect(heading).toBeFocused();
  await page.getByTestId('status-undo').click();
  await expect(page.getByTestId('status')).toHaveText(`Undone: ${ids[1]} is as it was.`);
  await expect(tab('Review (1 + 1 to confirm)')).toBeVisible();
  await expect(heading).toContainText(ids[1]!);
  await expect(page.getByTestId('review-finding-no-longer-reason')).toBeVisible();
  await expect(page.getByTestId('status-undo')).toHaveCount(0);

  // Still applies, taken back by Ctrl+Z.
  await page.getByTestId('review-confirm').click();
  await expect(tab('Review (2)')).toBeVisible();
  await page.keyboard.press('Control+z');
  await expect(tab('Review (1 + 1 to confirm)')).toBeVisible();

  // The element edited since the word: it is out of date, and the finding needs work.
  await page.getByTestId('review-finding-node').click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
  await page.getByTestId('element-statement').fill('The brake stops the car.');
  await page.locator('.af-canvas-host').focus();
  await expect(tab('Review (2)')).toBeVisible();
  await expect(reviewRow(panel(page), ids[1]!)).toContainText('note out of date');
  await expect(page.getByTestId('review-finding-note-age')).toHaveText('The element has changed since this was said.');
  await expect(page.getByTestId('review-confirm-gone')).toHaveCount(0);
  // Undo is of the edit now, and with it the word is of the element again.
  await page.keyboard.press('Control+z');
  await expect(tab('Review (1 + 1 to confirm)')).toBeVisible();
});

test('two are confirmed and both taken back, the last first, before the case’s own edit (#1929)', async ({ page }) => {
  await opened(page, 'en');
  const ids = [await saidNoLonger(page, 'Vague.'), await saidNoLonger(page, 'Two claims in one.')];
  await reviewTab(page);
  // An edit of the case before them, of another element.
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('Home');
  await expect.poll(async () => (await hook(page)).selected).not.toBeNull();
  await page.getByTestId('element-statement').fill('The top claim, reworded.');
  await page.locator('.af-canvas-host').focus();
  await expect.poll(async () => (await hook(page)).revision).toBe(2);

  await reviewRow(panel(page), ids[0]!).click();
  await page.keyboard.press('Control+Enter');
  const heading = page.getByTestId('review-finding').getByRole('heading', { level: 3 });
  await expect(heading).toContainText(ids[1]!);
  await page.keyboard.press('Control+Enter');
  await expect(page.getByTestId('status')).toHaveText(`${ids[1]} confirmed as no longer applying. 0 left to confirm.`);
  await expect(heading).toBeFocused();

  // Pressed twice with no wait between: each takes back one decision.
  await page.keyboard.press('Control+z');
  await page.keyboard.press('Control+z');
  await expect(panel(page).getByRole('group', { name: 'To confirm (2)', exact: true }).getByRole('option')).toHaveCount(2);
  await expect(page.getByTestId('status')).toHaveText(`Undone: ${ids[0]} is as it was.`);
  expect((await hook(page)).revision).toBe(2);
  // Only then the case.
  await page.keyboard.press('Control+z');
  await expect.poll(async () => (await hook(page)).revision).toBe(3);
  await expect(panel(page).getByRole('group', { name: 'To confirm (2)', exact: true })).toBeVisible();
});

test('Undo and Redo pressed before the page has read the change are taken in turn, not dropped (#1929)', async ({ page }) => {
  await opened(page, 'en');
  const id = await saidNoLonger(page);
  await reviewTab(page);
  await reviewRow(panel(page), id).click();
  // Nothing to undo until this is made: both in one turn of the page.
  const at = (id: string, keys: string[]) =>
    page.evaluate(([id, keys]) => {
      if (id) document.querySelector<HTMLElement>(`[data-testid="${id}"]`)!.click();
      for (const key of keys) document.body.dispatchEvent(new KeyboardEvent('keydown', { key, ctrlKey: true, bubbles: true, cancelable: true }));
    }, [id, keys] as const);
  await at('review-confirm-gone', ['z']);
  await expect(page.getByTestId('status')).toHaveText(`Undone: ${id} is as it was.`);
  await expect(page.getByTestId('review-confirm-gone')).toBeVisible();

  // An edit, undone and made again: nothing to redo until the first is drawn.
  await page.getByTestId('review-finding-node').click();
  await page.getByTestId('element-statement').fill('The brake stops the car.');
  await page.locator('.af-canvas-host').focus();
  await expect.poll(async () => (await hook(page)).revision).toBe(2);
  await at('', ['z', 'y']);
  await expect.poll(async () => (await hook(page)).revision).toBe(4);
  await expect(page.getByTestId('element-statement')).toHaveValue('The brake stops the car.');
});

for (const size of [{ width: 760, height: 900 }, { width: 320, height: 640 }]) {
  test(`in a narrow dock, Ctrl+Enter on the list shows the reason first, and confirms at the second press (${size.width} px, #1929)`, async ({ page }) => {
    await opened(page, 'en', 'light', size);
    const id = await saidNoLonger(page);
    await reviewTab(page);
    const row = reviewRow(panel(page), id);
    await row.click();
    await row.focus();
    await expect(page.getByTestId('review-finding')).toBeHidden();
    await page.keyboard.press('Control+Enter');
    const heading = page.getByTestId('review-finding').getByRole('heading', { level: 3 });
    await expect(heading).toBeFocused();
    await expect(page.getByTestId('review-finding-no-longer-reason')).toBeInViewport({ ratio: 1 });
    await expect(page.getByTestId('review-confirm-gone')).toBeVisible();
    await page.keyboard.press('Control+Enter');
    await expect(page.getByTestId('review-finding-resolved')).toContainText('Confirmed as no longer applying');
  });
}

test('several are confirmed in one step from the keyboard, but the one left out and the one that needs work, and one Undo takes them back (#1929)', async ({ page }) => {
  await opened(page, 'en');
  const ids = [await saidNoLonger(page, 'Vague.'), await saidNoLonger(page, 'Two claims in one.'), await saidNoLonger(page, 'Names no road.')];
  const work = await packet(page, 's1');
  const filed = await call(page, 's1', 'file_finding', { packet: work.ref, pass: work.pass.id, guideline: work.pass.guideline_ids[0], problem: 'No measure.' });
  const open = (filed.answer as { finding: string }).finding;
  await reviewTab(page);
  const tab = (name: string) => page.getByRole('tab', { name, exact: true }).or(page.locator('.datum-rail').getByRole('button', { name, exact: true })).filter({ visible: true });
  await expect(tab('Review (1 + 3 to confirm)')).toBeVisible();

  await page.getByTestId('review-confirm-all').focus();
  await page.keyboard.press('Enter');
  const dialog = page.getByRole('dialog', { name: 'Confirm that these no longer apply' });
  const each = dialog.getByTestId('confirm-all-finding');
  // Those to confirm alone, each with the agent's reason, said as the agent's.
  await expect(each).toHaveCount(3);
  await expect(dialog).not.toContainText('No measure.');
  for (const [index, id] of ids.entries()) {
    await expect(each.nth(index).getByRole('checkbox', { name: `${id} on Goal G3` })).toBeChecked();
    await expect(each.nth(index)).toContainText('said by the agent Claude Code');
    await expect(each.nth(index).getByRole('blockquote')).toHaveText('G3 now states the stopping distance and the road it holds on.');
  }
  await expect(dialog.getByRole('checkbox', { name: `${ids[0]} on Goal G3` })).toHaveAccessibleDescription(/^Vague\. No longer applies, said by the agent Claude Code, .+: G3 now states/);
  // Cancel confirms none.
  await page.keyboard.press('Escape');
  await expect(tab('Review (1 + 3 to confirm)')).toBeVisible();
  await expect(page.getByTestId('review-confirm-all')).toBeFocused();
  await page.keyboard.press('Enter');

  await dialog.getByRole('checkbox', { name: `${ids[1]} on Goal G3` }).focus();
  await page.keyboard.press('Space');
  await expect(dialog.getByTestId('confirm-all-confirm')).toHaveText('Confirm 2');
  await dialog.getByTestId('confirm-all-confirm').focus();
  // Held, Enter presses nothing more once the dialog has gone.
  await page.keyboard.down('Enter');
  await expect(dialog).toHaveCount(0);
  for (let held = 0; held < 8; held += 1) await page.keyboard.down('Enter');
  await page.keyboard.up('Enter');
  await expect(page.getByTestId('status')).toHaveText('2 findings confirmed as no longer applying. 1 left to confirm.');
  await expect(tab('Review (1 + 1 to confirm)')).toBeVisible();
  for (const id of [ids[1]!, open]) await expect(reviewRow(panel(page), id)).toHaveCount(1);
  // One is confirmed on its own, so there is no more to confirm together.
  await expect(page.getByTestId('review-confirm-all')).toHaveCount(0);
  // Its button gone, the focus is on one of those confirmed.
  await expect(page.getByTestId('review-finding').getByRole('heading', { level: 3 })).toBeFocused();
  await expect(page.getByTestId('review-finding').getByRole('heading', { level: 3 })).toContainText(ids[0]!);
  await expect(page.getByRole('dialog')).toHaveCount(0);

  // One step, and where the user then is.
  await page.keyboard.press('Control+z');
  await expect(page.getByTestId('status')).toHaveText('Undone: 2 findings are as they were.');
  await expect(tab('Review (1 + 3 to confirm)')).toBeVisible();
});

test('what is being confirmed together cannot be changed while it is answered (#1929)', async ({ page }) => {
  await opened(page, 'en');
  for (const problem of ['Vague.', 'Two claims in one.']) await saidNoLonger(page, problem);
  await reviewTab(page);
  await page.getByTestId('review-confirm-all').click();
  const dialog = page.getByRole('dialog', { name: 'Confirm that these no longer apply' });
  const boxes = dialog.getByRole('checkbox');
  await expect(boxes).toHaveCount(2);
  for (const box of await boxes.all()) await expect(box).toBeEnabled();
  const answer = await holdWorkerQueue(page, 'confirmTogether');
  await dialog.getByTestId('confirm-all-confirm').click();
  await expect(boxes).toHaveCount(2);
  for (const at of [0, 1]) {
    await expect(boxes.nth(at)).toBeChecked();
    await expect(boxes.nth(at)).toBeDisabled();
  }
  await answer();
  await expect(dialog).toHaveCount(0);
  await expect(page.getByTestId('status')).toHaveText('2 findings confirmed as no longer applying. 0 left to confirm.');
});

test('those confirmed together say so (#1929)', async ({ page }) => {
  await opened(page, 'ja');
  const ids = [await saidNoLonger(page, 'Vague.'), await saidNoLonger(page, 'Two claims in one.')];
  await reviewTab(page);
  await reviewRow(panel(page), ids[0]!).click();
  await page.getByTestId('review-confirm-all').click();
  await page.getByRole('dialog', { name: 'もう該当しないことをまとめて確認' }).getByTestId('confirm-all-confirm').click();
  await expect(page.getByTestId('review-finding-resolved')).toContainText('まとめて確認した 2 件のうちの 1 件');
  await expect(page.getByTestId('status')).toHaveText('指摘 2 件はもう該当しないことを確認しました。確認待ちは残り 0 件です。');
});

test('Confirm all waits while a finding is being resolved, as Confirm does (#1929)', async ({ page }) => {
  await opened(page, 'en');
  const ids = [await saidNoLonger(page, 'Vague.'), await saidNoLonger(page, 'Two claims in one.')];
  await reviewTab(page);
  await reviewRow(panel(page), ids[0]!).click();
  const all = page.getByTestId('review-confirm-all');
  await expect(all).not.toHaveAttribute('aria-disabled', 'true');
  await page.getByTestId('review-actions').getByTestId('review-more').click();
  await page.getByRole('menuitem', { name: 'Resolve another way…' }).click();
  await expect(page.getByTestId('review-resolve-note')).toBeFocused();
  await expect(all).toHaveAttribute('aria-disabled', 'true');
  await all.click({ force: true });
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await page.keyboard.press('Escape');
});
