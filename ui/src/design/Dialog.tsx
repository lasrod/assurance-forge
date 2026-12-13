// A stand-in for DATUM's Dialog with a toggletip by its title, until DATUM's
// has one (UT2 of docs/roadmap/ui-text.md; lasrod/datum-ui#95). A toggletip
// inside the title would join the dialog's name ("Add a module reference
// under G2 About module references"), so it is put first in the body and
// drawn on the title's line (standins.css).
//
// Since DATUM 0.4.0-rc.10 a dialog is described by its `description` alone,
// and without one by nothing (lasrod/datum-ui#159), as the APG's dialog
// pattern has a dialog of structured content: a form, a list, controls and
// status lines, whose title says what it is (#1139, #1148). An alert dialog
// without one DATUM describes by its body's paragraphs, a control inside
// them and all. The stand-in describes a dialog with a title tip, and every
// alert dialog, by the body's paragraphs' sentences, without any control in
// them, such as a (?) after a sentence (#1113): its message is its
// sentences, not a checkbox under them (the APG's alertdialog pattern).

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
 * form, a list), a dialog is described by nothing and an alert dialog by its body, as DATUM has it. DATUM
 * points an alert dialog at its paragraphs, a (?) in them and all, from a layout effect at each render of its
 * own: where a paragraph holds a control, pointed back as it does, in the same task, before assistive
 * technology reads it; where none does, DATUM's paragraphs are the sentences, and left as they are.
 */
function describedBySentences(said: HTMLElement | null) {
  const body = said?.parentElement;
  const dialog = body?.closest('[role="dialog"], [role="alertdialog"]');
  if (!said || !body || !dialog) return undefined;
  const point = () => {
    const paragraphs = [...body.children].filter((child) => child.tagName === 'P');
    const text = paragraphs
      .map(sentences)
      .filter((each) => each !== '')
      .join(' ');
    // Only when it changed: writing it is a change the observers see.
    if (said.textContent !== text) said.textContent = text;
    // An alert dialog's paragraphs with no control in them are its sentences already: DATUM's, left as they are.
    const alert = dialog.getAttribute('role') === 'alertdialog';
    const ours = text !== '' && (!alert || paragraphs.some((paragraph) => paragraph.querySelector(NOT_SAID) !== null));
    const by = dialog.getAttribute('aria-describedby');
    if (ours) {
      if (by !== said.id) dialog.setAttribute('aria-describedby', said.id);
    } else if (by === said.id) {
      const theirs = alert ? paragraphs.map((paragraph) => paragraph.id).filter(Boolean).join(' ') : '';
      if (theirs !== '') dialog.setAttribute('aria-describedby', theirs);
      else dialog.removeAttribute('aria-describedby');
    }
  };
  point();
  const watch = new MutationObserver(point);
  watch.observe(body, { childList: true, subtree: true, characterData: true });
  const held = new MutationObserver(point);
  held.observe(dialog, { attributes: true, attributeFilter: ['aria-describedby'] });
  return () => {
    watch.disconnect();
    held.disconnect();
    if (dialog.getAttribute('aria-describedby') === said.id) dialog.removeAttribute('aria-describedby');
  };
}

export function Dialog({ titleTip, className, children, ...props }: DialogProps) {
  const saidId = useId();
  // DATUM's own test of a description given: an alert dialog with one is described by it, as DATUM has it.
  const described = props.description !== undefined && props.description !== null && props.description !== false;
  // Last in the body and drawn nowhere, so it moves nothing; never given children, so its text is the stand-in's.
  const said = (titleTip || (props.role === 'alertdialog' && !described)) && <span hidden id={saidId} ref={describedBySentences} />;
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
