// What the results of Find are (#1918, step 6 of docs/roadmap/find.md):
// elements, and what else a case has. What each is called, told from the
// others by, and leads to.

import type { FindHit, FindItemKind, FindKind, FindProblems, FindStanding, FindThings, NodeKind, Problems } from '../core/Core';
import { edgeKey } from '../canvas/draw';
import type { Language, MessageKey } from '../i18n/messages';
import { wordProblem } from '../i18n/problems';
import { kindName, type Say } from '../shared/nodeNames';

const ITEMS: Record<FindItemKind, MessageKey> = {
  term: 'findKindTerm',
  caseModule: 'kindModule',
  line: 'findKindLine',
  claimPoint: 'findKindClaimPoint',
  patternPackage: 'findKindPattern',
  finding: 'findKindFinding',
  proposal: 'findKindProposal',
  problem: 'findKindProblem',
};

/** The panel each kind is read in, of those no diagram draws. */
const PANELS: Partial<Record<FindKind, { id: 'glossary' | 'review' | 'problems'; name: MessageKey }>> = {
  term: { id: 'glossary', name: 'glossary' },
  finding: { id: 'review', name: 'review' },
  proposal: { id: 'review', name: 'review' },
  problem: { id: 'problems', name: 'problems' },
};

export const STANDINGS: Record<FindStanding, MessageKey> = {
  open: 'findStandingOpen',
  resolved: 'reviewResolvedTag',
  withdrawn: 'reviewWithdrawnTag',
  stale: 'findStandingStale',
  accepted: 'proposalAcceptedTag',
  rejected: 'proposalRejectedTag',
  defeated: 'legendDefeated',
  error: 'severityError',
  warning: 'severityWarning',
  info: 'severityInfo',
};

export const THINGS: Record<FindThings, MessageKey> = {
  elements: 'findElements',
  terms: 'findTerms',
  modules: 'findModules',
  lines: 'findLines',
  claimPoints: 'findClaimPoints',
  patterns: 'findInPatterns',
  findings: 'findFindings',
  proposals: 'findProposals',
  problems: 'findProblemsLooked',
};

/** What is needed of a result to show it where it is read. */
export type Shown = Pick<FindHit, 'kind' | 'id' | 'on' | 'point' | 'module' | 'pattern'>;

const isItem = (kind: FindKind): kind is FindItemKind => kind in ITEMS;

export const isElement = (kind: FindKind): kind is NodeKind => !isItem(kind);

export function findKindName(kind: FindKind, t: Say): string {
  return isItem(kind) ? t(ITEMS[kind]) : kindName(kind, t);
}

export function panelOf(kind: FindKind) {
  return PANELS[kind] ?? null;
}

/** What a result is told from all others by: ids of different kinds may be equal. No SACM id has a colon. */
export function keyOf({ kind, id, point }: Pick<FindHit, 'kind' | 'id' | 'point'>): string {
  // One claim may be the ACP of several lines.
  if (point) return `${kind}:${id}:${point.line}`;
  return isItem(kind) ? `${kind}:${id}` : id;
}

/** The package whose diagram a result is on. */
export function packageOf(hit: Shown): string | null {
  if (hit.kind === 'caseModule' || hit.kind === 'patternPackage') return hit.id;
  return hit.pattern?.id ?? hit.module?.id ?? null;
}

/** What is selected on the diagram with a result opened: undefined where opening it leaves the diagram as it is. */
export function selectedBy(hit: Shown): string | null | undefined {
  switch (hit.kind) {
    case 'term':
    case 'proposal':
      return undefined;
    case 'finding':
    case 'problem':
      return hit.on[0]?.id;
    case 'caseModule':
    case 'patternPackage':
      return null;
    case 'line':
    case 'claimPoint': {
      if (hit.point?.isDescription) return hit.id;
      const [from, to] = hit.on;
      return from && to ? edgeKey({ relationship: hit.point?.line ?? hit.id, from: from.id, to: to.id }) : null;
    }
    default:
      return hit.id;
  }
}

/** The problem list in words, for the core to look through: the review's findings are found themselves. */
export function problemsInWords({ revision, problems }: Problems, language: Language): FindProblems {
  return {
    revision,
    problems: problems.flatMap((problem, place) =>
      problem.source === 'review'
        ? []
        : [{ place, code: problem.code, severity: problem.severity, text: wordProblem(problem, language), elements: problem.elements.map((element) => element.id) }],
    ),
  };
}
