// A removal refused for a Strategy its line refers to and the diagram does
// not show there (W19 of the mapping record, #1830) names that Strategy and
// the line: an element, the line itself, and an ACP with its argument, in
// English and in Japanese.

import { readFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';
import { menuReason } from './patterns';
import { wholeCase } from './wholeCase';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');

/** The sample, whose G3 is supported by Sn2 for S2, and whose ACP2's argument has C9 for S9. */
function reasoned(): string {
  const node = (kind: string, id: string, text: string) =>
    `<argumentElement xmi:type="sacm:${kind}" xmi:id="${id}"><name content="${id}"/><description xmi:id="d_${id}"><content><value lang="en" content="${text}"/></content></description></argumentElement>`;
  const sample = readFileSync('../testdata/sacm/acps.sacm.xmi', 'utf8');
  const evidence = sample.replace('xmi:id="E2" source="Sn2" target="G3"', 'xmi:id="E2" source="Sn2" target="G3" reasoning="S2"');
  const strategy = evidence.replace('<argumentElement xmi:type="sacm:Claim" xmi:id="G2">', (found) => node('ArgumentReasoning', 'S2', 'Argument by test coverage.') + found);
  const confidence = strategy.replace(
    '<argumentElement xmi:type="sacm:Claim" xmi:id="ACP2">',
    (found) =>
      node('ArgumentReasoning', 'S9', 'Argument by review.') +
      node('ArtifactReference', 'C9', 'Review procedure.') +
      '<argumentElement xmi:type="sacm:AssertedContext" xmi:id="X9" source="C9" target="ACP2" reasoning="S9"/>' +
      found,
  );
  expect(new Set([sample, evidence, strategy, confidence]).size).toBe(4);
  return confidence;
}

async function opened(page: Page, language: string) {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?theme=light&lang=${language}`);
  await page.getByTestId('open-file').setInputFiles({ name: 'reasoned.sacm.xmi', mimeType: 'application/xml', buffer: Buffer.from(reasoned()) });
  await expect.poll(async () => (await hook(page))?.viewport?.scale ?? null).not.toBeNull();
  await wholeCase(page, { ifModules: true });
}

/** Opens the menu at a point of the drawing. */
async function menuAt(page: Page, point: { x: number; y: number }) {
  const box = (await canvas(page).boundingBox())!;
  const view = (await hook(page)).viewport!;
  await page.mouse.click(box.x + point.x * view.scale + view.offsetX, box.y + point.y * view.scale + view.offsetY, { button: 'right' });
  const menu = page.getByRole('menu');
  await expect(menu).toBeVisible();
  return menu;
}

async function menuOf(page: Page, id: string) {
  const { bounds } = (await hook(page)).diagram!.diagram.nodes.find((node) => node.id === id)!;
  return menuAt(page, { x: bounds.x + bounds.width / 2, y: bounds.y + bounds.height / 2 });
}

async function menuOfLine(page: Page, relationship: string) {
  const edge = (await hook(page)).diagram!.diagram.edges.find((candidate) => candidate.relationship === relationship)!;
  const [a, b] = edge.points;
  // A third of the way, clear of an ACP's square at its middle.
  return menuAt(page, { x: a!.x + (b!.x - a!.x) / 3, y: a!.y + (b!.y - a!.y) / 3 });
}

const WORDS = {
  en: {
    remove: 'Remove',
    removeLine: 'Remove Line',
    node: 'Nothing changed. The reasoning of G3’s line to Sn2 is Strategy S2, which the diagram does not show there: removing Sn2 would lose that reference.',
    line: 'Nothing changed. The reasoning of G3’s line to Sn2 is Strategy S2, which the diagram does not show there: removing the line would lose that reference.',
    acp: /ACP2.*and its argument$/,
    acpReason: 'The reasoning of ACP2’s line to C9, Strategy S9, is not shown there',
  },
  ja: {
    remove: '削除',
    removeLine: '線を削除',
    node: '変更していません。G3 から Sn2 への線は 戦略 S2 を推論（Reasoning）として参照していますが、図ではその線に表示されていません。Sn2 を削除すると、その参照が失われます。',
    line: '変更していません。G3 から Sn2 への線は 戦略 S2 を推論（Reasoning）として参照していますが、図ではその線に表示されていません。線を削除すると、その参照が失われます。',
    acp: /ACP2.*とその確信論証を削除$/,
    acpReason: 'ACP2 から C9 への線が参照する 戦略 S9 は、その線に表示されていません',
  },
};

for (const [language, words] of Object.entries(WORDS)) {
  test(`a refused removal names the Strategy the diagram does not show at the line (${language})`, async ({ page }) => {
    const shot = (name: string) => page.screenshot({ path: `test-results/hidden-reasoning/${name}-${language}.png` });
    await opened(page, language);
    const before = (await hook(page)).revision;

    await (await menuOf(page, 'Sn2')).getByRole('menuitem', { name: words.remove, exact: true }).click();
    await expect(status(page)).toHaveText(words.node);
    await shot('1-element');

    await (await menuOfLine(page, 'E2')).getByRole('menuitem', { name: words.removeLine, exact: true }).click();
    await expect(status(page)).toHaveText(words.line);

    // The ACP may go alone; with its argument it may not, and the menu says why.
    const menu = await menuOfLine(page, 'E1');
    const item = menu.getByRole('menuitem', { name: words.acp });
    await expect(item).toHaveAttribute('aria-disabled', 'true');
    await expect(item).toHaveAccessibleDescription(words.acpReason);
    await item.click({ force: true });
    await expect((await menuReason(item)).shown).toHaveText(words.acpReason);
    await shot('2-acp');
    expect((await hook(page)).revision).toBe(before);
  });
}
