// How a pass of a node stands (PK7; D3 of the SCCG 0.12 plan, #1397): its
// open findings, its mark, or its guidelines assessed one by one, in the
// same words in Element Properties and the review packet; and the guidelines
// that could not be judged, each with the data package that stopped it. A
// guideline that could not be judged is never said as nothing found.

import { useLayoutEffect, useRef, useState, type FocusEvent, type MouseEvent } from 'react';
import type { GuidelinePackage, ReviewAssessment, ReviewFinding, ReviewMark } from '../core/Core';
import { Button, ReferenceLink } from '../design';
import type { MessageKey } from '../i18n/messages';
import { agentName } from '../agents/agentNames';
import { NOT_NAMED } from './useReviewer';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** How many of a pass's guidelines are assessed. */
interface Assessed {
  assessed: number;
  total: number;
}

/**
 * Where a pass of a node stands: its open findings, or its mark, or its own
 * assessments where neither is, or nothing yet. `notJudged`: its guidelines
 * that could not be judged, none being 0. `partly`: how many are assessed,
 * where some were one by one and not all are.
 */
export type PassStanding =
  | { kind: 'findings'; count: number; notJudged?: number; partly?: Assessed | null }
  | { kind: 'nothingFound'; mark: ReviewMark; notJudged?: number; allNotJudged?: boolean }
  | { kind: 'assessed'; notJudged: number; allNotJudged: boolean; partly: Assessed | null; clients: string[] }
  | { kind: 'assessedBefore' }
  | { kind: 'notReviewed' };

/** The assessments of the pass `pass`, but those of a guideline with an open finding, which stands for it. */
function own(pass: string | null, openFindings: readonly ReviewFinding[], assessments: readonly ReviewAssessment[]) {
  const cited = new Set(openFindings.filter((finding) => finding.pass === pass).flatMap((finding) => finding.guidelines));
  return { cited, these: assessments.filter((each) => each.pass === pass && !cited.has(each.guideline)) };
}

/** Where the pass `pass` (null for a profile without passes), of the guidelines `guidelineIds`, of a node stands. */
export function passStanding(
  pass: string | null,
  openFindings: readonly ReviewFinding[],
  marks: readonly ReviewMark[],
  assessments: readonly ReviewAssessment[] = [],
  guidelineIds: readonly string[] = [],
): PassStanding {
  const count = openFindings.filter((finding) => finding.pass === pass).length;
  const mark = marks.find((each) => each.pass === pass);
  const { cited, these } = own(pass, openFindings, assessments);
  const current = these.filter((each) => each.state.state === 'current');
  const notJudged = current.filter((each) => each.code === 'cannot_judge').length;
  const covered = new Set([...cited, ...current.map((each) => each.guideline)]);
  const assessed = guidelineIds.filter((id) => covered.has(id)).length;
  const partly = current.length > 0 && assessed < guidelineIds.length ? { assessed, total: guidelineIds.length } : null;
  const allNotJudged = notJudged > 0 && notJudged === guidelineIds.length;
  if (count > 0) return { kind: 'findings', count, notJudged, partly };
  // A mark of the node as it was gives way to what is assessed of it as it is.
  if (mark && (mark.state.state === 'current' || current.length === 0)) return { kind: 'nothingFound', mark, notJudged, allNotJudged };
  if (current.length > 0) return { kind: 'assessed', notJudged, allNotJudged, partly, clients: [...new Set(current.flatMap((each) => (each.client ? [each.client] : [])))] };
  return { kind: these.length > 0 ? 'assessedBefore' : 'notReviewed' };
}

/** A pass's standing in words. */
export function standingText(standing: PassStanding, t: T): string {
  const agent = (client: string) => t('reviewAgentTag', { client: agentName(client, t) });
  const notJudged = 'notJudged' in standing && standing.notJudged ? [t('passNotJudged', { count: standing.notJudged })] : [];
  const partly = 'partly' in standing && standing.partly ? [t('passAssessed', { assessed: standing.partly.assessed, total: standing.partly.total })] : [];
  switch (standing.kind) {
    case 'findings':
      return [t('packetPassFindings', { count: standing.count }), ...notJudged, ...partly].join(' · ');
    case 'nothingFound': {
      const stale = standing.mark.state.state !== 'current';
      const said = notJudged.length > 0 ? [...notJudged, ...(standing.allNotJudged ? [] : [t('passNothingElse')])] : [t(stale ? 'packetNothingFoundStale' : 'packetNothingFound')];
      // A pass an agent marked says so (FI5).
      return [...said, ...(standing.mark.client ? [agent(standing.mark.client)] : [])].join(' · ');
    }
    case 'assessed': {
      const rest = partly.length > 0 ? partly : notJudged.length === 0 ? [t('packetNothingFound')] : standing.allNotJudged ? [] : [t('passNothingElse')];
      return [...notJudged, ...rest, ...standing.clients.map(agent)].join(' · ');
    }
    case 'assessedBefore':
      return t('passAssessedBefore');
    case 'notReviewed':
      return t('packetNotReviewed');
  }
}

/** The assessments of a pass that say a guideline could not be judged, those of the node as it was too. */
export function notJudgedIn(pass: string | null, openFindings: readonly ReviewFinding[], assessments: readonly ReviewAssessment[]): ReviewAssessment[] {
  return own(pass, openFindings, assessments).these.filter((each) => each.code === 'cannot_judge' && each.state.state !== 'orphaned');
}

/** Whether what is assessed of its pass now stands in place of `mark`, one of the element as it was. */
export function markReplaced(mark: ReviewMark, assessments: readonly ReviewAssessment[]): boolean {
  return mark.state.state !== 'current' && assessments.some((each) => each.node.id === mark.node.id && each.pass === mark.pass && each.state.state === 'current');
}

/**
 * A pass's commands, in Element Properties and in the review packet: runs
 * one at a time, says why one was refused, and keeps the focus in the row.
 * A command that has done its work goes, and an agent's filing takes one
 * away too: the focus it had goes to the Remove in its place, else to the
 * pass's command, else to its name (WCAG 2.4.3). `shown` says how the pass
 * stands: a refusal said of it goes once it stands otherwise.
 */
export function usePassCommands<Row extends HTMLElement>(shown: string, unavailable: boolean) {
  const row = useRef<Row>(null);
  const heading = useRef<HTMLSpanElement>(null);
  const held = useRef<{ control: HTMLElement; at: number } | null>(null);
  const [busy, setBusy] = useState(false);
  const [refusal, setRefusal] = useState<{ why: string; shown: string } | null>(null);
  if (refusal !== null && refusal.shown !== shown) setRefusal(null);
  const removes = () => [...(row.current?.querySelectorAll<HTMLElement>('[data-assessment-remove]') ?? [])];
  const hold = (control: HTMLElement) => {
    held.current = { control, at: removes().indexOf(control) };
  };
  useLayoutEffect(() => {
    if (held.current === null || held.current.control.isConnected) return;
    const { at } = held.current;
    held.current = null;
    // Only the focus the control lost: focus put anywhere else is left there.
    if (document.activeElement !== null && document.activeElement !== document.body) return;
    const left = at < 0 ? [] : removes();
    (left[Math.min(at, left.length - 1)] ?? row.current?.querySelector<HTMLElement>('[data-pass-command]') ?? heading.current)?.focus();
  });
  const act = async (run: () => Promise<string | null>) => {
    if (unavailable || busy) return;
    setBusy(true);
    setRefusal(null);
    const why = await run();
    setBusy(false);
    // With no name given nothing was recorded, and there is nothing to say (#1925).
    if (why !== null && why !== NOT_NAMED) setRefusal({ why, shown });
  };
  return {
    act,
    busy,
    why: refusal?.why ?? null,
    heading,
    row: {
      ref: row,
      onFocus: ({ target }: FocusEvent<HTMLElement>) => hold(target),
      // A button pressed with the pointer has no focus in WebKit, and is held all the same.
      onClickCapture: ({ target }: MouseEvent<HTMLElement>) => {
        const button = target instanceof Element ? target.closest('button') : null;
        if (button) hold(button);
      },
      // Not told of a control taken away: React says no event of what it removes.
      onBlur: () => {
        held.current = null;
      },
    },
  };
}

/** A data package's state in words. */
export function stateText(state: string, t: T): string {
  switch (state) {
    case 'available':
      return t('packetAvailable');
    case 'partial':
      return t('packetPartial');
    case 'empty':
      return t('packetEmpty');
    default:
      return t('packetNotImplemented');
  }
}

/** The data package that stopped a guideline, by the catalogue's name, and what was wrong with it: in the user's words, not the packet's. */
function stopped(assessment: ReviewAssessment, packages: readonly GuidelinePackage[], t: T): { name: string; state: string } {
  const words: Record<string, MessageKey> = { available: 'packetAvailable', partial: 'passStoppedPartial', empty: 'passStoppedEmpty' };
  return {
    name: packages.find((each) => each.id === assessment.package)?.displayName ?? assessment.package ?? '',
    state: assessment.packageState ? t(words[assessment.packageState] ?? 'passStoppedAbsent') : '',
  };
}

/** What stopped a guideline being judged, as "Evidence item: incomplete". */
export function stoppedText(assessment: ReviewAssessment, packages: readonly GuidelinePackage[], t: T): string {
  const { name, state } = stopped(assessment, packages, t);
  return state ? `${name}: ${state}` : name;
}

/** `stoppedText`, the package's name marked as the English it is. */
export function Stopped({ assessment, packages, t }: { assessment: ReviewAssessment; packages: readonly GuidelinePackage[]; t: T }) {
  const { name, state } = stopped(assessment, packages, t);
  return (
    <span data-testid="pass-stopped">
      <span lang="en">{name}</span>{state && `: ${state}`}
    </span>
  );
}

/**
 * The guidelines of a pass that could not be judged: each with what stopped
 * it and why, and Remove, which leaves the guideline not assessed. Held
 * while the pass is marked: without the assessment, the mark would say
 * nothing found of a guideline nobody judged. `usePassCommands` keeps the
 * focus a Remove had.
 */
export function NotJudged({
  name,
  items,
  packages,
  marked,
  before = false,
  t,
  unavailable,
  onOpen,
  onRemove,
}: {
  /** The pass's name, as its row says it. */
  name: string;
  items: readonly ReviewAssessment[];
  packages: readonly GuidelinePackage[];
  /** The pass is marked as having found nothing. */
  marked: boolean;
  /** The pass's row says already that it was assessed before the element changed. */
  before?: boolean;
  t: T;
  unavailable?: string;
  /** Open a guideline in the Guidelines tab; none where it cannot. */
  onOpen?: (id: string) => void;
  onRemove: (guideline: string) => void;
}) {
  if (items.length === 0) return null;
  return (
    <ul className="af-pass-not-judged" aria-label={t('passNotJudgedList', { pass: name })} data-testid="pass-not-judged">
      {items.map((each) => {
        const now = each.state.state === 'current';
        const reason = unavailable ?? (marked && now ? t('passRemoveHeld') : undefined);
        return (
          <li key={each.guideline} data-guideline={each.guideline}>
            <div>
              {onOpen ? (
                <ReferenceLink mono onClick={() => onOpen(each.guideline)}>
                  {each.guideline}
                </ReferenceLink>
              ) : (
                <span className="datum-mono">{each.guideline}</span>
              )}{' '}
              <Stopped assessment={each} packages={packages} t={t} />
              {!now && !before && <span className="af-finding-tag"> {t('reviewStaleTag')}</span>}
              {each.reason && <p className="datum-meta">{each.reason}</p>}
            </div>
            <Button
              variant="ghost"
              data-assessment-remove=""
              aria-label={t('passRemoveNamed', { guideline: each.guideline })}
              unavailable={reason !== undefined}
              reason={reason}
              onClick={() => reason === undefined && onRemove(each.guideline)}
            >
              {t('remove')}
            </Button>
          </li>
        );
      })}
    </ul>
  );
}
