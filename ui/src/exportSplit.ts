// The split of File ▸ Export ▸ Diagram as SVG… (X2, DX7 to DX9 of
// docs/roadmap/diagram-export.md): the nodes where the user cuts the
// diagram shown, each heading a fragment of its own with a name, kept per
// user and per case in this browser's storage, as the panel layout is,
// never in the file (DX8, #454). A cut whose node is gone is dropped, and
// the dialog says so.

import type { Diagram, ExportSplit, OutlineRow } from './core/Core';

/** A cut as it is kept: the node, and the name the user gave its fragment, or null for the default. */
export interface KeptCut {
  node: string;
  name: string | null;
}

/** The split of one diagram as it is kept: whether it is on, the first fragment's own name, and the cuts in order. */
export interface KeptSplit {
  on: boolean;
  first: string | null;
  cuts: KeptCut[];
}

export const NO_SPLIT: KeptSplit = { on: false, first: null, cuts: [] };

const KEY = 'assurance-forge.export-split.v1';
/** How many cases are kept: the latest used. */
export const KEPT_CASES = 50;

/** Every case's splits, by case, then by diagram: what is kept. */
interface Kept {
  [caseKey: string]: { used: number; views: Record<string, KeptSplit> };
}

/**
 * What names a case to the storage: its file's name and the SACM id of
 * its assurance case package, so two files of the same name are told
 * apart, and a file opened again finds its cuts.
 */
export function caseKey(fileName: string, casePackage: string | null): string {
  return JSON.stringify([fileName, casePackage ?? '']);
}

/** What names the diagram shown: the argument package's id, or '' for the whole case. */
export function viewKey(pkg: string | null): string {
  return pkg ?? '';
}

/** A stored split, checked: what is not a split is none. */
export function readSplit(value: unknown): KeptSplit {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return NO_SPLIT;
  const stored = value as { on?: unknown; first?: unknown; cuts?: unknown };
  const cuts = Array.isArray(stored.cuts)
    ? stored.cuts.flatMap((cut: unknown): KeptCut[] => {
        if (!cut || typeof cut !== 'object') return [];
        const { node, name } = cut as { node?: unknown; name?: unknown };
        if (typeof node !== 'string' || node === '') return [];
        return [{ node, name: typeof name === 'string' && name.trim() !== '' ? name : null }];
      })
    : [];
  const unique = cuts.filter((cut, index) => cuts.findIndex((other) => other.node === cut.node) === index);
  return {
    on: stored.on === true,
    first: typeof stored.first === 'string' && stored.first.trim() !== '' ? stored.first : null,
    cuts: unique,
  };
}

function readKept(): Kept {
  try {
    const stored = localStorage.getItem(KEY);
    const value: unknown = stored === null ? null : JSON.parse(stored);
    return value && typeof value === 'object' && !Array.isArray(value) ? (value as Kept) : {};
  } catch {
    // No storage, or something unreadable in it: nothing kept.
    return {};
  }
}

/** The split kept for the diagram `view` of the case `key`, or none. */
export function loadSplit(key: string, view: string): KeptSplit {
  return readSplit(readKept()[key]?.views?.[view]);
}

/** Keeps `split` for the diagram `view` of the case `key`, used at `now`; only the latest {@link KEPT_CASES} cases stay. */
export function saveSplit(key: string, view: string, split: KeptSplit, now = Date.now()) {
  const kept = readKept();
  const views = kept[key]?.views && typeof kept[key].views === 'object' ? kept[key].views : {};
  kept[key] = { used: now, views: { ...views, [view]: split } };
  const latest = Object.entries(kept)
    .sort(([, a], [, b]) => (Number(b?.used) || 0) - (Number(a?.used) || 0))
    .slice(0, KEPT_CASES);
  try {
    localStorage.setItem(KEY, JSON.stringify(Object.fromEntries(latest)));
  } catch {
    // Storage is a convenience.
  }
}

/** A node the diagram may be cut at, as the dialog lists it. */
export interface Candidate {
  id: string;
  identifier: string;
  name: string;
}

/**
 * The nodes the diagram may be cut at (DX7): goals and strategies, not away
 * elements, that another node of the diagram supports; in the argument's
 * order, as the Argument Navigator lists it, then the diagram's. The core
 * refuses any other (AF-EXPORT-009).
 */
export function candidates(diagram: Diagram, outline: readonly OutlineRow[]): Candidate[] {
  const present = new Set(diagram.nodes.map((node) => node.id));
  const supported = new Set(
    diagram.edges.filter((edge) => edge.kind === 'supportedBy' && !edge.toRelationship && edge.from !== edge.to && present.has(edge.from)).map((edge) => edge.to),
  );
  const order = new Map<string, number>();
  outline.forEach((row, index) => {
    if (!row.reference && !order.has(row.id)) order.set(row.id, index);
  });
  const text = (node: Diagram['nodes'][number], role: string) =>
    node.text
      .filter((line) => line.role === role)
      .map((line) => line.text)
      .join(' ');
  return diagram.nodes
    .map((node, index) => ({ node, index }))
    .filter(({ node }) => (node.kind === 'goal' || node.kind === 'strategy') && node.away === null && supported.has(node.id))
    .sort((a, b) => (order.get(a.node.id) ?? outline.length + a.index) - (order.get(b.node.id) ?? outline.length + b.index))
    .map(({ node }) => ({ id: node.id, identifier: text(node, 'identifier') || node.id, name: text(node, 'name') || text(node, 'statement') }));
}

/**
 * A kept split against the diagram now: the cuts whose nodes may still be
 * cut at, in the argument's order, and how many were dropped (their node
 * is gone, or no longer one to cut at).
 */
export function keptAgainst(split: KeptSplit, offered: readonly Candidate[]): { split: KeptSplit; dropped: number } {
  const order = new Map(offered.map((candidate, index) => [candidate.id, index]));
  const cuts = split.cuts.filter((cut) => order.has(cut.node)).sort((a, b) => order.get(a.node)! - order.get(b.node)!);
  return { split: { ...split, cuts }, dropped: split.cuts.length - cuts.length };
}

/** `split` with the cut at `node` added, in the argument's order, or taken away. */
export function toggleCut(split: KeptSplit, node: string, offered: readonly Candidate[]): KeptSplit {
  if (split.cuts.some((cut) => cut.node === node)) return { ...split, cuts: split.cuts.filter((cut) => cut.node !== node) };
  if (!offered.some((candidate) => candidate.id === node)) return split;
  return keptAgainst({ ...split, cuts: [...split.cuts, { node, name: null }] }, offered).split;
}

/** What the core is asked (`SvgExport.split`): each fragment's name, the user's or `fallback(n)`, numbered from 1. */
export function splitRequest(split: KeptSplit, fallback: (n: number) => string): ExportSplit | null {
  if (!split.on || split.cuts.length === 0) return null;
  return {
    first: split.first?.trim() || fallback(1),
    cuts: split.cuts.map((cut, index) => ({ node: cut.node, name: cut.name?.trim() || fallback(index + 2) })),
  };
}

/**
 * The start of an export's file names, as the core names them from the
 * case's file: `brake` for `brake.sacm.xmi`, `diagram` when nothing is left.
 * For the dialog to show the names; the core makes them.
 */
export function exportStem(fileName: string): string {
  const lower = fileName.toLowerCase();
  const suffix = ['.sacm.xmi', '.sacm.xml', '.xmi', '.sacm', '.xml'].find((each) => lower.endsWith(each));
  const stem = (suffix ? fileName.slice(0, -suffix.length) : fileName).trim();
  return stem === '' ? 'diagram' : stem;
}
