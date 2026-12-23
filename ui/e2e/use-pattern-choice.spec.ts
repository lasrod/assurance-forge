// Use pattern… with a choice (pattern templates plan, T9; R37 and W81 of the
// mapping record): the dialog asks a choice as it asks a hollow ball, its
// alternatives listed by identifier and statement, a checkbox each, holding
// no more than the label's m; Apply's reason names the choice until the
// answer is complete. A choice under a solid ball is asked per line of the
// outer list, and one inside an alternative only while that alternative is
// chosen. The use builds the alternatives chosen and no diamond, one undo
// step.

import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { subItem } from './patterns';
import { wait } from './waits';

// GSN v3 Figure 1:3-1: G1 over a choice "1 of 3" of G2, G3 and G4.
const CHOICE = fileURLToPath(new URL('../../testdata/sacm/pattern-choice.sacm.xmi', import.meta.url));
// Ch1 "1 of 2" under G2's solid ball; Ch2 "{k} of 3" inside Ch1's alternative G4.
const NESTED = fileURLToPath(new URL('../../testdata/sacm/pattern-choice-nested.sacm.xmi', import.meta.url));

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const dialog = (page: Page) => page.getByRole('dialog');
const counts = async (page: Page) => {
  const { diagram } = await hook(page);
  return diagram ? { nodes: diagram.diagram.nodes.length, edges: diagram.diagram.edges.length } : null;
};
const kinds = async (page: Page) => (await hook(page)).diagram!.diagram.nodes.map((node) => node.kind);

/** A new case: its one Goal, G1. */
async function newCase(page: Page): Promise<string> {
  await page.goto('/');
  await page.getByTestId('welcome').getByRole('button', { name: 'New case' }).click();
  await expect.poll(() => counts(page), { timeout: wait(15_000) }).toEqual({ nodes: 1, edges: 0 });
  return (await hook(page)).diagram!.diagram.nodes[0]!.id;
}

/** Use pattern… from `id`'s menu, `file` chosen. */
async function usePattern(page: Page, id: string, file: string) {
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
  const view = state.viewport!;
  await page.mouse.click(box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY, {
    button: 'right',
  });
  const menu = page.getByRole('menu').first();
  await expect(menu).toBeVisible();
  const chooser = page.waitForEvent('filechooser');
  await (await subItem(menu, 'Add', 'Use pattern…')).click();
  await (await chooser).setFiles(file);
  await expect(dialog(page)).toBeVisible();
}

test('A choice is asked by its alternatives, holds its label’s m, and builds only those chosen', async ({ page }) => {
  const goal = await newCase(page);
  await usePattern(page, goal, CHOICE);
  await expect(dialog(page)).toHaveAccessibleName('Use pattern Choice of evidence');
  const choice = dialog(page).getByRole('group', { name: 'G1’s alternatives', exact: true });
  await expect(choice).toBeVisible();
  // The label, and what a choice means behind its (?).
  await expect(page.getByTestId('use-pattern-chosen-G1')).toHaveText('0 chosen · Choice: 1 of 3');
  await expect(choice.getByTestId('use-pattern-choice-tip-G1')).toBeVisible();
  // Each alternative by identifier and statement, none chosen by default.
  const testing = choice.getByRole('checkbox', { name: 'G2 Testing shows the system is acceptably safe.' });
  const analysis = choice.getByRole('checkbox', { name: 'G3 Analysis shows the system is acceptably safe.' });
  const field = choice.getByRole('checkbox', { name: 'G4 Field experience shows the system is acceptably safe.' });
  for (const each of [testing, analysis, field]) await expect(each).not.toBeChecked();
  const apply = page.getByTestId('use-pattern-apply');
  await expect(apply).toHaveAttribute('aria-disabled', 'true');
  await expect(apply).toHaveAccessibleDescription('Choose 1 of 3 for G1’s alternatives');
  await expect(page.getByTestId('use-pattern-unanswered')).toBeVisible();

  await analysis.check();
  await expect(page.getByTestId('use-pattern-chosen-G1')).toHaveText('1 chosen · Choice: 1 of 3');
  await expect(apply).not.toHaveAttribute('aria-disabled', 'true');
  // One of three chosen: the others wait until it is cleared.
  await expect(testing).toHaveAttribute('aria-disabled', 'true');
  await expect(testing).toHaveAccessibleDescription('1 of 3 chosen: clear one to choose another');
  // A click on it says why, and changes nothing; Escape closes the reason.
  await testing.click({ force: true });
  await expect(page.locator('.datum-tooltip').filter({ hasText: '1 of 3 chosen: clear one to choose another' })).toBeVisible();
  await expect(testing).not.toBeChecked();
  await testing.press('Escape');
  await expect(page.locator('.datum-tooltip')).toHaveCount(0);
  // The preview: G1, the analysis Goal and its evidence; no diamond.
  const picture = page.getByTestId('use-pattern-picture');
  await expect(picture).toHaveAttribute('data-nodes', '3');
  await expect(picture).toHaveAttribute('data-added', '2');
  expect(await counts(page)).toEqual({ nodes: 1, edges: 0 });
  // Another chosen instead: G2 and its three Goals.
  await analysis.uncheck();
  await expect(apply).toHaveAccessibleDescription('Choose 1 of 3 for G1’s alternatives');
  await testing.check();
  await expect(picture).toHaveAttribute('data-nodes', '5');
  await analysis.click({ force: true });
  await expect(analysis).not.toBeChecked();
  await analysis.press('Escape');

  await apply.click();
  await expect(dialog(page)).toBeHidden();
  await expect.poll(() => counts(page)).toEqual({ nodes: 5, edges: 4 });
  expect(await kinds(page)).not.toContain('choice');
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => counts(page)).toEqual({ nodes: 1, edges: 0 });
});

test('A choice under a solid ball is asked per line, and one inside an alternative only while it is chosen', async ({ page }) => {
  const goal = await newCase(page);
  await usePattern(page, goal, NESTED);
  const apply = page.getByTestId('use-pattern-apply');
  await dialog(page).getByLabel('{system}', { exact: true }).fill('the brake');
  // {k}, in Ch2's label alone, is not asked: a choice is not built.
  await expect(dialog(page).getByLabel('{k}', { exact: true })).toHaveCount(0);
  await expect(apply).toHaveAccessibleDescription('List the instances of G2');
  await expect(dialog(page).getByRole('group', { name: 'G2’s alternatives' })).toHaveCount(0);
  await dialog(page).getByTestId('use-pattern-list-G2').fill('overheating\nlock-up');
  const overheating = dialog(page).getByRole('group', { name: 'G2 overheating', exact: true });
  const lockUp = dialog(page).getByRole('group', { name: 'G2 lock-up', exact: true });
  await expect(apply).toHaveAccessibleDescription('Choose 1 of 2 for G2’s alternatives for overheating');
  // Each alternative as this line would build it (#1192).
  await overheating.getByRole('checkbox', { name: 'G3 overheating is eliminated by design.' }).check();
  await expect(apply).toHaveAccessibleDescription('Choose 1 of 2 for G2’s alternatives for lock-up');
  // Nothing is asked inside G4 before it is chosen.
  await expect(lockUp.getByRole('group', { name: 'G4’s alternatives' })).toHaveCount(0);
  await lockUp.getByRole('checkbox', { name: 'G4 lock-up is mitigated by a safety function.' }).check();
  const g4 = lockUp.getByRole('group', { name: 'G4’s alternatives', exact: true });
  await expect(g4).toBeVisible();
  // The section of what G4 holds, and the alternatives of the choice in it, filled in for lock-up too.
  await expect(lockUp.getByRole('group', { name: 'G4 lock-up is mitigated by a safety function.', exact: true })).toBeVisible();
  await expect(g4.getByRole('checkbox', { name: 'G5 Testing shows the safety function for lock-up works.', exact: true })).toBeVisible();
  // A label that is a parameter asks one at least, and holds any number.
  await expect(apply).toHaveAccessibleDescription('Choose at least one of G4’s alternatives for lock-up');
  await expect(lockUp.getByTestId('use-pattern-chosen-G4')).toHaveText('0 chosen · Choice: {k} of 3');
  await g4.getByRole('checkbox', { name: /^G5 / }).check();
  await g4.getByRole('checkbox', { name: /^G7 / }).check();
  await expect(apply).not.toHaveAttribute('aria-disabled', 'true');
  // G1, S1; overheating: G2, G3, Sn1; lock-up: G2, G4, G5, G7.
  const picture = page.getByTestId('use-pattern-picture');
  await expect(picture).toHaveAttribute('data-nodes', '9');
  expect(await counts(page)).toEqual({ nodes: 1, edges: 0 });

  // G3 for lock-up instead: G4's choice is no longer asked, and its answer
  // comes back with G4.
  await lockUp.getByRole('checkbox', { name: /^G4 / }).uncheck();
  await expect(lockUp.getByRole('group', { name: 'G4’s alternatives' })).toHaveCount(0);
  await lockUp.getByRole('checkbox', { name: /^G3 / }).check();
  await expect(picture).toHaveAttribute('data-nodes', '8');
  await lockUp.getByRole('checkbox', { name: /^G3 / }).uncheck();
  await lockUp.getByRole('checkbox', { name: /^G4 / }).check();
  await expect(g4.getByRole('checkbox', { name: /^G7 / })).toBeChecked();
  await expect(picture).toHaveAttribute('data-nodes', '9');

  await apply.click();
  await expect(dialog(page)).toBeHidden();
  await expect.poll(() => counts(page)).toEqual({ nodes: 9, edges: 8 });
  expect(await kinds(page)).not.toContain('choice');
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => counts(page)).toEqual({ nodes: 1, edges: 0 });
});

// G5-Q1, decided 13 December 2026 (option a): a solid ball on the line into
// G1's choice "1 of 2" (GSN v3 §2:8.1.6: for each of n items, choose m of
// the alternatives).
const BALL = fileURLToPath(new URL('../../testdata/sacm/pattern-choice-ball.sacm.xmi', import.meta.url));

test('A ball before a choice is asked first, then the choice once per line, and builds each line’s alternative (G5-Q1)', async ({ page }, info) => {
  const goal = await newCase(page);
  await usePattern(page, goal, BALL);
  const apply = page.getByTestId('use-pattern-apply');
  await dialog(page).getByLabel('{system}', { exact: true }).fill('the brake');
  // The ball, named by the choice's Goal, its list's column {hazard}.
  const ball = dialog(page).getByRole('group', { name: 'G1’s choice', exact: true });
  await expect(ball).toBeVisible();
  // It has no statement of its own: the choice's label stands in each instance's question, beside the count it bounds.
  await expect(ball.getByText('Choice: 1 of 2')).toHaveCount(0);
  await expect(apply).toHaveAccessibleDescription('List the instances of G1’s choice');
  // The choice is not asked before the ball's instances are listed.
  await expect(dialog(page).getByRole('group', { name: 'G1’s alternatives' })).toHaveCount(0);
  await ball.getByLabel('Instances of G1’s choice, one per line: {hazard}').fill('overheating\nlock-up');
  await expect(page.getByTestId('use-pattern-count-choice-G1')).toContainText('one per hazard');
  const overheating = dialog(page).getByRole('group', { name: 'G1’s choice for overheating', exact: true });
  const lockUp = dialog(page).getByRole('group', { name: 'G1’s choice for lock-up', exact: true });
  await expect(apply).toHaveAccessibleDescription('Choose 1 of 2 for G1’s alternatives for overheating');
  // Each alternative as this line would build it (#1192).
  await overheating.getByRole('checkbox', { name: 'G2 overheating is eliminated by design.' }).check();
  await expect(apply).toHaveAccessibleDescription('Choose 1 of 2 for G1’s alternatives for lock-up');
  await lockUp.getByRole('checkbox', { name: 'G3 lock-up is mitigated by a safety function.' }).check();
  await expect(apply).not.toHaveAttribute('aria-disabled', 'true');
  // G1; overheating: G2 and Sn1; lock-up: G3. No diamond.
  const picture = page.getByTestId('use-pattern-picture');
  await expect(picture).toHaveAttribute('data-nodes', '4');
  expect(await counts(page)).toEqual({ nodes: 1, edges: 0 });
  await dialog(page).screenshot({ path: info.outputPath('use-pattern-ball-before-choice.png') });

  await apply.click();
  await expect(dialog(page)).toBeHidden();
  await expect.poll(() => counts(page)).toEqual({ nodes: 4, edges: 3 });
  expect(await kinds(page)).not.toContain('choice');
  const statements = (await hook(page)).diagram!.diagram.nodes.flatMap((node) => node.text.map((line) => line.text)).join(' ');
  expect(statements).toContain('overheating is eliminated by design.');
  expect(statements).toContain('lock-up is mitigated by a safety function.');
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => counts(page)).toEqual({ nodes: 1, edges: 0 });
});

// #1190 (WCAG 3.1.2): the pattern file's texts in its own language, the dialog's words in the interface's.
test('Use pattern… gives the pattern’s texts their language: its intent, each alternative and the choice’s label', async ({ page }) => {
  const goal = await newCase(page);
  await usePattern(page, goal, CHOICE);
  const choice = dialog(page).getByRole('group', { name: 'G1’s alternatives', exact: true });
  await expect(choice.getByTestId('use-pattern-alternative-G2').locator('xpath=..').locator('[lang="en"]')).toHaveText('Testing shows the system is acceptably safe.');
  await expect(page.getByTestId('use-pattern-chosen-G1').locator('[lang="en"]')).toHaveText('1 of 3');
  await expect(dialog(page).locator('.af-use-pattern-about [lang="en"]').first()).toHaveText('Argue that a system is safe by one line of argument of several.');
  // The identifier keeps the interface's language.
  await expect(choice.locator('.datum-mono[lang]')).toHaveCount(0);
});
