// The fields of Element Properties an action leaves the focus in, and the canvas it returns to.

import { SECOND_FIELD } from './ElementProperties';

/** A field of Element Properties that an action leaves ready to type in. */
export type TypedField = 'name' | 'statement' | 'location';

/** Focuses Element Properties' first field `field` of the element shown, its text selected. */
function typeInto(field: TypedField) {
  const input = document.querySelector<HTMLInputElement | HTMLTextAreaElement>(`[data-testid="element-${field}"]`);
  input?.focus();
  input?.select();
}

/**
 * The same, for Element Properties just turned on or its dock just opened:
 * tried again at the next frames until the field is there, for a few frames
 * at most.
 */
export function typeIntoSoon(field: TypedField, frames = 10) {
  if (document.querySelector(`[data-testid="element-${field}"]`) || frames <= 0) typeInto(field);
  else requestAnimationFrame(() => typeIntoSoon(field, frames - 1));
}

/** Focuses the diagram's canvas: its host, which takes its focus (#1293). */
export function focusCanvas() {
  document.querySelector<HTMLElement>('.af-canvas-host')?.focus({ preventScroll: true });
}

/**
 * The statement's field in the second language, where one is seen and can be
 * typed in: not a read-only element's, whose text is no field, nor one in a
 * closed section (`hidden`, which WebKit's checkVisibility reads as visible).
 * Asked while a dialog is open too, which makes the page behind it inert.
 */
export function secondField(): HTMLTextAreaElement | null {
  const field = document.querySelector(`[data-testid="${SECOND_FIELD}"]`);
  return field instanceof HTMLTextAreaElement && !field.readOnly && field.closest('[hidden]') === null && field.checkVisibility({ visibilityProperty: true }) ? field : null;
}
