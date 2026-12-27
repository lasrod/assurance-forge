// Review reports (milestone 4, step 4, G3): File ▸ Save Review downloads the
// review as `<case>.review.json` in the browser (RR7), File ▸ Open Review…
// brings one back in place of the review, asking first when the review has
// changes not saved (RR6), the closing question offers Save Review (RR8),
// Export Review as Markdown… downloads a readable report (RR10), and File ▸
// Save downloads the report after the case (SG5 of the agent save plan).

import { expect, test, type Download, type Page } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { toggletipSaid } from './patterns';
import { copies, copiesVersion, reports } from './recovery-copies';
import { listenToStatus, statusHeard } from './status-said';
import { testTime, wait } from './waits';

const SAMPLE = 'prechecks.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const status = (page: Page) => page.getByTestId('status');
const unsavedReview = (page: Page) => page.getByTestId('review-modified');

async function opened(page: Page, query = '&lang=en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

async function select(page: Page, name: RegExp, id: string) {
  await page.getByRole('tree', { name: /Argument Navigator|論証ナビゲーター/ }).getByRole('treeitem', { name }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
}

async function file(page: Page, guideline: string, problem: string) {
  await page.getByTestId('element-review').getByTestId('element-review-file').click();
  await page.getByRole('dialog').getByRole('radio', { name: new RegExp(`^${guideline.replace('.', '\\.')} `) }).check({ force: true });
  await page.getByTestId('finding-problem').fill(problem);
  await page.getByTestId('finding-file').click();
  await expect(page.getByRole('dialog')).toHaveCount(0);
}

async function fileMenu(page: Page, item: string) {
  // The review's own files are in Review (#1453, MB3).
  const menu = ['Open Review…', 'Save Review', 'Save Review As…', 'Export Review as Markdown…', 'レビューを開く…', 'レビューを保存', 'レビューを Markdown で書き出す…'].includes(item) ? 'Review' : 'File';
  await page.getByRole('menuitem', { name: menu, exact: true }).click();
  await page.getByRole('menu', { name: menu }).getByRole('menuitem', { name: item, exact: true }).click();
}

/** Chooses `item` in the File menu and gives what the browser downloaded. */
async function downloaded(page: Page, item: string) {
  const download = page.waitForEvent('download');
  await fileMenu(page, item);
  const done = await download;
  const path = await done.path();
  return { name: done.suggestedFilename(), text: readFileSync(path, 'utf-8') };
}

async function openReport(page: Page, text: string) {
  await page.getByTestId('open-review-file').setInputFiles({ name: 'prechecks.review.json', mimeType: 'application/json', buffer: Buffer.from(text) });
}

/** How many findings the Review tab counts. */
async function findingCount(page: Page) {
  const name = /^Review( \(\d+\))?$/;
  const tab = page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).first();
  const text = (await tab.textContent()) ?? '';
  return Number(/\((\d+)\)/.exec(text)?.[1] ?? 0);
}

const closed = (page: Page) => expect(page.locator('canvas.af-canvas')).toHaveCount(0);

test('Save Review downloads the report beside the case, and the review is saved until it changes', async ({ page }) => {
  await opened(page);
  await expect(unsavedReview(page)).toHaveCount(0);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  await expect(unsavedReview(page)).toHaveText('Review not saved');
  // The case itself has no changes.
  await expect(page.getByTestId('modified')).toHaveCount(0);

  const report = await downloaded(page, 'Save Review');
  expect(report.name).toBe('prechecks.review.json');
  const json = JSON.parse(report.text);
  expect(json.format).toBe('assurance-forge-review');
  expect(json.findings.map((finding: { id: string }) => finding.id)).toEqual(['F1']);
  await expect(status(page)).toHaveText('Downloaded prechecks.review.json.');
  await expect(unsavedReview(page)).toHaveCount(0);

  await file(page, 'CL.2', 'Two claims.');
  await expect(unsavedReview(page)).toHaveText('Review not saved');
});

test('a review emptied since it was saved is still not saved, and closing asks', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  await downloaded(page, 'Save Review');
  await expect(unsavedReview(page)).toHaveCount(0);
  // The finding removed: the report on disk still holds it.
  const name = /^Review( \(\d+\))?$/;
  await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
  await page.getByTestId('review-panel').getByRole('option').first().click();
  await page.getByTestId('review-more').click();
  await page.getByRole('menuitem', { name: 'Remove…' }).click();
  await page.getByTestId('review-remove-confirm').click();
  await expect.poll(() => findingCount(page)).toBe(0);
  await expect(unsavedReview(page)).toHaveText('Review not saved');
  await fileMenu(page, 'Close');
  await expect(page.getByRole('alertdialog')).toContainText('Save the review first?');
});

test('Open Review… replaces the review, asking first when it has changes not saved', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  const report = await downloaded(page, 'Save Review');
  await file(page, 'CL.2', 'Two claims.');
  await expect.poll(() => findingCount(page)).toBe(2);

  await fileMenu(page, 'Open Review…');
  const asking = page.getByRole('alertdialog');
  await expect(asking).toHaveAccessibleName('Replace the unsaved review?');
  // A destructive confirmation starts on the choice that loses nothing (DATUM 0.4.0-rc.11, #1174).
  await expect(asking.getByRole('button', { name: 'Cancel' })).toBeFocused();
  // Cancel keeps the review as it is.
  await asking.getByRole('button', { name: 'Cancel' }).click();
  await expect.poll(() => findingCount(page)).toBe(2);

  await fileMenu(page, 'Open Review…');
  const chooser = page.waitForEvent('filechooser');
  await page.getByRole('alertdialog').getByTestId('replace-review').click();
  await (await chooser).setFiles({ name: 'prechecks.review.json', mimeType: 'application/json', buffer: Buffer.from(report.text) });
  await expect.poll(() => findingCount(page)).toBe(1);
  await expect(status(page)).toHaveText('Review opened: 1 finding, 0 checks with no finding and 0 proposals.');
  await expect(unsavedReview(page)).toHaveCount(0);
});

test('a file that is not a review report is refused, in words, and the review stays', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  await openReport(page, '{"format": "something-else", "version": 1}');
  await expect(status(page)).toHaveText('The review report was not opened. The file is not a review report.');
  await openReport(page, '{ not json');
  await expect(status(page)).toHaveText('The review report was not opened. The report is not well formed, at 1:3.');
  await expect.poll(() => findingCount(page)).toBe(1);
});

test('closing with a review not saved asks, and Save Review saves it before closing', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  await fileMenu(page, 'Close');
  const asking = page.getByRole('alertdialog');
  await expect(asking).toContainText('Save the review first?');
  // A destructive confirmation starts on the choice that loses nothing (DATUM 0.4.0-rc.11, #1174).
  await expect(asking.getByRole('button', { name: 'Cancel' })).toBeFocused();
  const download = page.waitForEvent('download');
  await asking.getByTestId('losing-save').click();
  expect((await download).suggestedFilename()).toBe('prechecks.review.json');
  await closed(page);

  // A review saved to a report is not asked about.
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  await downloaded(page, 'Save Review');
  await fileMenu(page, 'Close');
  await expect(page.getByRole('alertdialog')).toHaveCount(0);
  await closed(page);
});

/**
 * The downloads `act` starts, by name, with their text, sorted by name,
 * once `done` says the save is over: the page hands over both before it
 * says so.
 */
async function downloads(page: Page, act: () => Promise<void>, expected: number, done: () => Promise<void>) {
  const got: { name: string; text: string }[] = [];
  const taking: Promise<void>[] = [];
  const take = (download: Download) =>
    void taking.push(download.path().then((path) => void got.push({ name: download.suggestedFilename(), text: readFileSync(path, 'utf-8') })));
  page.on('download', take);
  await act();
  await done();
  await expect.poll(() => taking.length).toBe(expected);
  await Promise.all(taking);
  page.off('download', take);
  return got.sort((a, b) => a.name.localeCompare(b.name));
}

/** Changes G3's statement in Element Properties: a change to the case. */
async function changeCase(page: Page) {
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await page.getByTestId('element-statement').fill('Unintended braking is detected within 50 ms.');
  await page.locator('.af-canvas-host').focus();
  await expect(page.getByTestId('modified')).toHaveText('Case not saved');
}

test('File ▸ Save downloads the case and then the review’s report, and the status bar names each that is not saved (SG5)', async ({ page }) => {
  await opened(page);
  const unsavedCase = page.getByTestId('modified');
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  // The review alone is not saved: only it is named.
  await expect(unsavedReview(page)).toHaveText('Review not saved');
  await expect(unsavedCase).toHaveCount(0);
  await changeCase(page);
  // Both, each its own item.
  await expect(unsavedReview(page)).toHaveText('Review not saved');

  const said = () => expect(status(page)).toHaveText('Downloaded prechecks.sacm.xmi. Downloaded prechecks.review.json.');
  const got = await downloads(page, () => fileMenu(page, 'Save'), 2, said);
  expect(got.map((each) => each.name)).toEqual(['prechecks.review.json', 'prechecks.sacm.xmi']);
  const json = JSON.parse(got[0].text);
  expect(json.format).toBe('assurance-forge-review');
  expect(json.findings.map((finding: { id: string }) => finding.id)).toEqual(['F1']);
  expect(got[1].text).toContain('Unintended braking is detected within 50 ms.');
  await expect(unsavedCase).toHaveCount(0);
  await expect(unsavedReview(page)).toHaveCount(0);

  // The case alone changed: Save hands over the case alone.
  await page.getByTestId('element-statement').fill('Unintended braking is detected within 40 ms.');
  await page.locator('.af-canvas-host').focus();
  await expect(unsavedCase).toHaveText('Case not saved');
  const alone = await downloads(page, () => page.keyboard.press('Control+s'), 1, () => expect(status(page)).toHaveText('Downloaded prechecks.sacm.xmi.'));
  expect(alone.map((each) => each.name)).toEqual(['prechecks.sacm.xmi']);
});

// A Save asked before the page has the review's newest revision (the
// problem list brings it): an agent's finding, then Ctrl+S at once. The
// review saved is the core's as it is when Save is asked; nothing changed
// during the save, so it is not refused as changed meanwhile.
test('File ▸ Save asked at once after an agent’s finding saves the review with it', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await opened(page, '&lang=en&agents=fake');
  const said = () => expect(status(page)).toHaveText('Downloaded prechecks.sacm.xmi. Downloaded prechecks.review.json.');
  const got = await downloads(
    page,
    () =>
      page.evaluate(async () => {
        const call = (tool: string, args: Record<string, unknown>) =>
          window.__assuranceForgeAgents!.call('Claude Code', 's1', tool, args) as Promise<{ answer: Record<string, unknown> | null; code: string | null }>;
        const read = await call('review_packet', { node: 'G3' });
        const packet = read.answer as { packet_ref: string; packet: { passes: Array<{ id: string; guideline_ids: string[] }> } };
        const pass = packet.packet.passes[0];
        const filed = await call('file_finding', { packet: packet.packet_ref, pass: pass.id, guideline: pass.guideline_ids[0], problem: 'Vague.', repair: 'Say how.' });
        if (filed.code !== null) throw new Error(filed.code);
        // In the same task: the page has not read the review again yet.
        window.dispatchEvent(new KeyboardEvent('keydown', { key: 's', code: 'KeyS', ctrlKey: true, bubbles: true }));
      }),
    2,
    said,
  );
  expect(got.map((each) => each.name)).toEqual(['prechecks.review.json', 'prechecks.sacm.xmi']);
  expect(JSON.parse(got[0].text).findings.map((finding: { problem: string }) => finding.problem)).toEqual(['Vague.']);
  await expect(unsavedReview(page)).toHaveCount(0);
});

// Decided by the user on 11 December 2026 (SG5): Chromium may block the
// second download unseen, so the browser keeps the report itself, the
// review alone, after Save, until the review is saved beyond doubt, and
// offers it in a question of its own when the case opens again.
test('after File ▸ Save the review’s report is kept, until Save Review or Open Review of that report', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  await changeCase(page);
  const both = 'Downloaded prechecks.sacm.xmi. Downloaded prechecks.review.json.';
  await downloads(page, () => fileMenu(page, 'Save'), 2, () => expect(status(page)).toHaveText(both));
  await expect.poll(() => reports(page)).toEqual([SAMPLE]);
  // Past the page's next keep: the recovery copy is as R3 has it, gone with nothing unsaved.
  await page.waitForTimeout(1500);
  expect(await copies(page)).toEqual([]);
  await expect(unsavedReview(page)).toHaveCount(0);

  // Saved by Save Review, beyond doubt: the report kept goes.
  await downloaded(page, 'Save Review');
  await expect.poll(() => reports(page)).toEqual([]);

  // Saved again by File ▸ Save, then that report opened: it goes.
  await file(page, 'CL.2', 'Two claims.');
  const got = await downloads(page, () => fileMenu(page, 'Save'), 2, () => expect(status(page)).toHaveText(both));
  const report = got.find((each) => each.name === 'prechecks.review.json');
  expect(report).toBeDefined();
  await expect.poll(() => reports(page)).toEqual([SAMPLE]);
  await openReport(page, report!.text);
  await expect(status(page)).toHaveText(/^Review opened: 2 findings/);
  await expect.poll(() => reports(page)).toEqual([]);
  // The copies' database stays at version 1, which a tab on an earlier build opens.
  expect(await copiesVersion(page)).toBe(1);
});

/** A page as a crash leaves it: closed without asking, and a new one in its place. */
async function crashed(page: Page) {
  const context = page.context();
  await page.close({ runBeforeUnload: false });
  const again = await context.newPage();
  await again.setViewportSize({ width: 1280, height: 900 });
  await again.goto('/?lang=en');
  return again;
}

/** Opens `text` as the file `name`, as the user picks one, and waits until it is open. */
async function openCase(page: Page, text: string, name = SAMPLE) {
  const before = (await hook(page))?.revision ?? 0;
  await page.getByTestId('open-file').setInputFiles({ name, mimeType: 'application/xml', buffer: Buffer.from(text) });
  await expect.poll(async () => (await hook(page))?.revision ?? 0).toBeGreaterThan(before);
}

/** When the report among `files` says it was saved, as the page words it in English. */
function savedTime(page: Page, files: { name: string; text: string }[]) {
  const { savedAt } = JSON.parse(files.find((each) => each.name.endsWith('.review.json'))!.text) as { savedAt: number };
  return page.evaluate((at) => new Date(at).toLocaleString('en'), savedAt);
}

test('a report kept from File ▸ Save is offered for its case alone, and Open it brings the review back unsaved', async ({ page }) => {
  // Two saves, a crash and a reopened page: about 31 s in WebKit on CI's runners (14 December 2026).
  test.setTimeout(testTime(60_000));
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  await changeCase(page);
  const first = await downloads(page, () => fileMenu(page, 'Save'), 2, () => expect(status(page)).toHaveText(/Downloaded prechecks\.review\.json\.$/));
  // The case alone changed and saved after: the report follows it to that file.
  await page.getByTestId('element-statement').fill('Unintended braking is detected within 40 ms.');
  await page.locator('.af-canvas-host').focus();
  await expect(page.getByTestId('modified')).toHaveText('Case not saved');
  const [later] = await downloads(page, () => page.keyboard.press('Control+s'), 1, () => expect(status(page)).toHaveText('Downloaded prechecks.sacm.xmi.'));
  await page.waitForTimeout(1500);
  expect(await copies(page)).toEqual([]);
  expect(await reports(page)).toEqual([SAMPLE]);

  // The page ends as a crash ends it. Another file of this name, the case
  // as the first Save downloaded it: nothing asked, and the report stays.
  let again = await crashed(page);
  const asked = () => again.getByRole('alertdialog');
  await openCase(again, first[1].text);
  await again.waitForTimeout(500);
  await expect(asked()).toHaveCount(0);
  expect(await reports(again)).toEqual([SAMPLE]);

  // The case saved last: the report's question, not the recovery copy's.
  await openCase(again, later.text);
  await expect(asked()).toHaveAccessibleName('Open the review of prechecks.sacm.xmi?');
  await expect(asked().getByTestId('report-waiting')).toHaveText(`The review saved ${await savedTime(again, first)} may not have been downloaded.`);
  await expect(again.getByTestId('recovery-restore')).toHaveCount(0);
  // It starts on the answer that loses nothing.
  await expect(asked().getByTestId('report-waiting-open')).toBeFocused();
  await asked().getByTestId('report-waiting-open').click();
  await expect(asked()).toHaveCount(0);
  await expect(again.getByTestId('status')).toHaveText(/^Review opened: 1 finding/);
  // Back with changes not saved, the case as it opened; the report kept is in it now.
  await expect(unsavedReview(again)).toHaveText('Review not saved');
  await expect(again.getByTestId('modified')).toHaveCount(0);
  await select(again, /\bG3( ?[,、]|$)/, 'G3');
  await expect(again.getByTestId('element-statement')).toHaveValue('Unintended braking is detected within 40 ms.');
  await expect.poll(() => reports(again)).toEqual([]);
  await again.waitForTimeout(1500);
  expect(await copies(again)).toEqual([SAMPLE]);

  // Opened again with no Save between: not asked again; the recovery copy has the review.
  again = await crashed(again);
  await openCase(again, later.text);
  await expect(asked()).toHaveAccessibleName('Restore the changes to prechecks.sacm.xmi?');
  await expect(again.getByTestId('report-waiting')).toHaveCount(0);
  await asked().getByTestId('recovery-restore').click();
  await expect(unsavedReview(again)).toHaveText('Review not saved');
  // The next Save hands it over again, and keeps a new report.
  const [, newer] = await downloads(again, () => fileMenu(again, 'Save'), 2, () => expect(status(again)).toHaveText(/Downloaded prechecks\.review\.json\.$/));
  await expect.poll(() => reports(again)).toEqual([SAMPLE]);

  // Not now, and Escape, leave it kept, asked about at the next opening.
  again = await crashed(again);
  for (const answer of ['Not now', 'Escape']) {
    await openCase(again, newer.text);
    await expect(asked()).toHaveAccessibleName('Open the review of prechecks.sacm.xmi?');
    await expect(asked().getByTestId('report-waiting-open')).toBeFocused();
    if (answer === 'Escape') await again.keyboard.press('Escape');
    else await asked().getByRole('button', { name: answer }).click();
    await expect(asked()).toHaveCount(0);
    await expect(unsavedReview(again)).toHaveCount(0);
    expect(await reports(again)).toEqual([SAMPLE]);
  }
  await openCase(again, newer.text);
  await asked().getByTestId('report-waiting-open').click();
  await expect(asked()).toHaveCount(0);
  await expect(unsavedReview(again)).toHaveText('Review not saved');
  await expect.poll(() => reports(again)).toEqual([]);

  // Saved, and opened again from that download: Discard drops it, and says so.
  const [, newest] = await downloads(again, () => fileMenu(again, 'Save'), 2, () => expect(status(again)).toHaveText(/Downloaded prechecks\.review\.json\.$/));
  await expect.poll(() => reports(again)).toEqual([SAMPLE]);
  await openCase(again, newest.text);
  await asked().getByTestId('report-waiting-discard').click();
  await expect(again.getByTestId('status')).toHaveText('The copy of the review was discarded.');
  await expect.poll(() => reports(again)).toEqual([]);
  await openCase(again, newest.text);
  await again.waitForTimeout(500);
  await expect(asked()).toHaveCount(0);
});

test('the "Review not saved" item names File ▸ Save where it keeps the review, and Save Review for a new case', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  await expect(unsavedReview(page)).toHaveAttribute('title', 'File ▸ Save keeps it.');

  // A new case keeps nothing in the browser (NC3): its Save only downloads the report.
  await fileMenu(page, 'New Case');
  await page.getByRole('alertdialog').getByRole('button', { name: 'Close without saving the review' }).click();
  await expect.poll(async () => (await hook(page))?.diagram?.diagram.nodes.length, { timeout: wait(15_000) }).toBe(1);
  await select(page, /\bG1( ?[,、]|$)/, 'claim_1');
  await file(page, 'CL.1', 'Vague.');
  await expect(unsavedReview(page)).toHaveAttribute('title', 'Review ▸ Save Review keeps it.');
});

test('a new case’s File ▸ Save downloads its report and says the review is still not saved, which closing asks about', async ({ page }) => {
  await opened(page);
  // A new case keeps nothing in the browser (NC3): its report is downloaded and not kept.
  await fileMenu(page, 'New Case');
  await expect.poll(async () => (await hook(page))?.diagram?.diagram.nodes.length, { timeout: wait(15_000) }).toBe(1);
  await select(page, /\bG1( ?[,、]|$)/, 'claim_1');
  await file(page, 'CL.1', 'Vague.');
  const said = () =>
    expect(status(page)).toHaveText(
      /^Downloaded New case\.sacm\. The review was not saved\. Its report was downloaded, but this browser does not keep it\. Review ▸ Save Review keeps it\.$/,
    );
  const got = await downloads(page, () => fileMenu(page, 'Save'), 2, said);
  expect(got.map((each) => each.name).filter((name) => name.endsWith('.review.json'))).toHaveLength(1);
  await expect(status(page)).toHaveAttribute('data-tone', 'error');
  await expect(unsavedReview(page)).toHaveText('Review not saved');
  await fileMenu(page, 'Close');
  await expect(page.getByRole('alertdialog')).toContainText('Save the review first?');
});

test('a report kept from File ▸ Save is offered for its case downloaded again under another name', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  await changeCase(page);
  const [, saved] = await downloads(page, () => fileMenu(page, 'Save'), 2, () => expect(status(page)).toHaveText(/Downloaded prechecks\.review\.json\.$/));
  await expect.poll(() => reports(page)).toEqual([SAMPLE]);
  // The browser renamed the download, as it does a repeated one: the same bytes are the same case.
  const again = await crashed(page);
  await openCase(again, saved.text, 'prechecks (1).sacm.xmi');
  const asked = again.getByRole('alertdialog');
  await expect(asked).toHaveAccessibleName('Open the review of prechecks (1).sacm.xmi?');
  await asked.getByTestId('report-waiting-open').click();
  await expect(again.getByTestId('status')).toHaveText(/^Review opened: 1 finding/);
  await expect.poll(() => reports(again)).toEqual([]);
});

test('the reports several tabs keep for one case are listed in one question, to open one or discard any (#1821)', async ({ page }) => {
  test.setTimeout(testTime(90_000));
  await opened(page);
  await changeCase(page);
  const [saved] = await downloads(page, () => page.keyboard.press('Control+s'), 1, () => expect(status(page)).toHaveText('Downloaded prechecks.sacm.xmi.'));
  const tabs = [page];
  for (let more = 0; more < 2; more += 1) {
    const other = await page.context().newPage();
    await other.setViewportSize({ width: 1280, height: 900 });
    await other.goto('/?lang=en');
    tabs.push(other);
  }
  let text = '';
  // Each opens it before any saves.
  for (const tab of tabs) await openCase(tab, saved!.text);
  for (const [n, what] of ['First.', 'Second.', 'Third.'].entries()) {
    const tab = tabs[n]!;
    await select(tab, /\bG3( ?[,、]|$)/, 'G3');
    await file(tab, 'CL.1', what);
    // Their times are told apart by the second.
    if (n > 0) await tab.waitForTimeout(1100);
    const files = await downloads(tab, () => fileMenu(tab, 'Save'), 2, () => expect(status(tab)).toHaveText(/Downloaded prechecks\.review\.json\.$/));
    text = files.find((each) => each.name === SAMPLE)!.text;
    // The same file of the case from each.
    expect(text).toBe(saved!.text);
  }
  await expect.poll(() => reports(page)).toEqual([SAMPLE, SAMPLE, SAMPLE]);
  for (const other of tabs.slice(1)) await other.close({ runBeforeUnload: false });
  let again = await crashed(page);
  const asked = () => again.getByRole('alertdialog');
  await openCase(again, text);
  await expect(asked()).toHaveAccessibleName('Open a review of prechecks.sacm.xmi?');
  const list = () => asked().getByRole('radio');
  await expect(list()).toHaveCount(3);
  const times = await asked().getByTestId('report-waiting-list').locator('label').allTextContents();
  expect(new Set(times).size).toBe(3);
  // The newest is chosen, and the answer that loses nothing has the focus.
  await expect(list().first()).toBeChecked();
  await expect(asked().getByTestId('report-waiting-open')).toBeFocused();
  // Not now, then Escape: all are kept, and listed as before at the next opening of the page or of the case.
  await asked().getByRole('button', { name: 'Not now' }).click();
  await expect(asked()).toHaveCount(0);
  expect(await reports(again)).toEqual([SAMPLE, SAMPLE, SAMPLE]);
  again = await crashed(again);
  await openCase(again, text);
  await expect(list()).toHaveCount(3);
  await again.keyboard.press('Escape');
  await expect(asked()).toHaveCount(0);
  expect(await reports(again)).toEqual([SAMPLE, SAMPLE, SAMPLE]);
  await openCase(again, text);
  await expect(list()).toHaveCount(3);
  expect(await asked().getByTestId('report-waiting-list').locator('label').allTextContents()).toEqual(times);
  await expect(list().first()).toBeChecked();
  // By the keyboard: to the list, down to the second, and Discard of it.
  await list().first().focus();
  await again.keyboard.press('ArrowDown');
  await expect(list().nth(1)).toBeChecked();
  await asked().getByTestId('report-waiting-discard').focus();
  await again.keyboard.press('Enter');
  await expect(list()).toHaveCount(2);
  await expect.poll(async () => (await reports(again)).length).toBe(2);
  // The next is chosen and has the focus, so a second Enter discards nothing.
  await expect(list().nth(1)).toBeFocused();
  await expect(list().nth(1)).toBeChecked();
  await again.keyboard.press('Enter');
  await expect(list()).toHaveCount(2);
  // The newest, the third tab's, then the first tab's: each opened, and seen to be that one.
  await again.keyboard.press('ArrowUp');
  for (const [what, left] of [['Third.', 1], ['First.', 0]] as const) {
    if (left === 0) {
      await openCase(again, text);
      // The review brought back before was not saved: given up in its question.
      await expect(asked()).toHaveAccessibleName('Restore the changes to prechecks.sacm.xmi?');
      await asked().getByTestId('recovery-discard').click();
      await expect(asked()).toHaveAccessibleName('Open the review of prechecks.sacm.xmi?');
      await expect(list()).toHaveCount(0);
    }
    await asked().getByTestId('report-waiting-open').click();
    await expect(status(again)).toHaveText(/^Review opened: 1 finding/);
    await expect(asked()).toHaveCount(0);
    await select(again, /\bG3( ?[,、]|$)/, 'G3');
    await expect(again.getByTestId('element-review')).toContainText(what);
    await expect.poll(async () => (await reports(again)).length).toBe(left);
    await expect.poll(() => copies(again)).toEqual([SAMPLE]);
    if (left > 0) again = await crashed(again);
  }
});

for (const answer of ['report-waiting-open', 'report-waiting-discard'] as const) {
  test(`a report kept from File ▸ Save, asked about after an open from the welcome page and answered by ${answer === 'report-waiting-open' ? 'Open it' : 'Discard'}, returns focus to the canvas (#1060)`, async ({ page }) => {
    await opened(page);
    await select(page, /\bG3( ?[,、]|$)/, 'G3');
    await file(page, 'CL.1', 'Vague.');
    await changeCase(page);
    const [, saved] = await downloads(page, () => fileMenu(page, 'Save'), 2, () => expect(status(page)).toHaveText(/Downloaded prechecks\.review\.json\.$/));
    await expect.poll(() => reports(page)).toEqual([SAMPLE]);
    // The page ends as a crash ends it; the next opens the case from the welcome page, by the keyboard.
    const again = await crashed(page);
    const open = again.getByRole('button', { name: 'Open a file…' });
    await expect(open).not.toHaveAttribute('aria-disabled', 'true');
    const chooser = again.waitForEvent('filechooser');
    await open.focus();
    await again.keyboard.press('Enter');
    await (await chooser).setFiles({ name: SAMPLE, mimeType: 'application/xml', buffer: Buffer.from(saved.text) });
    const asked = again.getByRole('alertdialog');
    await expect(asked).toHaveAccessibleName('Open the review of prechecks.sacm.xmi?');
    await asked.getByTestId(answer).press('Enter');
    await expect(asked).toBeHidden();
    await expect(again.locator('.af-canvas-host')).toBeFocused();
  });
}

// The recovery copy's Discard says so while the report's question that
// follows has the page hidden from assistive technology: said then, by a
// region the dialog leaves exposed, not lost when that question's answer
// writes its own message (#1061, WCAG 4.1.3).
for (const [answer, after] of [
  ['report-waiting-open', /^Review opened: 1 finding/],
  ['report-waiting-discard', /^The copy of the review was discarded\.$/],
] as const) {
  test(`the recovery copy’s Discard is heard while the report’s question after it is open, then its answer, ${answer === 'report-waiting-open' ? 'Open it' : 'Discard'} (#1061)`, async ({ page }) => {
    await opened(page);
    await select(page, /\bG3( ?[,、]|$)/, 'G3');
    await file(page, 'CL.1', 'Vague.');
    await changeCase(page);
    const [, saved] = await downloads(page, () => fileMenu(page, 'Save'), 2, () => expect(status(page)).toHaveText(/Downloaded prechecks\.review\.json\.$/));
    await expect.poll(() => reports(page)).toEqual([SAMPLE]);
    // A change after the Save: a recovery copy beside the report kept.
    await page.getByTestId('element-statement').fill('Unintended braking is detected within 60 ms.');
    await page.locator('.af-canvas-host').focus();
    await expect.poll(() => copies(page)).toEqual([SAMPLE]);

    const again = await crashed(page);
    await listenToStatus(again);
    await openCase(again, saved.text);
    const asked = again.getByRole('alertdialog');
    await expect(asked).toHaveAccessibleName('Restore the changes to prechecks.sacm.xmi?');
    await asked.getByTestId('recovery-discard').click();
    await expect(asked).toHaveAccessibleName('Open the review of prechecks.sacm.xmi?');
    // Written while the report's question hides the status line: shown there, and heard.
    await expect(status(again)).toHaveText('The copy of the changes was discarded.');
    await expect.poll(() => statusHeard(again)).toContain('The copy of the changes was discarded.');
    // A Discard right after another is taken for its second press.
    if (answer === 'report-waiting-discard') await again.waitForTimeout(700);
    await asked.getByTestId(answer).click();
    await expect(asked).toHaveCount(0);
    await expect(status(again)).toHaveText(after);
    await expect.poll(async () => (await statusHeard(again)).some((text) => after.test(text))).toBe(true);
  });
}

// Not now comes where the recovery question's Discard was: the second press
// of a double click there does not close the question before it is read.
test('a double click on the recovery copy’s Discard leaves the report’s question open (#1821)', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  await changeCase(page);
  const [, saved] = await downloads(page, () => fileMenu(page, 'Save'), 2, () => expect(status(page)).toHaveText(/Downloaded prechecks\.review\.json\.$/));
  await page.getByTestId('element-statement').fill('Unintended braking is detected within 60 ms.');
  await page.locator('.af-canvas-host').focus();
  await expect.poll(() => copies(page)).toEqual([SAMPLE]);
  const again = await crashed(page);
  await openCase(again, saved.text);
  const asked = again.getByRole('alertdialog');
  const discard = (await asked.getByTestId('recovery-discard').boundingBox())!;
  // Near its top edge: Not now, which comes a little higher, is there too.
  await again.mouse.move(discard.x + discard.width / 2, discard.y + 4);
  await again.mouse.down();
  await again.mouse.up();
  await again.waitForTimeout(250);
  const later = (await asked.getByTestId('report-waiting-later').boundingBox())!;
  expect(discard.y + 4).toBeGreaterThan(later.y);
  expect(discard.y + 4).toBeLessThan(later.y + later.height);
  await again.mouse.down();
  await again.mouse.up();
  await again.waitForTimeout(300);
  await expect(asked).toHaveAccessibleName('Open the review of prechecks.sacm.xmi?');
  await expect(asked.getByTestId('report-waiting-open')).toBeFocused();
  // Pressed once it has been seen, it does what it says.
  await again.waitForTimeout(700);
  await asked.getByTestId('report-waiting-later').click();
  await expect(asked).toHaveCount(0);
  await expect.poll(() => reports(again)).toEqual([SAMPLE]);
});

// The recovery copy's question and then the report's, answered one after
// the other from an open on the welcome page, by the keyboard: focus ends on
// the diagram, as after either question alone (#1071, #1060).
for (const answer of ['report-waiting-open', 'report-waiting-discard', 'Escape'] as const) {
  test(`the recovery copy’s Discard and then the report’s ${answer === 'report-waiting-open' ? 'Open it' : answer === 'Escape' ? 'Escape' : 'Discard'}, from the welcome page, return focus to the canvas (#1071)`, async ({ page }) => {
    await opened(page);
    await select(page, /\bG3( ?[,、]|$)/, 'G3');
    await file(page, 'CL.1', 'Vague.');
    await changeCase(page);
    const [, saved] = await downloads(page, () => fileMenu(page, 'Save'), 2, () => expect(status(page)).toHaveText(/Downloaded prechecks\.review\.json\.$/));
    await expect.poll(() => reports(page)).toEqual([SAMPLE]);
    // A change after the Save: a recovery copy beside the report kept.
    await page.getByTestId('element-statement').fill('Unintended braking is detected within 60 ms.');
    await page.locator('.af-canvas-host').focus();
    await expect.poll(() => copies(page)).toEqual([SAMPLE]);

    const again = await crashed(page);
    const open = again.getByRole('button', { name: 'Open a file…' });
    await expect(open).not.toHaveAttribute('aria-disabled', 'true');
    const chooser = again.waitForEvent('filechooser');
    await open.focus();
    await again.keyboard.press('Enter');
    await (await chooser).setFiles({ name: SAMPLE, mimeType: 'application/xml', buffer: Buffer.from(saved.text) });
    const asked = again.getByRole('alertdialog');
    await expect(asked).toHaveAccessibleName('Restore the changes to prechecks.sacm.xmi?');
    await asked.getByTestId('recovery-discard').press('Enter');
    await expect(asked).toHaveAccessibleName('Open the review of prechecks.sacm.xmi?');
    if (answer === 'Escape') await again.keyboard.press('Escape');
    else await asked.getByTestId(answer).press('Enter');
    await expect(asked).toHaveCount(0);
    await expect(again.locator('.af-canvas-host')).toBeFocused();
  });
}

test('two cases of one name each keep the report their File ▸ Save handed over', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  await changeCase(page);
  const [, first] = await downloads(page, () => fileMenu(page, 'Save'), 2, () => expect(status(page)).toHaveText(/Downloaded prechecks\.review\.json\.$/));
  await expect.poll(() => reports(page)).toEqual([SAMPLE]);

  // Another case of that name (another project's file): opened, changed
  // and saved with its review. The first case's report is not replaced.
  let again = await crashed(page);
  const other = first.text.replace('within 50 ms', 'within 70 ms');
  expect(other).not.toBe(first.text);
  await openCase(again, other);
  await again.waitForTimeout(500);
  await expect(again.getByRole('alertdialog')).toHaveCount(0);
  await select(again, /\bG3( ?[,、]|$)/, 'G3');
  await file(again, 'CL.2', 'Two claims.');
  await again.getByTestId('element-statement').fill('Unintended braking is detected within 60 ms.');
  await again.locator('.af-canvas-host').focus();
  await expect(again.getByTestId('modified')).toHaveText('Case not saved');
  await downloads(again, () => fileMenu(again, 'Save'), 2, () => expect(status(again)).toHaveText(/Downloaded prechecks\.review\.json\.$/));
  await expect.poll(() => reports(again)).toEqual([SAMPLE, SAMPLE]);

  // The first case opened again: its report is still offered.
  again = await crashed(again);
  await openCase(again, first.text);
  await expect(again.getByRole('alertdialog')).toHaveAccessibleName('Open the review of prechecks.sacm.xmi?');
});

test('File ▸ Save hands over a review emptied since it was saved, and it is saved', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  await changeCase(page);
  await downloads(page, () => fileMenu(page, 'Save'), 2, () => expect(status(page)).toHaveText(/Downloaded prechecks\.review\.json\.$/));
  // F1 removed: the review holds nothing, and its report on disk still holds F1.
  const name = /^Review( \(\d+\))?$/;
  await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
  await page.getByTestId('review-panel').getByRole('option').first().click();
  await page.getByTestId('review-more').click();
  await page.getByRole('menuitem', { name: 'Remove…' }).click();
  await page.getByTestId('review-remove-confirm').click();
  await expect.poll(() => findingCount(page)).toBe(0);
  await expect(unsavedReview(page)).toHaveText('Review not saved');
  const got = await downloads(page, () => fileMenu(page, 'Save'), 2, () => expect(status(page)).toHaveText(/Downloaded prechecks\.review\.json\.$/));
  expect(JSON.parse(got[0].text).findings).toEqual([]);
  await expect(unsavedReview(page)).toHaveCount(0);
});

test('closing, a review the user chose not to save is not downloaded by the case’s Save', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  await changeCase(page);
  await fileMenu(page, 'Close');
  // The review is asked about first: closed without saving it.
  await page.getByRole('alertdialog').getByTestId('losing-close').click();
  const got = await downloads(page, () => page.getByRole('alertdialog').getByTestId('unsaved-save').click(), 1, () => closed(page));
  expect(got.map((each) => each.name)).toEqual(['prechecks.sacm.xmi']);
});

test('Export Review as Markdown… downloads a readable report by node', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await file(page, 'CL.1', 'Vague *wording*.');
  const markdown = await downloaded(page, 'Export Review as Markdown…');
  expect(markdown.name).toBe('prechecks.review.md');
  expect(markdown.text).toContain('# Review of prechecks.sacm.xmi');
  expect(markdown.text).toMatch(/^## G3/m);
  expect(markdown.text).toContain('**F1** (open');
  expect(markdown.text).toContain('Problem: Vague \\*wording\\*.');
  await expect(status(page)).toHaveText('Downloaded prechecks.review.md.');
  // Exporting is not saving: the review still has changes not saved.
  await expect(unsavedReview(page)).toHaveText('Review not saved');
});

test('the review report is worded in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja');
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await file(page, 'CL.1', '曖昧。');
  await expect(unsavedReview(page)).toHaveText('レビュー未保存');
  const download = page.waitForEvent('download');
  await page.getByRole('menuitem', { name: 'レビュー', exact: true }).click();
  await page.getByRole('menuitem', { name: 'レビューを保存' }).click();
  expect((await download).suggestedFilename()).toBe('prechecks.review.json');
  await expect(unsavedReview(page)).toHaveCount(0);
});

// A later review's agent cites an open earlier finding instead of filing it
// again (MF18): the report keeps its word, and the Review tab says it.
for (const theme of ['light', 'dark']) {
  test(`a finding a later review said still applies says so, ${theme} (MF18)`, async ({ page }, info) => {
    await opened(page, `&lang=en&theme=${theme}`);
    await select(page, /\bG3( ?[,、]|$)/, 'G3');
    await file(page, 'CL.1', 'Vague.');
    const report = await downloaded(page, 'Save Review');
    const json = JSON.parse(report.text);
    json.findings[0].stillApplies = { at: Date.UTC(2026, 11, 7, 3, 0), by: null, client: 'claude-code' };
    await openReport(page, JSON.stringify(json));
    const name = /^Review( \(\d+\))?$/;
    await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
    const row = page.getByTestId('review-panel').getByRole('listbox', { name: 'Review' }).getByRole('option').first();
    await expect(row).toContainText('cited again');
    await row.click();
    await expect(page.getByTestId('review-finding-still-applies')).toContainText('Still applies, said by the agent claude-code, ');
    await page.getByTestId('review-panel').screenshot({ path: info.outputPath(`still-applies-${theme}.png`) });
    // Saved again, the report keeps it.
    const again = JSON.parse((await downloaded(page, 'Save Review')).text);
    expect(again.version).toBe(13);
    expect(again.findings[0].stillApplies).toEqual(json.findings[0].stillApplies);
    // The Markdown export says it as the detail does, the time with its zone,
    // and names the agent (RR10).
    const detail = ((await page.getByTestId('review-finding-still-applies').textContent()) ?? '').trim().replace(/\.$/, '');
    const markdown = (await downloaded(page, 'Export Review as Markdown…')).text;
    expect(markdown).toContain('Agents: claude-code\n');
    expect(markdown).toContain('**F1** (open, cited again, ');
    expect(detail).toContain('Still applies, said by the agent claude-code, ');
    const said = markdown.split('\n').find((line) => line.startsWith(`  - ${detail} `));
    expect(said, markdown).toBeDefined();
  });
}

test('a finding an agent filed says which agent filed it (MF8, RA3)', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  const report = await downloaded(page, 'Save Review');
  // As af-mcp saves it: the finding names the MCP client that filed it.
  const json = JSON.parse(report.text);
  json.findings[0].client = 'claude-code';
  // And a pass the agent marked as having found nothing.
  const filed = json.findings[0];
  json.marks = [{ node: filed.node, pass: 'structure', by: null, at: 1, sccgVersion: json.sccgVersion, filedAgainst: filed.filedAgainst, client: 'claude-code' }];
  await openReport(page, JSON.stringify(json));
  await expect(status(page)).toHaveText('Review opened: 1 finding, 1 check with no finding and 0 proposals.');
  // Element Properties: the pass says the agent (FI5); the finding, as the
  // Review tab's row, its summary and marks, not who filed it (#1098).
  await expect(page.getByTestId('element-finding-summary')).toHaveText('Vague.');
  await expect(page.getByTestId('element-review-findings')).not.toContainText('claude-code');
  await expect(page.locator('[data-testid=element-review-pass][data-pass=structure]')).toContainText('Nothing found · by the agent claude-code');
  // The Problems panel.
  const problems = /^Problems( \(\d+\))?$/;
  await page.getByRole('tab', { name: problems }).or(page.locator('.datum-rail').getByRole('button', { name: problems })).filter({ visible: true }).first().click();
  await expect(page.getByRole('listbox', { name: 'Problems' }).getByRole('option').filter({ hasText: 'Finding F1 on Goal G3' })).toContainText('Finding F1 on Goal G3, by the agent claude-code: Vague.');
  // The Review tab.
  const name = /^Review( \(\d+\))?$/;
  await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
  const row = page.getByTestId('review-panel').getByRole('listbox', { name: 'Review' }).getByRole('option').first();
  // Not in its row (#1031): in its detail.
  await expect(row).not.toContainText('claude-code');
  await row.click();
  await expect(page.getByTestId('review-finding-filed')).toContainText('Filed by the agent claude-code');
});

// D2 of the SCCG 0.12 plan: a review saved before SCCG 0.12 with a finding
// citing two guidelines opens as it is, tagged so; an edit says what it
// cites, chooses none, and is saved only once one is chosen (D1).
test('a finding saved citing two guidelines is kept, tagged, and edited to cite one', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3( ?[,、]|$)/, 'G3');
  await file(page, 'CL.1', 'Vague.');
  const report = await downloaded(page, 'Save Review');
  const json = JSON.parse(report.text);
  json.findings[0].guidelines = ['CL.1', 'CL.2'];
  json.findings[0].sccgVersion = '0.11.0';
  await openReport(page, JSON.stringify(json));
  const name = /^Review( \(\d+\))?$/;
  await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
  const row = page.getByTestId('review-panel').getByRole('option').first();
  await expect(row).toContainText('CL.1, CL.2 · before SCCG 0.12');
  // Element Properties tags it the same.
  await expect(page.getByTestId('element-review-findings')).toContainText('before SCCG 0.12');
  await row.click();
  await page.getByTestId('review-more').click();
  await page.getByRole('menuitem', { name: 'Edit…' }).click();
  const dialog = page.getByRole('dialog');
  await expect(dialog).toContainText('Edit F1 on Goal G3');
  await expect(page.getByTestId('finding-earlier')).toContainText('Cites CL.1, CL.2, from before SCCG 0.12.');
  await expect(dialog.getByRole('radio', { checked: true })).toHaveCount(0);
  const save = page.getByTestId('finding-file');
  await expect(save).toHaveAttribute('aria-disabled', 'true');
  await expect(save).toHaveAccessibleDescription('Choose a guideline.');
  const tip = page.getByTestId('finding-earlier-tip');
  await tip.getByRole('button', { name: 'Why one is chosen' }).click();
  await expect(await toggletipSaid(tip)).toContainText('Since SCCG 0.12 a finding cites one guideline.');
  await page.keyboard.press('Escape');
  await expect(dialog).toBeVisible();
  await dialog.getByRole('radio', { name: /^CL\.2 / }).check({ force: true });
  await expect(save).not.toHaveAttribute('aria-disabled', 'true');
  await save.click();
  await expect(dialog).toHaveCount(0);
  await expect(row).toContainText('CL.2');
  await expect(row).not.toContainText('before SCCG 0.12');
  await expect(row).not.toContainText('CL.1');
});
