// A GSN Metamodel file (GF-1 of docs/roadmap/gsn-metamodel-files.md) opens
// read-only: drawn as its classes declare, the status bar says why, Save
// is unavailable with the reason, and an edit is not offered or made.

import { mkdirSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';

const SAMPLE = 'gsn-metamodel.xmi';
const SHOTS = 'test-results/gf1';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');

async function opened(page: Page, language: string, sample: string = SAMPLE) {
  await page.setViewportSize({ width: 1280, height: 860 });
  await page.goto(`/?sample=${sample}&theme=light&lang=${language}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

const WORDS = {
  en: {
    readOnly: 'Read-only',
    readOnlyTip: 'Read-only: a GSN Metamodel file. It is drawn, checked and reviewed, and never changed or saved over.',
    file: 'File',
    save: 'Save',
    saveReason: 'This GSN Metamodel file is open read-only and cannot be saved.',
    explorer: 'Case Explorer',
    module: 'Braking argument',
    newModule: 'New Module…',
    renameModule: 'Rename Module…',
  },
  ja: {
    readOnly: '読み取り専用',
    readOnlyTip: '読み取り専用：GSN メタモデルのファイルです。図示・チェック・レビューはできますが、変更や上書き保存はしません。',
    file: 'ファイル',
    save: '保存',
    saveReason: 'この GSN メタモデルのファイルは読み取り専用で開いているため、保存できません。',
    explorer: 'ケースエクスプローラー',
    module: 'Braking argument',
    newModule: '新しいモジュール…',
    renameModule: 'モジュール名を変更…',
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
    // What it means is behind its (?), not in the status bar.
    await page.getByTestId('read-only-tip').getByRole('button').click();
    await expect(page.getByText(words.readOnlyTip)).toBeVisible();
    await page.keyboard.press('Escape');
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

    // A right-click on a node offers nothing to add, and Delete removes nothing.
    const box = (await canvas(page).boundingBox())!;
    const bounds = state.diagram!.diagram.nodes.find((node) => node.id === 'G3')!.bounds;
    const view = (await hook(page)).viewport!;
    const at = {
      x: box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX,
      y: box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY,
    };
    await page.mouse.click(at.x, at.y, { button: 'right' });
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
  await expect(menu.getByRole('menuitem')).toHaveText(['Ask an agent to review…', 'Ask an agent to challenge…']);
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
  await page.screenshot({ path: `${SHOTS}/gsn-metamodel-review-menu.png` });
  await menu.getByRole('menuitem', { name: 'Ask an agent to review…' }).click();
  await expect(page.getByTestId('ask-review-ask')).toBeVisible();
  await page.keyboard.press('Escape');
  // A neutral node, a Context of the file, opens none.
  await rightClick('C1');
  await expect(page.getByRole('menu')).toHaveCount(0);
  expect((await hook(page)).revision).toBe(1);
});
