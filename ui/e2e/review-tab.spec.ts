// The Review tab as one list (FI9 and PP9 as amended, from a review of the
// interface): what waits on the user first, a proposal under the finding it
// answers, the done behind Show done, which Nothing open offers too; kind as
// a filter, From agents with what is new marked; Selected element only; how
// far the review got; while a proposal is previewed, the tab's actions
// unavailable, each saying why when tried, and the banner; a finding's
// element as a link with its statement, and its guidelines' titles.

import { expect, test, type Page } from '@playwright/test';
import { reviewReady, reviewRow } from './reviewRow';

const SAMPLE = 'prechecks.sacm.xmi';
const PROPOSED = 'Unintended braking is detected within 50 ms.';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const panel = (page: Page) => page.getByTestId('review-panel');
const rows = (page: Page) => panel(page).getByRole('listbox', { name: /^(Review|レビュー)$/ }).getByRole('option');
const banner = (page: Page) => page.getByTestId('proposal-banner');

async function opened(page: Page, query = '&lang=en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

async function select(page: Page, name: RegExp, id: string) {
  await page.getByRole('tree', { name: /Argument Navigator|論証ナビゲーター/ }).getByRole('treeitem', { name }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
}

/** Files a finding on the node selected, citing `guideline`, from Element Properties. */
async function file(page: Page, guideline: string, problem: string) {
  await page.getByTestId('element-review').getByTestId('element-review-file').click();
  await page.getByRole('dialog').getByRole('radio', { name: new RegExp(`^${guideline.replace('.', '\\.')} `) }).check({ force: true });
  await page.getByTestId('finding-problem').fill(problem);
  await page.getByTestId('finding-file').click();
  await expect(page.getByRole('dialog')).toHaveCount(0);
}

async function reviewTab(page: Page) {
  const name = /^(Review|レビュー)( ?[(（]\d+[)）])?$/;
  await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
  await expect(panel(page)).toBeVisible();
}

/** The first change adds controls beside Back to the case, moving the
 * button. Wait for the edit before pressing it, and for Review (which can
 * follow the banner) before choosing another proposal. */
async function closeWritten(page: Page, id: string, goal: string) {
  const proposal = reviewRow(panel(page), id);
  await expect(proposal).toContainText(`Sets the statement of ${goal}`);
  await page.getByTestId('proposal-close').click();
  await expect(banner(page)).toHaveCount(0);
  await expect(proposal).toContainText('waiting');
}

/** F1 on G3 and F2 on G2; P1 answering F1, setting G3's statement; P2 on G1 answering none. */
async function filled(page: Page) {
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  await select(page, /\bG2( ?[,、]|$)/, 'G2');
  await file(page, 'CL.2', 'Two claims in one.');
  await reviewTab(page);
  await rows(page).filter({ hasText: 'F1 ·' }).click();
  await page.getByTestId('review-propose').click();
  await expect(banner(page)).toContainText('Previewing P1 · for finding F1');
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await page.getByTestId('element-statement').fill(PROPOSED);
  await page.locator('.af-canvas-host').focus();
  await closeWritten(page, 'P1', 'G3');
  await page.getByTestId('review-propose-new').click();
  await expect(banner(page)).toContainText('Previewing P2');
  await select(page, /\bG1( ?[,、]|$)/, 'G1');
  await page.getByTestId('element-statement').fill('The brake is acceptably safe.');
  await page.locator('.af-canvas-host').focus();
  await closeWritten(page, 'P2', 'G1');
}

/** Turns an option of the Review tab's View menu on or off. */
async function viewOption(page: Page, name: RegExp) {
  await page.getByTestId('review-view').click();
  await page.getByRole('menuitemcheckbox', { name }).click();
  if (await page.getByRole('menu').isVisible()) await page.keyboard.press('Escape');
  await expect(page.getByRole('menu')).toHaveCount(0);
}

test('one list: proposals to decide first, a proposal under the finding it answers, kind as a filter', async ({ page }) => {
  await opened(page);
  await filled(page);
  await expect(page.getByRole('tab', { name: 'Review (4)' })).toBeVisible();
  await expect(rows(page)).toHaveText([/^P2 · /, /F2 · /, /F1 · /, /^P1 · /]);
  // The filters count what waits.
  const filter = panel(page);
  // A claim is checked once all its passes have filed (RP2): one finding each is not.
  for (const name of ['All 4', 'Proposals 2', 'Findings 2', 'From agents 0', 'Checked 0/12']) await expect(filter.getByRole('radio', { name, exact: true })).toBeVisible();
  await filter.getByRole('radio', { name: 'Proposals 2' }).click();
  await expect(rows(page)).toHaveText([/^P1 · .*for finding F1/, /^P2 · /]);
  await filter.getByRole('radio', { name: 'Findings 2' }).click();
  await expect(rows(page)).toHaveText([/F2 · /, /F1 · /]);
  await filter.getByRole('radio', { name: 'From agents 0' }).click();
  // Nothing waits, and nothing is done: no Show done beside it (RV3).
  await expect(page.getByTestId('review-none-open')).toHaveText('Nothing open.', { useInnerText: true });
  await expect(page.getByTestId('review-show-done')).toHaveCount(0);
});

test('Show done and Selected element only', async ({ page }) => {
  await opened(page);
  await filled(page);
  // P2 rejected: done, hidden until asked for.
  await rows(page).filter({ hasText: 'P2 ·' }).click();
  await reviewReady(page, 'P2');
  // Others wait: Reject…, which asks why, is under More (#1649).
  await page.getByTestId('review-proposal-more').click();
  await page.getByRole('menuitem', { name: 'Reject…' }).click();
  await page.getByTestId('proposal-reject-confirm').click();
  await expect(rows(page)).toHaveCount(3);
  await page.getByTestId('review-view').click();
  await expect(page.getByRole('menuitemcheckbox', { name: 'Show done (1)' })).toBeVisible();
  await page.keyboard.press('Escape');
  await viewOption(page, /^(Show done|完了も表示)/);
  await expect(rows(page).last()).toContainText('rejected');
  await viewOption(page, /^(Show done|完了も表示)/);
  // Nothing open, and nothing done that the filter would show: nothing beside it.
  await panel(page).getByRole('radio', { name: 'From agents 0' }).click();
  await expect(page.getByTestId('review-none-open')).toContainText('Nothing open.');
  await expect(page.getByTestId('review-show-done')).toHaveCount(0);
  await panel(page).getByRole('radio', { name: 'All 3' }).click();
  // On G1, only P2, rejected: what is done is a button away (RV3), and it
  // counts what it would show, not the whole review.
  await select(page, /\bG1( ?[,、]|$)/, 'G1');
  await viewOption(page, /^(Selected element only|選択中の要素のみ)/);
  await expect(page.getByTestId('review-none-open')).toContainText('Nothing open.');
  await expect(page.getByTestId('review-show-done')).toHaveText('Show done (1)');
  await page.getByTestId('review-show-done').click();
  await expect(rows(page)).toHaveText([/^P2 · /]);
  await expect(page.getByTestId('review-show-done')).toHaveCount(0);
  await page.getByTestId('review-view').click();
  await expect(page.getByRole('menuitemcheckbox', { name: 'Show done (1)' })).toHaveAttribute('aria-checked', 'true');
  await page.keyboard.press('Escape');
  await viewOption(page, /^(Show done|完了も表示)/);
  // On G3: F1, and P1 under it.
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await expect(rows(page)).toHaveText([/F1 · /, /^P1 · /]);
  await select(page, /\bG2( ?[,、]|$)/, 'G2');
  await expect(rows(page)).toHaveText([/F2 · /]);
});

test('while the list follows the selection, choosing a row leaves the selection where it is', async ({ page }) => {
  await opened(page);
  await select(page, /\bG2( ?[,、]|$)/, 'G2');
  await file(page, 'CL.2', 'Two claims in one.');
  await reviewTab(page);
  // P1 answers F1 on G2 and changes G5 alone.
  await rows(page).first().click();
  await page.getByTestId('review-propose').click();
  await select(page, /\bG5( ?[,、]|$)/, 'G5');
  await page.getByTestId('element-statement').fill('The driver is warned within 1 s.');
  await page.locator('.af-canvas-host').focus();
  await page.getByTestId('proposal-close').click();
  await select(page, /\bG2( ?[,、]|$)/, 'G2');
  await viewOption(page, /^Selected element only/);
  await expect(rows(page)).toHaveText([/F1 · /, /^P1 · /]);
  await rows(page).filter({ hasText: 'P1 ·' }).click();
  await expect(page.getByTestId('review-proposal')).toContainText('Proposal P1');
  expect((await hook(page)).selected).toBe('G2');
  await expect(rows(page)).toHaveText([/F1 · /, /^P1 · /]);
});

test('how far the review got, and the Checked filter', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  await reviewTab(page);
  // The sample's argument has twelve elements.
  // The Checked filter counts the elements checked, as the request strip
  // does (RP2): a claim once every pass of its profile has filed, so one
  // finding on G3 is not enough. It says how far the review got.
  await panel(page).getByRole('radio', { name: 'Checked 0/12', exact: true }).click();
  await expect(page.getByTestId('review-coverage')).toHaveText('Checked: 0 of 12 elements · with findings: 1 · changed since: 0');
  // Listed all the same, by its finding alone, as being checked.
  await expect(rows(page)).toHaveText([/^Goal G3 — .*being checked$/]);
});

test('a finding shows its element as a link, its statement as it is now, and its guidelines by title', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  await select(page, /\bG1( ?[,、]|$)/, 'G1');
  await reviewTab(page);
  await rows(page).first().click();
  // Choosing the row selects the element; the link does too.
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
  await expect(page.getByTestId('review-finding-statement')).toHaveText('Unintended braking is mitigated.');
  await expect(page.getByTestId('review-finding-guidelines').getByRole('listitem')).toHaveText([/^CL\.1 \S/]);
  await select(page, /\bG1( ?[,、]|$)/, 'G1');
  await page.getByTestId('review-finding-node').click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
  // Resolve… asks for the note in place; Cancel leaves it open.
  await page.getByTestId('review-resolve-start').click();
  await expect(page.getByTestId('review-resolve-note')).toBeFocused();
  await page.getByRole('button', { name: 'Cancel' }).click();
  await expect(page.getByTestId('review-resolve-start')).toBeVisible();
});

test('while a proposal is previewed the review waits, saying why when tried, and the banner steps through what it marks', async ({ page }) => {
  await opened(page);
  await filled(page);
  // Choosing it previews it (RT9).
  await rows(page).filter({ hasText: 'P1 ·' }).click();
  await expect(banner(page)).toContainText('Previewing P1 · for finding F1');
  // Accept and Reject are the tab's, beside the proposal, not the banner's.
  await expect(banner(page).getByRole('button', { name: /^(Accept|Reject)/ })).toHaveCount(0);
  // That edits go into it is said once, as it starts (PB1); no sentence stands in the tab (RV1).
  await expect(page.getByTestId('status')).toHaveText('Previewing proposal P1: your edits go into it, not the case.');
  await expect(banner(page)).not.toContainText('Edits you make now');
  await expect(page.getByTestId('proposal-legend')).toHaveText(/added\s+changed/);
  await expect(panel(page)).not.toContainText('You cannot file');
  // Propose changes… is there, unavailable, and says why when tried.
  const propose = page.getByTestId('review-propose-new');
  await expect(propose).toHaveAttribute('aria-disabled', 'true');
  await expect(propose).toHaveAccessibleDescription('Not while a proposal is previewed.');
  await propose.click({ force: true });
  await expect(page.locator('.datum-tooltip').filter({ hasText: 'Not while a proposal is previewed.' })).toBeVisible();
  await expect(banner(page)).toContainText('Previewing P1');
  await select(page, /\bG1( ?[,、]|$)/, 'G1');
  await page.getByTestId('proposal-step-next').click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
  // Its changes, shown in the Review tab.
  await page.getByTestId('proposal-commands').click();
  await expect(page.getByTestId('review-proposal')).toContainText('Proposal P1');
  await expect(page.getByTestId('review-proposal-quote')).toHaveText([PROPOSED]);
  await page.getByTestId('proposal-close').click();
  await expect(page.getByTestId('review-propose-new')).not.toHaveAttribute('aria-disabled', 'true');
});

test('in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja');
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await file(page, 'CL.1', '曖昧。');
  await reviewTab(page);
  for (const name of ['すべて 1', '提案 0', '指摘 1', 'エージェントから 0', 'チェック済み 0/12']) await expect(panel(page).getByRole('radio', { name, exact: true })).toBeVisible();
  await page.getByTestId('review-view').click();
  await expect(page.getByRole('menuitemcheckbox', { name: '完了も表示 (0)' })).toBeVisible();
  await page.keyboard.press('Escape');
  await page.getByRole('menuitem', { name: 'レビュー', exact: true }).click();
  await expect(page.getByRole('menu', { name: 'レビュー' }).getByRole('menuitem', { name: 'レビューでの名前…' })).toBeVisible();
  await page.keyboard.press('Escape');
  await rows(page).first().click();
  await expect(page.getByTestId('review-resolve-start')).toHaveText('解決…');
  await expect(page.getByTestId('review-propose')).toHaveText('修正を提案…');
});

// #1118: a resize to the compact layout (640×450, 1280×900 at 200%) keeps
// the focus on the Review row that had it, and the Review tab is chosen in
// its new dock, not Element (WCAG 2.4.3; DATUM's Workspace, lasrod/datum-ui#153).
test('a resize to the compact layout keeps the focus on the review row, its tab chosen', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  await reviewTab(page);
  const row = reviewRow(panel(page), 'F1');
  await row.focus();
  await expect(row).toBeFocused();
  await page.setViewportSize({ width: 640, height: 450 });
  await expect(page.locator('.datum-workspace')).toHaveAttribute('data-tier', 'narrow');
  await expect(page.getByRole('tab', { name: /^Review/ })).toHaveAttribute('aria-selected', 'true');
  await expect(row).toBeFocused();
});

// #1132: at 640×450 (1280×900 at 200%) the narrow tier's bottom dock and the
// centre's minimum need more height than the bars leave. The region between
// the menu bar and the status bar scrolls then, as DATUM's short stacked
// workspace asks of its container (decision 0022.7), never the window's root:
// a focused row moved the menu bar out of the window and drew the status bar
// over the dock's rows (WCAG 1.4.10, 2.4.11). How far a focused row is
// scrolled in is the browser's: Chromium and WebKit scroll it wholly into
// view, Firefox only while less than about a line of it shows (#1197), so
// there the row may end below the region, clipped by it, never covered.
test('in a short narrow window a focused row scrolls the workspace, not the window, and nothing covers it', async ({ page, browserName }) => {
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  await select(page, /\bG2( ?[,、]|$)/, 'G2');
  await file(page, 'CL.2', 'Two claims in one.');
  await page.setViewportSize({ width: 640, height: 450 });
  await reviewTab(page);
  await expect(page.locator('.datum-workspace')).toHaveAttribute('data-tier', 'narrow');
  for (const id of ['F2', 'F1']) {
    const row = reviewRow(panel(page), id);
    await row.focus();
    await expect(row).toBeFocused();
    const layout = await page.evaluate(() => {
      const box = (selector: string) => document.querySelector(selector)!.getBoundingClientRect();
      const root = document.querySelector('.datum-app')!;
      const main = document.querySelector('main.af-workspace')!;
      const dock = document.querySelector('.datum-workspace > .datum-workspace-dock[data-dock="bottom"]')!;
      const focused = document.activeElement!;
      const row = focused.getBoundingClientRect();
      const region = main.getBoundingClientRect();
      // The part of the row the region shows, and what is drawn at its centre.
      const seen = { top: Math.max(row.top, region.top), bottom: Math.min(row.bottom, region.bottom) };
      const hit = document.elementFromPoint(row.left + row.width / 2, (seen.top + seen.bottom) / 2);
      return {
        rootScroll: root.scrollTop,
        rootOverflow: root.scrollHeight - root.clientHeight,
        menuTop: box('.datum-menubar').top,
        statusBottom: box('.datum-statusbar').bottom,
        // The bars sit outside the region between them, over none of it.
        menuBottom: box('.datum-menubar').bottom,
        statusTop: box('.datum-statusbar').top,
        window: window.innerHeight,
        // DATUM's short stacked rule took effect: the dock is not a scroller of its own
        // but takes its content's height, and the region between the bars scrolls.
        dockOverflow: getComputedStyle(dock).overflowY,
        mainOverflow: main.scrollHeight - main.clientHeight,
        mainSideways: main.scrollWidth - main.clientWidth,
        main: { top: box('main.af-workspace').top, bottom: box('main.af-workspace').bottom },
        row: { top: row.top, bottom: row.bottom, height: row.height },
        seen: seen.bottom - seen.top,
        // What is drawn at the centre of the row's part shown is the row, not the status bar over it.
        hit: hit !== null && focused.contains(hit),
      };
    });
    expect(layout.rootScroll).toBe(0);
    expect(layout.rootOverflow).toBe(0);
    expect(layout.menuTop).toBe(0);
    expect(layout.statusBottom).toBe(layout.window);
    expect(layout.dockOverflow).toBe('visible');
    expect(layout.mainOverflow).toBeGreaterThan(0);
    expect(layout.mainSideways).toBe(0);
    expect(layout.menuBottom).toBeLessThanOrEqual(layout.main.top + 0.5);
    expect(layout.statusTop).toBeGreaterThanOrEqual(layout.main.bottom - 0.5);
    // The row is inside the region between the bars: wholly, or in Firefox
    // at least the line its focus scroll leaves shown, at either edge.
    if (browserName === 'firefox') expect(layout.seen).toBeGreaterThanOrEqual(Math.min(12, layout.row.height));
    else {
      expect(layout.row.top).toBeGreaterThanOrEqual(layout.main.top - 0.5);
      expect(layout.row.bottom).toBeLessThanOrEqual(layout.main.bottom + 0.5);
    }
    expect(layout.hit).toBe(true);
  }
});

test('Checked counts what a review can check: not an away goal, which is reviewed where it belongs (#1490)', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Explore an example' }).click();
  // 55 nodes, two of them away goals, and an ACP's description.
  await expect(page.getByText('55 nodes, 52 edges')).toBeVisible();
  await page.getByRole('button', { name: 'Review', exact: true }).click();
  await expect(panel(page).getByRole('radio', { name: 'Checked 0/54', exact: true })).toBeVisible();
});
