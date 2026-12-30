// Element Properties changes the element it shows, and only once it shows the
// one selected (#737). In a build that holds the core's worker in every
// derived read (`slowChecks`), as a long check holds the core, the details of
// a node just picked come late: until they do, the panel still shows the node
// selected before, and nothing in it can be typed in or clicked, so nothing
// typed for the node picked goes to the one left.

import { expect, test, type Page } from '@playwright/test';
import { showLanguage } from './language-switch';
import { wait } from './waits';

// Each derived read holds the core this long.
const SLOW = 1000;
const SAMPLE = 'sacm_example_core_argument.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const revision = async (page: Page) => (await hook(page))?.revision;
const row = (page: Page, identifier: string) =>
  page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: new RegExp(`\\b${identifier}\\b`) });
const sent = (page: Page) => page.evaluate(() => (window.__assuranceForgeSent ?? []).map((call) => `${call.lane}:${call.method}`));

/** Every read the page shows is of the revision on screen. */
async function settled(page: Page, at: number) {
  await expect
    .poll(() => page.evaluate(() => window.__assuranceForgeReads ?? null), { timeout: wait(20 * SLOW) })
    .toMatchObject({ problems: at, evidence: null, glossary: at, termUses: at });
}

/** A node's centre on the page, from the diagram as drawn. */
async function nodeCentre(page: Page, id: string) {
  const box = (await page.locator('canvas.af-canvas').boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
  const view = state.viewport!;
  return {
    x: box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX,
    y: box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY,
  };
}

/** The sample, slowed, with `id` selected, and no call recorded as sent yet. */
async function secondSelected(page: Page, sample = SAMPLE, id = 'cl_sub_2') {
  await page.goto(`/?sample=${sample}&slowChecks=${SLOW}`);
  await expect.poll(() => revision(page), { timeout: wait(20 * SLOW) }).toBe(1);
  await settled(page, 1);
  await row(page, id).click();
  await expect(page.getByTestId('element-identifier')).toHaveValue(id);
  await page.evaluate(() => {
    window.__assuranceForgeSent = [];
  });
}

/** The element shown renamed First: revision 2, whose checks then hold the core. */
async function renameFirst(page: Page) {
  const name = page.getByTestId('element-name');
  await name.fill('First');
  await name.press('Enter');
}

/**
 * The sample, slowed, with `id` selected and renamed First: the
 * checks of revision 2 are being made, the first of them sent, so the
 * details of a node picked now wait behind it.
 */
async function checking(page: Page, sample = SAMPLE, id = 'cl_sub_2', before: () => Promise<void> = async () => undefined) {
  await secondSelected(page, sample, id);
  await before();
  await renameFirst(page);
  await expect.poll(() => revision(page)).toBe(2);
  await expect.poll(() => sent(page), { intervals: [10] }).toContain('second:problems');
}

/** What the page is given to pick a row itself: see {@link pickingWhenChecked}. */
interface Picking {
  pickWhenChecked(id: string): Promise<void>;
  /** The calls of the first lane sent since `from` of them were. */
  firstSince(from: number): string[];
  firstSent(): number;
}

/**
 * Gives the page what picks the row `id` of the Argument Navigator, as a click
 * does, as soon as the first check of revision 2 is sent, and resolves once
 * it is the one selected. A test that must see the details shown before the
 * row's come looks in the page too: the core is held only SLOW, and in
 * WebKit on CI Playwright's own round trips (the polls, the click, each
 * assertion) took longer than that, so the details had come before the
 * first look (#913).
 */
async function pickingWhenChecked(page: Page) {
  await page.evaluate((wait) => {
    const frame = () => new Promise((resolve) => requestAnimationFrame(resolve));
    const until = async (what: string, holds: () => boolean) => {
      const end = performance.now() + wait;
      while (!holds()) {
        if (performance.now() > end) throw new Error(`waited ${wait} ms for ${what}`);
        await frame();
      }
    };
    const first = () => (window.__assuranceForgeSent ?? []).filter((call) => call.lane === 'first').map((call) => call.method);
    const picking = window as unknown as Picking;
    picking.firstSent = () => first().length;
    picking.firstSince = (from) => first().slice(from);
    picking.pickWhenChecked = async (id) => {
      await until('the first check of revision 2', () => window.__assuranceForge?.revision === 2 && (window.__assuranceForgeSent ?? []).some((call) => call.lane === 'second' && call.method === 'problems'));
      // The row as the page has it now; as a click does, the focus leaves the field for it.
      const picked = document.querySelector<HTMLElement>(`[role=tree][aria-label="Argument Navigator"] [role=treeitem][data-value="${id}"]`);
      if (!picked) throw new Error(`no row ${id} in the Argument Navigator`);
      picked.focus();
      picked.click();
      await until(`${id} selected`, () => window.__assuranceForge?.selected === id);
    };
  }, 20 * SLOW);
}

/** Types `name` into Element Properties' name at once, and applies it. */
async function rename(page: Page, name: string) {
  const field = page.getByTestId('element-name');
  await field.fill(name);
  await field.press('Enter');
}

/** Both names once every read is of revision `at`: the navigator's rows. */
async function names(page: Page, at: number) {
  await expect.poll(() => revision(page), { timeout: wait(20 * SLOW) }).toBe(at);
  await settled(page, at);
  await expect(row(page, 'cl_sub_2')).toContainText('First');
  await expect(row(page, 'cl_sub_1')).toContainText('Second');
}

test('a name typed at once after a node is picked in the navigator goes to that node, not to the one shown before it', async ({ page }) => {
  await checking(page);
  await row(page, 'cl_sub_1').click();
  await expect.poll(async () => (await hook(page)).selected).toBe('cl_sub_1');
  await rename(page, 'Second');
  await names(page, 3);
  // The name typed is the node picked's, and the panel shows it.
  await expect(page.getByTestId('element-identifier')).toHaveValue('cl_sub_1');
  await expect(page.getByTestId('element-name')).toHaveValue('Second');
});

test('a name typed at once after a node is picked on the diagram goes to that node', async ({ page }) => {
  await checking(page);
  const point = await nodeCentre(page, 'cl_sub_1');
  await page.mouse.click(point.x, point.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('cl_sub_1');
  await rename(page, 'Second');
  await names(page, 3);
});

test('until the details of the node picked are shown, the panel showing the node before it is read-only and its undeveloped mark cannot be changed', async ({ page }) => {
  await secondSelected(page);
  await pickingWhenChecked(page);
  const meanwhile = page.evaluate(async () => {
    const picking = window as unknown as Picking;
    await picking.pickWhenChecked('cl_sub_1');
    const frame = () => new Promise((resolve) => requestAnimationFrame(resolve));
    const field = (id: string) => document.querySelector<HTMLInputElement | HTMLTextAreaElement>(`[data-testid="${id}"]`)!;
    const support = document.querySelector('[data-testid="element-support"]')!;
    const radio = (value: string) => support.querySelector<HTMLInputElement>(`input[type=radio][value="${value}"]`);
    const shown = {
      identifier: field('element-identifier').value,
      busy: document.querySelector('[data-testid="element-properties"]')!.getAttribute('aria-busy'),
      editable: ['element-identifier', 'element-name', 'element-statement'].filter((id) => !field(id).readOnly && !field(id).disabled),
      undeveloped: radio('undeveloped')?.checked ?? null,
    };
    const before = picking.firstSent();
    radio('none')!.click();
    await frame();
    await frame();
    // Nothing sent for the click: the mark is not changed in the core either.
    return { ...shown, undevelopedAfterNone: radio('undeveloped')?.checked ?? null, sentForNone: picking.firstSince(before) };
  });
  // Handled now, so that a failure before it is awaited is not unhandled; awaited below.
  meanwhile.catch(() => undefined);
  await renameFirst(page);
  const properties = page.getByTestId('element-properties');
  // cl_sub_2's details, still shown: nothing in them can be changed. Its
  // stale undeveloped mark, which None would clear: the click does nothing.
  expect(await meanwhile).toEqual({ identifier: 'cl_sub_2', busy: 'true', editable: [], undeveloped: true, undevelopedAfterNone: true, sentForNone: [] });
  // Nothing but its fading says so, once it has taken 300 ms (#1264).
  await expect(properties).toHaveCSS('opacity', '0.55');
  // Once cl_sub_1's details come, they are shown and can be changed.
  await expect(page.getByTestId('element-identifier')).toHaveValue('cl_sub_1', { timeout: wait(20 * SLOW) });
  await expect(properties).not.toHaveAttribute('aria-busy');
  await expect(properties).toHaveCSS('opacity', '1');
  await expect(page.getByTestId('element-name')).toBeEditable();
  await settled(page, 2);
  expect(await revision(page)).toBe(2);
  await row(page, 'cl_sub_2').click();
  await expect(page.getByTestId('element-identifier')).toHaveValue('cl_sub_2', { timeout: wait(20 * SLOW) });
  await expect(page.getByTestId('element-type')).toHaveText('Goal, undeveloped');
});

// The same holds in a case with a second language, whose names have one too (#1196).
for (const { sample, left, picked, choice, says } of [
  { sample: SAMPLE, left: 'cl_sub_2', picked: 'cl_sub_1', choice: false, says: '' },
  { sample: 'languages.sacm.xmi', left: 'G1', picked: 'G3', choice: true, says: ', in a case in two languages (#1196)' },
]) {
  test(`a name typed and not yet applied when another node is selected, before the field is left, is applied once to its own node${says}`, async ({ page }) => {
    const name = page.getByTestId('element-name');
    // All that can be is done before the core is held: it is held only SLOW,
    // and in WebKit on CI what was between took nearly that long (#913). A
    // press just before the hold ends shows the node's details before WebKit
    // says that the field lost the focus; the name is applied once then too.
    await checking(page, sample, left, async () => {
      // Both names are written in the language shown.
      if (choice) await showLanguage(page, 'EN');
      // A press on the diagram that keeps the focus where it is: the node is
      // selected while the field still has it, and the panel waits.
      await page.locator('canvas.af-canvas').evaluate((canvas) => canvas.addEventListener('mousedown', (event) => event.preventDefault()));
      // Whether the panel was waiting when the field last lost the focus.
      await page.evaluate(() =>
        document.addEventListener('focusout', (event) => {
          if (!(event.target as Element).matches('[data-testid="element-name"]')) return;
          (window as unknown as { blurredWaiting: boolean }).blurredWaiting = document.querySelector('[data-testid="element-properties"]')!.hasAttribute('aria-busy');
        }),
      );
    });
    await name.fill('Draft');
    await page.evaluate(() => {
      window.__assuranceForgeSent = [];
    });
    const point = await nodeCentre(page, picked);
    await page.mouse.click(point.x, point.y);
    await expect.poll(async () => (await hook(page)).selected).toBe(picked);
    await expect(page.getByTestId('element-identifier')).toHaveValue(picked, { timeout: wait(20 * SLOW) });
    expect(await page.evaluate(() => (window as unknown as { blurredWaiting?: boolean }).blurredWaiting ?? null)).toBe(true);
    await expect.poll(() => revision(page), { timeout: wait(20 * SLOW) }).toBe(3);
    await settled(page, 3);
    await expect(row(page, left)).toContainText('Draft');
    await expect(row(page, picked)).not.toContainText('Draft');
    await expect(page.getByTestId('element-name')).not.toHaveValue('Draft');
    expect((await sent(page)).filter((call) => call === 'first:setText')).toHaveLength(1);
  });
}

test('the Guidelines tab files on the node shown only once it is the one selected', async ({ page }) => {
  const dialog = page.getByRole('dialog');
  const file = page.getByTestId('guideline-file');
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=prechecks.sacm.xmi&slowChecks=${SLOW}`);
  await expect.poll(() => revision(page), { timeout: wait(20 * SLOW) }).toBe(1);
  await expect(page.getByTestId('problem-counts')).toHaveText(/\d+ errors?, \d+ warnings?/, { timeout: wait(20 * SLOW) });
  await row(page, 'G3').click();
  await expect(page.getByTestId('element-identifier')).toHaveValue('G3');
  await page.getByRole('button', { name: 'Guidelines', exact: true }).click();
  await page.getByRole('tree', { name: 'Guidelines' }).getByRole('treeitem', { name: /^CL\.1 / }).click();
  await expect(file).toHaveText(/G3$/);
  await page.evaluate(() => {
    window.__assuranceForgeSent = [];
  });
  // The page itself picks G2 as the first check is sent, and tries to file
  // while G3's details are still shown.
  await pickingWhenChecked(page);
  const meanwhile = page.evaluate(async () => {
    const picking = window as unknown as Picking;
    await picking.pickWhenChecked('G2');
    const frame = () => new Promise((resolve) => requestAnimationFrame(resolve));
    const button = document.querySelector<HTMLElement>('[data-testid="guideline-file"]')!;
    const shown = { text: button.textContent, unavailable: button.getAttribute('aria-disabled') };
    const before = picking.firstSent();
    button.click();
    await frame();
    await frame();
    return { ...shown, dialogs: document.querySelectorAll('[role=dialog]').length, sentForFile: picking.firstSince(before) };
  });
  // Handled now, so that a failure before it is awaited is not unhandled; awaited below.
  meanwhile.catch(() => undefined);
  // A change, so the checks of revision 2 hold the core.
  const name = page.getByTestId('element-name');
  await name.fill('Renamed');
  await name.press('Enter');
  const seen = await meanwhile;
  expect(await revision(page)).toBe(2);
  // G3's details are still shown: filing on G3 is unavailable, and a click does nothing.
  expect(seen.text).toMatch(/G3$/);
  expect(seen.unavailable).toBe('true');
  expect(seen.dialogs).toBe(0);
  expect(seen.sentForFile).toEqual([]);
  // G2's come: it is filed on G2.
  await expect(file).toHaveText(/G2$/, { timeout: wait(20 * SLOW) });
  await expect(dialog).toHaveCount(0);
  await expect(file).not.toHaveAttribute('aria-disabled', 'true');
  await file.click();
  await expect(dialog).toContainText('File a finding on Goal G2');
});
