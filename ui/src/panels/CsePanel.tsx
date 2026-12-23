// The Claims and evidence tab of the bottom dock (CA-2 to CA-6 of
// docs/roadmap/cse-assessment.md, #1330): a register an assessment of claims
// supported by evidence (AVSC-D-04-2025) can work from. A row is a claim:
// its evidence for and against it, each piece on a line of its own with the
// Strategy it comes through, where it is cited from, or what it challenges;
// and the argument the case gives for it, its Justifications and the ACPs on
// its evidence lines. It is optional and off until the user turns it on from
// the View menu (CS11). It is read-only. The core sends the claims in the
// view's order and the table sorts them.
//
// Choosing a row selects its claim in the module that draws it, shown if it
// is not; never the whole case (CA-4). A piece, a Justification or an ACP is
// a button in the row, which selects it without leaving the row: the row
// stays chosen while what is selected is something it names. Selecting the
// claim, or one of its evidence lines, on the diagram chooses its row.
//
// Its bar counts the claims and the pieces, and exports the register as the
// tab shows it as CSV (CA-5, cseExport.ts). Its (?) names AVSC-D-04-2025 and
// quotes none of it (CA-6).
//
// The Evidence and Argument cells list several items, one per line, as DATUM's
// list in a cell (TableList, lasrod/datum-ui#261): a piece's marks are the
// item's, and its reference is described by them and by its text, so moving
// along a row's references reads each item whole (lasrod/datum-ui#322, #1444).
//
// What a node says is in a span of its own with its language (WCAG 3.1.2,
// #1190): the identifiers and the tab's words keep the interface's.

import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { edgeKey } from '../canvas/draw';
import type { CseAcp, CseClaim, CseJustification, CsePiece, CseRegister, CseSide } from '../core/Core';
import { caseText } from '../shared/caseText';
import { saidBeside, saidBesideLanguage } from '../shared/nodeNames';
import { Button, CircleMinus, FieldLabelRow, HelpTip, Table, TableList, TableListItem, X, type TableColumn, type TableHandle, type TableListMark, type TableSort } from '../design';
import { sortedRows } from './EvidencePanel';
import type { Language, MessageKey } from '../i18n/messages';
import type { Freshness } from '../shell/checking';
import { CheckingSlot, checkingClass } from '../shell/CheckingNote';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** A row's id: its claim's SACM id. */
export function claimId(claim: CseClaim): string {
  return claim.node.id;
}

/**
 * A piece that challenges a challenge: it counters that challenge, and so
 * is neither for nor against the claim (GSN v3 §1:6.3.14, #1330).
 */
export function counters(piece: CsePiece): boolean {
  return piece.counter && (piece.against?.challenge ?? false);
}

/**
 * The pieces that support a claim, and those that challenge it or a support
 * of it: lines, as the rows list them. One whose relationship is defeated
 * supports or challenges nothing while the defeat stands (DF4, DF10; GSN v3
 * §1:6.2.4), and one that counters a challenge is for neither: each is
 * listed and marked, and counted in neither. A challenge that defeated the
 * support it is against still counts against.
 */
export function counts(claim: CseClaim): { for: number; against: number } {
  const live = claim.evidence.filter((piece) => !piece.defeated);
  return {
    for: live.filter((piece) => !piece.counter).length,
    against: live.filter((piece) => piece.counter && !counters(piece)).length,
  };
}

/**
 * Where a row's selections are shown in a case with modules (CA-4): its
 * claim's module, or, for a row with none (a row of a relationship, or a
 * claim drawn in no module), the module of its first piece's evidence
 * that is not cited from another; null when there is none, and then
 * something is selected only where it is drawn, never the whole case shown.
 */
export function rowModule(claim: CseClaim): string | null {
  return claim.module ?? claim.evidence.find((piece) => piece.away === null && piece.package !== null)?.package ?? null;
}

/**
 * The module an ACP of a row is opened in, in a case with modules (CA-4):
 * none to show for one whose confidence argument is in a package of its
 * own, which the ACP shows; else the row's (`rowModule`), shown first so
 * that the ACP is opened where its line is drawn. Null: opened where it is.
 */
export function acpModule(claim: CseClaim, acp: CseAcp): string | null {
  return acp.package ? null : rowModule(claim);
}

/**
 * What choosing a row selects: its claim; for a row of a relationship, which
 * no node of the diagram is, its first piece's line.
 */
export function claimTarget(claim: CseClaim): string {
  const first = claim.evidence[0];
  return claim.ofRelationship && first ? edgeKey(first.line) : claim.node.id;
}

/**
 * Whether `selected` (a node's id or a line's key) is something the row
 * names: its claim, a piece, its line, the away solution it is cited
 * through, the Strategy it comes through, a Justification or an ACP.
 */
export function names(claim: CseClaim, selected: string): boolean {
  if (claim.node.id === selected) return true;
  if (claim.justifications.some((each) => each.node.id === selected)) return true;
  if (claim.acps.some((acp) => acp.claim === selected)) return true;
  return claim.evidence.some(
    (piece) =>
      edgeKey(piece.line) === selected ||
      piece.evidence.id === selected ||
      piece.away?.id === selected ||
      piece.via?.id === selected ||
      piece.through.some((strategy) => strategy.id === selected),
  );
}

/**
 * The row a selection chooses (CA-4): the row the user picked here, while
 * the selection is something it names; else the row of the claim selected,
 * or of the claim one of whose evidence lines is selected. A Solution alone
 * chooses none: one can support several claims.
 */
export function chosenClaim(rows: readonly CseClaim[], selected: string | null, picked: string | null = null): string | null {
  if (selected === null) return null;
  const mine = picked === null ? undefined : rows.find((claim) => claimId(claim) === picked);
  if (mine && names(mine, selected)) return picked;
  const own = rows.find((claim) => claim.node.id === selected) ?? rows.find((claim) => claim.evidence.some((piece) => edgeKey(piece.line) === selected));
  return own ? claimId(own) : null;
}

/** What a claim says; for a row of a relationship, that it is one, in the tab's words. */
export function claimSays(claim: CseClaim, t: T): string {
  return claim.ofRelationship ? t('cseRelationshipRow') : saidBeside(claim.node.identifier, claim.node.name, claim.node.statement);
}

/** The claim: its identifier and what it says. */
export function claimText(claim: CseClaim, t: T): string {
  return [claim.node.identifier, claimSays(claim, t)].filter(Boolean).join(' ');
}

/** What a piece is beside its evidence, in the tab's words: its Strategy, where it is cited from, what it challenges. */
export function pieceNote(claim: CseClaim, piece: CsePiece, t: T): string {
  const notes: string[] = [];
  // Its Strategies, the uppermost first (a Strategy under another, which the view does not draw today).
  if (piece.via) notes.push(t('cseThrough', { strategy: [...piece.through, piece.via].map((each) => each.identifier).join(t('listSeparator')) }));
  if (piece.away) notes.push(t('cseAway', { module: piece.away.module }));
  if (piece.counter) {
    const challenge = counters(piece);
    if (!piece.against) notes.push(t('cseAgainstClaim', { claim: claim.node.identifier }));
    else if (piece.against.by.length === 0) {
      notes.push(t(challenge ? 'cseAgainstUndrawnChallenge' : piece.against.context ? 'cseAgainstUndrawnContext' : 'cseAgainstUndrawn'));
    } else {
      const by = piece.against.by.map((node) => node.identifier).join(t('listSeparator'));
      notes.push(t(challenge ? 'cseAgainstChallenge' : piece.against.context ? 'cseAgainstContext' : 'cseAgainstSupport', { by }));
    }
  }
  return notes.join(t('listSeparator'));
}

/** What a Justification is on: the claim or a Strategy. */
export function justificationNote(each: CseJustification, t: T): string {
  return t('cseOn', { target: each.on.identifier });
}

/** What an ACP is on: the pieces of the row its relationship carries. */
export function acpNote(acp: CseAcp, t: T): string {
  return t('cseOn', { target: acp.on.map((node) => node.identifier).join(t('listSeparator')) });
}

/** The argument as words, Justifications then ACPs; empty when the case gives none beyond the link itself. */
export function argumentText(claim: CseClaim, t: T): string {
  return [
    ...claim.justifications.map((each) => `${each.node.identifier} ${justificationNote(each, t)}`),
    ...claim.acps.map((acp) => `${acp.label} ${acpNote(acp, t)}`),
  ].join(t('listSeparator'));
}

/** A piece as one line of the diagram: the same in every row whose claim rests on it. */
function pieceKey(piece: CsePiece): string {
  return `${edgeKey(piece.line)} ${piece.evidence.id} ${piece.away?.id ?? ''}`;
}

/**
 * The count of claims and pieces of evidence the bar says. A piece in
 * several rows, as the challenge of a line that several claims rest on, is
 * one line, counted once.
 */
export function countText(rows: readonly CseClaim[], t: T): string {
  const pieces = new Set(rows.flatMap((claim) => claim.evidence.map(pieceKey))).size;
  return t('cseCount', { claims: t('cseCountClaims', { count: rows.length }), pieces: t('cseCountPieces', { count: pieces }) });
}

/** The text a column sorts a row by: empty when the row has nothing there. */
type SortKey = (row: CseClaim) => string;

export function cseSortKeys(t: T): Record<string, SortKey> {
  return {
    claim: (row) => claimText(row, t),
    module: (row) => row.moduleName ?? '',
    argument: (row) => argumentText(row, t),
    for: (row) => String(counts(row).for),
    against: (row) => String(counts(row).against),
  };
}

/** The rows as the table shows them: in the view's order, or sorted by a column, as the Evidence tab sorts. */
export function sortedClaims(rows: readonly CseClaim[], sort: TableSort | null, language: Language, t: T): readonly CseClaim[] {
  return sortedRows(rows, sort, cseSortKeys(t), language);
}

/** What a node says beside its identifier, in its language (#1190); null when it says nothing more. */
function said(side: CseSide): ReactNode {
  const text = saidBeside(side.identifier, side.name, side.statement);
  return text ? caseText(text, saidBesideLanguage(side.identifier, side)) : null;
}

/** The claim as its cell shows it: its identifier, then what it says in its language (#1190). */
export function claimShown(claim: CseClaim, t: T): ReactNode {
  if (claim.ofRelationship) {
    return (
      <>
        <span className="datum-mono">{claim.node.identifier}</span> <span className="datum-meta">{t('cseRelationshipRow')}</span>
      </>
    );
  }
  const text = said(claim.node);
  return (
    <>
      <span className="datum-mono">{claim.node.identifier}</span>
      {text && <> {text}</>}
    </>
  );
}

/**
 * An ACP's label with a place to break before its confidence argument's
 * name, as in "ACP2[FmeaConfidence]", so a narrow cell wraps it there and
 * not mid-word (#1447).
 */
export function breakable(label: string): ReactNode {
  const at = label.indexOf('[');
  return at > 0 ? (
    <>
      {label.slice(0, at)}
      <wbr />
      {label.slice(at)}
    </>
  ) : (
    label
  );
}

/** GSN's cross (DF10), named by `words`. */
function defeatedMark(words: string, testId: string) {
  return (
    <span className="af-cse-defeated" role="img" aria-label={words} title={words} data-testid={testId}>
      <X aria-hidden size="1em" />
    </span>
  );
}

/**
 * A piece's marks, in its list item's slot, each with what it means: its
 * counter evidence (or that it counters a challenge), and GSN's cross for a
 * defeated line or a defeated support it challenges (DF10).
 */
function pieceMarks(piece: CsePiece, t: T): TableListMark[] {
  // DATUM's slot colours them, and greys them in an unavailable row: no class of the app's. Each says what it means
  // on hover too, as the Evidence tab's mark does; a screen reader is told by DATUM, with the reference.
  const marks: TableListMark[] = [];
  if (piece.counter) {
    const words = t(counters(piece) ? 'cseCountersMark' : 'evidenceCounter');
    marks.push({
      mark: (
        <span data-testid="cse-counter-mark" title={words}>
          <CircleMinus aria-hidden />
        </span>
      ),
      label: words,
    });
  }
  const cross = (words: string, testId: string) => ({
    mark: (
      <span data-testid={testId} title={words}>
        <X aria-hidden />
      </span>
    ),
    label: words,
  });
  if (piece.defeated) marks.push(cross(t('cseRelationshipDefeated'), 'cse-relationship-defeated'));
  if (piece.against?.defeated) marks.push(cross(t('cseSupportDefeated'), 'cse-support-defeated'));
  return marks;
}

/**
 * What a new selection does to what the tab last asked to select: one it
 * asked for is in view already, so it is kept and not scrolled to; any
 * other is brought into view, and the tab's own ask is forgotten, so that
 * selecting the same again from elsewhere later scrolls to it too.
 */
export function afterSelection(asked: string | null, selected: string | null): { scroll: boolean; kept: string | null } {
  if (selected !== null && selected === asked) return { scroll: false, kept: asked };
  return { scroll: selected !== null, kept: null };
}

/** What the rows' buttons do: each selects what it names, in the claim's module. */
export interface CseActions {
  /** A row chosen: its claim, in its module (CA-4). */
  claim: (claim: CseClaim) => void;
  /** A piece: its line, in the claim's module. */
  piece: (claim: CseClaim, piece: CsePiece) => void;
  /** A Justification, in the claim's module. */
  justification: (claim: CseClaim, each: CseJustification) => void;
  /** An ACP, as a click on it on the diagram opens it. */
  acp: (claim: CseClaim, acp: CseAcp) => void;
}

export function CsePanel({
  register,
  language,
  t,
  selected,
  actions,
  onExport,
  sort,
  onSort,
  freshness = 'current',
}: {
  register: CseRegister | null;
  language: Language;
  t: T;
  /** What is selected on the canvas: a claim or one of its lines chooses its row. */
  selected: string | null;
  actions: CseActions;
  /** Export as CSV…: the rows as the table shows them. */
  onExport: (rows: readonly CseClaim[]) => void;
  sort: TableSort | null;
  onSort: (sort: TableSort) => void;
  /** Whether the register is of the revision on screen: marked while it is made again (RS10). */
  freshness?: Freshness;
}) {
  // The latest actions, for columns made once.
  const act = useRef(actions);
  act.current = actions;
  // What this tab last asked to select, which needs no scrolling to.
  const asked = useRef<string | null>(null);
  // A button in a row was used: the row its click also chooses keeps what the button selected.
  const byButton = useRef(false);
  const pressed = (target: string, run: () => void) => () => {
    asked.current = target;
    byButton.current = true;
    queueMicrotask(() => {
      byButton.current = false;
    });
    run();
  };
  const modular = register?.modular ?? false;
  const all = useMemo(() => register?.rows ?? [], [register]);
  const rows = useMemo(() => sortedClaims(all, sort, language, t), [all, sort, language, t]);
  // The row last picked here, which stays chosen while what is selected is something it names.
  const [picked, setPicked] = useState<string | null>(null);
  const chosen = chosenClaim(rows, selected, picked);
  // An item is the current one of its row, what is selected, while the row stays chosen (CA-4). A piece is its
  // line, which its button selects: a Solution selected itself is no one item, as it can be cited twice in a row.
  const current = useCallback(
    (row: CseClaim, ...targets: string[]) => selected !== null && claimId(row) === chosen && targets.includes(selected),
    [selected, chosen],
  );
  const columns = useMemo<TableColumn<CseClaim>[]>(
    () => [
      {
        id: 'claim',
        header: t('cseClaim'),
        cell: (row) => claimShown(row, t),
        share: 2.5,
        minWidth: '9rem',
        icon: (row) => (row.defeated ? defeatedMark(t('cseClaimDefeated'), 'cse-claim-defeated') : null),
        sortable: true,
        rowHeader: true,
      },
      ...(modular
        ? [
            {
              id: 'module',
              header: t('cseModule'),
              cell: (row: CseClaim) => row.moduleName ?? '',
              share: 1,
              minWidth: '6rem',
              sortable: true,
            },
          ]
        : []),
      {
        id: 'evidence',
        header: t('cseEvidence'),
        // The mark's slot is kept in every row, so the references of the column line up.
        cell: (row) => (
          <TableList marks>
            {row.evidence.map((piece, index) => (
              <TableListItem
                key={index}
                data-testid="cse-piece"
                data-counter={(piece.counter && !counters(piece)) || undefined}
                data-counters={counters(piece) || undefined}
                reference={piece.evidence.identifier}
                mono
                onOpen={pressed(edgeKey(piece.line), () => act.current.piece(row, piece))}
                marks={pieceMarks(piece, t)}
                selected={current(row, edgeKey(piece.line))}
                meta={pieceNote(row, piece, t) || undefined}
              >
                {said(piece.evidence) ?? undefined}
              </TableListItem>
            ))}
          </TableList>
        ),
        share: 3.5,
        minWidth: '12rem',
        links: true,
      },
      {
        id: 'argument',
        header: t('cseArgument'),
        cell: (row) =>
          row.justifications.length + row.acps.length === 0 ? (
            <span className="datum-meta">{t('cseNothing')}</span>
          ) : (
            <TableList>
              {row.justifications.map((each, index) => (
                <TableListItem
                  key={`j${index}`}
                  data-testid="cse-justification"
                  reference={each.node.identifier}
                  mono
                  onOpen={pressed(each.node.id, () => act.current.justification(row, each))}
                  selected={current(row, each.node.id)}
                  meta={justificationNote(each, t)}
                />
              ))}
              {row.acps.map((acp, index) => (
                <TableListItem
                  key={`a${index}`}
                  data-testid="cse-acp"
                  reference={breakable(acp.label)}
                  mono
                  onOpen={pressed(acp.claim, () => act.current.acp(row, acp))}
                  selected={current(row, acp.claim)}
                  meta={acpNote(acp, t)}
                />
              ))}
            </TableList>
          ),
        share: 1.5,
        minWidth: '8rem',
        sortable: true,
        links: true,
      },
      { id: 'for', header: t('cseFor'), cell: (row) => counts(row).for, width: '3.5rem', align: 'end', sortable: true },
      { id: 'against', header: t('cseAgainst'), cell: (row) => counts(row).against, width: '4.5rem', align: 'end', sortable: true },
    ],
    [t, modular, current],
  );
  const table = useRef<TableHandle<string>>(null);
  // A row chosen by a selection made elsewhere, as on the diagram, is
  // brought into view (D3 of the proposal). One this tab asked for is in
  // view already, where the table's keys or the pointer left it.
  useEffect(() => {
    const { scroll, kept } = afterSelection(asked.current, selected);
    asked.current = kept;
    if (!scroll || selected === null) return;
    const row = chosenClaim(rows, selected, picked);
    if (row !== null) table.current?.scrollToRow(row);
    // Only when the selection changes.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [selected]);
  const choose = (id: string) => {
    const row = rows.find((claim) => claimId(claim) === id);
    if (!row) return;
    setPicked(id);
    // A button of the row selected what it names: the row is chosen with it.
    if (byButton.current) return;
    asked.current = claimTarget(row);
    act.current.claim(row);
  };
  // Not read yet: nothing is said, rather than that the case has no claim.
  if (!register) return <div className="af-evidence" data-testid="cse-panel" />;
  return (
    <div className="af-evidence af-cse" data-testid="cse-panel">
      <div className="af-glossary-bar">
        <FieldLabelRow>
          <span className="datum-meta" data-testid="cse-count">
            {countText(all, t)}
          </span>
          <HelpTip label={t('cseAbout')} text={t('cseAboutText')} data-testid="cse-about" />
        </FieldLabelRow>
        <Button
          variant="ghost"
          unavailable={rows.length === 0}
          reason={rows.length === 0 ? t('cseNone') : undefined}
          onClick={() => rows.length > 0 && onExport(rows)}
          data-testid="cse-export"
        >
          {t('cseExport')}
        </Button>
      </div>
      <Table
        ref={table}
        className={checkingClass(freshness)}
        label={t('cse')}
        columns={columns}
        rows={rows}
        getRowId={claimId}
        selected={chosen}
        onSelect={choose}
        sort={sort}
        onSortChange={onSort}
        linksHint={t('cseLinksHint')}
        emptyLabel={t('cseNone')}
        sortedLabel={(column, direction) => t('evidenceSorted', { column, direction: t(direction === 'ascending' ? 'sortAscending' : 'sortDescending') })}
      />
      <CheckingSlot freshness={freshness} t={t} under />
    </div>
  );
}
