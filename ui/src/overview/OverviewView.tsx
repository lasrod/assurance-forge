// The Assurance Overview (#1488), in the centre in place of the diagram:
// what is to be resolved, what is not finished, and how much has been
// reviewed with SCCG, each by itself; no figure for the whole, and nothing
// here says a case is safe. A case of a few modules is shown as pictures of
// its argument, a larger one as a table of its modules, each opening into
// its claims, so that the page stays about as long however large the case.
// Everything is read from the core; choosing an element shows it in the
// diagram.

import { Fragment, useEffect, useMemo, useState, type ReactNode } from 'react';
import type { Core, Overview, OverviewCounts, OutlineRow, Package } from '../core/Core';
import { Button, ChevronDown, HelpTip } from '../design';
import type { MessageKey } from '../i18n/messages';
import { caseText } from '../shared/caseText';
import { Case, NOT_FINISHED, NO_COUNTS, PICTURE_MOST, TO_RESOLVE, toResolve, type Claim, type Concern, type Item } from './overview';
import { LARGEST, Picture, marksOf } from './Picture';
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
};

type MarkShape = 'resolve' | 'gap' | 'incomplete';
const shapeOf = (concern: Concern): MarkShape =>
  (TO_RESOLVE as readonly Concern[]).includes(concern) ? 'resolve' : concern === 'undeveloped' || concern === 'byContract' ? 'gap' : 'incomplete';

/** The pictures' marks, beside their words: a triangle, a filled diamond, a ring. */
function Mark({ shape }: { shape: MarkShape }) {
  return (
    <svg className="af-overview-mark" data-shape={shape} viewBox="0 0 14 14" aria-hidden="true">
      {shape === 'resolve' ? <path d="M7 1.5l6 11H1Z" /> : shape === 'gap' ? <path d="M7 1l6 6-6 6-6-6Z" /> : <circle cx={7} cy={7} r={4.5} />}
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

function RowName({ row }: { row: OutlineRow }) {
  const [says, language] = row.name !== null ? [row.name, row.nameLanguage] : [row.statement, row.statementLanguage];
  return (
    <>
      <span className="datum-mono">{row.identifier}</span>
      <span className="af-overview-name">{says ? caseText(says, language) : null}</span>
    </>
  );
}

/** A list of a group, its first few until all are asked for. */
function Items({ items, t, onShow }: { items: readonly Item[]; t: T; onShow: (id: string) => void }) {
  const [all, setAll] = useState(false);
  const shown = all ? items : items.slice(0, FIRST);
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
                      <Mark shape={shapeOf(concern)} />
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
}

export function OverviewView({ core, overview, outline, packages, title, version, t, onShow, onModule, onProblems, onAsk, unopened }: OverviewViewProps) {
  const read = useMemo(() => (overview ? new Case(overview, outline) : null), [overview, outline]);
  const marks = useMemo(() => (read ? marksOf(read.elements) : null), [read]);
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
  const lists = useMemo(() => (read ? { resolve: read.items(TO_RESOLVE), unfinished: read.items(NOT_FINISHED) } : { resolve: [], unfinished: [] }), [read]);
  const next = useMemo(() => read?.next() ?? null, [read]);
  const evidence = useMemo(() => {
    const solutions = read ? [...read.rows.values()].filter((row) => row.kind === 'solution' && row.away === null) : [];
    return { count: solutions.length, located: solutions.filter((row) => !read!.elements.get(row.id)!.incomplete.includes('noLocation')).length };
  }, [read]);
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
    return diagram ? <Picture diagram={diagram} marks={marks} label={t('overviewPicture', { name, reviewed: reviewed(of) })} onShow={onShow} /> : <div className="af-overview-picture" />;
  };
  const cells = (of: OverviewCounts) => (
    <>
      <td>{toResolve(of) > 0 ? <><Mark shape="resolve" /> {toResolve(of)}</> : '–'}</td>
      <td>{of.gaps > 0 ? <><Mark shape="gap" /> {of.gaps}</> : '–'}</td>
      <td>{of.incomplete > 0 ? <><Mark shape="incomplete" /> {of.incomplete}</> : '–'}</td>
      <td>
        {of.elements > 0 ? (
          <span className="af-overview-share">
            <Bar counts={of} /> {reviewed(of)}
          </span>
        ) : (
          '–'
        )}
      </td>
    </>
  );
  const rows = (id: string, name: ReactNode, plain: string, of: OverviewCounts, nodes: number, claims: () => Claim[], depth: number, show: () => void, showing: string): ReactNode => (
    <Fragment key={id}>
      <tr data-depth={depth}>
        <th scope="row" style={{ paddingInlineStart: `calc(${depth} * var(--datum-space-16))` }}>
          <button type="button" className="af-overview-toggle" aria-expanded={open.has(id)} onClick={() => toggle(id)}>
            <ChevronDown aria-hidden size={14} />
            {name}
          </button>
        </th>
        {cells(of)}
      </tr>
      {open.has(id) &&
        (nodes <= PICTURE_MOST || claims().length === 0 ? (
          <tr className="af-overview-opened">
            <td colSpan={5}>
              {picture(id, plain, of)}
              <Button variant="ghost" onClick={show}>
                {showing}
              </Button>
            </td>
          </tr>
        ) : (
          claims().map((claim) => claimRows(claim, depth + 1))
        ))}
    </Fragment>
  );
  const claimRows = (claim: Claim, depth: number): ReactNode =>
    rows(claim.row.id, <RowName row={claim.row} />, claim.row.identifier, claim.counts, claim.nodes.length, () => read.claimsUnder(claim.row.id), depth, () => onShow(claim.row.id), t('overviewShowInDiagram'));

  return (
    <section className="af-overview" aria-label={t('overview')} data-testid="overview" data-revision={overview.revision} data-form={pictured ? 'pictures' : 'table'}>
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
      <div className="af-overview-groups">
        <section aria-labelledby="overview-resolve">
          <h3 id="overview-resolve">{t('overviewToResolve')}</h3>
          <p className="af-overview-figure">{list(found) || t('overviewNothingFound')}</p>
          <Items items={lists.resolve} t={t} onShow={onShow} />
          {unplaced > 0 && (
            <Button variant="ghost" onClick={onProblems}>
              {t('overviewUnplaced', { count: unplaced })}
            </Button>
          )}
        </section>
        <section aria-labelledby="overview-unfinished">
          <h3 id="overview-unfinished">{t('overviewNotFinished')}</h3>
          <p className="af-overview-figure">
            {list([
              [counts.gaps, 'overviewGapCount'],
              [counts.incomplete, 'overviewIncompleteCount'],
            ]) || t('overviewNothingUnfinished')}
          </p>
          <Items items={lists.unfinished} t={t} onShow={onShow} />
        </section>
        <section aria-labelledby="overview-review">
          <h3 id="overview-review">
            {t('overviewReview')} <HelpTip label={t('overviewReviewAbout')} text={t('overviewReviewTip')} />
          </h3>
          <p className="af-overview-figure">{reviewed(counts)}</p>
          <Bar counts={counts} />
          <p className="af-overview-rest">
            {list([
              [counts.partly, 'overviewPartlyCount'],
              [counts.never, 'overviewNeverCount'],
              [counts.changed, 'overviewChangedCount'],
            ])}
          </p>
          {unopened && (
            <p className="af-overview-unopened">
              {t('overviewUnopened', { name: unopened.name })}{' '}
              <Button variant="ghost" onClick={unopened.onOpen}>
                {t('overviewOpenReview')}
              </Button>
            </p>
          )}
          {!pictured && next && (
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
      {(pictured || wanted.length > 0) && (
        <ul className="af-overview-legend" aria-label={t('overviewLegend')}>
          <li><i data-review="reviewed" />{t('overviewLegendReviewed')}</li>
          <li><i data-review="partly" />{t('overviewLegendPartly')}</li>
          <li><i data-review="never" />{t('overviewLegendNever')}</li>
          <li><Mark shape="resolve" />{t('overviewToResolve')}</li>
          <li><Mark shape="gap" />{t('overviewGap')}</li>
          <li><Mark shape="incomplete" />{t('overviewIncomplete')}</li>
        </ul>
      )}
      {pictured ? (
        <div className="af-overview-pictures">
          {overview.modules.map((module) => (
            <figure key={module.id} style={{ flexBasis: `${Math.ceil((pictures.get(module.id)?.bounds.width ?? 0) * LARGEST) + 32}px` }}>
              <figcaption>
                <button type="button" className="af-overview-module" onClick={() => onModule(module.id)}>
                  {moduleName(module.id, module.identifier)}
                </button>
                <span>{reviewed(module.counts)}</span>
              </figcaption>
              {picture(module.id, module.identifier, module.counts)}
            </figure>
          ))}
        </div>
      ) : (
        <table className="af-overview-table">
          <caption className="af-visually-hidden">{t('overviewTable')}</caption>
          <thead>
            <tr>
              <th scope="col">{t('overviewModule')}</th>
              <th scope="col">{t('overviewToResolve')}</th>
              <th scope="col">{t('overviewGaps')}</th>
              <th scope="col">{t('overviewIncomplete')}</th>
              <th scope="col">{t('overviewReview')}</th>
            </tr>
          </thead>
          <tbody>
            {[...overview.modules]
              .sort((a, b) => Number(needs(b.counts)) - Number(needs(a.counts)))
              .map((module) =>
                rows(module.id, <span className="af-overview-name">{moduleName(module.id, module.identifier)}</span>, module.identifier, module.counts, read.nodesOf(module.id).length, () => read.claimsOf(module.id), 0, () => onModule(module.id), t('overviewShowModule')),
              )}
          </tbody>
        </table>
      )}
    </section>
  );
}

/** A module with something to resolve or to finish comes first. */
const needs = (counts: OverviewCounts) => toResolve(counts) + counts.gaps + counts.incomplete > 0;
