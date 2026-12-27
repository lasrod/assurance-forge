// The fields of Element Properties an action leaves the focus in, and the canvas it returns to.

import { flushSync } from 'react-dom';
import type { LanguageSide } from '../languages/languageView';
import { SECOND_FIELD } from './ElementProperties';
import { FIELDS_OF, OPENS, samePlace, unappliedTexts, type UnappliedText } from './keptDraft';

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

/** Frames a panel is given to draw the field, before what may hide it is changed; and after that, before it is taken to have none. */
const DRAWN_IN = 10;
const NONE_IN = 120;

/**
 * Focuses the field that keeps `text`, once the question it was asked in has
 * closed and what shows it is drawn (S11, #1775). Where there is no field, what
 * opens one is pressed (`OPENS`): a name's Replace, or Add a description;
 * and then `other`, given where the text's language is not known, shows the
 * other one. With none after that, or in five seconds, `none` is called.
 * Given up once a key or the pointer is pressed.
 */
export function returnToField(text: UnappliedText, other: (() => void) | null, none: () => void) {
  const until = performance.now() + 5000;
  const { place } = text;
  const round = place && `[${FIELDS_OF}="${CSS.escape(place.whose)}"]`;
  let waited = 0;
  let stays = 0;
  let opened = false;
  let turned = other === null;
  let stopped = false;
  const stop = () => {
    stopped = true;
    window.removeEventListener('keydown', stop, true);
    window.removeEventListener('pointerdown', stop, true);
  };
  window.addEventListener('keydown', stop, true);
  window.addEventListener('pointerdown', stop, true);
  const look = () => {
    if (stopped) return;
    if (performance.now() > until) {
      stop();
      return none();
    }
    requestAnimationFrame(look);
    if (document.querySelector('[role="alertdialog"]')) return;
    const field = unappliedTexts().find((each) => each.field?.isConnected && (each.field === text.field || (place && each.place && samePlace(each.place, place))))?.field;
    if (field) {
      // In a section closed since, which is `hidden`.
      const closed = field.closest('[hidden]');
      if (closed?.id) document.querySelector<HTMLElement>(`[aria-controls="${CSS.escape(closed.id)}"][aria-expanded="false"]`)?.click();
      // Focused until it stays so: the dialog gives the focus back as it goes.
      if (document.activeElement !== field) field.focus();
      else if ((stays += 1) > 2) stop();
      return;
    }
    if (place && (!document.querySelector(round!) || (waited += 1) < DRAWN_IN)) return;
    const opener = opened || !place ? null : document.querySelector<HTMLElement>(`${round} [${OPENS}="${CSS.escape(place.what)}"]`);
    if (opener) {
      opened = true;
      waited = 0;
      opener.click();
    } else if (!turned && place) {
      turned = true;
      waited = 0;
      other?.();
    } else if (!place || waited > NONE_IN) {
      stop();
      none();
    }
  };
  requestAnimationFrame(look);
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
