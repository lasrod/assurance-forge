// Where the agent is (step 2 of docs/roadmap/review-progress.md): the core
// measures what agents do on the active review request from the calls it
// answers, by ids only, and the page reads it with the agents. The request
// strip says the node an agent is on ("Checking G5"); waiting, in progress
// and quiet are read from that activity and the filings, not from any call;
// and the diagram marks each requested node at its top left corner, in the
// request's colour and told apart by shape: a ring to check, a half-filled
// ring being checked, a disc with a tick checked. The marks are the
// application's status over the diagram, as the problem marks are, never GSN
// notation, and show only while a request is open. The scripted agent's
// calls go to the core itself, in its worker (`?agents=fake`), as af-mcp's do.

import { readFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';

const SAMPLE = 'prechecks.sacm.xmi';
const AGENT = 'Claude Code';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const strip = (page: Page) => page.getByTestId('review-request');
const reviewStatus = (page: Page) => page.getByTestId('review-status');

interface Reply {
  answer: Record<string, unknown> | null;
  code: string | null;
  arguments: string[];
}

/** A call of the scripted agent, in the af-mcp session `session`, answered on the core. */
const call = (page: Page, session: string, tool: string, args: Record<string, unknown> = {}) =>
  page.evaluate(([client, session, tool, args]) => window.__assuranceForgeAgents!.call(client, session, tool, args) as Promise<Reply>, [AGENT, session, tool, args] as const);

/** Agents (MCP) kept on, the case open with the fake link in. */
async function opened(page: Page, language = 'en') {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  // The canvas 688px high, as the marks' pixels below were read at; the menu
  // bar took 4px more with 24px rows (#1292).
  await page.setViewportSize({ width: 1280, height: 904 });
  await page.goto(`/?sample=${SAMPLE}&lang=${language}&theme=light&agents=fake`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** Asks for a review of the whole case, from G1. */
async function askWholeCase(page: Page) {
  await page.getByRole('tree', { name: /Argument Navigator|論証ナビゲーター/ }).getByRole('treeitem', { name: /\bG1( ?[,、]|$)/ }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G1');
  await page.getByTestId('element-review-ask').click();
  await page.getByRole('dialog').getByRole('radio', { name: /^(The whole case|ケース全体)/ }).check();
  await page.getByTestId('ask-review-ask').click();
  await expect(page.getByTestId('ask-review-ask')).toHaveCount(0);
  await expect(strip(page)).toBeVisible();
  await expect.poll(() => page.evaluate(() => window.__assuranceForgeAgents!.told().asked?.id ?? null)).toBe('R1');
}

/** A node's packet, read in `session`: its reference and passes. */
async function packetOf(page: Page, session: string, node: string) {
  const read = await call(page, session, 'review_packet', { node });
  expect(read.code).toBeNull();
  const answer = read.answer as { packet_ref: string; packet: { passes: Array<{ id: string; guideline_ids: string[] }> } };
  return { ref: answer.packet_ref, passes: answer.packet.passes };
}

/** Where a node's request mark is centred on the page: the top left corner of the request's outline, 6 px outside the shape. */
async function markOf(page: Page, id: string) {
  const state = await hook(page);
  const node = state.diagram!.diagram.nodes.find((each) => each.id === id)!;
  const box = (await canvas(page).boundingBox())!;
  const view = state.viewport!;
  const { rect } = node.shape;
  return { x: box.x + rect.x * view.scale + view.offsetX - 6, y: box.y + rect.y * view.scale + view.offsetY - 6 };
}

/**
 * How much of each half of a node's mark, inside its ring, is in the
 * request's colour (DATUM's info blue: blue well over red), of the pixels
 * within `radius` CSS px of its centre, left and right of a middle strip:
 * whether each half is filled.
 */
async function halves(page: Page, id: string, radius: number) {
  const at = await markOf(page, id);
  const share = await canvas(page).evaluate(
    (element: HTMLCanvasElement, { point, radius }) => {
      const rect = element.getBoundingClientRect();
      const scale = element.width / rect.width;
      const cx = (point.x - rect.x) * scale;
      const cy = (point.y - rect.y) * scale;
      const reach = Math.ceil(radius * scale);
      const left = Math.floor(cx) - reach;
      const top = Math.floor(cy) - reach;
      const size = reach * 2 + 1;
      const data = element.getContext('2d')!.getImageData(left, top, size, size).data;
      const counts = { left: [0, 0], right: [0, 0] };
      for (let y = 0; y < size; y += 1) {
        for (let x = 0; x < size; x += 1) {
          const dx = left + x + 0.5 - cx;
          const dy = top + y + 0.5 - cy;
          if (Math.hypot(dx, dy) > radius * scale || Math.abs(dx) < scale) continue;
          const at = (y * size + x) * 4;
          const side = dx < 0 ? counts.left : counts.right;
          side[1] += 1;
          if (data[at + 2]! - data[at]! > 60) side[0] += 1;
        }
      }
      return { left: counts.left[0]! / counts.left[1]!, right: counts.right[0]! / counts.right[1]! };
    },
    { point: at, radius },
  );
  // A tick in the node's fill crosses a checked disc: filled is a third of a half or more, empty next to none of it.
  const filled = (part: number) => (part > 0.35 ? true : part < 0.1 ? false : null);
  return { left: filled(share.left), right: filled(share.right) };
}

/** Sets the zoom in the zoom bar's field. */
async function zoomTo(page: Page, percent: number) {
  const field = page.locator('.af-zoom-bar input');
  await field.fill(String(percent));
  await field.press('Enter');
  await expect.poll(async () => Math.round((await hook(page)).viewport!.scale * 100)).toBe(percent);
}

test('the strip says the node an agent is checking, and the diagram marks each node to check, being checked and checked', async ({ page }) => {
  await opened(page);
  await askWholeCase(page);
  await expect(reviewStatus(page)).toHaveAttribute('data-state', 'waiting');
  await expect(strip(page).getByTestId('review-request-checking')).toHaveCount(0);

  // A read in a session that never took the request, of no packet of its
  // nodes, is not activity on it: still waiting.
  expect((await call(page, 'other', 'element', { id: 'G2' })).code).toBeNull();
  await page.waitForTimeout(300);
  await expect(reviewStatus(page)).toHaveAttribute('data-state', 'waiting');

  // A pass reviewer, in a process of its own, reads G3's packet and files in
  // its first pass: picked up, G3 being checked.
  const g3 = await packetOf(page, 'pass-1', 'G3');
  await expect(reviewStatus(page)).toHaveAttribute('data-state', 'working');
  await expect(strip(page).getByTestId('review-request-checking')).toHaveText('Checking G3');
  // Marked from then on, with nothing filed yet (#2040).
  await expect.poll(async () => (await hook(page)).requested?.being).toEqual(['G3']);
  const pass = g3.passes[0]!;
  expect((await call(page, 'pass-1', 'file_finding', { packet: g3.ref, pass: pass.id, guideline: pass.guideline_ids[0], problem: 'Unintended by whose measure?' })).code).toBeNull();
  await expect.poll(async () => (await hook(page)).requested?.being).toEqual(['G3']);
  await expect(strip(page).getByTestId('review-request-checking')).toHaveText('Checking G3');

  // Sn1, of a profile with no passes, checked at its first mark: no longer said once checked.
  const sn1 = await packetOf(page, 'pass-2', 'Sn1');
  expect((await call(page, 'pass-2', 'mark_nothing_found', { packet: sn1.ref })).code).toBeNull();
  await expect.poll(async () => (await hook(page)).requested?.checked).toEqual(['Sn1']);
  await expect(strip(page).getByTestId('review-request-checking')).toHaveCount(0);

  // Another reads G5's packet: the strip says where the agent is now, and
  // G5 is marked beside G3, which pass-1 is still on.
  await packetOf(page, 'pass-3', 'G5');
  await expect.poll(async () => [...((await hook(page)).requested?.being ?? [])].sort()).toEqual(['G3', 'G5']);
  await expect(strip(page).getByTestId('review-request-checking')).toHaveText('Checking G5');
  await expect(strip(page).locator('p').first()).toHaveText(/^Review request R1 · the whole case · 1 of \d+ checked · Checking G5$/);
  await expect(strip(page).getByTestId('review-request-legend')).toHaveText(/To check.*Being checked.*Checked/);
  await strip(page).screenshot({ path: test.info().outputPath('strip-checking-g5.png') });

  // The three marks, told apart by shape: G2 a ring, G3 (filed in part) and
  // G5 (its packet read) half filled on the left, Sn1 a whole disc. Each node is brought into view by choosing it in
  // the navigator; the mark is outside its shape, clear of the selection.
  const marks = async (offset: number, shots: string) => {
    const found: Record<string, { left: boolean | null; right: boolean | null }> = {};
    for (const id of ['G2', 'G5', 'G3', 'Sn1']) {
      await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: new RegExp(`\\b${id}( ?[,、]|$)`) }).first().click();
      await expect.poll(async () => (await hook(page)).selected).toBe(id);
      // Drawn once the view has settled on it.
      await page.waitForTimeout(250);
      found[id] = await halves(page, id, offset);
      await canvas(page).screenshot({ path: test.info().outputPath(`${shots}-${id}.png`) });
    }
    return found;
  };
  const shapes = { G2: { left: false, right: false }, G5: { left: true, right: false }, G3: { left: true, right: false }, Sn1: { left: true, right: true } };
  await zoomTo(page, 100);
  expect(await marks(5, 'marks-100')).toEqual(shapes);

  // At 25%, beside the problem marks: still told apart.
  await zoomTo(page, 25);
  expect(await marks(2.5, 'marks-25')).toEqual(shapes);

  // Only while a request is open: cancelled, the marks go.
  await strip(page).getByTestId('review-request-cancel').click();
  const keep = page.getByRole('dialog').getByRole('button', { name: 'Cancel review' });
  if (await keep.count()) await keep.click();
  await expect(strip(page)).toHaveCount(0);
  await expect.poll(async () => (await hook(page)).requested ?? null).toBeNull();
  await expect.poll(() => halves(page, 'Sn1', 2.5)).toEqual({ left: false, right: false });
});

test('each node of one review_packets answer is marked as being checked at once, before anything is filed (#2040)', async ({ page }) => {
  await opened(page);
  await askWholeCase(page);
  expect((await call(page, 's1', 'review_packets', { nodes: ['G2', 'G3', 'G5'] })).code).toBeNull();
  await expect.poll(async () => [...((await hook(page)).requested?.being ?? [])].sort()).toEqual(['G2', 'G3', 'G5']);
  expect((await hook(page)).requested?.checked).toEqual([]);
  await page.screenshot({ path: test.info().outputPath('being-checked.png') });
});

test('a 57-node request shows pickup before the case is read, and a separate session can report reading', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await page.goto('/?lang=en&agents=fake');
  const sample = readFileSync('../testdata/sacm/prechecks.sacm.xmi', 'utf8');
  const claims = Array.from({ length: 45 }, (_, i) => `<argumentElement xmi:type="sacm:Claim" xmi:id="G${i + 10}"><name content="G${i + 10}" /></argumentElement>`).join('');
  const buffer = Buffer.from(sample.replace('</argumentPackage>', claims + '</argumentPackage>'));
  await page.getByTestId('open-file').setInputFiles({ name: 'large.sacm.xmi', mimeType: 'application/xml', buffer });
  await askWholeCase(page);
  expect((await call(page, 'lead', 'review_request')).code).toBeNull();
  await expect(reviewStatus(page)).toHaveAccessibleName('Review R1: started · 0 of 57 checked');
  await expect(reviewStatus(page)).toHaveAttribute('title', /Last call at/);
  await packetOf(page, 'pass', 'G3');
  await expect(reviewStatus(page)).toContainText('Checking G3');
  expect((await call(page, 'pass', 'review_request', { request: 'R1', reading: 'Sn1' })).code).toBeNull();
  await expect(reviewStatus(page)).toHaveAccessibleName('Review R1: Agent reports reading file for Sn1 · 0 of 57 checked');
});

test('quiet is measured from what agents did on the request, not from any call', async ({ page }) => {
  await page.clock.install();
  await opened(page);
  await askWholeCase(page);
  expect((await call(page, 's1', 'review_request')).code).toBeNull();
  await expect(reviewStatus(page)).toHaveAttribute('data-state', 'working');
  await page.clock.fastForward('02:30');
  await expect(reviewStatus(page)).toHaveAttribute('data-state', 'quiet');
  // A call for nothing of the request, from a session that never took it:
  // the agent on the request is still quiet.
  expect((await call(page, 'other', 'element', { id: 'G2' })).code).toBeNull();
  await page.clock.fastForward('00:20');
  await expect(reviewStatus(page)).toHaveAttribute('data-state', 'quiet');
  // A call of the session on it: in progress again.
  expect((await call(page, 's1', 'argument_tree')).code).toBeNull();
  await expect(reviewStatus(page)).toHaveAttribute('data-state', 'working');
});

test('in Japanese, the strip says the node being checked and the legend names the three marks', async ({ page }) => {
  await opened(page, 'ja');
  await askWholeCase(page);
  expect((await call(page, 'lead', 'review_request')).code).toBeNull();
  await expect(reviewStatus(page)).toContainText('開始');
  expect((await call(page, 'pass-1', 'review_request', { request: 'R1', reading: 'Sn1' })).code).toBeNull();
  await expect(reviewStatus(page)).toContainText('エージェントの報告：Sn1 のファイルを確認中');
  await packetOf(page, 'pass-1', 'G5');
  await expect(strip(page).getByTestId('review-request-checking')).toHaveText('G5 を確認中');
  await expect(strip(page).getByTestId('review-request-legend')).toHaveText(/未確認.*確認中.*確認済み/);
  await page.screenshot({ path: test.info().outputPath('checking-ja.png') });
});
