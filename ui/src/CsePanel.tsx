// The Claims and evidence tab of the bottom dock (milestone 3, step 3, G2):
// the CSE register, each pairing of a piece of evidence with a claim it
// supports or challenges (CS1 to CS5). It is optional and off until the user
// turns it on from the View menu (CS11). It is read-only. The core sends the
// pairings in document order and the table sorts them (CS6). A pairing is
// drawn as a line: choosing a row selects that line, and a line selected on
// the diagram is the row chosen here (CS7). A pairing through an away
// solution pairs the evidence it cites with the claim of the away solution's
// module, on the away solution's line, and says where the evidence is from
// (modular plan MX20). A defeated claim, and a defeated relationship, are
// marked with GSN's cross, each with its words as its name (challenges plan
// DF10). What a node says is in a span of its own with its language (WCAG
// 3.1.2, #1190): the identifier and the tab's words keep the interface's.

import { useMemo, useState, type ReactNode } from 'react';
import { edgeKey } from './canvas/draw';
import type { CsePairing, CseRegister, CseSide, EvidenceTarget } from './core/Core';
import { caseText, quoting, slot, type Quoted } from './caseText';
import { CircleMinus, Table, X, type TableColumn, type TableSort } from './design';
import { sortedRows, targetText } from './EvidencePanel';
import type { Language, MessageKey } from './i18n/messages';
import { saidBeside, saidBesideLanguage } from './outline';
import type { Freshness } from './checking';
import { CheckingSlot, checkingClass } from './CheckingNote';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** What a claim is, for a row's id: a node by its id, a line or a relationship by its relationship. */
function targetId(target: EvidenceTarget): string {
  return target.type === 'node' ? target.id : target.relationship;
}

/**
 * A row's id: its line, then its claim. A Solution under a Strategy whose
 * inference has several targets is one line and several pairings (CS3).
 */
export function pairingId(pairing: CsePairing): string {
  return `${edgeKey(pairing.line)} ${targetId(pairing.claim)}`;
}

/**
 * The row a selection chooses (CS7): the row the user picked here, while its
 * line is the one selected; else the first row drawn as the line selected,
 * if any. A line can be several pairings (CS3), and the one picked stays
 * chosen whichever way the rows are sorted.
 */
export function chosenPairing(rows: readonly CsePairing[], selected: string | null, picked: string | null = null): string | null {
  if (selected === null) return null;
  const mine = picked === null ? undefined : rows.find((pairing) => pairingId(pairing) === picked);
  if (mine && edgeKey(mine.line) === selected) return picked;
  const row = rows.find((pairing) => edgeKey(pairing.line) === selected);
  return row ? pairingId(row) : null;
}


/** The claim: its identifier and what it says, or the line it is (CS5). */
export function claimText(pairing: CsePairing, t: T): string {
  if (pairing.claim.type !== 'node') return targetText(pairing.claim, t);
  return [pairing.claim.identifier, saidBeside(pairing.claim.identifier, pairing.claimName, pairing.claimStatement)].filter(Boolean).join(' ');
}

/** The language of what a claim that is a node says beside its identifier (#1190). */
function claimLanguage(pairing: CsePairing): string | null | undefined {
  return saidBesideLanguage(pairing.claim.type === 'node' ? pairing.claim.identifier : '', {
    name: pairing.claimName,
    nameLanguage: pairing.claimNameLanguage,
    statementLanguage: pairing.claimStatementLanguage,
  });
}

/**
 * The claim as `claimText` says it, what its node says held by the slot
 * `at`, for `quoting` (#1190); `quoted` empty when it says nothing of its
 * own.
 */
function claimSlotted(pairing: CsePairing, t: T, at: number): { text: string; quoted: Quoted[] } {
  if (pairing.claim.type !== 'node') return { text: targetText(pairing.claim, t), quoted: [] };
  const said = saidBeside(pairing.claim.identifier, pairing.claimName, pairing.claimStatement);
  if (!said) return { text: pairing.claim.identifier, quoted: [] };
  return { text: `${pairing.claim.identifier} ${slot(at)}`, quoted: [{ text: said, language: claimLanguage(pairing) }] };
}

/** The evidence: its identifier and what it says. */
export function evidenceSideText(side: CseSide): string {
  return [side.identifier, saidBeside(side.identifier, side.name, side.statement)].filter(Boolean).join(' ');
}

/**
 * A pairing made through an away solution (MX20): the evidence is of the
 * module its compartment names, the line of the module that cites it. Empty
 * for the evidence's own lines.
 */
export function awayText(pairing: CsePairing, t: T): string {
  return pairing.away ? t('cseAway', { module: pairing.away.module }) : '';
}

/** The evidence as another row names it: its identifier, and where it is from when the row is away. */
function evidenceLabel(pairing: CsePairing, t: T): string {
  return pairing.away ? t('cseAwayEvidence', { evidence: pairing.evidence.identifier, module: pairing.away.module }) : pairing.evidence.identifier;
}

/** For or against, and the Strategy it supports through (CS2, CS3). */
export function stanceText(pairing: CsePairing, t: T): string {
  if (pairing.counter) return t('cseChallenges');
  return pairing.via ? t('cseSupportsVia', { strategy: pairing.via.identifier }) : t('cseSupports');
}

/** GSN's cross on a cell (DF10), named by `words`: the cell's own words are left as they are. */
function defeatedMark(words: string, testId: string) {
  return (
    <span className="af-cse-defeated" role="img" aria-label={words} title={words} data-testid={testId}>
      <X aria-hidden size="1em" />
    </span>
  );
}

/** The labels of its relationship's ACPs; empty when it has none. */
export function acps(pairing: CsePairing, t: T): string {
  return pairing.acps.map((acp) => acp.label).join(t('listSeparator'));
}

/**
 * The other pairings its relationship carries (CS4), each by its evidence,
 * marked when it is through an away solution (MX20), or, when that is this
 * row's evidence too for another claim (a Strategy's inference with several
 * targets), by its evidence and its claim. Empty when there are none.
 */
export function shares(pairing: CsePairing, all: readonly CsePairing[], t: T): string {
  return sharing(pairing, all, t)
    .map((other) => other.text)
    .join(t('listSeparator'));
}

/** The others `shares` names, each once: its words, and the pairing it names. */
function sharing(pairing: CsePairing, all: readonly CsePairing[], t: T): Array<{ text: string; other: CsePairing; claimed: boolean }> {
  const own = pairingId(pairing);
  const seen = new Set<string>();
  return all
    .filter((other) => other.line.relationship === pairing.line.relationship && pairingId(other) !== own)
    .map((other) => {
      const claimed = other.evidence.id === pairing.evidence.id && targetId(other.claim) !== targetId(pairing.claim);
      const text = claimed ? t('cseSharedFor', { evidence: evidenceLabel(other, t), claim: claimText(other, t) }) : evidenceLabel(other, t);
      return { text, other, claimed };
    })
    .filter(({ text }) => !seen.has(text) && Boolean(seen.add(text)));
}

/** `shares` as the cell shows it: a claim's text in its own language (#1190). */
export function sharesShown(pairing: CsePairing, all: readonly CsePairing[], t: T): ReactNode {
  const quoted: Quoted[] = [];
  const sentence = sharing(pairing, all, t)
    .map(({ text, other, claimed }) => {
      if (!claimed) return text;
      const claim = claimSlotted(other, t, quoted.length);
      quoted.push(...claim.quoted);
      return t('cseSharedFor', { evidence: evidenceLabel(other, t), claim: claim.text });
    })
    .join(t('listSeparator'));
  return quoting(sentence, quoted);
}

/** The text a column sorts a row by: empty when the row has nothing there. */
type SortKey = (row: CsePairing) => string;

export function cseSortKeys(all: readonly CsePairing[], t: T): Record<string, SortKey> {
  return {
    claim: (row) => claimText(row, t),
    evidence: (row) => [evidenceSideText(row.evidence), awayText(row, t)].filter(Boolean).join(' '),
    // A defeated relationship sorts after the live ones of its stance.
    stance: (row) => [stanceText(row, t), row.defeated ? t('cseRelationshipDefeated') : ''].filter(Boolean).join(' '),
    acps: (row) => acps(row, t),
    shares: (row) => shares(row, all, t),
  };
}

/** The rows as the table shows them: in document order, or sorted by a column, as the Evidence tab sorts. */
export function sortedPairings(rows: readonly CsePairing[], sort: TableSort | null, language: Language, t: T): readonly CsePairing[] {
  return sortedRows(rows, sort, cseSortKeys(rows, t), language);
}

/** An identifier, then what its node says in its language (#1190), as a cell shows it. */
function named(identifier: string, text: string, language: string | null | undefined) {
  return (
    <>
      <span className="datum-mono">{identifier}</span>
      {text && <> {caseText(text, language)}</>}
    </>
  );
}

/** The claim as its cell shows it: what a node says in its language (#1190), or the line it is. */
export function claimShown(row: CsePairing, t: T): ReactNode {
  return row.claim.type === 'node'
    ? named(row.claim.identifier, saidBeside(row.claim.identifier, row.claimName, row.claimStatement), claimLanguage(row))
    : claimText(row, t);
}

/** The evidence as its cell shows it, what it says in its language (#1190). */
export function evidenceShown(side: CseSide): ReactNode {
  return named(side.identifier, saidBeside(side.identifier, side.name, side.statement), saidBesideLanguage(side.identifier, side));
}

export function CsePanel({
  register,
  language,
  t,
  selected,
  onShow,
  sort,
  onSort,
  freshness = 'current',
}: {
  register: CseRegister | null;
  language: Language;
  t: T;
  /** What is selected on the canvas: a line chooses its row. */
  selected: string | null;
  /** Select the line with this key and bring it into view. */
  onShow: (key: string) => void;
  sort: TableSort | null;
  onSort: (sort: TableSort) => void;
  /** Whether the register is of the revision on screen: marked while it is made again (RS10). */
  freshness?: Freshness;
}) {
  const all = useMemo(() => register?.rows ?? [], [register]);
  const columns = useMemo<TableColumn<CsePairing>[]>(
    () => [
      {
        id: 'claim',
        header: t('cseClaim'),
        cell: (row) => claimShown(row, t),
        share: 2.5,
        minWidth: '11rem',
        icon: (row) => (row.claimDefeated ? defeatedMark(t('cseClaimDefeated'), 'cse-claim-defeated') : null),
        sortable: true,
        rowHeader: true,
      },
      {
        id: 'evidence',
        header: t('cseEvidence'),
        cell: (row) => (
          <>
            {evidenceShown(row.evidence)}
            {row.away && (
              <>
                {' '}
                <span className="datum-meta" data-testid="cse-away">
                  {awayText(row, t)}
                </span>
              </>
            )}
          </>
        ),
        icon: (row) =>
          row.counter ? (
            <span className="af-evidence-counter" role="img" aria-label={t('evidenceCounter')} title={t('evidenceCounter')}>
              <CircleMinus aria-hidden size="1em" />
            </span>
          ) : null,
        share: 2.5,
        minWidth: '11rem',
        sortable: true,
      },
      {
        id: 'stance',
        header: t('cseStance'),
        cell: (row) => stanceText(row, t),
        icon: (row) => (row.defeated ? defeatedMark(t('cseRelationshipDefeated'), 'cse-relationship-defeated') : null),
        share: 1.25,
        minWidth: '8rem',
        sortable: true,
      },
      {
        id: 'acps',
        header: t('cseAcps'),
        cell: (row) => (row.acps.length > 0 ? <span className="datum-mono">{acps(row, t)}</span> : <span className="datum-meta">{t('cseNothing')}</span>),
        width: '5rem',
        sortable: true,
      },
      {
        id: 'shares',
        header: t('cseShares'),
        cell: (row) => sharesShown(row, all, t) || <span className="datum-meta">{t('cseNothing')}</span>,
        share: 1.25,
        minWidth: '10rem',
        sortable: true,
      },
    ],
    [t, all],
  );
  const rows = useMemo(() => sortedPairings(all, sort, language, t), [all, sort, language, t]);
  // The row last picked here, which a line of several pairings keeps chosen.
  const [picked, setPicked] = useState<string | null>(null);
  const chosen = chosenPairing(rows, selected, picked);
  const choose = (id: string) => {
    const row = rows.find((pairing) => pairingId(pairing) === id);
    if (!row) return;
    setPicked(id);
    onShow(edgeKey(row.line));
  };
  // Not read yet: nothing is said, rather than that the case has no pairing.
  if (!register) return <div className="af-evidence" data-testid="cse-panel" />;
  return (
    <div className="af-evidence" data-testid="cse-panel">
      <Table
        className={checkingClass(freshness)}
        label={t('cse')}
        columns={columns}
        rows={rows}
        getRowId={pairingId}
        selected={chosen}
        onSelect={choose}
        sort={sort}
        onSortChange={onSort}
        emptyLabel={t('cseNone')}
        sortedLabel={(column, direction) => t('evidenceSorted', { column, direction: t(direction === 'ascending' ? 'sortAscending' : 'sortDescending') })}
      />
      <CheckingSlot freshness={freshness} t={t} under />
    </div>
  );
}
