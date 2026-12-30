// File ▸ Export Review as Markdown… (RR10): a readable report of the review
// for people who do not have the application. Made here, in the interface
// language, from the review the core answers: the core sends codes, not
// sentences. The JSON report is the record; this is a view of it, never
// read back.

import type { ChallengeOutcome, ChangeVerdict, GuidelinePackage, KeptDecision, ProblemElement, Review, ReviewAssessment, ReviewFinding, ReviewProposal } from '../core/Core';
import { codeList } from '../shared/codeList';
import type { MessageKey } from '../i18n/messages';
import { newPatternName, newPatternVersion, proposalWords, type TermName } from './proposalWords';
import { confirmedNoLonger, noLongerAppliesShown, noteOutOfDate, staleTagged, stillAppliesShown } from './reviewQueue';
import { agentName, clientName } from '../agents/agentNames';
import { findingOpen } from './challenges';
import { notJudgedNow } from './reviewRequest';
import { markReplaced, stoppedText } from './assessments';
import { decidedWords, VERDICTS } from '../overview/ChangeView';

const DOUBT_TAGS: Record<NonNullable<ReviewFinding['doubt']>, MessageKey> = {
  rebutting: 'doubtRebuttingTag',
  undercutting: 'doubtUndercuttingTag',
  undermining: 'doubtUnderminingTag',
};

/** How a finding ended, in a word, as the Review tab tags it. */
const ENDED_TAGS: Record<ChallengeOutcome, MessageKey> = {
  fixed: 'challengeFixedTag',
  refuted: 'challengeRefutedTag',
  recorded: 'challengeRecordedTag',
  noLongerApplies: 'reviewConfirmedTag',
};

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

export interface MarkdownInput {
  caseName: string;
  review: Review;
  /** The nodes in the argument's order, by SACM id: the outline's own rows. */
  order: readonly string[];
  /** A node's text beside its identifier, by SACM id, or null. */
  nodeText: (id: string) => string | null;
  /** A guideline's title, or null for one the catalogue does not publish. */
  guidelineTitle: (id: string) => string | null;
  /** A pass of a finding's or mark's profile in words. */
  passName: (profile: string | null, pass: string | null) => string;
  /** The catalogue's names of the data packages a guideline could not be judged without. */
  packages?: readonly GuidelinePackage[];
  /** A term or category's name in the glossary shown, for a proposal's changes in words (PP10). */
  termName: TermName;
  /** A node's identifier by its SACM id, for the review requests' nodes; the id when not given. */
  identifierOf?: (id: string) => string;
  /** A time, milliseconds since 1970, in words as the Review tab gives it, with its zone: the file is read elsewhere. */
  time: (at: number) => string;
  t: T;
}

/** Text from the user, kept from starting Markdown of its own; every line break is one, a lone carriage return too (#1779). */
function plain(text: string): string {
  return text.replace(/([\\`*_[\]#<>|])/g, '\\$1').replace(/\r\n|[\n\v\f\r\u0085\u2028\u2029]/g, ' ');
}

function named(element: ProblemElement | null | undefined, nodeText: (id: string) => string | null): string {
  if (!element) return '';
  const text = nodeText(element.id);
  const identifier = plain(element.identifier ?? element.id);
  return text ? `${identifier}: ${plain(text)}` : identifier;
}

/** The review as Markdown. */
export function reviewMarkdown(input: MarkdownInput): string {
  const { review, t } = input;
  const lines: string[] = [];
  // Each guideline assessed one by one (D3), but one with an open finding, which stands for it.
  const cited = new Set(review.findings.filter(findingOpen).flatMap((finding) => finding.guidelines.map((id) => `${finding.node.id}/${id}`)));
  const assessments = (review.assessments ?? []).filter((each) => !cited.has(`${each.node.id}/${each.guideline}`));
  // As the application counts them: not one of an element changed since (#1840).
  const notJudged = assessments.filter(notJudgedNow);
  // A proposal started and not changed is dropped when it closes: not listed,
  // and so not counted among who reviewed.
  const kept = review.proposals.filter(
    (each) => !(each.id === review.open && each.status.status === 'open' && each.changes.length === 0),
  );
  const reviewers = new Set<string>();
  // The agents that filed, marked or proposed (MF8), named apart from the
  // people: an agent's finding is said to be one (RA3).
  const agents = new Set<string>();
  for (const finding of review.findings) {
    if (finding.reviewer) reviewers.add(finding.reviewer);
    if (finding.client) agents.add(finding.client);
    if (finding.status.status === 'resolved' && finding.status.by) reviewers.add(finding.status.by);
    // Who said it still applies (MF18) reviewed it, as the JSON report keeps.
    if (finding.stillApplies?.by) reviewers.add(finding.stillApplies.by);
    if (finding.stillApplies?.client) agents.add(finding.stillApplies.client);
    // And who said it no longer applies (#832).
    if (finding.noLongerApplies?.by) reviewers.add(finding.noLongerApplies.by);
    if (finding.noLongerApplies?.client) agents.add(finding.noLongerApplies.client);
  }
  for (const mark of [...review.marks, ...assessments]) {
    if (mark.by) reviewers.add(mark.by);
    if (mark.client) agents.add(mark.client);
  }
  for (const request of review.requests) if (request.by) reviewers.add(request.by);
  for (const { decision } of review.decisions ?? []) {
    if (decision.by) reviewers.add(decision.by);
    if (decision.suggestedBy) agents.add(decision.suggestedBy);
  }
  for (const { suggestion } of review.suggestions ?? []) agents.add(suggestion.client);
  for (const proposal of kept) {
    if (proposal.by) reviewers.add(proposal.by);
    if (proposal.client) agents.add(proposal.client);
    if (proposal.status.status !== 'open' && proposal.status.by) reviewers.add(proposal.status.by);
  }
  lines.push(`# ${t('mdTitle', { name: plain(input.caseName) })}`, '');
  lines.push(`${t('mdSccg', { version: review.sccgVersion })}  `);
  const people = reviewers.size > 0 ? t('mdReviewers', { names: [...reviewers].sort().map(plain).join(t('listSeparator')) }) : t('mdNoReviewers');
  if (agents.size > 0) {
    lines.push(`${people}  `, t('mdAgents', { names: [...agents].map((name) => clientName(name, t)).sort().map(plain).join(t('listSeparator')) }), '');
  } else {
    lines.push(people, '');
  }

  if (notJudged.length > 0) lines.push(t('mdNotJudgedCount', { count: notJudged.length, elements: new Set(notJudged.map((each) => each.node.id)).size }), '');

  // Who an agent filed, made or marked it for: the agent, and the person
  // named through it, so the two are read together (FI5).
  const byAgent = (alone: MessageKey, through: MessageKey, reviewer: string | null, client: string) =>
    reviewer
      ? t(through, { reviewer: plain(reviewer), client: plain(agentName(client, t)) })
      : t(alone, { client: plain(agentName(client, t)) });
  // Who said an open finding as filed still applies (MF18), and when, as the
  // Review tab's detail says it.
  const stillApplies = (said: NonNullable<ReviewFinding['stillApplies']>) => {
    const values = { reviewer: plain(said.by ?? ''), client: plain(agentName(said.client ?? '', t)), time: plain(input.time(said.at)) };
    if (said.client) return t(said.by ? 'mdStillAppliesByAgentFor' : 'mdStillAppliesByAgent', values);
    return t(said.by ? 'mdStillAppliesBy' : 'mdStillAppliesAnonymous', values);
  };
  // Who said an open finding no longer applies (#832), when and why, as the
  // Review tab's detail says it.
  const noLonger = (said: NonNullable<ReviewFinding['noLongerApplies']>) => {
    const values = { reviewer: plain(said.by ?? ''), client: plain(agentName(said.client ?? '', t)), time: plain(input.time(said.at)) };
    const who = said.client
      ? t(said.by ? 'mdNoLongerAppliesByAgentFor' : 'mdNoLongerAppliesByAgent', values)
      : t(said.by ? 'mdNoLongerAppliesBy' : 'mdNoLongerAppliesAnonymous', values);
    return `${who}: ${plain(said.reason)}`;
  };
  const finding = (each: ReviewFinding) => {
    const said = stillAppliesShown(each) ? each.stillApplies : null;
    const notNow = noLongerAppliesShown(each) ? each.noLongerApplies : null;
    // The word the user confirmed (#1929), as why it is resolved.
    const confirmed = confirmedNoLonger(each) ? each.noLongerApplies : null;
    // A challenge says its kind of doubt and how it ended, open again once its counter goal is gone (CR7).
    const ended = each.status.status === 'resolved' ? each.status.outcome : undefined;
    const status = [
      each.recordedGone
        ? t('challengeOpenAgainTag')
        : findingOpen(each)
          ? t('mdOpen')
          : each.status.status === 'withdrawn'
            ? t('mdWithdrawn')
            : ended
              ? t(ENDED_TAGS[ended]) + (confirmed && ended === 'fixed' ? t('listSeparator') + t('reviewConfirmedTag') : '')
              : t('mdResolved'),
      ...(each.doubt ? [t(DOUBT_TAGS[each.doubt])] : []),
    ].join(t('listSeparator'));
    const state = staleTagged(each) ? t('listSeparator') + t('mdStaleFiled') : '';
    // Tagged as the Review tab's list tags it.
    const again =
      (said ? t('listSeparator') + t('mdCitedAgain') : '') +
      (notNow ? t('listSeparator') + t(noteOutOfDate(each) ? 'reviewNoteOutOfDateTag' : 'mdSaidNoLonger') : '') +
      // Several guidelines, saved before SCCG 0.12 (D2): tagged as the Review tab tags it.
      (each.guidelines.length > 1 ? t('listSeparator') + t('reviewSeveralTag') : '');
    const cited = each.guidelines.map((id) => {
      const title = input.guidelineTitle(id);
      return title ? `${plain(id)} ${plain(title)}` : plain(id);
    });
    const out = [`- **${plain(each.id)}** (${status}${state}${again}${t('listSeparator')}${plain(input.passName(each.profile, each.pass))}): ${cited.join('; ')}`];
    out.push(`  - ${t('mdProblem')}: ${plain(each.problem)}`);
    if (each.client) out.push(`  - ${byAgent('mdFiledByAgent', 'mdFiledByAgentFor', each.reviewer, each.client)}`);
    if (said) out.push(`  - ${stillApplies(said)}`);
    const word = notNow ?? confirmed;
    // One confirmed has no tag that says how old it is.
    const age = confirmed === null || confirmed.standing === 'current' ? '' : ` (${t(confirmed.standing === 'outOfDate' ? 'reviewNoteOutOfDate' : 'reviewNoteAgeUnknown')})`;
    if (word) out.push(`  - ${noLonger(word)}${age}`);
    if (each.repair) out.push(`  - ${t('mdRepair')}: ${plain(each.repair)}`);
    if (each.status.status === 'resolved' && each.status.note) out.push(`  - ${t('mdNote')}: ${plain(each.status.note)}`);
    // What it said before each amendment by its agent (#997).
    for (const was of each.amended) {
      out.push(`  - ${t('mdEarlier', { client: plain(agentName(was.client ?? '', t)), time: plain(input.time(was.at)) })}: ${plain(was.problem)}`);
      if (was.repair) out.push(`    - ${t('mdRepair')}: ${plain(was.repair)}`);
      if (was.guidelines.join(',') !== each.guidelines.join(',')) out.push(`    - ${codeList(was.guidelines.map(plain))}`);
    }
    return out;
  };
  const proposalLines = (proposal: ReviewProposal) => {
    const status = t(proposal.status.status === 'open' ? 'mdOpen' : proposal.status.status === 'accepted' ? 'mdAccepted' : 'mdRejected');
    const out = [`- **${plain(proposal.id)}** (${status})${proposal.answers ? `${t('listSeparator')}${t('mdAnswers', { finding: plain(proposal.answers) })}` : ''}`];
    // A new pattern (T8): what its file says of itself, as the Review tab names it.
    if (proposal.pattern) {
      out.push(`  - ${plain(t('proposalSummaryPattern', { name: newPatternName(proposal.pattern, proposal.id).text }))}`);
      const version = newPatternVersion(proposal.pattern, t);
      if (version !== null) out.push(`  - ${plain(version)}`);
    }
    // In order, each knowing what the ones before it added, as the Review tab says them.
    // Numbered: a later change names a node with no identifier by the one that adds it (#1779), with the number the Review tab gives it (#1816).
    proposalWords(proposal, t, input.termName).forEach((words, index) => out.push(`  ${index + 1}. ${plain(words)}`));
    // Why, as whoever proposed it wrote it (AU8).
    if (proposal.why) out.push(`  - ${t('mdWhy')}: ${plain(proposal.why)}`);
    if (proposal.client) out.push(`  - ${byAgent('mdMadeByAgent', 'mdMadeByAgentFor', proposal.by, proposal.client)}`);
    if (proposal.status.status === 'rejected' && proposal.status.note) out.push(`  - ${t('mdNote')}: ${plain(proposal.status.note)}`);
    return out;
  };

  // "Nothing else" of a mark of the element as it is goes by what could not be judged of it as it is.
  const mark = (each: Review['marks'][number]) =>
    `- ${t(assessments.some((one) => one.code === 'cannot_judge' && one.node.id === each.node.id && one.pass === each.pass && (each.state.state !== 'current' || one.state.state === 'current')) ? 'mdNothingElse' : 'mdNothingFound', { pass: input.passName(each.profile, each.pass) })}${each.state.state === 'stale' ? ` (${t('mdStale')})` : ''}${
      each.client ? ` (${byAgent('mdMarkedByAgent', 'mdMarkedByAgentFor', each.by, each.client)})` : ''
    }`;
  // What was assessed one guideline at a time on a node: each that could not be judged, then its passes.
  const assessedLines = (these: readonly ReviewAssessment[], marks: Review['marks']): string[] => {
    const out: string[] = [];
    for (const each of these.filter((one) => one.code === 'cannot_judge')) {
      const title = input.guidelineTitle(each.guideline);
      const by = each.client ? `, ${byAgent('mdMarkedByAgent', 'mdMarkedByAgentFor', each.by, each.client)}` : '';
      out.push(`- **${t('mdNotJudged')}**: ${each.guideline}${title ? ` ${plain(title)}` : ''} (${input.passName(each.profile, each.pass)}${by})${each.state.state === 'stale' ? ` (${t('mdStale')})` : ''}`);
      out.push(`  - ${stoppedText(each, input.packages ?? [], t)}`);
      if (each.reason) out.push(`  - ${t('changesReason')}: ${plain(each.reason)}`);
    }
    for (const pass of new Set(these.map((one) => one.pass))) {
      if (marks.some((one) => one.pass === pass)) continue;
      const own = these.filter((one) => one.pass === pass);
      const covered = review.coverage?.find((one) => one.node === own[0].node.id)?.passes.find((one) => one.pass === pass);
      const total = covered?.guidelines.length ?? own.length;
      const assessed = covered?.guidelines.filter((one) => one.assessed !== null).length ?? own.filter((one) => one.state.state === 'current').length;
      const stale = own.some((one) => one.state.state === 'stale') ? ` (${t('mdStale')})` : '';
      out.push(`- ${t('mdAssessed', { assessed, total, pass: input.passName(own[0].profile, pass) })}${stale}`);
    }
    return out;
  };
  const covering = new Map(review.coverage?.map((one) => [one.node, one]));
  // The elements with more than one packet recorded: one no pass counts from now is said to be so.
  const recorded = new Set<string>();
  const several = new Set<string>();
  for (const { node } of review.snapshots ?? []) (recorded.has(node) ? several : recorded).add(node);
  for (const snapshot of review.snapshots ?? []) {
    lines.push(`## ${t('mdPackageAvailability')} · ${plain(snapshot.node)} · SCCG ${plain(snapshot.sccgVersion)}`, '');
    const profile = covering.get(snapshot.node)?.profile ?? null;
    if (snapshot.passes.length > 0) lines.push(t('mdJudgedOn', { passes: snapshot.passes.map((pass) => input.passName(profile, pass)).join(t('listSeparator')) }), '');
    else if (several.has(snapshot.node)) lines.push(t('reviewNoPassNow'), '');
    if (snapshot.notPerformed) lines.push(`${t('mdNotPerformed')} · ${plain(snapshot.notPerformed)}`, '');
    for (const item of snapshot.packages) {
      const omitted = Object.entries(item.omitted).map(([field, count]) => `${plain(field)} × ${count}`);
      lines.push(`- ${plain(item.id)} · ${plain(item.state)}${omitted.length ? ` (${omitted.join(t('listSeparator'))})` : ''}`);
    }
    lines.push('');
  }
  // A mark of the element as it was gives way to what is assessed of it now.
  const allMarks = review.marks.filter((each) => !markReplaced(each, assessments));
  // By node, in the argument's order; then what names no node shown.
  const placed = new Set<string>();
  const placedNodes = new Set<string>();
  const shown = new Set<string>();
  for (const id of input.order) {
    const findings = review.findings.filter((each) => each.node.id === id && each.state.state !== 'orphaned');
    const marks = allMarks.filter((each) => each.node.id === id && each.state.state !== 'orphaned');
    const proposals = kept.filter((each) => each.changes.some((change) => change.elements.some((element) => element.id === id)));
    for (const each of findings) shown.add(each.id);
    for (const each of marks) shown.add(`${each.node.id}/${each.pass ?? ''}`);
    const assessed = assessments.filter((each) => each.node.id === id && each.state.state !== 'orphaned');
    for (const each of assessed) placedNodes.add(each.node.id);
    if (findings.length === 0 && marks.length === 0 && assessed.length === 0 && proposals.length === 0) continue;
    const node = findings[0]?.node ?? marks[0]?.node ?? assessed[0]?.node ?? { id, identifier: null, kind: null };
    lines.push(`## ${named(node, input.nodeText)}`, '');
    if (covering.get(id)?.differentData) lines.push(`- **${t('reviewDifferentDataLine')}**`);
    for (const each of findings) lines.push(...finding(each));
    lines.push(...assessedLines(assessed, marks));
    for (const each of marks) lines.push(mark(each));
    for (const proposal of proposals) {
      placed.add(proposal.id);
      lines.push(...proposalLines(proposal));
    }
    lines.push('');
  }
  // What is on a node the argument does not list, such as an ACP's claim.
  const unplacedFindings = review.findings.filter((each) => each.state.state !== 'orphaned' && !shown.has(each.id));
  const unplacedMarks = allMarks.filter((each) => each.state.state !== 'orphaned' && !shown.has(`${each.node.id}/${each.pass ?? ''}`));
  const elsewhere = kept.filter((each) => !placed.has(each.id));
  const unplacedAssessed = assessments.filter((each) => each.state.state !== 'orphaned' && !placedNodes.has(each.node.id));
  if (unplacedFindings.length + unplacedMarks.length + unplacedAssessed.length + elsewhere.length > 0) {
    lines.push(`## ${t('mdOtherProposals')}`, '');
    for (const node of new Map([...unplacedMarks, ...unplacedAssessed].map((each) => [each.node.id, each.node])).values()) {
      if (covering.get(node.id)?.differentData) lines.push(`- **${t('reviewDifferentDataLine')}** — ${named(node, input.nodeText)}`);
    }
    for (const each of unplacedFindings) lines.push(...finding(each).map((line, index) => (index === 0 ? `${line} — ${named(each.node, input.nodeText)}` : line)));
    for (const id of new Set(unplacedAssessed.map((each) => each.node.id))) {
      const these = unplacedAssessed.filter((each) => each.node.id === id);
      const marks = unplacedMarks.filter((each) => each.node.id === id);
      lines.push(...assessedLines(these, marks).map((line) => (line.startsWith('- ') ? `${line} — ${named(these[0].node, input.nodeText)}` : line)));
    }
    for (const each of unplacedMarks) lines.push(`${mark(each)} — ${named(each.node, input.nodeText)}`);
    for (const proposal of elsewhere) lines.push(...proposalLines(proposal));
    lines.push('');
  }
  const orphaned = review.findings.filter((each) => each.state.state === 'orphaned');
  const orphanedMarks = allMarks.filter((each) => each.state.state === 'orphaned');
  const orphanedAssessed = assessments.filter((each) => each.code === 'cannot_judge' && each.state.state === 'orphaned');
  if (orphaned.length + orphanedMarks.length + orphanedAssessed.length > 0) {
    lines.push(`## ${t('mdOrphaned')}`, '');
    for (const each of orphaned) {
      lines.push(...finding(each).map((line, index) => (index === 0 ? `${line} — ${plain(each.filedAgainst.identifier)}` : line)));
    }
    for (const each of orphanedAssessed) lines.push(`- **${t('mdNotJudged')}**: ${each.guideline} — ${plain(each.node.identifier ?? each.node.id)}`);
    for (const each of orphanedMarks) lines.push(`${mark(each)} — ${plain(each.node.identifier ?? each.node.id)}`);
    lines.push('');
  }
  // What was decided of the reports a change affects (#1489), for whichever change.
  const affected = ({ report, name, change, about }: Pick<KeptDecision, 'report' | 'name' | 'change' | 'about'>, verdict: ChangeVerdict) => {
    const what = about.map((each) => `${plain(each.name ?? each.key)} ${t('changesFromTo', { from: each.examined.map(plain).join(t('listSeparator')), to: plain(each.now) })}`);
    return `- **${plain(name ?? report)}** (${t(VERDICTS[verdict])}${t('listSeparator')}${plain(change)}): ${what.join('; ')}`;
  };
  if (review.decisions && review.decisions.length > 0) {
    lines.push(`## ${t('mdDecisions')}`, '');
    for (const each of review.decisions) {
      const { decision } = each;
      lines.push(affected(each, decision.verdict));
      if (decision.reason !== null) lines.push(`  - ${t('changesReason')}: ${plain(decision.reason)}`);
      if (decision.suggestedBy !== null) lines.push(`  - ${plain(t('changesSuggestedBy', { client: clientName(decision.suggestedBy, t) }))}`);
      lines.push(`  - ${plain(t(decidedWords(decision), { name: decision.by ?? '', when: input.time(decision.at) }))}`);
    }
    lines.push('');
  }
  if (review.suggestions && review.suggestions.length > 0) {
    lines.push(`## ${t('mdSuggestions')}`, '');
    for (const each of review.suggestions) {
      lines.push(affected(each, each.suggestion.verdict));
      lines.push(`  - ${t('changesReason')}: ${plain(each.suggestion.reason)}`);
      lines.push(`  - ${plain(t('changesSuggestedBy', { client: clientName(each.suggestion.client, t) }))}${t('listSeparator')}${input.time(each.suggestion.at)}`);
    }
    lines.push('');
  }
  // What the user asked their agent to review (DL16), in the order asked.
  if (review.requests.length > 0) {
    const identifier = input.identifierOf ?? ((id: string) => id);
    lines.push(`## ${t('mdRequests')}`, '');
    for (const request of review.requests) {
      const about = [
        t(
          request.status.status === 'active'
            ? 'mdRequestActive'
            : request.status.status === 'withdrawn'
              ? 'mdRequestWithdrawn'
              : request.status.status === 'dismissed'
                ? 'mdRequestDismissed'
                : 'mdRequestReplaced',
        ),
        t(request.scope === 'element' ? 'mdRequestElement' : request.scope === 'branch' ? 'mdRequestBranch' : 'mdRequestCase'),
        ...(request.by ? [t('mdAskedBy', { name: plain(request.by) })] : []),
      ];
      lines.push(`- **${plain(request.id)}** (${about.join(t('listSeparator'))}): ${request.nodes.map((id) => plain(identifier(id))).join(t('listSeparator'))}`);
    }
    lines.push('');
  }
  return `${lines.join('\n').trimEnd()}\n`;
}
