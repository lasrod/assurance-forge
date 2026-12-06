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

/** A node's kind, a code the viewer words (DX23). */
export type Kind = 'goal' | 'strategy' | 'solution' | 'context' | 'assumption' | 'justification' | 'moduleReference' | 'contractReference' | 'neutral';

export interface DiagramNode {
  /** The SACM id. */
  id: string;
  /** The id of the node's `<g>` in the drawing. */
  element: string;
  kind: Kind;
  identifier: string;
  name?: string;
  statement?: string;
  undeveloped: boolean;
  uninstantiated: boolean;
  public: boolean;
  /** A goal to be supported by contract (GSN v3 Table 1:4-1), never also undeveloped. Absent from a page written before it was. */
  supportedByContract?: boolean;
  /** An away element: the module identifier it names. */
  away?: { module: string };
  /** x, y, width, height: everything drawn for the node. */
  bounds: [number, number, number, number];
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
  drawing: TreeElement;
  nodes: DiagramNode[];
  outline: Row[];
}

/** Why data is not read: not this format, or another major of it. */
export type Unread = { refused: 'format' } | { refused: 'version'; version: number };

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
