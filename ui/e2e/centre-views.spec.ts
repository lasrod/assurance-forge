// The views of the centre as a list App is given (docs/roadmap/interface-views.md):
// a second one, made for this test (src/testView.tsx, listed at
// `?views=test`), is offered, shown and left as the overview is, with no
// line of App for it.

import { expect, test, type Page } from '@playwright/test';

const EXAMPLE = 'assurance-forge-braking-example.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const choice = (page: Page, name: string) => page.getByRole('radio', { name, exact: true });
const view = (page: Page) => page.getByTestId('test-view');
const asked = async (page: Page) => Number(await view(page).getAttribute('data-asked'));

/** The case at `revision`, with its problems, which are read after the diagram and are a reason to ask the core again. */
async function settled(page: Page, revision: number) {
  await expect.poll(async () => (await hook(page))?.revision).toBe(revision);
  await expect.poll(() => page.evaluate(() => window.__assuranceForgeReads?.problems ?? null)).toBe(revision);
}

async function opened(page: Page, sample = EXAMPLE, views = '&views=test') {
  await page.goto(`/?sample=${sample}&lang=en${views}`);
  await settled(page, 1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

test('a second view is beside the first in the switch and in View, one is shown at a time, and each keeps its state', async ({ page }) => {
  await opened(page);
  const names = page.getByRole('radiogroup', { name: 'Shown in the centre' }).getByRole('radio');
  await expect(names).toHaveCount(3);
  await expect(view(page)).toBeHidden();

  await choice(page, 'Test view').check();
  await expect(view(page)).toBeVisible();
  await expect(page.getByTestId('overview')).toBeHidden();
  await view(page).getByRole('button', { name: 'Count 0' }).click();

  await choice(page, 'Overview').check();
  await expect(page.getByTestId('overview')).toBeVisible();
  await expect(view(page)).toBeHidden();
  await choice(page, 'Diagram').check();
  await expect(page.getByTestId('overview')).toBeHidden();

  // From View, with its state as it was.
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await expect(page.getByRole('menuitemradio', { name: 'Diagram' })).toBeChecked();
  await page.getByRole('menuitemradio', { name: 'Test view' }).click();
  await expect(view(page).getByRole('button', { name: 'Count 1' })).toBeVisible();
  await expect(choice(page, 'Test view')).toBeChecked();
});

test('hidden, it asks the core nothing at an edit, and shown again it does', async ({ page }) => {
  await opened(page);
  await choice(page, 'Test view').check();
  await expect.poll(() => asked(page)).toBe(1);
  await view(page).getByRole('button', { name: 'Show the last' }).click();
  await expect(view(page)).toBeHidden();
  await page.keyboard.press('Delete');
  await settled(page, 2);
  await page.keyboard.press('Control+z');
  await settled(page, 3);
  // Asked once for the two edits: when shown again.
  await choice(page, 'Test view').check();
  await expect.poll(() => asked(page)).toBe(2);
  await expect(view(page)).toHaveAttribute('data-asked', '2');
});

test('what it shows in the diagram leaves it, and the canvas has the focus', async ({ page }) => {
  await opened(page);
  await choice(page, 'Test view').check();
  await view(page).getByRole('button', { name: 'Show the last' }).click();
  await expect(view(page)).toBeHidden();
  await expect(choice(page, 'Diagram')).toBeChecked();
  await expect.poll(async () => (await hook(page)).selected).not.toBeNull();
  await expect(page.locator('.af-canvas-host')).toBeFocused();
});

test('each view says what it is offered for: in a pattern file, this one and not the overview', async ({ page }) => {
  await opened(page, 'pattern-file.sacm.xmi');
  await expect(choice(page, 'Overview')).toHaveCount(0);
  await choice(page, 'Test view').check();
  await expect(view(page)).toBeVisible();
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await expect(page.getByRole('menuitemradio', { name: 'Overview' })).toHaveAttribute('aria-disabled', 'true');
  await expect(page.getByRole('menuitemradio', { name: 'Test view' })).toBeChecked();
});

test('without it, the overview and the diagram are the choices', async ({ page }) => {
  await opened(page, EXAMPLE, '');
  await expect(page.getByRole('radiogroup', { name: 'Shown in the centre' }).getByRole('radio')).toHaveCount(2);
  await expect(choice(page, 'Test view')).toHaveCount(0);
});
