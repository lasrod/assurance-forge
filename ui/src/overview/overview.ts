// The Assurance Overview's lists (#1488), read from the core's figures and
// the outline. A derived view: nothing here is kept, no rule about the
// argument is made here, and nothing adds up to a figure for the whole.

import type { Overview, OverviewCounts, OverviewElement, OutlineDescription, OutlineRow } from '../core/Core';
import { requestNodes } from '../review/reviewRequest';

/** What an element is listed for, in the order it is listed. */
export const TO_RESOLVE = ['error', 'warning', 'finding', 'unanswered'] as const;
export const NOT_FINISHED = ['undeveloped', 'byContract', 'noSupport', 'uninstantiated', 'noText', 'noLocation'] as const;
/** What a review left open: not the argument's fault, but the data it had. */
export const NOT_JUDGED = ['notJudged'] as const;
export type Concern = (typeof TO_RESOLVE)[number] | (typeof NOT_FINISHED)[number] | (typeof NOT_JUDGED)[number];

/** What a list says of an element. */
export type Named = Pick<OutlineRow, 'id' | 'identifier' | 'name' | 'nameLanguage' | 'statement' | 'statementLanguage'>;

export interface Item {
  concern: Concern;
  row: Named;
}

/** The most nodes a picture shows: with more, its identifiers are too small to read. */
export const PICTURE_MOST = 60;
/** The most nodes the whole case has to be shown as pictures, not as a table. */
export const PICTURES_MOST = 150;

export const NO_COUNTS: OverviewCounts = {
  elements: 0,
  reviewed: 0,
  partly: 0,
  never: 0,
  notJudged: 0,
  changed: 0,
  errors: 0,
  warnings: 0,
  findings: 0,
  unanswered: 0,
  gaps: 0,
  incomplete: 0,
};

/** Every concern of an element. */
export function concerns(element: OverviewElement): Concern[] {
  return [
    ...(element.errors > 0 ? (['error'] as const) : []),
    ...(element.warnings > 0 ? (['warning'] as const) : []),
    ...(element.findings > 0 ? (['finding'] as const) : []),
    ...(element.unanswered ? (['unanswered'] as const) : []),
    ...(element.gap ? [element.gap] : []),
    ...element.incomplete,
    ...(element.notJudged ? NOT_JUDGED : []),
  ];
}

/** The first `most` of a list, in its order: of each concern in it at least one, so that a short list hides no kind. */
export function firstOf(items: readonly Item[], most: number): Item[] {
  if (items.length <= most) return [...items];
  const kinds = [...new Set(items.map((item) => item.concern))];
  const lists = kinds.map((kind) => items.filter((item) => item.concern === kind));
  const taken = lists.map(() => 0);
  let left = most;
  for (let at = 0; at < lists.length && left > 0; at += 1, left -= 1) taken[at] = 1;
  for (let at = 0; at < lists.length; at += 1) {
    const more = Math.min(left, taken[at]! > 0 ? lists[at]!.length - 1 : 0);
    taken[at]! += more;
    left -= more;
  }
  return lists.flatMap((list, at) => list.slice(0, taken[at]));
}

/** How many there are to resolve: problems, findings and challenges, not elements. */
export const toResolve = (counts: OverviewCounts) => counts.errors + counts.warnings + counts.findings + counts.unanswered;

/** The figures of some elements together, as the core adds a module's. */
export function countsOf(elements: Iterable<OverviewElement>): OverviewCounts {
  const counts = { ...NO_COUNTS };
  for (const element of elements) {
    counts.errors += element.errors;
    counts.warnings += element.warnings;
    counts.findings += element.findings;
    counts.unanswered += element.unanswered ? 1 : 0;
    counts.gaps += element.gap ? 1 : 0;
    counts.incomplete += element.incomplete.length > 0 ? 1 : 0;
    counts.changed += element.changed ? 1 : 0;
    if (element.review === null) continue;
    counts.elements += 1;
    counts[element.review] += 1;
  }
  return counts;
}

/** A claim of the table: a Goal, with what is under it in its module. */
export interface Claim {
  row: OutlineRow;
  nodes: string[];
  counts: OverviewCounts;
}

/** The overview with what its lists and table are read from. */
export class Case {
  readonly rows: ReadonlyMap<string, OutlineRow>;
  readonly elements: ReadonlyMap<string, OverviewElement>;
  /** What each element is called: its row, or an ACP's description, which has none. */
  readonly names: ReadonlyMap<string, Named>;
  private readonly parents = new Map<string, string>();
  private readonly order = new Map<string, number>();
  private readonly claims = new Map<string, Claim>();

  constructor(
    readonly overview: Overview,
    private readonly outline: readonly OutlineRow[],
    private readonly descriptions: readonly OutlineDescription[] = [],
  ) {
    this.elements = new Map(overview.elements.map((element) => [element.id, element]));
    // Of both: the outline may be a revision ahead of the figures.
    this.rows = new Map(outline.filter((row) => !row.reference && this.elements.has(row.id)).map((row) => [row.id, row]));
    const above: string[] = [];
    for (const row of outline) {
      above.length = row.level - 1;
      const parent = above[row.level - 2];
      if (!row.reference) {
        if (parent !== undefined) this.parents.set(row.id, parent);
        this.order.set(row.id, this.order.size);
      }
      above[row.level - 1] = row.id;
    }
    // A description comes after the first node a line of it leaves.
    const described = descriptions.filter((each) => this.elements.has(each.id));
    this.names = new Map<string, Named>([...this.rows, ...described.map((each) => [each.id, each] as const)]);
    for (const each of described) this.order.set(each.id, Math.min(...each.from.map((node) => this.order.get(node) ?? outline.length)) + 0.5);
  }

  /** The case is small enough to show as pictures. */
  get pictured(): boolean {
    return this.overview.elements.length <= PICTURES_MOST && this.overview.modules.every((module) => this.nodesOf(module.id).length <= PICTURE_MOST);
  }

  nodesOf(module: string): string[] {
    return this.overview.elements.filter((element) => element.module === module).map((element) => element.id);
  }

  /** The elements with one of `which`, one item for each concern, in that order and then the argument's. */
  items(which: readonly Concern[]): Item[] {
    const rank = (item: Item) => which.indexOf(item.concern) * (this.order.size + 1) + (this.order.get(item.row.id) ?? this.order.size);
    return this.overview.elements
      .flatMap((element) => {
        const row = this.names.get(element.id);
        return row
          ? concerns(element)
              .filter((concern) => which.includes(concern))
              .map((concern) => ({ concern, row }))
          : [];
      })
      .sort((a, b) => rank(a) - rank(b));
  }

  claim(id: string): Claim {
    const kept = this.claims.get(id);
    if (kept) return kept;
    const module = this.elements.get(id)?.module;
    const nodes = requestNodes(this.outline, this.descriptions, id, 'branch').filter((node) => this.names.has(node) && this.elements.get(node)?.module === module);
    const claim = { row: this.rows.get(id)!, nodes, counts: countsOf(nodes.map((node) => this.elements.get(node)!)) };
    this.claims.set(id, claim);
    return claim;
  }

  /** The Goals nearest under the node `id` in its module; an away goal is developed elsewhere. */
  claimsUnder(id: string): Claim[] {
    const module = this.elements.get(id)?.module;
    return this.goals((row) => this.elements.get(row.id)?.module === module && this.goalAbove(row.id) === id);
  }

  /** The top Goals of the module `id`; the claims under its only one, whose figures are the module's. */
  claimsOf(module: string): Claim[] {
    const tops = this.goals((row) => {
      if (this.elements.get(row.id)?.module !== module) return false;
      const above = this.goalAbove(row.id);
      return above === null || this.elements.get(above)?.module !== module;
    });
    const only = tops.length === 1 ? this.claimsUnder(tops[0]!.row.id) : [];
    return only.length > 0 ? only : tops;
  }

  /**
   * Where a review goes on: the first claim, in the argument's order, with
   * an element never reviewed under it; of one with more than a picture
   * shows, or reviewed itself, the first claim under it in turn. Null when every element has
   * been reviewed, or none of them is under a claim.
   */
  next(): Claim | null {
    let from = this.goals((row) => this.goalAbove(row.id) === null || !this.sameModule(row.id, this.goalAbove(row.id)));
    let found: Claim | null = null;
    for (;;) {
      const claim = from.find((each) => each.counts.never > 0 && each !== found);
      if (!claim) return found;
      found = claim;
      if (claim.nodes.length <= PICTURE_MOST && this.elements.get(claim.row.id)?.review !== 'reviewed') return found;
      from = this.claimsUnder(claim.row.id);
    }
  }

  private sameModule(a: string, b: string | null): boolean {
    return b !== null && this.elements.get(a)?.module === this.elements.get(b)?.module;
  }

  private goals(which: (row: OutlineRow) => boolean): Claim[] {
    return [...this.rows.values()].filter((row) => row.kind === 'goal' && row.away === null && which(row)).map((row) => this.claim(row.id));
  }

  private goalAbove(id: string): string | null {
    for (let at = this.parents.get(id); at !== undefined; at = this.parents.get(at)) if (this.rows.get(at)?.kind === 'goal') return at;
    return null;
  }
}
