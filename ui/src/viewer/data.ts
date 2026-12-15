// The data an interactive page carries (DX22 of docs/roadmap/diagram-export.md):
// `{"format": "af-diagram", "version": 1, …}`, written by the core
// (crates/af-export/src/page.rs), its shape in
// docs/reference/af-diagram-1.schema.json. The viewer reads every minor of
// its major, ignores fields it does not know, and refuses another major. A
// minor only adds fields a viewer can do without, so it carries no number.

/** The format this viewer reads, and its major version. */
export const FORMAT = 'af-diagram';
export const VERSION = 1;

/** An element of the drawing: the SVG tree of DX1 (DX11 b). A child is an element or text. */
export interface TreeElement {
  name: string;
  attributes: Record<string, string>;
  children: (TreeElement | string)[];
}

/** x, y, width, height in the drawing's units. */
export type Area = [number, number, number, number];

/** Where a node's statement uses a term of the glossary (L5): its index in `glossary`, where it is drawn, and, with the statement, where it is in it (UTF-16 code units). */
export interface TermUse {
  term: number;
  area: Area;
  start?: number;
  end?: number;
}

/** What a click on part of a node opens (X4): the view of an argument package, with a node selected there; or its architecture view (CA13). */
export interface Opens {
  package: string;
  select?: string;
  /** Its architecture view, not its argument view. */
  architecture?: boolean;
  areas: Area[];
}

/** A node's SACM element (X4): its class and its assertion declaration, codes of the metamodel. */
export interface Sacm {
  class: string;
  declaration?: string;
}

/** A node's kind, a code the viewer words (DX23). */
export type Kind = 'goal' | 'strategy' | 'solution' | 'context' | 'assumption' | 'justification' | 'moduleReference' | 'contractReference' | 'choice' | 'neutral' | 'module' | 'contract';

export interface DiagramNode {
  /** The SACM id: the same for each copy of a shared leaf (#996). */
  id: string;
  /** A copy of a shared leaf (#996): the SACM id of the node it is drawn under. Absent from any other node, and from a page written before. */
  copyUnder?: string;
  /** The id of the node's `<g>` in the drawing. */
  element: string;
  kind: Kind;
  identifier: string;
  /** The module identifier it is shown with, as `[Module]G1`, where the whole case shows a node of another module with the same identifier (MX22). */
  module?: string;
  name?: string;
  /** The language of the name (WCAG 3.1.2, #1190): null for none, read as English (#1307); "" for a term's text, in no language (LG7); absent from a page written before. So for each text below. */
  nameLanguage?: string | null;
  statement?: string;
  statementLanguage?: string | null;
  undeveloped: boolean;
  uninstantiated: boolean;
  public: boolean;
  /** A goal to be supported by contract (GSN v3 Table 1:4-1), never also undeveloped. Absent from a page written before it was. */
  supportedByContract?: boolean;
  /** GSN's defeated decorator (GSN v3 Table 1:6-1): a defeated goal, assumption or justification, or an away element of one. Written only when true; absent from a page written before it was. */
  defeated?: boolean;
  /** What the Argument Navigator says beside the identifier (X4); a page written before has none, and the name or statement says it. */
  label?: string;
  labelLanguage?: string | null;
  /** An away element: the module identifier it names. */
  away?: { module: string };
  /** x, y, width, height: everything drawn for the node. */
  bounds: Area;
  /** With the glossary chosen: the terms its statement uses. */
  terms?: TermUse[];
  /** With SACM details chosen. */
  sacm?: Sacm;
  /** With modules chosen: the view a click on part of it opens. */
  opens?: Opens;
  /** With evidence locations chosen (X7, DX15): its locations as the case writes them; a link only for a web address (locations.ts). */
  locations?: string[];
  /** The language of each of them, at its place. */
  locationLanguages?: (string | null)[];
  /** With problems chosen (X7, DX16): the index in `problems` of each that names it. */
  problems?: number[];
  /** With review findings chosen (X7, DX16): the index in `findings` of each on it. */
  findings?: number[];
  /** Where the mark of its problems and findings is centred, on a node with either (X7). */
  mark?: [number, number];
}

/** A value a problem's words take (X7): the app's `ArgumentValue`. */
export type ProblemValue = { type: 'text'; value: string } | { type: 'count'; value: number };

/** An element a problem names (X7): its SACM id, and its identifier and kind where the diagram draws it. */
export interface ProblemElement {
  id: string;
  identifier?: string;
  kind?: Kind;
}

/** A problem of the list at the revision exported (X7, DX16): codes the viewer words as the app does (DX23). */
export interface Problem {
  code: string;
  severity: 'error' | 'warning';
  /** The requirement it enforces, a code. */
  requirement?: string;
  arguments: { name: string; value: ProblemValue }[];
  elements: ProblemElement[];
}

/** An open finding of the review (X7, DX16): never who filed it. */
export interface Finding {
  id: string;
  /** The SACM id of its node. */
  node: string;
  guidelines: { id: string; title?: string }[];
  problem: string;
  repair?: string;
  /** Its node, or a guideline it cites, has changed since it was filed. */
  stale?: boolean;
}

/** An argument package a view is of. */
export interface Module {
  /** The SACM id. */
  id: string;
  /** The module identifier (MX5). */
  identifier: string;
  name?: string;
}

/** A term of the glossary (L2), its definition in the export's language. */
export interface Term {
  id: string;
  kind: string;
  name?: string;
  nameLanguage?: string | null;
  value: string;
  definition?: string;
  definitionLanguage?: string | null;
}

/** The identifier as it is shown: `[Module]G1` where MX22 tells it apart, else the identifier. */
export function shownIdentifier(node: Pick<DiagramNode, 'identifier' | 'module'>): string {
  return node.module ? `[${node.module}]${node.identifier}` : node.identifier;
}

/** A piece of a title: a text of the case with its language, null for none, or the interface's words, which say none (#1190). Absent from data written before. */
export interface TitlePart {
  text: string;
  language?: string | null;
}

/** A diagram the page shows: its own, or a module's (X4). */
export interface DiagramView {
  title: string;
  titleParts?: TitlePart[];
  /** The argument package it is of; absent for the whole case. */
  module?: Module;
  /** The architecture view of its module or of the whole case (CA9), not an argument view. */
  architecture?: boolean;
  drawing: TreeElement;
  nodes: DiagramNode[];
  outline: Row[];
  /** Each line's ends (X5); absent from data written before. */
  edges?: Edge[];
}

/**
 * A line drawn, in the drawing's order (the `<g>`s of `af-edges`), with its
 * ends (X5): the SACM ids of its relationship, of the node it is from and of
 * the node it points at, or of the relationship a challenge points at.
 * Absent from data written before X5.
 */
export interface Edge {
  relationship: string;
  from: string;
  to: string;
  toRelationship?: boolean;
}

/** A face of the kit (X5): a family code, its weight, and its file beside the viewer. Absent from the interactive page's data. */
export interface Font {
  family: string;
  weight: number;
  file: string;
}

/** A row of the outline, depth first: a node's index in `nodes`, its level (1 for a root), and whether it repeats a node listed under another parent (SP8). */
export interface Row {
  node: number;
  level: number;
  reference: boolean;
}

export interface DiagramData {
  format: string;
  version: number;
  generator: string;
  language: string;
  title: string;
  titleParts?: TitlePart[];
  drawing: TreeElement;
  nodes: DiagramNode[];
  outline: Row[];
  /** The argument package the diagram is of (X4); absent for the whole case. */
  module?: Module;
  /** The diagram is an architecture view (CA9). */
  architecture?: boolean;
  /** With the glossary chosen (X4): the terms the diagrams use. */
  glossary?: Term[];
  /** With modules chosen (X4): every other argument package as a view of its own. */
  modules?: DiagramView[];
  edges?: Edge[];
  /** In the website kit (X5): the faces it is drawn with. */
  fonts?: Font[];
  /** With problems chosen (X7): the list's errors and warnings on the nodes drawn. */
  problems?: Problem[];
  /** With review findings chosen (X7): the open findings on the nodes drawn. */
  findings?: Finding[];
  /** The legend (#1320): the GSN symbols the views draw, in the legend's order. Absent from a page written before it was, and when they draw none. */
  legend?: LegendEntry[];
}

/** A symbol of the legend (#1320): its code and its group's, which the viewer words, and its drawing, made as the diagram's is. */
export interface LegendEntry {
  symbol: string;
  group: string;
  drawing: TreeElement;
}

/** Why data is not read: not this format, or another major of it; or, in the kit (X5), not loaded. */
export type Unread = { refused: 'format' } | { refused: 'version'; version: number } | { refused: 'load' };

const isObject = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null && !Array.isArray(value);

/** The data in a data block's `text`, or why it is not read. */
export function readData(text: string): DiagramData | Unread {
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch {
    return { refused: 'format' };
  }
  if (!isObject(value) || value.format !== FORMAT) return { refused: 'format' };
  if (typeof value.version !== 'number') return { refused: 'format' };
  if (value.version !== VERSION) return { refused: 'version', version: value.version };
  if (!isObject(value.drawing) || !Array.isArray(value.nodes) || !Array.isArray(value.outline)) return { refused: 'format' };
  return value as unknown as DiagramData;
}

export function isUnread(read: DiagramData | Unread): read is Unread {
  return 'refused' in read;
}

/** Whether `value` is a view the viewer can show: a drawing, nodes and an outline. */
function isView(value: unknown): value is DiagramView {
  return isObject(value) && isObject(value.drawing) && Array.isArray(value.nodes) && Array.isArray(value.outline) && typeof value.title === 'string';
}

/** The views of `data`: its own first, then each module's it carries; one it cannot show is left out. */
export function viewsOf(data: DiagramData): DiagramView[] {
  const modules = Array.isArray(data.modules) ? data.modules.filter(isView) : [];
  return [{ title: data.title, titleParts: data.titleParts, module: data.module, architecture: data.architecture, drawing: data.drawing, nodes: data.nodes, outline: data.outline, edges: data.edges }, ...modules];
}

/** The legend `data` carries (#1320): each entry with a drawing; empty for a page written before it was. */
export function legendOf(data: DiagramData): LegendEntry[] {
  return Array.isArray(data.legend)
    ? data.legend.filter((entry) => isObject(entry) && typeof entry.symbol === 'string' && typeof entry.group === 'string' && isObject(entry.drawing))
    : [];
}

/** The glossary `data` carries, empty when the glossary was not chosen. */
export function glossaryOf(data: DiagramData): Term[] {
  return Array.isArray(data.glossary) ? data.glossary.filter((term) => isObject(term) && typeof term.value === 'string') : [];
}

const KINDS: ReadonlySet<string> = new Set<Kind>(['goal', 'strategy', 'solution', 'context', 'assumption', 'justification', 'moduleReference', 'contractReference', 'choice', 'neutral', 'module', 'contract']);

/** An argument of a problem as the viewer can word it, or null. */
function problemArgument(argument: unknown): Problem['arguments'][number] | null {
  if (!isObject(argument) || typeof argument.name !== 'string' || !isObject(argument.value)) return null;
  const { type, value } = argument.value;
  if (type === 'text' && typeof value === 'string') return { name: argument.name, value: { type, value } };
  if (type === 'count' && typeof value === 'number' && Number.isFinite(value)) return { name: argument.name, value: { type, value } };
  return null;
}

/** An element a problem names, as the viewer can word it, or null: a kind it does not know is left out. */
function problemElement(element: unknown): ProblemElement | null {
  if (!isObject(element) || typeof element.id !== 'string') return null;
  return {
    id: element.id,
    ...(typeof element.identifier === 'string' ? { identifier: element.identifier } : {}),
    ...(typeof element.kind === 'string' && KINDS.has(element.kind) ? { kind: element.kind as Kind } : {}),
  };
}

/** The problems `data` carries (X7), each as the viewer can word it, its arguments and elements of the shapes it reads and no others: none when they were not chosen. */
export function problemsOf(data: DiagramData): (Problem | null)[] {
  if (!Array.isArray(data.problems)) return [];
  return data.problems.map((problem: unknown) => {
    if (!isObject(problem) || typeof problem.code !== 'string' || (problem.severity !== 'error' && problem.severity !== 'warning') || !Array.isArray(problem.arguments) || !Array.isArray(problem.elements)) return null;
    return {
      code: problem.code,
      severity: problem.severity,
      ...(typeof problem.requirement === 'string' ? { requirement: problem.requirement } : {}),
      arguments: problem.arguments.map(problemArgument).filter((each) => each !== null),
      elements: problem.elements.map(problemElement).filter((each) => each !== null),
    };
  });
}

/** The findings `data` carries (X7), each one the viewer can show: none when they were not chosen. */
export function findingsOf(data: DiagramData): (Finding | null)[] {
  if (!Array.isArray(data.findings)) return [];
  return data.findings.map((finding) =>
    isObject(finding) && typeof finding.id === 'string' && typeof finding.problem === 'string' && Array.isArray(finding.guidelines) ? finding : null,
  );
}

/** What `node` has on it (X7): the problems and findings of the lists that its indices name, in their order; and the worst severity of all, a finding a warning as in the app's list (FI10). */
export function onNode(
  node: Pick<DiagramNode, 'problems' | 'findings'>,
  problems: readonly (Problem | null)[],
  findings: readonly (Finding | null)[],
): { problems: Problem[]; findings: Finding[]; worst: 'error' | 'warning' | null } {
  const pick = <T>(indices: unknown, list: readonly (T | null)[]): T[] =>
    Array.isArray(indices) ? indices.map((index) => (Number.isInteger(index) ? list[index as number] : null)).filter((each): each is T => each !== null && each !== undefined) : [];
  const on = { problems: pick(node.problems, problems), findings: pick(node.findings, findings) };
  const worst = on.problems.some((problem) => problem.severity === 'error') ? 'error' : on.problems.length > 0 || on.findings.length > 0 ? 'warning' : null;
  return { ...on, worst };
}

/** The text of `term` as a title shows it: its name, or its value when it has none (T4). */
export function termLabel(term: Term): string {
  return term.name?.trim() || term.value;
}

/** The language of `termLabel`'s text: its name's, undefined in data written before, which does not say it; or none for its value, which is in none whoever wrote the data (LG7). */
export function termLabelLanguage(term: Term): string | null | undefined {
  return term.name?.trim() ? term.nameLanguage : IN_NO_LANGUAGE;
}

/** The language of a text in no language at all, a term's text (LG7): marked `lang=""`, "unknown". */
export const IN_NO_LANGUAGE = '';

/**
 * Says the language of the case's text `element` holds (WCAG 3.1.2, #1190),
 * as the app's `langOf` gives it: the tag, an underscore read as BCP 47's
 * hyphen; English for a text with no language (null), which is read as
 * English (#1307); "" for a text in no language at all (`IN_NO_LANGUAGE`,
 * a term's text); no attribute where the data does not say. The data is
 * read as it comes, so what is no tag is not said.
 */
export function speak<E extends Element>(element: E, language: unknown): E {
  if (language === null) element.setAttribute('lang', READ_AS);
  else if (typeof language === 'string') element.setAttribute('lang', language.replace(/_/g, '-'));
  return element;
}

/** The language a case's text with no language is read and marked in (#1307), as the app's `READ_AS`. */
export const READ_AS = 'en';

/** The pieces of `view`'s title, each the case's text in its language or the page's words: the title whole where the data does not cut it, or cuts another. */
export function titleParts({ title, titleParts: parts }: Pick<DiagramView, 'title' | 'titleParts'>): TitlePart[] {
  const whole = Array.isArray(parts) && parts.every((part) => isObject(part) && typeof part.text === 'string') && parts.map((part) => part.text).join('') === title;
  // A title the data does not write is none, as it was.
  return whole ? parts : [{ text: typeof title === 'string' ? title : '' }];
}

/** `statement` cut at the terms `uses` marks in it: text, and each use with its text, in order; a use without a place in it, or overlapping one before it, is left out. */
export function statementParts(statement: string, uses: readonly TermUse[] = []): (string | { use: TermUse; text: string })[] {
  const placed = uses
    .filter((use) => Number.isInteger(use.start) && Number.isInteger(use.end) && use.start! >= 0 && use.end! > use.start! && use.end! <= statement.length)
    .sort((a, b) => a.start! - b.start!);
  const parts: (string | { use: TermUse; text: string })[] = [];
  let at = 0;
  for (const use of placed) {
    if (use.start! < at) continue;
    if (use.start! > at) parts.push(statement.slice(at, use.start));
    parts.push({ use, text: statement.slice(use.start, use.end) });
    at = use.end!;
  }
  if (at < statement.length) parts.push(statement.slice(at));
  return parts;
}

/** Each node of `views` once, by SACM id, in the order the views list them: what a link names (DX21). */
export function distinctNodes(views: readonly DiagramView[]): DiagramNode[] {
  const seen = new Set<string>();
  const out: DiagramNode[] = [];
  for (const view of views) {
    for (const node of view.nodes) {
      if (seen.has(node.id)) continue;
      seen.add(node.id);
      out.push(node);
    }
  }
  return out;
}
