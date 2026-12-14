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

export type DialogProps = ComponentProps<typeof DatumDialog>;

export function Dialog(props: DialogProps) {
  const returnFocus = useReturnFocus(props.open);
  return <DatumDialog returnFocus={returnFocus} {...props} />;
}
