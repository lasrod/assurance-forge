// Export Findings… (CR9 of the challenge round): what the Review tab's list
// shows, with its filter, written as Markdown (a table, then each finding in
// full) and as CSV, downloaded in the browser as other exports are; an
// agent's text a spreadsheet would run written as text, and a withdrawn
// finding only while the list shows it. The agent is the scripted one of
// `?agents=fake`, whose calls go to the core.

import { expect, test, type Page } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { rowMarks } from './reviewRow';

const SAMPLE = 'prechecks.sacm.xmi';
// Screenshots for the pull request, not compared: under test-results, which is not committed.
const SHOTS = 'test-results/cr-g4';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const panel = (page: Page) => page.getByTestId('review-panel');

interface Reply {
  answer: Record<string, unknown> | null;
  code: string | null;
  arguments: string[];
}

const call = (page: Page, tool: string, args: Record<string, unknown> = {}) =>
  page.evaluate(([tool, args]) => window.__assuranceForgeAgents!.call('Claude Code', 's1', tool, args) as Promise<Reply>, [tool, args] as const);

async function opened(page: Page, language: 'en' | 'ja' = 'en') {
  await page.addInitScript(() => {
    localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] }));
    // An agent may challenge at any time: no request is needed for the test.
    localStorage.setItem('assurance-forge.agent-challenges.v1', 'whileBuilding');
    localStorage.setItem('assurance-forge.workspace.v3', JSON.stringify({ open: { start: true, end: true, bottom: true }, size: { bottom: 34 } }));
  });
  await page.setViewportSize({ width: 1280, height: 1000 });
  await page.goto(`/?sample=${SAMPLE}&lang=${language}&agents=fake`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(() => page.evaluate(() => window.__assuranceForgeAgents!.setting().on)).toBe(true);
}

/** A finding on `node` by the scripted agent, a challenge with `doubt`: its id. */
async function filed(page: Page, node: string, problem: string, doubt?: string): Promise<string> {
  const read = await call(page, 'review_packet', { node });
  expect(read.code).toBeNull();
  const packet = read.answer as { packet_ref: string; packet: { passes: Array<{ id: string; guideline_ids: string[] }> } };
  const pass = doubt ? packet.packet.passes.find((each) => each.guideline_ids.includes('SU.1'))! : packet.packet.passes[0];
  const guideline = doubt ? 'SU.1' : pass.guideline_ids[0];
  const reply = await call(page, 'file_finding', { packet: packet.packet_ref, pass: pass.id, guidelines: [guideline], problem, repair: 'Cite the test.', ...(doubt ? { doubt } : {}) });
  expect(reply.code).toBeNull();
  return (reply.answer as { finding: string }).finding;
}

async function reviewTab(page: Page) {
  const name = /^(Review|レビュー)( ?[(（]\d+[)）])?$/;
  await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
  await expect(panel(page)).toBeVisible();
}

/** Exports what the list shows as `item` says, and reads the file downloaded. */
async function exported(page: Page, item: RegExp): Promise<{ name: string; text: string }> {
  await page.getByTestId('review-export').click();
  const download = page.waitForEvent('download');
  await page.getByRole('menu').getByRole('menuitem', { name: item }).click();
  const file = await download;
  return { name: file.suggestedFilename(), text: readFileSync((await file.path())!, 'utf8') };
}

test('Export Findings… writes what the list shows, as Markdown and as CSV', async ({ page }) => {
  await opened(page);
  const rain = await filed(page, 'G3', 'The claim may not hold in rain.', 'rebutting');
  const formula = await filed(page, 'Sn1', '=HYPERLINK("http://example.invalid","open")', 'undermining');
  const plain = await filed(page, 'G2', 'Two claims in one.');
  const gone = await filed(page, 'G2', 'Filed by mistake.');
  expect((await call(page, 'withdraw_finding', { finding: gone })).code).toBeNull();
  await reviewTab(page);
  await panel(page).getByRole('radio', { name: /^Challenges 2$/ }).click();
  // In the list's order: by element, in the argument's order.
  const options = panel(page).getByRole('listbox', { name: 'Review' }).getByRole('option');
  await expect(options).toHaveCount(2);
  const listed = (await rowMarks(options)).map((text) => text.split(' · ')[0]);
  expect([...listed].sort()).toEqual([rain, formula].sort());

  // Markdown: what is shown, the table, then each in full; the challenges alone.
  const md = await exported(page, /^Export Findings as Markdown/);
  expect(md.name).toBe('prechecks.findings.md');
  const lines = md.text.split('\n');
  expect(lines[0]).toBe('# Findings: prechecks.sacm.xmi');
  expect(lines[2]).toBe('Listed: Challenges 2 · By element');
  expect(lines[4]).toBe('| ID | Element | Statement | Kind of doubt | Guidelines | Summary | What would settle it | Outcome | Note | Filed by | Filed |');
  const rows = lines.filter((line) => /^\| F\d+ /.test(line));
  expect(rows.map((line) => line.split(' | ')[0].slice(2))).toEqual(listed);
  expect(md.text).toContain(`## ${rain} · G3`);
  // Each by its summary, as the list words it (#1031).
  expect(rows.find((line) => line.startsWith(`| ${rain} `))).toContain('| The claim may not hold in rain. |');
  expect(md.text).not.toContain(plain);
  await expect(page.getByTestId('status')).toHaveText('Downloaded prechecks.findings.md.');

  // CSV: the same rows; an agent's text a spreadsheet would run, written as text.
  const csv = await exported(page, /^Export Findings as CSV/);
  expect(csv.name).toBe('prechecks.findings.csv');
  expect(csv.text.charCodeAt(0)).toBe(0xfeff);
  const records = csv.text.slice(1).split('\r\n');
  expect(records[0]).toBe('ID,Element,Statement,Kind of doubt,Guidelines,Summary,Problem,What would settle it,Outcome,Note,Filed by,Filed');
  expect(records.filter((line) => /^F\d+,/.test(line)).map((line) => line.split(',')[0])).toEqual(listed);
  expect(records.find((line) => line.startsWith(`${formula},`))).toContain(`"'=HYPERLINK(""http://example.invalid"",""open"")"`);
  // The element's identifier and its statement.
  expect(records.find((line) => line.startsWith(`${rain},`))).toContain(',G3,Unintended braking is mitigated.,rebutting,SU.1,');

  // All, with what is done: the withdrawn finding is listed, and so written.
  await panel(page).getByRole('radio', { name: /^All / }).click();
  const before = await exported(page, /^Export Findings as CSV/);
  expect(before.text).not.toContain(`${gone},`);
  await page.getByTestId('review-view').click();
  await page.getByRole('menu').getByRole('menuitemcheckbox', { name: /^Show done/ }).click();
  if (await page.getByRole('menu').isVisible()) await page.keyboard.press('Escape');
  const all = await exported(page, /^Export Findings as CSV/);
  const ids = all.text.slice(1).split('\r\n').filter((line) => /^F\d+,/.test(line));
  expect(ids.map((line) => line.split(',')[0]).sort()).toEqual([rain, formula, plain, gone].sort());
  expect(ids.find((line) => line.startsWith(`${gone},`))).toContain(',withdrawn,');

  // A list of checked elements has no finding to write: unavailable, saying why.
  await panel(page).getByRole('radio', { name: /^Checked / }).click();
  await page.getByTestId('review-export').click();
  await expect(page.getByRole('menu').getByRole('menuitem', { name: /^Export Findings as Markdown/ })).toHaveAttribute('aria-disabled', 'true');
});

for (const language of ['en', 'ja'] as const) {
  test(`screenshot for the pull request (${language})`, async ({ page }) => {
    await opened(page, language);
    await filed(page, 'G3', 'The claim may not hold in rain.', 'rebutting');
    await filed(page, 'Sn1', 'The test ran on a dry track.', 'undermining');
    await reviewTab(page);
    await panel(page).getByRole('radiogroup').first().getByRole('radio').nth(3).click();
    await page.getByTestId('review-export').click();
    await expect(page.getByRole('menu')).toBeVisible();
    await page.screenshot({ path: `${SHOTS}/export-menu-${language}.png` });
  });
}
