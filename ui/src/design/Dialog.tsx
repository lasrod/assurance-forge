// Every dialog of the interface is this one: DATUM's, and where each gives the
// focus back as it closes (#1242, returnFocus.ts): to what opened it, or to
// what is left round that. A dialog that puts it elsewhere names where, with
// its own `returnFocus`.
//
// A (?) about what the dialog is goes in DATUM's `toggletip`, beside the
// title and outside the dialog's name. A dialog is described by its
// `description` alone, the sentence drawn first in it (#1148); an alert
// dialog without one by its paragraphs' words.

import { Dialog as DatumDialog } from '@assurance-forge/datum-react';
import type { ComponentProps } from 'react';
import { useReturnFocus } from './returnFocus';

export type DialogProps = ComponentProps<typeof DatumDialog> & {
  /**
   * Where the focus goes as it closes, when what opened it has gone: the
   * control a choice made in it brought (#1322), or null for the place
   * `useReturnFocus` finds.
   */
  focusAfter?: () => HTMLElement | null;
};

export function Dialog({ focusAfter, ...props }: DialogProps) {
  const returnFocus = useReturnFocus(props.open);
  return <DatumDialog returnFocus={focusAfter ? () => focusAfter() ?? returnFocus() : returnFocus} {...props} />;
}
