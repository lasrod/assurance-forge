// A stand-in for DATUM's Dialog with a toggletip by its title, until DATUM's
// has one (UT2 of docs/roadmap/ui-text.md; lasrod/datum-ui#95), and with what
// it is described by, until DATUM says so itself (lasrod/datum-ui#159). A
// toggletip inside the title would join the dialog's name ("Add a module
// reference under G2 About module references"), so it is put first in the
// body and drawn on the title's line (standins.css).
//
// DATUM describes a dialog by its `description`, a sentence it draws first
// in the body, and without one by its whole body, controls, lists and all,
// which a screen reader reads as it opens (#1148). The stand-in never lets it:
// a dialog with a title tip is described by the body's paragraphs' sentences,
// without any control in them, such as a (?) after a sentence (#1113), and an
// alert dialog so too, with a tip or without: its message is its sentences,
// not a checkbox under them (the APG's alertdialog pattern). Any other dialog
// is described by its `description` when it has one, and otherwise by
// nothing, as the APG's dialog pattern has a dialog of structured content: a
// form, a list, controls and status lines, whose title says what it is
// (#1139, #1148).

import { Dialog as DatumDialog } from '@assurance-forge/datum-react';
import { useId, type ComponentProps, type ReactNode } from 'react';

type DatumProps = Omit<ComponentProps<typeof DatumDialog>, 'children'> & {
  /** None where its `description` is its whole message. */
  children?: ReactNode;
};

export type DialogProps =
  | (DatumProps & { titleTip?: undefined })
  | (Omit<DatumProps, 'description'> & {
      /**
       * A `HelpTip` about what the dialog is, shown after its title's last word. Never with a `description`,
       * which DATUM draws first in the body, where the tip must be to be drawn on the title's line: such a
       * dialog is described by its sentences.
       */
      titleTip: ReactNode;
      description?: never;
    });

/** What a paragraph holds that is no sentence of it: a control, a toggletip and its text, what is hidden. */
const NOT_SAID =
  '.datum-toggletip, button, a, input, select, textarea, [role="button"], [role="link"], [role="checkbox"], [hidden], [aria-hidden="true"]';

/** A paragraph's sentences: its text without its controls, such as a (?) inside it (#1113). */
function sentences(paragraph: Element): string {
  const copy = paragraph.cloneNode(true) as Element;
  copy.querySelectorAll(NOT_SAID).forEach((control) => control.remove());
  // The word joiner a toggletip keeps by the last word is no word.
  return (copy.textContent ?? '')
    .replace(/[\u200B-\u200D\u2060\uFEFF]/g, '')
    .replace(/\s+/g, ' ')
    .trim();
}

/**
 * From a hidden element last in the body, which it fills: the dialog described by the body's paragraphs'
 * sentences alone, never by a control in or under them, kept so while they come, go and change. With none (a
 * form, a list), a dialog is described by nothing, as the APG's dialog pattern says, and an alert dialog by
 * its body, as DATUM has it, since it must be described.
 */
function describedBySentences(said: HTMLElement | null) {
  const body = said?.parentElement;
  const dialog = body?.closest('[role="dialog"], [role="alertdialog"]');
  if (!said || !body || !dialog) return undefined;
  const point = () => {
    const text = [...body.children]
      .filter((child) => child.tagName === 'P')
      .map(sentences)
      .filter((each) => each !== '')
      .join(' ');
    // Only when it changed: writing it is a change the observer sees.
    if (said.textContent !== text) said.textContent = text;
    if (text !== '') dialog.setAttribute('aria-describedby', said.id);
    else if (dialog.getAttribute('role') === 'alertdialog') dialog.setAttribute('aria-describedby', body.id);
    else dialog.removeAttribute('aria-describedby');
  };
  point();
  const watch = new MutationObserver(point);
  watch.observe(body, { childList: true, subtree: true, characterData: true });
  return () => {
    watch.disconnect();
    // DATUM's again, should the dialog stay on without the stand-in.
    if (dialog.isConnected) dialog.setAttribute('aria-describedby', body.id);
  };
}

/**
 * From a hidden element in the body: the dialog described by nothing, kept so should DATUM write its
 * description again (a re-render with another value), and DATUM's again once it has a description.
 */
function describedByNothing(said: HTMLElement | null) {
  const dialog = said?.parentElement?.closest('[role="dialog"], [role="alertdialog"]');
  if (!dialog) return undefined;
  // DATUM's latest value, given back without the stand-in.
  let datums = dialog.getAttribute('aria-describedby');
  dialog.removeAttribute('aria-describedby');
  const watch = new MutationObserver(() => {
    const written = dialog.getAttribute('aria-describedby');
    if (written === null) return;
    datums = written;
    dialog.removeAttribute('aria-describedby');
  });
  watch.observe(dialog, { attributes: true, attributeFilter: ['aria-describedby'] });
  return () => {
    watch.disconnect();
    if (dialog.isConnected && datums) dialog.setAttribute('aria-describedby', datums);
  };
}

export function Dialog({ titleTip, className, children, ...props }: DialogProps) {
  const saidId = useId();
  // DATUM's own test of a description given.
  const described = props.description !== undefined && props.description !== null && props.description !== false;
  // Last in the body and drawn nowhere, so it moves nothing; never given children, so its text is the stand-in's.
  // An alert dialog is always described: its message is what it asks.
  const said =
    titleTip || props.role === 'alertdialog' ? (
      <span hidden id={saidId} ref={describedBySentences} />
    ) : (
      !described && <span hidden ref={describedByNothing} />
    );
  if (!titleTip) {
    return (
      <DatumDialog {...props} className={className}>
        {children}
        {said}
      </DatumDialog>
    );
  }
  return (
    <DatumDialog {...props} className={['af-dialog-titled', className].filter(Boolean).join(' ')}>
      <span className="af-dialog-title-tip">{titleTip}</span>
      {children}
      {said}
    </DatumDialog>
  );
}
