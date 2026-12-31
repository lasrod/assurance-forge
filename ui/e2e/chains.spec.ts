// Proposals built on others (AU4 of docs/roadmap/agent-authoring.md): the
// Review tab says what each is built on, accepts a chain as one change and
// offers to reject those built on a proposal rejected; a proposal built on
// another, previewed, shows that one's changes as its. The chain comes from
// a review report (ui/e2e/fixtures/chain.review.json, written by the core's
// test `au4_the_interface_fixture_is_a_chain_of_three`): P1 a Goal under G3,
// P2 a Solution under it, P3 the Solution's statement.

import { expect, test, type Page } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { toggletipSaid } from './patterns';
import { reviewReady, reviewRow } from './reviewRow';
import { wait } from './waits';

const SAMPLE = 'prechecks.sacm.xmi';
const REPORT = readFileSync(fileURLToPath(new URL('./fixtures/chain.review.json', import.meta.url)), 'utf-8');

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const panel = (page: Page) => page.getByTestId('review-panel');
const rows = (page: Page) => panel(page).getByRole('listbox', { name: /^(Review|レビュー)$/ }).getByRole('option');
const banner = (page: Page) => page.getByTestId('proposal-banner');
/** The row of proposal `id`. */
const row = (page: Page, id: string) => rows(page).and(reviewRow(page, id));
/** Chooses proposal `id`'s row, scrolled into the list's view first. */
async function choose(page: Page, id: string) {
  // A row moves to another element's group as what it names leaves the case (#1031): retried until it stays.
  await expect(async () => row(page, id).scrollIntoViewIfNeeded({ timeout: wait(1000) })).toPass();
  await row(page, id).click();
}

async function previewReady(page: Page, id: string) {
  await expect(banner(page)).toContainText(`Previewing ${id}`);
  await reviewReady(page, id);
}

async function opened(page: Page, { report = REPORT, size = { bottom: 26 }, width = 1280, query = '&lang=en', last = 'P3' }: { report?: string; last?: string; size?: Record<string, number>; width?: number; query?: string } = {}) {
  await page.setViewportSize({ width, height: 1100 });
  // A dock tall enough to show the list beside the detail.
  await page.addInitScript(
    (size) => localStorage.setItem('assurance-forge.workspace.v3', JSON.stringify({ open: { start: true, end: true, bottom: true }, size })),
    size,
  );
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await page.getByTestId('open-review-file').setInputFiles({ name: 'prechecks.review.json', mimeType: 'application/json', buffer: Buffer.from(report) });
  const name = /^(Review|レビュー)( ?[(（]\d+[)）])?$/;
  await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
  await expect(panel(page)).toBeVisible();
  await expect(row(page, last)).toHaveCount(1);
}

test('each says what it is built on, and the first accepts the chain as one change', async ({ page }) => {
  await opened(page);
  await expect(row(page, 'P2')).toContainText('after P1');
  await choose(page, 'P2');
  // Its tag says "after P1"; what that means is behind a (?) beside it (RV7).
  const detail = page.getByTestId('review-proposal');
  await expect(detail.getByRole('heading', { level: 3 })).toContainText('after P1');
  const about = page.getByTestId('review-proposal-after-tip').getByRole('button', { name: 'About after P1' });
  await about.click();
  await expect(await toggletipSaid(page.getByTestId('review-proposal-after-tip'))).toHaveText('Accepted with P1 or after it.');
  await page.keyboard.press('Escape');
  // Not on its own: with P1, which the button says in Accept's place (#1649).
  await expect(page.getByTestId('review-proposal-accept')).toHaveCount(0);
  await expect(page.getByTestId('review-proposal-accept-needed')).toHaveText('Accept P1 and P2…');
  await expect(page.getByTestId('review-proposal-accept-chain')).toHaveCount(0);
  await expect(page.getByTestId('review-proposal-accept-next')).toHaveCount(0);
  // The one it is built on is a click away (RT9); previewed as it is chosen, it accepts the chain from the bar.
  await detail.getByTestId('review-proposal-built-on').getByRole('button', { name: 'P1' }).click();
  await expect(heading(page)).toContainText('Proposal P1');
  await expect(heading(page)).toBeFocused();
  await previewReady(page, 'P1');
  const chain = page.getByTestId('review-proposal-accept-chain');
  await expect(chain).toHaveText('Accept P1 and the 2 after it…');
  await chain.click();
  const dialog = page.getByRole('dialog', { name: 'Accept P1 and the 2 after it' });
  await expect(dialog.getByTestId('proposal-accept-chain').getByRole('listitem')).toHaveText([/^P1 · Adds a new Goal/, /^P2 · Adds a new Solution/, /^P3 · Sets the statement/]);
  // Undo is said after, not before (DPr1, DPr2).
  await expect(dialog).not.toContainText('Undo');
  await dialog.getByTestId('proposal-accept-confirm').click();
  await expect(page.getByTestId('status')).toContainText('P1, P2, P3');
  // Accepted while previewed: it was closed first, and the case is shown.
  await expect(banner(page)).toHaveCount(0);
  for (const id of ['P1', 'P2', 'P3']) await expect(row(page, id)).toHaveCount(0);
  // One step: Undo takes the whole chain back.
  const before = (await hook(page))?.revision;
  await page.keyboard.press('Control+z');
  await expect.poll(async () => (await hook(page))?.revision).not.toBe(before);
  // And the three are undecided again (#1949).
  for (const id of ['P1', 'P2', 'P3']) await expect(row(page, id)).toHaveCount(1);
});

test('rejecting one names those built on it and rejects them too when asked', async ({ page }) => {
  await opened(page);
  await choose(page, 'P1');
  await previewReady(page, 'P1');
  await page.getByTestId('review-proposal-reject').click();
  const dialog = page.getByRole('dialog');
  await expect(dialog.getByTestId('proposal-reject-built-on')).toHaveText('Built on it: P2, P3.');
  // The dialog is described by nothing: the checkbox, by which they are (#1148).
  await expect(dialog).toHaveAccessibleDescription('');
  await expect(dialog.getByRole('checkbox', { name: 'Reject them too' })).toHaveAccessibleDescription('Built on it: P2, P3.');
  await dialog.getByTestId('proposal-reject-those').check();
  await dialog.getByTestId('proposal-reject-confirm').click();
  await expect(page.getByTestId('status')).toContainText('P1, P2, P3');
  for (const id of ['P1', 'P2', 'P3']) await expect(row(page, id)).toHaveCount(0);
});

test('rejected alone, those built on it are stale and say why', async ({ page }) => {
  await opened(page);
  await choose(page, 'P1');
  await previewReady(page, 'P1');
  await page.getByTestId('review-proposal-reject').click();
  await page.getByRole('dialog').getByTestId('proposal-reject-confirm').click();
  await choose(page, 'P2');
  await expect(page.getByTestId('review-proposal-held')).toHaveText('It is built on P1, which is rejected, removed or stale.');
});

// #976: Check against the case now said "Nothing is open to review, or the
// guideline catalogue could not be read." It names the one it is built on.
test('checked against the case now, one built on a rejected one says it is built on it', async ({ page }) => {
  await opened(page);
  await choose(page, 'P1');
  await previewReady(page, 'P1');
  await page.getByTestId('review-proposal-reject').click();
  await page.getByRole('dialog').getByTestId('proposal-reject-confirm').click();
  const said = page.getByTestId('review-detail').getByRole('alert');
  await choose(page, 'P2');
  await page.getByTestId('review-proposal-remake').click();
  await expect(said).toHaveText('P2 is built on P1, which is rejected.');
  // P3 is built on P2, stale only as P1 is rejected: P1 is named, as checking
  // P2 would be refused too.
  await choose(page, 'P3');
  await page.getByTestId('review-proposal-remake').click();
  await expect(said).toHaveText('P3 is built on P2, which is stale: it rests on P1, which is rejected.');
});

/**
 * The chain, with an agent's finding F1 on G3 that P2 answers: P2 is then
 * nested under F1, the row #785 squeezed, its tags saying what it waits
 * for, what it is built on and which agent made it.
 */
function nested(): string {
  const report = JSON.parse(REPORT);
  report.findings.push({
    id: 'F1',
    node: 'G3',
    guidelines: ['CL.1'],
    pass: 'wording',
    problem: 'Vague.',
    repair: null,
    reviewer: null,
    filedAt: report.savedAt,
    editedAt: null,
    sccgVersion: report.sccgVersion,
    filedAgainst: { role: 'claim', identifier: 'G3', statement: [{ lang: 'en', text: 'Unintended braking is mitigated.' }] },
    status: { state: 'open' },
    client: 'Claude Code',
  });
  report.proposals.find((each: { id: string }) => each.id === 'P2').answers = 'F1';
  return JSON.stringify(report);
}

/** How many lines tall `option` is, in its label's lines. */
const lines = (option: ReturnType<typeof row>) =>
  option.evaluate((element) => {
    const label = element.querySelector('.datum-list-item-label')!;
    return element.getBoundingClientRect().height / parseFloat(getComputedStyle(label).lineHeight);
  });

// #785: the label was left a column one letter wide beside tags that did not
// wrap, twenty lines tall. It keeps room to be read, the tags under it when
// the row is short of room: in a dock of its default height, a tall one, a
// narrow one beside wide Element Properties, and in Japanese.
for (const [name, size, width, query] of [
  ['the default dock', {}, 1280, '&lang=en'],
  ['a tall dock', { bottom: 26 }, 1280, '&lang=en'],
  ['a narrow dock', { end: 24 }, 1000, '&lang=en'],
  ['Japanese', {}, 1280, '&lang=ja'],
] as const) {
  test(`a row nested under its finding keeps its label readable beside long tags: ${name}`, async ({ page }) => {
    await opened(page, { report: nested(), size, width, query });
    await expect(rows(page)).toHaveText([/^P1 · /, /F1 · /, /^P2 · /, /^P3 · /]);
    // The list beside the detail, as in the issue: not one pane at a time.
    await expect(page.getByTestId('review-detail')).toBeVisible();
    const p2 = row(page, 'P2');
    await expect(p2).toHaveAttribute('data-level', '2');
    await expect(p2).toContainText(query === '&lang=en' ? 'after P1' : 'P1 の後');
    // The label keeps a width to be read in: 160px, or most of a narrower row.
    const label = await p2.locator('.datum-list-item-label').boundingBox();
    const option = await p2.boundingBox();
    expect(label!.width).toBeGreaterThanOrEqual(Math.min(160, option!.width * 0.6));
    // A few lines, as the level-1 rows are: not the twenty it was.
    expect(await lines(p2)).toBeLessThanOrEqual(5);
    expect(await lines(p2)).toBeLessThanOrEqual((await lines(row(page, 'P1'))) + 2);
  });
}

test('previewed, one built on another shows that one changes as its, and is not accepted alone', async ({ page }) => {
  await opened(page);
  await choose(page, 'P2');
  await expect(banner(page)).toContainText('Previewing P2');
  await expect(page.getByTestId('proposal-legend-theirs')).toContainText('changed by P1, which it is built on');
  // Only with P1 (#1649).
  await expect(page.getByTestId('review-proposal-accept')).toHaveCount(0);
  await expect(page.getByTestId('review-proposal-accept-needed')).toBeVisible();
  // The Goal P1 adds is marked as P1's, the Solution as P2's own.
  const drawn = await hook(page);
  expect(drawn.proposed?.theirs?.length ?? 0).toBeGreaterThan(0);
  expect(drawn.proposed?.added.length ?? 0).toBeGreaterThan(0);
});

/** Makes P4 on the Goal `node`, setting its statement, and goes back to the case. */
async function fourth(page: Page, node: 'G3' | 'G5') {
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: new RegExp(`\\b${node}( ?,|$)`) }).first().click();
  await page.getByTestId('element-review-propose').click();
  await expect(banner(page)).toContainText('Previewing P4');
  await page.getByTestId('element-statement').fill('Unintended braking is detected within 50 ms.');
  await page.locator('.af-canvas-host').focus();
  await expect(page.getByTestId('proposal-commands')).toHaveText('Changes: 1');
  await page.getByTestId('proposal-close').click();
  await expect(banner(page)).toHaveCount(0);
}

const heading = (page: Page) => page.getByTestId('review-proposal').getByRole('heading', { level: 3 });

test('Accept and open next goes through them in an order that can be accepted, without a question', async ({ page }) => {
  await opened(page);
  await fourth(page, 'G5');
  await choose(page, 'P4');
  await previewReady(page, 'P4');
  // Not P2 or P3, wherever they are listed: P1 is to be decided before them.
  await page.getByTestId('review-proposal-accept-next').click();
  await expect(page.getByTestId('status')).toHaveText('Proposal P4 accepted. Previewing proposal P1: your edits go into it, not the case.');
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await expect(banner(page)).toContainText('Previewing P1');
  await expect(heading(page)).toBeFocused();
  // The keyboard goes on from there.
  for (const [accepted, next] of [['P1', 'P2'], ['P2', 'P3']] as const) {
    await previewReady(page, accepted);
    await expect(page.getByTestId('review-proposal-accept-next')).toBeEnabled();
    await page.keyboard.press('ControlOrMeta+Enter');
    await expect(page.getByTestId('status')).toContainText(`Proposal ${accepted} accepted. Previewing proposal ${next}`);
    await expect(heading(page)).toContainText(`Proposal ${next}`);
    await expect(heading(page)).toBeFocused();
  }
  // The last has no next: Accept, which the same keys press (#1948).
  await expect(page.getByTestId('review-proposal-accept-next')).toHaveCount(0);
  await previewReady(page, 'P3');
  await expect(page.getByTestId('review-proposal-accept')).toBeEnabled();
  await page.keyboard.press('ControlOrMeta+Enter');
  await expect(page.getByTestId('status')).toHaveText('Proposal P3 accepted.');
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await expect(row(page, 'P3')).toHaveCount(0);
  await expect(page.getByTestId('review-proposal-all-decided')).toHaveText('Every proposal is decided.');
  await expect(heading(page)).toBeFocused();
  // Each Undo takes back one of them, the last first (#1949).
  for (const id of ['P3', 'P2', 'P1']) {
    await page.keyboard.press('ControlOrMeta+z');
    await expect(page.getByTestId('status')).toHaveText(`Proposal ${id} is open again.`);
    await expect(heading(page)).toContainText(`Proposal ${id}`);
    await expect(row(page, id)).toHaveCount(1);
  }
});

for (const width of [1280, 1920, 2560]) {
  test(`the last proposal is accepted by the same press in the same place as those before it, ${width} px wide (#1948)`, async ({ page }) => {
    await opened(page, { width });
    await choose(page, 'P1');
    const lead = page.getByTestId('review-actions').getByRole('button').first();
    let place: { x: number; y: number } | null = null;
    for (const [id, words] of [['P1', 'Accept and open next'], ['P2', 'Accept and open next'], ['P3', 'Accept']] as const) {
      await previewReady(page, id);
      await expect(heading(page)).toContainText(`Proposal ${id}`);
      await expect(lead).toHaveText(words);
      await expect(lead).toHaveAttribute('aria-keyshortcuts', /Enter/);
      await expect(lead).toHaveAttribute('data-variant', 'primary');
      const box = await lead.boundingBox();
      if (!box) throw new Error('no place');
      place ??= { x: box.x, y: box.y };
      expect({ x: box.x, y: box.y }).toEqual(place);
      await lead.click();
      await expect(page.getByTestId('status')).toContainText(`Proposal ${id} accepted.`);
    }
    await expect(page.getByRole('dialog')).toHaveCount(0);
    for (const id of ['P1', 'P2', 'P3']) await expect(row(page, id)).toHaveCount(0);
  });
}

test('Accept and open next, with Show done on and the detail alone shown', async ({ page }) => {
  await opened(page, { width: 480 });
  await page.getByTestId('review-view').click();
  await page.getByRole('menuitemcheckbox', { name: /^Show done/ }).click();
  if (await page.getByRole('menu').isVisible()) await page.keyboard.press('Escape');
  await choose(page, 'P1');
  await row(page, 'P1').press('Enter');
  await expect(page.getByTestId('review-list')).toBeHidden();
  await previewReady(page, 'P1');
  await page.getByTestId('review-proposal-accept-next').click();
  await expect(heading(page)).toContainText('Proposal P2');
  await expect(heading(page)).toBeFocused();
  await expect(banner(page)).toContainText('Previewing P2');
});

test('a double click on Accept and open next accepts one, not the next unread', async ({ page }) => {
  await opened(page);
  await choose(page, 'P1');
  await previewReady(page, 'P1');
  // The second press lands once the next one is shown, its button in the same place.
  await page.getByTestId('review-proposal-accept-next').dblclick({ delay: 150 });
  await expect(banner(page)).toContainText('Previewing P2');
  await expect(page.getByTestId('review-proposal-accept-next')).not.toHaveAttribute('aria-disabled', 'true');
  await expect(row(page, 'P2')).toHaveCount(1);
  await expect(page.getByTestId('status')).toContainText('Proposal P1 accepted.');
});

test('Accept and open next chooses one the accept made stale, to be checked first', async ({ page }) => {
  await opened(page);
  // P1 adds a Goal under G3, which P4 changes.
  await fourth(page, 'G3');
  await choose(page, 'P4');
  await previewReady(page, 'P4');
  await page.getByTestId('review-proposal-accept-next').click();
  await expect(heading(page)).toContainText('Proposal P1');
  await expect(heading(page)).toBeFocused();
  await expect(page.getByTestId('status')).toHaveText('Proposal P4 accepted.');
  await expect(banner(page)).toHaveCount(0);
  // Checked, it is previewed and can be accepted in turn.
  await page.getByTestId('review-proposal-remake').click();
  await expect(banner(page)).toContainText('Previewing P1');
  await expect(page.getByTestId('review-proposal-accept-next')).toBeVisible();
});

test('the Proposals filter lists each under the one it is built on, and Reject and open next goes on down it', async ({ page }) => {
  await opened(page);
  await fourth(page, 'G5');
  await panel(page).getByRole('radio', { name: 'Proposals 4' }).click();
  await expect(rows(page)).toHaveText([/^P1 · /, /^P2 · /, /^P3 · /, /^P4 · /]);
  for (const [id, level] of [['P2', '2'], ['P3', '3']] as const) await expect(row(page, id)).toHaveAttribute('data-level', level);
  // Others are built on P1: its rejection asks about them.
  await choose(page, 'P1');
  await expect(page.getByTestId('review-proposal-reject-next')).toHaveCount(0);
  await expect(page.getByTestId('review-proposal-reject')).toBeVisible();
  await choose(page, 'P4');
  await previewReady(page, 'P4');
  await page.getByTestId('review-proposal-reject-next').click();
  await expect(page.getByTestId('status')).toHaveText('Proposal P4 rejected. Previewing proposal P1: your edits go into it, not the case.');
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await expect(heading(page)).toBeFocused();
  await expect(row(page, 'P4')).toHaveCount(0);
});

test('one built on another is accepted with what it needs, as one change, and nothing built on it', async ({ page }) => {
  await opened(page);
  await choose(page, 'P2');
  await previewReady(page, 'P2');
  await page.getByTestId('review-proposal-accept-needed').click();
  const dialog = page.getByRole('dialog', { name: 'Accept P1 and P2' });
  await expect(dialog.getByTestId('proposal-accept-chain').getByRole('listitem')).toHaveText([/^P1 · Adds a new Goal/, /^P2 · Adds a new Solution/]);
  await dialog.getByTestId('proposal-accept-confirm').click();
  await expect(page.getByTestId('status')).toContainText('P1, P2');
  await expect(rows(page)).toHaveCount(1);
  // P3 needs nothing more, and is accepted alone.
  await choose(page, 'P3');
  await expect(page.getByTestId('review-proposal-accept')).not.toHaveAttribute('aria-disabled', 'true');
  await expect(page.getByTestId('review-proposal-accept-needed')).toHaveCount(0);
});

test('Enter held in the dialog that accepts several, or rejects one, presses nothing after it', async ({ page }) => {
  await opened(page);
  await choose(page, 'P2');
  await previewReady(page, 'P2');
  const held = async (button: string) => {
    await page.getByRole('dialog').getByTestId(button).focus();
    await page.keyboard.down('Enter');
    await expect(page.getByRole('dialog')).toHaveCount(0);
    // As the keyboard repeats a key held, until all has been answered and drawn.
    for (let each = 0; each < 20; each += 1) {
      await page.keyboard.down('Enter');
      await page.evaluate(() => new Promise(requestAnimationFrame));
    }
    await page.keyboard.up('Enter');
    await expect(page.getByRole('dialog')).toHaveCount(0);
    await expect(heading(page)).toBeFocused();
  };
  await page.getByTestId('review-proposal-accept-needed').click();
  await held('proposal-accept-confirm');
  await expect(heading(page)).toContainText('Proposal P2');
  await expect(page.getByTestId('review-proposal')).toContainText(/Accepted/);
  await expect(rows(page)).toHaveCount(1);
  await choose(page, 'P3');
  await page.getByTestId('review-proposal-reject').click();
  await held('proposal-reject-confirm');
  await expect(heading(page)).toContainText('Proposal P3');
  await expect(page.getByTestId('review-proposal-reopen')).toBeVisible();
  await expect(rows(page)).toHaveCount(0);
});

test('Undo straight after Accept and open next takes back what was accepted, not a change of the next', async ({ page }) => {
  await opened(page);
  await fourth(page, 'G5');
  await choose(page, 'P4');
  await previewReady(page, 'P4');
  await page.getByTestId('review-proposal-accept-next').click();
  await expect(banner(page)).toContainText('Previewing P1');
  await expect(heading(page)).toBeFocused();
  const changes = await page.getByTestId('proposal-commands').textContent();
  expect(changes).not.toBe('Changes: 0');
  await page.keyboard.press('ControlOrMeta+z');
  await expect(banner(page)).toHaveCount(0);
  await expect(page.getByTestId('status')).toHaveText('Proposal P4 is open again.');
  await expect(heading(page)).toContainText('Proposal P4');
  // The case is as it was before P4, which is undecided again (#1949).
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /\bG5( ?,|$)/ }).first().click();
  await expect(page.getByTestId('element-statement')).not.toHaveValue('Unintended braking is detected within 50 ms.');
  // P1 has all its changes.
  await choose(page, 'P1');
  await expect(page.getByTestId('proposal-commands')).toHaveText(changes ?? '');
});

test('Undo straight after Reject and open next opens the rejected one again, and leaves the next as it was', async ({ page }) => {
  await opened(page);
  await fourth(page, 'G5');
  await choose(page, 'P4');
  await previewReady(page, 'P4');
  await page.getByTestId('review-proposal-reject-next').click();
  await expect(banner(page)).toContainText('Previewing P1');
  await expect(heading(page)).toBeFocused();
  const changes = await page.getByTestId('proposal-commands').textContent();
  await page.keyboard.press('ControlOrMeta+z');
  await expect(banner(page)).toContainText('Previewing P4');
  await expect(page.getByTestId('status')).toHaveText('Proposal P4 is open again. Previewing proposal P4: your edits go into it, not the case.');
  await expect(heading(page)).toContainText('Proposal P4');
  await choose(page, 'P1');
  await expect(page.getByTestId('proposal-commands')).toHaveText(changes ?? '');
});

test('a rejected proposal is opened again, and those accepted together once they are undone', async ({ page }) => {
  await opened(page);
  await page.getByTestId('review-view').click();
  await page.getByRole('menuitemcheckbox', { name: /^Show done/ }).click();
  if (await page.getByRole('menu').isVisible()) await page.keyboard.press('Escape');
  await choose(page, 'P3');
  await previewReady(page, 'P3');
  await page.getByTestId('review-proposal-reject-next').click();
  await expect(page.getByTestId('status')).toContainText('Proposal P3 rejected.');
  await expect(banner(page)).toContainText('Previewing P1');
  await choose(page, 'P3');
  await expect(banner(page)).toHaveCount(0);
  await page.getByTestId('review-proposal-reopen').click();
  await expect(banner(page)).toContainText('Previewing P3');
  await expect(heading(page)).toBeFocused();
  await expect(page.getByTestId('review-proposal-reopen')).toHaveCount(0);
  // Accepted together, in the case: not opened again until undone.
  await choose(page, 'P1');
  await previewReady(page, 'P1');
  await page.getByTestId('review-proposal-accept-chain').click();
  await page.getByTestId('proposal-accept-confirm').click();
  await expect(page.getByTestId('status')).toContainText('P1, P2, P3');
  await choose(page, 'P2');
  await expect(heading(page)).toContainText('Proposal P2');
  await expect(page.getByTestId('review-proposal-reopen')).toHaveCount(0);
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  // Undone with the accept (#1949).
  await expect(page.getByTestId('status')).toHaveText('Proposals P1, P2, P3 are open again.');
  await expect(heading(page)).toContainText('Proposal P1');
  await choose(page, 'P2');
  await expect(banner(page)).toContainText('Previewing P2');
  await expect(page.getByTestId('review-proposal-accept-needed')).toBeVisible();
});

test('a double click on Reject and open next asks nothing of the next', async ({ page }) => {
  await opened(page);
  await fourth(page, 'G5');
  await choose(page, 'P4');
  await previewReady(page, 'P4');
  await page.getByTestId('review-proposal-reject-next').dblclick({ delay: 150 });
  await expect(banner(page)).toContainText('Previewing P1');
  await expect(page.getByTestId('review-proposal-accept')).toBeVisible();
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await expect(row(page, 'P1')).toHaveCount(1);
});

test('a later change names a node the proposal adds by the change that adds it, and a name and a statement each say which they are (#1779)', async ({ page }) => {
  const made = JSON.parse(REPORT) as { proposals: { id: string; commands: Record<string, unknown>[] }[] };
  const [first, second] = made.proposals;
  const [add, statement] = first.commands;
  const name = { ...statement, created: [], field: 'Name', text: 'Driver braking' };
  first.commands = [add, statement, name, ...second.commands];
  await opened(page, { report: JSON.stringify({ ...made, proposals: [first] }), last: 'P1' });
  await choose(page, 'P1');
  // Previewed, the diagram draws the goal and its identifier names it; closed, the change that adds it does.
  await expect(banner(page)).toContainText('Previewing P1');
  await page.getByTestId('proposal-close').click();
  await expect(banner(page)).toHaveCount(0);
  const lines = page.getByTestId('review-proposal-changes').getByRole('listitem');
  await expect(lines).toHaveText([/^1\u20133\. ?Changes 1 to 3: ?Adds a new Goal under G3 ?Name ?Driver braking ?Statement ?Braking is commanded only by the driver\.$/, /^Adds a new Solution under the node added by change 1$/]);
  // The goal and its two texts are three changes on one line; the solution is the fourth of the heading's four (#1816).
  await expect(page.getByRole('heading', { name: 'Changes (4)' })).toBeVisible();
  const number = lines.nth(0).locator('.af-proposal-number');
  await expect(number).toHaveText('1\u20133.');
  // Beside the line, as the list's own number of the next is, and said in words.
  const line = (await lines.nth(0).boundingBox())!;
  const beside = await number.evaluate((each) => {
    const text = document.createRange();
    text.selectNodeContents(each);
    const { left, right } = text.getBoundingClientRect();
    return { left, right };
  });
  expect(beside.right).toBeLessThanOrEqual(line.x + 1);
  expect(beside.left).toBeLessThan(line.x - 8);
  const spoken = await lines.nth(0).ariaSnapshot();
  expect(spoken).toContain('Changes 1 to 3: Adds a new Goal under');
  expect(spoken).not.toContain('1\u20133');
  expect(await lines.nth(1).evaluate((each) => [(each as HTMLLIElement).value, getComputedStyle(each).listStyleType])).toEqual([4, 'decimal']);
});

test('a line of changes far apart holds its number, and the indent stays narrow, in Japanese (#1816)', async ({ page }) => {
  const made = JSON.parse(REPORT) as { proposals: { id: string; commands: Record<string, unknown>[] }[] };
  const [first] = made.proposals;
  const [add, statement] = first.commands;
  // The new goal's texts among others: 1, 3, 5, … on its line.
  const between = Array.from({ length: 24 }, (_, at) => [
    { ...statement, created: [], element: 'G1', text: `G1 ${at}` },
    { ...statement, created: [], text: `Text ${at}` },
  ]).flat();
  first.commands = [add, ...between];
  await opened(page, { report: JSON.stringify({ ...made, proposals: [first] }), last: 'P1', query: '&lang=ja' });
  await choose(page, 'P1');
  const list = page.getByTestId('review-proposal-changes');
  const line = list.getByRole('listitem').first();
  const number = line.locator('.af-proposal-number');
  await expect(number).toHaveText(/^1、3、5、.*、49\. ?$/);
  const [inside, around] = [(await number.boundingBox())!, (await line.boundingBox())!];
  expect(inside.x).toBeGreaterThanOrEqual(around.x - 1);
  expect(inside.x + inside.width).toBeLessThanOrEqual(around.x + around.width + 1);
  expect(around.x - (await list.boundingBox())!.x).toBeLessThan(48);
});
