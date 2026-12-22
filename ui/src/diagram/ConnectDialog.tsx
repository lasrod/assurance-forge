// Connect Child…, Connect to Parent… and Connect to another parent… chosen
// from a list (#1324): the keyboard's way to what the canvas marks, the
// elements the core allows there, in a table filtered as the away element
// dialog's is (W60). Where the element allows either line, support or
// context (an away goal or a module reference, W47, W96), the line is asked
// each time, with neither chosen first. A refusal is shown and the dialog
// stays.

import { useId, useMemo, useRef, useState, type ReactNode } from 'react';
import type { ConnectTarget, NodeKind } from '../core/Core';
import { caseText } from '../shared/caseText';
import { Button, Dialog, Field, SegmentedControl, Table, type TableColumn } from '../design';
import { DialogForm } from '../shared/DialogForm';
import type { MessageKey } from '../i18n/messages';
import type { ReferenceJoin } from '../panels/ReferenceDialog';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** Which side the connection is chosen from: the node's parent, its first parent, or a child of the node. */
export type ConnectMode = 'other' | 'first' | 'child';

/** An element the connection may be made to, as the table lists it. */
export interface ConnectRow {
  id: string;
  identifier: string;
  /** The module that holds it; the table shows it where the rows are of more than one. */
  module: string | null;
  /** Its kind, in words: an away element's says so. */
  kind: string;
  name: string | null;
  nameLanguage: string | null;
  statement: string | null;
  statementLanguage: string | null;
  target: ConnectTarget;
}

/** What the dialog asks for: a connection from the node `source`, from the targets of `revision`. */
export interface ConnectAsk {
  mode: ConnectMode;
  source: string;
  /** The node's identifier, which the title names. */
  sourceIdentifier: string;
  /** The node's kind, which a refusal names. */
  about: NodeKind | null;
  revision: number;
  rows: ConnectRow[];
}

/**
 * Text as the filter compares it: full-width letters and digits as their
 * ASCII, and case ignored the same way in every locale.
 */
export function folded(text: string): string {
  return text.normalize('NFKC').toLowerCase();
}

/** The rows whose identifier, module, name or statement holds `text`; all of them when it is blank. */
export function connectFilter(rows: readonly ConnectRow[], text: string): readonly ConnectRow[] {
  const wanted = folded(text.trim());
  if (!wanted) return rows;
  return rows.filter((row) => [row.identifier, row.module ?? '', row.name ?? '', row.statement ?? ''].some((held) => folded(held).includes(wanted)));
}

/** Whether the line is the user's to choose there: both are allowed. */
export function joinAsked(target: ConnectTarget | undefined | null): boolean {
  return target ? target.support && target.context : false;
}

/**
 * The line where the place allows only one (true: context, false: support),
 * sent as said; null where both are allowed, which is asked, or neither.
 */
export function oneLine(target: ConnectTarget | undefined | null): boolean | null {
  if (!target || target.support === target.context) return null;
  return target.context;
}

/** The line the row would get: support, context, or either, asked. */
function lineOf(target: ConnectTarget): MessageKey {
  if (target.support && target.context) return 'connectEither';
  return target.context ? 'referenceAsContext' : 'referenceInSupport';
}

const TITLES: Record<ConnectMode, MessageKey> = {
  other: 'connectOtherTitle',
  first: 'connectParentTitle',
  child: 'connectChildTitle',
};

function columnsOf(t: T, modules: boolean): TableColumn<ConnectRow>[] {
  const name = (row: ConnectRow): ReactNode => {
    const text = row.name?.trim();
    return text ? caseText(text, row.nameLanguage) : '';
  };
  const statement = (row: ConnectRow): ReactNode => {
    const text = row.statement?.trim();
    return text ? caseText(text, row.statementLanguage) : <span className="af-away-none">{t('awayNoStatement')}</span>;
  };
  return [
    {
      id: 'identifier',
      header: t('awayIdentifier'),
      width: '8.5rem',
      icon: () => <span className="af-away-radio" aria-hidden="true" />,
      cell: (row) => row.identifier,
      className: 'datum-mono',
      truncate: true,
      rowHeader: true,
    },
    ...(modules ? [{ id: 'module', header: t('awayModule'), share: 2, minWidth: '6rem', cell: (row: ConnectRow) => row.module ?? '', truncate: true }] : []),
    { id: 'kind', header: t('connectKind'), share: 2, minWidth: '6rem', cell: (row) => row.kind, truncate: true },
    { id: 'line', header: t('referenceJoin'), share: 2, minWidth: '6rem', cell: (row) => t(lineOf(row.target)) },
    { id: 'name', header: t('awayName'), share: 2, minWidth: '6rem', cell: name, truncate: true },
    { id: 'statement', header: t('awayStatement'), share: 5, minWidth: '12rem', cell: statement },
  ];
}

export function ConnectDialog(props: {
  ask: ConnectAsk | null;
  t: T;
  onCancel: () => void;
  /** Where the focus goes as it closes, else back where it was: the canvas once connected. */
  focusAfter?: () => HTMLElement | null;
  /** Connects it; answers why it was not, in words, or null. */
  onDone: (ask: ConnectAsk, to: string, asContext: boolean | null) => Promise<string | null>;
}) {
  // A fresh body for each ask, so its first row is chosen and no line is.
  const { ask } = props;
  const key = ask ? `${ask.mode}|${ask.source}|${ask.revision}` : 'closed';
  return <ConnectDialogBody key={key} {...props} />;
}

function ConnectDialogBody({
  ask,
  t,
  onCancel,
  focusAfter,
  onDone,
}: {
  ask: ConnectAsk | null;
  t: T;
  onCancel: () => void;
  focusAfter?: () => HTMLElement | null;
  onDone: (ask: ConnectAsk, to: string, asContext: boolean | null) => Promise<string | null>;
}) {
  const all = useMemo(() => ask?.rows ?? [], [ask]);
  const [text, setText] = useState('');
  const rows = useMemo(() => connectFilter(all, text), [all, text]);
  const [rowId, setRowId] = useState<string | null>(() => rows[0]?.id ?? null);
  const chosen = rows.find((row) => row.id === rowId) ?? null;
  // The line, where it is asked: none until the user answers.
  const [join, setJoin] = useState<ReferenceJoin | null>(null);
  const asked = joinAsked(chosen?.target);
  // Kept on screen while any row may ask, so the dialog does not change size as rows are chosen.
  const shownJoin = all.some((row) => joinAsked(row.target));
  const joinGroup = useRef<HTMLFieldSetElement>(null);
  const about = useId();
  const action = useRef<HTMLButtonElement>(null);
  const [refusal, setRefusal] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const modules = new Set(all.map((row) => row.module)).size > 1;
  const columns = useMemo(() => columnsOf(t, modules), [t, modules]);
  const missing = chosen === null || (asked && join === null);
  const why = chosen === null ? (text.trim() ? t('awayNoMatch', { text: text.trim() }) : t('connectNone')) : t('connectJoinNeeded');

  // Another row chosen: its line, where asked, is asked again (#1324).
  const choose = (id: string) => {
    if (id !== rowId) setJoin(null);
    setRowId(id);
  };
  const keepOrFirst = (next: readonly ConnectRow[]) => {
    if (next.length > 0 && !next.some((row) => row.id === rowId)) choose(next[0]!.id);
  };
  const connect = (row: ConnectRow | null) => {
    if (!ask || !row || busy) return;
    if (joinAsked(row.target) && (row.id !== chosen?.id || join === null)) {
      // Enter on a row that asks the line: the line is answered first, where it is asked.
      choose(row.id);
      requestAnimationFrame(() => joinGroup.current?.querySelector<HTMLInputElement>('input')?.focus());
      return;
    }
    setBusy(true);
    void onDone(ask, row.id, joinAsked(row.target) ? join === 'context' : null).then((reason) => {
      setBusy(false);
      setRefusal(reason);
    });
  };
  return (
    <Dialog
      className="af-away-dialog"
      focusAfter={focusAfter}
      title={ask ? t(TITLES[ask.mode], { identifier: ask.sourceIdentifier }) : ''}
      open={ask !== null}
      onOpenChange={(next) => {
        if (!next) onCancel();
      }}
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button ref={action} variant="primary" unavailable={missing} reason={why} loading={busy} onClick={() => connect(chosen)} data-testid="connect-confirm">
            {t('connectAction')}
          </Button>
        </>
      )}
    >
      {/* Enter in the filter connects the element chosen. */}
      <DialogForm action={action} missing={chosen === null} className="af-away-add" onDone={() => connect(chosen)} data-testid="connect-dialog">
        <Field
          label={t('awayFilter')}
          placeholder={t('awayFilterHint')}
          value={text}
          autoFocus
          autoComplete="off"
          spellCheck={false}
          onChange={(event) => {
            setText(event.target.value);
            keepOrFirst(connectFilter(all, event.target.value));
            setRefusal(null);
          }}
          data-testid="connect-filter"
        />
        <div className="af-away-table" data-testid="connect-elements">
          <Table
            label={ask ? t(ask.mode === 'child' ? 'connectTableChild' : 'connectTableParent', { identifier: ask.sourceIdentifier }) : ''}
            columns={columns}
            rows={rows}
            getRowId={(row) => row.id}
            selected={chosen?.id ?? null}
            onSelect={(id) => {
              choose(id);
              setRefusal(null);
            }}
            onAction={(id) => connect(rows.find((row) => row.id === id) ?? null)}
            actionHint={t('connectActionHint')}
            emptyLabel={text.trim() ? t('awayNoMatch', { text: text.trim() }) : t('connectNone')}
          />
        </div>
        <p className="datum-meta af-away-count" role="status" data-testid="connect-count">
          {text.trim() ? t('connectShown', { shown: rows.length, count: all.length }) : t('connectCount', { count: all.length })}
        </p>
        {/* Either line is allowed there: asked each time (#1324), neither chosen first.
            A row that takes one line shows it, the other unavailable. */}
        {shownJoin && (
          <div data-testid="connect-join">
            <span id={about} className="af-visually-hidden">
              {chosen ? t('connectJoinAbout', { identifier: chosen.identifier }) : ''}
            </span>
            <SegmentedControl<ReferenceJoin>
              ref={joinGroup}
              legend={t('referenceJoin')}
              showLegend
              required={asked}
              aria-describedby={about}
              name="connect-join"
              options={[
                { value: 'support', label: t('referenceInSupport'), unavailable: chosen && !chosen.target.support ? t('connectLineOther') : undefined },
                { value: 'context', label: t('referenceAsContext'), unavailable: chosen && !chosen.target.context ? t('connectLineOther') : undefined },
              ]}
              value={asked ? join : chosen ? (chosen.target.context ? 'context' : 'support') : null}
              onChange={(next) => {
                setJoin(next);
                setRefusal(null);
              }}
            />
          </div>
        )}
        {refusal && (
          <p className="af-away-refusal" role="alert" data-testid="connect-refusal">
            {refusal}
          </p>
        )}
      </DialogForm>
    </Dialog>
  );
}
