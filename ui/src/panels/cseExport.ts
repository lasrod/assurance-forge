// Export as CSV… of the Claims and evidence tab (CA-5 of
// docs/roadmap/cse-assessment.md, #1330): the register as the tab shows it,
// sorted as it is, for an assessor's spreadsheet. One line per claim and
// piece of evidence, the claim's columns repeated on each, so a spreadsheet
// can filter and sort, and so stage 2 can rate each piece; each element's
// SACM id, so a line can be found again. Headers in the interface language,
// as the findings CSV's are (decided on 17 December 2026). Made here, never
// read back; a cell a spreadsheet would run as a formula is written as text
// (`csvCell`, OWASP, CSV injection).

import type { CseClaim, CsePiece } from '../core/Core';
import { claimSays, counters } from './CsePanel';
import { csvCell } from '../review/findingsExport';
import type { MessageKey } from '../i18n/messages';
import { saidBeside } from '../shared/nodeNames';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

const HEADERS: readonly MessageKey[] = [
  'cseColClaimId',
  'cseColClaim',
  'cseColClaimSacm',
  'cseColModule',
  'cseColClaimDefeated',
  'cseColEvidenceId',
  'cseColEvidence',
  'cseColEvidenceSacm',
  'cseColLocation',
  'cseColStance',
  'cseColAgainst',
  'cseColStrategy',
  'cseColAway',
  'cseColRelationship',
  'cseColRelationshipDefeated',
  'cseColAcps',
  'cseColJustifications',
];

/** What a node says: its statement, or its name when it has none. */
function statementOf(node: { identifier: string; name: string | null; statement: string | null }): string {
  return node.statement?.trim() ? node.statement : saidBeside(node.identifier, node.name, null);
}

/** An identifier, then what it says, as one line of a cell. */
function line(identifier: string, said: string): string {
  return said ? `${identifier} ${said}` : identifier;
}

/** What a counter piece challenges: the claim, the support by its pieces, a context, or the challenge by a piece it counters. */
export function againstWhat(claim: CseClaim, piece: CsePiece, t: T): string {
  if (!piece.counter) return '';
  if (!piece.against) return claim.node.identifier;
  if (piece.against.by.length === 0) return piece.against.relationship;
  const by = piece.against.by.map((node) => node.identifier).join(t('listSeparator'));
  return t(counters(piece) ? 'cseChallengeBy' : piece.against.context ? 'cseContextBy' : 'cseSupportBy', { by });
}

/** For, against, or countering a challenge (GSN v3 §1:6.3.14). */
function stance(piece: CsePiece): MessageKey {
  if (!piece.counter) return 'cseSupports';
  return counters(piece) ? 'cseCounters' : 'cseChallenges';
}

/** The cells of one line: a claim and one of its pieces. */
export function cseCsvCells(claim: CseClaim, piece: CsePiece, t: T): string[] {
  const yes = (on: boolean) => (on ? t('cseYes') : '');
  // Its Strategies, the uppermost first: those it passes through, then its own.
  const strategies = [...piece.through, ...(piece.via ? [piece.via] : [])];
  // The ACPs on this piece's line, or on the inference into a Strategy it
  // passes through; and the Justifications on its claim and its Strategies.
  const acps = claim.acps
    .filter(
      (acp) => (acp.relationship === piece.line.relationship || piece.through.length > 0) && acp.on.some((node) => node.id === piece.evidence.id),
    )
    .map((acp) => line(acp.label, statementOf({ identifier: acp.label, name: acp.name, statement: acp.statement })));
  const justifications = claim.justifications
    .filter((each) => each.on.id === claim.node.id || strategies.some((strategy) => strategy.id === each.on.id))
    .map((each) => line(each.node.identifier, statementOf(each.node)));
  return [
    claim.node.identifier,
    claim.ofRelationship ? claimSays(claim, t) : statementOf(claim.node),
    claim.node.id,
    claim.moduleName ?? '',
    yes(claim.defeated),
    piece.evidence.identifier,
    saidBeside(piece.evidence.identifier, piece.evidence.name, piece.evidence.statement),
    piece.evidence.id,
    piece.locations.join('\n'),
    t(stance(piece)),
    againstWhat(claim, piece, t),
    strategies.map((strategy) => strategy.identifier).join(t('listSeparator')),
    piece.away?.module ?? '',
    piece.line.relationship,
    yes(piece.defeated),
    acps.join('\n'),
    justifications.join('\n'),
  ];
}

/**
 * The register as CSV: a header row, then a line per claim and piece of
 * evidence, in the order of `rows`. Lines end CRLF (RFC 4180), and a byte
 * order mark first, so a spreadsheet reads Japanese as UTF-8.
 */
export function cseCsv(rows: readonly CseClaim[], t: T): string {
  const lines = [HEADERS.map((key) => csvCell(t(key))).join(',')];
  for (const claim of rows) {
    for (const piece of claim.evidence) lines.push(cseCsvCells(claim, piece, t).map(csvCell).join(','));
  }
  return `\uFEFF${lines.join('\r\n')}\r\n`;
}
