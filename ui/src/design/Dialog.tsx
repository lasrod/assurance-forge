// A stand-in for DATUM's Dialog with a toggletip by its title, until DATUM's
// has one (UT2 of docs/roadmap/ui-text.md). A toggletip inside the title
// would join the dialog's name ("Add a module reference under G2 About module
// references"), so it is put first in the body and drawn on the title's line
// (standins.css). Without `titleTip` it is DATUM's Dialog as it is.

import { Dialog as DatumDialog } from '@assurance-forge/datum-react';
import type { ComponentProps, ReactNode } from 'react';

export type DialogProps = ComponentProps<typeof DatumDialog> & {
  /** A `HelpTip` about what the dialog is, shown after its title's last word. */
  titleTip?: ReactNode;
};

export function Dialog({ titleTip, className, children, ...props }: DialogProps) {
  if (!titleTip) {
    return (
      <DatumDialog {...props} className={className}>
        {children}
      </DatumDialog>
    );
  }
  return (
    <DatumDialog {...props} className={['af-dialog-titled', className].filter(Boolean).join(' ')}>
      <span className="af-dialog-title-tip">{titleTip}</span>
      {children}
    </DatumDialog>
  );
}
