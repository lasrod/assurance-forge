// What a screen reader is told without moving focus (#990): each time the
// text of a polite or assertive live region changes, as the specs record it
// from the DOM. A region is a `status`, `alert` or `log` role or an
// `aria-live` other than "off", the nearest one around a change; text inside
// `aria-hidden="true"`, hidden or inert is not in the accessibility tree, so
// it is not said.
// One record per region per frame, as a browser gathers a frame's changes
// into one announcement; an emptied region says nothing.

import type { Page } from '@playwright/test';

export interface Announcement {
  /** The region's role, or `live` for a bare `aria-live`. */
  region: string;
  /** What it says now, its whitespace collapsed. */
  text: string;
  /** The frame it was gathered in, counted from the page's start. */
  frame: number;
}

declare global {
  interface Window {
    __afAnnounced?: Announcement[];
  }
}

/** Starts recording before the page's own scripts run: call it before `page.goto`. */
export async function recordAnnouncements(page: Page): Promise<void> {
  await page.addInitScript(() => {
    const said: Announcement[] = [];
    window.__afAnnounced = said;
    const liveOf = (element: Element): Element | null => {
      for (let at: Element | null = element; at; at = at.parentElement) {
        const live = at.getAttribute('aria-live');
        if (live === 'off') return null;
        if (live === 'polite' || live === 'assertive') return at;
        const role = at.getAttribute('role');
        if (role === 'status' || role === 'alert' || role === 'log') return at;
      }
      return null;
    };
    /** The text the accessibility tree holds: without what is hidden from it. */
    const spoken = (node: Node): string => {
      if (node.nodeType === Node.TEXT_NODE) return node.textContent ?? '';
      if (!(node instanceof Element)) return '';
      if (node.getAttribute('aria-hidden') === 'true' || node.hasAttribute('hidden')) return '';
      if (node instanceof HTMLElement) {
        const style = getComputedStyle(node);
        if (style.display === 'none' || style.visibility === 'hidden') return '';
      }
      return [...node.childNodes].map(spoken).join('');
    };
    /** Whether the region itself is out of the accessibility tree, or inert. */
    const away = (region: Element): boolean => {
      for (let at: Element | null = region; at; at = at.parentElement) {
        if (at.getAttribute('aria-hidden') === 'true' || at.hasAttribute('hidden') || at.hasAttribute('inert')) return true;
      }
      return false;
    };
    const last = new Map<Element, string>();
    const changed = new Set<Element>();
    let pending = false;
    let frame = 0;
    const flush = () => {
      pending = false;
      frame += 1;
      for (const region of changed) {
        const text = away(region) ? '' : spoken(region).replace(/\s+/g, ' ').trim();
        const before = last.get(region) ?? '';
        last.set(region, text);
        if (text !== '' && text !== before) said.push({ region: region.getAttribute('role') ?? 'live', text, frame });
      }
      changed.clear();
    };
    const observer = new MutationObserver((mutations) => {
      for (const mutation of mutations) {
        const target = mutation.target instanceof Element ? mutation.target : mutation.target.parentElement;
        const region = target ? liveOf(target) : null;
        if (region) changed.add(region);
      }
      if (!pending && changed.size > 0) {
        pending = true;
        requestAnimationFrame(flush);
      }
    });
    const start = () => observer.observe(document.documentElement, { subtree: true, childList: true, characterData: true, attributes: true, attributeFilter: ['aria-hidden', 'hidden', 'style', 'class'] });
    if (document.documentElement) start();
    else document.addEventListener('DOMContentLoaded', start);
  });
}

/** What was said since the page opened, or since `from` records. */
export async function announced(page: Page, from = 0): Promise<Announcement[]> {
  return page.evaluate((at) => (window.__afAnnounced ?? []).slice(at), from);
}

/** How many records there are now: the `from` of what is said next. */
export async function announcedCount(page: Page): Promise<number> {
  return page.evaluate(() => (window.__afAnnounced ?? []).length);
}
