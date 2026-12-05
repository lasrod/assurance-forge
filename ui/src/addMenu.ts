// The add menu's items: of the six kinds the core lists for a node or the
// empty canvas, the ones that can be added there. A kind that cannot is left
// out: GSN does not allow it there, and the menu does not explain what it
// does not offer.

import type {
  AcpChoice,
  AcpGoal,
  AcpKind, AddChoice, AwayChoice, ElementKind, NodeKind, RemovalCiter } from './core/Core';
import { isMessageKey, type MessageKey } from './i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

const KINDS: Record<ElementKind | NodeKind, MessageKey> = {
  goal: 'kindGoal',
  strategy: 'kindStrategy',
  solution: 'kindSolution',
  context: 'kindContext',
  assumption: 'kindAssumption',
  justification: 'kindJustification',
  neutral: 'kindNeutral',
};

export interface AddItem {
  kind: ElementKind;
  label: string;
}

/**
 * The words for an `AF-EDIT-*`, `AF-TERM-*` or `AF-EVID-*` code, about a node
 * of `kind` (null for the canvas); `names`, the away elements a removal is
 * refused for (AF-EDIT-068).
 */
export function refusalText(code: string, kind: NodeKind | null, t: T, names?: string): string {
  const known = /^AF-(EDIT|TERM|EVID)-\d{3}$/.test(code) && isMessageKey(code);
  if (!known) return code;
  if (code === 'AF-EDIT-068' && names) return t('citedByAwayNamed', { names });
  return t(code, { kind: kind ? t(KINDS[kind]) : '' });
}

/**
 * The away elements a removal is refused for (AF-EDIT-068), for
 * `refusalText`'s `names`: each by its identifier, which is the cited
 * element's (MX4), and the module it is in. Two that would read the same,
 * as two away elements of one module citing one element do, each say their
 * SACM ID too, which Element Properties shows. Empty when there are none.
 */
export function citerNames(citedBy: readonly RemovalCiter[], t: T): string {
  const plain = (citer: RemovalCiter) => t('citedByAwayCiter', { identifier: citer.identifier, module: citer.module });
  const times = new Map<string, number>();
  for (const citer of citedBy) times.set(plain(citer), (times.get(plain(citer)) ?? 0) + 1);
  return citedBy
    .map((citer) =>
      (times.get(plain(citer)) ?? 0) > 1
        ? t('citedByAwayCiterApart', { identifier: citer.identifier, module: citer.module, id: citer.id })
        : plain(citer),
    )
    .join(', ');
}

export function kindName(kind: ElementKind | NodeKind, t: T): string {
  return t(KINDS[kind]);
}

/** The menu's challenge items: the challengers that may challenge there, in the core's order. */
export function challengeItems(choices: readonly AddChoice[], t: T): AddItem[] {
  return choices
    .filter((choice) => choice.refusal === null)
    .map((choice) => ({ kind: choice.kind, label: t(choice.kind === 'solution' ? 'addCounterEvidence' : 'addCounterGoal') }));
}

/** The line menu's ACP items: the kinds of argument an ACP may be added with there. */
export function acpItems(choices: readonly AcpChoice[], t: T): { kind: AcpKind; label: string }[] {
  return choices
    .filter((choice) => choice.refusal === null)
    .map((choice) => ({ kind: choice.kind, label: t(choice.kind === 'description' ? 'addAcpDescription' : 'addAcpArgument') }));
}

/** The line menu's goals an ACP may link to there (W36), in the core's order, labelled as the ACP would be. */
export function acpGoalItems(goals: readonly AcpGoal[]): { claim: string; label: string }[] {
  return goals.filter((goal) => goal.refusal === null).map((goal) => ({ claim: goal.claim, label: goal.label }));
}

/** The menu's away items (W60): the kinds that can be added there, joined as their kind is or, for a goal, as context. */
export function awayItems(choices: readonly AwayChoice[], t: T): AddItem[] {
  return choices
    .filter((choice) => choice.refusal === null || choice.contextRefusal === null)
    .map((choice) => ({ kind: choice.kind, label: t('addAwayKind', { kind: t(KINDS[choice.kind]) }) }));
}

/** The menu's items for `choices`: the kinds that can be added, in the core's order. */
export function addItems(choices: readonly AddChoice[], t: T): AddItem[] {
  return choices
    .filter((choice) => choice.refusal === null)
    .map((choice) => ({ kind: choice.kind, label: t('addKind', { kind: t(KINDS[choice.kind]) }) }));
}
