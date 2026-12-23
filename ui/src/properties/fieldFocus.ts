// The fields of Element Properties an action leaves the focus in, and the canvas it returns to.

import { flushSync } from 'react-dom';
import type { LanguageSide } from '../languages/languageView';
import { SECOND_FIELD } from './ElementProperties';

/** A field of Element Properties that an action leaves ready to type in. */
export type TypedField = 'name' | 'statement' | 'location';

/** The first field `field` of the element shown, in the language the panel shows (#1454). */
export function typedField(field: TypedField, within: ParentNode = document) {
  return within.querySelector<HTMLInputElement | HTMLTextAreaElement>(`:is(input, textarea):is([data-testid="element-${field}"], [data-testid="element-${field}-second"])`);
}

/** The name, where it is written in another language than the panel shows: a row, not a field. */
const heldName = () => document.querySelector<HTMLElement>('[data-testid="element-name-held"]');

/**
 * Focuses it, its text selected. A name written in the other language is
 * shown in that one first (`choose`); one in neither has no field, and its
 * Replace command takes the focus.
 */
function typeInto(field: TypedField, choose: (side: LanguageSide) => void) {
  const held = field === 'name' && !typedField(field) ? heldName() : null;
  const side = held?.dataset.side as LanguageSide | undefined;
  if (side) flushSync(() => choose(side));
  const input = typedField(field);
  if (!input) {
    document.querySelector<HTMLElement>('[data-testid="element-name-replace"]')?.focus();
    return;
  }
  input.focus();
  input.select();
}

/**
 * The same, for Element Properties just turned on or its dock just opened:
 * tried again at the next frames until the field is there, for a few frames
 * at most.
 */
export function typeIntoSoon(field: TypedField, choose: (side: LanguageSide) => void, frames = 10) {
  if (typedField(field) || (field === 'name' && heldName()) || frames <= 0) typeInto(field, choose);
  else requestAnimationFrame(() => typeIntoSoon(field, choose, frames - 1));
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
