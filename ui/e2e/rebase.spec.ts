// The open proposals made again in the background (RS6 (b) of the
// responsiveness plan, P8). In a build that holds the core's worker for a
// while in every derived read (`slowChecks`), as a long check holds it: an
// edit is answered before any proposal is made again on the case it
// leaves; each is then made again one a call in the second lane, shown as
// last judged meanwhile and, once that has taken 300 ms, as being checked,
// nothing that needs it made again offered; and what is asked of one
// before it is made again makes it again first, in the core: a preview is
// refused and an accept refused as stale if that says so, and one still
// current is previewed and accepted. The report
// (ui/e2e/fixtures/rebase.review.json, written by the core's test
// `rs6_the_interface_fixture_is_four_proposals_on_their_own`) holds four
// proposals on their own: P1 G3's statement, P2 a Goal under S1, P3 G5's
// statement and P4 Sn5's.

import { expect, test, type Page } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { reviewRow } from './reviewRow';
import { exactly, testTime, wait } from './waits';

// Each derived read, a proposal made again among them, holds the core this long.
const SLOW = 800;
// How long, after an edit, until each proposal says it is being checked:
// that is said once the review of the edited revision is read, and that
// read waits in the second lane behind those asked before it (the read on
// its way at the edit, the problem list, the first proposal made again,
// the glossary), each held SLOW. From then on it is said until every
// proposal is made again, several SLOW later, so the wait is for a state
// that stays, and only its deadline depends on the reads ahead (#748).
const SAID = 20 * SLOW;
const SAMPLE = 'prechecks.sacm.xmi';
const REPORT = readFileSync(fileURLToPath(new URL('./fixtures/rebase.review.json', import.meta.url)), 'utf-8');

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const revision = async (page: Page) => (await hook(page))?.revision;
const panel = (page: Page) => page.getByTestId('review-panel');
const rows = (page: Page) => panel(page).getByRole('listbox', { name: 'Review' }).getByRole('option');
const row = (page: Page, id: string) => rows(page).and(reviewRow(page, id));
const banner = (page: Page) => page.getByTestId('proposal-banner');
const accept = (page: Page) => page.getByTestId('review-proposal-accept');
/** The case's revision the review shown was read at. */
const reviewRead = (page: Page) => page.evaluate(() => window.__assuranceForgeReads?.review ?? null);
/** The calls sent to the core since the log was last emptied, in order: `lane:method`. */
const sent = (page: Page) => page.evaluate(() => (window.__assuranceForgeSent ?? []).map((call) => `${call.lane}:${call.method}`));

/** The sample, slowed, with the report's four proposals in the Review tab, each current, and G3 selected. */
async function opened(page: Page, recent = false) {
  // Longer than the waits of any test here put together after the opening
  // (the first: two of SAID, then 30, 20 and 10 SLOW), so a slow runner
  // fails at the wait that was late, not with the test's own timeout.
  test.setTimeout(testTime(150 * SLOW));
  await page.setViewportSize({ width: 1280, height: 1100 });
  // A dock tall enough to show the list beside the detail.
  await page.addInitScript(() =>
    localStorage.setItem('assurance-forge.workspace.v3', JSON.stringify({ open: { start: true, end: true, bottom: true }, size: { bottom: 26 } })),
  );
  if (recent) {
    // Opened from files, so each is a recent file: another first, then the sample.
    await page.goto(`/?lang=en&slowChecks=${SLOW}`);
    await page.getByTestId('open-file').setInputFiles('../testdata/sacm/sample.sacm.xmi');
    await expect.poll(() => revision(page), { timeout: wait(20 * SLOW) }).toBe(1);
    await page.getByTestId('open-file').setInputFiles(`../testdata/sacm/${SAMPLE}`);
    await expect(page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: / Sn6( ?[,、]|$)/ })).not.toHaveCount(0, { timeout: wait(20 * SLOW) });
  } else {
    await page.goto(`/?sample=${SAMPLE}&lang=en&slowChecks=${SLOW}`);
    await expect.poll(() => revision(page), { timeout: wait(20 * SLOW) }).toBe(1);
  }
  await page.getByTestId('open-review-file').setInputFiles({ name: 'prechecks.review.json', mimeType: 'application/json', buffer: Buffer.from(REPORT) });
  const name = /^Review( \(\d+\))?$/;
  await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
  await expect(panel(page)).toBeVisible();
  await expect(row(page, 'P4')).toHaveCount(1, { timeout: wait(20 * SLOW) });
  await expect(panel(page).getByTestId('checking-note')).toHaveCount(0, { timeout: wait(20 * SLOW) });
  for (const id of ['P1', 'P2', 'P3', 'P4']) await expect(row(page, id)).not.toContainText(/case edited since|checking against the case/);
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: / G3( ?[,、]|$)/ }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
  await expect(page.getByTestId('element-identifier')).toHaveValue('G3', { timeout: wait(10 * SLOW) });
}

/** Sets the selected node's name, from Element Properties. */
async function rename(page: Page, name: string) {
  const field = page.getByTestId('element-name');
  await field.fill(name);
  await field.press('Enter');
}

test('an edit is answered before the proposals are made again, each says it is being checked until it is, and a newer edit takes over', async ({ page }) => {
  await opened(page);
  await page.evaluate(() => {
    window.__assuranceForgeSent = [];
  });
  await rename(page, 'Braking');
  // Answered at once, the edit waiting at most for a read already sent: no
  // proposal is made again inside it. The 2 SLOW, here and after each edit
  // below, is that bound, shorter than the four made again (4 SLOW), so it
  // is never lengthened.
  await expect.poll(() => revision(page), { timeout: exactly(2 * SLOW) }).toBe(2);
  // Until the review of the edit is read, the review says it is being
  // checked: from 300 ms after the edit until that read, behind at least two
  // others, so the wait is short (2 SLOW) and not for long.
  await expect(panel(page).getByTestId('checking-note')).toBeVisible({ timeout: exactly(2 * SLOW) });
  // Each waits to be made again, shown as last judged, and says so.
  for (const id of ['P1', 'P2', 'P3', 'P4']) await expect(row(page, id)).toContainText('checking against the case', { timeout: wait(SAID) });
  await expect(row(page, 'P1')).not.toContainText('case edited since');

  // A newer edit while they are made again: those asked for revision 2 are
  // dropped, and each is made again on revision 3.
  await rename(page, 'Braking again');
  await expect.poll(() => revision(page), { timeout: exactly(2 * SLOW) }).toBe(3);
  // Revision 2's review said so too: the tag is of revision 3 only once its review is read.
  await expect.poll(() => reviewRead(page), { timeout: wait(SAID) }).toBe(3);
  await expect(row(page, 'P2')).toContainText('checking against the case');
  // Chosen, one is not previewed, and nothing that needs it made again is offered.
  await row(page, 'P2').click();
  await expect(page.getByTestId('review-proposal-checking')).toHaveText('Checking against the case…');
  await expect(banner(page)).toHaveCount(0);
  await expect(accept(page)).toHaveAttribute('aria-disabled', 'true');
  await accept(page).click({ force: true });
  await expect(page.getByRole('dialog')).toHaveCount(0);

  // Made again: G3's statement was proposed on a G3 since edited, and is
  // stale; the others are current, and the one chosen is previewed again
  // once chosen.
  await expect(row(page, 'P1')).toContainText('case edited since', { timeout: wait(30 * SLOW) });
  for (const id of ['P2', 'P3', 'P4']) {
    await expect(row(page, id)).not.toContainText('checking against the case');
    await expect(row(page, id)).not.toContainText('case edited since');
  }
  await expect(page.getByTestId('review-proposal-checking')).toHaveCount(0);
  // One a call, each in the second lane, never in the first.
  const calls = await sent(page);
  expect(calls.filter((call) => call.endsWith(':rebaseNext')).length).toBeGreaterThanOrEqual(4);
  expect(calls).not.toContain('first:rebaseNext');
  // The review read with them is current: one chosen now is previewed.
  await expect(panel(page).getByTestId('checking-note')).toHaveCount(0, { timeout: wait(20 * SLOW) });
  await row(page, 'P2').click();
  await expect(banner(page)).toContainText('Previewing P2', { timeout: wait(10 * SLOW) });
  await expect(accept(page)).not.toHaveAttribute('aria-disabled', 'true');
});

test('a proposal asked for before it is made again is made again first: one stale is refused, one current is previewed and accepted', async ({ page }) => {
  // The page's clock is held through the asks, so none is late enough to
  // say it is being checked: each is asked of the proposal as last judged.
  await page.clock.install();
  await opened(page);
  await page.clock.pauseAt((await page.evaluate(() => Date.now())) + 1000);
  await rename(page, 'Braking');
  await expect.poll(() => revision(page), { timeout: exactly(2 * SLOW) }).toBe(2);
  await expect(row(page, 'P1')).not.toContainText('checking against the case');
  await expect(row(page, 'P1')).not.toContainText('case edited since');

  // P1, G3's statement, shown current: the preview asked is refused, made
  // again on the edited G3 first, and so is its accept.
  const stale = 'Nothing changed. The case was edited since the proposal was made: check it against the case first.';
  await row(page, 'P1').click();
  await expect(page.getByTestId('status')).toHaveText(stale, { timeout: wait(10 * SLOW) });
  await expect(banner(page)).toHaveCount(0);
  await page.evaluate(() => {
    window.__assuranceForgeSent = [];
  });
  await accept(page).click();
  await page.getByRole('dialog').getByTestId('proposal-accept-confirm').click();
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await expect.poll(() => sent(page), { timeout: wait(10 * SLOW) }).toContain('first:acceptProposal');
  await expect(page.getByTestId('status')).toHaveText(stale);
  await expect(row(page, 'P1')).toHaveCount(1);
  expect(await revision(page)).toBe(2);

  // P2, a Goal under S1, still current once made again: previewed, and accepted.
  await row(page, 'P2').click();
  await expect(banner(page)).toContainText('Previewing P2', { timeout: wait(10 * SLOW) });
  await accept(page).click();
  await page.getByRole('dialog').getByTestId('proposal-accept-confirm').click();
  await expect(page.getByTestId('status')).toContainText('P2', { timeout: wait(10 * SLOW) });
  await expect(banner(page)).toHaveCount(0);

  // The clock let go: the rest are made again on the case as it is now.
  await page.clock.resume();
  await expect(row(page, 'P1')).toContainText('case edited since', { timeout: wait(30 * SLOW) });
  await expect(row(page, 'P2')).toHaveCount(0, { timeout: wait(20 * SLOW) });
  for (const id of ['P3', 'P4']) {
    await expect(row(page, id)).not.toContainText('checking against the case', { timeout: wait(30 * SLOW) });
    await expect(row(page, id)).not.toContainText('case edited since');
  }
});

test('Save Review while the proposals are made again saves them made again on the case', async ({ page }) => {
  await opened(page);
  await rename(page, 'Braking');
  await expect.poll(() => revision(page), { timeout: exactly(2 * SLOW) }).toBe(2);
  await expect(row(page, 'P1')).toContainText('checking against the case', { timeout: wait(SAID) });
  const download = page.waitForEvent('download', { timeout: wait(20 * SLOW) });
  await page.getByRole('menuitem', { name: 'Review', exact: true }).click();
  await page.getByRole('menu', { name: 'Review' }).getByRole('menuitem', { name: 'Save Review' }).click();
  const saved = await download;
  const report = JSON.parse(readFileSync(await saved.path(), 'utf-8')) as { case: { digest: string }; proposals: { id: string; against: string | null }[] };
  // Each made again on the case as it is now: P1, on a G3 since edited, is
  // stale, still against the case it was made on; the others are made
  // against the case renamed.
  const was = (JSON.parse(REPORT) as { case: { digest: string } }).case.digest;
  expect(report.case.digest).not.toBe(was);
  const proposal = Object.fromEntries(report.proposals.map((each) => [each.id, each]));
  expect(proposal.P1.against).toBe(was);
  for (const id of ['P2', 'P3', 'P4']) expect([id, proposal[id].against]).toEqual([id, report.case.digest]);
  await expect(page.getByTestId('status')).toHaveText('Downloaded prechecks.review.json.');
  // The page shows them as saved, the slices it was asking for no longer needed.
  await expect(row(page, 'P1')).toContainText('case edited since', { timeout: wait(20 * SLOW) });
  for (const id of ['P2', 'P3', 'P4']) await expect(row(page, id)).not.toContainText(/case edited since|checking against the case/);
});

test('a recent file chosen and gone while the proposals are made again leaves them made again', async ({ page }) => {
  await opened(page, true);
  // The revisions go on from the file opened first.
  const at = (await revision(page)) ?? 0;
  await rename(page, 'Braking');
  await expect.poll(() => revision(page), { timeout: exactly(2 * SLOW) }).toBe(at + 1);
  // Said once the review of the revision is read, behind the slowed reads of the opening.
  await expect(row(page, 'P1')).toContainText('checking against the case', { timeout: wait(SAID) });
  // The other recent file's copy taken away, as clearing site data elsewhere would; then chosen.
  await page.evaluate(
    () =>
      new Promise<void>((resolve, reject) => {
        const opening = indexedDB.open('assurance-forge');
        opening.onsuccess = () => {
          const transaction = opening.result.transaction('recent-bytes', 'readwrite');
          transaction.objectStore('recent-bytes').delete('sample.sacm.xmi');
          transaction.oncomplete = () => {
            opening.result.close();
            resolve();
          };
          transaction.onerror = () => reject(transaction.error);
        };
        opening.onerror = () => reject(opening.error);
      }),
  );
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Open Recent' }).click();
  await page.getByRole('menuitem', { name: 'sample.sacm.xmi' }).click();
  // Asked about the changes not saved: the review's, if it is asked, then the case's.
  const losing = page.getByTestId('losing-close');
  const unsaved = page.getByTestId('unsaved-discard');
  await expect(losing.or(unsaved)).toBeVisible();
  if (await losing.isVisible()) await losing.click();
  await unsaved.click();
  await expect(page.getByTestId('status')).toContainText('That file is no longer there', { timeout: wait(10 * SLOW) });
  // The case stays open, and its proposals are made again all the same.
  expect(await revision(page)).toBe(at + 1);
  await expect(row(page, 'P1')).toContainText('case edited since', { timeout: wait(30 * SLOW) });
  for (const id of ['P2', 'P3', 'P4']) await expect(row(page, id)).not.toContainText(/case edited since|checking against the case/);
});

/** The proposals of the recovery copy the browser keeps of the sample, each with whether it was current. */
const copied = (page: Page) =>
  page.evaluate(
    (name) =>
      new Promise<{ id: string; current: boolean }[] | null>((resolve) => {
        const opening = indexedDB.open('assurance-forge-recovery');
        opening.onerror = () => resolve(null);
        opening.onsuccess = () => {
          const db = opening.result;
          if (!db.objectStoreNames.contains('copies')) {
            db.close();
            resolve(null);
            return;
          }
          const got = db.transaction('copies').objectStore('copies').get(name);
          got.onsuccess = () => {
            db.close();
            const kept = got.result as { copy: string } | undefined;
            if (!kept) return resolve(null);
            // The copy holds the review as JSON among the case's text: its proposals, each with `current` when it was.
            const review = (JSON.parse(kept.copy) as { review?: { proposals?: { id: string; current?: boolean }[] } }).review;
            resolve((review?.proposals ?? []).map((each) => ({ id: each.id, current: each.current === true })));
          };
          got.onerror = () => resolve(null);
        };
      }),
    SAMPLE,
  );

test('the recovery copy is kept again once the proposals are made again, each current', async ({ page }) => {
  await opened(page);
  // An edit none of them touches: once made again, none moves the review.
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: / G1( ?[,、]|$)/ }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G1');
  // Its details shown, read behind a slowed read: the name set is G1's.
  await expect(page.getByTestId('element-identifier')).toHaveValue('G1', { timeout: wait(10 * SLOW) });
  await rename(page, 'Top');
  await expect.poll(() => revision(page), { timeout: exactly(2 * SLOW) }).toBe(2);
  await expect(row(page, 'P4')).toContainText('checking against the case', { timeout: wait(SAID) });
  // Kept a second after the edit, while they wait: none recorded current.
  await expect.poll(() => copied(page), { timeout: wait(10 * SLOW) }).toEqual(['P1', 'P2', 'P3', 'P4'].map((id) => ({ id, current: false })));
  // Kept again once every one is made again.
  await expect.poll(() => copied(page), { timeout: wait(30 * SLOW) }).toEqual(['P1', 'P2', 'P3', 'P4'].map((id) => ({ id, current: true })));
  for (const id of ['P1', 'P2', 'P3', 'P4']) await expect(row(page, id)).not.toContainText(/case edited since|checking against the case/);
});
