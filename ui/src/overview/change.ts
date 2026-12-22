// What a change to the product affects, as the overview shows it (#1489):
// read from the core's `ChangeImpact`, which compares and follows the
// argument. A derived view: nothing here is kept, and no rule about the
// argument is made here.

import { edgeKey, type ChangeMark, type ChangeMarks } from '../canvas/draw';
import type { ChangeImpact, ChangeInput, ChangeReport } from '../core/Core';

/** Something the change file or a report names, once for all the reports that cover it. */
export type Thing = Pick<ChangeInput, 'key' | 'name' | 'nameLanguage' | 'examined' | 'now' | 'note' | 'compared'>;

const ORDER = ['changed', 'notKnown', 'same'] as const;

/** What the reports cover, each once: what changed first, then what is not known. */
export function thingsOf(impact: ChangeImpact): Thing[] {
  const things = new Map<string, Thing>();
  for (const input of impact.reports.flatMap((report) => report.inputs)) {
    // One without a key is told from another by its name alone.
    const id = input.key === null ? `name ${input.name ?? ''}` : `key ${input.key}`;
    const held = things.get(id);
    if (!held) {
      things.set(id, { ...input, examined: [...input.examined] });
      continue;
    }
    held.examined = [...new Set([...held.examined, ...input.examined])];
    if (ORDER.indexOf(input.compared) < ORDER.indexOf(held.compared)) held.compared = input.compared;
  }
  return [...things.values()].sort((a, b) => ORDER.indexOf(a.compared) - ORDER.indexOf(b.compared));
}

/** The versions examined that the change leaves behind; all of them where nothing changed. */
export const before = ({ compared, examined, now }: Pick<Thing, 'compared' | 'examined' | 'now'>) =>
  compared === 'changed' ? examined.filter((version) => version !== now) : examined;

export const reportsOf = (impact: ChangeImpact, state: ChangeReport['state']) => impact.reports.filter((report) => report.state === state);

/** How much nothing is known about: the reports, and the elements that cite none or rest on another file. */
export const unknownOf = (impact: ChangeImpact) => ({
  reports: reportsOf(impact, 'notKnown').length,
  others: impact.noReport.length + impact.elsewhere.length,
});

/** How each node and line is marked. A node that is several of these is the first of them: again, resting on it, not known. */
export function marksOfChange(impact: ChangeImpact): ChangeMarks {
  const nodes = new Map<string, ChangeMark>();
  const lines = new Set<string>();
  const mark = (ids: readonly string[], as: ChangeMark) => {
    for (const id of ids) if (!nodes.has(id)) nodes.set(id, as);
  };
  const again = reportsOf(impact, 'lookAgain');
  for (const report of again) mark([...report.evidence, ...report.repeats], 'again');
  for (const report of again) {
    mark(report.rests, 'rests');
    for (const line of report.lines) lines.add(edgeKey(line));
  }
  for (const report of reportsOf(impact, 'notKnown')) mark([...report.evidence, ...report.repeats], 'unknown');
  mark(impact.noReport, 'unknown');
  mark(impact.elsewhere, 'unknown');
  return { nodes, lines };
}

/** What the report is cited for: the other end of each line at its evidence. */
export function citedFor(report: ChangeReport): string[] {
  const evidence = new Set([...report.evidence, ...report.repeats]);
  return [
    ...new Set(
      report.lines.flatMap(({ from, to }) => (evidence.has(to) && !evidence.has(from) ? [from] : evidence.has(from) && !evidence.has(to) ? [to] : [])),
    ),
  ];
}

export interface ChangeCounts {
  again: number;
  rests: number;
  unknown: number;
}

/** How many of the nodes `ids` have each mark. */
export function changeCounts(marks: ChangeMarks, ids: Iterable<string>): ChangeCounts {
  const counts = { again: 0, rests: 0, unknown: 0 };
  for (const id of ids) {
    const mark = marks.nodes.get(id);
    if (mark) counts[mark] += 1;
  }
  return counts;
}
