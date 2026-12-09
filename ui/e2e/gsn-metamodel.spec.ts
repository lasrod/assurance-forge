// A GSN Metamodel file (GF-1 of docs/roadmap/gsn-metamodel-files.md) opens
// read-only: drawn as its classes declare, the status bar says why, Save
// is unavailable with the reason, and an edit is not offered or made.

import { mkdirSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';

const SAMPLE = 'gsn-metamodel.xmi';
const SHOTS = 'test-results/gf1';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');

async function opened(page: Page, language: string) {
  await page.setViewportSize({ width: 1280, height: 860 });
  await page.goto(`/?sample=${SAMPLE}&theme=light&lang=${language}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

const WORDS = {
  en: {
    readOnly: 'Read-only',
    readOnlyTip: 'Read-only: a GSN Metamodel file. It is drawn, checked and reviewed, and never changed or saved over.',
    file: 'File',
    save: 'Save',
    saveReason: 'This GSN Metamodel file is open read-only. It is never saved over.',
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
    saveReason: 'この GSN メタモデルのファイルは読み取り専用で開いています。上書き保存はしません。',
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
    // After its shortcut, the reason.
    await expect(save).toHaveAccessibleDescription(new RegExp(`${words.saveReason.replaceAll('.', '[.]')}$`));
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
