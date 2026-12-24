// A GSN Metamodel file (GF-1 of docs/roadmap/gsn-metamodel-files.md) opens
// read-only: drawn as its classes declare, the status bar says why, Save
// is unavailable with the reason, and an edit is not offered or made.

import { mkdirSync, readFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';
import { copies } from './recovery-copies';
import { wholeCase } from './wholeCase';

const SAMPLE = 'gsn-metamodel.xmi';
const SHOTS = 'test-results/gf1';
const SHOTS_1027 = 'test-results/1027';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');

async function opened(page: Page, language: string, sample: string = SAMPLE) {
  await page.setViewportSize({ width: 1280, height: 860 });
  await page.goto(`/?sample=${sample}&theme=light&lang=${language}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  // A case of several modules opens on them (#1304): these tests work in the whole case.
  await wholeCase(page, { ifModules: true });
}

const WORDS = {
  en: {
    readOnly: 'Read-only',
    readOnlyTip: 'Read-only: a GSN Metamodel file. It is drawn, checked and reviewed, and never changed or saved over.',
    importMenu: 'Import GSN Metamodel File…',
    file: 'File',
    save: 'Save',
    saveReason: 'This GSN Metamodel file is open read-only and cannot be saved.',
    explorer: 'Case Explorer',
    module: 'Braking argument',
    newModule: 'New Module…',
    renameModule: 'Rename Module…',
    renameCase: 'Rename Case…',
  },
  ja: {
    readOnly: '読み取り専用',
    readOnlyTip: '読み取り専用：GSN メタモデルのファイルです。図示・チェック・レビューはできますが、変更や上書き保存はしません。',
    file: 'ファイル',
    save: '保存',
    saveReason: 'この GSN メタモデルのファイルは読み取り専用で開いているため、保存できません。',
    importMenu: 'GSN メタモデルのファイルをインポート…',
    explorer: 'ケースエクスプローラー',
    module: 'Braking argument',
    newModule: '新しいモジュール…',
    renameModule: 'モジュール名を変更…',
    renameCase: 'ケース名を変更…',
  },
} as const;

for (const language of ['en', 'ja'] as const) {
  test(`a GSN Metamodel file opens read-only (${language})`, async ({ page }) => {
    const words = WORDS[language];
    await opened(page, language);
    const state = await hook(page);
    // Drawn as the gsn_ classes declare: an Assumption and a Justification
    // where SACM alone would draw two Goals.
    const kinds = Object.fromEntries(state.diagram!.diagram.nodes.map((node) => [node.id, node.kind]));
    expect(kinds).toMatchObject({ G1: 'goal', S1: 'strategy', A1: 'assumption', J1: 'justification', Sn1: 'solution' });
    // GM3: the GSN attributes by value, G2 undeveloped and S1 uninstantiated,
    // and C1, a Context with no SACM class, neutral with its line from G1.
    const decorators = (id: string) => state.diagram!.diagram.nodes.find((node) => node.id === id)!.decorators.map((decorator) => decorator.type);
    expect(decorators('G2')).toContain('undeveloped');
    expect(decorators('S1')).toContain('uninstantiated');
    expect(kinds.C1).toBe('neutral');
    expect(state.diagram!.diagram.edges.find((edge) => edge.relationship === 'r7')).toMatchObject({ from: 'G1', to: 'C1', kind: 'inContextOf' });
    await expect(page.getByTestId('read-only')).toHaveText(words.readOnly);
    // What it means is in its popup, not in the status bar, with the import
    // that makes an editable case of it (GF-2).
    await page.getByTestId('read-only').click();
    await expect(page.getByRole('dialog', { description: words.readOnlyTip })).toBeVisible();
    await expect(page.getByTestId('read-only-import')).toHaveText(words.importMenu);
    await page.keyboard.press('Escape');
    await expect(page.getByTestId('read-only-import')).toHaveCount(0);
    mkdirSync(SHOTS, { recursive: true });
    await page.screenshot({ path: `${SHOTS}/gsn-metamodel-${language}.png` });

    // Save is unavailable, and says why.
    await page.getByRole('menuitem', { name: words.file, exact: true }).click();
    const save = page.getByRole('menu', { name: words.file }).getByRole('menuitem', { name: words.save, exact: true });
    await expect(save).toHaveAttribute('aria-disabled', 'true');
    // The reason, then its shortcut.
    await expect(save).toHaveAccessibleDescription(new RegExp(`^${words.saveReason.replaceAll('.', '[.]')} `));
    await save.click({ force: true });
    await page.screenshot({ path: `${SHOTS}/gsn-metamodel-save-${language}.png` });
    // The first Escape closes the reason, the second the menu.
    await page.keyboard.press('Escape');
    await page.keyboard.press('Escape');
    await expect(page.getByRole('menu')).toHaveCount(0);

    // A right-click on a node offers nothing to add, only Select Line, which
    // changes nothing (#1291); and Delete removes nothing.
    const box = (await canvas(page).boundingBox())!;
    const bounds = state.diagram!.diagram.nodes.find((node) => node.id === 'G3')!.bounds;
    const view = (await hook(page)).viewport!;
    const at = {
      x: box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX,
      y: box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY,
    };
    await page.mouse.click(at.x, at.y, { button: 'right' });
    await expect(page.getByRole('menu').getByRole('menuitem')).toHaveCount(1);
    await page.keyboard.press('Escape');
    await expect(page.getByRole('menu')).toHaveCount(0);
    await page.mouse.click(at.x, at.y);
    await expect.poll(async () => (await hook(page)).selected).toBe('G3');
    // GM4: it is still reviewed. The details keep the Review section, whose
    // findings can be filed; nothing is proposed for it, and it says why.
    const review = page.getByTestId('element-review');
    await expect(review).toBeVisible();
    await expect(review.getByTestId('element-review-file')).not.toHaveAttribute('aria-disabled', 'true');
    await expect(review.getByTestId('element-review-propose')).toHaveAttribute('aria-disabled', 'true');
    await page.keyboard.press('Delete');
    // Ctrl+S is refused with the same reason, and nothing is downloaded.
    await page.keyboard.press('Control+s');
    await expect(page.getByTestId('status')).toContainText(words.saveReason);

    // The Case Explorer adds, renames and removes no module.
    await page.getByRole('tree', { name: words.explorer }).getByRole('treeitem', { name: words.module }).click({ button: 'right' });
    const menu = page.getByRole('menu');
    await expect(menu.getByRole('menuitem', { name: words.newModule, exact: true })).toHaveAttribute('aria-disabled', 'true');
    await expect(menu.getByRole('menuitem', { name: words.renameModule, exact: true })).toHaveAttribute('aria-disabled', 'true');
    await page.keyboard.press('Escape');
    // Nor is the case itself renamed (W93).
    await page.getByRole('tree', { name: words.explorer }).getByRole('treeitem').nth(1).click({ button: 'right' });
    await expect(menu.getByRole('menuitem', { name: words.renameCase, exact: true })).toHaveAttribute('aria-disabled', 'true');
    await page.keyboard.press('Escape');

    const after = await hook(page);
    expect(after.revision).toBe(1);
    expect(after.diagram!.diagram.nodes.some((node) => node.id === 'G3')).toBe(true);
  });
}

// GM3 on gsn-metamodel-attributes.xmi: the GSN attributes and the three
// classes with no SACM class, as drawn (a screenshot for the record).
test('the GSN attributes and the classes with no SACM class are drawn', async ({ page }) => {
  await opened(page, 'en', 'gsn-metamodel-attributes.xmi');
  const state = await hook(page);
  const nodes = state.diagram!.diagram.nodes;
  const node = (id: string) => nodes.find((each) => each.id === id)!;
  const decorators = (id: string) => node(id).decorators.map((decorator) => decorator.type);
  expect(decorators('G1')).toContain('public');
  expect(decorators('G3')).toContain('contract');
  expect(decorators('S2')).toContain('undeveloped');
  expect(decorators('Sn1')).toEqual(expect.arrayContaining(['public', 'uninstantiated']));
  for (const id of ['C1', 'Ch1', 'AC1', 'AA1']) expect(node(id).kind, id).toBe('neutral');
  const edges = state.diagram!.diagram.edges;
  const edge = (id: string) => edges.find((each) => each.relationship === id)!;
  expect(edge('r1')).toMatchObject({ from: 'G1', to: 'Ch1' });
  expect(edge('r2').multiplicity?.kind).toBe('optional');
  expect(edge('r4').multiplicity?.kind).toBe('many');
  mkdirSync(SHOTS, { recursive: true });
  await page.screenshot({ path: `${SHOTS}/gsn-metamodel-attributes.png` });
});

// GM4: a read-only file is reviewed. With an agent reached, a node's menu
// asks it to review or challenge, and offers nothing that changes the file.
test('a node of a read-only file asks an agent to review it, and nothing else', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await page.setViewportSize({ width: 1280, height: 860 });
  await page.goto(`/?sample=${SAMPLE}&theme=light&lang=en&agents=fake`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  const rightClick = async (id: string) => {
    const state = await hook(page);
    const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
    const box = (await canvas(page).boundingBox())!;
    const view = state.viewport!;
    await page.mouse.click(
      box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX,
      box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY,
      { button: 'right' },
    );
  };
  await rightClick('G3');
  const menu = page.getByRole('menu');
  // Select Line changes nothing, so a read-only file offers it too (#1291).
  await expect(menu.getByRole('menuitem')).toHaveText([/^Select Line/, 'Ask an agent to review…', 'Ask an agent to challenge…']);
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
  await page.screenshot({ path: `${SHOTS}/gsn-metamodel-review-menu.png` });
  await menu.getByRole('menuitem', { name: 'Ask an agent to review…' }).click();
  await expect(page.getByTestId('ask-review-ask')).toBeVisible();
  await page.keyboard.press('Escape');
  // A neutral node, a Context of the file, is not asked about: its menu
  // has Select Line alone (#1291).
  await rightClick('C1');
  await expect(page.getByRole('menu').getByRole('menuitem')).toHaveText([/^Select Line/]);
  await page.keyboard.press('Escape');
  expect((await hook(page))?.revision).toBe(1);
});

// #972: the Glossary and the Evidence register of a read-only file offer
// no edit. Adding and removing are unavailable with the reason, as Save and
// the Case Explorer's commands are; a term or a category shows its values,
// as Element Properties shows a node; a row of evidence has no location to
// edit. The file is given a glossary, which the sample has not.
const GLOSSARY = `  <terminologyPackage xmi:id="tp1">
    <name content="Terms"/>
    <terminologyElement xsi:type="sacm:Category" xmi:id="cat1"><name content="Scope"/></terminologyElement>
    <terminologyElement xsi:type="sacm:Term" xmi:id="term1" value="ODD" category="cat1" externalReference="ISO 34503:2023">
      <name content="Operational design domain"/>
      <description><content><value lang="en" content="The conditions under which the system is designed to operate."/></content></description>
    </terminologyElement>
  </terminologyPackage>
`;
const SHOTS_972 = 'test-results/972';
const EDIT_126 = /This GSN Metamodel file is open read-only\. Nothing in it is changed\./;

// #1291: with no agent reached, a node with nothing to open still offers
// Select Line, which changes nothing: from the pointer and from the keyboard.
test('a node of a read-only file with nothing to open or ask offers Select Line', async ({ page }) => {
  await opened(page, 'en');
  const state = await hook(page);
  const g3 = state.diagram!.diagram.nodes.find((node) => node.id === 'G3')!;
  expect(g3.links, 'setup').toEqual([]);
  const line = state.diagram!.diagram.edges.find((edge) => edge.to === 'G3')!;
  const box = (await canvas(page).boundingBox())!;
  const view = state.viewport!;
  await page.mouse.click(box.x + (g3.bounds.x + g3.bounds.width / 2) * view.scale + view.offsetX, box.y + (g3.bounds.y + g3.bounds.height / 2) * view.scale + view.offsetY, {
    button: 'right',
  });
  const menu = page.getByRole('menu');
  await expect(menu.getByRole('menuitem')).toHaveText([/^Select Line/]);
  await page.keyboard.press('Escape');
  await expect(menu).toHaveCount(0);
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('Shift+F10');
  await menu.getByRole('menuitem', { name: 'Select Line' }).click();
  await expect.poll(async () => (await hook(page)).selected).toBe(`${line.relationship} ${line.from} G3`);
});

test('the Glossary and the Evidence register of a read-only file offer no edit', async ({ page }) => {
  await openedAs(page, SAMPLE, (text) => text.replace('  <argumentPackage xsi:type="gsn_:Module"', `${GLOSSARY}  <argumentPackage xsi:type="gsn_:Module"`));
  await expect(page.getByTestId('read-only')).toHaveText('Read-only');
  await wholeCase(page, { ifModules: true });
  mkdirSync(SHOTS_972, { recursive: true });

  await page.getByRole('button', { name: 'Glossary', exact: true }).click();
  const glossary = page.getByTestId('glossary-panel');
  await expect(glossary).toBeVisible();
  const unavailable = async (testId: string) => {
    await expect(glossary.getByTestId(testId)).toHaveAttribute('aria-disabled', 'true');
    await expect(glossary.getByTestId(testId)).toHaveAccessibleDescription(EDIT_126);
  };
  await unavailable('glossary-add');
  await glossary.getByTestId('glossary-list').getByRole('treeitem', { name: /^ODD/ }).click();
  await unavailable('glossary-remove');
  // Its values, nothing to type in or choose.
  const detail = glossary.getByTestId('glossary-detail');
  await expect(detail.getByTestId('glossary-name')).toHaveText('Operational design domain');
  await expect(detail.getByTestId('glossary-text')).toHaveText('ODD');
  await expect(detail.getByTestId('glossary-definition')).toHaveText('The conditions under which the system is designed to operate.');
  await expect(detail.getByTestId('glossary-source')).toHaveText('ISO 34503:2023');
  await expect(detail.getByTestId('glossary-term-categories')).toHaveText('Scope');
  await expect(detail.locator('input, textarea')).toHaveCount(0);
  await expect(detail.getByTestId('glossary-categories-menu')).toHaveCount(0);
  // Delete on the list removes nothing.
  await glossary.getByTestId('glossary-list').getByRole('treeitem', { name: /^ODD/ }).press('Delete');
  await page.screenshot({ path: `${SHOTS_972}/glossary-read-only.png` });
  // A category likewise, reached from the term: nothing to change, but it opens.
  await detail.getByTestId('glossary-term-categories').getByRole('button', { name: 'Scope' }).click();
  await expect(glossary.getByRole('radio', { name: 'Categories' })).toBeChecked();
  await expect(glossary.getByTestId('glossary-list').getByRole('treeitem', { name: /^Scope/ })).toHaveAttribute('aria-selected', 'true');
  await unavailable('glossary-add');
  await unavailable('glossary-remove');
  await expect(detail.getByTestId('glossary-category-name')).toHaveText('Scope');
  await expect(detail.locator('input, textarea')).toHaveCount(0);
  await page.screenshot({ path: `${SHOTS_972}/glossary-categories-read-only.png` });

  // The Evidence register: Enter on a row edits no location, and nothing says it does.
  await page.getByRole('tab', { name: 'Evidence', exact: true }).click();
  const register = page.getByRole('grid', { name: 'Evidence' });
  await expect(register.locator('tbody tr[data-id="Sn1"]')).toBeVisible();
  await expect(register).not.toHaveAccessibleDescription(/Enter edits the location/);
  await register.locator('tbody tr[data-id="Sn1"]').click();
  await expect.poll(async () => (await hook(page)).selected).toBe('Sn1');
  await page.keyboard.press('Enter');
  await expect(page.getByTestId('element-location')).toHaveCount(0);
  await page.screenshot({ path: `${SHOTS_972}/evidence-read-only.png` });
  expect((await hook(page))?.revision).toBe(1);
});

/** The fixture `sample`, changed by `change`, opened from its bytes as a file is chosen. */
async function openedAs(page: Page, sample: string, change: (text: string) => string) {
  const text = readFileSync(`../testdata/sacm/${sample}`, 'utf8');
  const changed = change(text);
  expect(changed, 'setup').not.toBe(text);
  await page.setViewportSize({ width: 1280, height: 860 });
  await page.goto('/?theme=light&lang=en');
  await page.getByTestId('open-file').setInputFiles({ name: sample, mimeType: 'application/xml', buffer: Buffer.from(changed) });
  await expect.poll(async () => (await page.evaluate(() => window.__assuranceForge))?.revision ?? null).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

// #1027 (1): a line left as read, in GSN's direction, with two sources has
// two conclusions. Its SACM relationship tells both as its target, and the
// premise alone as its source: never the second conclusion as a premise.
test('a line left as read with two conclusions tells both as targets', async ({ page }) => {
  await openedAs(page, 'gsn-metamodel-attributes.xmi', (text) =>
    text.replace('xmi:id="r7" assertionDeclaration="asserted" source="G1"', 'xmi:id="r7" assertionDeclaration="asserted" source="G1 G2"'),
  );
  const state = await hook(page);
  const edge = state.diagram!.diagram.edges.find((each) => each.relationship === 'r7' && each.from === 'G2')!;
  expect(edge).toMatchObject({ from: 'G2', to: 'AC1' });
  const box = (await canvas(page).boundingBox())!;
  const view = state.viewport!;
  const [a, b] = edge.points;
  await page.mouse.click(box.x + ((a.x + b.x) / 2) * view.scale + view.offsetX, box.y + ((a.y + b.y) / 2) * view.scale + view.offsetY);
  await expect.poll(async () => (await hook(page)).selected).toBe('r7 G2 AC1');
  await page.getByRole('button', { name: 'SACM relationship', exact: true }).click();
  const relationship = page.getByTestId('sacm-relationship');
  await expect(relationship).toBeVisible();
  const row = (label: string) => relationship.locator('.datum-property-row').filter({ has: page.getByRole('term').filter({ hasText: new RegExp(`^${label}$`) }) }).locator('dd');
  await expect(row('Target')).toHaveText('G1, G2');
  await expect(row('Sources')).toHaveText('AC1');
  mkdirSync(SHOTS_1027, { recursive: true });
  await page.screenshot({ path: `${SHOTS_1027}/two-conclusions.png` });
});

// #1027 (4): Save on a read-only file is refused at once, with the reason:
// the browser does not first ask about the files it cites, since nothing is
// saved.
test('a read-only file that cites other files is refused at once on Save', async ({ page }) => {
  // An away goal citing a goal of another file, which the browser would name before a save (SF8).
  await openedAs(page, SAMPLE, (text) =>
    text.replace(
      '    <argumentElement xsi:type="gsn_:Context" xmi:id="C1">',
      '    <argumentElement xsi:type="gsn_:AwayGoal" xmi:id="AG1" assertionDeclaration="asserted" isCitation="true"><name content="AG1"/><citedElement href="column.xmi#G9"/></argumentElement>\n    <argumentElement xsi:type="gsn_:Context" xmi:id="C1">',
    ),
  );
  await expect(page.getByTestId('read-only')).toHaveText('Read-only');
  await expect(page.getByTestId('linked-status')).toBeVisible();
  await page.keyboard.press('Control+s');
  await expect(page.getByTestId('status')).toContainText(WORDS.en.saveReason);
  await expect(page.getByRole('dialog', { name: 'Files this file cites' })).toHaveCount(0);
  mkdirSync(SHOTS_1027, { recursive: true });
  await page.screenshot({ path: `${SHOTS_1027}/read-only-save-linked.png` });
  expect((await hook(page))?.revision).toBe(1);
});

// #1027 (2): the copy a read-only file's review left holds that review
// alone. Found for an editable file of the same name, it is offered,
// saying the review is of another file, and restored with the file
// unchanged: it is not set aside as SACM a strict read refuses.
test('a read-only file’s review is offered to an editable file of its name, saying so', async ({ page, context }) => {
  const name = 'case.sacm.xmi';
  const openAs = async (on: Page, sample: string) => {
    await on.setViewportSize({ width: 1280, height: 900 });
    await on.goto('/?theme=light&lang=en');
    await on.getByTestId('open-file').setInputFiles({ name, mimeType: 'application/xml', buffer: readFileSync(`../testdata/sacm/${sample}`) });
  };
  await openAs(page, SAMPLE);
  await expect.poll(async () => (await page.evaluate(() => window.__assuranceForge))?.revision ?? null).toBe(1);
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /\bG3( ?[,、]|$)/ }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
  await page.getByTestId('element-review').getByRole('group', { name: 'By hand' }).getByRole('button', { name: 'New finding…' }).click();
  await page.getByTestId('finding-search').fill('CL.1');
  await page.getByRole('dialog').getByRole('radio', { name: /^CL\.1 / }).check({ force: true });
  await page.getByTestId('finding-problem').fill('Vague.');
  await page.getByTestId('finding-file').click();
  await expect.poll(() => copies(page)).toEqual([name]);
  // The page ends as a crash ends it.
  await page.close({ runBeforeUnload: false });

  const again = await context.newPage();
  await openAs(again, 'sacm_example_core_argument.sacm.xmi');
  const offer = again.getByRole('alertdialog');
  await expect(offer).toBeVisible();
  await expect(again.getByTestId('recovery-other-review')).toContainText('The review was made of another file of this name.');
  await expect(again.getByTestId('recovery-base-changed')).toHaveCount(0);
  mkdirSync(SHOTS_1027, { recursive: true });
  await again.screenshot({ path: `${SHOTS_1027}/other-file-review.png` });
  await again.getByTestId('recovery-restore').click();
  await expect(offer).toBeHidden();
  await expect(again.getByTestId('status')).not.toContainText('AF-RECOVER');
  const state = await hook(again);
  expect(state.revision).toBe(1);
  await expect(again.getByTestId('modified')).toHaveCount(0);
  await expect(again.getByTestId('read-only')).toHaveCount(0);
});

const SHOTS_GF2 = 'test-results/gf2';

// GF-2: File ▸ Import GSN Metamodel File… lists the file's choice and away
// context as each is carried, with nothing to decide; Import downloads the
// SACM 2.3 case and opens it in place of the file, editable.
test('a GSN Metamodel file is imported as a case, downloaded and opened in its place', async ({ page }) => {
  await opened(page, 'en', 'gsn-metamodel-import.xmi');
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name: 'Import GSN Metamodel File…', exact: true }).click();
  const dialog = page.getByRole('dialog', { name: 'Import gsn-metamodel-import.xmi' });
  await expect(dialog).toBeVisible();
  const items = dialog.getByTestId('import-item');
  await expect(items).toHaveCount(2);
  await expect(dialog.locator('[data-testid="import-item"][data-id="Ch1"] [data-testid="import-carried"]')).toHaveText('Becomes the editor’s own choice.');
  await expect(dialog.locator('[data-testid="import-item"][data-id="AC1"] [data-testid="import-carried"]')).toHaveText('Cites C2, drawn with C2’s identifier and text.');
  // Import is the action, and has the focus.
  await expect(dialog.getByTestId('import-confirm')).toBeFocused();
  mkdirSync(SHOTS_GF2, { recursive: true });
  await page.screenshot({ path: `${SHOTS_GF2}/import-dialog.png` });
  const downloading = page.waitForEvent('download');
  await page.keyboard.press('Enter');
  const download = await downloading;
  expect(download.suggestedFilename()).toBe('gsn-metamodel-import.sacm');
  const text = readFileSync(await download.path(), 'utf8');
  expect(text).toContain('ArgumentReasoning');
  expect(text).not.toContain('gsn_:');
  await expect(dialog).toHaveCount(0);
  await expect(page.getByTestId('status')).toContainText('Imported gsn-metamodel-import.xmi as gsn-metamodel-import.sacm (downloaded)');
  await expect(page.getByTestId('read-only')).toHaveCount(0);
  // The focus goes to the diagram, where the case now is (WCAG 2.4.3).
  await expect(page.locator('.af-canvas-host')).toBeFocused();
  // It opens on its modules (#1304): its nodes in the whole case.
  await wholeCase(page, { ifModules: true });
  const state = await hook(page);
  const kinds = Object.fromEntries(state.diagram!.diagram.nodes.map((node) => [node.id, node.kind]));
  // The Context drawn as one (W5), the choice as the editor's (PT10).
  expect(kinds).toMatchObject({ C1: 'context', Ch1: 'choice', S1: 'strategy' });
  await page.screenshot({ path: `${SHOTS_GF2}/imported.png` });
});

// GF-2: offered from the read-only status's popup; with nothing to list,
// the dialog is skipped and the case is downloaded at once.
test('a file with nothing to list is imported from the read-only popup without a dialog', async ({ page }) => {
  await opened(page, 'en');
  await page.getByTestId('read-only').click();
  const downloading = page.waitForEvent('download');
  await page.getByTestId('read-only-import').click();
  const download = await downloading;
  expect(download.suggestedFilename()).toBe('gsn-metamodel.sacm');
  // A Solution's support, as the editor writes it (E3).
  expect(readFileSync(await download.path(), 'utf8')).toContain('AssertedEvidence');
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await expect(page.getByTestId('status')).toContainText('Imported gsn-metamodel.xmi as gsn-metamodel.sacm (downloaded)');
  await expect(page.getByTestId('read-only')).toHaveCount(0);
});

// GF-2: an attribute GSN does not give its element refuses the file, named in
// a table; nothing is downloaded and the file stays open read-only.
test('a file the import refuses says why, a row each, and stays open', async ({ page }) => {
  await page.route('**/gsn-metamodel-attributes.xmi', async (route) => {
    const response = await route.fetch();
    await route.fulfill({ response, body: (await response.text()).replace('xmi:id="S2"', 'xmi:id="S2" isPublic="true"') });
  });
  await opened(page, 'en', 'gsn-metamodel-attributes.xmi');
  let downloads = 0;
  page.on('download', () => (downloads += 1));
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name: 'Import GSN Metamodel File…', exact: true }).click();
  const dialog = page.getByRole('dialog', { name: 'Cannot import gsn-metamodel-attributes.xmi' });
  await expect(dialog).toBeVisible();
  const table = dialog.getByRole('grid', { name: 'Why the file is not imported' });
  await expect(table.getByRole('row').filter({ hasText: 'AF-IMPORT-002' })).toContainText('S2');
  await expect(dialog.getByTestId('import-confirm')).toHaveCount(0);
  // The element's link stands on the line of its reason and its code (#1638).
  const middles = await table
    .getByRole('row')
    .filter({ hasText: 'AF-IMPORT-002' })
    .evaluate((row) =>
      [...row.querySelectorAll('.datum-table-cell-text')].map((cell) => {
        const text = document.createTreeWalker(cell, NodeFilter.SHOW_TEXT).nextNode()!;
        const range = document.createRange();
        range.selectNodeContents(text);
        const line = range.getClientRects()[0]!;
        return line.top + line.height / 2;
      }),
    );
  expect(middles).toHaveLength(3);
  expect(Math.max(...middles) - Math.min(...middles)).toBeLessThanOrEqual(1.5);
  mkdirSync(SHOTS_GF2, { recursive: true });
  await page.screenshot({ path: `${SHOTS_GF2}/import-refused.png` });
  // Enter on a row shows its element in the diagram.
  await table.getByRole('row').filter({ hasText: 'AF-IMPORT-002' }).click();
  await page.keyboard.press('Enter');
  await expect(dialog).toHaveCount(0);
  await expect.poll(async () => (await hook(page)).selected).toBe('S2');
  await expect(page.locator('.af-canvas-host')).toBeFocused();
  await expect(page.getByTestId('read-only')).toBeVisible();
  expect(downloads).toBe(0);
});

// GF-2: with no GSN Metamodel file open, the command is unavailable and says why.
test('the import is unavailable for a SACM case, and says why', async ({ page }) => {
  await opened(page, 'en', 'sacm_example_core_argument.sacm.xmi');
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  const item = page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name: 'Import GSN Metamodel File…', exact: true });
  await expect(item).toHaveAttribute('aria-disabled', 'true');
  await expect(item).toHaveAccessibleDescription('Only a GSN Metamodel file, open read-only, is imported.');
});

// GF-2: what the file itself refuses once the case is being made (here an
// away context citing nothing it can carry, AF-IMPORT-004) refuses it at
// every press: the dialog then offers Close alone, and nothing is downloaded.
test('a refusal found making the case offers Close alone', async ({ page }) => {
  await openedAs(page, 'gsn-metamodel-import.xmi', (text) => text.replace(' isCitation="true" citedElement="C2"', ''));
  let downloads = 0;
  page.on('download', () => (downloads += 1));
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name: 'Import GSN Metamodel File…', exact: true }).click();
  await page.getByRole('dialog', { name: 'Import gsn-metamodel-import.xmi' }).getByTestId('import-confirm').click();
  const refused = page.getByRole('dialog', { name: 'Cannot import gsn-metamodel-import.xmi' });
  await expect(refused).toBeVisible();
  await expect(refused.getByRole('grid').getByRole('row').filter({ hasText: 'AF-IMPORT-004' })).toContainText('AC1');
  await expect(refused.getByTestId('import-confirm')).toHaveCount(0);
  await expect(refused.getByTestId('import-close')).toBeVisible();
  await expect(page.getByTestId('read-only')).toBeVisible();
  expect(downloads).toBe(0);
});
