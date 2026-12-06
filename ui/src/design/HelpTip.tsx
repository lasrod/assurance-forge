// A stand-in for DATUM's toggletip, until DATUM has one (UT2 of
// docs/roadmap/ui-text.md): a (?) button, or a warning sign, whose short text
// shows when it is clicked, and on hover. It takes the place of a sentence
// that would otherwise stand under a control. When DATUM has it, this file
// goes and index.ts exports DATUM's in its place.

import { Button } from '@assurance-forge/datum-react';
import { CircleHelp, TriangleAlert } from 'lucide-react';
import { useRef, type FocusEvent } from 'react';
import { TipBubble, useTip } from './tip';

export interface HelpTipProps {
  /** The button's accessible name: what it is about, such as "About Undeveloped". */
  label: string;
  /** Plain text, a short sentence. Nothing interactive: a link or a button belongs beside it. */
  text: string;
  /** `warning` for a state that needs attention: a warning sign in place of the (?). */
  tone?: 'info' | 'warning';
  /** The text's language, where it is not the interface's: a catalogue's English, say. */
  lang?: string;
  'data-testid'?: string;
}

/**
 * A (?) button that shows `text` beside it. Click, Enter or Space opens it
 * and closes it again; it also opens when the pointer rests on the button,
 * and stays while the pointer is on the button or the text (WCAG 1.4.13).
 * Escape and a press outside close it, and focus stays on the button.
 * The text is put in a live region beside the button as it opens, so a
 * screen reader says it without the focus moving. One is open at a time.
 */
export function HelpTip({ label, text, tone = 'info', lang, 'data-testid': testId }: HelpTipProps) {
  const button = useRef<HTMLButtonElement>(null);
  const bubble = useRef<HTMLSpanElement>(null);
  const tip = useTip(button, bubble);
  const onBlur = (event: FocusEvent) => {
    // Left for another control, it closes; a press on the page outside closes it anyway.
    const to = event.relatedTarget;
    if (to instanceof Node && !bubble.current?.contains(to)) tip.close();
  };
  return (
    <span className="af-help-tip" data-testid={testId}>
      <Button
        ref={button}
        variant="ghost"
        iconOnly
        aria-label={label}
        icon={tone === 'warning' ? <TriangleAlert aria-hidden /> : <CircleHelp aria-hidden />}
        className="af-help-tip-button"
        data-tone={tone === 'warning' ? 'warning' : undefined}
        onClick={() => (tip.pinned ? tip.dismiss() : tip.pin())}
        onPointerEnter={tip.enter}
        onPointerLeave={tip.leave}
        onBlur={onBlur}
      />
      {/* In the page before its text, so the text is said when it comes. */}
      <span role="status" className="af-help-tip-live">
        {tip.open && (
          <TipBubble open anchor={button} bubble={bubble} role={null} tone={tone} onPointerEnter={tip.onTip} onPointerLeave={tip.leave}>
            {lang ? <span lang={lang}>{text}</span> : text}
          </TipBubble>
        )}
      </span>
    </span>
  );
}
