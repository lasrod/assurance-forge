// What the page's live regions say (WCAG 4.1.3), as the specs listen for
// it: each text put in a polite region (the status line's, `role="status"`,
// and each `aria-live` one), and whether assistive technology could hear it
// then. Text hidden from it (inert, or aria-hidden on it, on anything around
// it, as a modal dialog makes the page outside it, or on all it holds, as the
// status line's message is while a popup says it) says nothing, nor does
// text in a region shown again in the same change that puts the text in it,
// nor text hidden by the next frame.

import type { Page } from '@playwright/test';

type Said = { text: string; heard: boolean };

/** Puts each text added to a live region in `window.__statusSaid`. */
function listen() {
  const start = () => {
    const said: Said[] = [];
    (window as unknown as { __statusSaid: Said[] }).__statusSaid = said;
    new MutationObserver((records) => {
      // To assistive technology a region shown again in this change already held what is in it.
      const shownAgain = (node: Node) =>
        records.some(
          (record) =>
            record.type === 'attributes' &&
            record.oldValue !== null &&
            record.target instanceof Element &&
            !record.target.hasAttribute(record.attributeName!) &&
            record.target.contains(node),
        );
      // What of a node is said: its text without what it holds hidden, as the status line's message
      // hidden while a popup or a dialog says it (#990, #1133) inside the region that stays exposed.
      const audible = (node: Node) => {
        if (!(node instanceof Element)) return true;
        const copy = node.cloneNode(true) as Element;
        copy.querySelectorAll('[aria-hidden="true"], [inert]').forEach((each) => each.remove());
        return (copy.textContent ?? '').trim() !== '';
      };
      const put = (node: Node) => {
        const element = node instanceof Element ? node : node.parentElement;
        const region = element?.closest('[role="status"], [aria-live="polite"], [aria-live="assertive"]');
        if (!element || !region || !node.textContent) return;
        const hidden = () => element.closest('[aria-hidden="true"], [inert]') !== null || !audible(node);
        const entry = { text: node.textContent, heard: !hidden() && !shownAgain(node) };
        said.push(entry);
        // Hidden by the next frame, before the accessibility tree is updated: not heard either.
        requestAnimationFrame(() => {
          if (hidden()) entry.heard = false;
        });
      };
      for (const record of records) {
        if (record.type === 'characterData') put(record.target);
        else if (record.type === 'childList') record.addedNodes.forEach(put);
      }
    }).observe(document.documentElement, {
      childList: true,
      characterData: true,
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

/** Each text put in a live region since `listenToStatus`, with whether it could be heard. */
export const statusSaid = (page: Page) => page.evaluate(() => (window as unknown as { __statusSaid: Said[] }).__statusSaid);

/** The texts that could be heard. */
export const statusHeard = async (page: Page) => (await statusSaid(page)).filter((each) => each.heard).map((each) => each.text);
