// A stand-in for an overlay DATUM lacks: a notice that comes up at the
// window's corner to say something happened that the user did not do, such
// as an agent filing a proposal, and offers what to do about it. It takes no
// focus and blocks nothing: it is spoken politely, and stays until it is
// answered or dismissed. When DATUM has one, this file goes and index.ts
// exports DATUM's in its place.
//
// It is never the only route to what it offers: the status bar says the
// same, and the Review tab lists what arrived.

import type { ReactNode } from 'react';
import { Button } from '@datum-ui/react';

export interface NoticeAction {
  label: string;
  onClick: () => void;
  primary?: boolean;
  'data-testid'?: string;
}

/**
 * A notice saying `children`, with `actions` under it; null renders nothing.
 * Escape, with focus in it, dismisses it.
 */
export function Notice({
  open,
  children,
  actions,
  onDismiss,
  'data-testid': testId,
}: {
  open: boolean;
  children: ReactNode;
  actions: readonly NoticeAction[];
  onDismiss: () => void;
  'data-testid'?: string;
}) {
  if (!open) return null;
  return (
    <div
      className="datum-popover af-notice"
      role="status"
      aria-live="polite"
      data-testid={testId}
      onKeyDown={(event) => {
        if (event.key === 'Escape') {
          event.stopPropagation();
          onDismiss();
        }
      }}
    >
      <div className="datum-popover-content">
        <p className="af-notice-text">{children}</p>
        <div className="af-notice-actions">
          {actions.map((action) => (
            <Button
              key={action.label}
              variant={action.primary ? 'primary' : undefined}
              data-testid={action['data-testid']}
              onClick={action.onClick}
            >
              {action.label}
            </Button>
          ))}
        </div>
      </div>
    </div>
  );
}
