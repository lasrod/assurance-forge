// The popup at the control just used (UT3 of docs/roadmap/ui-text.md):
// DATUM's ConsequencePopover, informing, under the name and props the
// interface has used since U1, when it was a stand-in here.

import { ConsequencePopover } from '@assurance-forge/datum-react';
import { useLayoutEffect, useState, type ReactNode, type RefObject } from 'react';
import type { AnchorRect } from './AnchoredTooltip';

export interface ConsequenceAction {
  label: string;
  onClick: () => void;
}

/** Confirming instead of informing: it waits for the person's answer (DATUM decision 0036). */
export interface ConsequenceConfirm {
  /** A verb, the action's own: "Cancel review", not OK. */
  label: string;
  /** The answer that keeps things as they are: never "Cancel" beside an action named so. */
  keepLabel: string;
  onConfirm: () => void;
  /** Focus starts on the answer that keeps things as they are. */
  risky?: boolean;
}

export interface ConsequenceProps {
  /** Keep it mounted and switch this, so its live region is in the page before its text. */
  open: boolean;
  /**
   * The control that was used: it is shown beside it. Or a rectangle in
   * client px, where there is no control: the place on the canvas that a
   * node, or the point its menu opened at, is drawn.
   */
  anchor: RefObject<HTMLElement | null> | AnchorRect | null;
  /** What the action did, or will do, in one sentence. */
  children?: ReactNode;
  /** One, usually Undo. Not with `confirm`. */
  action?: ConsequenceAction;
  /**
   * Asks before the action instead of saying what it did: a non-modal
   * dialog named by its sentence, which takes focus and returns it to the
   * control (RP5 of docs/roadmap/review-progress.md).
   */
  confirm?: ConsequenceConfirm;
  /** Escape, the next interaction elsewhere, either answer, or its action. The product sets `open` to false, as it does on the next action. */
  onDismiss: () => void;
}

/**
 * What an action did besides what was clicked, said at the control:
 * non-modal, it takes no focus, and its sentence is said politely. F6 moves
 * to its action and back. Escape, the next interaction (a press, a key, a
 * wheel) and the next action close it; never a timer (WCAG 2.2.1). The
 * status line shows the same with the same action, for whoever does not see
 * it, and leaves saying it to the popup (#990). With `confirm` it asks first instead: it takes focus, waits for an
 * answer, and Escape or a press outside keeps things as they are.
 */
export function Consequence({ open, anchor, children, action, confirm, onDismiss }: ConsequenceProps) {
  useListeningOnceDrawn(open, !!confirm, !!action);
  if (confirm) {
    return (
      <ConsequencePopover
        open={open}
        anchor={anchor}
        message={children}
        mode="confirm"
        confirmLabel={confirm.label}
        cancelLabel={confirm.keepLabel}
        onConfirm={confirm.onConfirm}
        risky={confirm.risky}
        onClose={onDismiss}
      />
    );
  }
  return (
    <ConsequencePopover
      open={open}
      anchor={anchor}
      message={children}
      undo={action ? { label: action.label, onUndo: action.onClick } : undefined}
      onClose={onDismiss}
    />
  );
}

/**
 * DATUM's popover listens for Escape and the next interaction from the
 * moment it is drawn since 0.4.0-rc.10 (lasrod/datum-ui#152), but for F6,
 * which reaches its action, still in an effect, which React runs after the
 * browser may already have painted it and handled input: an F6 in between
 * was lost (#1125; lasrod/datum-ui#176). An update from a layout effect is
 * rendered at once, before the browser paints, and React runs the effects
 * still waiting before it renders an update: so the popover listens from
 * the moment it is drawn, and again when an open popup starts or stops
 * asking, or gains or loses its action, which those listeners depend on.
 * Goes when DATUM listens for F6 from a layout effect too.
 */
function useListeningOnceDrawn(open: boolean, confirming: boolean, acting: boolean) {
  const [, rendered] = useState(0);
  useLayoutEffect(() => {
    if (open) rendered((count) => count + 1);
  }, [open, confirming, acting]);
}
