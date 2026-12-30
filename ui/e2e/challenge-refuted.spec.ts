// A refuted challenge also recorded in the case (CR8, G7 of
// docs/roadmap/challenge-round.md): refuting a challenge in the Review tab
// offers Also record in the case, off each time it is asked. Chosen, one
// edit Undo takes back makes the challenge's counter goal on its node, a
// second counter goal stating the reason, which challenges the first one's
// line, and that line marked defeated (GSN v3 §1:6.3.13; DF6). The finding
// stays refuted with its reason, naming both, and stays so when Undo takes
// them back.

import { expect, test, type Page } from '@playwright/test';
import { zoomInOn } from './canvasPoint';
import { reviewRow } from './reviewRow';

const SAMPLE = 'prechecks.sacm.xmi';
// Screenshots for the pull request, not compared: under test-results, which is not committed.
const SHOTS = 'test-results/cr-g7';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const panel = (page: Page) => page.getByTestId('review-panel');

interface Read {
  id: string;
  status: string;
  outcome?: string;
  counter_goal?: string;
  counter_goal_gone?: boolean;
}

/** The review's findings, as an agent reads them. */
const findings = async (page: Page) =>
  ((await page.evaluate(() => window.__assuranceForgeAgents!.call('Claude Code', 's1', 'review', {}))) as { answer: { findings: Read[] } }).answer.findings;

async function opened(page: Page, language: 'en' | 'ja' = 'en', theme: 'light' | 'dark' = 'light') {
  await page.addInitScript(() => {
    localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] }));
    localStorage.setItem('assurance-forge.reviewer.v1', 'Ada');
    localStorage.setItem('assurance-forge.workspace.v3', JSON.stringify({ open: { start: true, end: true, bottom: true }, size: { bottom: 34 } }));
  });
  await page.setViewportSize({ width: 1280, height: 1000 });
  await page.goto(`/?sample=${SAMPLE}&lang=${language}&theme=${theme}&agents=fake`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  await expect.poll(() => page.evaluate(() => window.__assuranceForgeAgents!.setting().on)).toBe(true);
}

async function select(page: Page, name: RegExp, id: string) {
  await page.getByRole('tree', { name: /Argument Navigator|論証ナビゲーター/ }).getByRole('treeitem', { name }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
}

/** A person's challenge on the node selected, from Element Properties: rebutting, with `problem`. */
async function fileChallenge(page: Page, problem: string) {
  await page.getByTestId('element-review').getByTestId('element-review-file').click();
  const dialog = page.getByRole('dialog');
  await dialog.getByTestId('finding-doubt').getByRole('button').first().click();
  await page.getByRole('listbox').getByRole('option', { name: /^(Rebutting|反駁)/ }).click();
  await page.getByTestId('finding-problem').fill(problem);
  await page.getByTestId('finding-file').click();
  await expect(page.getByRole('dialog')).toHaveCount(0);
}

async function reviewTab(page: Page) {
  const name = /^(Review|レビュー)( ?[(（]\d+[)）])?$/;
  await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
  await expect(panel(page)).toBeVisible();
}

/** Opens the resolve form of the one challenge listed, with Refuted chosen. */
async function refuting(page: Page) {
  await reviewTab(page);
  await reviewRow(panel(page), 'F1').click();
  await page.getByTestId('review-resolve-start').click();
  const form = page.getByTestId('review-challenge-resolve');
  await form.getByRole('radio').nth(1).check({ force: true });
  return form;
}

/** Shows what is done in the Review tab, where a refuted challenge is listed. */
async function showDone(page: Page) {
  await reviewTab(page);
  await page.getByTestId('review-view').click();
  await page.getByRole('menu').getByRole('menuitemcheckbox').first().click();
  if (await page.getByRole('menu').isVisible()) await page.keyboard.press('Escape');
  await expect(page.getByRole('menu')).toHaveCount(0);
}

/** The nodes of the diagram. */
const nodes = async (page: Page) => (await hook(page)).diagram!.diagram.nodes;

test('refuting offers Also record in the case: one edit, the line crossed, Undo leaves it refuted', async ({ page }) => {
  await opened(page);
  await select(page, /\bG4( ?[,、]|$)/, 'G4');
  await fileChallenge(page, 'The claim may not hold in rain.');
  const form = await refuting(page);
  const also = form.getByTestId('review-challenge-also-record');
  const end = form.getByTestId('review-challenge-end');
  // Asked only of a refutation, off each time, and said on the button when chosen.
  await expect(also).toBeVisible();
  await expect(also).not.toBeChecked();
  await expect(end).toHaveText('Refute');
  await also.check();
  await expect(end).toHaveText('Refute and record');
  await form.getByRole('radio', { name: /^Fixed$/ }).check({ force: true });
  await expect(also).toHaveCount(0);
  await expect(end).toHaveText('Resolve as fixed');
  await form.getByRole('radio', { name: /^Refuted$/ }).check({ force: true });
  await expect(also).toBeChecked();
  // A reason is still needed: it becomes the second counter goal's statement.
  await end.click();
  await expect(form.getByTestId('review-resolve-note')).toHaveAttribute('aria-invalid', 'true');
  await form.getByTestId('review-resolve-note').fill('Rain is covered by test T7.');
  const before = (await hook(page)).revision!;
  const shown = (await nodes(page)).length;
  await end.click();
  await expect(form).toHaveCount(0);
  // Focus is left on the finding's heading, as for any ending (#1043).
  await expect(page.getByTestId('review-finding').locator('h3')).toBeFocused();

  // One edit: two counter goals, the first one's line crossed.
  await expect.poll(async () => (await hook(page))?.revision).toBe(before + 1);
  await expect.poll(async () => (await nodes(page)).length).toBe(shown + 2);
  const read = (await findings(page)).find((finding) => finding.id === 'F1')!;
  expect([read.status, read.outcome]).toEqual(['resolved', 'refuted']);
  const counter = read.counter_goal!;
  const edges = (await hook(page)).diagram!.diagram.edges;
  const first = edges.find((edge) => edge.from === counter && edge.kind === 'challenge')!;
  expect(first.to).toBe('G4');
  expect(first.cross).not.toBeNull();
  const second = edges.find((edge) => edge.kind === 'challenge' && edge.to === first.relationship)!;
  expect(second.cross).toBeNull();
  await expect(page.getByTestId('status')).toContainText('F1 refuted and recorded as counter goal CG1, countered by CG2, its line defeated.');

  // The finding: refuted with its reason, naming both; each a link to its node.
  await showDone(page);
  await reviewRow(panel(page), 'F1').click();
  await expect(page.getByTestId('review-finding-resolved')).toHaveAttribute('data-outcome', 'refuted');
  await expect(page.getByTestId('review-finding-resolved')).toContainText('Rain is covered by test T7.');
  const inCase = page.getByTestId('review-finding-refutation');
  await expect(inCase).toHaveText('In the case: Goal CG1 countered by Goal CG2');
  await inCase.getByTestId('review-finding-refutation-countered-by').click();
  await expect.poll(async () => (await hook(page)).selected).toBe(second.from);

  // Undo takes all of it back; the refutation stands.
  await page.keyboard.press('Control+z');
  await expect.poll(async () => (await nodes(page)).length).toBe(shown);
  const undone = (await findings(page)).find((finding) => finding.id === 'F1')!;
  expect([undone.status, undone.outcome, undone.counter_goal_gone]).toEqual(['resolved', 'refuted', undefined]);
  await reviewTab(page);
  await reviewRow(panel(page), 'F1').click();
  await expect(page.getByTestId('review-finding-resolved')).toHaveAttribute('data-outcome', 'refuted');
  // Their identifiers are not known once gone: it says so, and names no internal id.
  await expect(page.getByTestId('review-finding-refutation')).toHaveAttribute('data-gone', 'true');
  await expect(page.getByTestId('review-finding-refutation')).toHaveText('Recorded in the case; no longer all there.');
});

test('refuted without recording, the case is as it was', async ({ page }) => {
  await opened(page);
  await select(page, /\bG4( ?[,、]|$)/, 'G4');
  await fileChallenge(page, 'The claim may not hold in rain.');
  const form = await refuting(page);
  await form.getByTestId('review-resolve-note').fill('Rain is covered by test T7.');
  const before = (await hook(page)).revision!;
  await form.getByTestId('review-challenge-end').click();
  await expect(form).toHaveCount(0);
  const read = (await findings(page)).find((finding) => finding.id === 'F1')!;
  expect([read.outcome, read.counter_goal]).toEqual(['refuted', undefined]);
  expect((await hook(page))?.revision).toBe(before);
  await expect(page.getByTestId('review-finding-refutation')).toHaveCount(0);
});

for (const theme of ['light', 'dark'] as const) {
  for (const language of ['en', 'ja'] as const) {
    test(`screenshots for the pull request (${language}, ${theme})`, async ({ page }) => {
      const shot = (name: string) => `${SHOTS}/${name}-${language}-${theme}.png`;
      await opened(page, language, theme);
      await select(page, /\bG4( ?[,、]|$)/, 'G4');
      await fileChallenge(page, language === 'en' ? 'The claim may not hold in rain.' : '雨天では主張が成り立たないかもしれない。');
      const form = await refuting(page);
      await form.getByTestId('review-resolve-note').fill(language === 'en' ? 'Rain is covered by test T7.' : '雨天は試験 T7 で確認済み。');
      await form.getByTestId('review-challenge-also-record').check();
      await page.getByTestId('review-detail').screenshot({ path: shot('refute') });
      await form.getByTestId('review-challenge-also-record-tip').click();
      await expect(page.getByText(/^(Adds in one Undo step|元に戻す一回)/)).toBeVisible();
      // The tip may reach past the detail: the dock's side of the window.
      const detail = (await page.getByTestId('review-detail').boundingBox())!;
      const size = page.viewportSize()!;
      await page.screenshot({ path: shot('refute-tip'), clip: { x: Math.max(0, detail.x - 240), y: detail.y, width: size.width - Math.max(0, detail.x - 240), height: Math.min(detail.height, size.height - detail.y) } });
      await page.keyboard.press('Escape');
      const shown = (await nodes(page)).length;
      await form.getByTestId('review-challenge-end').click();
      await expect.poll(async () => (await nodes(page)).length).toBe(shown + 2);
      // The diagram round G4 and the two counter goals, the cross on the first one's line.
      await showDone(page);
      await panel(page).getByRole('option').first().click();
      await page.getByTestId('review-finding-refutation-counter-goal').click();
      const counter = (await hook(page)).selected!;
      const drawn = (await hook(page)).diagram!.diagram;
      const line = drawn.edges.find((edge) => edge.from === counter && edge.kind === 'challenge')!;
      const second = drawn.edges.find((edge) => edge.kind === 'challenge' && edge.to === line.relationship)!;
      const around = drawn.nodes.filter((node) => [counter, second.from, 'G4'].includes(node.id)).map((node) => node.bounds);
      // Zoomed in about the three until their statements are drawn.
      const union = {
        x: Math.min(...around.map((b) => b.x)),
        y: Math.min(...around.map((b) => b.y)),
        width: Math.max(...around.map((b) => b.x + b.width)) - Math.min(...around.map((b) => b.x)),
        height: Math.max(...around.map((b) => b.y + b.height)) - Math.min(...around.map((b) => b.y)),
      };
      await zoomInOn(page, union, 150);
      await page.mouse.move(0, 0);
      const view = (await hook(page)).viewport!;
      const box = (await canvas(page).boundingBox())!;
      const left = Math.min(...around.map((b) => b.x));
      const top = Math.min(...around.map((b) => b.y));
      const right = Math.max(...around.map((b) => b.x + b.width));
      const bottom = Math.max(...around.map((b) => b.y + b.height));
      const margin = 24;
      const x = Math.max(box.x, box.x + left * view.scale + view.offsetX - margin);
      const y = Math.max(box.y, box.y + top * view.scale + view.offsetY - margin);
      const width = Math.min(box.x + box.width, box.x + right * view.scale + view.offsetX + margin) - x;
      const height = Math.min(box.y + box.height, box.y + bottom * view.scale + view.offsetY + margin) - y;
      await page.screenshot({ path: shot('diagram'), clip: { x, y, width, height } });
    });
  }
}
