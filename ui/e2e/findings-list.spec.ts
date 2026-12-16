// The Review tab's findings (#1031): each row two lines, the problem's first
// sentence and its marks, who filed it left to the detail; in the
// By-element order, the rows under their elements' headings in one list,
// and a row that moves to another heading keeping the focus (#1097);
// the detail in the decided order, with each guideline's short rule behind
// a (?), the case's own identifiers its text names as links, and its
// history collapsed; the Problems panel saying the same summary; and the
// Problem field's (?) saying what the list shows of it.

import { expect, test, type Page } from '@playwright/test';
import { toggletipSaid } from './patterns';
import { reviewRow } from './reviewRow';

const SAMPLE = 'prechecks.sacm.xmi';
const SHOTS = 'test-results/1031';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const panel = (page: Page) => page.getByTestId('review-panel');
const list = (page: Page) => panel(page).getByRole('listbox', { name: /^(Review|レビュー)$/ });

interface Reply {
  answer: Record<string, unknown> | null;
  code: string | null;
  arguments: string[];
}

/** A call of the scripted agent Claude Code, answered on the core. */
const call = (page: Page, tool: string, args: Record<string, unknown> = {}) =>
  page.evaluate(([tool, args]) => window.__assuranceForgeAgents!.call('Claude Code', 's1', tool, args) as Promise<Reply>, [tool, args] as const);

async function opened(page: Page, language: 'en' | 'ja' = 'en') {
  await page.addInitScript(() => {
    localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] }));
    localStorage.setItem('assurance-forge.workspace.v3', JSON.stringify({ open: { start: true, end: true, bottom: true }, size: { bottom: 40 } }));
  });
  await page.setViewportSize({ width: 1280, height: 1000 });
  await page.goto(`/?sample=${SAMPLE}&lang=${language}&agents=fake`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

/** A finding on `node` in its packet's first pass, by the scripted agent: its id. */
async function filed(page: Page, node: string, problem: string, repair = 'Bound the claim.'): Promise<string> {
  const read = await call(page, 'review_packet', { node });
  expect(read.code).toBeNull();
  const packet = read.answer as { packet_ref: string; packet: { passes: Array<{ id: string; guideline_ids: string[] }> } };
  const pass = packet.packet.passes[0];
  const reply = await call(page, 'file_finding', { packet: packet.packet_ref, pass: pass.id, guidelines: [pass.guideline_ids[0]], problem, repair });
  expect(reply.code).toBeNull();
  return (reply.answer as { finding: string }).finding;
}

async function reviewTab(page: Page) {
  const name = /^(Review|レビュー)( ?[(（]\d+[)）])?$/;
  await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
  await expect(panel(page)).toBeVisible();
}

/** Selects the node `name` in the Argument Navigator: its SACM id. */
async function select(page: Page, name: RegExp): Promise<string> {
  await page.getByRole('tree', { name: /Argument Navigator|論証ナビゲーター/ }).getByRole('treeitem', { name }).first().click();
  await expect.poll(async () => (await hook(page)).selected).not.toBeNull();
  return (await hook(page)).selected!;
}

const VAGUE = 'The claim is vague, e.g. it names no hazard. Nor does Sn1 support it as v1.2 of the plan says.';

test('each finding is two lines, its first sentence and its marks, under its element’s heading in one list', async ({ page }, info) => {
  await opened(page);
  const vague = await filed(page, 'G3', VAGUE);
  const two = await filed(page, 'G2', 'Two claims in one.');
  const third = await filed(page, 'G3', 'No evidence for the second half');
  await reviewTab(page);

  // By element: the elements in the argument's order, each its rows.
  const groups = list(page).getByRole('group');
  await expect(groups).toHaveCount(2);
  await expect(groups.nth(0)).toHaveAccessibleName('Goal G2');
  await expect(groups.nth(1)).toHaveAccessibleName('Goal G3');
  await expect(groups.nth(1).getByRole('option')).toHaveCount(2);
  const row = reviewRow(list(page), vague);
  // Named by its id, then its summary (#1104), the summary alone shown.
  await expect(row).toHaveAccessibleName(`${vague}: The claim is vague, e.g. it names no hazard.`);
  // Its id is said once, in its name: its marks, its description, start after it (#1117).
  await expect(row).toHaveAccessibleDescription(/^[A-Z]+\.\d+ · new$/);
  await expect(row.locator('.datum-list-item-description')).toHaveText(new RegExp(`^${vague} · [A-Z]+\\.\\d+ · new$`));
  await expect(reviewRow(list(page), third)).toHaveAccessibleName(`${third}: No evidence for the second half`);
  // Who filed it is not in the row.
  await expect(list(page)).not.toContainText('Claude Code');
  if (info.project.name === 'chromium') await panel(page).screenshot({ path: `${SHOTS}/rows-by-element.png` });

  // One list, one Tab stop: the arrows cross from group to group.
  await reviewRow(list(page), two).click();
  await expect(reviewRow(list(page), two)).toHaveAttribute('aria-selected', 'true');
  await page.keyboard.press('ArrowDown');
  await expect(reviewRow(list(page), vague)).toHaveAttribute('aria-selected', 'true');
  await expect(reviewRow(list(page), vague)).toBeFocused();

  // By guideline: one list, no headings.
  await page.getByTestId('review-view').click();
  await page.getByRole('menuitemradio', { name: /^By guideline/ }).click();
  if (await page.getByRole('menu').isVisible()) await page.keyboard.press('Escape');
  await expect(list(page).getByRole('group')).toHaveCount(0);
  await expect(list(page).getByRole('option')).toHaveCount(3);
  // Its element said in its marks, with no heading to say it.
  await expect(reviewRow(list(page), vague)).toHaveAccessibleDescription(/^G3 · /);
});

test('a row that moves to another element’s heading keeps the focus, and the arrows go on from it (#1097)', async ({ page }) => {
  await opened(page);
  // P1, by the agent, names G5 first and G2 after: under G5 while G5 is drawn.
  const read = await call(page, 'element', { id: 'G1' });
  const state = (read.answer as { of: { state: string } }).of.state;
  const proposed = await call(page, 'propose', {
    commands: [
      { command: 'setText', element: 'G5', field: 'Statement', text: 'The driver is warned within 1 s.', language: 'en' },
      { command: 'setText', element: 'G2', field: 'Statement', text: 'Loss of braking is detected and mitigated.', language: 'en' },
    ],
    state,
  });
  expect(proposed.code).toBeNull();
  const two = await filed(page, 'G2', 'Two claims in one.');
  await filed(page, 'G3', VAGUE);
  // G5 removed: P1 stands under G2, its first element drawn, beside F on G2.
  await select(page, /\bG5( ?[,、]|$)/);
  await page.locator('canvas.af-canvas').focus();
  await page.keyboard.press('Delete');
  await expect.poll(async () => (await hook(page))?.revision).toBe(2);
  await reviewTab(page);
  const groups = list(page).getByRole('group');
  await expect(groups).toHaveCount(2);
  await expect(groups.nth(0)).toHaveAccessibleName('Goal G2');
  const p1 = reviewRow(groups.nth(0), 'P1');
  await expect(p1).toHaveCount(1);

  // The focus on P1's row, nothing chosen: no preview, so Ctrl+Z is the case's.
  await p1.focus();
  await expect(p1).toBeFocused();
  await expect(p1).toHaveAttribute('aria-selected', 'false');
  // Undone, G5 is drawn again: P1 moves to G5's heading, with the focus.
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(async () => (await hook(page))?.revision).toBe(3);
  await expect(groups).toHaveCount(3);
  await expect(groups.nth(0)).toHaveAccessibleName('Goal G5');
  const moved = reviewRow(groups.nth(0), 'P1');
  await expect(moved).toHaveCount(1);
  await expect(moved).toBeFocused();
  // The arrows go on from it: down to F on G2, and back up.
  await page.keyboard.press('ArrowDown');
  await expect(reviewRow(list(page), two)).toBeFocused();
  await page.keyboard.press('ArrowUp');
  await expect(reviewRow(list(page), 'P1')).toBeFocused();
});

test('the detail says the finding in the decided order, its elements and guidelines linked, its history collapsed', async ({ page }, info) => {
  await opened(page);
  const sn1 = await select(page, /Sn1/);
  const vague = await filed(page, 'G3', VAGUE, 'State the hazard G2 bounds.');
  expect((await call(page, 'amend_finding', { finding: vague, problem: VAGUE, repair: 'State the hazard G2 bounds, and cite Sn1.' })).code).toBeNull();
  await reviewTab(page);
  await reviewRow(list(page), vague).click();
  const detail = page.getByTestId('review-finding');
  await expect(detail).toBeVisible();

  // In order: the problem, its repair, its guidelines, its elements, who filed it, its history.
  const sections = await detail.locator('[data-section]').evaluateAll((parts) => parts.map((part) => (part as HTMLElement).dataset.section));
  expect(sections).toEqual(['problem', 'repair', 'guidelines', 'elements', 'filed', 'history']);
  await expect(detail.getByTestId('review-finding-summary')).toHaveText('The claim is vague, e.g. it names no hazard.');
  await expect(detail.getByTestId('review-finding-problem')).toHaveText(VAGUE);
  await expect(detail.getByTestId('review-finding-filed')).toContainText('Claude Code');

  // Each guideline's short rule behind its (?).
  const tip = detail.getByTestId('review-finding-guideline-rule').first();
  await tip.getByRole('button').click();
  await expect(await toggletipSaid(tip)).not.toHaveText('');
  await page.keyboard.press('Escape');

  // The case's own identifiers its text names, each a link; not v1.2, nor its own element.
  const also = detail.getByTestId('review-finding-also-names');
  await expect(also.getByRole('button')).toHaveText(['Sn1', 'G2']);
  await also.getByRole('button', { name: 'Sn1' }).click();
  await expect.poll(async () => (await hook(page)).selected).toBe(sn1);

  // The history, collapsed, opens.
  const history = page.getByTestId('review-finding-amended').getByRole('button', { name: 'History' });
  await expect(history).toHaveAttribute('aria-expanded', 'false');
  await history.click();
  await expect(history).toHaveAttribute('aria-expanded', 'true');
  await expect(page.getByTestId('review-finding-earlier')).toBeVisible();
  if (info.project.name === 'chromium') await detail.screenshot({ path: `${SHOTS}/detail.png` });
});

test('the Problems panel says a finding by the same summary', async ({ page }) => {
  await opened(page);
  const vague = await filed(page, 'G3', VAGUE);
  const problems = /^Problems( \(\d+\))?$/;
  await page.getByRole('tab', { name: problems }).or(page.locator('.datum-rail').getByRole('button', { name: problems })).filter({ visible: true }).first().click();
  const option = page.getByRole('listbox', { name: 'Problems' }).getByRole('option').filter({ hasText: `Finding ${vague} on Goal G3` });
  await expect(option).toContainText(`Finding ${vague} on Goal G3, by the agent Claude Code: The claim is vague, e.g. it names no hazard.`);
  await expect(option).not.toContainText('Nor does');
});

test('Element Properties says a finding as the Review tab’s row does, who filed it left to the detail (#1098)', async ({ page }, info) => {
  await opened(page);
  const vague = await filed(page, 'G3', VAGUE);
  await select(page, /\bG3( ?[,、]|$)/);
  const findings = page.getByTestId('element-review-findings');
  await expect(findings.getByTestId('element-finding-summary')).toHaveText('The claim is vague, e.g. it names no hazard.');
  await expect(findings.getByTestId('element-finding-marks')).toHaveText(new RegExp(`^${vague} · [A-Z]+\\.\\d+$`));
  await expect(findings).not.toContainText('Nor does');
  await expect(findings).not.toContainText('Claude Code');
  // The same words as the row, but the element, which is the one selected.
  await reviewTab(page);
  await expect(reviewRow(list(page), vague)).toHaveAccessibleName(`${vague}: The claim is vague, e.g. it names no hazard.`);
  if (info.project.name === 'chromium') await page.getByTestId('element-review').screenshot({ path: `${SHOTS}/element-properties.png` });
});

test('in Japanese, a row is its first sentence', async ({ page }) => {
  await opened(page, 'ja');
  const id = await filed(page, 'G3', '主張が曖昧です。危険源が示されていません。');
  await reviewTab(page);
  await expect(reviewRow(list(page), id)).toHaveAccessibleName(new RegExp(`^${id}： ?主張が曖昧です。$`));
  await expect(list(page).getByRole('group')).toHaveAccessibleName('ゴール G3');
});

test('the Problem field’s (?) says the list shows its first sentence', async ({ page }) => {
  await opened(page);
  await select(page, /G3/);
  await page.getByTestId('element-review').getByTestId('element-review-file').click();
  const tip = page.getByRole('dialog').getByTestId('finding-problem-tip');
  await tip.getByRole('button').click();
  await expect(await toggletipSaid(tip)).toContainText('first sentence');
});
