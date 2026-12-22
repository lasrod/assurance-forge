// From the core's depth-first rows to the nodes DATUM's Tree takes. A row's
// parent is the nearest row before it with a smaller level.

import { createElement, Fragment, type ReactNode } from 'react';

import { kindName } from './addMenu';
import { langOf } from '../shared/caseText';
import type { DiagramEdge, DiagramNode, EdgeKind, NodeKind, OutlineRelation, OutlineRow, Package } from '../core/Core';
import { X, type TreeNode } from '../design';
import { translate, type MessageKey } from '../i18n/messages';

interface Levelled {
  id: string;
  level: number;
}

interface Built {
  nodes: TreeNode<string>[];
  /** Each row's parent id, or null for a root. */
  parents: Map<string, string | null>;
  /** The ids of the rows that have children. */
  branches: string[];
}

/** Nests depth-first rows by their level. `node` gives a row's own part of its tree node. */
export function nest<R extends Levelled>(rows: readonly R[], node: (row: R) => Omit<TreeNode<string>, 'value' | 'children'>): Built {
  const nodes: TreeNode<string>[] = [];
  const parents = new Map<string, string | null>();
  const branches: string[] = [];
  // The open ancestors of the row being read, outermost first.
  const path: Array<{ id: string; level: number; children: TreeNode<string>[] }> = [];
  for (const row of rows) {
    while (path.length > 0 && path[path.length - 1]!.level >= row.level) path.pop();
    const parent = path[path.length - 1];
    const children: TreeNode<string>[] = [];
    const made: TreeNode<string> = { ...node(row), value: row.id, children };
    (parent ? parent.children : nodes).push(made);
    parents.set(row.id, parent ? parent.id : null);
    if (parent && parent.children.length === 1) branches.push(parent.id);
    path.push({ id: row.id, level: row.level, children });
  }
  return { nodes, parents, branches };
}

/**
 * A row's trailing text, kept on one line: an identifier is never broken, and a
 * kind in Japanese would otherwise shrink to one character a line. The name
 * beside it wraps instead.
 */
const trailing = (text: string): ReactNode => createElement('span', { className: 'af-tree-meta' }, text);

/**
 * A row's name, which the tree keeps on one line: the whole of it is its
 * tooltip, for when the dock cuts it short. A case's text has its `lang`
 * on this span, its own (#1171): the row's other words keep the
 * interface's. The interface's own words, and an identifier, take none.
 */
const named = (text: string, language?: string | null): ReactNode => createElement('span', { title: text, lang: langOf(language) }, text);

/** What a node says in a list: its name, else its statement, else nothing. */
export function outlineLabel(row: Pick<OutlineRow, 'name' | 'statement'>): string {
  return row.name || row.statement || '';
}

/**
 * What a node says beside its identifier: its name, else its statement, else
 * nothing. A name that is the identifier again, as many files write one, or
 * only spaces, says nothing more: its statement is shown, as the diagram
 * shows it (T2, T3).
 */
export function saidBeside(identifier: string, name: string | null, statement: string | null): string {
  return outlineLabel({ name: nameBeside(identifier, name), statement });
}

/** The name `saidBeside` says, or null when it says the statement, or nothing. */
function nameBeside(identifier: string, name: string | null): string | null {
  // Shown as `[Module]G1` where two modules' nodes share it (MX22): a name
  // that is the identifier itself is the identifier again too.
  const bare = identifier.trim().replace(/^\[[^\]]*\]/, '');
  return name && name.trim() !== '' && name.trim() !== identifier.trim() && name.trim() !== bare ? name : null;
}

/**
 * The language of what `saidBeside` says of a row (#1171): its name's, or
 * its statement's; undefined when the core has not said.
 */
export function saidBesideLanguage(
  identifier: string,
  row: Pick<OutlineRow, 'name' | 'nameLanguage' | 'statementLanguage'>,
): string | null | undefined {
  return nameBeside(identifier, row.name) !== null ? row.nameLanguage : row.statementLanguage;
}

/**
 * A row's identifier itself: without the `[Module]` it is shown with where
 * two modules' nodes share it (MX22), which a name is compared with.
 */
export function bareIdentifier(row: Pick<OutlineRow, 'identifier' | 'module'>): string {
  const prefix = row.module === null ? '' : `[${row.module}]`;
  return prefix !== '' && row.identifier.startsWith(prefix) ? row.identifier.slice(prefix.length) : row.identifier;
}

/**
 * GSN's defeated decorator on a row (DF10 of the challenges plan): the
 * diagram's cross before the row's text, its word as its tooltip. A screen
 * reader is told it with the row's other marks (`rowStatus`).
 */
function defeatedMark(label: ReactNode, words: string): ReactNode {
  return createElement(
    'span',
    { className: 'af-tree-defeated', 'data-defeated': '' },
    createElement('span', { className: 'af-tree-defeated-mark', 'aria-hidden': true, title: words }, createElement(X, { size: '1em', strokeWidth: 2.5 })),
    label,
  );
}

/** The interface's words, as `t` gives them. */
export type Say = (key: MessageKey, values?: Record<string, string | number>) => string;

const english: Say = (key, values) => translate('en', key, values);

/** A node's errors and warnings, as the diagram marks them. */
export interface ProblemCount {
  errors: number;
  warnings: number;
}

/**
 * The words for the line that puts a row under its parent. Support is what
 * a row under a row mostly is, so it goes unsaid (`CONTEXT_KINDS` apart). A
 * neutral line, a cited relationship GSN gives no meaning, says so: it is
 * not the usual support, and the diagram draws it apart.
 */
const RELATIONS: Record<OutlineRelation, MessageKey | null> = {
  supports: null,
  inContextOf: 'outlineInContextOf',
  challenges: 'outlineChallenges',
  challengesLine: 'outlineChallengesLine',
  neutral: 'outlineNeutral',
};

/** Kinds a context line mostly joins: one of them that supports its parent says so, as it is not the usual line. */
const CONTEXT_KINDS: ReadonlySet<OutlineRow['kind']> = new Set(['context', 'assumption', 'justification']);

/** The relation's words for a row, or null where it goes unsaid. */
function relationWords(row: OutlineRow): MessageKey | null {
  if (row.relation === null) return null;
  if (row.relation === 'supports') return CONTEXT_KINDS.has(row.kind) ? 'outlineSupports' : null;
  return RELATIONS[row.relation];
}

/**
 * What a row tells a screen reader after its kind and identifier (#1294,
 * WCAG 1.1.1 and 1.3.1): the marks the diagram draws on the node, the line
 * that puts it under its parent where it is not the usual support, whether
 * that line is defeated, and its problems, as DATUM's tree row and diagram
 * canvas contract order them.
 */
export function rowStatus(row: OutlineRow, say: Say = english, problems?: ProblemCount): string[] {
  const said: string[] = [];
  if (row.undeveloped) said.push(say('outlineUndeveloped'));
  if (row.supportedByContract) said.push(say('outlineSupportedByContract'));
  if (row.uninstantiated) said.push(say('outlineUninstantiated'));
  if (row.public) said.push(say('outlinePublic'));
  if (row.away !== null) said.push(say('outlineAway', { module: row.away }));
  if (row.defeated) said.push(say('outlineDefeated'));
  const relation = relationWords(row);
  if (relation !== null) said.push(say(relation));
  // GSN's cross on the line to the parent (DF4): the relationship no longer
  // holds, as a challenge of it succeeded.
  if (row.lineDefeated) said.push(say('outlineLineDefeated'));
  if (problems && problems.errors > 0) said.push(say('countErrors', { count: problems.errors }));
  if (problems && problems.warnings > 0) said.push(say('countWarnings', { count: problems.warnings }));
  return said;
}

/** Words a screen reader reads and the row does not show. */
const unseen = (text: string): ReactNode => (text === '' ? null : createElement('span', { className: 'af-visually-hidden' }, text));

/**
 * The argument's tree: each node by its name, or by its statement where the
 * name is the identifier again or there is none, with its GSN identifier
 * after it.
 * The identifier is always in its column, so a new element with no text yet
 * reads as an identifier, not as a description. A defeated node's rows are
 * marked with the diagram's cross. A row's name, for a screen reader, says
 * what the diagram draws (#1294): its text, its kind and identifier, then
 * its marks, the line to its parent and its errors and warnings
 * (`problems`, by node). Typeahead finds a row by the text it shows first.
 */
export function outlineTree(rows: readonly OutlineRow[], say: Say = english, problems?: ReadonlyMap<string, ProblemCount>): Built {
  // A reference row (SP8) is the node again under another parent: its tree
  // value is its own, made of the parent's id, its line's and the node's, which stay as
  // they are while rows come and go around it; nodeOf gives the node. A
  // parent is a node's own row, since a reference is a leaf.
  const path: string[] = [];
  const valued = rows.map((row) => {
    path.length = row.level - 1;
    path.push(row.id);
    return row.reference ? { ...row, id: referenceValue(path[row.level - 2] ?? '', row.line?.relationship ?? '', row.id) } : row;
  });
  return nest(valued, (row) => {
    const own = ownRow(row, say, rowStatus(row, say, problems?.get(nodeOf(row.id))));
    return row.defeated ? { ...own, label: defeatedMark(own.label, say('outlineDefeated')) } : own;
  });
}

/**
 * What a screen reader is told of a row, in one string: the words the
 * Navigator's row is read as (#1294), so the canvas's item for the row
 * (#1293) says the same. Its text, "(also here)" on a reference row, its
 * kind and identifier, then what `rowStatus` says of it.
 */
export function rowName(row: OutlineRow, say: Say = english, problems?: ProblemCount): string {
  const separator = say('outlineSeparator');
  const status = rowStatus(row, say, problems);
  const after = status.length > 0 ? `${separator}${status.join(separator)}` : '';
  if (row.kind === 'choice') return `${row.statement?.trim() || '◆'}${separator}${kindName(row.kind, say)}${after}`;
  const bare = bareIdentifier(row);
  const text = saidBeside(bare, row.name, row.statement);
  const label = text.trim() === bare.trim() ? '' : text;
  const reference = row.reference ? `${label ? ' ' : ''}(${say('outlineReference')})` : '';
  const before = label || reference ? `${label}${reference}${separator}` : '';
  return `${before}${kindName(row.kind, say)} ${row.identifier}${after}`;
}

/**
 * What a screen reader is told of a node the outline does not list, as the
 * architecture view's module symbols (#1293): the text it is drawn with,
 * not its SACM id, then its kind. Its id only where it is drawn with no text.
 */
export function drawnName(node: Pick<DiagramNode, 'id' | 'kind' | 'text'>, say: Say = english): string {
  const text = drawnText(node);
  return text ? `${text}${say('outlineSeparator')}${kindName(node.kind, say)}` : `${kindName(node.kind, say)} ${node.id}`;
}

/** The text a node is drawn with, its lines joined; the typeahead matches it. */
export function drawnText(node: Pick<DiagramNode, 'text'>): string {
  return node.text
    .map((line) => line.text.trim())
    .filter((line) => line !== '')
    .join(' ');
}

/** One end of a line, as `lineName` says it: its node's kind and identifier. */
export interface LineEnd {
  kind: NodeKind;
  identifier: string;
}

/** A line's kind in the Legend's words. */
const LINE_KINDS: Record<EdgeKind, MessageKey> = {
  supportedBy: 'legendSupportedBy',
  inContextOf: 'legendInContextOf',
  challenge: 'legendChallenge',
  neutral: 'canvasLineNeutral',
};

/**
 * What a screen reader is told of a line the canvas has active (#1291): its
 * kind in the Legend's words, its two ends by kind and identifier, the line
 * a challenge of a line points at, whether it is defeated, then its ACPs by
 * label and its ball. `end` gives a node's end, null where the outline does
 * not list it (its id is said); `challenged` the line a relationship is
 * drawn as, for a challenge of it.
 */
export function lineName(
  edge: Pick<DiagramEdge, 'kind' | 'from' | 'to' | 'toRelationship' | 'acps' | 'multiplicity'>,
  end: (id: string) => LineEnd | null,
  challenged: (relationship: string) => Pick<DiagramEdge, 'from' | 'to'> | null,
  defeated: boolean,
  say: Say = english,
): string {
  const named = (id: string) => {
    const found = end(id);
    return found ? `${kindName(found.kind, say)} ${found.identifier}` : id;
  };
  const kind = say(LINE_KINDS[edge.kind]);
  const line = edge.toRelationship ? challenged(edge.to) : null;
  const said = [
    line
      ? say('canvasLineToLine', { kind, from: named(edge.from), lineFrom: named(line.from), lineTo: named(line.to) })
      : say('canvasLine', { kind, from: named(edge.from), to: named(edge.to) }),
  ];
  if (defeated) said.push(say('outlineDefeated'));
  for (const acp of edge.acps) said.push(say('canvasLineAcp', { label: acp.label.text }));
  const ball = edge.multiplicity;
  if (ball?.kind === 'optional') said.push(say('canvasLineOptional'));
  else if (ball) said.push(ball.label ? say('canvasLineManyLabelled', { label: ball.label.text }) : say('canvasLineMany'));
  return said.join(say('outlineSeparator'));
}

/** A row's own part of its tree node, before a defeat is marked; `status`, what `rowStatus` says of it. */
function ownRow(row: OutlineRow, say: Say, status: readonly string[]): Omit<TreeNode<string>, 'value' | 'children'> {
  const separator = say('outlineSeparator');
  const after = status.length > 0 ? `${separator}${status.join(separator)}` : '';
  // A choice has no identifier (R37): its label, as the diagram draws it,
  // else its diamond. Its kind and status follow the label, unseen.
  if (row.kind === 'choice') {
    const label = row.statement?.trim();
    const shown = label ? named(label, row.statementLanguage) : named('◆');
    return { label: createElement(Fragment, null, shown, unseen(`${separator}${kindName(row.kind, say)}${after}`)), textValue: label || '◆', meta: '' };
  }
  const bare = bareIdentifier(row);
  const text = saidBeside(bare, row.name, row.statement);
  const label = text.trim() === bare.trim() ? '' : text;
  const language = label ? saidBesideLanguage(bare, row) : undefined;
  // Typeahead matches what the row shows first: its text, else its identifier.
  const textValue = label || row.identifier;
  // The kind before the identifier, the status after it, for a screen reader.
  // The space after the kind is a no-break space: the hidden span is
  // positioned out of the flow, and WebKit drops a plain space at its end,
  // which ran the kind into the identifier ("Goalcl_sub_2").
  const meta = createElement(
    'span',
    { className: 'af-tree-meta' },
    unseen(`${label || row.reference ? separator : ''}${kindName(row.kind, say)}\u00A0`),
    row.identifier,
    unseen(after),
  );
  if (!row.reference) return { label: named(label, language), textValue, meta };
  const referenceWords = say('outlineReference');
  return {
    label: createElement(
      'span',
      { className: 'af-tree-reference', title: label ? `${label} (${referenceWords})` : referenceWords },
      createElement('span', { 'aria-hidden': true }, '↪ '),
      label ? createElement('span', { lang: langOf(language) }, label) : label,
      // A no-break space, which WebKit keeps at the start of a hidden span.
      createElement('span', { className: 'af-visually-hidden' }, `\u00A0(${referenceWords})`),
    ),
    textValue,
    meta,
  };
}

/**
 * A reference row's tree value: its parent's id, the relationship of the
 * line it is listed by, and the node's id, each after a space. The line
 * tells apart two rows of one node under one parent (#1291). An id is an
 * xmi:id, an XML name, which holds no space: no node's own value is one,
 * and the last space parts off the node's id.
 */
function referenceValue(parent: string, relationship: string, id: string): string {
  return ` ${parent} ${relationship} ${id}`;
}

/** The node a tree value is of: a reference row's is the node it repeats. */
export function nodeOf(value: string): string {
  return value.startsWith(' ') ? value.slice(value.lastIndexOf(' ') + 1) : value;
}

/** The file's packages: each by its name, with its kind in words after it. */
export function packageTree(packages: readonly Package[], kind: (item: Package) => string): Built {
  return nest(packages, (item) => {
    const label = item.name || item.id;
    return { label: named(label, item.name ? item.nameLanguage : undefined), textValue: label, meta: trailing(kind(item)) };
  });
}

/** The Case Explorer's row that holds the case's pattern packages (TP14). */
export const PATTERNS_ROW = ':patterns';

/**
 * The Case Explorer's packages: the case's own, then, under one Patterns
 * row, the pattern packages a use copied in and what they hold (TP14), read
 * only. A pattern package says its version after its name, which tells two
 * copies of one pattern apart.
 */
export function explorerTree(packages: readonly Package[], kind: (item: Package) => string, words: { patterns: string; version: (version: string) => string }): Built {
  const own = packageTree(packages.filter((item) => !item.pattern), kind);
  const copies = packages.filter((item) => item.pattern);
  if (copies.length === 0) return own;
  const held = nest(copies, (item) => {
    const label = item.name || item.id;
    return {
      label: named(label, item.name ? item.nameLanguage : undefined),
      textValue: label,
      meta: trailing(item.patternVersion !== null ? words.version(item.patternVersion) : kind(item)),
    };
  });
  const parents = new Map(own.parents);
  for (const [id, parent] of held.parents) parents.set(id, parent ?? PATTERNS_ROW);
  parents.set(PATTERNS_ROW, null);
  return {
    nodes: [
      ...own.nodes,
      { value: PATTERNS_ROW, label: named(words.patterns), textValue: words.patterns, children: held.nodes },
    ],
    parents,
    branches: [...own.branches, PATTERNS_ROW, ...held.branches],
  };
}

/**
 * Whether the file's row, and a file opened, show the modules: the whole
 * case's architecture view, which draws more than one module (#1304). A
 * case of one module shows its argument.
 */
export function opensOnModules(packages: readonly Package[]): boolean {
  return packages.filter((item) => item.caseModule).length > 1;
}

/** The ids from `id`'s parent up to its root, nearest first. */
export function ancestors(parents: ReadonlyMap<string, string | null>, id: string): string[] {
  const found: string[] = [];
  let at = parents.get(id) ?? null;
  while (at !== null && !found.includes(at)) {
    found.push(at);
    at = parents.get(at) ?? null;
  }
  return found;
}
