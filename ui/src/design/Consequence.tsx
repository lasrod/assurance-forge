// The popup at the control just used (UT3 of docs/roadmap/ui-text.md):
// DATUM's ConsequencePopover, informing, under the name and props the
// interface has used since U1, when it was a stand-in here.

import { ConsequencePopover } from '@assurance-forge/datum-react';
import type { ReactNode, RefObject } from 'react';
import type { AnchorRect } from './AnchoredTooltip';

export interface ConsequenceAction {
  label: string;
  onClick: () => void;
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
  /** What the action did, in one sentence. */
  children?: ReactNode;
  /** One, usually Undo. */
  action?: ConsequenceAction;
  /** Escape, the next interaction elsewhere, or its action. The product sets `open` to false, as it does on the next action. */
  onDismiss: () => void;
}

/**
 * What an action did besides what was clicked, said at the control:
 * non-modal, it takes no focus, and its sentence is said politely. F6 moves
 * to its action and back. Escape, the next interaction (a press, a key, a
 * wheel) and the next action close it; never a timer (WCAG 2.2.1). The
 * status line says the same with the same action, for whoever does not see
 * it.
 */
export function Consequence({ open, anchor, children, action, onDismiss }: ConsequenceProps) {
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
