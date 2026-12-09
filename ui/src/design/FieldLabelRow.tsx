// A label row with no <label> in it: a text that names no control, such as
// a read-only property's name or a count, and the (?) after its last word,
// as DATUM draws a field's label row (.datum-field-label-row). A row that
// labels a control is DATUM's FieldLabel.

import type { ReactNode } from 'react';

export function FieldLabelRow({ children }: { children: ReactNode }) {
  return <div className="datum-field-label-row af-field-label-row">{children}</div>;
}
