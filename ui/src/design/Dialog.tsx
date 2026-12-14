// A stand-in for DATUM's Dialog with a toggletip by its title, until DATUM's
// has one (UT2 of docs/roadmap/ui-text.md; lasrod/datum-ui#95). A toggletip
// inside the title would join the dialog's name ("Add a module reference
// under G2 About module references"), so it is put first in the body and
// drawn on the title's line (standins.css).
//
// Since DATUM 0.4.0-rc.10 a dialog is described by its `description` alone,
// and without one by nothing (lasrod/datum-ui#159), as the APG's dialog
// pattern has a dialog of structured content: a form, a list, controls and
// status lines, whose title says what it is (#1139, #1148). A dialog with a
// title tip can have no `description`, so the stand-in describes it by the
// body's paragraphs' sentences, without any control in them, such as a (?)
// after a sentence (#1113). An alert dialog DATUM describes by its
// paragraphs' words without their controls since 0.4.0-rc.12
// (lasrod/datum-ui#175), with or without a title tip: the APG's alertdialog
// pattern, its message its sentences, not a checkbox under them.
//
// Every dialog of the interface is this one, so it is also where each gives
// the focus back as it closes (#1242, returnFocus.ts): to what opened it, or
// to what is left round that. A dialog that puts it elsewhere names where,
// with its own `returnFocus`.

import { Dialog as DatumDialog } from '@assurance-forge/datum-react';
import { useId, type ComponentProps, type ReactNode } from 'react';
import { useReturnFocus } from './returnFocus';

type DatumProps = ComponentProps<typeof DatumDialog>;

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
 * form, a list), it is described by nothing.
 */
function describedBySentences(said: HTMLElement | null) {
  const body = said?.parentElement;
  const dialog = body?.closest('[role="dialog"]');
  if (!said || !body || !dialog) return undefined;
  const point = () => {
    const text = [...body.children]
      .filter((child) => child.tagName === 'P')
      .map(sentences)
      .filter((each) => each !== '')
      .join(' ');
    // Only when it changed: writing it is a change the observer sees.
    if (said.textContent !== text) said.textContent = text;
    const by = dialog.getAttribute('aria-describedby');
    if (text !== '') {
      if (by !== said.id) dialog.setAttribute('aria-describedby', said.id);
    } else if (by === said.id) dialog.removeAttribute('aria-describedby');
  };
  point();
  const watch = new MutationObserver(point);
  watch.observe(body, { childList: true, subtree: true, characterData: true });
  return () => {
    watch.disconnect();
    if (dialog.getAttribute('aria-describedby') === said.id) dialog.removeAttribute('aria-describedby');
  };
}

export function Dialog({ titleTip, className, children, ...props }: DialogProps) {
  const saidId = useId();
  const returnFocus = useReturnFocus(props.open);
  if (!titleTip) {
    return (
      <DatumDialog returnFocus={returnFocus} {...props} className={className}>
        {children}
      </DatumDialog>
    );
  }
  // Last in the body and drawn nowhere, so it moves nothing; never given children, so its text is the stand-in's.
  // An alert dialog DATUM describes itself (lasrod/datum-ui#175).
  const said = props.role !== 'alertdialog' && <span hidden id={saidId} ref={describedBySentences} />;
  return (
    <DatumDialog returnFocus={returnFocus} {...props} className={['af-dialog-titled', className].filter(Boolean).join(' ')}>
      <span className="af-dialog-title-tip">{titleTip}</span>
      {children}
      {said}
    </DatumDialog>
  );
}
