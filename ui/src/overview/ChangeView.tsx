// What a change file affects (#1489), in place of the overview's groups
// while it is held: what changed, the reports to look at again with why and
// what they are cited for, and what is not known, which is never said to be
// unaffected. Everything is read from the core.

import { useState, type ReactNode } from 'react';
import type { ChangeImpact, ChangeReport, OutlineRow } from '../core/Core';
import { Button, ChevronDown, SegmentedControl } from '../design';
import type { MessageKey } from '../i18n/messages';
import { caseText } from '../shared/caseText';
import { before, citedFor, reportsOf, thingsOf, type Thing } from './change';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

const FIRST = 5;

export type ChangeShown = 'change' | 'review';

/** The marks of the pictures and the table, beside their words. */
export function ChangeKey({ mark }: { mark: 'again' | 'rests' | 'unknown' | 'rest' }) {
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

/** A thing's version before and now, in words. */
function versions(thing: Thing, t: T): string {
  const examined = before(thing).join(t('overviewListComma')) || t('changesNoVersion');
  if (thing.now === null) return t('changesNotNamed', { version: examined });
  return thing.compared === 'same' ? t('changesSame', { version: examined }) : t('changesFromTo', { from: examined, to: thing.now });
}

const nameOf = (thing: Pick<Thing, 'name' | 'nameLanguage' | 'key'>, t: T) =>
  thing.name ? caseText(thing.name, thing.nameLanguage, thing.name) : <span className="datum-mono">{thing.key ?? t('changesNoName')}</span>;

export function ChangeGroups({ impact, rows, t, onShow }: { impact: ChangeImpact; rows: ReadonlyMap<string, OutlineRow>; t: T; onShow: (id: string) => void }) {
  const things = thingsOf(impact);
  const again = reportsOf(impact, 'lookAgain');
  const unknown = reportsOf(impact, 'notKnown');
  const unaffected = reportsOf(impact, 'notAffected').length;
  const goals = new Set(again.flatMap((report) => report.rests).filter((id) => rows.get(id)?.kind === 'goal' && rows.get(id)?.away === null)).size;
  const unsaid = unknown.filter((report) => report.inputs.length === 0 && !report.unread);
  const partly = unknown.filter((report) => !unsaid.includes(report));
  const report = (each: ChangeReport) => <Report key={each.artifact} report={each} rows={rows} t={t} onShow={onShow} />;
  const nodes = (ids: readonly string[]) => (
    <Few items={ids} t={t}>
      {(id) => <Node key={id} id={id} rows={rows} onShow={onShow} mark="unknown" />}
    </Few>
  );
  const nothingUnknown = unknown.length + impact.noReport.length + impact.elsewhere.length === 0;
  return (
    <div className="af-overview-groups af-change-groups">
      <section aria-labelledby="overview-changed">
        <h3 id="overview-changed">{t('changesChanged')}</h3>
        <p className="af-overview-figure">{t('changesChangedCount', { changed: things.filter((thing) => thing.compared === 'changed').length, count: things.length })}</p>
        <Few items={things} t={t}>
          {(thing) => (
            <li key={`${thing.key ?? ''} ${thing.name ?? ''}`} className="af-change-thing" data-compared={thing.compared}>
              <span>{nameOf(thing, t)}</span>
              <span>{versions(thing, t)}</span>
            </li>
          )}
        </Few>
        {impact.unused.length > 0 && (
          <>
            <h4>{t('changesUnused')}</h4>
            <p className="datum-mono">{impact.unused.join(t('overviewListComma'))}</p>
          </>
        )}
      </section>
      <section aria-labelledby="overview-again">
        <h3 id="overview-again">{t('changesAgain')}</h3>
        <p className="af-overview-figure">
          {again.length === 0
            ? t('changesNothingAgain')
            : [t('changesReports', { count: again.length }), ...(goals > 0 ? [t('changesGoals', { count: goals })] : [])].join(t('overviewListComma'))}
        </p>
        <Few items={again} t={t}>
          {report}
        </Few>
      </section>
      <section aria-labelledby="overview-unknown">
        <h3 id="overview-unknown">{t('changesUnknown')}</h3>
        <p className="af-overview-figure">{nothingUnknown ? t('changesNothingUnknown') : t('changesReports', { count: unknown.length })}</p>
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
        {unaffected > 0 && (
          <>
            <h4>{t('changesUnaffected')}</h4>
            <p>{t('changesUnaffectedCount', { count: unaffected })}</p>
          </>
        )}
      </section>
    </div>
  );
}

/** An element, which a press shows in the diagram. */
function Node({ id, rows, mark, onShow }: { id: string; rows: ReadonlyMap<string, OutlineRow>; mark: 'again' | 'rests' | 'unknown'; onShow: (id: string) => void }) {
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

/** A report: opened, what of it changed, and the evidence that cites it. */
function Report({ report, rows, t, onShow }: { report: ChangeReport; rows: ReadonlyMap<string, OutlineRow>; t: T; onShow: (id: string) => void }) {
  const [open, setOpen] = useState(false);
  const mark = report.state === 'lookAgain' ? 'again' : 'unknown';
  const claims = citedFor(report).flatMap((id) => rows.get(id)?.identifier ?? []);
  const said = report.inputs.filter((input) => input.compared !== 'same');
  return (
    <li>
      <button type="button" className="af-overview-item af-change-report" aria-expanded={open} onClick={() => setOpen(!open)}>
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
          <h4>{t('changesCitedBy')}</h4>
          <ul>
            {report.evidence.map((id) => (
              <Node key={id} id={id} rows={rows} mark={mark} onShow={onShow} />
            ))}
          </ul>
        </div>
      )}
    </li>
  );
}
