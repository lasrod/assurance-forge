// Use pattern… (pattern templates plan, T4: TP10 to TP14; W80, W81 and R35
// of the mapping record): from a Goal's menu, the empty canvas's or Edit, a
// pattern file chosen; its dialog asks each parameter once, a list for the
// solid ball and an explicit answer for the hollow ball, and previews the
// Goal's branch before anything changes; Apply is one undo step. The copy
// the use made is listed under Patterns in the Case Explorer and opens as
// the pattern's diagram, read only. A ball under a solid ball (T7) is asked
// once per line of the outer list, in a section headed by that line; past a
// few lines, master–detail (#894).

import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type FileChooser, type Page } from '@playwright/test';
import { subItem } from './patterns';
import { wait } from './waits';

const PATTERN = fileURLToPath(new URL('../../testdata/sacm/pattern-use.sacm.xmi', import.meta.url));
const NOT_A_PATTERN = fileURLToPath(new URL('../../testdata/sacm/sacm_example_core_argument.sacm.xmi', import.meta.url));
// Another case, not a pattern either: its refusal names it.
const ANOTHER_CASE = fileURLToPath(new URL('../../testdata/sacm/no-problems.sacm.xmi', import.meta.url));
// The 99-command pattern, with balls under its solid ball (T7).
const NESTED = fileURLToPath(new URL('../../testdata/sacm/pattern-file.sacm.xmi', import.meta.url));
// GSN v3 Figure 2:8-1's pattern: contributions under each hazard (T7).
const HAZARDS = fileURLToPath(new URL('../../testdata/sacm/pattern-hazards.sacm.xmi', import.meta.url));

// The shipped pattern, with an owner asked for each item too: two values an instance (#1967).
const OWNED = readFileSync(fileURLToPath(new URL('../src/patterns/argument-over-each-item.sacm', import.meta.url)), 'utf-8')
  .replace('"{item} {property}."', '"{item} {property}, as {owner} shows."')
  .replace('"{item} は {property}。"', '"{item} は {property}（{owner}）。"')
  .replace(
    '  </terminologyPackage>',
    '    <terminologyElement xmi:type="sacm:Term" xmi:id="term_owner" value="{owner}" isAbstract="true"><name content="{owner}" /><description xmi:id="d_term_owner"><content><value lang="en" content="Who answers for the item." /></content></description></terminologyElement>\n  </terminologyPackage>',
  );

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const dialog = (page: Page) => page.getByRole('dialog');
const counts = async (page: Page) => {
  const { diagram } = await hook(page);
  return diagram
    ? {
        nodes: diagram.diagram.nodes.length,
        edges: diagram.diagram.edges.length,
      }
    : null;
};

async function nodeCentre(page: Page, id: string) {
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
  const view = state.viewport!;
  return {
    x: box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX,
    y: box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY,
  };
}

/** A new case: its one Goal, G1. */
async function newCase(page: Page): Promise<string> {
  await page.goto('/');
  await page.getByTestId('welcome').getByRole('button', { name: 'New case' }).click();
  await expect.poll(() => counts(page), { timeout: wait(15_000) }).toEqual({ nodes: 1, edges: 0 });
  return (await hook(page)).diagram!.diagram.nodes[0]!.id;
}

async function nodeMenu(page: Page, id: string) {
  const point = await nodeCentre(page, id);
  await page.mouse.click(point.x, point.y, { button: 'right' });
  const menu = page.getByRole('menu').first();
  await expect(menu).toBeVisible();
  return menu;
}

/** Use pattern… from `id`'s menu, `file` chosen. */
async function usePattern(page: Page, id: string, file: Parameters<FileChooser['setFiles']>[0] = PATTERN) {
  const menu = await nodeMenu(page, id);
  const chooser = page.waitForEvent('filechooser');
  await (await subItem(menu, 'Add', 'Use pattern…')).click();
  await (await chooser).setFiles(file);
  await expect(dialog(page)).toBeVisible();
}

/** Every answer the fixture asks: the list, the assumption included, two commands. */
async function answer(page: Page) {
  await dialog(page).getByLabel('{list}', { exact: true }).fill('the shell’s command table');
  await dialog(page).getByRole('radio', { name: 'Include' }).check();
  await dialog(page).getByTestId('use-pattern-list-G2').fill('open_case\nsave_case');
}

test('Use pattern… on a Goal asks every answer, previews the branch, and applies as one undo step', async ({ page }) => {
  const goal = await newCase(page);
  await usePattern(page, goal);
  await expect(dialog(page)).toHaveAccessibleName('Use pattern Argument over each command');
  // Its name in its language, here none, read as English (#1190, #1307).
  await expect(dialog(page).getByRole('heading', { level: 2 }).locator('span[lang="en"]')).toHaveText('Argument over each command');
  // The pattern's own description, read only.
  await expect(dialog(page)).toContainText('argument-over-each-command');
  await expect(dialog(page)).toContainText('1.1');
  // Nothing answered: no preview, and Apply says what is missing first.
  await expect(page.getByTestId('use-pattern-unanswered')).toHaveText('Not all answered');
  const apply = page.getByTestId('use-pattern-apply');
  await expect(apply).toHaveAttribute('aria-disabled', 'true');
  await expect(apply).toHaveAccessibleDescription('Give {list} a value');
  // The first field has the focus.
  await expect(dialog(page).getByLabel('{list}', { exact: true })).toBeFocused();
  // The hollow ball has no answer until one is given (GSN v3 §2:8.2.6).
  await expect(dialog(page).getByRole('radio', { name: 'Include' })).not.toBeChecked();
  await expect(dialog(page).getByRole('radio', { name: 'Leave out' })).not.toBeChecked();
  // The Goal keeps its statement unless it takes the pattern's (TP10).
  await expect(page.getByTestId('use-pattern-take')).not.toBeChecked();

  await dialog(page).getByLabel('{list}', { exact: true }).fill('the shell’s command table');
  await expect(apply).toHaveAccessibleDescription('Choose whether to include A1');
  await dialog(page).getByRole('radio', { name: 'Include' }).check();
  await expect(apply).toHaveAccessibleDescription('List the instances of G2');
  // A line counts as an instance as it is typed.
  await dialog(page).getByTestId('use-pattern-list-G2').fill('open_case\nsave_case');
  await expect(page.getByTestId('use-pattern-count-G2')).toContainText('2 instances');
  await expect(page.getByTestId('use-pattern-count-G2')).toContainText('one per command (99)');
  // The preview: the Goal's branch as the use leaves it, nothing changed yet.
  const picture = page.getByTestId('use-pattern-picture');
  await expect(picture).toHaveAttribute('data-nodes', '14');
  await expect(picture).toHaveAttribute('data-added', '13');
  await expect(picture).toHaveAccessibleName('Preview: 13 nodes added');
  expect(await counts(page)).toEqual({ nodes: 1, edges: 0 });
  // Taking the pattern's statement marks G1 as changed too.
  await page.getByTestId('use-pattern-take').check();
  await expect(apply).not.toHaveAttribute('aria-disabled', 'true');

  await apply.click();
  await expect(dialog(page)).toBeHidden();
  await expect.poll(() => counts(page)).toEqual({ nodes: 14, edges: 13 });
  await expect(status(page)).toContainText('Pattern Argument over each command used.');
  // Its name has no language, and is quoted as English (#1190, #1307).
  await expect(status(page).locator('span[lang="en"]')).toHaveText('Argument over each command');
  // G1 stays where it was, selected, and took the pattern's statement.
  expect((await hook(page)).selected).toBe(goal);
  // One undo step takes all of it back.
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => counts(page)).toEqual({ nodes: 1, edges: 0 });
});

test('A Goal with support below it cannot take a pattern, and says why', async ({ page }) => {
  const goal = await newCase(page);
  const menu = await nodeMenu(page, goal);
  await menu.getByRole('menuitem', { name: 'Add Strategy' }).click();
  await expect.poll(() => counts(page)).toEqual({ nodes: 2, edges: 1 });
  const again = await nodeMenu(page, goal);
  const item = await subItem(again, 'Add', 'Use pattern…');
  await expect(item).toHaveAttribute('aria-disabled', 'true');
  await expect(item).toHaveAccessibleDescription('It has support below it');
});

test('A file that is not a pattern is refused with why, and another can be chosen', async ({ page }) => {
  const goal = await newCase(page);
  await usePattern(page, goal, NOT_A_PATTERN);
  await expect(page.getByTestId('use-pattern-refused')).toHaveText(
    'sacm_example_core_argument.sacm.xmi cannot be used as a pattern. The file is not a pattern file.',
  );
  // Why is its whole message, and what it is described by (#1148).
  await expect(dialog(page)).toHaveAccessibleDescription('sacm_example_core_argument.sacm.xmi cannot be used as a pattern. The file is not a pattern file.');
  const chooser = page.waitForEvent('filechooser');
  await page.getByTestId('use-pattern-another').click();
  await (await chooser).setFiles(PATTERN);
  await expect(dialog(page)).toHaveAccessibleName('Use pattern Argument over each command');
  // Escape closes it, and nothing changed.
  await page.keyboard.press('Escape');
  await expect(dialog(page)).toBeHidden();
  expect(await counts(page)).toEqual({ nodes: 1, edges: 0 });
});

/**
 * A file chosen with `choose` (a click or a key that opens the file chooser), the frames asked for until
 * the chooser opens run only once the file's dialog has the focus. A closing dialog or menu gives the focus
 * back in a frame, and a browser can read the file and open its dialog first (seen now and then; #1157):
 * held, it always does.
 */
async function withLateFrames(page: Page, choose: () => Promise<void>, file: string) {
  const chooser = page.waitForEvent('filechooser');
  await page.evaluate(() => {
    const run = window.requestAnimationFrame.bind(window);
    const cancel = window.cancelAnimationFrame.bind(window);
    // Held frames have ids of their own, far from the browser's, and a held frame cancelled is dropped.
    const held = new Map<number, FrameRequestCallback>();
    let next = 1_000_000_000;
    window.requestAnimationFrame = (callback) => {
      next += 1;
      held.set(next, callback);
      return next;
    };
    window.cancelAnimationFrame = (id) => {
      if (!held.delete(id)) cancel(id);
    };
    const frames = window as unknown as { stopHolding: () => void; releaseFrames: () => void };
    // Asked for from here, frames run as the browser draws; a held one can still be cancelled until released.
    frames.stopHolding = () => (window.requestAnimationFrame = run);
    frames.releaseFrames = () => {
      const callbacks = [...held.values()];
      held.clear();
      window.cancelAnimationFrame = cancel;
      callbacks.forEach((callback) => run(callback));
    };
  });
  await choose();
  const picked = await chooser;
  await page.evaluate(() => (window as unknown as { stopHolding: () => void }).stopHolding());
  await picked.setFiles(file);
  // The file's dialog has taken the focus.
  await expect.poll(() => page.evaluate(() => document.activeElement?.closest('[role="dialog"]') !== null)).toBe(true);
  await page.evaluate(() => (window as unknown as { releaseFrames: () => void }).releaseFrames());
}

/** "Choose another file…" in a refused file's dialog, by the mouse or the keyboard, and `file` chosen. */
async function chooseAnother(page: Page, file: string, by: 'mouse' | 'keyboard') {
  const another = page.getByTestId('use-pattern-another');
  if (by === 'keyboard') await another.focus();
  await withLateFrames(page, () => (by === 'mouse' ? another.click() : page.keyboard.press('Enter')), file);
}

test('Use pattern… whose dialog opens before the menu gave the focus back gives it back to the canvas', async ({ page }) => {
  const goal = await newCase(page);
  const menu = await nodeMenu(page, goal);
  await withLateFrames(page, async () => (await subItem(menu, 'Add', 'Use pattern…')).click(), PATTERN);
  await page.keyboard.press('Escape');
  await expect(dialog(page)).toBeHidden();
  await expect(page.locator('.af-canvas-host')).toBeFocused();
});

// WCAG 2.4.3 (#1157): each file chosen mounts a fresh dialog, which must still
// give the focus back to where it was when Use pattern… was chosen.
for (const [path, by, second, close] of [
  ['refused, another by the mouse, refused again', 'mouse', ANOTHER_CASE, 'Escape'],
  ['refused, another by the mouse, a pattern', 'mouse', PATTERN, 'Cancel'],
  ['refused, another by the keyboard, refused again', 'keyboard', ANOTHER_CASE, 'Cancel'],
] as const) {
  test(`Closing Use pattern… gives the focus back to the canvas: ${path}`, async ({ page }) => {
    const goal = await newCase(page);
    await usePattern(page, goal, NOT_A_PATTERN);
    await expect(page.getByTestId('use-pattern-refused')).toBeVisible();
    await chooseAnother(page, second, by);
    if (second === PATTERN) await expect(dialog(page)).toHaveAccessibleName('Use pattern Argument over each command');
    else await expect(page.getByTestId('use-pattern-refused')).toContainText('no-problems.sacm.xmi cannot be used as a pattern.');
    if (close === 'Escape') await page.keyboard.press('Escape');
    else await dialog(page).getByRole('button', { name: 'Cancel' }).click();
    await expect(dialog(page)).toBeHidden();
    await expect(page.locator('.af-canvas-host')).toBeFocused();
  });
}

test('A file that cannot be read is refused, and another can be chosen for the same Goal', async ({ page }) => {
  const goal = await newCase(page);
  // The browser fails to read the file chosen.
  await page.evaluate(() => {
    const read = File.prototype.arrayBuffer;
    File.prototype.arrayBuffer = function () {
      File.prototype.arrayBuffer = read;
      return Promise.reject(new DOMException('gone', 'NotReadableError'));
    };
  });
  await usePattern(page, goal);
  await expect(page.getByTestId('use-pattern-refused')).toHaveText('pattern-use.sacm.xmi cannot be used as a pattern. Could not read the file.');
  const chooser = page.waitForEvent('filechooser');
  await page.getByTestId('use-pattern-another').click();
  await (await chooser).setFiles(PATTERN);
  await expect(dialog(page)).toHaveAccessibleName('Use pattern Argument over each command');
  await expect(dialog(page)).toContainText('G1');
});

test('Element ▸ Use pattern… is offered on a Goal or the canvas, and not on another node (#1453)', async ({ page }) => {
  const goal = await newCase(page);
  const menu = await nodeMenu(page, goal);
  await menu.getByRole('menuitem', { name: 'Add Strategy' }).click();
  await expect.poll(() => counts(page)).toEqual({ nodes: 2, edges: 1 });
  const strategy = (await hook(page)).diagram!.diagram.nodes.find((node) => node.id !== goal)!.id;
  const elementMenu = async () => {
    await page.getByRole('menuitem', { name: 'Element', exact: true }).click();
    const menu = page.getByRole('menu', { name: 'Element' });
    await expect(menu.getByRole('menuitem', { name: 'Checking…' })).toHaveCount(0);
    return menu;
  };
  await expect.poll(async () => (await hook(page)).selected).toBe(strategy);
  // A Strategy's menu offers none, as its context menu: Use pattern… is a Goal's.
  const ofStrategy = await elementMenu();
  await expect(ofStrategy.getByRole('menuitem', { name: 'Remove' })).toBeVisible();
  await expect(ofStrategy.getByRole('menuitem', { name: 'Use pattern…' })).toHaveCount(0);
  await page.keyboard.press('Escape');
  // Nothing selected: a new top-level Goal, which the canvas takes.
  const box = (await canvas(page).boundingBox())!;
  await page.mouse.click(box.x + 20, box.y + box.height - 20);
  await expect.poll(async () => (await hook(page)).selected).toBeNull();
  const item = (await elementMenu()).getByRole('menuitem', { name: 'Use pattern…' });
  await expect(item).not.toHaveAttribute('aria-disabled', 'true');
  const chooser = page.waitForEvent('filechooser');
  await item.click();
  await (await chooser).setFiles(PATTERN);
  await expect(dialog(page)).toContainText('A new top-level Goal');
});

test('The copy is listed under Patterns and opens as the pattern’s diagram, read only', async ({ page }) => {
  const goal = await newCase(page);
  await usePattern(page, goal);
  await answer(page);
  await expect(page.getByTestId('use-pattern-picture')).toHaveAttribute('data-nodes', '14');
  await page.getByTestId('use-pattern-apply').click();
  await expect.poll(() => counts(page)).toEqual({ nodes: 14, edges: 13 });

  const explorer = page.getByRole('region', { name: 'Case Explorer' });
  const patterns = explorer.getByRole('treeitem', { name: /^Patterns/ });
  await expect(patterns).toBeVisible();
  const copy = explorer.getByRole('treeitem', {
    name: /^Argument over each command/,
  });
  await expect(copy).toContainText('Version 1.1');
  await copy.click();
  // The pattern's nine nodes, none of the case's.
  await expect.poll(() => counts(page)).toEqual({ nodes: 9, edges: 8 });
  await expect(page.locator('.af-canvas-host')).toHaveAccessibleName('GSN diagram of a pattern, read only');
  await expect(page.locator('.af-canvas-host')).toHaveAccessibleDescription('Argument over each command');
  await expect(page.getByTestId('pattern-copy-shown')).toHaveText('Pattern Argument over each command, read only');
  await expect(page.getByTestId('pattern-copy-shown').locator('span[lang="en"]')).toHaveText('Argument over each command');
  // One sentence as drawn, not its pieces laid out apart (innerText breaks between those).
  expect(await page.getByTestId('pattern-copy-shown').evaluate((chip) => (chip as HTMLElement).innerText)).toBe('Pattern Argument over each command, read only');
  // Nothing is added there: no menu opens.
  const { diagram } = await hook(page);
  const point = await nodeCentre(page, diagram!.diagram.nodes[0]!.id);
  await page.mouse.click(point.x, point.y, { button: 'right' });
  await expect(page.getByRole('menu')).toHaveCount(0);
  // Its rows are no module of the case: nothing to rename, remove or add beside there.
  // The case has one module, so a contract module is offered with the reason it cannot be made (#1308).
  await explorer.getByRole('treeitem', { name: /^ShellArgument/ }).click({ button: 'right' });
  await expect(page.getByRole('menu').getByRole('menuitem')).toHaveText(['New Module…', 'New Contract Module…A contract needs two modules to relate', 'New Glossary…']);
  await page.keyboard.press('Escape');
  await expect(page.getByRole('menu')).toHaveCount(0);
  // The case again, from the file's row.
  await explorer.getByRole('treeitem').first().click();
  await expect.poll(() => counts(page)).toEqual({ nodes: 14, edges: 13 });
  await expect(page.getByTestId('pattern-copy-shown')).toHaveCount(0);
});

// #876: a node of the copy, selected, reads in Element Properties as the
// pattern has it, read only: values, no field, no mark to set, no review.
test('A node of the copy reads in Element Properties as values, nothing editable and no review', async ({ page }) => {
  const goal = await newCase(page);
  await usePattern(page, goal);
  await answer(page);
  await expect(page.getByTestId('use-pattern-picture')).toHaveAttribute('data-nodes', '14');
  await page.getByTestId('use-pattern-apply').click();
  await expect.poll(() => counts(page)).toEqual({ nodes: 14, edges: 13 });
  const panel = page.getByTestId('element-properties');
  // The case's own G1: edited in fields.
  await expect(page.getByTestId('element-identifier')).toBeEditable();

  const explorer = page.getByRole('region', { name: 'Case Explorer' });
  await explorer.getByRole('treeitem', { name: /^Argument over each command/ }).click();
  await expect.poll(() => counts(page)).toEqual({ nodes: 9, edges: 8 });
  const { diagram } = await hook(page);
  const g2 = diagram!.diagram.nodes.find((node) => node.text.some((line) => line.role === 'identifier' && line.text === 'G2'))!;
  const point = await nodeCentre(page, g2.id);
  await page.mouse.click(point.x, point.y);
  await expect.poll(async () => (await hook(page)).selected).toBe(g2.id);
  // Its texts and marks as the pattern has them, as values.
  await expect(panel).toBeVisible();
  await expect(page.getByTestId('element-type')).toContainText('Goal');
  await expect(page.getByTestId('element-identifier')).toHaveText('G2');
  // Each language the pattern holds, read only, labelled with it (LG2).
  await expect(page.getByTestId('element-statement')).toContainText('{command} checks its arguments and acts only on the open case.');
  await expect(page.getByTestId('element-multiplicity-label-read')).toContainText('one per command (99)');
  await expect(page.getByTestId('element-participant-case')).toContainText('The claim made once for each command C1 lists.');
  // Nothing there edits, files, proposes or asks for a review.
  await expect(panel.getByRole('textbox')).toHaveCount(0);
  await expect(panel.getByRole('checkbox')).toHaveCount(0);
  await expect(page.getByTestId('element-support')).toHaveCount(0);
  await expect(page.getByTestId('element-public')).toHaveCount(0);
  await expect(page.getByTestId('element-multiplicity-label-remove')).toHaveCount(0);
  await expect(page.getByTestId('element-review')).toHaveCount(0);
  await expect(page.getByTestId('term-add-context')).toHaveCount(0);
});

test('Use pattern… on the empty canvas makes a new top-level Goal', async ({ page }) => {
  await newCase(page);
  // A point of the canvas away from G1.
  const box = (await canvas(page).boundingBox())!;
  await page.mouse.click(box.x + 20, box.y + box.height - 20, {
    button: 'right',
  });
  const menu = page.getByRole('menu').first();
  const chooser = page.waitForEvent('filechooser');
  await menu.getByRole('menuitem', { name: 'Use pattern…' }).click();
  await (await chooser).setFiles(PATTERN);
  await expect(dialog(page)).toContainText('A new top-level Goal');
  // A new Goal takes the pattern's statement: no choice is asked.
  await expect(page.getByTestId('use-pattern-take')).toHaveCount(0);
  await answer(page);
  await expect(page.getByTestId('use-pattern-picture')).toHaveAttribute('data-added', '14');
  await page.getByTestId('use-pattern-apply').click();
  await expect.poll(() => counts(page)).toEqual({ nodes: 15, edges: 13 });
});

// An agent's proposed use (#878): the Review tab names the pattern, its
// version and the Goal it is used on, not only that it changes the case.
// The report holds two open proposals against the prechecks sample: one on
// G3, one on a new top-level Goal.
test('A use an agent proposes is named in Review by its pattern, version and Goal', async ({ page }) => {
  const use = (goal: string | null, pkg: string | null) => ({
    command: 'usePattern',
    created: [],
    pattern: readFileSync(PATTERN, 'utf-8'),
    goal,
    package: pkg,
    values: [{ token: '{list}', value: 'the shell’s command table' }],
    balls: [
      { ball: 'optional', element: 'A1', included: false },
      { ball: 'many', element: 'G2', instances: [[{ token: '{command}', value: 'open_case' }]] },
    ],
    takeStatement: false,
    language: 'en',
  });
  const proposal = (id: string, command: object) => ({
    id,
    answers: null,
    by: null,
    madeAt: 1764000000000.0,
    editedAt: null,
    status: { state: 'open' },
    against: 'sha256:477a2f4344615c7957c0cca6c8d21d7e023836209311b652bfa9832850af56d0',
    commands: [command],
    client: 'Claude Code',
  });
  const report = {
    format: 'assurance-forge-review',
    version: 5,
    sccgVersion: '0.11.0',
    case: { file: 'prechecks.sacm.xmi', digest: 'sha256:477a2f4344615c7957c0cca6c8d21d7e023836209311b652bfa9832850af56d0' },
    savedAt: 1764000000000.0,
    reviewers: [],
    findings: [],
    marks: [],
    proposals: [proposal('P1', use('G3', null)), proposal('P2', use(null, 'pkg_prechecks'))],
    requests: [],
    next: { finding: 1, proposal: 3, request: 1 },
  };
  for (const [lang, words, top] of [
    ['en', 'Uses the pattern “Argument over each command” (version 1.1) on G3', 'Uses the pattern “Argument over each command” (version 1.1) on a new top-level Goal'],
    ['ja', 'G3 にパターン 「Argument over each command」（バージョン 1.1） を使用', '新しい最上位のゴールにパターン 「Argument over each command」（バージョン 1.1） を使用'],
  ] as const) {
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto(`/?sample=prechecks.sacm.xmi&lang=${lang}`);
    await expect.poll(async () => (await hook(page))?.revision).toBe(1);
    await page.getByTestId('open-review-file').setInputFiles({ name: 'prechecks.review.json', mimeType: 'application/json', buffer: Buffer.from(JSON.stringify(report)) });
    const name = /^(Review|レビュー)( ?[(（]\d+[)）])?$/;
    await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
    const panel = page.getByTestId('review-panel');
    const row = panel.getByRole('option', { name: /^P1 / });
    await expect(row).toContainText(words);
    await expect(panel.getByRole('option', { name: /^P2 / })).toContainText(top);
    await row.click();
    await expect(page.getByTestId('review-proposal')).toContainText(words);
    // The words are the change's, the pattern named once: its file's texts are not quoted again.
    await expect(page.getByTestId('review-proposal')).not.toContainText('argument-over-each-command');
    // What it writes into the case is quoted: the value asked once and the instance's (#884 review).
    await expect(page.getByTestId('review-proposal')).toContainText(lang === 'en' ? '{list}: the shell’s command table' : '{list}：the shell’s command table');
    await expect(page.getByTestId('review-proposal')).toContainText(lang === 'en' ? '{command}: open_case' : '{command}：open_case');
    await expect(page.getByTestId('status')).not.toContainText(/no longer applies|もう当てはまりません/);
  }
});

// T7: the 99-command pattern, used with a list of commands. Each command's
// threats, tests and files claim are asked in a section of its own, and
// their counts differ per command (GSN v3 §2:8.2.7).
test('A ball under a ball is asked per line of the outer list, previewed and applied as one undo step', async ({ page }) => {
  const goal = await newCase(page);
  await usePattern(page, goal, NESTED);
  await expect(dialog(page)).toHaveAccessibleName('Use pattern Argument over each command');
  const apply = page.getByTestId('use-pattern-apply');
  await expect(apply).toHaveAccessibleDescription('List the instances of G2');
  // Nothing is asked inside G2 before its lines are.
  await expect(dialog(page).getByTestId('use-pattern-instance')).toHaveCount(0);
  await dialog(page).getByTestId('use-pattern-list-G2').fill('open_case\nsave_case');
  const open = dialog(page).getByRole('group', { name: 'G2 open_case', exact: true });
  const save = dialog(page).getByRole('group', { name: 'G2 save_case', exact: true });
  await expect(open).toBeVisible();
  await expect(save).toBeVisible();
  await expect(apply).toHaveAccessibleDescription('List the instances of C2 for open_case');
  // A list with no column is one instance a line, its label naming no column.
  await expect(open.getByLabel('Instances of C2, one per line', { exact: true })).toBeVisible();

  await open.getByTestId('use-pattern-list-C2').fill('path traversal\nforged case id');
  await expect(open.getByTestId('use-pattern-count-C2')).toContainText('2 instances');
  await expect(open.getByTestId('use-pattern-count-C2')).toContainText('one per threat');
  await open.getByTestId('use-pattern-list-Sn1').fill('refusal tests');
  await expect(apply).toHaveAccessibleDescription('Choose whether to include G4 for open_case');
  await open.getByRole('radio', { name: 'Include' }).check();
  await expect(apply).toHaveAccessibleDescription('List the instances of C2 for save_case');
  await save.getByTestId('use-pattern-list-C2').fill('overwrite');
  await save.getByTestId('use-pattern-list-Sn1').fill('one\ntwo\nthree\nfour');
  await expect(save.getByTestId('use-pattern-count-Sn1')).toContainText('4 instances');
  // The hollow ball is answered per command, none by default.
  await expect(save.getByRole('radio', { name: 'Include' })).not.toBeChecked();
  await expect(save.getByRole('radio', { name: 'Leave out' })).not.toBeChecked();
  await save.getByRole('radio', { name: 'Leave out' }).check();
  await expect(apply).not.toHaveAttribute('aria-disabled', 'true');

  // G1, S1, C1; open_case: G2, 2 × C2, G3, G4, Sn1; save_case: G2, C2,
  // G3, 4 × Sn1. Each command's answers its own: open_case's taken for
  // both would make 15.
  const picture = page.getByTestId('use-pattern-picture');
  await expect(picture).toHaveAttribute('data-nodes', '16');
  await expect(picture).toHaveAttribute('data-added', '15');
  expect(await counts(page)).toEqual({ nodes: 1, edges: 0 });

  // A line added above keeps each command's answers with it.
  await dialog(page).getByTestId('use-pattern-list-G2').fill('new_case\nopen_case\nsave_case');
  await expect(apply).toHaveAccessibleDescription('List the instances of C2 for new_case');
  await expect(open.getByTestId('use-pattern-list-C2')).toHaveValue('path traversal\nforged case id');
  await dialog(page).getByTestId('use-pattern-list-G2').fill('open_case\nsave_case');
  await expect(picture).toHaveAttribute('data-nodes', '16');
  // A line's text changed in place keeps its answers too.
  await dialog(page).getByTestId('use-pattern-list-G2').fill('open_cases\nsave_case');
  const renamed = dialog(page).getByRole('group', { name: 'G2 open_cases', exact: true });
  await expect(renamed.getByTestId('use-pattern-list-C2')).toHaveValue('path traversal\nforged case id');
  await dialog(page).getByTestId('use-pattern-list-G2').fill('open_case\nsave_case');
  await expect(open.getByTestId('use-pattern-list-C2')).toHaveValue('path traversal\nforged case id');
  await expect(picture).toHaveAttribute('data-nodes', '16');

  await apply.click();
  await expect(dialog(page)).toBeHidden();
  await expect.poll(() => counts(page)).toEqual({ nodes: 16, edges: 15 });
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => counts(page)).toEqual({ nodes: 1, edges: 0 });
});

// #894: past a few lines, the outer list's inner answers are master–detail.
// The 99-command pattern with every one of its 99 commands: each line listed
// with what is still to answer inside it, the section of the line selected
// alone beside it.
const commands = (count: number) => Array.from({ length: count }, (_, at) => `cmd_${String(at + 1).padStart(2, '0')}`);

test('A long outer list is answered master–detail: one instance at a time, with what each still needs', async ({ page }) => {
  const goal = await newCase(page);
  await usePattern(page, goal, NESTED);
  const apply = page.getByTestId('use-pattern-apply');
  const list = dialog(page).getByTestId('use-pattern-list-G2');
  // Five lines stay stacked; the sixth makes it master–detail.
  await list.fill(commands(5).join('\n'));
  await expect(dialog(page).getByTestId('use-pattern-instance')).toHaveCount(5);
  await expect(dialog(page).getByTestId('use-pattern-master-detail')).toHaveCount(0);
  await list.fill(commands(99).join('\n'));
  const master = dialog(page).getByRole('listbox', { name: 'Answers per instance of G2' });
  await expect(master.getByRole('option')).toHaveCount(99);
  // Only the selected line's section, the first until another is chosen.
  const section = dialog(page).getByTestId('use-pattern-instance');
  await expect(section).toHaveCount(1);
  await expect(master.getByRole('option', { selected: true })).toHaveAccessibleName('cmd_01 3 to answer');
  await expect(section).toHaveAccessibleName('G2 cmd_01');
  // Each line counts its own: C2's list, Sn1's and G4's answer.
  await expect(master.getByTestId('use-pattern-missing').filter({ hasText: '3 to answer' })).toHaveCount(99);
  await expect(dialog(page).getByTestId('use-pattern-answered-G2')).toHaveText('0 of 99 answered');
  await expect(apply).toHaveAccessibleDescription('List the instances of C2 for cmd_01');

  // The keyboard: from the outer list into the master, a single tab stop, and on into the detail.
  await list.focus();
  await page.keyboard.press('Tab');
  await expect(master.getByRole('option', { name: /^cmd_01/ })).toBeFocused();
  await page.keyboard.press('ArrowDown');
  await expect(master.getByRole('option', { name: /^cmd_02/ })).toBeFocused();
  await expect(section).toHaveAccessibleName('G2 cmd_02');
  await page.keyboard.press('Tab');
  await expect(section.getByTestId('use-pattern-list-C2')).toBeFocused();
  await page.keyboard.type('overwrite');
  await expect(master.getByRole('option', { name: /^cmd_02/ })).toHaveAccessibleName('cmd_02 2 to answer');
  await section.getByTestId('use-pattern-list-Sn1').fill('one\ntwo');
  await section.getByRole('radio', { name: 'Leave out' }).check();
  await expect(master.getByRole('option', { name: /^cmd_02/ })).toHaveAccessibleName('cmd_02 Answered');
  await expect(dialog(page).getByTestId('use-pattern-answered-G2')).toHaveText('1 of 99 answered');
  // Back to cmd_01 and forth again: nothing answered is lost.
  await master.getByRole('option', { name: /^cmd_02/ }).focus();
  await page.keyboard.press('Home');
  await expect(section).toHaveAccessibleName('G2 cmd_01');
  await expect(section.getByTestId('use-pattern-list-C2')).toHaveValue('');
  await page.keyboard.press('ArrowDown');
  await expect(section.getByTestId('use-pattern-list-C2')).toHaveValue('overwrite');
  await expect(section.getByTestId('use-pattern-list-Sn1')).toHaveValue('one\ntwo');
  await expect(section.getByRole('radio', { name: 'Leave out' })).toBeChecked();

  // What is missing leads to its line: from cmd_50, Ctrl+Enter shows cmd_01,
  // the first with an answer to give, and Apply says what.
  await page.keyboard.press('End');
  await expect(section).toHaveAccessibleName('G2 cmd_99');
  await master.getByRole('option', { name: /^cmd_50/ }).click();
  await expect(section).toHaveAccessibleName('G2 cmd_50');
  await page.keyboard.press('ControlOrMeta+Enter');
  await expect(apply).toBeFocused();
  await expect(apply).toHaveAccessibleDescription('List the instances of C2 for cmd_01');
  await expect(section).toHaveAccessibleName('G2 cmd_01');
  await expect(master.getByRole('option', { selected: true })).toHaveAccessibleName('cmd_01 3 to answer');
  await expect(master.getByRole('option', { selected: true })).toBeInViewport();
  // cmd_01 answered, a press on Apply leads on to cmd_03.
  await section.getByTestId('use-pattern-list-C2').fill('path traversal');
  await section.getByTestId('use-pattern-list-Sn1').fill('refusal tests');
  await section.getByRole('radio', { name: 'Include' }).check();
  await master.getByRole('option', { name: /^cmd_90/ }).click();
  // Unavailable, so pressed past Playwright's wait for an enabled button.
  await apply.click({ force: true });
  await expect(apply).toHaveAccessibleDescription('List the instances of C2 for cmd_03');
  await expect(section).toHaveAccessibleName('G2 cmd_03');
  await expect(dialog(page).getByTestId('use-pattern-answered-G2')).toHaveText('2 of 99 answered');
  // The list scrolled away from the line already selected: asked again, it is brought back.
  await section.getByTestId('use-pattern-list-Sn1').focus();
  await master.evaluate((list) => (list.scrollTop = list.scrollHeight));
  await expect(master.getByRole('option', { selected: true })).not.toBeInViewport();
  await page.keyboard.press('ControlOrMeta+Enter');
  await expect(master.getByRole('option', { selected: true })).toBeInViewport();
  expect(await counts(page)).toEqual({ nodes: 1, edges: 0 });
});

test('Master–detail keeps the line selected when its text is mended, and as lines are added above it', async ({ page }) => {
  const goal = await newCase(page);
  await usePattern(page, goal, NESTED);
  const list = dialog(page).getByTestId('use-pattern-list-G2');
  const names = commands(8);
  await list.fill(names.join('\n'));
  const master = dialog(page).getByRole('listbox', { name: 'Answers per instance of G2' });
  const section = dialog(page).getByTestId('use-pattern-instance');
  await master.getByRole('option', { name: /^cmd_05/ }).click();
  await section.getByTestId('use-pattern-list-C2').fill('overwrite');
  // A typo mended: the line, its answers and the selection go together.
  await list.fill(names.map((name) => (name === 'cmd_05' ? 'cmd_5' : name)).join('\n'));
  await expect(section).toHaveAccessibleName('G2 cmd_5');
  await expect(section.getByTestId('use-pattern-list-C2')).toHaveValue('overwrite');
  // A line added above: still cmd_5, now the sixth row.
  await list.fill(['new_cmd', ...names.map((name) => (name === 'cmd_05' ? 'cmd_5' : name))].join('\n'));
  await expect(section).toHaveAccessibleName('G2 cmd_5');
  await expect(master.getByRole('option', { selected: true })).toHaveAccessibleName('cmd_5 2 to answer');
});

test('Master–detail answers each line its own, and Use pattern applies every one of them', async ({ page }) => {
  const goal = await newCase(page);
  await usePattern(page, goal, NESTED);
  const apply = page.getByTestId('use-pattern-apply');
  const names = commands(7);
  await dialog(page).getByTestId('use-pattern-list-G2').fill(names.join('\n'));
  const master = dialog(page).getByRole('listbox', { name: 'Answers per instance of G2' });
  const section = dialog(page).getByTestId('use-pattern-instance');
  // One threat for the odd commands, two for the even; G4 included for the first alone.
  for (const [at, name] of names.entries()) {
    await master.getByRole('option', { name: new RegExp(`^${name}`) }).click();
    await expect(section).toHaveAccessibleName(`G2 ${name}`);
    await section.getByTestId('use-pattern-list-C2').fill(at % 2 === 0 ? 'threat' : 'threat\nanother');
    await section.getByTestId('use-pattern-list-Sn1').fill('tests');
    await section.getByRole('radio', { name: at === 0 ? 'Include' : 'Leave out' }).check();
  }
  await expect(dialog(page).getByTestId('use-pattern-answered-G2')).toHaveText('7 of 7 answered');
  await expect(apply).not.toHaveAttribute('aria-disabled', 'true');
  // G1, S1, C1; each command its G2, G3 and Sn1, and its threats (4 × 1 +
  // 3 × 2); cmd_01's G4: 3 + 21 + 10 + 1. One command's answers taken for all would differ.
  const picture = page.getByTestId('use-pattern-picture');
  await expect(picture).toHaveAttribute('data-nodes', '35');
  await apply.click();
  await expect(dialog(page)).toBeHidden();
  await expect.poll(() => counts(page)).toEqual({ nodes: 35, edges: 34 });
  // Each command's threats are its own: C2 once or twice under it, as answered for its line.
  const statements = (await hook(page)).diagram!.diagram.nodes.map((node) =>
    node.text
      .filter((line) => line.role === 'statement')
      .map((line) => line.text)
      .join(' '),
  );
  for (const [at, name] of names.entries()) {
    expect(statements.filter((each) => each.endsWith(`entry for ${name}.`)), name).toHaveLength(at % 2 === 0 ? 1 : 2);
  }
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => counts(page)).toEqual({ nodes: 1, edges: 0 });
});

// Figure 2:8-1's two hazards read well stacked, and stay so.
test('A short outer list stays stacked, a section per line', async ({ page }, info) => {
  const goal = await newCase(page);
  await usePattern(page, goal, HAZARDS);
  await dialog(page).getByTestId('use-pattern-value-{system}').fill('the engine system');
  await dialog(page).getByTestId('use-pattern-value-{software}').fill('the fuel control software');
  await dialog(page).getByTestId('use-pattern-list-G3').fill('fuel starvation\nfuel exhaustion');
  // The ball's label and a parameter's definition are the pattern's English (#1190).
  await expect(dialog(page).getByTestId('use-pattern-count-G3').locator('[lang="en"]')).toHaveText('one per hazard relevant for {software}');
  const about = dialog(page).getByRole('button', { name: 'About {software}' });
  await about.click();
  await expect(page.locator('.datum-toggletip-content [lang="en"]')).toHaveText('The software item argued safe.');
  await about.click();
  await expect(dialog(page).getByTestId('use-pattern-master-detail')).toHaveCount(0);
  const starvation = dialog(page).getByRole('group', { name: 'G3 fuel starvation', exact: true });
  const exhaustion = dialog(page).getByRole('group', { name: 'G3 fuel exhaustion', exact: true });
  await expect(starvation).toBeVisible();
  await expect(exhaustion).toBeVisible();
  await starvation.getByRole('radio', { name: 'Include' }).check();
  await starvation.getByTestId('use-pattern-list-G4').fill('pump failure\nblocked filter\nvalve fault');
  await exhaustion.getByRole('radio', { name: 'Leave out' }).check();
  await exhaustion.getByTestId('use-pattern-list-G4').fill('leak\nmiscount');
  // Each ball's statement as its instance would build it (#1213): the
  // parameters asked once and the hazard of the section it is in, filled;
  // its own columns, which its list gives, as their tokens.
  const software = 'the fuel control software';
  await expect(dialog(page).getByText(`The contribution of ${software} to {hazard} is acceptably managed.`, { exact: true })).toBeVisible();
  for (const [section, hazard] of [
    [starvation, 'fuel starvation'],
    [exhaustion, 'fuel exhaustion'],
  ] as const) {
    await expect(section.getByText(`The safety requirement on the contribution of ${software} to ${hazard}.`, { exact: true })).toBeVisible();
    await expect(section.getByText(`{contribution} by ${software} to ${hazard} is acceptably managed.`, { exact: true })).toBeVisible();
    // The pattern's text keeps its language (#1190), and describes its list.
    await expect(section.getByTestId('use-pattern-list-G4')).toHaveAccessibleDescription(new RegExp(`^\\{contribution\\} by ${software} to ${hazard} is acceptably managed\\.`));
  }
  await dialog(page).screenshot({ path: info.outputPath('use-pattern-ball-statements.png') });
  const apply = page.getByTestId('use-pattern-apply');
  await expect(apply).not.toHaveAttribute('aria-disabled', 'true');
  await apply.click();
  await expect(dialog(page)).toBeHidden();
  // G1, C1, A1, G2, S1; starvation: G3, C3, S2, 3 × G4; exhaustion: G3, S2, 2 × G4.
  await expect.poll(() => counts(page)).toEqual({ nodes: 15, edges: 14 });
});

test('Many answers scroll in their own area, and the dialog’s body, title and buttons stay (#1848)', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 680 });
  const goal = await newCase(page);
  await usePattern(page, goal, HAZARDS);
  await dialog(page).getByTestId('use-pattern-list-G3').fill(Array.from({ length: 12 }, (_, at) => `hazard ${at + 1}`).join('\n'));
  const scrolls = (part: string) => dialog(page).locator(part).evaluate((element) => element.scrollHeight - element.clientHeight);
  await expect.poll(() => scrolls('.af-use-pattern-answers')).toBeGreaterThan(0);
  await expect.poll(() => scrolls('.datum-dialog-body')).toBeLessThanOrEqual(0);
});

test('Of two identical lines, each keeps its own answers when the first is removed (#1770)', async ({ page }) => {
  const goal = await newCase(page);
  await usePattern(page, goal, HAZARDS);
  const list = dialog(page).getByTestId('use-pattern-list-G3');
  await list.fill('fuel loss\nfuel loss');
  await dialog(page).getByRole('group', { name: 'G3 fuel loss', exact: true }).getByTestId('use-pattern-list-G4').fill('leak');
  await dialog(page).getByRole('group', { name: 'G3 fuel loss (2)', exact: true }).getByTestId('use-pattern-list-G4').fill('miscount');
  // The first line, deleted as a person does: from its start, a letter at a time.
  await list.evaluate((field: HTMLTextAreaElement) => {
    field.focus();
    field.setSelectionRange(0, 0);
  });
  for (let letter = 0; letter < 'fuel loss\n'.length; letter++) await list.press('Delete');
  await expect(list).toHaveValue('fuel loss');
  await expect(dialog(page).getByRole('group', { name: 'G3 fuel loss', exact: true }).getByTestId('use-pattern-list-G4')).toHaveValue('miscount');
});

test('Of two identical lines, the second keeps its answers when the first is taken off with Backspace (#1770)', async ({ page }) => {
  const goal = await newCase(page);
  await usePattern(page, goal, HAZARDS);
  const list = dialog(page).getByTestId('use-pattern-list-G3');
  await list.fill('fuel loss\nfuel loss');
  await dialog(page).getByRole('group', { name: 'G3 fuel loss', exact: true }).getByTestId('use-pattern-list-G4').fill('leak');
  await dialog(page).getByRole('group', { name: 'G3 fuel loss (2)', exact: true }).getByTestId('use-pattern-list-G4').fill('miscount');
  // From the start of the second line: the break between them, then the first.
  await list.evaluate((field: HTMLTextAreaElement) => {
    field.focus();
    field.setSelectionRange('fuel loss\n'.length, 'fuel loss\n'.length);
  });
  for (let letter = 0; letter < 'fuel loss\n'.length; letter++) await list.press('Backspace');
  await expect(list).toHaveValue('fuel loss');
  await expect(dialog(page).getByRole('group', { name: 'G3 fuel loss', exact: true }).getByTestId('use-pattern-list-G4')).toHaveValue('miscount');
});

test.describe('an instance with two values (#1967)', () => {
  const field = (page: Page, column: string, line: number) => dialog(page).getByRole('textbox', { name: `{${column}}, row ${line}`, exact: true });
  const table = (page: Page) => dialog(page).getByTestId('use-pattern-list-G2');
  const paste = (page: Page, column: string, line: number, text: string) =>
    field(page, column, line).evaluate((at, given) => {
      // Not the computer's clipboard, which tests side by side share. Firefox empties the data of an event a script makes.
      const event = new Event('paste', { bubbles: true, cancelable: true });
      Object.defineProperty(event, 'clipboardData', { value: { getData: () => given } });
      at.dispatchEvent(event);
    }, text);
  const FILE = { name: 'owned.sacm', mimeType: 'text/xml', buffer: Buffer.from(OWNED) };
  const askedOnce = async (page: Page) => {
    await dialog(page).getByLabel('{list}', { exact: true }).fill('the list');
    await dialog(page).getByLabel('{property}', { exact: true }).fill('holds');
  };

  test('is typed with the keys alone, a line added as it is reached and taken off', async ({ page }) => {
    await usePattern(page, await newCase(page), FILE);
    await askedOnce(page);
    await dialog(page).getByText(/^Instances of G2/).click();
    await expect(field(page, 'item', 1)).toBeFocused();
    await expect(table(page).getByRole('textbox')).toHaveCount(2);
    await page.keyboard.type('Brakes');
    await page.keyboard.press('Tab');
    await expect(field(page, 'owner', 1)).toBeFocused();
    // What a row still lacks is not wrong while it is being typed; Apply waits for it and says so.
    await expect(field(page, 'owner', 1)).not.toHaveAttribute('aria-invalid', 'true');
    await expect(page.getByTestId('use-pattern-count-G2')).toContainText('0 instances');
    await expect(page.getByTestId('use-pattern-apply')).toHaveAccessibleDescription('In G2, give row 1 one value per column');
    await page.keyboard.type('Ann');
    await page.keyboard.press('Enter');
    await expect(field(page, 'item', 2)).toBeFocused();
    await page.keyboard.type('Steering');
    await page.keyboard.press('Enter');
    await page.keyboard.type('Bo');
    await expect(page.getByTestId('use-pattern-count-G2')).toContainText('2 instances');

    // What a column means is behind its (?), and the focus stays by the lines when one is taken off.
    await expect(table(page).getByRole('button', { name: 'About {owner}' })).toBeVisible();
    // The keyboard is told what the bin does as well (#1989).
    await page.keyboard.press('Shift+Tab');
    await page.keyboard.press('Shift+Tab');
    await expect(table(page).getByRole('button', { name: 'Remove Row 1' })).toBeFocused();
    await expect(page.getByRole('tooltip').filter({ hasText: 'Remove Row 1' })).toBeVisible();
    // Its ring is inside it: the heading that stays covers what is above.
    const bin = table(page).getByRole('button', { name: 'Remove Row 1' });
    expect(await bin.evaluate((button) => parseFloat(getComputedStyle(button).outlineOffset) + parseFloat(getComputedStyle(button).outlineWidth))).toBeLessThanOrEqual(0);
    await table(page).getByRole('button', { name: 'Remove Row 1' }).click();
    await expect(field(page, 'item', 1)).toHaveValue('Steering');
    await expect(field(page, 'item', 1)).toBeFocused();
    await expect(page.getByTestId('use-pattern-count-G2')).toContainText('1 instance');

    await page.getByTestId('use-pattern-apply').click();
    await expect(dialog(page)).toBeHidden();
    const texts = (await hook(page)).diagram!.diagram.nodes.map((node) => node.text.map((line) => line.text).join(' '));
    expect(texts.some((text) => text.includes('Steering holds, as Bo shows.'))).toBe(true);
  });

  test('is pasted as a spreadsheet’s rows, and writes nothing typed over', async ({ page }) => {
    await usePattern(page, await newCase(page), FILE);
    await askedOnce(page);
    await paste(page, 'item', 1, 'Brakes\tAnn\r\nSteering\tBo\r\n');
    await expect(field(page, 'owner', 2)).toHaveValue('Bo');
    await expect(page.getByTestId('use-pattern-count-G2')).toContainText('2 instances');
    await paste(page, 'item', 1, 'Lights\tCid\nHorn\tDee');
    for (const [line, item] of ['Brakes', 'Lights', 'Horn', 'Steering'].entries()) await expect(field(page, 'item', line + 1)).toHaveValue(item);
    await expect(page.getByTestId('use-pattern-count-G2')).toContainText('4 instances');
  });

  test('says which field is wrong once its row is left, each of them', async ({ page }) => {
    await usePattern(page, await newCase(page), FILE);
    await askedOnce(page);
    await field(page, 'item', 1).fill('Brakes');
    await field(page, 'item', 2).fill('Steering');
    await expect(field(page, 'owner', 1)).toHaveAttribute('aria-invalid', 'true');
    await expect(field(page, 'owner', 1)).toHaveAccessibleDescription('In G2, give row 1 one value per column');
    await expect(field(page, 'item', 1)).not.toHaveAttribute('aria-invalid', 'true');
    await expect(field(page, 'owner', 2)).not.toHaveAttribute('aria-invalid', 'true');
    // Another window has the focus for a while: the row is not left.
    await field(page, 'item', 2).evaluate((at) => at.dispatchEvent(new FocusEvent('focusout', { bubbles: true })));
    await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
    await expect(field(page, 'owner', 2)).not.toHaveAttribute('aria-invalid', 'true');
    await dialog(page).getByLabel('{property}', { exact: true }).focus();
    await expect(field(page, 'owner', 2)).toHaveAccessibleDescription('In G2, give row 2 one value per column');
    await expect(page.getByTestId('use-pattern-count-G2')).toContainText('In G2, give row 1 one value per column');
    await expect(table(page).getByRole('columnheader', { name: '{owner}', exact: true })).toBeVisible();
  });

  test('takes a removed row and pasted rows back with Ctrl+Z, and keeps the focus in the table', async ({ page }) => {
    await usePattern(page, await newCase(page), FILE);
    await askedOnce(page);
    await field(page, 'item', 1).focus();
    await paste(page, 'item', 1, 'Brakes\tAnn\nSteering\tBo');
    const said = page.getByTestId('use-pattern-list-G2-said');
    await expect(said).toHaveText('2 rows pasted, from row 1');
    await expect(field(page, 'owner', 2)).toBeFocused();
    await page.keyboard.press('ControlOrMeta+z');
    await expect(table(page).getByRole('textbox')).toHaveCount(2);
    await expect(field(page, 'item', 1)).toHaveValue('');
    await expect(field(page, 'item', 1)).toBeFocused();
    await expect(said).toHaveText('Undone.');

    await paste(page, 'item', 1, 'Brakes\tAnn\nSteering\tBo');
    await table(page).getByRole('button', { name: 'Remove Row 2' }).click();
    await expect(field(page, 'item', 2)).toHaveValue('');
    await expect(field(page, 'item', 2)).toBeFocused();
    await page.keyboard.press('ControlOrMeta+z');
    await expect(field(page, 'item', 2)).toHaveValue('Steering');
    await expect(field(page, 'owner', 2)).toHaveValue('Bo');
    await expect(field(page, 'item', 2)).toBeFocused();

    // Shift+Enter goes back, from the first field nowhere.
    await page.keyboard.press('Shift+Enter');
    await expect(field(page, 'owner', 1)).toBeFocused();
    await page.keyboard.press('Shift+Enter');
    await page.keyboard.press('Shift+Enter');
    await expect(field(page, 'item', 1)).toBeFocused();
  });

  test('keeps the focus when the last row, after an empty one, is cleared', async ({ page }) => {
    await usePattern(page, await newCase(page), FILE);
    await askedOnce(page);
    await paste(page, 'item', 1, 'Brakes\tAnn\n\nSteering\t');
    await field(page, 'item', 3).focus();
    await page.keyboard.press('ControlOrMeta+a');
    await page.keyboard.press('Delete');
    await expect(table(page).getByRole('textbox')).toHaveCount(4);
    await expect(field(page, 'item', 2)).toBeFocused();
  });
});
