// What a change file affects (#1489), in place of the overview's groups
// while it is held: what changed, the reports to look at again with why and
// what they are cited for, and what is not known, which is never said to be
// unaffected. Everything is read from the core.

import { useState, type ReactNode } from 'react';
import type { ChangeImpact, ChangeReport, OutlineRow } from '../core/Core';
import { Button, ChevronDown, SegmentedControl } from '../design';
import type { MessageKey } from '../i18n/messages';
import { caseText } from '../shared/caseText';
import { before, citedFor, reportsOf, thingsOf, unknownOf, type Thing } from './change';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

const FIRST = 5;

export type ChangeShown = 'change' | 'review';

/** The marks of the pictures and the table, beside their words. */
export function ChangeKey({ mark }: { mark: 'again' | 'rests' | 'unknown' | 'none' | 'rest' }) {
  return (
    <i className="af-change-key" data-mark={mark} aria-hidden="true">
      {mark === 'unknown' ? '?' : null}
    </i>
  );
}

/** What the change file is, and which of the two the overview shows. */
export function ChangeHead({ impact, shown, t, onShown, onClose }: { impact: ChangeImpact; shown: ChangeShown; t: T; onShown: (shown: ChangeShown) => void; onClose: () => void }) {
  return (
    <section className="af-change-head" aria-labelledby="overview-change">
      <div>
        <h3 id="overview-change" tabIndex={-1}>
          {t('changesTitle', { name: impact.name })}
        </h3>
        {impact.madeAt !== null && <p>{t('changesMade', { when: impact.madeAt })}</p>}
      </div>
      <SegmentedControl<ChangeShown>
        legend={t('changesShown')}
        name="overview-change-shown"
        options={[
          { value: 'change', label: t('changesShownChange') },
          { value: 'review', label: t('changesShownReview') },
        ]}
        value={shown}
        onChange={onShown}
      />
      <Button variant="ghost" onClick={onClose}>
        {t('changesClose')}
      </Button>
    </section>
  );
}

/** A list, its first few until all are asked for. */
function Few<Item>({ items, t, children }: { items: readonly Item[]; t: T; children: (item: Item) => ReactNode }) {
  const [all, setAll] = useState(false);
  // One more takes the room its button would.
  const most = items.length === FIRST + 1 ? items.length : FIRST;
  if (items.length === 0) return null;
  return (
    <>
      <ul className="af-overview-items" data-all={all || undefined}>
        {(all ? items : items.slice(0, most)).map(children)}
      </ul>
      {items.length > most && (
        <Button variant="ghost" aria-expanded={all} onClick={() => setAll(!all)}>
          {all ? t('overviewShowFewer') : t('overviewShowAll', { count: items.length })}
        </Button>
      )}
    </>
  );
}

/** How much is not known, in words; never "0 reports" while something else is not. */
export function unknownWords({ reports, others }: ReturnType<typeof unknownOf>, t: T): string {
  return [...(reports > 0 || others === 0 ? [t('changesReports', { count: reports })] : []), ...(others > 0 ? [t('changesOthers', { count: others })] : [])].join(t('overviewListComma'));
}

/** A thing's version before and now, in words. */
function versions(thing: Thing, t: T): ReactNode {
  const examined = before(thing).join(t('overviewListComma')) || t('changesNoVersion');
  // Covered without a version: nothing says it is the one there now.
  if (thing.now !== null && thing.compared === 'notKnown') return t('changesUnversioned', { now: thing.now });
  if (thing.now === null) return t('changesNotNamed', { version: examined });
  if (thing.compared === 'same') return t('changesSame', { version: examined });
  // An arrow is read in many ways, or not at all.
  return (
    <>
      <b aria-hidden="true">{t('changesFromTo', { from: examined, to: thing.now })}</b>
      <span className="af-visually-hidden">{t('changesFromToSaid', { from: examined, to: thing.now })}</span>
    </>
  );
}

const nameOf = (thing: Pick<Thing, 'name' | 'nameLanguage' | 'key'>, t: T) =>
  thing.name ? caseText(thing.name, thing.nameLanguage, thing.name) : <span className="datum-mono">{thing.key ?? t('changesNoName')}</span>;

export function ChangeGroups({
  impact,
  rows,
  open,
  t,
  onOpen,
  onShow,
}: {
  impact: ChangeImpact;
  rows: ReadonlyMap<string, OutlineRow>;
  /** The reports opened, by SACM id. */
  open: ReadonlySet<string>;
  t: T;
  onOpen: (id: string) => void;
  onShow: (id: string) => void;
}) {
  const [allThings, setAllThings] = useState(false);
  const things = thingsOf(impact);
  const again = reportsOf(impact, 'lookAgain');
  const unknown = reportsOf(impact, 'notKnown');
  const cited = new Set(again.flatMap((report) => report.evidence)).size;
  const same = things.filter((thing) => thing.compared === 'same');
  const thing = (thing: Thing) => (
    <li key={`${thing.key ?? ''} ${thing.name ?? ''}`} className="af-change-thing" data-compared={thing.compared}>
      <span>{nameOf(thing, t)}</span>
      <span>{versions(thing, t)}</span>
    </li>
  );
  const unaffected = reportsOf(impact, 'notAffected');
  const goals = new Set(again.flatMap((report) => report.rests).filter((id) => rows.get(id)?.kind === 'goal' && rows.get(id)?.away === null)).size;
  const unsaid = unknown.filter((report) => report.inputs.every((input) => input.itself) && !report.unread);
  const partly = unknown.filter((report) => !unsaid.includes(report));
  const report = (each: ChangeReport) => <Report key={each.artifact} report={each} rows={rows} open={open.has(each.artifact)} t={t} onOpen={() => onOpen(each.artifact)} onShow={onShow} />;
  const nodes = (ids: readonly string[]) => (
    <Few items={ids} t={t}>
      {(id) => <Node key={id} id={id} rows={rows} onShow={onShow} mark="unknown" />}
    </Few>
  );
  const notKnown = unknownOf(impact);
  return (
    <div className="af-overview-groups af-change-groups">
      <section aria-labelledby="overview-changed" data-part>
        <h3 id="overview-changed" tabIndex={-1}>{t('changesChanged')}</h3>
        <p className="af-overview-figure">{things.length === 0 ? t('changesNothingCovered') : t('changesChangedCount', { changed: things.filter((each) => each.compared === 'changed').length, count: things.length })}</p>
        {same.length < things.length && (
          <Few items={things.filter((each) => each.compared !== 'same')} t={t}>
            {thing}
          </Few>
        )}
        {/* What did not change makes room for the diagrams until asked for. */}
        {same.length > 0 && (
          <>
            {allThings && <ul className="af-overview-items" data-all>{same.map(thing)}</ul>}
            <Button variant="ghost" aria-expanded={allThings} onClick={() => setAllThings(!allThings)}>
              {allThings ? t('changesHideSame') : t('changesShowSame', { count: same.length })}
            </Button>
          </>
        )}
        {impact.unused.length > 0 && (
          <>
            <h4>{t('changesUnused')}</h4>
            <p className="datum-mono">{impact.unused.join(t('overviewListComma'))}</p>
          </>
        )}
      </section>
      <section aria-labelledby="overview-again" data-part>
        <h3 id="overview-again" tabIndex={-1}>{t('changesAgain')}</h3>
        <p className="af-overview-figure">
          {again.length === 0
            ? t('changesNothingAgain')
            : [t('changesReports', { count: again.length }), t('changesCited', { count: cited })].join(t('overviewListComma'))}
        </p>
        {goals > 0 && <p>{t('changesGoals', { count: goals })}</p>}
        <Few items={again} t={t}>
          {report}
        </Few>
      </section>
      <section aria-labelledby="overview-unknown" data-part>
        <h3 id="overview-unknown" tabIndex={-1}>{t('changesUnknown')}</h3>
        <p className="af-overview-figure">{notKnown.reports + notKnown.others === 0 ? t('changesNothingUnknown') : unknownWords(notKnown, t)}</p>
        {unsaid.length > 0 && (
          <>
            <h4>{t('changesUnsaid')}</h4>
            <Few items={unsaid} t={t}>
              {report}
            </Few>
          </>
        )}
        {partly.length > 0 && (
          <>
            <h4>{t('changesPartly')}</h4>
            <Few items={partly} t={t}>
              {report}
            </Few>
          </>
        )}
        {impact.noReport.length > 0 && (
          <>
            <h4>{t('changesNoReport')}</h4>
            {nodes(impact.noReport)}
          </>
        )}
        {impact.elsewhere.length > 0 && (
          <>
            <h4>{t('changesElsewhere')}</h4>
            {nodes(impact.elsewhere)}
          </>
        )}
      </section>
      {unaffected.length > 0 && (
        <section aria-labelledby="overview-unaffected" data-part>
          <h3 id="overview-unaffected" tabIndex={-1}>{t('changesUnaffected')}</h3>
          <p>{t('changesUnaffectedCount', { count: unaffected.length })}</p>
          <Few items={unaffected} t={t}>
            {report}
          </Few>
        </section>
      )}
    </div>
  );
}

/** An element, which a press shows in the diagram. */
function Node({ id, rows, mark, onShow }: { id: string; rows: ReadonlyMap<string, OutlineRow>; mark: 'again' | 'rests' | 'unknown' | 'none'; onShow: (id: string) => void }) {
  const row = rows.get(id);
  if (!row) return null;
  const [says, language] = row.name !== null ? [row.name, row.nameLanguage] : [row.statement, row.statementLanguage];
  return (
    <li>
      <button type="button" className="af-overview-item" onClick={() => onShow(id)}>
        <ChangeKey mark={mark} />
        <span className="datum-mono">{row.identifier}</span>
        <span className="af-overview-name">{says ? caseText(says, language, says) : null}</span>
      </button>
    </li>
  );
}

/** A report: opened, why it is where it is, and the evidence that cites it. */
function Report({ report, rows, open, t, onOpen, onShow }: { report: ChangeReport; rows: ReadonlyMap<string, OutlineRow>; open: boolean; t: T; onOpen: () => void; onShow: (id: string) => void }) {
  const mark = report.state === 'lookAgain' ? 'again' : report.state === 'notKnown' ? 'unknown' : 'none';
  const claims = citedFor(report).flatMap((id) => rows.get(id)?.identifier ?? []);
  const said = report.state === 'notAffected' ? report.inputs : report.inputs.filter((input) => input.compared !== 'same');
  return (
    <li>
      <button type="button" className="af-overview-item af-change-report" aria-expanded={open} onClick={onOpen}>
        <ChangeKey mark={mark} />
        <span className="af-change-said">
          <span>{report.name ? caseText(report.name, report.nameLanguage, report.name) : t('changesNoName')}</span>
          {claims.length > 0 && <span className="af-change-for">{t('changesFor', { names: claims.join(t('overviewListComma')) })}</span>}
        </span>
        <ChevronDown aria-hidden size={14} />
      </button>
      {open && (
        <div className="af-change-opened">
          {said.map((input) => (
            <p key={`${input.key ?? ''} ${input.name ?? ''}`}>
              {nameOf(input, t)} <span>{versions(input, t)}</span>
              {input.compared === 'changed' && input.note !== null && <span className="af-change-note">{input.note}</span>}
            </p>
          ))}
          {report.unread && <p>{t('changesUnread')}</p>}
          <p className="af-change-label">{t('changesCitedBy')}</p>
          <ul aria-label={t('changesCitedBy')}>
            {report.evidence.map((id) => (
              <Node key={id} id={id} rows={rows} mark={mark} onShow={onShow} />
            ))}
          </ul>
        </div>
      )}
    </li>
  );
}
