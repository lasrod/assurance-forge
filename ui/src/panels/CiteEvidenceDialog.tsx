// Cite existing evidence… (#1380, W101): a Solution cites an Artifact or a
// Resource the file holds already, chosen from a table filtered as the
// connect and away dialogs' are. Every Artifact and Resource of the open file
// is listed, those nothing cites included; one this Solution cites already
// stays listed, last, and the Cite action is unavailable on it, saying who
// cites it. A citation is one undo step; a refusal is shown and the dialog
// stays.

import { useMemo, useRef, useState, type ReactNode } from 'react';
import type { CitableRow } from '../core/Core';
import { caseText } from '../shared/caseText';
import { folded } from '../diagram/ConnectDialog';
import { Button, Dialog, Field, Table, type TableColumn } from '../design';
import { DialogForm } from '../shared/DialogForm';
import type { MessageKey } from '../i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** What the dialog asks for: a citation by the Solution `evidence`, from what `revision` lists. */
export interface CiteAsk {
  evidence: string;
  /** The Solution's identifier, which the title names. */
  identifier: string;
  revision: number;
  rows: readonly CitableRow[];
}

/** Whether the Solution `evidence` cites the row already: it is listed, unavailable. */
export function citedBy(row: CitableRow, evidence: string): boolean {
  return row.citedBy.some((node) => node.id === evidence);
}

/** What names a row: its name, else a Resource's location, else its id, as the status quotes it. */
export function citableName(row: CitableRow): { text: string; language: string | null | undefined; location: boolean } {
  const name = row.name?.trim();
  if (name) return { text: name, language: row.nameLanguage, location: false };
  const location = row.location?.trim();
  if (location) return { text: location, language: undefined, location: true };
  return { text: row.id, language: undefined, location: false };
}

/** The rows whose name, location, version, date, owner, status, id or citers hold `text`; all of them when it is blank. */
export function citeFilter(rows: readonly CitableRow[], text: string): readonly CitableRow[] {
  const wanted = folded(text.trim());
  if (!wanted) return rows;
  return rows.filter((row) =>
    [row.name ?? '', row.location ?? '', row.version ?? '', row.date ?? '', row.owner ?? '', row.status ?? '', row.id, ...row.citedBy.map((node) => node.identifier)].some((held) =>
      folded(held).includes(wanted),
    ),
  );
}

/** How many citers a row's Cited by names before "and N more", as "Shared with" does with more room. */
export const CITED_BY_SHOWN = 3;

/** The rows in the file's order, those the Solution `evidence` cites already last: what it may cite comes first. */
export function citableOrder(rows: readonly CitableRow[], evidence: string): readonly CitableRow[] {
  return [...rows.filter((row) => !citedBy(row, evidence)), ...rows.filter((row) => citedBy(row, evidence))];
}

/** A row's Cited by: the first citers' identifiers, then "and N more", never "and 1 more", or none. */
export function citedByParts(row: CitableRow, t: T): { identifiers: string; more: string | null } {
  const all = row.citedBy.map((node) => node.identifier);
  const shown = all.length > CITED_BY_SHOWN + 1 ? all.slice(0, CITED_BY_SHOWN) : all;
  const more = all.length - shown.length;
  return { identifiers: shown.join(t('listSeparator')), more: more > 0 ? t('sharedWithMore', { count: more }) : null };
}

/** A row's Cited by as one text. */
export function citedByText(row: CitableRow, t: T): string {
  const { identifiers, more } = citedByParts(row, t);
  return more === null ? identifiers : identifiers + t('sharedWithMoreBefore') + more;
}

/** The columns; the status's only where a row has one (#1416). An owner is found by the filter: a column of it would push Cited by out of the dialog. */
function columnsOf(t: T, evidence: string, rows: readonly CitableRow[]): TableColumn<CitableRow>[] {
  const name = (row: CitableRow): ReactNode => {
    const text = row.name?.trim();
    if (text) return caseText(text, row.nameLanguage);
    const location = row.location?.trim();
    if (location) return <span className="datum-mono">{location}</span>;
    return <span className="af-away-none">{t(row.class === 'Resource' ? 'citeUnnamedResource' : 'citeUnnamedArtifact', { id: row.id })}</span>;
  };
  const none = (key: MessageKey) => <span className="af-away-none">{t(key)}</span>;
  // The identifiers in mono, the words not; one this Solution cites says so, under them.
  const citers = (row: CitableRow): ReactNode => {
    if (row.citedBy.length === 0) return none('citeCitedByNothing');
    const { identifiers, more } = citedByParts(row, t);
    return (
      <>
        <span className="datum-mono">{identifiers}</span>
        {more !== null && t('sharedWithMoreBefore') + more}
        {citedBy(row, evidence) && <span className="af-away-none af-cite-own">{t('citeThisSolution')}</span>}
      </>
    );
  };
  const approval: TableColumn<CitableRow>[] = rows.some((row) => row.status)
    ? [{ id: 'status', header: t('propertyStatus'), share: 1, minWidth: '6rem', cell: (row) => row.status?.trim() || none('citeNoValue'), truncate: true }]
    : [];
  return [
    // With the mark: the column that stays as the table scrolls sideways (#1999).
    {
      id: 'name',
      header: t('citeNameOrLocation'),
      share: 5,
      minWidth: '12rem',
      icon: () => <span className="af-away-radio" aria-hidden="true" />,
      cell: name,
      rowHeader: true,
    },
    { id: 'kind', header: t('citeKind'), width: '6.5rem', cell: (row) => t(row.class === 'Resource' ? 'citeKindResource' : 'citeKindArtifact'), truncate: true },
    { id: 'version', header: t('propertyVersion'), share: 1, minWidth: '5rem', cell: (row) => row.version?.trim() || none('citeNoValue'), className: 'datum-mono', truncate: true },
    { id: 'date', header: t('propertyDate'), share: 1, minWidth: '6.5rem', cell: (row) => row.date?.trim() || none('citeNoValue'), className: 'datum-mono', truncate: true },
    ...approval,
    { id: 'citers', header: t('citeCitedBy'), share: 2, minWidth: '6rem', cell: citers },
  ];
}

export function CiteEvidenceDialog(props: {
  ask: CiteAsk | null;
  t: T;
  onCancel: () => void;
  /** Cites it; answers why it was not, in words, or null. */
  onDone: (ask: CiteAsk, row: CitableRow) => Promise<string | null>;
}) {
  // A fresh body for each ask, so its first row that may be cited is chosen.
  const { ask } = props;
  const key = ask ? `${ask.evidence}|${ask.revision}` : 'closed';
  return <CiteEvidenceDialogBody key={key} {...props} />;
}

function CiteEvidenceDialogBody({
  ask,
  t,
  onCancel,
  onDone,
}: {
  ask: CiteAsk | null;
  t: T;
  onCancel: () => void;
  onDone: (ask: CiteAsk, row: CitableRow) => Promise<string | null>;
}) {
  const evidence = ask?.evidence ?? '';
  const all = useMemo(() => citableOrder(ask?.rows ?? [], evidence), [ask, evidence]);
  const [text, setText] = useState('');
  const rows = useMemo(() => citeFilter(all, text), [all, text]);
  const firstFree = (of: readonly CitableRow[]) => (of.find((row) => !citedBy(row, evidence)) ?? of[0])?.id ?? null;
  const [rowId, setRowId] = useState<string | null>(() => firstFree(rows));
  const chosen = rows.find((row) => row.id === rowId) ?? null;
  const action = useRef<HTMLButtonElement>(null);
  // The core's refusal, an error; apart from why the row chosen cannot be cited, which is no error.
  const [refusal, setRefusal] = useState<string | null>(null);
  const [unavailable, setUnavailable] = useState<string | null>(null);
  const clear = () => {
    setRefusal(null);
    setUnavailable(null);
  };
  const [busy, setBusy] = useState(false);
  const columns = useMemo(() => columnsOf(t, evidence, rows), [t, evidence, rows]);
  const cited = chosen !== null && citedBy(chosen, evidence);
  const missing = chosen === null || cited;
  const why =
    chosen === null
      ? text.trim()
        ? t('awayNoMatch', { text: text.trim() })
        : t('citeNone')
      : t('citeAlreadyCited', { identifier: ask?.identifier ?? '' });

  const keepOrFirst = (next: readonly CitableRow[]) => {
    if (next.length > 0 && !next.some((row) => row.id === rowId)) setRowId(firstFree(next));
  };
  const cite = (row: CitableRow | null) => {
    if (!ask || !row || busy) return;
    // One it cites already: said where the choice is, nothing sent.
    if (citedBy(row, evidence)) {
      setRefusal(null);
      setUnavailable(t('citeAlreadyCited', { identifier: ask.identifier }));
      return;
    }
    setUnavailable(null);
    setBusy(true);
    void onDone(ask, row).then((reason) => {
      setBusy(false);
      setRefusal(reason);
    });
  };
  return (
    <Dialog
      className="af-away-dialog af-cite-dialog"
      title={ask ? t('citeEvidenceTitle', { identifier: ask.identifier }) : ''}
      open={ask !== null}
      onOpenChange={(next) => {
        if (!next) onCancel();
      }}
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button ref={action} variant="primary" unavailable={missing} reason={why} loading={busy} onClick={() => cite(chosen)} data-testid="cite-confirm">
            {t('citeAction')}
          </Button>
        </>
      )}
    >
      {/* Enter in the filter cites the row chosen. */}
      <DialogForm action={action} missing={missing} className="af-away-add" onDone={() => cite(chosen)} data-testid="cite-dialog">
        <Field
          label={t('awayFilter')}
          placeholder={t('citeFilterHint')}
          value={text}
          autoFocus
          autoComplete="off"
          spellCheck={false}
          onChange={(event) => {
            setText(event.target.value);
            keepOrFirst(citeFilter(all, event.target.value));
            clear();
          }}
          data-testid="cite-filter"
        />
        <div className="af-away-table" data-testid="cite-elements">
          <Table
            label={t('citeEvidenceTable')}
            columns={columns}
            rows={rows}
            getRowId={(row) => row.id}
            selected={chosen?.id ?? null}
            onSelect={(id) => {
              setRowId(id);
              clear();
            }}
            onAction={(id) => cite(rows.find((row) => row.id === id) ?? null)}
            actionHint={t('citeActionHint')}
            emptyLabel={text.trim() ? t('awayNoMatch', { text: text.trim() }) : t('citeNone')}
          />
        </div>
        <p className="datum-meta af-away-count" role="status" data-testid="cite-count">
          {text.trim() ? t('citeShown', { shown: rows.length, count: all.length }) : t('citeCount', { count: all.length })}
        </p>
        {unavailable && (
          <p className="datum-meta" role="status" data-testid="cite-unavailable">
            {unavailable}
          </p>
        )}
        {refusal && (
          <p className="af-away-refusal" role="alert" data-testid="cite-refusal">
            {refusal}
          </p>
        )}
      </DialogForm>
    </Dialog>
  );
}
