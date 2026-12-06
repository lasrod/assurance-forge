// The (?) toggletip (UT2 of docs/roadmap/ui-text.md): DATUM's Toggletip,
// under the name and props the interface has used since U1, when it was a
// stand-in here.

import { Toggletip } from '@assurance-forge/datum-react';

export interface HelpTipProps {
  /** The button's accessible name: what it is about, such as "About Undeveloped". */
  label: string;
  /** Plain text, a short sentence. Nothing interactive: a link or a button belongs beside it. */
  text: string;
  /** `warning` for a state that needs attention: a warning sign in place of the (?). */
  tone?: 'info' | 'warning';
  /**
   * A warning's text starts with this, punctuation and all ("Warning:", "注意："), so it does not rest
   * on the sign's colour alone. Localised: DATUM's own is English.
   */
  warningLead?: string;
  /** The text's language, where it is not the interface's: a catalogue's English, say. */
  lang?: string;
  'data-testid'?: string;
}

/**
 * A (?) button, or a warning sign, that shows `text` beside it. Click, Enter
 * or Space opens it and closes it again; it also opens when the pointer
 * rests on the button, and stays while the pointer is on the button or the
 * text (WCAG 1.4.13). Escape, a press outside and the focus leaving close
 * it, and focus stays on the button. Its text is a polite live region, in
 * the page from the start, so a screen reader says it without the focus
 * moving. One is open at a time.
 *
 * Put it straight after the word it is about: DATUM joins it to that word,
 * so it never wraps alone.
 */
export function HelpTip({ label, text, tone = 'info', warningLead, lang, 'data-testid': testId }: HelpTipProps) {
  return (
    <span className="af-help-tip" data-testid={testId}>
      <Toggletip label={label} variant={tone} warningLead={warningLead}>
        {lang ? <span lang={lang}>{text}</span> : text}
      </Toggletip>
    </span>
  );
}
