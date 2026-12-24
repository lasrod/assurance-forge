// The Assurance Overview (#1488), in the centre in place of the diagram:
// what is to be resolved, what is not finished, and how much has been
// reviewed with SCCG, each by itself; no figure for the whole, and nothing
// here says a case is safe. A case of a few modules is shown as pictures of
// its argument, a larger one as a table of its modules, each opening into
// its claims, so that the page stays about as long however large the case.
// Everything is read from the core; choosing an element shows it in the
// diagram.

import { Fragment, useEffect, useLayoutEffect, useMemo, useRef, useState, type FocusEvent, type ReactNode } from 'react';
import type { ChangeImpact, Core, KeptSuggestion, Overview, OverviewCounts, OutlineDescription, OutlineRow, Package } from '../core/Core';
import { Button, ChevronDown, HelpTip } from '../design';
import type { MessageKey } from '../i18n/messages';
import { caseText } from '../shared/caseText';
import { Case, firstOf, NOT_FINISHED, NOT_JUDGED, NO_COUNTS, PICTURE_MOST, TO_RESOLVE, toResolve, type Claim, type Concern, type Item, type Named } from './overview';
import { changeCounts, marksOfChange, toLookAt } from './change';
import { ChangeGroups, ChangeHead, ChangeKey, OtherSuggestions, type ChangeShown, type Deciding } from './ChangeView';
import { describedAcps } from '../canvas/draw';
import { LARGEST, Picture, marksOf } from './Picture';
import { SteadyFocus } from './SteadyFocus';
import { usePictures } from './useOverview';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** How many a list shows before it is asked for all. */
const FIRST = 5;

const HEADINGS: Record<Concern, MessageKey> = {
  error: 'overviewErrors',
  warning: 'overviewWarnings',
  finding: 'overviewFindings',
  unanswered: 'overviewUnanswered',
  undeveloped: 'overviewUndeveloped',
  byContract: 'overviewByContract',
  noSupport: 'overviewNoSupport',
  uninstantiated: 'overviewUninstantiated',
  noText: 'overviewNoText',
  noLocation: 'overviewNoLocation',
  notJudged: 'overviewNotJudged',
};

type MarkShape = 'error' | 'resolve' | 'gap' | 'incomplete';
const shapeOf = (concern: Concern): MarkShape =>
  concern === 'error' ? 'error' : (TO_RESOLVE as readonly Concern[]).includes(concern) ? 'resolve' : concern === 'undeveloped' || concern === 'byContract' ? 'gap' : 'incomplete';

const CHANGE_COLUMNS = [
  { mark: 'again', heading: 'changesLookAgain' },
  { mark: 'rests', heading: 'changesRests' },
  { mark: 'unknown', heading: 'changesUnknown' },
  { mark: 'aboveUnknown', heading: 'changesAboveUnknown' },
] as const;

const NAMED = { again: 'changesAgainNamed', rests: 'changesRestsNamed', unknown: 'changesUnknownNamed', aboveUnknown: 'changesAboveUnknownNamed' } as const;

/** The pictures' marks, beside their words: a circle with a cross, a triangle, a filled diamond, a ring. */
function Mark({ shape }: { shape: MarkShape }) {
  return (
    <svg className="af-overview-mark" data-shape={shape} viewBox="0 0 14 14" aria-hidden="true">
      {shape === 'error' ? (
        <>
          <circle cx={7} cy={7} r={6} />
          <path className="af-overview-cross" d="M4.75 4.75l4.5 4.5M9.25 4.75l-4.5 4.5" />
        </>
      ) : shape === 'resolve' ? <path d="M7 1.5l6 11H1Z" /> : shape === 'gap' ? <path d="M7 1l6 6-6 6-6-6Z" /> : <circle cx={7} cy={7} r={4.5} />}
    </svg>
  );
}

/** How much is reviewed; its words are beside it. */
function Bar({ counts }: { counts: OverviewCounts }) {
  return (
    <span className="af-overview-bar" aria-hidden="true">
      <i style={{ inlineSize: `${counts.elements === 0 ? 0 : (100 * counts.reviewed) / counts.elements}%` }} />
    </span>
  );
}

function RowName({ row }: { row: Named }) {
  const [says, language] = row.name !== null ? [row.name, row.nameLanguage] : [row.statement, row.statementLanguage];
  return (
    <>
      <span className="datum-mono">{row.identifier}</span>
      <span className="af-overview-name">{says ? caseText(says, language, says) : null}</span>
    </>
  );
}

/** What Tab reaches of a part of the overview, in order. */
const controlsOf = (part: Element) => [...part.querySelectorAll<HTMLElement>('button, [tabindex="0"]')];

/** The row of a part's list that holds `control`: the outermost, as a report's row holds rows of its own. */
function rowOf(control: Element, part: Element): Element | null {
  let row: Element | null = null;
  for (let at = control.closest('li'); at && part.contains(at); at = at.parentElement?.closest('li') ?? null) row = at;
  return row;
}

/**
 * Keeps the focus in its part of the overview (WCAG 2.4.3) when a review
 * filed meanwhile takes the control that has it away, or moves its row: to
 * the one now in its place, else to the part's heading.
 */
function useFocusKept() {
  const held = useRef<{ control: HTMLElement; part: HTMLElement; at: number; row: Element | null; rowAt: number } | null>(null);
  useLayoutEffect(() => {
    if (!held.current || (document.activeElement !== null && document.activeElement !== document.body)) return;
    const { control, part, at, row, rowAt } = held.current;
    // A part that is itself gone, its last item taken: the first heading of what is shown.
    if (!part.isConnected) {
      (document.getElementById('overview-change') ?? document.getElementById('overview-resolve'))?.focus();
      return;
    }
    const now = controlsOf(part);
    const next = now[Math.min(row?.isConnected === false ? rowAt : at, now.length - 1)];
    // The last row gone, the one before it, not what is under the list.
    const before = row && next && !rowOf(next, part) ? now.slice(0, now.indexOf(next)).reverse().map((each) => rowOf(each, part)).find((each) => each !== null) : null;
    (control.isConnected ? control : ((before && controlsOf(before)[0]) ?? next ?? part.querySelector<HTMLElement>('[tabindex="-1"]')))?.focus();
  });
  return {
    onFocus: ({ target }: FocusEvent<HTMLElement>) => {
      const part = target.closest<HTMLElement>('[data-part]');
      if (!part) {
        held.current = null;
        return;
      }
      const controls = controlsOf(part);
      const row = rowOf(target, part);
      held.current = { control: target, part, at: controls.indexOf(target), row, rowAt: controls.findIndex((each) => row?.contains(each)) };
    },
    // Not told of a control taken away: React says no event of what it removes.
    onBlur: () => {
      held.current = null;
    },
  };
}

/** A list of a group, its first few until all are asked for. */
function Items({ items, t, onShow }: { items: readonly Item[]; t: T; onShow: (id: string) => void }) {
  const [all, setAll] = useState(false);
  const shown = all ? items : firstOf(items, FIRST);
  return (
    <>
      <div className="af-overview-items" data-all={all || undefined}>
        {[...new Set(shown.map((item) => item.concern))].map((concern) => (
          <Fragment key={concern}>
            <h4>{t(HEADINGS[concern])}</h4>
            <ul>
              {shown
                .filter((item) => item.concern === concern)
                .map(({ row }) => (
                  <li key={row.id}>
                    <button type="button" className="af-overview-item" onClick={() => onShow(row.id)}>
                      {/* What could not be judged is the review's, not a mark of the argument: the pictures have none for it. */}
                      {concern === 'notJudged' ? <span /> : <Mark shape={shapeOf(concern)} />}
                      <RowName row={row} />
                    </button>
                  </li>
                ))}
            </ul>
          </Fragment>
        ))}
      </div>
      {items.length > FIRST && (
        <Button variant="ghost" aria-expanded={all} onClick={() => setAll(!all)}>
          {all ? t('overviewShowFewer') : t('overviewShowAll', { count: items.length })}
        </Button>
      )}
    </>
  );
}

export interface OverviewViewProps {
  core: Core;
  overview: Overview | null;
  outline: readonly OutlineRow[];
  /** The ACPs' descriptions, which have no row and are counted (V14). */
  descriptions: readonly OutlineDescription[];
  packages: readonly Package[];
  title: string;
  /** What the pictures are read again for. */
  version: string;
  t: T;
  onShow: (id: string) => void;
  onModule: (id: string) => void;
  /** Shows the problems that no element has. */
  onProblems: () => void;
  /** Asks an agent to review from this node on; null where no agent can be asked. */
  onAsk: ((id: string) => void) | null;
  /** A saved review found beside the file and not opened. */
  unopened: { name: string; onOpen: () => void } | null;
  /** What the change file held affects (#1489), and whether that is shown or the review; null with none held. */
  change: { impact: ChangeImpact; shown: ChangeShown; onShown: (shown: ChangeShown) => void; onClose: () => void; deciding: Deciding; opened: ReadonlySet<string>; onOpen: (id: string) => void } | null;
  /** What agents suggested that the change held, if one is, does not ask (#1551). */
  others: { suggestions: readonly KeptSuggestion[]; client: (name: string) => string; dismiss: (kept: KeptSuggestion) => Promise<string | null> };
}

export function OverviewView({ core, overview, outline, descriptions, packages, title, version, t, onShow, onModule, onProblems, onAsk, unopened, change, others }: OverviewViewProps) {
  const read = useMemo(() => (overview ? new Case(overview, outline, descriptions) : null), [overview, outline, descriptions]);
  const marks = useMemo(() => (read ? marksOf(read.elements) : null), [read]);
  const impact = change?.impact ?? null;
  const changed = useMemo(() => (impact ? marksOfChange(impact) : null), [impact]);
  // The change is what is shown, not the review.
  const affected = change?.shown === 'change' ? changed : null;
  const changeMarks = useMemo(() => (affected ? { change: affected } : null), [affected]);
  // The modules and claims of the table that are open.
  const [open, setOpen] = useState<ReadonlySet<string>>(new Set());
  const toggle = (id: string) =>
    setOpen((now) => {
      const next = new Set(now);
      if (!next.delete(id)) next.add(id);
      return next;
    });
  const pictured = read?.pictured ?? false;
  // What the table shows as a picture once open: what is small enough, or has no claims to open into.
  const asPicture = (id: string, nodes: number, claims: () => Claim[]) => open.has(id) && (nodes <= PICTURE_MOST || claims().length === 0);
  const wanted = useMemo(() => {
    if (!read) return [];
    if (pictured) return read.overview.modules.map((module) => module.id);
    return [
      ...read.overview.modules.filter((module) => asPicture(module.id, read.nodesOf(module.id).length, () => read.claimsOf(module.id))).map((module) => module.id),
      ...[...open].filter((id) => read.rows.has(id) && asPicture(id, read.claim(id).nodes.length, () => read.claimsUnder(id))),
    ];
    // `asPicture` reads `open` alone.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [read, pictured, open]);
  const pictures = usePictures(core, wanted, version);
  const moduleName = (id: string, identifier: string) => {
    const module = packages.find((each) => each.id === id);
    return module?.name ? caseText(module.name, module.nameLanguage) : identifier;
  };
  const counts = overview?.counts ?? NO_COUNTS;
  const lists = useMemo(() => (read ? { resolve: read.items(TO_RESOLVE), unfinished: read.items(NOT_FINISHED), notJudged: read.items(NOT_JUDGED) } : { resolve: [], unfinished: [], notJudged: [] }), [read]);
  const next = useMemo(() => read?.next() ?? null, [read]);
  const evidence = useMemo(() => {
    const solutions = read ? [...read.rows.values()].filter((row) => row.kind === 'solution' && row.away === null) : [];
    return { count: solutions.length, located: solutions.filter((row) => !read!.elements.get(row.id)!.incomplete.includes('noLocation')).length };
  }, [read]);
  const focusKept = useFocusKept();
  // Closed, its button is gone: the focus goes to the first of what is shown instead.
  const held = change !== null;
  const wasHeld = useRef(held);
  useEffect(() => {
    if (wasHeld.current && !held && (document.activeElement === null || document.activeElement === document.body)) document.getElementById('overview-resolve')?.focus();
    wasHeld.current = held;
  }, [held]);
  const [slow, setSlow] = useState(false);
  useEffect(() => {
    if (overview) return;
    const timer = setTimeout(() => setSlow(true), 500);
    return () => clearTimeout(timer);
  }, [overview]);

  if (!overview || !read || !marks) {
    return (
      <section className="af-overview" aria-label={t('overview')} aria-busy="true" data-testid="overview">
        {slow && <p>{t('overviewReading')}</p>}
      </section>
    );
  }
  const reviewed = (of: OverviewCounts) => t('overviewReviewed', { reviewed: of.reviewed, count: of.elements });
  const found: [number, MessageKey][] = [
    [counts.errors, 'overviewErrorCount'],
    [counts.warnings, 'overviewWarningCount'],
    [counts.findings, 'overviewFindingCount'],
    [counts.unanswered, 'overviewUnansweredCount'],
  ];
  const unplaced = overview.unplacedErrors + overview.unplacedWarnings;
  const list = (said: readonly [number, MessageKey][]) =>
    said
      .filter(([count]) => count > 0)
      .map(([count, key]) => t(key, { count }))
      .join(t('overviewListComma'));
  const picture = (id: string, name: string, of: OverviewCounts): ReactNode => {
    const diagram = pictures.get(id);
    if (!diagram) return <div className="af-overview-picture" />;
    if (affected && changeMarks) {
      const marked = CHANGE_COLUMNS.map(({ mark }) => ({
        mark,
        names: [...new Set(diagram.nodes.flatMap((node) => (affected.nodes.get(node.id) === mark ? [read.rows.get(node.id)?.identifier ?? node.id] : [])))],
      }));
      return (
        <>
          <Picture diagram={diagram} marks={changeMarks} label={t('changesPicture', { name, count: marked[0]!.names.length })} onShow={onShow} />
          {marked.map(({ mark, names }) =>
            names.length > 0 ? (
              <p key={mark} className="af-visually-hidden">
                {t(NAMED[mark], { names: names.join(t('overviewListComma')) })}
              </p>
            ) : null,
          )}
        </>
      );
    }
    // What its fills and outlines say, in words: the rest of its marks are in the lists.
    const named = (review: 'partly' | 'never') => [...diagram.nodes.map((node) => node.id), ...describedAcps(diagram).map((acp) => acp.claim)].flatMap((id) => (read.elements.get(id)?.review === review ? [read.names.get(id)?.identifier ?? id] : []));
    return (
      <>
        <Picture diagram={diagram} marks={marks} label={t('overviewPicture', { name, reviewed: reviewed(of) })} onShow={onShow} />
        {(['partly', 'never'] as const).map((review) => {
          const names = [...new Set(named(review))];
          return names.length > 0 ? (
            <p key={review} className="af-visually-hidden">
              {t(review === 'partly' ? 'overviewPartlyNamed' : 'overviewNeverNamed', { names: names.join(t('overviewListComma')) })}
            </p>
          ) : null;
        })}
      </>
    );
  };
  const figure = (count: number, shape: MarkShape) => (
    <td className="af-overview-count">
      {count > 0 ? (
        <>
          <Mark shape={shape} /> {count}
        </>
      ) : (
        '–'
      )}
    </td>
  );
  const cells = (of: OverviewCounts, ids: readonly string[]) => {
    if (affected) {
      const counts = changeCounts(affected, ids);
      return CHANGE_COLUMNS.map(({ mark }) => (
        <td key={mark} className="af-overview-count">
          {counts[mark] > 0 ? (
            <>
              <ChangeKey mark={mark} /> {counts[mark]}
            </>
          ) : (
            '–'
          )}
        </td>
      ));
    }
    return reviewCells(of);
  };
  const reviewCells = (of: OverviewCounts) => (
    <>
      {figure(toResolve(of), of.errors > 0 ? 'error' : 'resolve')}
      {figure(of.gaps, 'gap')}
      {figure(of.incomplete, 'incomplete')}
      <td>
        {of.elements > 0 ? (
          <span className="af-overview-share">
            <Bar counts={of} /> <span>{reviewed(of)}</span>
          </span>
        ) : (
          '–'
        )}
      </td>
    </>
  );
  const rows = (id: string, name: ReactNode, plain: string, of: OverviewCounts, nodes: readonly string[], claims: () => Claim[], depth: number, show: () => void, showing: string, under: string | null = null): ReactNode => (
    <Fragment key={id}>
      <tr data-depth={depth}>
        <th scope="row" style={{ paddingInlineStart: `calc(${depth} * var(--datum-space-16))` }}>
          <button type="button" className="af-overview-toggle" aria-expanded={open.has(id)} onClick={() => toggle(id)}>
            <ChevronDown aria-hidden size={14} />
            {name}
            {under !== null && <span className="af-visually-hidden">{t('overviewUnder', { name: under })}</span>}
          </button>
        </th>
        {cells(of, nodes)}
      </tr>
      {open.has(id) &&
        (nodes.length <= PICTURE_MOST || claims().length === 0 ? (
          <tr className="af-overview-opened">
            <td colSpan={5}>
              {picture(id, plain, of)}
              <Button variant="ghost" onClick={show}>
                {showing}
              </Button>
            </td>
          </tr>
        ) : (
          claims().map((claim) => claimRows(claim, depth + 1, plain))
        ))}
    </Fragment>
  );
  // A module with something to look at comes first, as one with something to resolve does.
  const first = (module: Overview['modules'][number]) => (affected ? toLookAt(affected, read.nodesOf(module.id)) : needs(module.counts));
  const inOrder = [...overview.modules].sort((a, b) => Number(first(b)) - Number(first(a)));
  const claimRows = (claim: Claim, depth: number, under: string): ReactNode =>
    rows(claim.row.id, <RowName row={claim.row} />, claim.row.identifier, claim.counts, claim.nodes, () => read.claimsUnder(claim.row.id), depth, () => onShow(claim.row.id), t('overviewShowInDiagram'), under);

  return (
    <section className="af-overview" aria-label={t('overview')} data-testid="overview" data-revision={overview.revision} data-form={pictured ? 'pictures' : 'table'} {...focusKept}>
      <header className="af-overview-head">
        <h2>{title}</h2>
        <p>
          {[
            t('overviewElements', { count: counts.elements }),
            t('overviewModules', { count: overview.modules.length }),
            ...(evidence.count > 0 ? [t('overviewEvidence', { located: evidence.located, count: evidence.count })] : []),
          ].join(' · ')}
        </p>
      </header>
      {change && <ChangeHead impact={change.impact} shown={change.shown} t={t} onShown={change.onShown} onClose={change.onClose} />}
      {change && affected ? <ChangeGroups impact={change.impact} rows={read.rows} open={change.opened} deciding={change.deciding} t={t} onOpen={change.onOpen} onShow={onShow} /> : (
      <div className="af-overview-groups">
        <section aria-labelledby="overview-resolve" data-part>
          <h3 id="overview-resolve" tabIndex={-1}>{t('overviewToResolve')}</h3>
          <p className="af-overview-figure">{list(found) || t('overviewNothingFound')}</p>
          <Items items={lists.resolve} t={t} onShow={onShow} />
          {unplaced > 0 && (
            <Button variant="ghost" onClick={onProblems}>
              {t('overviewUnplaced', { count: unplaced })}
            </Button>
          )}
        </section>
        <section aria-labelledby="overview-unfinished" data-part>
          <h3 id="overview-unfinished" tabIndex={-1}>{t('overviewNotFinished')}</h3>
          <p className="af-overview-figure">
            {list([
              [counts.gaps, 'overviewGapCount'],
              [counts.incomplete, 'overviewIncompleteCount'],
            ]) || t('overviewNothingUnfinished')}
          </p>
          <Items items={lists.unfinished} t={t} onShow={onShow} />
        </section>
        <section aria-labelledby="overview-review" data-part>
          <div className="af-overview-title">
            <h3 id="overview-review" tabIndex={-1}>
              {t('overviewReview')}
            </h3>
            <HelpTip label={t('overviewReviewAbout')} text={t('overviewReviewTip')} />
          </div>
          <p className="af-overview-figure">{reviewed(counts)}</p>
          <Bar counts={counts} />
          <p className="af-overview-rest">
            {list([
              [counts.partly, 'overviewPartlyCount'],
              [counts.never, 'overviewNeverCount'],
              [counts.changed, 'overviewChangedCount'],
            ])}
          </p>
          <Items items={lists.notJudged} t={t} onShow={onShow} />
          {unopened && (
            <p className="af-overview-unopened">
              {t('overviewUnopened', { name: unopened.name })}{' '}
              <Button variant="ghost" onClick={unopened.onOpen}>
                {t('overviewOpenReview')}
              </Button>
            </p>
          )}
          {next && (
            <>
              <h4>{t('overviewNext')}</h4>
              <button type="button" className="af-overview-item" onClick={() => onShow(next.row.id)}>
                <span />
                <RowName row={next.row} />
              </button>
            </>
          )}
          {onAsk && next && (
            <Button variant="primary" onClick={() => onAsk(next.row.id)}>
              {t('askReview')}
            </Button>
          )}
        </section>
      </div>
      )}
      <OtherSuggestions {...others} t={t} />
      <SteadyFocus shown={[impact, overview, others.suggestions]} />
      {affected && (pictured || wanted.length > 0) && (
        <ul className="af-overview-legend" aria-label={t('overviewLegend')}>
          {CHANGE_COLUMNS.map(({ mark, heading }) => (
            <li key={mark}><ChangeKey mark={mark} />{t(heading)}</li>
          ))}
          <li><ChangeKey mark="rest" />{t('changesRest')}</li>
        </ul>
      )}
      {!affected && (pictured || wanted.length > 0) && (
        <ul className="af-overview-legend" aria-label={t('overviewLegend')}>
          <li><i data-review="reviewed" />{t('overviewLegendReviewed')}</li>
          <li><i data-review="partly" />{t('overviewLegendPartly')}</li>
          <li><i data-review="never" />{t('overviewLegendNever')}</li>
          {overview.elements.some((element) => element.review === null) && <li><i data-review="away" />{t('overviewLegendAway')}</li>}
          {counts.errors > 0 && <li><Mark shape="error" />{t('overviewLegendError')}</li>}
          <li><Mark shape="resolve" />{t(counts.errors > 0 ? 'overviewLegendOther' : 'overviewToResolve')}</li>
          <li><Mark shape="gap" />{t('overviewGap')}</li>
          <li><Mark shape="incomplete" />{t('overviewIncomplete')}</li>
        </ul>
      )}
      {pictured ? (
        <div className="af-overview-pictures">
          {(affected ? inOrder : overview.modules).map((module) => (
            <figure key={module.id} style={{ flexBasis: `${Math.ceil((pictures.get(module.id)?.bounds.width ?? 0) * LARGEST) + 32}px` }}>
              <figcaption>
                <h3>
                  <button type="button" className="af-overview-module" onClick={() => onModule(module.id)}>
                    {moduleName(module.id, module.identifier)}
                  </button>
                </h3>
                {!affected && <span>{reviewed(module.counts)}</span>}
              </figcaption>
              {picture(module.id, module.identifier, module.counts)}
            </figure>
          ))}
        </div>
      ) : (
        <div className="af-overview-scroll" data-part>
          <table className="af-overview-table" data-shows={affected ? 'change' : 'review'}>
            <caption className="af-visually-hidden">{t('overviewTable')}</caption>
            <thead>
              <tr>
                <th scope="col">{t('overviewModule')}</th>
                {affected ? (
                  CHANGE_COLUMNS.map(({ mark, heading }) => <th key={mark} scope="col" className="af-overview-count">{t(heading)}</th>)
                ) : (
                  <>
                    <th scope="col" className="af-overview-count">{t('overviewToResolve')}</th>
                    <th scope="col" className="af-overview-count">{t('overviewGaps')}</th>
                    <th scope="col" className="af-overview-count">{t('overviewIncomplete')}</th>
                    <th scope="col">{t('overviewReview')}</th>
                  </>
                )}
              </tr>
            </thead>
            <tbody>
              {inOrder.map((module) =>
                  rows(module.id, <span className="af-overview-name">{moduleName(module.id, module.identifier)}</span>, module.identifier, module.counts, read.nodesOf(module.id), () => read.claimsOf(module.id), 0, () => onModule(module.id), t('overviewShowModule')),
                )}
            </tbody>
          </table>
        </div>
      )}
    </section>
  );
}

/** A module with something to resolve or to finish comes first. */
const needs = (counts: OverviewCounts) => toResolve(counts) + counts.gaps + counts.incomplete > 0;
