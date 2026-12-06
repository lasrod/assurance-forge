// A stand-in for an action beside a status message, such as the status
// line's Undo (UT3 of docs/roadmap/ui-text.md): DATUM's Status is a span
// and has no rule for one. When DATUM has it, this file goes and index.ts
// exports DATUM's in its place.

import type { ComponentPropsWithRef } from 'react';

/** A button beside a status message, in the status bar's type: what the message is about, done from there. */
export function StatusAction({ className, ...props }: Omit<ComponentPropsWithRef<'button'>, 'type'>) {
  return <button type="button" className={className ? `af-status-action ${className}` : 'af-status-action'} {...props} />;
}
