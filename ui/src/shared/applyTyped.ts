// A shortcut pressed in a field, such as Ctrl+S (#1958): what is typed is
// applied, as on leaving the field, and the person goes on typing there.

/** The field being applied where it is, its blur not a leaving. */
let applying: Element | null = null;

/** Whether the blur `field` hears now is this shortcut's: the focus comes back to it, and what is typed goes on. */
export const appliedInPlace = (field: Element | null | undefined): boolean => !!field && field === applying;

/**
 * Has the field `target` is apply what it holds, by leaving it, and gives it
 * the focus and the caret back at once (WCAG 2.4.3). Nothing for any other
 * element. A field asks {@link appliedInPlace} as it hears the blur, to keep
 * showing the text as typed. One that closes as it applies, as a description
 * left empty, gives the focus to what stands in its place itself.
 */
export function applyTyped(target: Element) {
  if (!(target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement)) return;
  // Null for a kind of field with no caret, as a checkbox.
  const { selectionStart, selectionEnd, selectionDirection } = target;
  applying = target;
  try {
    target.blur();
  } finally {
    applying = null;
  }
  if (!target.isConnected) return;
  target.focus({ preventScroll: true });
  if (selectionStart !== null) target.setSelectionRange(selectionStart, selectionEnd, selectionDirection ?? undefined);
}
