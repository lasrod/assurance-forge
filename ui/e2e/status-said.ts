// What the status line's live region says (WCAG 4.1.3), as the specs listen
// for it: each message as it is put in the region, and whether assistive
// technology could hear it then. A region a question's dialog hides from it
// (aria-hidden on the page outside the dialog, or inert) says nothing, nor
// does one shown again in the same change that puts the message in it.

import type { Page } from '@playwright/test';

type Said = { text: string; heard: boolean };

/** Puts each message added to the status line's region in `window.__statusSaid`. */
function listen() {
  const start = () => {
    const said: Said[] = [];
    (window as unknown as { __statusSaid: Said[] }).__statusSaid = said;
    new MutationObserver((records) => {
      // A region shown again in this same change says nothing of what is
      // put in it with it: to assistive technology it already held it.
      const shownAgain = (region: Element) =>
        records.some(
          (record) =>
            record.type === 'attributes' &&
            record.oldValue !== null &&
            record.target instanceof Element &&
            !record.target.hasAttribute(record.attributeName!) &&
            record.target.contains(region),
        );
      for (const record of records) {
        for (const node of record.addedNodes) {
          const region = node.parentElement?.closest('[role="status"].datum-statusbar-message-text');
          if (!region || !node.textContent) continue;
          const hidden = region.closest('[aria-hidden="true"], [inert]') !== null;
          said.push({
            text: node.textContent,
            heard: !hidden && !shownAgain(region),
          });
        }
      }
    }).observe(document.documentElement, {
      childList: true,
      subtree: true,
      attributes: true,
      attributeOldValue: true,
      attributeFilter: ['inert', 'aria-hidden'],
    });
  };
  if (document.documentElement) start();
  else document.addEventListener('DOMContentLoaded', start);
}

/** Starts listening on the page as it is now, and on each it goes to after; `statusSaid` gives what was said since. */
export async function listenToStatus(page: Page) {
  await page.addInitScript(listen);
  await page.evaluate(listen);
}

/** Each message put in the status line's region since `listenToStatus`, with whether it could be heard. */
export const statusSaid = (page: Page) => page.evaluate(() => (window as unknown as { __statusSaid: Said[] }).__statusSaid);

/** The messages that could be heard. */
export const statusHeard = async (page: Page) => (await statusSaid(page)).filter((each) => each.heard).map((each) => each.text);
