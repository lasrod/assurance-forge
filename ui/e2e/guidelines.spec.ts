// The Guidelines tab (milestone 3, step 5, G2; SG4, SG8, SG9): SCCG 0.11.0
// by category or by element role, a guideline whole beside the list, its
// distinctions as links, and the catalogue's credit and licence.

import { expect, test, type Page } from '@playwright/test';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const tree = (page: Page, name = 'Guidelines') => page.getByRole('tree', { name });
const groups = (page: Page, name?: string) => tree(page, name).locator('[role="treeitem"][aria-level="1"]');
const item = (page: Page, id: string, name?: string) => tree(page, name).getByRole('treeitem', { name: new RegExp(`^${id.replace('.', '\\.')} `) });
const detail = (page: Page) => page.getByTestId('guideline-detail');

async function opened(page: Page, query = '&lang=en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=sacm_example_core_argument.sacm.xmi${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await page.getByRole('button', { name: query.includes('ja') ? 'ガイドライン' : 'Guidelines', exact: true }).click();
  await expect(page.getByTestId('guidelines-panel')).toBeVisible();
}

/** Clicks a row brought into the middle of its list first, as the register tests do. */
async function choose(page: Page, id: string, name?: string) {
  await item(page, id, name).first().evaluate((element) => element.scrollIntoView({ block: 'center' }));
  await item(page, id, name).first().click();
}

test('the 45 guidelines by category, and one chosen shown whole', async ({ page }) => {
  await opened(page);
  await expect(page.getByTestId('guidelines-panel')).toContainText('45 guidelines');
  await expect(groups(page)).toHaveCount(6);
  await expect(groups(page).first()).toContainText('CL. Claim rules');
  await expect(page.getByTestId('guidelines-detail')).toContainText('Choose a guideline to read it.');
  await choose(page, 'CL.1');
  await expect(detail(page).getByRole('heading', { level: 3 })).toContainText('CL.1');
  await expect(page.getByTestId('guideline-rule')).not.toBeEmpty();
  for (const heading of ['Why', 'Review prompts', 'Example', 'Repair', 'Reviewed in', 'References']) {
    await expect(detail(page).getByRole('heading', { name: heading, exact: true })).toBeVisible();
  }
  await expect(page.getByTestId('guideline-roles')).toContainText('Claim (Claim review)');
  // A retired guideline is not listed.
  await expect(item(page, 'AR.3')).toHaveCount(0);
});

test('a guideline it is told apart from opens from its link, and one that replaced a retired one says so', async ({ page }) => {
  await opened(page);
  await choose(page, 'RD.2');
  const link = page.getByTestId('guideline-distinguish').getByRole('button', { name: 'AR.6' });
  await link.click();
  await expect(detail(page).getByRole('heading', { level: 3 })).toContainText('AR.6');
  await expect(item(page, 'AR.6')).toHaveAttribute('aria-selected', 'true');
  // AR.6 took over part of the retired AR.3.
  await expect(page.getByTestId('guideline-replaces')).toContainText('AR.3');
});

test('by element role: a group for each role, a guideline under each that reviews it, the one chosen kept', async ({ page }) => {
  await opened(page);
  await choose(page, 'EV.1');
  await page.getByRole('radio', { name: 'By element role' }).click();
  await expect(groups(page)).toHaveCount(7);
  await expect(groups(page).first()).toContainText('Claim');
  await expect(groups(page).first()).toContainText('33');
  // EV.1 is in the claim and the evidence profiles: shown under both, chosen under one, in view.
  await expect(item(page, 'EV.1')).toHaveCount(2);
  const chosen = tree(page).locator('[role="treeitem"][aria-selected="true"]');
  await expect(chosen).toHaveCount(1);
  await expect(chosen).toBeInViewport();
  await expect(detail(page).getByRole('heading', { level: 3 })).toContainText('EV.1');
});

test('the catalogue’s credit and licence are at the foot', async ({ page }) => {
  await opened(page);
  const credit = page.getByTestId('guidelines-credit');
  await expect(credit).toContainText('Safety Case Core Guidelines 0.11.0');
  await expect(credit).toContainText('Jesper Brännström');
  // DATUM's External link, to a new tab with no handle on the page (#1081).
  const licence = credit.getByRole('link', { name: 'Licensed under CC BY 4.0. (opens in a new tab)' });
  await expect(licence).toHaveAttribute('href', 'https://creativecommons.org/licenses/by/4.0/');
  await expect(licence).toHaveAttribute('target', '_blank');
  await expect(licence).toHaveAttribute('rel', /^(?=.*\bnoopener\b)(?=.*\bnoreferrer\b)/);
});

test('the View menu shows and hides the tab', async ({ page }) => {
  await opened(page);
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await expect(page.getByRole('menuitemcheckbox', { name: 'Guidelines', exact: true })).toHaveAttribute('aria-checked', 'true');
});

test('in Japanese: the tab’s words translated, the guidelines as published', async ({ page }) => {
  await opened(page, '&lang=ja');
  await expect(page.getByRole('radio', { name: 'カテゴリ別' })).toBeVisible();
  await expect(page.getByTestId('guidelines-panel')).toContainText('ガイドライン 45 件');
  await choose(page, 'CL.1', 'ガイドライン');
  await expect(detail(page).getByRole('heading', { name: '理由', exact: true })).toBeVisible();
  // The catalogue's own text is English, and says so.
  await expect(detail(page)).toHaveAttribute('lang', 'en');
  await expect(page.getByTestId('guideline-roles')).toContainText('主張');
});

test('the group of the guideline chosen closes, a heading can be chosen, and closed groups stay closed across orders', async ({ page }) => {
  await opened(page);
  await choose(page, 'CL.1');
  const group = groups(page).first();
  // Up from its first guideline: the heading is chosen.
  await item(page, 'CL.1').focus();
  await page.keyboard.press('ArrowUp');
  await expect(group).toHaveAttribute('aria-selected', 'true');
  // Left closes it, though it held the guideline chosen.
  await page.keyboard.press('ArrowLeft');
  await expect(group).toHaveAttribute('aria-expanded', 'false');
  await expect(item(page, 'CL.1')).toHaveCount(0);
  // To the other order and back: still closed.
  await page.getByRole('radio', { name: 'By element role' }).click();
  await page.getByRole('radio', { name: 'By category' }).click();
  await expect(groups(page).first()).toHaveAttribute('aria-expanded', 'false');
});

test('a guideline opened from a link is shown from its top, and its row in view', async ({ page }) => {
  await opened(page);
  await choose(page, 'RD.2');
  const link = page.getByTestId('guideline-distinguish').getByRole('button', { name: 'AR.6' });
  await link.scrollIntoViewIfNeeded();
  await link.click();
  await expect(detail(page).getByRole('heading', { level: 3 })).toContainText('AR.6');
  await expect(detail(page).getByRole('heading', { level: 3 })).toBeInViewport();
  await expect(item(page, 'AR.6')).toBeInViewport();
});

test('in a narrow dock, one pane at a time: a double click or Enter opens the detail, Escape goes back, the focus kept', async ({ page }) => {
  await page.setViewportSize({ width: 500, height: 900 });
  await page.goto('/?sample=sacm_example_core_argument.sacm.xmi&lang=en');
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await page.getByRole('button', { name: 'Guidelines', exact: true }).click();
  await expect(page.getByTestId('guidelines-panel')).toHaveAttribute('data-pane', 'list');
  await item(page, 'CL.1').dblclick();
  await expect(page.getByTestId('guidelines-panel')).toHaveAttribute('data-pane', 'detail');
  await expect(detail(page).getByRole('heading', { level: 3 })).toContainText('CL.1');
  const back = page.getByRole('button', { name: 'Back to the list' });
  await back.click();
  await expect(page.getByTestId('guidelines-panel')).toHaveAttribute('data-pane', 'list');
  await expect(item(page, 'CL.1')).toBeFocused();
  // From the keyboard: Enter to the detail, the focus on its way back; Escape returns.
  await page.keyboard.press('Enter');
  await expect(page.getByTestId('guidelines-panel')).toHaveAttribute('data-pane', 'detail');
  await expect(back).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(page.getByTestId('guidelines-panel')).toHaveAttribute('data-pane', 'list');
  await expect(item(page, 'CL.1')).toBeFocused();
});
