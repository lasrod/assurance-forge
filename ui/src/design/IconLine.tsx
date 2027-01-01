import type { ReactNode } from 'react';
import { LucideProvider } from 'lucide-react';

/**
 * Draws every Lucide icon inside it with DATUM's line, 1.5 on the 24px grid (its decision 0004), where
 * Lucide's own is 2 (#1952). An icon given a `strokeWidth` of its own keeps it.
 */
export function IconLine({ children }: { children: ReactNode }) {
  return <LucideProvider strokeWidth={1.5}>{children}</LucideProvider>;
}
