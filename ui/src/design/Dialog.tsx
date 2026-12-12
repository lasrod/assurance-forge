// A stand-in for DATUM's Dialog with a toggletip by its title, until DATUM's
// has one (UT2 of docs/roadmap/ui-text.md; lasrod/datum-ui#95). A toggletip
// inside the title would join the dialog's name ("Add a module reference
// under G2 About module references"), so it is put first in the body and
// drawn on the title's line (standins.css). DATUM describes the dialog by its
// whole body, which would then start with the tip's label, so the stand-in
// points the description at the body's paragraphs, its sentences, and at no
// control (#1113). An alert dialog is described so too, with a tip or
// without: its message is its sentences, not a checkbox under them (the
// APG's alertdialog pattern). Otherwise it is DATUM's Dialog as it is.

import { Dialog as DatumDialog } from '@assurance-forge/datum-react';
import type { ComponentProps, ReactNode } from 'react';

export type DialogProps = ComponentProps<typeof DatumDialog> & {
  /** A `HelpTip` about what the dialog is, shown after its title's last word. */
  titleTip?: ReactNode;
};

let paragraphsNamed = 0;

/**
 * From an element of the body: the dialog described by the body's paragraphs alone, kept so while they come
 * and go. With none (a form, a list), a dialog is described by nothing, as the APG's dialog pattern says,
 * and an alert dialog by its body, as DATUM has it, since it must be described.
 */
function describedByParagraphs(inBody: HTMLElement | null) {
  const body = inBody?.parentElement;
  const dialog = body?.closest('[role="dialog"], [role="alertdialog"]');
  if (!body || !dialog) return undefined;
  const point = () => {
    const ids = [...body.children]
      .filter((child) => child.tagName === 'P')
      .map((paragraph) => (paragraph.id ||= `af-dialog-paragraph-${(paragraphsNamed += 1)}`));
    if (ids.length > 0) dialog.setAttribute('aria-describedby', ids.join(' '));
    else if (dialog.getAttribute('role') === 'alertdialog') dialog.setAttribute('aria-describedby', body.id);
    else dialog.removeAttribute('aria-describedby');
  };
  point();
  const watch = new MutationObserver(point);
  watch.observe(body, { childList: true });
  return () => {
    watch.disconnect();
    // DATUM's again, should the dialog stay on without the stand-in.
    if (dialog.isConnected) dialog.setAttribute('aria-describedby', body.id);
  };
}

export function Dialog({ titleTip, className, children, ...props }: DialogProps) {
  if (!titleTip) {
    return (
      <DatumDialog {...props} className={className}>
        {children}
        {/* Last in the body and drawn nowhere, so it moves nothing. */}
        {props.role === 'alertdialog' && <span hidden ref={describedByParagraphs} />}
      </DatumDialog>
    );
  }
  return (
    <DatumDialog {...props} className={['af-dialog-titled', className].filter(Boolean).join(' ')}>
      <span className="af-dialog-title-tip" ref={describedByParagraphs}>
        {titleTip}
      </span>
      {children}
    </DatumDialog>
  );
}
