/** An input method owns the key even when WebKit has already ended
 * composition and only the key code identifies the conversion (#1054). */
export function composing(event: KeyboardEvent): boolean {
  return event.isComposing || event.keyCode === 229;
}
