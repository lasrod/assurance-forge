// "Checking…" comes and goes over a list being made again without moving the
// buttons beside or under it (#1258): a button that says why it waits stays
// under the pointer that came to read it. Nor does it move a table with no bar
// over it, and the rows keep their contrast meanwhile (#1264).

import { expect, test, type Locator, type Page } from '@playwright/test';
import { createRequire } from 'node:module';
import { wait } from './waits';
import { languageRadio } from './language-switch';

const AXE = createRequire(import.meta.url).resolve('axe-core/axe.min.js');

const SLOW = 1500;
const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);

async function opened(page: Page, width: number, language = 'en', { theme = 'light', height = 900, sample = 'prechecks.sacm.xmi', slow = SLOW } = {}) {
  await page.setViewportSize({ width, height });
  await page.goto(`/?sample=${sample}&lang=${language}&theme=${theme}&slowChecks=${slow}`);
  await expect.poll(async () => (await hook(page))?.revision, { timeout: wait(20 * slow) }).toBe(1);
  await expect.poll(() => page.evaluate(() => window.__assuranceForgeReads ?? null), { timeout: wait(20 * slow) }).toMatchObject({ problems: 1, glossary: 1, termUses: 1 });
}

/** Renames G3, which makes every list again: revision 2. */
async function edit(page: Page, text = 'Renamed', revision = 2) {
  // The Japanese interface shows the Japanese texts first (#1454).
  const english = languageRadio(page, 'EN');
  if ((await english.count()) > 0) await english.check();
  const name = page.getByTestId('element-name');
  await name.fill(text);
  await name.press('Enter');
  await expect.poll(async () => (await hook(page)).revision).toBe(revision);
}

const selectG3 = (page: Page) => select(page, 'G3');

async function select(page: Page, id: string) {
  const box = (await page.locator('canvas.af-canvas').boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
  const view = state.viewport!;
  await page.mouse.click(box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY);
  await expect(page.getByTestId('element-identifier')).toHaveValue(id);
}

/** Where each of `buttons` is, before the lists are made again and while they are; `meanwhile` looks at the note then. */
async function unmoved(page: Page, buttons: Locator[], meanwhile?: () => Promise<unknown>) {
  const places = () => Promise.all(buttons.map((button) => button.boundingBox()));
  const before = await places();
  await edit(page);
  const note = page.getByTestId('checking-note').filter({ visible: true });
  await expect(note).toBeVisible({ timeout: wait(3 * SLOW) });
  expect(await places()).toEqual(before);
  await meanwhile?.();
  await expect(note).toHaveCount(0, { timeout: wait(20 * SLOW) });
  expect(await places()).toEqual(before);
}

for (const [width, language] of [
  [1280, 'en'],
  [1024, 'en'],
  // Where the filters all but fill their row.
  [830, 'en'],
  [758, 'ja'],
  [1280, 'ja'],
] as const) {
  test(`Glossary: the note moves neither action, at ${width} px in ${language}`, async ({ page }) => {
    test.slow();
    await opened(page, width, language);
    await selectG3(page);
    await page.getByRole('button', { name: language === 'en' ? 'Glossary' : '用語集', exact: true }).click();
    await unmoved(page, [page.getByTestId('glossary-add'), page.getByTestId('glossary-add-category'), page.getByTestId('glossary-remove')]);
  });

  test(`Problems: the note moves neither the filters nor the list, at ${width} px in ${language}`, async ({ page }) => {
    test.slow();
    await opened(page, width, language);
    await selectG3(page);
    await page.getByTestId('problem-counts').click();
    const panel = page.locator('.af-problems-panel');
    await unmoved(page, [panel.getByRole('toolbar').getByRole('button').first(), panel.getByRole('toolbar').getByRole('button').last(), panel.getByRole('listbox')]);
  });

  test(`Review: the note moves neither its buttons nor what is under them, at ${width} px in ${language}`, async ({ page }) => {
    test.slow();
    await opened(page, width, language);
    await selectG3(page);
    await page.locator('[data-workspace-rail-view="review"]').click();
    await unmoved(page, [page.getByTestId('review-view'), page.getByTestId('review-propose-new'), page.getByTestId('review-panel').locator(':scope > *').nth(1)]);
  });
}

const NAMES = { problems: 'Problems', glossary: 'Glossary', evidence: 'Evidence', cse: 'Claims and evidence' } as const;

/** Shows a panel of the bottom dock: by its button there, or the Claims and evidence one by the View menu, which shows it as it adds it. */
async function shown(page: Page, id: keyof typeof NAMES) {
  if (id === 'cse') {
    await page.getByRole('menuitem', { name: 'View', exact: true }).click();
    await page.getByRole('menuitemcheckbox', { name: NAMES.cse, exact: true }).click();
    await page.keyboard.press('Escape');
  } else if (id === 'problems') await page.getByTestId('problem-counts').click();
  else await page.getByRole('button', { name: NAMES[id], exact: true }).click();
  await expect(page.getByRole('tab', { name: NAMES[id] })).toHaveAttribute('aria-selected', 'true');
}

/** What `read` says of the part of the dock that scrolls round `panel`. */
async function dockOf<R>(panel: Locator, read: (element: Element) => R): Promise<R> {
  const scroller = await panel.evaluateHandle((element) => {
    let each = element.parentElement!;
    while (getComputedStyle(each).overflowY !== 'auto') each = each.parentElement!;
    return each as Element;
  });
  return scroller.evaluate(read as (element: Element) => unknown) as Promise<R>;
}

for (const id of ['evidence', 'cse'] as const) {
  // The dock made so short that the table scrolls in it, and too narrow for
  // its columns.
  test(`${id}: the note moves neither the table's head nor its rows, and stays in sight as the table scrolls`, async ({ page }) => {
    test.slow();
    // The register's columns fit 1000 pixels (#1330): it is made narrower.
    await opened(page, id === 'cse' ? 800 : 1000);
    await selectG3(page);
    await shown(page, id);
    const panel = page.getByTestId(`${id}-panel`);
    const rows = panel.getByRole('row');
    await expect(rows.nth(1)).toBeVisible();
    const splitter = page.getByRole('separator', { name: /problems, glossary/i });
    await splitter.focus();
    const rest = () => dockOf(panel, (element) => element.scrollHeight - element.clientHeight);
    for (let step = 0; step < 30 && (await rest()) < 40; step += 1) {
      await page.keyboard.press('ArrowDown');
      await page.waitForTimeout(30);
    }
    expect(await rest()).toBeGreaterThanOrEqual(40);
    const note = panel.getByTestId('checking-note');
    const inSight = async () => {
      await expect(note.locator('span')).toBeInViewport({ ratio: 1 });
      const box = (await note.locator('span').boundingBox())!;
      const strip = (await note.boundingBox())!;
      const dock = await dockOf(panel, (element) => {
        const { x, width } = element.getBoundingClientRect();
        return { x, width };
      });
      expect(box.x).toBeGreaterThanOrEqual(dock.x);
      expect(box.x + box.width).toBeLessThanOrEqual(dock.x + dock.width + 1);
      // No row shows beside it.
      expect(strip.x).toBeLessThanOrEqual(dock.x + 1);
      expect(strip.x + strip.width).toBeGreaterThanOrEqual(dock.x + dock.width - 1);
      return strip;
    };
    await unmoved(page, [panel.getByRole('columnheader').first(), rows.nth(1), rows.last()], inSight);

    // Scrolled down by a key while it is checked, the row with the focus is clear of the note.
    await rows.nth(1).focus();
    await edit(page, 'Renamed again', 3);
    await rows.nth(1).focus();
    await expect(note).toBeVisible({ timeout: wait(3 * SLOW) });
    const scrolled = () => dockOf(panel, (element) => element.scrollTop);
    for (let step = 0; step < 8 && (await scrolled()) === 0; step += 1) {
      await page.keyboard.press('ArrowDown');
      await page.waitForTimeout(50);
    }
    expect(await scrolled()).toBeGreaterThan(0);
    const row = await page.evaluate(() => {
      const { top, bottom, height } = document.activeElement!.getBoundingClientRect();
      return { top, bottom, height };
    });
    const strip = await inSight();
    const head = (await panel.getByRole('columnheader').first().boundingBox())!;
    // A row taller than the room between the heading and the note (a claim
    // with many pieces, #1330) cannot clear the note whole: it starts under the heading.
    if (row.height <= strip.y - (head.y + head.height)) expect(row.bottom).toBeLessThanOrEqual(strip.y + 1);
    else expect(row.top).toBeGreaterThanOrEqual(head.y + head.height - 1);
    expect(await dockOf(panel, (element) => {
      element.scrollBy({ left: 400 });
      return element.scrollLeft;
    })).toBeGreaterThan(0);
    await inSight();
  });
}

test('No problems: the note is under the line, which does not move', async ({ page }) => {
  test.slow();
  await opened(page, 1280, 'en', { sample: 'no-problems.sacm.xmi' });
  const id = (await hook(page)).diagram!.diagram.nodes[0].id;
  await select(page, id);
  await shown(page, 'problems');
  await unmoved(page, [page.getByTestId('problems-none')]);
});

/** axe-core's contrast findings in what is being checked in `panel`: what is too low, and how many texts of its rows it read. */
async function lowContrast(panel: Locator) {
  return panel.evaluate(async (within) => {
    type Found = { nodes: { target: string[]; any: { data: { contrastRatio: number } }[] }[] }[];
    const axe = (window as unknown as { axe: { run: (context: Element, options: object) => Promise<{ violations: Found; passes: Found }> } }).axe;
    const result = await axe.run(within.closest('.af-checking') ?? within.querySelector('.af-checking')!, { runOnly: { type: 'rule', values: ['color-contrast'] } });
    const named = (found: Found) => found.flatMap((each) => each.nodes.map((node) => `${node.target.join(' ')} ${node.any[0]?.data.contrastRatio}`));
    const rows = result.passes.flatMap((each) => each.nodes).filter((node) => document.querySelector(node.target[0])?.closest('[role="option"], [role="treeitem"], .datum-table-body'));
    return { low: named(result.violations), rows: rows.length };
  });
}

const PANELS = { problems: '.af-problems-panel', glossary: '[data-testid="glossary-panel"]', evidence: '[data-testid="evidence-panel"]', cse: '[data-testid="cse-panel"]' } as const;

for (const theme of ['light', 'dark'] as const) {
  for (const id of ['problems', 'glossary', 'evidence', 'cse'] as const) {
    test(`${id}: what is being checked can be read, in the ${theme} theme (WCAG 1.4.3)`, async ({ page }) => {
      test.slow();
      // Longer, so that it is still being checked when axe is done.
      const slow = 2 * SLOW;
      await opened(page, 1280, 'en', { theme, slow, sample: id === 'glossary' ? 'terms.sacm.xmi' : undefined });
      await page.addScriptTag({ path: AXE });
      await selectG3(page);
      await shown(page, id);
      await edit(page);
      const panel = page.locator(PANELS[id]);
      const note = panel.getByTestId('checking-note');
      await expect(note).toBeVisible({ timeout: wait(3 * slow) });
      const found = await lowContrast(panel);
      await expect(note).toBeVisible();
      expect(found.low).toEqual([]);
      expect(found.rows).toBeGreaterThan(0);
    });
  }
}
