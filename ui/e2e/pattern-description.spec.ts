// A pattern's description (pattern templates plan, T2: TP4, TP19; R33, W77
// and W78 of the mapping record). Pattern Properties, beside Element
// Properties in a pattern file, shows and sets each topic GSN v3 §1:3.4
// names; Element Properties sets an element's own participant text. Each
// is kept by Save and read again on opening. A case shows none of it.

import { readFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';
import type { PatternTopic } from '../src/core/Core';
import { toggletipSaid } from './patterns';

const PATTERN = 'pattern.sacm.xmi';
const PATTERN_FILE = 'pattern-file.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const topic = (page: Page, name: PatternTopic) => page.getByTestId(`pattern-topic-${name}`);
const participant = (page: Page) => page.getByTestId('element-participant');
// The second language's fields, in place of the English while the switch is on it (#1570): Japanese, in a file that holds it.
const topicJa = (page: Page, name: PatternTopic) => page.getByTestId(`pattern-topic-${name}-second`);
const participantJa = (page: Page) => page.getByTestId('element-participant-second');

async function opened(page: Page, sample: string, query = '') {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto(`/?sample=${sample}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** `text`, as `name`, opened from the file chooser on a fresh page. */
async function openText(page: Page, name: string, text: string, query = '') {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto(query ? `/?${query}` : '/');
  await page.getByTestId('open-file').setInputFiles({ name, mimeType: 'application/xml', buffer: Buffer.from(text) });
  await expect.poll(async () => (await hook(page))?.revision ?? null).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

async function select(page: Page, id: string) {
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const rect = state.diagram!.diagram.nodes.find((node) => node.id === id)!.shape.rect;
  const view = state.viewport!;
  await page.mouse.click(box.x + (rect.x + rect.width / 2) * view.scale + view.offsetX, box.y + (rect.y + rect.height / 2) * view.scale + view.offsetY);
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
}

/** Types `text` into a field and applies it as the user does: Enter for a line, Ctrl+Enter (⌘Enter) for prose. */
async function apply(page: Page, field: ReturnType<Page['getByTestId']>, text: string, multiline: boolean) {
  const before = (await hook(page)).revision!;
  await field.fill(text);
  await field.press(multiline ? 'ControlOrMeta+Enter' : 'Enter');
  await expect.poll(async () => (await hook(page))?.revision).toBe(before + 1);
}

/** What File ▸ Save downloads, its menu worded as `words` says. */
async function saved(page: Page, words = { file: 'File', save: 'Save' }) {
  const [download] = await Promise.all([
    page.waitForEvent('download'),
    (async () => {
      await page.getByRole('menuitem', { name: words.file, exact: true }).click();
      await page.getByRole('menu', { name: words.file }).getByRole('menuitem', { name: words.save, exact: true }).click();
    })(),
  ]);
  return readFileSync((await download.path())!, 'utf8');
}

const viewMenu = (page: Page) => page.getByRole('menuitem', { name: 'View', exact: true });
async function panelsListed(page: Page) {
  await viewMenu(page).click();
  const names = await page.getByRole('menu', { name: 'View' }).getByRole('group', { name: 'Panels' }).getByRole('menuitemcheckbox').allTextContents();
  await page.keyboard.press('Escape');
  await expect(page.getByRole('menu')).toHaveCount(0);
  return names;
}

/** A text for each topic, a line for the first four and prose for the rest. */
const WRITTEN: [PatternTopic, string, boolean][] = [
  ['name', 'Argument over each shell command', false],
  ['identifier', 'shell-commands', false],
  ['version', '2.0', false],
  ['alias', 'Per-command argument', false],
  ['intent', 'Argue each shell command safe, one branch each.', true],
  ['motivation', 'Ninety-nine commands are too many to argue one by one.', true],
  ['participants', 'G1, the shell; G2, one claim per command; C1, the list.', true],
  ['collaboration', 'C1 bounds G2; S1 joins them.', true],
  ['applicability', 'A shell whose commands are listed.', true],
  ['consequences', 'Each command needs its own evidence.', true],
  ['implementation', 'Generate G2 from the command list.', true],
  ['examples', 'The desktop shell of Assurance Forge.', true],
  ['knownUses', 'Assurance Forge 0.4.', true],
  ['relatedPatterns', 'Argument over each hazard.', true],
];

test('Pattern Properties shows the fixture’s description, sets every topic, and Save keeps each, with a participant text', async ({ page }) => {
  await opened(page, PATTERN_FILE);
  // Beside Element Properties, listed in View ▸ Panels.
  expect(await panelsListed(page)).toContain('Pattern Properties');
  await page.getByRole('tab', { name: 'Pattern', exact: true }).click();
  await expect(page.getByTestId('pattern-properties')).toBeVisible();
  await expect(topic(page, 'name')).toHaveValue('Argument over each command');
  await expect(topic(page, 'identifier')).toHaveValue('argument-over-each-command');
  // Read whole, not cut off at the field's end (#1610, #1612).
  for (const each of ['name', 'identifier'] as const) expect(await topic(page, each).evaluate((field) => field.scrollWidth <= field.clientWidth), each).toBe(true);
  // Its label is nearer to it than to the field above.
  const [above, label, field] = await Promise.all([topic(page, 'name'), page.getByTestId('pattern-properties').getByText('Identifier', { exact: true }), topic(page, 'identifier')].map(async (each) => (await each.boundingBox())!));
  expect(label!.y - (above!.y + above!.height)).toBeGreaterThan(2 * (field!.y - (label!.y + label!.height)));
  await expect(topic(page, 'version')).toHaveValue('1.0');
  await expect(topic(page, 'intent')).toHaveValue('Argue that each command of a shell is safe by one branch per command.');
  await expect(topic(page, 'applicability')).toHaveValue('A shell whose commands are listed, each with the arguments it accepts.');
  await expect(topic(page, 'motivation')).toHaveValue('');
  // What a topic is, behind its (?), not standing beside it.
  const tip = page.getByTestId('pattern-topic-consequences-tip');
  await tip.getByRole('button', { name: 'About Consequences' }).click();
  await expect(await toggletipSaid(tip)).toHaveText('What work remains once the pattern is applied (GSN §1:3.4.9).');
  await page.keyboard.press('Escape');

  for (const [name, text, multiline] of WRITTEN) await apply(page, topic(page, name), text, multiline);
  await expect(status(page)).toHaveText('Related patterns changed.');
  // The identifier and version are the pattern's, shown in the window.
  await expect(page.getByTestId('pattern-mode')).toHaveText('Pattern shell-commands 2.0');
  // Each is one undo step.
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect(topic(page, 'relatedPatterns')).toHaveValue('');
  await page.keyboard.press('ControlOrMeta+Shift+z');
  await expect(topic(page, 'relatedPatterns')).toHaveValue('Argument over each hazard.');

  // G2's own participant text, in Element Properties.
  await select(page, 'G2');
  await page.getByRole('tab', { name: 'Element', exact: true }).click();
  await expect(participant(page)).toHaveValue('The claim made once for each command C1 lists.');
  await apply(page, participant(page), 'One claim per command C1 lists.', true);
  await expect(status(page)).toHaveText('Participant description changed.');
  // A node with none: empty, and set.
  await select(page, 'C2');
  await expect(participant(page)).toHaveValue('');
  await apply(page, participant(page), 'The threat entry of the command.', true);

  const text = await saved(page);
  expect(text).toContain('assuranceForge.pattern.knownUses');
  expect(text).toContain('assuranceForge.pattern.participant');

  // Opened again, every text is as it was set.
  await openText(page, PATTERN_FILE, text);
  await page.getByRole('tab', { name: 'Pattern', exact: true }).click();
  for (const [name, written] of WRITTEN) await expect(topic(page, name)).toHaveValue(written);
  await select(page, 'G2');
  await page.getByRole('tab', { name: 'Element', exact: true }).click();
  await expect(participant(page)).toHaveValue('One claim per command C1 lists.');
  await select(page, 'C2');
  await expect(participant(page)).toHaveValue('The threat entry of the command.');
});

test('in Japanese the description reads in Japanese, and a Japanese edit keeps the English', async ({ page }) => {
  await opened(page, PATTERN_FILE, '&lang=ja');
  await page.getByRole('tab', { name: 'パターン', exact: true }).click();
  await expect(topicJa(page, 'intent')).toHaveValue('シェルの各コマンドが安全であることを、コマンドごとに 1 つの枝で論証する。');
  await apply(page, topicJa(page, 'intent'), 'コマンドごとに枝を 1 つ立てて論証する。', true);
  await expect(status(page)).toHaveText('意図を変更しました。');
  await apply(page, topicJa(page, 'applicability'), 'コマンドが一覧にあるシェル。', true);
  await select(page, 'G2');
  await page.getByRole('tab', { name: '要素', exact: true }).click();
  await expect(participantJa(page)).toHaveValue('C1 が挙げるコマンドごとに 1 度ずつ立てる主張。');
  await apply(page, participantJa(page), 'コマンドごとの主張。', true);
  const text = await saved(page, { file: 'ファイル', save: '保存' });

  // In Japanese, the Japanese set; in English, the English the file had.
  await openText(page, PATTERN_FILE, text, 'lang=ja');
  await page.getByRole('tab', { name: 'パターン', exact: true }).click();
  await expect(topicJa(page, 'intent')).toHaveValue('コマンドごとに枝を 1 つ立てて論証する。');
  await expect(topicJa(page, 'applicability')).toHaveValue('コマンドが一覧にあるシェル。');
  await openText(page, PATTERN_FILE, text);
  await page.getByRole('tab', { name: 'Pattern', exact: true }).click();
  await expect(topic(page, 'intent')).toHaveValue('Argue that each command of a shell is safe by one branch per command.');
  await expect(topic(page, 'applicability')).toHaveValue('A shell whose commands are listed, each with the arguments it accepts.');
  await select(page, 'G2');
  await page.getByRole('tab', { name: 'Element', exact: true }).click();
  await expect(participant(page)).toHaveValue('The claim made once for each command C1 lists.');
});

test('a case shows no Pattern Properties, lists none in View ▸ Panels, and has no participant field', async ({ page }) => {
  // The pattern first, its Pattern Properties chosen: the case then shows Element Properties.
  await opened(page, PATTERN_FILE);
  await page.getByRole('tab', { name: 'Pattern', exact: true }).click();
  await expect(page.getByTestId('pattern-properties')).toBeVisible();

  await opened(page, PATTERN);
  await expect(page.getByTestId('pattern-mode')).toHaveCount(0);
  await expect(page.getByRole('tab', { name: 'Pattern', exact: true })).toHaveCount(0);
  await expect(page.getByTestId('pattern-properties')).toHaveCount(0);
  expect(await panelsListed(page)).not.toContain('Pattern Properties');
  await select(page, 'G2');
  await expect(page.getByTestId('element-properties')).toBeVisible();
  await expect(participant(page)).toHaveCount(0);
  await expect(page.getByTestId('element-participant-case')).toHaveCount(0);

  // The fixture made a case: a participant text it holds is shown, not edited.
  const fixture = readFileSync(`../testdata/sacm/${PATTERN_FILE}`, 'utf8');
  const root = 'xmi:id="pattern_commands" isAbstract="true"';
  expect(fixture).toContain(root);
  await openText(page, 'case.sacm.xmi', fixture.replace(root, 'xmi:id="pattern_commands"'));
  await expect(page.getByRole('tab', { name: 'Pattern', exact: true })).toHaveCount(0);
  await select(page, 'G2');
  await expect(participant(page)).toHaveCount(0);
  const shown = page.getByTestId('element-participant-case');
  await expect(shown).toContainText('The claim made once for each command C1 lists.');
  await shown.getByRole('button', { name: 'About Participant description' }).click();
  await expect(await toggletipSaid(page.getByTestId('element-participant-tip'))).toHaveText('What this element is in the pattern (GSN §1:3.4.6).');
  await page.keyboard.press('Escape');

  // A case in English alone shows its participant text as one value, which keeps its language (#1190).
  const english = fixture.replace(root, 'xmi:id="pattern_commands"').replace(/<value lang="ja" content="[^"]*" \/>/g, '');
  expect(english).not.toContain('lang="ja"');
  await openText(page, 'english.sacm.xmi', english);
  await select(page, 'G2');
  await expect(page.getByTestId('element-participant-case').locator('p[lang="en"]')).toHaveText('The claim made once for each command C1 lists.');
});
