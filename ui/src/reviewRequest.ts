// Asking the user's own agent to review (milestone 5, step 2, DL16 of
// "Agents over MCP on the desktop" in ARCHITECTURE.md): which nodes a
// request covers, what it covers in words, and how far it has come. The page
// records the request, shows it in the Review tab and on the diagram, and
// hands it to the shell; an agent reads it with `review_request` when the
// user asks it to in its chat. Assurance Forge calls no AI itself (RA1).

import type { OutlineRow, Review, ReviewAsk, ReviewScope } from './core/Core';
import type { MessageKey } from './i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

type Row = Pick<OutlineRow, 'id' | 'level' | 'reference'>;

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
export function requestNodes(rows: readonly Row[], id: string, scope: ReviewScope): string[] {
  switch (scope) {
    case 'element':
      return [id];
    case 'branch':
      return [id, ...nodesUnder(rows, id)];
    case 'case':
      return wholeCase(rows);
  }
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
  /** Anything filed on its nodes since it was made: a finding, a mark or a citation (MF18). */
  filed: boolean;
  /** When the latest of those was filed; null with none. */
  lastFiled: number | null;
}

type Progressed = Pick<Review, 'findings' | 'marks' | 'requestNodes'>;

/**
 * Whether a node is checked (RP2 of docs/roadmap/review-progress.md), its
 * profile having `passes` and `filed` being the passes filed on it (null
 * for a profile with none): every pass has filed, or, for a profile with
 * no passes, anything has. The one rule "checked" means, in the request
 * strip, the status bar, the diagram and the Review tab's Checked filter.
 */
export function allPassesFiled(passes: readonly string[], filed: ReadonlySet<string | null> | undefined): boolean {
  if (!filed || filed.size === 0) return false;
  return passes.every((pass) => filed.has(pass));
}

/**
 * How far `ask` has come (RP2 of docs/roadmap/review-progress.md): a node
 * is checked once every pass of its profile has filed since the request
 * was made, by anyone: a finding in the pass, a citation of an earlier
 * finding in it (MF18), or the pass marked as having found nothing. A
 * profile with no passes is checked at its first finding or mark. A node
 * with no profile (a neutral node, or one no longer in the case) is left
 * out, since no packet is of it. The passes come from the core with the
 * review (`requestNodes`): until it has said them, a node is not counted.
 */
export function requestProgress(ask: Pick<ReviewAsk, 'nodes' | 'at'>, review: Progressed | null): RequestProgress {
  // Only a node with a profile is reviewed.
  const passes = new Map((review?.requestNodes ?? []).filter((node) => node.profile !== null).map((node) => [node.id, node]));
  // The passes filed on each node since the request: null for a profile with none.
  const filedOn = new Map<string, Set<string | null>>();
  let findings = 0;
  let lastFiled: number | null = null;
  const filed = (node: string, pass: string | null, at: number) => {
    if (at < ask.at || !passes.has(node)) return;
    let set = filedOn.get(node);
    if (!set) filedOn.set(node, (set = new Set()));
    set.add(pass);
    lastFiled = Math.max(lastFiled ?? at, at);
  };
  for (const mark of review?.marks ?? []) filed(mark.node.id, mark.pass, mark.at);
  for (const finding of review?.findings ?? []) {
    if (finding.filedAt >= ask.at && passes.has(finding.node.id)) findings += 1;
    filed(finding.node.id, finding.pass, finding.filedAt);
    if (finding.stillApplies) filed(finding.node.id, finding.pass, finding.stillApplies.at);
  }
  const nodes = ask.nodes.filter((node) => passes.has(node));
  const checked = new Set<string>();
  const being = new Set<string>();
  for (const node of nodes) {
    const these = filedOn.get(node);
    if (!these) continue;
    if (allPassesFiled(passes.get(node)!.passes, these)) checked.add(node);
    else being.add(node);
  }
  return {
    nodes,
    checked,
    being,
    done: nodes.length > 0 && checked.size === nodes.length,
    findings,
    filed: lastFiled !== null,
    lastFiled,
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
  /** When each agent call the page heard was made, by the shell's clock. */
  calls: readonly number[];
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
 * called, or anything was filed on its nodes, since it was made; quiet
 * once the last of those is more than {@link QUIET_AFTER} ago.
 */
export function requestState(ask: Pick<ReviewAsk, 'at'>, progress: RequestProgress, link: AgentsLinkState, now: number): RequestState {
  if (progress.done) return { state: 'done' };
  if (!link.on) return { state: 'off' };
  if (link.pairing) {
    // The browser dials af-mcp until an agent is given the code: waiting
    // until it was paired once; lost when it dials again, or is refused.
    const state = link.pairing.state;
    if (state === 'refused' || state === 'blocked' || (state === 'dialing' && link.paired)) return { state: 'unpaired' };
  } else if (!link.listening) return { state: 'unreachable' };
  const since = [...link.calls, ...(progress.lastFiled === null ? [] : [progress.lastFiled])].filter((at) => at >= ask.at);
  if (since.length === 0) return { state: 'waiting' };
  const last = Math.max(...since);
  if (now - last > QUIET_AFTER) return { state: 'quiet', minutes: Math.floor((now - last) / 60_000) };
  return { state: 'working' };
}

/** Whether something of `ask` has been picked up: Cancel review then asks first (RP5). */
export function pickedUp(ask: Pick<ReviewAsk, 'at'>, progress: RequestProgress, calls: readonly number[]): boolean {
  return progress.filed || calls.some((at) => at >= ask.at);
}

/** Whether the per-filing notices are held (RP11): while a request waits or is worked on. */
export function holdsNotices(state: RequestState | null): boolean {
  return state?.state === 'waiting' || state?.state === 'working';
}
