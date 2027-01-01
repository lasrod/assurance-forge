// A dialog's form (#1244): Enter in a field does what the dialog's action
// does. With something missing the focus goes to the action instead, whose
// reason is its description and shows under it, as Use pattern…'s Ctrl+Enter
// does; nothing is submitted. `noValidate`, or the browser's own bubble would
// come first, in the browser's language and not the interface's. The Enter
// that takes an input method's word, as in Japanese, is no Enter here: the
// browser submits no form for it, and only its submit is heard.
//
// File a finding has no form: its first field searches the guidelines, where
// Enter would file, and its problem is prose, where Enter begins a line.

import { composing } from './composing';
import type { ComponentPropsWithRef, RefObject } from 'react';

type Props = Omit<ComponentPropsWithRef<'form'>, 'onSubmit' | 'noValidate' | 'action'> & {
  /** The dialog's action, where the focus goes while something is missing. */
  action?: RefObject<HTMLButtonElement | null>;
  /** Something the action needs is missing: it is unavailable and says what. */
  missing?: boolean;
  /** What the action does. */
  onDone: () => void;
};

export function DialogForm({ action, missing = false, onDone, children, ...rest }: Props) {
  const done = () => {
    if (missing) action?.current?.focus();
    else onDone();
  };
  return (
    <form
      {...rest}
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
        done();
      }}
      // From a field of several lines, where Enter begins a line.
      onKeyDown={(event) => {
        if (event.key !== 'Enter' || !(event.ctrlKey || event.metaKey) || composing(event.nativeEvent)) return;
        event.preventDefault();
        done();
      }}
    >
      {children}
      {/* What Enter in a field presses: the action is outside the form. */}
      <button type="submit" hidden />
    </form>
  );
}
