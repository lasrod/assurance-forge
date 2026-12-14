// File ▸ Import GSN Metamodel File… (GF-2 of docs/roadmap/gsn-metamodel-files.md,
// GM5, as the maintainer decided on 13 December 2026): the file open
// read-only made into a SACM 2.3 case, written to a new file, or downloaded,
// and opened in its place. Nothing is decided here: each Context is carried
// as the editor writes one (W5). What has no SACM 2.3 class, a choice or an
// away context, is listed as it is carried, as confirmation. What refuses
// the file is listed in a table, each row's element shown in the diagram on
// Enter; the file stays open, unchanged.

import { useRef, useState } from 'react';
import { Button, Dialog, ReferenceLink, Table, type TableColumn } from './design';
import { caseText } from './caseText';
import type { ImportItem, ImportRefusal } from './core/Core';
import { isMessageKey, type MessageKey } from './i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** What the dialog shows: the file's name, what it lists, and what refused it. */
export interface ImportAsk {
  /** The name of the file imported. */
  source: string;
  /** Each choice and away context, carried the one way it is (PT10, MX7). */
  listed: ImportItem[];
  /** What refuses the file before it is made: not empty, nothing can be imported. */
  refused: ImportRefusal[];
  /** What refused the import when Import was pressed; null before. */
  after: ImportRefusal[] | null;
  /** Import is on its way: the save dialog, the write, the open. */
  busy: boolean;
}

/**
 * The name the imported case of the file named `source` is offered, as the
 * core names it (`af_api::gsn_metamodel::import_name`): `<stem>.sacm`, or
 * `<stem>-imported.sacm` when that is `source` itself.
 */
export function importName(source: string): string {
  const dot = source.lastIndexOf('.');
  const stem = dot > 0 ? source.slice(0, dot) : source;
  const name = `${stem}.sacm`;
  return name.toLowerCase() === source.toLowerCase() ? `${stem}-imported.sacm` : name;
}

/** A refusal's reason in words: its code's, else the code itself. */
export function importReason(refusal: ImportRefusal, t: T): string {
  const { code, detail } = refusal;
  if (code === 'AF-SAVE-010') return t('AF-SAVE-010', { document: detail ?? '' });
  return isMessageKey(code) ? t(code) : code;
}

/** A refusal's row id: its place, as two may name the same element. */
const rowId = (row: { index: number }) => String(row.index);

interface Row {
  index: number;
  refusal: ImportRefusal;
}

function columnsOf(t: T, onShow: (id: string) => void): TableColumn<Row>[] {
  return [
    {
      id: 'element',
      header: t('importElement'),
      width: '6rem',
      // An element is shown in the diagram, as Enter on its row shows it (decisions/0046 of DATUM).
      cell: (row) =>
        row.refusal.element ? (
          <ReferenceLink mono tabIndex={-1} onClick={() => onShow(row.refusal.element)} aria-label={t('importShowLabel', { id: row.refusal.element })}>
            {row.refusal.element}
          </ReferenceLink>
        ) : (
          t('importWholeFile')
        ),
      links: true,
      truncate: true,
      rowHeader: true,
    },
    {
      id: 'reason',
      header: t('importReason'),
      share: 4,
      minWidth: '12rem',
      cell: (row) => (
        <>
          {importReason(row.refusal, t)}
          {row.refusal.detail && row.refusal.code !== 'AF-SAVE-010' && (
            <>
              {' '}
              <span className="datum-mono af-import-detail">{row.refusal.detail}</span>
            </>
          )}
        </>
      ),
    },
    { id: 'code', header: t('importCode'), width: '8rem', cell: (row) => row.refusal.code, className: 'datum-mono', truncate: true },
  ];
}

/** Why the file is not imported, a row each: Enter on a row shows its element in the diagram. */
function Refusals({ refusals, t, onShow }: { refusals: ImportRefusal[]; t: T; onShow: (id: string) => void }) {
  const rows = refusals.map((refusal, index) => ({ index, refusal }));
  const [selected, setSelected] = useState<string | null>(null);
  // Enter shows a row's element only where one is named: not the file's own content.
  const showable = rows.some((row) => row.refusal.element !== '');
  return (
    <div className="af-import-refusals" data-testid="import-refusals">
      <Table
        label={t('importRefusalsLabel')}
        columns={columnsOf(t, onShow)}
        rows={rows}
        getRowId={rowId}
        selected={selected}
        onSelect={setSelected}
        onAction={
          showable
            ? (id) => {
                const element = rows[Number(id)]?.refusal.element;
                if (element) onShow(element);
              }
            : undefined
        }
        actionHint={showable ? t('importShowHint') : undefined}
        windowFrom={Infinity}
      />
    </div>
  );
}

/** One choice or away context, as it is carried. */
function Item({ item, t, onShow }: { item: ImportItem; t: T; onShow: (id: string) => void }) {
  const away = item.class === 'awayContext';
  // A GSN Metamodel file often names an element by its identifier: said once.
  const name = item.name && item.name.trim() !== item.id ? item.name : null;
  return (
    <li className="af-import-item" data-testid="import-item" data-id={item.id}>
      <div className="af-import-item-head">
        <ReferenceLink mono onClick={() => onShow(item.id)} aria-label={t('importShowLabel', { id: item.id })}>
          {item.id}
        </ReferenceLink>
        <span className="datum-meta">{t(away ? 'importAwayContext' : 'kindChoice')}</span>
      </div>
      <p className="af-import-carried" data-testid="import-carried">
        {away ? t('importAwayCarried', { cites: item.cites ?? '' }) : t('importChoiceCarried')}
      </p>
      {(name || item.statement) && (
        <div className="af-import-texts">
          <span className="datum-meta">{t(away ? 'importAwayKept' : 'importChoiceText')}</span>
          {name && <span className="af-import-name">{caseText(name, item.nameLanguage)}</span>}
          {item.statement && <span>{caseText(item.statement, item.statementLanguage)}</span>}
        </div>
      )}
    </li>
  );
}

export function ImportDialog({
  ask,
  t,
  downloads,
  onImport,
  onShow,
  onCancel,
  returnFocus,
}: {
  ask: ImportAsk | null;
  t: T;
  /** The browser downloads the case; the desktop asks where to write it. */
  downloads: boolean;
  onImport: () => void;
  /** Closes the dialog and shows the element in the diagram. */
  onShow: (id: string) => void;
  onCancel: () => void;
  /** Where the focus goes as the dialog closes: its opener while it is there, else the diagram. */
  returnFocus: () => HTMLElement | null;
}) {
  const importButton = useRef<HTMLButtonElement>(null);
  const open = ask !== null;
  // What was last shown stays as it closes, so the same dialog closes, giving
  // the focus back, rather than another being drawn in its place.
  const last = useRef<ImportAsk | null>(null);
  if (ask) last.current = ask;
  const shown = ask ?? last.current;
  const onOpenChange = (next: boolean) => {
    if (!next) onCancel();
  };
  if (shown && shown.refused.length > 0) {
    // Refused before anything is made: nothing the user does here helps.
    return (
      <Dialog
        className="af-import-dialog"
        returnFocus={returnFocus}
        title={t('importRefusedTitle', { name: shown.source })}
        description={t('importRefusedCount', { count: shown.refused.length })}
        open={open}
        onOpenChange={onOpenChange}
        actions={(close) => (
          <Button onClick={close} data-testid="import-close">
            {t('close')}
          </Button>
        )}
      >
        <Refusals refusals={shown.refused} t={t} onShow={onShow} />
      </Dialog>
    );
  }
  const items = shown?.listed ?? [];
  const after = shown?.after ?? null;
  return (
    <Dialog
      className="af-import-dialog"
      returnFocus={returnFocus}
      title={t('importTitle', { name: shown?.source ?? '' })}
      description={downloads ? t('importIntroDownload', { name: importName(shown?.source ?? '') }) : t('importIntro')}
      open={open}
      onOpenChange={onOpenChange}
      initialFocus={importButton}
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button ref={importButton} variant="primary" loading={ask?.busy} onClick={onImport} data-testid="import-confirm">
            {t('importAction')}
          </Button>
        </>
      )}
    >
      {after && after.length > 0 && (
        <>
          <p className="af-away-refusal" role="alert" data-testid="import-not-imported">
            {/* One reason is said with it, so it is heard without finding the table. */}
            {after.length === 1 && after[0] ? t('importNotImportedBecause', { reason: importReason(after[0], t) }) : t('importNotImported', { count: after.length })}
          </p>
          <Refusals refusals={after} t={t} onShow={onShow} />
        </>
      )}
      {items.length > 0 && (
        <section className="af-import-section" aria-labelledby="af-import-carried-heading">
          <h3 id="af-import-carried-heading" className="datum-field-label af-import-heading">
            {t('importCarriedHeading', { count: items.length })}
          </h3>
          <ul className="af-import-items" data-testid="import-items">
            {items.map((item) => (
              <Item key={item.id} item={item} t={t} onShow={onShow} />
            ))}
          </ul>
        </section>
      )}
    </Dialog>
  );
}
