// A value read only, under its label (WCAG 1.3.1, #1298).

import { useId, type HTMLAttributes, type ReactNode } from 'react';

/**
 * A value read only, under its label: a group named by the label, as
 * DATUM's ReadOnlyField is, so the value is heard with it. The panels' own
 * markup (`af-text-property`) is kept: their rows' look and hooks.
 */
export function LabelledRow({
  label,
  children,
  ...rest
}: { label: ReactNode; children: ReactNode } & Omit<HTMLAttributes<HTMLDivElement>, 'role'> & Record<`data-${string}`, string | undefined>) {
  const id = `${useId()}-label`;
  return (
    <div className="af-text-property" role="group" aria-labelledby={id} {...rest}>
      <span className="af-text-label" id={id}>
        {label}
      </span>
      {children}
    </div>
  );
}
