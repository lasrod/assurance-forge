// The open findings a proposal answers, each with whether accepting it
// resolves the finding (#1929): in the proposal's detail in the Review tab,
// and in the dialog that accepts several.

import type { ReviewFinding } from '../core/Core';
import { Checkbox } from '../design';
import type { MessageKey } from '../i18n/messages';
import { findingSummary } from '../shared/findingSummary';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** One box a finding, ticked unless the user leaves it open; nothing when none waits. */
export function ResolveAnswered({
  findings,
  left,
  t,
  onLeave,
}: {
  findings: readonly ReviewFinding[];
  /** Those left open, by id. */
  left: readonly string[];
  t: T;
  /** Leaves `id` open, or has it resolved. */
  onLeave: (id: string, leave: boolean) => void;
}) {
  if (findings.length === 0) return null;
  return (
    <div role="group" aria-label={t('proposalResolves')} className="af-resolve-answered" data-testid="proposal-resolves">
      {findings.map((finding) => (
        <Checkbox
          key={finding.id}
          data-testid={`proposal-resolve-${finding.id}`}
          label={t('proposalResolveFinding', { id: finding.id, problem: findingSummary(finding.problem) })}
          checked={!left.includes(finding.id)}
          onChange={(event) => onLeave(finding.id, !event.target.checked)}
        />
      ))}
    </div>
  );
}
