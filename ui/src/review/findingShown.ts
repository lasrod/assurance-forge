// What a person was shown of a finding, for the core to know that it is still
// what they decide on (#1800, #1929).

import type { FindingShown, ReviewFinding } from '../core/Core';

/** What `finding` says and how it is resolved, for the core to know it is still that one a person decides on (#1800). */
export const findingShown = (finding: ReviewFinding): FindingShown => ({
  node: finding.node.id,
  guidelines: finding.guidelines,
  problem: finding.problem,
  repair: finding.repair,
  doubt: finding.doubt ?? null,
  resolved: finding.status.status === 'resolved' ? { by: finding.status.by, note: finding.status.note, outcome: finding.status.outcome ?? null } : null,
  noLongerApplies: finding.noLongerApplies && {
    at: finding.noLongerApplies.at,
    by: finding.noLongerApplies.by,
    client: finding.noLongerApplies.client,
    reason: finding.noLongerApplies.reason,
    against: finding.noLongerApplies.against,
  },
});

/** Whether `finding` says what `shown` did, an agent's word on it aside; not one gone or withdrawn. */
export const saysSame = (shown: FindingShown, finding: ReviewFinding | undefined): boolean =>
  finding !== undefined &&
  finding.status.status !== 'withdrawn' &&
  JSON.stringify({ ...findingShown(finding), noLongerApplies: null }) === JSON.stringify({ ...shown, noLongerApplies: null });
