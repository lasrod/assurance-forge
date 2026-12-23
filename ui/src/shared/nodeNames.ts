// What a node is called wherever the interface says one: its kind, its
// identifier, and what it says beside it. The canvas, the Navigator, the
// menus and the exports say it alike.

import type { DiagramNode, ElementKind, NodeKind, OutlineRow } from '../core/Core';
import { translate, type MessageKey } from '../i18n/messages';

/** The interface's words, as `t` gives them. */
export type Say = (key: MessageKey, values?: Record<string, string | number>) => string;

export const english: Say = (key, values) => translate('en', key, values);

/** The words for each kind of node. */
export const KINDS: Record<ElementKind | NodeKind, MessageKey> = {
  goal: 'kindGoal',
  strategy: 'kindStrategy',
  solution: 'kindSolution',
  context: 'kindContext',
  assumption: 'kindAssumption',
  justification: 'kindJustification',
  moduleReference: 'kindModuleReference',
  contractReference: 'kindContractReference',
  choice: 'kindChoice',
  neutral: 'kindNeutral',
  module: 'kindModule',
  contract: 'kindContract',
};

export function kindName(kind: ElementKind | NodeKind, say: Say): string {
  return say(KINDS[kind]);
}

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
