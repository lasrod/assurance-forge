// The patterns that take the place of standing sentences (U1 and U2 of
// docs/roadmap/ui-text.md), in the running application, where Element
// Properties uses them: the toggletip (UT2) on the Support choice's legend;
// the unavailable checkbox with its reason (UT4) on a Public mark that cannot
// be cleared; and the popup at the control with the status line's Undo (UT3)
// when one support mark is chosen in place of the other.

import { expect, test, type Page } from '@playwright/test';
import { consequence, toggletipSaid } from './patterns';
import { wait } from './waits';
import { wholeCase } from './wholeCase';

const SAMPLE = 'modular-contract.sacm.xmi';
const PUBLIC = 'modular-public.sacm.xmi';
/** DATUM's tooltip delay, which the toggletip's is within, and some. */
const HOVER_MS = 600;
const TIP = 'Undeveloped: support is still to come. By contract: it comes from another module.';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const support = (page: Page) => page.getByTestId('element-support');
const option = (page: Page, name: string) => support(page).getByRole('radio', { name });
const revision = async (page: Page) => (await hook(page))?.revision;
/** The toggletip's live region: what a screen reader is told when it opens. */
const helpSaid = (page: Page) => toggletipSaid(page.getByTestId('element-support-tip'));

async function opened(page: Page, language = 'en', sample = SAMPLE) {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}&theme=light&lang=${language}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  // A case of several modules opens on them (#1304): these tests work in the whole case.
  await wholeCase(page, { ifModules: true });
}

async function select(page: Page, id: string) {
  const area = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
  const view = state.viewport!;
  await page.mouse.click(area.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, area.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY);
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
  await expect(page.getByTestId('element-identifier')).toHaveValue(id);
}

/** The node's marks under it, as drawn: `contract`, `undeveloped`, both or neither. */
async function marks(page: Page, id: string) {
  const node = (await hook(page)).diagram!.diagram.nodes.find((candidate) => candidate.id === id);
  return (node?.decorators ?? [])
    .map((decorator) => decorator.type)
    .filter((type) => type === 'contract' || type === 'undeveloped')
    .sort();
}

test.describe('the toggletip (UT2)', () => {
  test('opens and closes from the keyboard, says its text without the focus moving, and closes on Escape', async ({ page }) => {
    await opened(page);
    await select(page, 'G3');
    const help = support(page).getByRole('button', { name: 'About Support' });
    const said = await helpSaid(page);
    // No standing sentence: the meaning is behind the (?). The legend is seen
    // and names the group, the (?) out of its name (#1395). DATUM joins the
    // (?) to the word before it, so it never wraps alone.
    await expect(support(page)).toHaveText('Support\u2060NoneUndevelopedBy contract');
    await expect(support(page).getByRole('radiogroup')).toHaveAccessibleName('Support');
    // Tab reaches it, before the choice.
    await option(page, 'Undeveloped').focus();
    await page.keyboard.press('Shift+Tab');
    await expect(help).toBeFocused();
    await page.keyboard.press('Enter');
    await expect(said).toHaveText(TIP);
    await expect(page.getByText(TIP)).toBeVisible();
    await expect(help).toBeFocused();
    await page.keyboard.press('Space');
    await expect(said).toHaveText('');
    await page.keyboard.press('Space');
    await expect(said).toHaveText(TIP);
    // Escape closes it, and nothing else: the selection stays, and the focus.
    await page.keyboard.press('Escape');
    await expect(said).toHaveText('');
    await expect(help).toBeFocused();
    expect((await hook(page)).selected).toBe('G3');
  });

  test('opens on hover, stays while the pointer is on its text, and closes on a press outside', async ({ page }) => {
    await opened(page);
    await select(page, 'G3');
    const help = support(page).getByRole('button', { name: 'About Support' });
    const text = page.getByText(TIP);
    await help.hover();
    await expect(text).toBeVisible({ timeout: wait(HOVER_MS + 2000) });
    // Onto the text: it stays (WCAG 1.4.13).
    await text.hover();
    await page.waitForTimeout(500);
    await expect(text).toBeVisible();
    // Clicked, it stays when the pointer leaves; a press outside closes it.
    await help.click();
    await page.mouse.move(5, 5);
    await page.waitForTimeout(500);
    await expect(text).toBeVisible();
    await page.getByTestId('element-type').click();
    await expect(text).toBeHidden();
  });

  test('is in Japanese too', async ({ page }) => {
    await opened(page, 'ja');
    await select(page, 'G3');
    await support(page).getByRole('button', { name: '支持について' }).click();
    await expect(await helpSaid(page)).toHaveText('未展開: 支持はこれから示します。契約による: 支持は別のモジュールから与えられます。');
    await expect(support(page).getByRole('radio')).toHaveCount(3);
    await expect(option(page, '契約による')).toBeVisible();
  });
});

test.describe('the unavailable checkbox (UT4)', () => {
  /** BA1 is public, and an away element cites it through Braking's interface (AF-EDIT-072). */
  const REASON = 'Cited by BA1 (Vehicle)';

  async function publicOfBa1(page: Page) {
    await opened(page, 'en', PUBLIC);
    await page.getByRole('tree', { name: 'Case Explorer' }).getByRole('treeitem', { name: /^Braking / }).click();
    await expect.poll(async () => (await hook(page)).diagram?.package ?? null).toBe('pkg_braking');
    await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
    await select(page, 'BA1');
    return page.getByTestId('element-public').getByRole('checkbox', { name: 'Public' });
  }

  test('stays in the Tab order, is announced as unavailable with its reason, and says why on focus, hover and click', async ({ page }) => {
    const mark = await publicOfBa1(page);
    const reason = page.locator('.datum-tooltip').filter({ hasText: REASON });
    await expect(mark).toBeChecked();
    await expect(mark).toBeDisabled();
    await expect(mark).toHaveAttribute('aria-disabled', 'true');
    await expect(mark).not.toHaveAttribute('disabled');
    await expect(mark).toHaveAccessibleDescription(REASON);
    // Reached by Tab, backwards from the (?) after it; the reason shows on focus.
    await page.getByTestId('element-public').getByRole('button', { name: 'About Public' }).focus();
    await page.keyboard.press('Shift+Tab');
    await expect(mark).toBeFocused();
    await expect(reason).toBeVisible();
    // Space changes nothing.
    await page.keyboard.press('Space');
    await expect(mark).toBeChecked();
    await page.keyboard.press('Escape');
    await expect(reason).toBeHidden();
    await expect(mark).toBeFocused();
    // A click changes nothing, and shows why.
    await page.getByTestId('element-type').click();
    await mark.click({ force: true });
    await expect(reason).toBeVisible();
    await expect(mark).toBeChecked();
    expect(await revision(page)).toBe(1);
    // On hover, after the tooltip delay.
    await page.getByTestId('element-type').click();
    await expect(reason).toBeHidden();
    await page.getByTestId('element-public').getByText('Public', { exact: true }).hover();
    await expect(reason).toBeVisible({ timeout: wait(HOVER_MS + 2000) });
  });

  test('is one tip open at a time with the toggletip beside it', async ({ page }) => {
    const mark = await publicOfBa1(page);
    await page.getByTestId('element-public').getByRole('button', { name: 'About Public' }).click();
    await expect(page.getByText('Other modules can cite it.')).toBeVisible();
    await mark.click({ force: true });
    await expect(page.locator('.datum-tooltip').filter({ hasText: REASON })).toBeVisible();
    await expect(page.getByText('Other modules can cite it.')).toBeHidden();
  });
});

test.describe('saying what an edit replaced (UT3)', () => {
  const said = 'G2 marked as undeveloped, in place of its to-be-supported-by-contract mark.';

  test('the edit is made, the popup at the choice says what it replaced with Undo, and the status line says it too', async ({ page }) => {
    await opened(page);
    await select(page, 'G2');
    expect(await marks(page, 'G2')).toEqual(['contract']);
    await expect(option(page, 'By contract')).toBeChecked();
    // From the keyboard: the arrow chooses the option before it.
    await option(page, 'By contract').focus();
    await page.keyboard.press('ArrowLeft');
    await expect.poll(() => revision(page)).toBe(2);
    await expect.poll(() => marks(page, 'G2')).toEqual(['undeveloped']);
    const popup = consequence(page);
    await expect(popup).toBeVisible();
    await expect(popup).toContainText(said);
    // Said politely to a screen reader, and the focus stays on the choice.
    await expect(popup.getByRole('status')).toHaveText(said);
    await expect(option(page, 'Undeveloped')).toBeFocused();
    await expect(option(page, 'Undeveloped')).toBeChecked();
    await expect(status(page)).toHaveText(said);
    await expect(page.getByTestId('status-undo')).toHaveText('Undo');
    // No timer closes it.
    await page.waitForTimeout(3000);
    await expect(popup).toBeVisible();
    // F6 reaches its Undo, which takes the edit back and gives the focus back.
    await page.keyboard.press('F6');
    await expect(popup.getByRole('button', { name: 'Undo' })).toBeFocused();
    await page.keyboard.press('Enter');
    await expect.poll(() => marks(page, 'G2')).toEqual(['contract']);
    await expect(popup).toBeHidden();
    await expect(support(page).getByRole('radio', { name: 'Undeveloped' })).toBeFocused();
    await expect(option(page, 'By contract')).toBeChecked();
    await expect(status(page)).toHaveText('Undone: G2 marked as undeveloped, in place of its to-be-supported-by-contract mark.');
    await expect(page.getByTestId('status-undo')).toHaveCount(0);
  });

  test('the popup closes on Escape and on a press elsewhere; the status line’s Undo stays, for the last edit', async ({ page }) => {
    await opened(page);
    await select(page, 'G2');
    const popup = consequence(page);
    await option(page, 'Undeveloped').check();
    await expect(popup).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(popup).toBeHidden();
    // Escape closes the popup only: the selection stays.
    expect((await hook(page)).selected).toBe('G2');
    // The status line still offers Undo, which takes it back.
    await page.getByTestId('status-undo').click();
    await expect.poll(() => marks(page, 'G2')).toEqual(['contract']);
    await expect(page.getByTestId('status-undo')).toHaveCount(0);
    // Again, and a press elsewhere closes it.
    await option(page, 'Undeveloped').check();
    await expect(popup).toBeVisible();
    await page.getByTestId('element-type').click();
    await expect(popup).toBeHidden();
    // The next edit has an Undo of its own, which takes back that edit only.
    await option(page, 'None').check();
    await expect.poll(() => marks(page, 'G2')).toEqual([]);
    await expect(popup).toBeHidden();
    await page.getByTestId('status-undo').click();
    await expect.poll(() => marks(page, 'G2')).toEqual(['undeveloped']);
    await expect(page.getByTestId('status-undo')).toHaveCount(0);
  });

  // A key or a press the moment the popup is drawn, before the page has done
  // anything else: what a person quick on the key does, and what a test
  // does on a busy machine (#912). It was lost, and the popup stayed open (#1125).
  for (const what of ['Escape', 'a press elsewhere'] as const) {
    test(`${what} as soon as the popup is drawn closes it`, async ({ page }) => {
      await opened(page);
      await select(page, 'G2');
      await page.evaluate((what) => {
        const observer = new MutationObserver(() => {
          if (!document.querySelector('.datum-consequence[data-open]')) return;
          observer.disconnect();
          if (what === 'Escape') (document.activeElement ?? document.body).dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
          else document.querySelector('[data-testid="element-type"]')!.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, cancelable: true }));
          document.body.dataset.sentAtOpening = 'yes';
        });
        observer.observe(document.body, { subtree: true, childList: true, attributes: true, attributeFilter: ['data-open'] });
      }, what);
      await option(page, 'Undeveloped').check();
      await expect.poll(() => marks(page, 'G2')).toEqual(['undeveloped']);
      await expect(page.locator('body')).toHaveAttribute('data-sent-at-opening', 'yes');
      await expect(consequence(page)).toBeHidden();
      // The status line's Undo stays.
      await expect(page.getByTestId('status-undo')).toHaveText('Undo');
    });
  }

  test('F6 as soon as the popup is drawn reaches its Undo', async ({ page }) => {
    await opened(page);
    await select(page, 'G2');
    await page.evaluate(() => {
      const observer = new MutationObserver(() => {
        if (!document.querySelector('.datum-consequence[data-open]')) return;
        observer.disconnect();
        (document.activeElement ?? document.body).dispatchEvent(new KeyboardEvent('keydown', { key: 'F6', bubbles: true, cancelable: true }));
        document.body.dataset.sentAtOpening = 'yes';
      });
      observer.observe(document.body, { subtree: true, childList: true, attributes: true, attributeFilter: ['data-open'] });
    });
    await option(page, 'Undeveloped').check();
    await expect(page.locator('body')).toHaveAttribute('data-sent-at-opening', 'yes');
    await expect(consequence(page).getByRole('button', { name: 'Undo' })).toBeFocused();
  });

  test('Undo takes back that edit only: pressed twice, or after a field left by its click', async ({ page }) => {
    await opened(page);
    await select(page, 'G2');
    const name = page.getByTestId('element-name');
    await name.fill('Renamed');
    await name.press('Enter');
    await expect.poll(() => revision(page)).toBe(2);
    await option(page, 'Undeveloped').check();
    await expect.poll(() => revision(page)).toBe(3);
    // Pressed twice: the mark is taken back, and the name stays.
    await page.getByTestId('status-undo').dblclick();
    await expect.poll(() => marks(page, 'G2')).toEqual(['contract']);
    await page.waitForTimeout(500);
    await expect(name).toHaveValue('Renamed');
    expect(await revision(page)).toBe(4);
    // A name typed and not yet applied when Undo is clicked: the name is
    // applied as the field is left, and the mark, no longer the last edit, stays.
    await option(page, 'Undeveloped').check();
    await expect.poll(() => marks(page, 'G2')).toEqual(['undeveloped']);
    await name.fill('Typed');
    await page.getByTestId('status-undo').click();
    await expect.poll(() => revision(page)).toBe(6);
    await page.waitForTimeout(500);
    expect(await revision(page)).toBe(6);
    expect(await marks(page, 'G2')).toEqual(['undeveloped']);
    await expect(name).toHaveValue('Typed');
  });

  test('a mark that replaces nothing has no popup; the status line says it with Undo', async ({ page }) => {
    await opened(page);
    await select(page, 'G3');
    await option(page, 'None').check();
    await expect.poll(() => marks(page, 'G3')).toEqual([]);
    await option(page, 'Undeveloped').check();
    await expect.poll(() => marks(page, 'G3')).toEqual(['undeveloped']);
    await expect(status(page)).toHaveText('G3 marked as undeveloped.');
    await expect(consequence(page)).toBeHidden();
    await page.getByTestId('status-undo').click();
    await expect.poll(() => marks(page, 'G3')).toEqual([]);
    await expect(status(page)).toHaveText('Undone: G3 marked as undeveloped.');
    await expect(page.getByTestId('status-undo')).toHaveCount(0);
  });
});
