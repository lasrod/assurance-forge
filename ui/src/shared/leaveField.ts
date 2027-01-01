/** Leaves the text field with the keyboard, which applies what is typed in it, before it is asked what may be lost (#1744). */
export function leaveField(): void {
  const field = document.activeElement;
  if (field instanceof HTMLElement && field.matches('input, textarea')) field.blur();
}
