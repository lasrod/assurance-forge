// Export Findings… (CR9 of the challenge round): what the Review tab's list
// shows, with its filters, as Markdown (a table of each finding by its
// summary, as the list words it, #1031, then each finding in full)
// and as CSV, for a report, a meeting or a spreadsheet. Made here, in the
// interface language, as Export Review as Markdown… is (RR10); never read
// back. A finding's text is a reviewer's, an agent's or a file's: escaped so
// that it starts no Markdown of its own, and a CSV cell that a spreadsheet
// would run as a formula is written as text (OWASP, CSV injection).

import type { ReviewFinding } from '../core/Core';
import { storedDate } from '../shared/storedDate';
import { codeList } from '../shared/codeList';
import type { MessageKey } from '../i18n/messages';
import { agentName } from '../agents/agentNames';
import { findingSummary } from '../shared/findingSummary';
import { findingOpen } from './challenges';
import { confirmedNoLonger, noLongerAppliesShown, noteOutOfDate, staleTagged, stillAppliesShown } from './reviewQueue';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

export interface FindingsInput {
  caseName: string;
  /** The findings the list shows, in its order. */
  findings: readonly ReviewFinding[];
  /** What the list shows, in words: its filter, and what View adds. */
  shown: readonly string[];
  /** A node's statement, by SACM id, or null. */
  nodeText: (id: string) => string | null;
  /** A guideline's title, or null for one the catalogue does not publish. */
  guidelineTitle: (id: string) => string | null;
  /** A node's identifier by its SACM id, for a counter goal; null when it is not in the case. */
  identifierOf: (id: string) => string | null;
  /** A time, milliseconds since 1970, in words, with its zone. */
  time: (at: number) => string;
  t: T;
}

const DOUBT_WORDS: Record<NonNullable<ReviewFinding['doubt']>, MessageKey> = {
  rebutting: 'doubtRebuttingTag',
  undercutting: 'doubtUndercuttingTag',
  undermining: 'doubtUnderminingTag',
};

/** One finding's columns, as words: the same in both formats. */
interface Row {
  id: string;
  element: string;
  statement: string;
  doubt: string;
  guidelines: string[];
  /** The problem's first sentence, as the Review tab's row says it (#1031). */
  summary: string;
  problem: string;
  repair: string;
  outcome: string;
  note: string;
  filedBy: string;
  filedAt: string;
  earlier: { when: string; problem: string; repair: string | null; guidelines: string[] | null }[];
}

/** Why a finding confirmed as no longer applying was said not to apply: the agent's or reviewer's words, named as theirs. */
function confirmedNote(said: NonNullable<ReviewFinding['noLongerApplies']>, { t, time }: FindingsInput): string {
  const values = { reviewer: said.by ?? '', client: agentName(said.client ?? '', t), time: storedDate(said.at) ? time(said.at) : t('dateUnavailable') };
  const who = said.client
    ? t(said.by ? 'mdNoLongerAppliesByAgentFor' : 'mdNoLongerAppliesByAgent', values)
    : t(said.by ? 'mdNoLongerAppliesBy' : 'mdNoLongerAppliesAnonymous', values);
  return `${who}: ${said.reason}${said.standing === 'current' ? '' : ` (${t(said.standing === 'outOfDate' ? 'reviewNoteOutOfDate' : 'reviewNoteAgeUnknown')})`}`;
}

function row(finding: ReviewFinding, input: FindingsInput, format: 'md' | 'csv'): Row {
  const date = storedDate(finding.filedAt);
  const { t } = input;
  const gone = finding.state.state === 'orphaned';
  // Of an element gone, or with no statement now, what it said when filed, said to be so.
  const filed = finding.filedAgainst.statement[0]?.text;
  const statement = (gone ? null : input.nodeText(finding.node.id)) ?? (filed ? t('findingsStatementFiled', { statement: filed }) : '');
  const status = finding.status;
  let outcome: string;
  if (finding.recordedGone) outcome = t('challengeOpenAgainTag');
  else if (findingOpen(finding)) outcome = t('mdOpen');
  else if (status.status === 'withdrawn') outcome = t('mdWithdrawn');
  else if (status.status === 'resolved' && status.outcome === 'recorded')
    outcome = status.counterGoal ? t('findingsRecorded', { counterGoal: input.identifierOf(status.counterGoal) ?? status.counterGoal }) : t('challengeRecordedTag');
  else if (status.status === 'resolved' && status.outcome === 'refuted' && status.counterGoal && status.counteredBy) {
    // Refuted, and also recorded in the case (CR8): said only while both counter goals are there, as the Review tab says it.
    const counterGoal = input.identifierOf(status.counterGoal);
    const counteredBy = input.identifierOf(status.counteredBy);
    outcome =
      counterGoal !== null && counteredBy !== null
        ? t('findingsRefutedRecorded', { counterGoal, counteredBy })
        : t('findingsRefutedRecordedGone');
  } else if (status.status === 'resolved' && status.outcome) outcome = t(status.outcome === 'fixed' ? 'challengeFixedTag' : status.outcome === 'noLongerApplies' ? 'reviewConfirmedTag' : 'challengeRefutedTag');
  else outcome = t('mdResolved');
  // Tagged as the Review tab's list tags it (findingTag).
  const tags = [
    // A challenge confirmed so is fixed, on the agent's word (#1929).
    confirmedNoLonger(finding) && finding.doubt ? t('reviewConfirmedTag') : null,
    gone ? t('reviewOrphanedTag') : null,
    finding.amended.length > 0 ? t('reviewAmendedTag') : null,
    staleTagged(finding) ? t('reviewStaleFiledTag') : null,
    stillAppliesShown(finding) ? t('reviewStillAppliesTag') : null,
    noLongerAppliesShown(finding) ? t(noteOutOfDate(finding) ? 'reviewNoteOutOfDateTag' : 'reviewNoLongerAppliesTag') : null,
  ].filter((tag): tag is string => tag !== null);
  outcome = [outcome, ...tags].join(t('listSeparator'));
  const client = finding.client === null ? null : agentName(finding.client, t);
  const filedBy = client === null ? (finding.reviewer ?? '') : finding.reviewer ? t('findingsByAgentFor', { reviewer: finding.reviewer, client }) : t('findingsByAgent', { client });
  return {
    id: finding.id,
    element: gone ? finding.filedAgainst.identifier : (finding.node.identifier ?? finding.filedAgainst.identifier),
    statement,
    doubt: finding.doubt ? t(DOUBT_WORDS[finding.doubt]) : '',
    guidelines: finding.guidelines,
    summary: findingSummary(finding.problem),
    problem: finding.problem,
    repair: finding.repair ?? '',
    outcome,
    // Confirmed as no longer applying (#1929): the agent's reason, said as the agent's.
    note: status.status !== 'resolved' ? '' : confirmedNoLonger(finding) && finding.noLongerApplies ? confirmedNote(finding.noLongerApplies, input) : (status.note ?? ''),
    filedBy,
    filedAt: !date ? t('dateUnavailable') : format === 'csv' ? date.toISOString() : input.time(finding.filedAt),
    earlier: finding.amended.map((was) => ({
      when: t('mdEarlier', { client: agentName(was.client ?? '', t), time: storedDate(was.at) ? input.time(was.at) : t('dateUnavailable') }),
      problem: was.problem,
      repair: was.repair,
      // Given where they were others than now.
      guidelines: was.guidelines.join(',') === finding.guidelines.join(',') ? null : was.guidelines,
    })),
  };
}

/** Text from a reviewer, kept from starting Markdown of its own, on one line. */
export function markdownText(text: string): string {
  return text.replace(/([\\`*_[\]#<>|~!&])/g, '\\$1').replace(/\r\n|\r|\n/g, ' ');
}

/**
 * One CSV cell (RFC 4180): quoted when it holds a comma, a quote or a line
 * break, its quotes doubled; and a semicolon or a tab, which a spreadsheet
 * set to split on one would otherwise read as the start of another cell,
 * where a formula could begin. A cell that begins with `=`, `+`, `-`, `@`, a
 * tab or a carriage return, which a spreadsheet would read as a formula, is
 * written with a `'` before it, so it is read as text (OWASP, CSV injection).
 */
export function csvCell(text: string): string {
  const safe = /^[=+\-@\t\r]/.test(text) ? `'${text}` : text;
  return /[",;\t\r\n]/.test(safe) ? `"${safe.replace(/"/g, '""')}"` : safe;
}

/**
 * The columns: the Markdown table gives a finding's summary where the CSV,
 * for a spreadsheet, gives both it and the problem whole (#1031); the
 * Markdown gives the problem whole under each finding's heading.
 */
const columns = (t: T, format: 'md' | 'csv'): string[] => [
  t('findingsColId'),
  t('findingsColElement'),
  t('findingsColStatement'),
  t('findingsColDoubt'),
  t('findingsColGuidelines'),
  t('findingsColSummary'),
  ...(format === 'csv' ? [t('findingsColProblem')] : []),
  t('findingsColRepair'),
  t('findingsColOutcome'),
  t('findingsColNote'),
  t('findingsColFiledBy'),
  t('findingsColFiledAt'),
];

/** The findings as Markdown: the table, then each in full. */
export function findingsMarkdown(input: FindingsInput): string {
  const { t } = input;
  const rows = input.findings.map((each) => row(each, input, 'md'));
  const lines = [`# ${t('findingsTitle', { name: markdownText(input.caseName) })}`, ''];
  lines.push(input.shown.map(markdownText).join(' · '), '');
  const heads = columns(t, 'md');
  lines.push(`| ${heads.join(' | ')} |`, `|${heads.map(() => ' --- |').join('')}`);
  for (const each of rows) {
    const cells = [each.id, each.element, each.statement, each.doubt, codeList(each.guidelines), each.summary, each.repair, each.outcome, each.note, each.filedBy, each.filedAt];
    lines.push(`| ${cells.map(markdownText).join(' | ')} |`);
  }
  lines.push('');
  for (const each of rows) {
    lines.push(`## ${markdownText(each.id)} · ${markdownText(each.element)}`, '');
    const field = (key: MessageKey, value: string) => {
      if (value !== '') lines.push(`- **${t(key)}**: ${markdownText(value)}`);
    };
    field('findingsColStatement', each.statement);
    field('findingsColDoubt', each.doubt);
    if (each.guidelines.length > 0) {
      lines.push(`- **${t('findingsColGuidelines')}**:`);
      for (const id of each.guidelines) {
        const title = input.guidelineTitle(id);
        lines.push(`  - ${markdownText(title ? `${id} ${title}` : id)}`);
      }
    }
    field('findingsColProblem', each.problem);
    field('findingsColRepair', each.repair);
    field('findingsColOutcome', each.outcome);
    field('findingsColNote', each.note);
    field('findingsColFiledBy', each.filedBy);
    field('findingsColFiledAt', each.filedAt);
    // What it said before each amendment by its agent (#997).
    for (const was of each.earlier) {
      lines.push(`- **${markdownText(was.when)}**: ${markdownText(was.problem)}`);
      if (was.repair) lines.push(`  - ${t('findingsColRepair')}: ${markdownText(was.repair)}`);
      if (was.guidelines) lines.push(`  - ${t('findingsColGuidelines')}: ${markdownText(codeList(was.guidelines))}`);
    }
    lines.push('');
  }
  return `${lines.join('\n').trimEnd()}\n`;
}

/**
 * The findings as CSV: a header row, then a row each, in the list's order;
 * each time as ISO 8601, which a spreadsheet reads. Lines end CRLF (RFC
 * 4180), and a byte order mark first, so a spreadsheet reads it as UTF-8.
 */
export function findingsCsv(input: FindingsInput): string {
  const { t } = input;
  const lines = [columns(t, 'csv').map(csvCell).join(',')];
  for (const finding of input.findings) {
    const each = row(finding, input, 'csv');
    const earlier = each.earlier
      .map((was) =>
        [
          `${was.when}: ${was.problem}`,
          ...(was.repair ? [`${t('findingsColRepair')}: ${was.repair}`] : []),
          ...(was.guidelines ? [`${t('findingsColGuidelines')}: ${codeList(was.guidelines)}`] : []),
        ].join('\n'),
      )
      .join('\n');
    const note = [each.note, earlier].filter((part) => part !== '').join('\n');
    const cells = [
      each.id,
      each.element,
      each.statement,
      each.doubt,
      codeList(each.guidelines),
      each.summary,
      each.problem,
      each.repair,
      each.outcome,
      note,
      each.filedBy,
      each.filedAt,
    ];
    lines.push(cells.map(csvCell).join(','));
  }
  return `\uFEFF${lines.join('\r\n')}\r\n`;
}
