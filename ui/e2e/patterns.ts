// DATUM's toggletip (UT2) and popup at a control (UT3), as the specs find
// them: both are drawn in the page's overlay layer, away from the control
// they belong to, so they are found from it or by DATUM's class.

import type { Locator, Page } from '@playwright/test';

/**
 * A toggletip's text: the live region its (?) button in `tip` controls,
 * which is what a screen reader is told as it opens, and empty while closed.
 */
export async function toggletipSaid(tip: Locator): Promise<Locator> {
  const id = await tip.getByRole('button').getAttribute('aria-controls');
  return tip.page().locator(`[id="${id}"]`);
}

/** The popup at a control that is open: there is one at a time. */
export const consequence = (page: Page) => page.locator('.datum-consequence[data-open]');

/**
 * An unavailable menu item's reason (UT5): the bubble beside the menu, which
 * its description names, and the live region after it, which is what a
 * screen reader is told when the item is chosen, and empty until then.
 */
export async function menuReason(item: Locator): Promise<{ shown: Locator; said: Locator }> {
  const id = (await item.getAttribute('aria-describedby'))!.split(' ').at(-1);
  const shown = item.page().locator(`[id="${id}"]`);
  return { shown, said: shown.locator('xpath=following-sibling::*[@data-testid="menu-reason-said"][1]') };
}
