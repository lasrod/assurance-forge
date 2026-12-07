// A field's label with its (?) straight after the word, laid out as DATUM's
// Field lays out its own (.datum-field-label-row): the toggletip's hit area
// keeps above the control under it, and only DATUM's 8px is before the
// glyph. Until DATUM has a multi-line field with a toggletip, the
// interface's own text fields (TextProperty) use it.

import type { ReactNode } from 'react';

export function FieldLabelRow({ children }: { children: ReactNode }) {
  return <div className="datum-field-label-row af-field-label-row">{children}</div>;
}
