// The patterns that take the place of standing sentences (U1 of
// docs/roadmap/ui-text.md), in the running application, each where it is
// first used: the toggletip (UT2) and the unavailable checkbox with its
// reason (UT4) on Element Properties' Undeveloped row; the popup at the
// control and the status line's Undo (UT3) on marking undeveloped a goal to
// be supported by contract, which replaces that mark.

import { expect, test, type Page } from '@playwright/test';

const SAMPLE = 'modular-contract.sacm.xmi';
/** DATUM's tooltip delay, and some. */
const HOVER_MS = 600;

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const row = (page: Page) => page.getByTestId('element-undeveloped');
const box = (page: Page) => row(page).getByRole('checkbox', { name: 'Undeveloped' });
const revision = async (page: Page) => (await hook(page)).revision;
/** The toggletip's live region: what a screen reader is told when it opens. */
const helpSaid = (page: Page) => page.getByTestId('element-undeveloped-tip').getByRole('status');

async function opened(page: Page, language = 'en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}&theme=light&lang=${language}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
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
    const help = row(page).getByRole('button', { name: 'About Undeveloped' });
    const said = helpSaid(page);
    // No standing sentence: the meaning is behind the (?).
    await expect(row(page)).toHaveText('Undeveloped');
    // Tab reaches it, after the checkbox.
    await box(page).focus();
    await page.keyboard.press('Tab');
    await expect(help).toBeFocused();
    await page.keyboard.press('Enter');
    await expect(said).toHaveText('Marks a Goal whose support is still to come.');
    await expect(page.getByText('Marks a Goal whose support is still to come.')).toBeVisible();
    await expect(help).toBeFocused();
    await page.keyboard.press('Space');
    await expect(said).toHaveText('');
    await page.keyboard.press('Space');
    await expect(said).toHaveText('Marks a Goal whose support is still to come.');
    // Escape closes it, and nothing else: the selection stays, and the focus.
    await page.keyboard.press('Escape');
    await expect(said).toHaveText('');
    await expect(help).toBeFocused();
    expect((await hook(page)).selected).toBe('G3');
  });

  test('opens on hover, stays while the pointer is on its text, and closes on a press outside', async ({ page }) => {
    await opened(page);
    await select(page, 'G3');
    const help = row(page).getByRole('button', { name: 'About Undeveloped' });
    const text = page.getByText('Marks a Goal whose support is still to come.');
    await help.hover();
    await expect(text).toBeVisible({ timeout: HOVER_MS + 2000 });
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
    const help = row(page).getByRole('button', { name: '未展開について' });
    await help.click();
    await expect(helpSaid(page)).toHaveText('支持がまだ示されていないゴールに付ける印です。');
  });
});

test.describe('the unavailable checkbox (UT4)', () => {
  test('stays in the Tab order, is announced as unavailable with its reason, and says why on focus, hover and click', async ({ page }) => {
    await opened(page);
    // G1 is supported: it is not marked undeveloped (AF-EDIT-022).
    await select(page, 'G1');
    const mark = box(page);
    const reason = page.getByRole('tooltip').filter({ hasText: 'A supported Goal is not undeveloped.' });
    await expect(mark).toBeDisabled();
    await expect(mark).toHaveAttribute('aria-disabled', 'true');
    await expect(mark).not.toHaveAttribute('disabled');
    await expect(mark).toHaveAccessibleDescription('A supported Goal is not undeveloped.');
    // Reached by Tab, backwards from the (?) after it; the reason shows on focus.
    await row(page).getByRole('button', { name: 'About Undeveloped' }).focus();
    await page.keyboard.press('Shift+Tab');
    await expect(mark).toBeFocused();
    await expect(reason).toBeVisible();
    // Space changes nothing.
    await page.keyboard.press('Space');
    await expect(mark).not.toBeChecked();
    await page.keyboard.press('Escape');
    await expect(reason).toBeHidden();
    await expect(mark).toBeFocused();
    // A click changes nothing, and shows why.
    await page.getByTestId('element-type').click();
    await mark.click({ force: true });
    await expect(reason).toBeVisible();
    await expect(mark).not.toBeChecked();
    expect(await revision(page)).toBe(1);
    // On hover, after the tooltip delay.
    await page.getByTestId('element-type').click();
    await expect(reason).toBeHidden();
    await row(page).getByText('Undeveloped', { exact: true }).hover();
    await expect(reason).toBeVisible({ timeout: HOVER_MS + 2000 });
  });

  test('is one tip open at a time with the toggletip beside it', async ({ page }) => {
    await opened(page);
    await select(page, 'G1');
    await row(page).getByRole('button', { name: 'About Undeveloped' }).click();
    await expect(page.getByText('Marks a Goal whose support is still to come.')).toBeVisible();
    await box(page).click({ force: true });
    await expect(page.getByRole('tooltip').filter({ hasText: 'A supported Goal is not undeveloped.' })).toBeVisible();
    await expect(page.getByText('Marks a Goal whose support is still to come.')).toBeHidden();
  });
});

test.describe('saying what an edit replaced (UT3)', () => {
  const said = 'G2 marked as undeveloped, in place of its to-be-supported-by-contract mark.';

  test('the edit is made, the popup at the checkbox says what it replaced with Undo, and the status line says it too', async ({ page }) => {
    await opened(page);
    await select(page, 'G2');
    expect(await marks(page, 'G2')).toEqual(['contract']);
    // From the keyboard, so the focus is the checkbox's in every browser.
    await box(page).focus();
    await page.keyboard.press('Space');
    await expect.poll(() => revision(page)).toBe(2);
    await expect.poll(() => marks(page, 'G2')).toEqual(['undeveloped']);
    const popup = page.getByTestId('element-undeveloped-consequence');
    await expect(popup).toBeVisible();
    await expect(popup).toContainText(said);
    // Said politely to a screen reader, and the focus stays on the checkbox.
    await expect(row(page).getByRole('status').filter({ hasText: said })).toHaveCount(1);
    await expect(box(page)).toBeFocused();
    await expect(status(page)).toHaveText(said);
    await expect(page.getByTestId('status-undo')).toHaveText('Undo');
    // No timer closes it.
    await page.waitForTimeout(3000);
    await expect(popup).toBeVisible();
    // Its Undo follows the checkbox in the Tab order, and takes the edit back.
    await page.keyboard.press('Tab');
    await expect(popup.getByRole('button', { name: 'Undo' })).toBeFocused();
    await page.keyboard.press('Enter');
    await expect.poll(() => marks(page, 'G2')).toEqual(['contract']);
    await expect(popup).toBeHidden();
    await expect(box(page)).toBeFocused();
    await expect(box(page)).not.toBeChecked();
    await expect(status(page)).toHaveText('Undone.');
    await expect(page.getByTestId('status-undo')).toHaveCount(0);
  });

  test('the popup closes on Escape and on a press elsewhere; the status line’s Undo stays until the next edit', async ({ page }) => {
    await opened(page);
    await select(page, 'G2');
    const popup = page.getByTestId('element-undeveloped-consequence');
    await box(page).focus();
    await page.keyboard.press('Space');
    await expect(popup).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(popup).toBeHidden();
    await expect(box(page)).toBeFocused();
    expect((await hook(page)).selected).toBe('G2');
    // The status line still offers Undo, which takes it back.
    await page.getByTestId('status-undo').click();
    await expect.poll(() => marks(page, 'G2')).toEqual(['contract']);
    await expect(page.getByTestId('status-undo')).toHaveCount(0);
    // Again, and a press elsewhere closes it.
    await box(page).check();
    await expect(popup).toBeVisible();
    await page.getByTestId('element-type').click();
    await expect(popup).toBeHidden();
    // The next edit takes the status line's Undo away.
    await box(page).uncheck();
    await expect.poll(() => marks(page, 'G2')).toEqual([]);
    await expect(page.getByTestId('status-undo')).toHaveCount(0);
    await expect(popup).toBeHidden();
  });

  test('Undo takes back that edit only: pressed twice, or after a field left by its click', async ({ page }) => {
    await opened(page);
    await select(page, 'G2');
    const name = page.getByTestId('element-name');
    await name.fill('Renamed');
    await name.press('Enter');
    await expect.poll(() => revision(page)).toBe(2);
    await box(page).focus();
    await page.keyboard.press('Space');
    await expect.poll(() => revision(page)).toBe(3);
    // Pressed twice: the mark is taken back, and the name stays.
    await page.getByTestId('status-undo').dblclick();
    await expect.poll(() => marks(page, 'G2')).toEqual(['contract']);
    await page.waitForTimeout(500);
    await expect(name).toHaveValue('Renamed');
    expect(await revision(page)).toBe(4);
    // A name typed and not yet applied when Undo is clicked: the name is
    // applied as the field is left, and the mark, no longer the last edit, stays.
    await box(page).focus();
    await page.keyboard.press('Space');
    await expect.poll(() => marks(page, 'G2')).toEqual(['undeveloped']);
    await name.fill('Typed');
    await page.getByTestId('status-undo').click();
    await expect.poll(() => revision(page)).toBe(6);
    await page.waitForTimeout(500);
    expect(await revision(page)).toBe(6);
    expect(await marks(page, 'G2')).toEqual(['undeveloped']);
    await expect(name).toHaveValue('Typed');
  });

  test('a mark that replaces nothing has no popup and no Undo in the status line', async ({ page }) => {
    await opened(page);
    await select(page, 'G3');
    await box(page).uncheck();
    await expect.poll(() => marks(page, 'G3')).toEqual([]);
    await box(page).check();
    await expect.poll(() => marks(page, 'G3')).toEqual(['undeveloped']);
    await expect(status(page)).toHaveText('G3 marked as undeveloped.');
    await expect(page.getByTestId('element-undeveloped-consequence')).toBeHidden();
    await expect(page.getByTestId('status-undo')).toHaveCount(0);
  });
});
