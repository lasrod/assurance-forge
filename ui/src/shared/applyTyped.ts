// A shortcut pressed in a field, such as Ctrl+S (#1958): what is typed is
// applied, as on leaving the field, and the person goes on typing there.

/**
 * Has the field `target` is apply what it holds, by leaving it, and gives it
 * the focus and the caret back at once (WCAG 2.4.3). Nothing for any other
 * element. A field that closes as it applies has gone by its next drawing,
 * with nothing to give back.
 */
export function applyTyped(target: Element) {
  if (!(target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement)) return;
  // Null for a kind of field with no caret, as a checkbox.
  const { selectionStart, selectionEnd, selectionDirection } = target;
  target.blur();
  if (!target.isConnected) return;
  target.focus({ preventScroll: true });
  if (selectionStart !== null) target.setSelectionRange(selectionStart, selectionEnd, selectionDirection ?? undefined);
}
