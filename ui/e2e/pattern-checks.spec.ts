// The Pattern Extension's checks and what goes with a ball's line (goal G4
// of the pattern plan, PT12): pattern notation is information, with no
// repair; a ball on a node that is not uninstantiated, and a label on a
// hollow ball, are warnings, each repaired by the edit that mends it: in a
// case by removing the notation, never adding any (W65); in a pattern file
// by marking the node or setting the hollow ball again (PT6). A line
// removed, or its node moved to the top level, takes its ball and label with
// it (W37, W21, W55), and the status says so. A selected line shows its ball
// in Element Properties.

import { readFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';
import { openAsPattern } from './patternFile';

const PATTERN = 'pattern.sacm.xmi';
const OTHER_TOOL = 'multiplicity.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const rows = (page: Page) => page.getByRole('listbox', { name: 'Problems' }).getByRole('option');
const offered = (page: Page) => page.getByTestId('problem-repair');
const revision = async (page: Page) => (await hook(page)).revision;

async function opened(page: Page, sample: string, query = '') {
  await page.goto(`/?sample=${sample}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

async function problemsPanel(page: Page) {
  await page.getByTestId('problem-counts').getByRole('button').click();
}

/** A third of the way along the last segment of the line `relationship` draws into `to`, in page coordinates. */
async function onLine(page: Page, relationship: string, to: string) {
  const state = await hook(page);
  const box = (await canvas(page).boundingBox())!;
  const view = state.viewport!;
  const edge = state.diagram!.diagram.edges.find((candidate) => candidate.relationship === relationship && candidate.to === to)!;
  const [a, b] = edge.points.slice(-2);
  const point = { x: a.x + (b.x - a.x) / 3, y: a.y + (b.y - a.y) / 3 };
  return { x: box.x + point.x * view.scale + view.offsetX, y: box.y + point.y * view.scale + view.offsetY };
}

async function nodeCentre(page: Page, id: string) {
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const rect = state.diagram!.diagram.nodes.find((node) => node.id === id)!.shape.rect;
  const view = state.viewport!;
  return {
    x: box.x + (rect.x + rect.width / 2) * view.scale + view.offsetX,
    y: box.y + (rect.y + rect.height / 2) * view.scale + view.offsetY,
  };
}

/** The ball the line into `to` carries, as drawn. */
async function ball(page: Page, to: string) {
  const { diagram } = await hook(page);
  const edge = diagram!.diagram.edges.find((candidate) => candidate.to === to && candidate.multiplicity !== null);
  return edge?.multiplicity ? { kind: edge.multiplicity.kind, label: edge.multiplicity.label?.text ?? null } : null;
}

async function marked(page: Page, id: string) {
  const { diagram } = await hook(page);
  return diagram!.diagram.nodes.find((node) => node.id === id)!.decorators.some((decorator) => decorator.type === 'uninstantiated');
}

test('pattern notation is information, once per node, with no repair', async ({ page }) => {
  await opened(page, PATTERN);
  await problemsPanel(page);
  const notation = rows(page).filter({ hasText: 'AF-GSN-011' });
  await expect(notation).toHaveCount(5);
  await expect(notation.first()).toContainText('Goal G2 is pattern notation: it is uninstantiated, or has a multiplicity ball.');
  await expect(notation.first()).toContainText('GSN3-PAT-014');
  await notation.first().click();
  await expect(offered(page)).toHaveCount(0);
  await expect(page.getByTestId('problem-repair-refused')).toHaveCount(0);
});

test('in a case, a ball on a node that is not uninstantiated is a warning, repaired by removing the ball', async ({ page }) => {
  await opened(page, OTHER_TOOL);
  await problemsPanel(page);
  const warning = rows(page).filter({ hasText: 'AF-GSN-012' });
  await expect(warning).toHaveCount(1);
  await warning.click();
  await expect(offered(page)).toHaveCount(1);
  await expect(offered(page).getByRole('button')).toHaveText('Remove the ball on the line from G1 to Concrete');
  await offered(page).getByRole('button').click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText('The ball on the line to Concrete is removed.');
  // Nothing is added: the node stays unmarked.
  expect(await ball(page, 'Concrete')).toBeNull();
  expect(await marked(page, 'Concrete')).toBe(false);
  await expect(rows(page).filter({ hasText: 'AF-GSN-012' })).toHaveCount(0);
  await canvas(page).focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect(rows(page).filter({ hasText: 'AF-GSN-012' })).toHaveCount(1);
});

test('in a case, a labelled hollow ball on a concrete node is offered both removals, and removing the ball takes the label', async ({ page }) => {
  // OptionalLabelled made concrete: AF-GSN-012 and AF-GSN-013 on one node.
  const text = readFileSync(`../testdata/sacm/${OTHER_TOOL}`, 'utf8');
  const concrete = text.replace('xmi:id="OptionalLabelled" isAbstract="true"', 'xmi:id="OptionalLabelled"');
  expect(concrete).not.toBe(text);
  await page.goto('/');
  await page.getByTestId('open-file').setInputFiles({ name: OTHER_TOOL, mimeType: 'application/xml', buffer: Buffer.from(concrete) });
  await expect.poll(async () => (await hook(page))?.revision ?? null).toBe(1);
  await problemsPanel(page);
  await rows(page).filter({ hasText: 'AF-GSN-013' }).click();
  await expect(offered(page).getByRole('button')).toHaveText('Remove the label of OptionalLabelled, keeping its ball');
  const ballWarning = rows(page).filter({ hasText: 'AF-GSN-012' }).filter({ hasText: 'OptionalLabelled' });
  await ballWarning.click();
  await expect(offered(page).getByRole('button')).toHaveText('Remove the ball and its label on the line from G1 to OptionalLabelled');
  await offered(page).getByRole('button').click();
  await expect.poll(() => revision(page)).toBe(2);
  expect(await ball(page, 'OptionalLabelled')).toBeNull();
  expect(await marked(page, 'OptionalLabelled')).toBe(false);
  await expect(status(page)).toHaveText('The ball on the line to OptionalLabelled is removed. Its label is removed.');
  // Both problems are gone, and no label is left behind with no ball to draw it on (AF-VIEW-016).
  await expect(rows(page).filter({ hasText: /AF-(GSN-01[23]|VIEW-016)/ }).filter({ hasText: 'OptionalLabelled' })).toHaveCount(0);
});

test('in a pattern file, a ball on a node that is not uninstantiated is a warning, repaired by marking the node', async ({ page }) => {
  await openAsPattern(page, OTHER_TOOL);
  await problemsPanel(page);
  const warning = rows(page).filter({ hasText: 'AF-GSN-012' });
  await expect(warning).toHaveCount(1);
  await expect(warning).toContainText('The line from Goal G1 to Goal Concrete has a multiplicity ball, but Goal Concrete is not uninstantiated');
  await warning.click();
  await expect(offered(page).getByRole('button')).toHaveText('Mark Concrete as uninstantiated');
  await offered(page).getByRole('button').click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText('Concrete marked as uninstantiated.');
  expect(await marked(page, 'Concrete')).toBe(true);
  await expect(rows(page).filter({ hasText: 'AF-GSN-012' })).toHaveCount(0);
  await canvas(page).focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect(rows(page).filter({ hasText: 'AF-GSN-012' })).toHaveCount(1);
});

test('in a case, a label on a hollow ball is a warning, repaired by removing the label alone', async ({ page }) => {
  await opened(page, OTHER_TOOL);
  await problemsPanel(page);
  const warning = rows(page).filter({ hasText: 'AF-GSN-013' });
  await expect(warning).toHaveCount(1);
  await warning.click();
  await expect(offered(page)).toHaveCount(1);
  await expect(offered(page).getByRole('button')).toHaveText('Remove the label of OptionalLabelled, keeping its ball');
  await offered(page).getByRole('button').click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(rows(page).filter({ hasText: 'AF-GSN-013' })).toHaveCount(0);
  expect(await ball(page, 'OptionalLabelled')).toEqual({ kind: 'optional', label: null });
});

test('in a pattern file, a label on a hollow ball is a warning, repaired by setting the hollow ball again', async ({ page }) => {
  await openAsPattern(page, OTHER_TOOL);
  await problemsPanel(page);
  const warning = rows(page).filter({ hasText: 'AF-GSN-013' });
  await expect(warning).toHaveCount(1);
  await warning.click();
  await expect(offered(page).getByRole('button')).toHaveText('Remove the label on the line from G1 to OptionalLabelled');
  await offered(page).getByRole('button').click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText('The line to OptionalLabelled has a hollow ball: optional. Its label is removed.');
  await expect(rows(page).filter({ hasText: 'AF-GSN-013' })).toHaveCount(0);
  expect(await ball(page, 'OptionalLabelled')).toEqual({ kind: 'optional', label: null });
});

test('a line removed takes its ball, and the status says so; undo puts it back', async ({ page }) => {
  await opened(page, PATTERN);
  expect(await ball(page, 'G4')).toEqual({ kind: 'optional', label: null });
  const at = await onLine(page, 'I2', 'G4');
  await page.mouse.click(at.x, at.y, { button: 'right' });
  await page.getByRole('menu').first().getByRole('menuitem', { name: 'Remove Line' }).click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText(
    'Line from G2 to G4 removed. The hollow ball (optional) on the line to G4 went with it. G4 keeps its uninstantiated mark.',
  );
  expect(await marked(page, 'G4')).toBe(true);
  // No tag is left behind that the view cannot draw (AF-VIEW-016).
  await problemsPanel(page);
  await expect(rows(page).filter({ hasText: 'AF-VIEW-016' })).toHaveCount(0);
  await canvas(page).focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => ball(page, 'G4')).toEqual({ kind: 'optional', label: null });
});

test('a ball on a node with no mark goes with its line, and the status claims no mark', async ({ page }) => {
  await opened(page, OTHER_TOOL);
  const at = await onLine(page, 'I1', 'Concrete');
  await page.mouse.click(at.x, at.y, { button: 'right' });
  await page.getByRole('menu').first().getByRole('menuitem', { name: 'Remove Line' }).click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText('Line from G1 to Concrete removed. The solid ball (many) on the line to Concrete went with it.');
});

test('a node moved to the top level leaves its ball and label, and the status says so', async ({ page }) => {
  await opened(page, PATTERN);
  const point = await nodeCentre(page, 'G2');
  await page.mouse.click(point.x, point.y, { button: 'right' });
  await page.getByRole('menu').getByRole('menuitem', { name: 'Move…' }).click();
  await page.locator('.af-move-banner').getByRole('button', { name: 'Move G2 to the top level' }).click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText(
    'Goal G2 moved to the top level. The solid ball (many) on the line to G2 went with it. G2 keeps its uninstantiated mark. Its label is removed.',
  );
  expect(await marked(page, 'G2')).toBe(true);
});

test('a selected line shows its ball and label in Element Properties', async ({ page }) => {
  await opened(page, PATTERN);
  const at = await onLine(page, 'I1', 'G2');
  await page.mouse.click(at.x, at.y);
  const connection = page.getByTestId('connection');
  await expect(connection).toContainText('Many (solid ball)');
  await expect(connection).toContainText('one per command (99)');
  // A line with no ball shows none.
  const plain = await onLine(page, 'I2', 'G3');
  await page.mouse.click(plain.x, plain.y);
  await expect(connection).toContainText('G3');
  await expect(connection).not.toContainText('Multiplicity');
});

test('the checks and the status are worded in Japanese', async ({ page }) => {
  await opened(page, OTHER_TOOL, '&lang=ja');
  await problemsPanel(page);
  const listed = page.getByRole('listbox', { name: '問題' }).getByRole('option');
  await expect(listed.filter({ hasText: 'AF-GSN-013' })).toContainText('白丸（任意）にラベルがありますが、ラベルを付けられるのは黒丸だけです。');
  await expect(listed.filter({ hasText: 'AF-GSN-011' }).first()).toContainText('パターンの記法です');
  await listed.filter({ hasText: 'AF-GSN-012' }).click();
  await expect(offered(page).getByRole('button')).toHaveText('G1 から Concrete への線の丸を外す');
  await listed.filter({ hasText: 'AF-GSN-013' }).click();
  await expect(offered(page).getByRole('button')).toHaveText('OptionalLabelled のラベルを削除し、丸は残す');
});

test('in a pattern file the repairs are worded in Japanese', async ({ page }) => {
  await openAsPattern(page, OTHER_TOOL, '&lang=ja');
  await problemsPanel(page);
  const listed = page.getByRole('listbox', { name: '問題' }).getByRole('option');
  await expect(listed.filter({ hasText: 'AF-GSN-011' })).toHaveCount(0);
  await listed.filter({ hasText: 'AF-GSN-012' }).click();
  await expect(offered(page).getByRole('button')).toHaveText('Concrete を未具体化にする');
});
