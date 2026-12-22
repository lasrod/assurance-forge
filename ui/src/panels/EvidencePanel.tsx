// The Evidence tab of the bottom dock (milestone 3, step 2, G2): each node the
// view draws as a Solution, counter evidence included (EV1, EV2), with what it
// says, what it cites, where it is and what it supports or challenges (EV4).
// It is read-only. The core sends the rows in document order and the table
// sorts them (EV11). The selection is the canvas's: choosing a row shows its
// node as choosing a problem does (M4), and a Solution selected on the
// diagram is the row chosen here. Enter on a row puts the focus in its
// location in Element Properties (EV10). A web address in a location is a
// link out (#1038, CS8): a click opens it and chooses its row, and F2 on a
// row reaches its links.

import { Fragment, useMemo, useState, type ReactNode } from 'react';
import { AddressText } from '../shared/AddressText';
import { caseText, langOf, quoting, shownLanguage, slot } from '../shared/caseText';
import type { AddressOpener } from '../shared/openAddress';
import type { EvidenceAway, EvidenceCited, EvidenceRegister, EvidenceRow, EvidenceTarget } from '../core/Core';
import { CircleMinus, ContextMenu, MenuItem, Table, useContextMenu, type TableColumn, type TableSort } from '../design';
import type { Language, MessageKey } from '../i18n/messages';
import { actionable, type Freshness } from '../shell/checking';
import { CheckingSlot, checkingClass } from '../shell/CheckingNote';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** The SACM classes a reference cites that have words of their own; another is shown by its class. */
const CLASSES: Record<string, MessageKey> = {
  Artifact: 'classArtifact',
  Resource: 'classResource',
  Activity: 'classActivity',
  Event: 'classEvent',
  Technique: 'classTechnique',
  Participant: 'classParticipant',
  Term: 'classTerm',
  Expression: 'classExpression',
};

/** What a row says: its name, else its statement (EV4). */
export function evidenceText(row: EvidenceRow): string {
  return row.name ?? row.statement ?? '';
}

/** The cell: what the row says, in its own language (#1171). */
export function evidenceCell(row: EvidenceRow): ReactNode {
  if (row.name !== null) return caseText(row.name, row.nameLanguage);
  return row.statement === null ? '' : caseText(row.statement, row.statementLanguage);
}

/** What a piece of evidence supports or challenges: a node by its identifier, a line by its ends. */
export function targetText(target: EvidenceTarget, t: T): string {
  switch (target.type) {
    case 'node':
      return target.identifier;
    case 'line':
      return t('lineBetween', { from: target.from.identifier, to: targetText(target.to, t) });
    // Not drawn, so it has no ends to name; its SACM id is often generated.
    case 'relationship':
      return t('evidenceRelationship');
  }
}

/** Its own targets, then those through away solutions, marked with the module each is in (V32); one that reads the same as another once. */
function targetsText(own: readonly EvidenceTarget[], away: readonly EvidenceAway[], t: T): string {
  const texts = [
    ...own.map((target) => targetText(target, t)),
    ...new Set(away.map((through) => t('evidenceAway', { target: targetText(through.target, t), module: through.module }))),
  ];
  return texts.join(t('listSeparator'));
}

/** What a row supports, then what it challenges (V2), each also through away solutions (V32); empty when it is linked to nothing. */
export function argues(row: EvidenceRow, t: T): string {
  const parts: string[] = [];
  if (row.supports.length + row.awaySupports.length > 0) parts.push(targetsText(row.supports, row.awaySupports, t));
  if (row.challenges.length + row.awayChallenges.length > 0) {
    parts.push(t('evidenceChallenges', { targets: targetsText(row.challenges, row.awayChallenges, t) }));
  }
  return parts.join(t('partSeparator'));
}

/** The cell: what it argues, or that it is linked to nothing. */
export function arguesText(row: EvidenceRow, t: T): string {
  return argues(row, t) || t('evidenceUnlinked');
}

/** One element a reference cites: its class and name, or its id when the file has no such element (V3). */
export function citedText(cited: EvidenceCited, t: T): string {
  if (cited.class === null) return t('evidenceCitedMissing', { id: cited.id });
  const name = classWords(cited.class, t);
  return cited.name ? t('evidenceCitedNamed', { class: name, name: cited.name }) : name;
}

/** What a row's reference cites, in order, then what it cites in other documents, as written (EV5); empty when it cites nothing. */
export function cites(row: EvidenceRow, t: T): string {
  return [...row.cites.map((cited) => citedText(cited, t)), ...row.hrefs].join(t('partSeparator'));
}

/** The cell: what it cites, or that it cites nothing. */
export function citesText(row: EvidenceRow, t: T): string {
  return cites(row, t) || t('evidenceCitesNothing');
}

/** The cell as shown: as `citesText` says it, each name in its own language (#1171). */
export function citesCell(row: EvidenceRow, t: T): ReactNode {
  if (row.cites.length + row.hrefs.length === 0) return t('evidenceCitesNothing');
  const parts: ReactNode[] = [
    ...row.cites.map((cited) =>
      cited.class !== null && cited.name
        ? quoting(t('evidenceCitedNamed', { class: classWords(cited.class, t), name: slot(0) }), [{ text: cited.name, language: cited.nameLanguage }])
        : citedText(cited, t),
    ),
    ...row.hrefs,
  ];
  return parts.map((part, index) => (
    <Fragment key={index}>
      {index > 0 && t('partSeparator')}
      {part}
    </Fragment>
  ));
}

/** A cited element's class in words: its own, or its class as SACM spells it. */
function classWords(sacmClass: string, t: T): string {
  const key = CLASSES[sacmClass];
  return key ? t(key) : sacmClass;
}

/** Each location the row has, in full (EV6, EV12); empty when it has none. Addresses, set apart the same in every language. */
export function locationText(row: EvidenceRow): string {
  return row.locations.map((location) => location.text).join('; ');
}

/** The text a column sorts a row by: empty when the row has nothing there, not the words that say so. */
type SortKey = (row: EvidenceRow) => string;

/** Each sortable column's key. */
export function sortKeys(t: T): Record<string, SortKey> {
  return {
    identifier: (row) => row.identifier,
    evidence: evidenceText,
    cites: (row) => cites(row, t),
    location: locationText,
    argues: (row) => argues(row, t),
  };
}

/**
 * The rows as the table shows them: in document order, or sorted by a
 * column's text in the interface language, numbers in identifiers by their
 * value (Sn2 before Sn10). Rows that sort alike keep their document order;
 * a row with no location goes last in either direction.
 */
export function sortedRows<R>(
  rows: readonly R[],
  sort: TableSort | null,
  keys: Record<string, (row: R) => string>,
  language: Language,
): readonly R[] {
  const key = sort ? keys[sort.column] : undefined;
  if (!sort || !key) return rows;
  const collator = new Intl.Collator(language, { numeric: true, sensitivity: 'base' });
  const sign = sort.direction === 'ascending' ? 1 : -1;
  return rows
    .map((row, index) => ({ row, index, text: key(row) }))
    .sort((a, b) => {
      // Nothing to sort by: after the rest, whichever the direction.
      if ((a.text === '') !== (b.text === '')) return a.text === '' ? 1 : -1;
      return sign * collator.compare(a.text, b.text) || a.index - b.index;
    })
    .map((entry) => entry.row);
}

export function EvidencePanel({
  register,
  language,
  t,
  selected,
  onShow,
  sort,
  onSort,
  onEdit,
  opener,
  freshness = 'current',
  onCite,
}: {
  register: EvidenceRegister | null;
  language: Language;
  t: T;
  /** The element selected on the canvas: its row is the one chosen. */
  selected: string | null;
  /** Select the element with this SACM id and bring it into view. */
  onShow: (id: string) => void;
  sort: TableSort | null;
  onSort: (sort: TableSort) => void;
  /**
   * Enter on a row, or a double click: its location, ready to type. None in
   * a file never edited (a GSN Metamodel file, #972): Enter then reaches the
   * row's links, and nothing says it edits.
   */
  onEdit?: (id: string) => void;
  /** Opens a web address in a location (#1038). */
  opener: AddressOpener;
  /** Whether the register is of the revision on screen: while it is made again, a row is not edited from it (RS10). */
  freshness?: Freshness;
  /**
   * A row's menu (a right-click, Shift+F10 or the Menu key): Cite existing
   * evidence… for its Solution (W101, #1380). None in a file never edited.
   */
  onCite?: (id: string) => void;
}) {
  const columns = useMemo<TableColumn<EvidenceRow>[]>(
    () => [
      {
        id: 'identifier',
        header: t('evidenceIdentifier'),
        cell: (row) => row.identifier,
        icon: (row) =>
          row.counter ? (
            <span className="af-evidence-counter" role="img" aria-label={t('evidenceCounter')} title={t('evidenceCounter')}>
              <CircleMinus aria-hidden size="1em" />
            </span>
          ) : null,
        width: '7rem',
        sortable: true,
        rowHeader: true,
        className: 'datum-mono',
      },
      { id: 'evidence', header: t('evidenceWhat'), cell: evidenceCell, share: 2, minWidth: '10rem', sortable: true },
      { id: 'cites', header: t('evidenceCites'), cell: (row) => citesCell(row, t), share: 2, minWidth: '9rem', sortable: true },
      {
        id: 'location',
        header: t('evidenceLocation'),
        // Each location on its own, its addresses links; one line, the whole on hover (CS8).
        cell: (row) =>
          row.locations.length === 0 ? (
            <span className="datum-meta">{t('evidenceNoLocation')}</span>
          ) : (
            row.locations.map((location, index) => (
              <Fragment key={location.resource}>
                {index > 0 && '; '}
                <AddressText text={location.text} opener={opener} lang={langOf(shownLanguage(location.texts))} />
              </Fragment>
            ))
          ),
        share: 2,
        minWidth: '9rem',
        truncate: true,
        sortable: true,
        links: true,
      },
      { id: 'argues', header: t('evidenceArgues'), cell: (row) => arguesText(row, t), share: 1.5, minWidth: '8rem', sortable: true },
    ],
    [t, opener],
  );
  const keys = useMemo(() => sortKeys(t), [t]);
  const rows = useMemo(() => sortedRows(register?.rows ?? [], sort, keys, language), [register, sort, keys, language]);
  const chosen = selected !== null && rows.some((row) => row.id === selected) ? selected : null;
  // The row the menu is of: the one under the pointer, or with the focus.
  const [menuRow, setMenuRow] = useState<EvidenceRow | null>(null);
  const rowMenu = useContextMenu({
    onOpen: (request) => {
      // Not while the register is being read again: the choice would be ignored.
      if (!onCite || !actionable(freshness)) return false;
      const id = request.target.closest<HTMLElement>('[data-id]')?.dataset.id;
      const row = rows.find((each) => each.id === id);
      if (!row) return false;
      setMenuRow(row);
      return true;
    },
  });
  // Not read yet, or not read at all: nothing is said, rather than that the
  // case has no evidence.
  if (!register) return <div className="af-evidence" data-testid="evidence-panel" />;
  return (
    <div className="af-evidence" data-testid="evidence-panel" {...rowMenu.triggerProps}>
      <Table
        className={checkingClass(freshness)}
        label={t('evidence')}
        columns={columns}
        rows={rows}
        getRowId={rowId}
        selected={chosen}
        onSelect={onShow}
        sort={sort}
        onSortChange={onSort}
        onAction={
          onEdit
            ? (id) => {
                if (actionable(freshness)) onEdit(id);
              }
            : undefined
        }
        actionHint={onEdit ? t('evidenceActionHint') : undefined}
        linksHint={t('evidenceLinksHint')}
        emptyLabel={t('evidenceNone')}
        sortedLabel={(column, direction) => t('evidenceSorted', { column, direction: t(direction === 'ascending' ? 'sortAscending' : 'sortDescending') })}
      />
      <CheckingSlot freshness={freshness} t={t} under />
      {/* Beside the table, not in it: the menu's keys must not reach the table. */}
      <ContextMenu
        label={menuRow ? t('evidenceRowMenu', { identifier: menuRow.identifier }) : t('evidence')}
        {...rowMenu.menuProps}
        onAction={(id) => {
          if (String(id) === CITE && menuRow && onCite && actionable(freshness)) onCite(menuRow.id);
        }}
      >
        {menuRow && <MenuItem id={CITE}>{t('citeEvidence')}</MenuItem>}
      </ContextMenu>
    </div>
  );
}

const rowId = (row: EvidenceRow) => row.id;

/** The one item of a row's menu: Cite existing evidence… (#1380). */
const CITE = 'cite';
