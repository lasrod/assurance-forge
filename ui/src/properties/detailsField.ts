// Enter on the canvas (#1293): the focus to Element Properties.

import { shown } from './TextProperty';

/**
 * Focuses the first field of Element Properties (#1293, Enter on the
 * canvas), else what in it takes the focus first, as for a line; false while the panel is
 * not there, or still shows another element's details (inert).
 */
export function focusDetailsField(): boolean {
  // An element's details, or a line's, which have no fields of their own;
  // with nothing selected, the package open's (#1358).
  const panel = document.querySelector<HTMLElement>('[data-testid="element-properties"], [data-testid="relationship-properties"], [data-testid="module-line-properties"], [data-testid="package-properties"]');
  if (!panel || panel.inert) return false;
  // The first field that takes the focus: one in a closed section, or
  // hidden, is passed over, and one the focus did not reach.
  for (const fields of [
    'input:not([disabled]):not([type="hidden"]), textarea:not([disabled]), select:not([disabled])',
    'button:not([disabled]), a[href], summary, [tabindex="0"]',
  ]) {
    for (const field of panel.querySelectorAll<HTMLElement>(fields)) {
      if (!shown(field)) continue;
      field.focus();
      if (document.activeElement === field) return true;
    }
  }
  return false;
}
