// Asking the user's own agent to review (milestone 5, step 2, DL16 of
// "Agents over MCP on the desktop" in ARCHITECTURE.md): which nodes a
// request covers, what it covers in words, and how far it has come. The page
// records the request, shows it in the Review tab and on the diagram, and
// hands it to the shell; an agent reads it with `review_request` when the
// user asks it to in its chat. Assurance Forge calls no AI itself (RA1).

import { findingOpen, isChallenge } from './challenges';
import type { OutlineDescription, OutlineRow, RequestKind, Review, ReviewAsk, ReviewAssessment, ReviewScope } from '../core/Core';
import type { MessageKey } from '../i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

type Row = Pick<OutlineRow, 'id' | 'level' | 'reference' | 'relation'>;

/**
 * Whether a branch takes in what a reference row lists: a second parent's
 * premise or context, which is part of the argument under it, but not a
 * challenger or a node joined by a neutral line, listed under what it
 * points at only so that its line has a row (#1291).
 */
const branchReference = (row: Row) => row.relation === 'supports' || row.relation === 'inContextOf';

/**
 * The nodes under `id`, as the Argument Navigator nests them, in its order:
 * the rows nested under the node's own row, and for a node listed there as a
 * reference to its own row elsewhere (SP8), that node and what is under it.
 * Each once, never `id` itself.
 */
export function nodesUnder(rows: readonly Row[], id: string): string[] {
  const own = new Map<string, number>();
  rows.forEach((row, index) => {
    if (!row.reference && !own.has(row.id)) own.set(row.id, index);
  });
  const found = new Set<string>();
  const visit = (node: string) => {
    const start = own.get(node);
    if (start === undefined) return;
    const level = rows[start]!.level;
    for (let index = start + 1; index < rows.length && rows[index]!.level > level; index += 1) {
      const row = rows[index]!;
      if (row.id === id || found.has(row.id)) continue;
      if (row.reference && !branchReference(row)) continue;
      found.add(row.id);
      if (row.reference) visit(row.id);
    }
  };
  visit(id);
  // In the navigator's order: by each node's own row.
  return [...found].sort((a, b) => (own.get(a) ?? Infinity) - (own.get(b) ?? Infinity));
}

/** Every node of the case, once, in the Argument Navigator's order. */
export function wholeCase(rows: readonly Row[]): string[] {
  return [...new Set(rows.filter((row) => !row.reference).map((row) => row.id))];
}

/** The nodes a request of `scope` about `id` covers, in the argument's order: the element chosen first. */
export function requestNodes(rows: readonly Row[], descriptions: readonly Described[], id: string, scope: ReviewScope): string[] {
  switch (scope) {
    case 'element':
      return [id];
    case 'branch':
      return withDescriptions([id, ...nodesUnder(rows, id)], descriptions);
    case 'case':
      return withDescriptions(wholeCase(rows), descriptions);
  }
}

type Described = Pick<OutlineDescription, 'id' | 'from'>;

/** `nodes`, each followed by the ACPs' descriptions on the lines that leave it: they have no row, and are reviewed with it (V14). One on several lines comes once, after the first. */
export function withDescriptions(nodes: readonly string[], descriptions: readonly Described[]): string[] {
  if (descriptions.length === 0) return [...nodes];
  const on = new Map<string, string[]>();
  for (const { id, from } of descriptions) for (const node of from) on.set(node, [...(on.get(node) ?? []), id]);
  return [...new Set(nodes.flatMap((node) => [node, ...(on.get(node) ?? [])]))];
}

/**
 * What a request covers, in words, as the Review tab names it: "Goal G2",
 * "Goal G2 and the 5 under it", or "the whole case". `node` is the element
 * chosen, as the interface names it.
 */
export function requestWhat(ask: Pick<ReviewAsk, 'scope' | 'nodes'>, node: string, t: T): string {
  switch (ask.scope) {
    case 'element':
      return node;
    case 'branch': {
      const count = ask.nodes.length - 1;
      return t('reviewRequestBranch', { node, count });
    }
    case 'case':
      return t('reviewRequestCase');
  }
}

/** How far a request has come: its nodes checked, of those that can be. */
export interface RequestProgress {
  /** The nodes of the request that can be reviewed, in its order. */
  nodes: string[];
  /** Those of them every pass of whose profile has filed since the request was made (RP2). */
  checked: Set<string>;
  /** Those with some passes filed, not all: being checked. */
  being: Set<string>;
  /** Every node that can be is checked. */
  done: boolean;
  /** The findings filed on its nodes since it was made, by anyone. */
  findings: number;
  /** Anything filed on its nodes since it was made: a finding, a mark, an assessment (D3) or a citation (MF18). */
  filed: boolean;
  /** When the latest of those was filed; null with none. */
  lastFiled: number | null;
  /**
   * For a challenge request (CR10 of the challenge round): the challenges
   * open on its nodes, whenever filed, which wait on the user; 0 for a
   * review request.
   */
  open: number;
  /** Its nodes with a guideline that could not be judged. */
  notJudged: number;
}

type Progressed = Pick<Review, 'findings' | 'marks' | 'requestNodes'> & Partial<Pick<Review, 'requests' | 'challenged' | 'assessments' | 'coverage'>>;

/** Where a node's check stands: every pass filed, some, or its passes not known yet. */
export type NodeCheck = 'checked' | 'being' | 'unknown';

/** A node's check, with the findings and marks that count towards it. */
export interface NodeChecked {
  check: NodeCheck;
  marks: Array<Review['marks'][number]>;
  findings: Array<Review['findings'][number]>;
  /** Its guidelines assessed one by one (D3), those that count. */
  assessments: ReviewAssessment[];
  /** The ids of those findings that count by being cited again since (MF18), or said since no longer to apply (#832), not by when they were filed. */
  cited: ReadonlySet<string>;
}

/** Whether a filing's guideline could not be judged on the node as it is. */
export const notJudgedNow = (each: ReviewAssessment): boolean => each.code === 'cannot_judge' && each.state.state === 'current';

/** A filing's state against the case as it is: a finding's or a mark's. */
type FiledState = Review['marks'][number]['state'];

/**
 * Whether a filing in `pass` counts towards its node's check, the node's
 * profile now having `passes` (null while they are not known): made under
 * that profile, so its role has not changed since, in a pass it still has.
 * A profile with no passes counts only a filing in none.
 */
function counts(state: FiledState, pass: string | null, passes: readonly string[] | null): boolean {
  if (state.state === 'orphaned') return false;
  if (state.state === 'stale' && state.changes.some((change) => change.change === 'role' || change.change === 'pass')) return false;
  if (passes === null) return true;
  return passes.length === 0 ? pass === null : pass !== null && passes.includes(pass);
}

/**
 * Each node's check (RP2 of docs/roadmap/review-progress.md, as #850 reads
 * it), for the nodes with a filing that counts: a node is checked when every
 * pass of its profile now has filed since the node was last asked for in a
 * review request, or since the review began if it never was; a request the
 * user cancelled (withdrawn) does not count as asking, since a cancel means
 * stop, not start over, whether or not an agent had picked it up; filed by
 * anyone: a finding in the pass, a citation of an earlier finding in it
 * (MF18), the pass marked as having found nothing, or every guideline of it
 * assessed one by one (D3 of the SCCG 0.12 plan; a cannot_judge too, so a
 * pass that could not be judged whole does not hold its request open). A filing made under
 * the node's earlier role, or in a pass its profile no longer has, does not
 * count. A node with no profile (a neutral node, or one no longer in the
 * case) is left out. A profile's passes are those the core gives with the
 * active request (`requestNodes`), else `passesOf`'s, from the SCCG
 * catalogue; while neither has them, the node's check is `unknown`.
 *
 * The one rule "checked" means: in the request strip, the status bar, the
 * diagram and the Review tab's Checked filter. `asked` adds requests the
 * review does not yet hold.
 */
export function nodeChecks(
  review: Progressed | null,
  passesOf: (profile: string) => readonly string[] | null,
  asked: ReadonlyArray<Pick<ReviewAsk, 'nodes' | 'at'>> = [],
): Map<string, NodeChecked> {
  // When each node was last asked for.
  const since = new Map<string, number>();
  // A challenge request asks for a challenge, not a review: it starts no
  // node's review again (CR3 of the challenge round).
  const notCancelled = (review?.requests ?? []).filter((request) => request.status.status !== 'withdrawn' && request.kind !== 'challenge');
  for (const request of [...notCancelled, ...asked]) {
    for (const node of request.nodes) since.set(node, Math.max(since.get(node) ?? request.at, request.at));
  }
  const requested = new Map((review?.requestNodes ?? []).map((node) => [node.id, node]));
  const known = new Map((review?.requestNodes ?? []).flatMap((node) => (node.profile === null ? [] : [[node.profile, node.passes] as const])));
  // Each node's profile now: the core's for a requested node, else as its filings say it.
  const profiles = new Map<string, string | null>();
  for (const filing of [...(review?.marks ?? []), ...(review?.findings ?? []), ...(review?.assessments ?? [])]) {
    if (!profiles.has(filing.node.id)) profiles.set(filing.node.id, requested.get(filing.node.id)?.profile ?? filing.profile);
  }
  const passesOfNode = (node: string): readonly string[] | null => {
    const profile = profiles.get(node) ?? null;
    return profile === null ? null : (known.get(profile) ?? passesOf(profile));
  };
  const filedOn = new Map<string, { passes: Set<string | null>; marks: NodeChecked['marks']; findings: NodeChecked['findings']; assessments: ReviewAssessment[]; cited: Set<string> }>();
  const filed = (node: string, state: FiledState, pass: string | null, at: number, whole = true) => {
    if ((profiles.get(node) ?? null) === null || at < (since.get(node) ?? -Infinity) || !counts(state, pass, passesOfNode(node))) return null;
    let these = filedOn.get(node);
    if (!these) filedOn.set(node, (these = { passes: new Set(), marks: [], findings: [], assessments: [], cited: new Set() }));
    if (whole) these.passes.add(pass);
    return these;
  };
  for (const mark of review?.marks ?? []) filed(mark.node.id, mark.state, mark.pass, mark.at)?.marks.push(mark);
  for (const assessment of review?.assessments ?? []) filed(assessment.node.id, assessment.state, assessment.pass, assessment.at, false)?.assessments.push(assessment);
  // A pass assessed one guideline at a time has filed once each is.
  for (const { node, passes } of review?.coverage ?? []) {
    const these = filedOn.get(node);
    if (!these || these.assessments.length === 0) continue;
    // A guideline with an open challenge is not assessed while it is open.
    const doubted = new Set((review?.findings ?? []).filter((each) => each.node.id === node && each.doubt && findingOpen(each)).flatMap((each) => each.guidelines));
    for (const { pass, guidelines } of passes) {
      const assessed = new Set(these.assessments.filter((each) => each.pass === pass).map((each) => each.guideline));
      if (guidelines.every((each) => assessed.has(each.guideline) || doubted.has(each.guideline))) these.passes.add(pass);
    }
  }
  for (const finding of review?.findings ?? []) {
    // Withdrawn by its reviewer, it was filed by mistake (#997).
    if (finding.status.status === 'withdrawn') continue;
    // Filed since, or cited since as still applying (MF18), or said since
    // no longer to apply (#832): the pass looked at it.
    const said = finding.stillApplies ?? finding.noLongerApplies;
    const asFiled = filed(finding.node.id, finding.state, finding.pass, finding.filedAt);
    const asCited = asFiled || !said ? null : filed(finding.node.id, finding.state, finding.pass, said.at);
    (asFiled ?? asCited)?.findings.push(finding);
    asCited?.cited.add(finding.id);
  }
  const checks = new Map<string, NodeChecked>();
  for (const [node, { passes: these, marks, findings, assessments, cited }] of filedOn) {
    const passes = passesOfNode(node);
    checks.set(node, { check: passes === null ? 'unknown' : passes.every((pass) => these.has(pass)) ? 'checked' : 'being', marks, findings, assessments, cited });
  }
  return checks;
}

/**
 * How far `ask` has come: of its nodes with a profile, those checked and
 * those being checked, by `nodeChecks`; and what was filed on them since it
 * was made. The passes come from the core with the review (`requestNodes`):
 * until it has said them, a node is not counted.
 */
export function requestProgress(ask: Pick<ReviewAsk, 'nodes' | 'at'>, review: Progressed | null, kind: RequestKind = 'review'): RequestProgress {
  if (kind === 'challenge') return challengeProgress(ask, review);
  // Only a node with a profile is reviewed.
  const passes = new Map((review?.requestNodes ?? []).filter((node) => node.profile !== null).map((node) => [node.id, node]));
  let findings = 0;
  let lastFiled: number | null = null;
  const filed = (node: string, at: number) => {
    if (at < ask.at || !passes.has(node)) return;
    lastFiled = Math.max(lastFiled ?? at, at);
  };
  for (const mark of review?.marks ?? []) filed(mark.node.id, mark.at);
  for (const assessment of review?.assessments ?? []) filed(assessment.node.id, assessment.at);
  for (const finding of review?.findings ?? []) {
    if (finding.status.status === 'withdrawn') continue;
    if (finding.filedAt >= ask.at && passes.has(finding.node.id)) findings += 1;
    filed(finding.node.id, finding.filedAt);
    if (finding.stillApplies) filed(finding.node.id, finding.stillApplies.at);
    if (finding.noLongerApplies) filed(finding.node.id, finding.noLongerApplies.at);
  }
  const nodes = ask.nodes.filter((node) => passes.has(node));
  // The core said each node's passes: none is unknown.
  const checks = nodeChecks(review, () => null, [ask]);
  const checked = new Set(nodes.filter((node) => checks.get(node)?.check === 'checked'));
  const being = new Set(nodes.filter((node) => checks.get(node)?.check === 'being'));
  return {
    nodes,
    checked,
    being,
    done: nodes.length > 0 && checked.size === nodes.length,
    findings,
    filed: lastFiled !== null,
    lastFiled,
    open: 0,
    notJudged: nodes.filter((node) => checks.get(node)?.assessments.some(notJudgedNow)).length,
  };
}

/**
 * How far the challenge request `ask` has come (CR6, CR10 of the challenge
 * round): of its nodes that can be challenged (a profile with SU.1, as the
 * core says with `requestNodes[].challenged`), those challenged, by a
 * challenge filed or cited since or marked as challenged with nothing
 * found; what was filed on them since; and the challenges open on them.
 * A node is challenged or not: none is being checked.
 */
function challengeProgress(ask: Pick<ReviewAsk, 'nodes' | 'at'>, review: Progressed | null): RequestProgress {
  const said = new Map((review?.requestNodes ?? []).filter((node) => node.challenged !== undefined).map((node) => [node.id, node.challenged === true]));
  const nodes = ask.nodes.filter((node) => said.has(node));
  const of = new Set(nodes);
  let findings = 0;
  let lastFiled: number | null = null;
  const filed = (node: string, at: number) => {
    if (at < ask.at || !of.has(node)) return;
    lastFiled = Math.max(lastFiled ?? at, at);
  };
  for (const mark of review?.challenged ?? []) filed(mark.node.id, mark.at);
  let open = 0;
  for (const finding of review?.findings ?? []) {
    if (!isChallenge(finding) || !of.has(finding.node.id)) continue;
    if (findingOpen(finding) && finding.state.state !== 'orphaned') open += 1;
    if (finding.status.status === 'withdrawn') continue;
    if (finding.filedAt >= ask.at) findings += 1;
    filed(finding.node.id, finding.filedAt);
    if (finding.stillApplies) filed(finding.node.id, finding.stillApplies.at);
    if (finding.noLongerApplies) filed(finding.node.id, finding.noLongerApplies.at);
  }
  const checked = new Set(nodes.filter((node) => said.get(node) === true));
  return {
    nodes,
    checked,
    being: new Set(),
    done: nodes.length > 0 && checked.size === nodes.length,
    findings,
    filed: lastFiled !== null,
    lastFiled,
    open,
    notJudged: 0,
  };
}

/** How the link to the user's agents stands, as the page knows it: never guessed. */
export interface AgentsLinkState {
  /** Agents (MCP) is on. */
  on: boolean;
  /** The link listens. */
  listening: boolean;
  /** In the browser, the pairing with af-mcp; null in the desktop, which has none. */
  pairing: { state: string } | null;
  /** In the browser, whether the pairing was connected since agents were turned on. */
  paired: boolean;
  /**
   * What agents did on the request, as the core measured it from the calls
   * it answered (step 2): when one picked it up and last called for it, by
   * the shell's clock; null before one did.
   */
  activity: RequestActivity | null;
}

/** When agents picked a request up and last called for it, as the core measured it (`ReviewActivity`). */
export interface RequestActivity {
  pickedUp: number;
  last: number;
}

/**
 * What the core says agents did on `ask` (step 2 of
 * docs/roadmap/review-progress.md), if it is said of `ask`: the core's
 * activity names the request it is of by its id and when it was asked, in
 * whole milliseconds, as the shell was told it. One of another request,
 * or of an earlier request of the same id that a report opened in place
 * of the review brought back, is not this one's.
 */
export function activityOf<A extends RequestActivity & { request: string; asked: number }>(ask: Pick<ReviewAsk, 'id' | 'at'>, activity: A | null | undefined): A | null {
  return activity && activity.request === ask.id && activity.asked === Math.trunc(Math.max(ask.at, 0)) ? activity : null;
}

/**
 * A review request's state (RP1, RP3 of docs/roadmap/review-progress.md),
 * derived from the review and the agent calls the page hears, never set:
 * waiting for the agent, in progress, the agent quiet, the agents off or
 * not reachable, or done. A cancelled request is no longer active, and has
 * none.
 */
export type RequestState =
  | { state: 'waiting' }
  | { state: 'working' }
  | { state: 'quiet'; minutes: number }
  | { state: 'off' }
  | { state: 'unreachable' }
  | { state: 'unpaired' }
  | { state: 'done' };

/** How long after the last call a request in progress counts as quiet: as an agent counts as connected (DL10). */
export const QUIET_AFTER = 2 * 60 * 1000;

/**
 * The state of `ask`, `progress` being how far it has come, at `now`. Done
 * once every node is checked. Otherwise, the link off, not listening or not
 * paired is said first, as it is known. It is picked up once an agent
 * called for it, as the core measured (`link.activity`), or anything was
 * filed on its nodes, since it was made; quiet once the last of those is
 * more than {@link QUIET_AFTER} ago. A call for something else is not
 * activity on it.
 */
export function requestState(ask: Pick<ReviewAsk, 'at'>, progress: RequestProgress, link: AgentsLinkState, now: number): RequestState {
  if (progress.done) return { state: 'done' };
  if (!link.on) return { state: 'off' };
  if (link.pairing) {
    // The browser dials af-mcp until an agent is given the code: waiting
    // until it was paired once; lost when it dials again, or is refused.
    const state = link.pairing.state;
    if (state === 'refused' || state === 'differs' || state === 'blocked' || ((state === 'dialing' || state === 'unanswered') && link.paired)) return { state: 'unpaired' };
  } else if (!link.listening) return { state: 'unreachable' };
  const since = [...(link.activity ? [link.activity.last] : []), ...(progress.lastFiled === null ? [] : [progress.lastFiled])].filter((at) => at >= ask.at);
  if (since.length === 0) return { state: 'waiting' };
  const last = Math.max(...since);
  if (now - last > QUIET_AFTER) return { state: 'quiet', minutes: Math.floor((now - last) / 60_000) };
  return { state: 'working' };
}

/** Whether something of `ask` has been picked up, `activity` being what agents did on it: Cancel review then asks first (RP5). */
export function pickedUp(ask: Pick<ReviewAsk, 'at'>, progress: RequestProgress, activity: RequestActivity | null): boolean {
  return progress.filed || (activity !== null && activity.last >= ask.at);
}

/**
 * The node the strip says is being checked ("Checking G5"): the request's
 * node an agent last read a packet of or filed on, as the core measured it,
 * while the request is worked on or quiet and that node is not checked yet.
 * Null otherwise: before a packet was read, once the node is checked, and
 * while the request waits, is done, or cannot be reached.
 */
export function checkingNode(state: RequestState | null, progress: RequestProgress | null, node: string | null | undefined): string | null {
  if (!node || !progress || (state?.state !== 'working' && state?.state !== 'quiet')) return null;
  return progress.nodes.includes(node) && !progress.checked.has(node) ? node : null;
}

/** After how many quiet minutes an agent is no longer taken to be on the nodes it was given. */
export const GONE_AFTER = 15;

/**
 * The nodes the diagram marks as being checked (#2040): those with some
 * passes filed, and those an agent is on, as the core says it (`nodes`,
 * whose packets it was given), from the moment it is and before anything is
 * filed; not once checked. An agent's are said while the request is worked
 * on or quiet, as the strip's "Checking G5" is (`checkingNode`): one that
 * reads several nodes may file nothing for minutes. After
 * {@link GONE_AFTER} quiet minutes they are not: the desktop does not hear
 * every session end. A challenge's nodes are challenged or not, none being so.
 */
export function beingChecked(state: RequestState | null, progress: RequestProgress, kind: RequestKind, nodes: readonly string[]): Set<string> {
  const worked = state?.state === 'working' || (state?.state === 'quiet' && state.minutes < GONE_AFTER);
  if (kind === 'challenge' || !worked) return progress.being;
  const on = new Set(nodes);
  return new Set(progress.nodes.filter((node) => progress.being.has(node) || (on.has(node) && !progress.checked.has(node))));
}

/** Whether the per-filing notices are held (RP11): while a request waits or is worked on. */
export function holdsNotices(state: RequestState | null): boolean {
  return state?.state === 'waiting' || state?.state === 'working';
}
