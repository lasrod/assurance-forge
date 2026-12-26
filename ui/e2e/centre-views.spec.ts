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

test('an element it selects is in Element Properties, and the view stays with the focus, from a module that does not draw it too', async ({ page }) => {
  await opened(page);
  const select = view(page).getByRole('button', { name: 'Select the last' });
  const properties = page.getByRole('region', { name: 'Element Properties' });
  await choice(page, 'Test view').check();
  await select.press('Enter');
  await expect.poll(async () => (await hook(page)).selected).not.toBeNull();
  const last = (await hook(page)).selected;
  const whole = (await hook(page)).drawn.nodes;
  await expect(view(page)).toBeVisible();
  await expect(select).toBeFocused();
  await expect(properties.getByLabel('ID', { exact: true })).not.toHaveValue('');

  // A choice of the user's own leaves it, as before.
  await page.getByRole('treeitem', { name: /Goal G2/ }).first().click();
  await expect(view(page)).toBeHidden();

  // The diagram of a module without the element.
  await page.getByRole('treeitem', { name: /^Hazard analysis/ }).first().click();
  await expect.poll(() => page.evaluate(() => window.__assuranceForge!.drawn.nodes)).toBeLessThan(20);
  await choice(page, 'Test view').check();
  await select.press('Enter');
  await expect.poll(async () => (await hook(page)).selected).toBe(last);
  expect((await hook(page)).drawn.nodes).toBe(whole);
  await expect(view(page)).toBeVisible();
  await expect(select).toBeFocused();
  // Asked for while the whole case is still on its way, the one asked for last is selected, and the view stays.
  await page.getByRole('treeitem', { name: /^Hazard analysis/ }).first().click();
  await expect.poll(async () => (await hook(page)).drawn.nodes).toBeLessThan(whole);
  await choice(page, 'Test view').check();
  await view(page).evaluate((of) => {
    for (const name of ['Select the last', 'Select the first']) [...of.querySelectorAll('button')].find((each) => each.textContent === name)!.click();
  });
  await expect.poll(async () => (await hook(page)).drawn.nodes).toBe(whole);
  await expect.poll(async () => (await hook(page)).selected).not.toBeNull();
  expect((await hook(page)).selected).not.toBe(last);
  await expect(view(page)).toBeVisible();
  // And the next choice leaves it again.
  await page.getByRole('treeitem', { name: /Goal G2/ }).first().click();
  await expect(view(page)).toBeHidden();
});

test('what it holds is asked about before the file closes', async ({ page }) => {
  await opened(page);
  await choice(page, 'Test view').check();
  await view(page).getByRole('button', { name: 'Hold', exact: true }).click();
  const close = async () => {
    await page.getByRole('menuitem', { name: 'File', exact: true }).click();
    await page.getByRole('menuitem', { name: 'Close', exact: true }).click();
  };
  const asks = page.getByRole('alertdialog', { name: 'Save the changes to the count?' });
  await close();
  await asks.getByRole('button', { name: 'Cancel' }).click();
  await expect(view(page).getByRole('button', { name: 'Held' })).toBeVisible();
  await close();
  await asks.getByTestId('unsaved-save').click();
  await expect(view(page)).toHaveCount(0);
  await expect(page.getByRole('alertdialog')).toHaveCount(0);
});

test('its entry in a menu does what it says, and shows it, from the diagram and from another view', async ({ page }) => {
  await opened(page);
  const entry = async (name: string) => {
    await page.getByRole('menuitem', { name: 'Review', exact: true }).click();
    return page.getByRole('menu', { name: 'Review' }).getByRole('menuitem', { name });
  };
  await (await entry('Count Once More')).click();
  await expect(view(page).getByRole('button', { name: 'Count 1' })).toBeVisible();
  await expect(choice(page, 'Test view')).toBeChecked();
  await choice(page, 'Overview').check();
  await (await entry('Count Once More')).click();
  await expect(view(page).getByRole('button', { name: 'Count 2' })).toBeVisible();
  // After the overview's, in the order of the list.
  await page.getByRole('menuitem', { name: 'Review', exact: true }).click();
  const names = await page.getByRole('menu', { name: 'Review' }).getByRole('menuitem').allTextContents();
  const at = names.findIndex((name) => name.startsWith('Open Change File…'));
  expect(at).toBeGreaterThan(-1);
  expect(names[at + 1]).toContain('Count Once More');
});

test('an entry is unavailable, and says why, with no file open and where its view is not offered', async ({ page }) => {
  await page.goto('/?lang=en&views=test');
  const review = page.getByRole('menuitem', { name: 'Review', exact: true });
  const entry = (name: string) => page.getByRole('menu', { name: 'Review' }).getByRole('menuitem', { name });
  await review.click();
  for (const name of ['Open Change File…', 'Count Once More']) {
    await expect(entry(name)).toHaveAttribute('aria-disabled', 'true');
    await expect(entry(name)).toHaveAccessibleDescription('Open a file first.');
  }
  await opened(page, 'pattern-file.sacm.xmi');
  await review.click();
  await expect(entry('Open Change File…')).toHaveAccessibleDescription('Not for a pattern or its copy.');
  await expect(entry('Count Once More')).not.toHaveAttribute('aria-disabled', 'true');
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

test('the question whether an agent may read names what it reads of a view beside the case', async ({ page }) => {
  const PATTERN = 'pattern-file.sacm.xmi';
  const asks = async (views: string, sample = EXAMPLE) => {
    await opened(page, sample, `&agents=fake${views}`);
    await page.evaluate(() => window.__assuranceForgeAgents!.ask('claude-code', 'read', 'Claude Code'));
    return page.getByRole('alertdialog');
  };
  await expect(await asks('&views=test')).toContainText(`Allow Claude Code to read ${EXAMPLE} and its count?`);
  await expect(await asks('')).toContainText(`Allow Claude Code to read ${EXAMPLE}?`);
  // Nor of a view that is not offered for what is open.
  await expect(await asks('&views=argument')).toContainText(`${EXAMPLE} and its count?`);
  await expect(await asks('&views=test', PATTERN)).toContainText(`${PATTERN} and its count?`);
  await expect(await asks('&views=argument', PATTERN)).toContainText(`Allow Claude Code to read ${PATTERN}?`);
});
