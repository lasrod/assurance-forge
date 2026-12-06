// A stand-in for DATUM's consequence popup, until DATUM has one (UT3 of
// docs/roadmap/ui-text.md): at the control just used, it says what the
// action changed besides what was clicked, with Undo. DATUM's Notice is not
// it: a Notice is for something the person did not do. When DATUM has it,
// this file goes and index.ts exports DATUM's in its place.

import { Button } from '@assurance-forge/datum-react';
import { useEffect, useRef, type ReactNode, type RefObject } from 'react';
import { usePlaced } from './tip';

export interface ConsequenceAction {
  label: string;
  onClick: () => void;
}

export interface ConsequenceProps {
  /** Keep it mounted and switch this, so its live region is in the page before its text. */
  open: boolean;
  /** The control that was used: it is shown beside it, and focus goes back to it. */
  anchor: RefObject<HTMLElement | null>;
  /** What the action did, in one sentence. */
  children?: ReactNode;
  /** One, usually Undo. */
  action?: ConsequenceAction;
  /** Escape, or a press elsewhere. The product sets `open` to false, as it does on the next action. */
  onDismiss: () => void;
  'data-testid'?: string;
}

/**
 * What an action did besides what was clicked, said at the control: non-modal,
 * it takes no focus, and its sentence is said politely. Its action follows
 * the control in the Tab order. Escape, a press elsewhere, and the next
 * action close it; never a timer (WCAG 2.2.1). The status line says the same
 * with the same action, for whoever does not see it.
 */
export function Consequence({ open, anchor, children, action, onDismiss, 'data-testid': testId }: ConsequenceProps) {
  const popup = useRef<HTMLDivElement>(null);
  const style = usePlaced(open, anchor, popup, children);
  const dismiss = useRef(onDismiss);
  dismiss.current = onDismiss;

  useEffect(() => {
    if (!open) return;
    const inside = (target: EventTarget | null) => target instanceof Node && popup.current?.contains(target) === true;
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      // From the popup or its control, Escape only closes it.
      if (inside(event.target) || (event.target instanceof Node && anchor.current?.contains(event.target))) {
        event.preventDefault();
        event.stopPropagation();
        if (inside(document.activeElement)) anchor.current?.focus();
      }
      dismiss.current();
    };
    const onDown = (event: PointerEvent) => {
      if (!inside(event.target)) dismiss.current();
    };
    window.addEventListener('keydown', onKey, true);
    window.addEventListener('pointerdown', onDown, true);
    return () => {
      window.removeEventListener('keydown', onKey, true);
      window.removeEventListener('pointerdown', onDown, true);
    };
  }, [open, anchor]);

  return (
    <>
      {/* In the page before its text, so the text is said when it comes. */}
      <span role="status" className="af-consequence-live">
        {open ? children : null}
      </span>
      <div ref={popup} popover="manual" hidden={!open} className="datum-popover af-consequence" style={style} data-testid={testId}>
        {open && (
          <>
            <p className="af-consequence-text">{children}</p>
            {action && (
              <Button
                variant="ghost"
                onClick={() => {
                  // The popup goes with what it said: the focus goes back to the control.
                  if (popup.current?.contains(document.activeElement)) anchor.current?.focus();
                  action.onClick();
                }}
              >
                {action.label}
              </Button>
            )}
          </>
        )}
      </div>
    </>
  );
}
