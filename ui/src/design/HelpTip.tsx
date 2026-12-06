// The (?) toggletip (UT2 of docs/roadmap/ui-text.md): DATUM's Toggletip,
// under the name and props the interface has used since U1, when it was a
// stand-in here.

import { Toggletip } from '@assurance-forge/datum-react';
import { useEffect, useRef } from 'react';
import { closeTip } from './tip';

interface Common {
  /** The button's accessible name: what it is about, such as "About Undeveloped". */
  label: string;
  /** Plain text, a short sentence. Nothing interactive: a link or a button belongs beside it. */
  text: string;
  /** The text's language, where it is not the interface's: a catalogue's English, say. */
  lang?: string;
  /**
   * Whether Tab reaches it (true by default). In a list's row, only the
   * chosen row's is reached, so the list stays one stop and the one beside
   * it; a pointer opens any of them.
   */
  tabbable?: boolean;
  'data-testid'?: string;
}

export type HelpTipProps = Common &
  (
    | { tone?: 'info'; warningLead?: string }
    | {
        /** A state that needs attention: a warning sign in place of the (?). */
        tone: 'warning';
        /**
         * What its text starts with, punctuation and all ("Warning:", "注意："), so it does not rest on
         * the sign's colour alone. Localised: DATUM's own is English.
         */
        warningLead: string;
      }
  );

/**
 * A (?) button, or a warning sign, that shows `text` beside it. Click, Enter
 * or Space opens it and closes it again; it also opens when the pointer
 * rests on the button, and stays while the pointer is on the button or the
 * text (WCAG 1.4.13). Escape, a press outside and the focus leaving close
 * it, and focus stays on the button. Its text is a polite live region, in
 * the page from the start, so a screen reader says it without the focus
 * moving. One is open at a time, an unavailable control's reason included.
 *
 * Put it straight after the word it is about: DATUM joins it to that word,
 * so it never wraps alone.
 */
export function HelpTip({ label, text, tone = 'info', warningLead, lang, tabbable = true, 'data-testid': testId }: HelpTipProps) {
  const host = useRef<HTMLSpanElement>(null);
  // DATUM's toggletips keep one open among themselves; a reason open beside
  // one closes as it opens (and claimTip closes it the other way round).
  useEffect(() => {
    const button = host.current?.querySelector('button');
    if (!button) return;
    const watch = new MutationObserver(() => {
      if (button.getAttribute('aria-expanded') === 'true') closeTip();
    });
    watch.observe(button, { attributes: true, attributeFilter: ['aria-expanded'] });
    return () => watch.disconnect();
  }, []);
  // DATUM's Toggletip takes no tabIndex: set on its button.
  useEffect(() => {
    const button = host.current?.querySelector('button');
    if (button) button.tabIndex = tabbable ? 0 : -1;
  }, [tabbable]);
  return (
    <span ref={host} className="af-help-tip" data-testid={testId}>
      <Toggletip label={label} variant={tone} warningLead={warningLead}>
        {lang ? <span lang={lang}>{text}</span> : text}
      </Toggletip>
    </span>
  );
}
