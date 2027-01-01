// The add menu's items: of the six kinds the core lists for a node or the
// empty canvas, the ones that can be added there. A kind that cannot is left
// out: GSN does not allow it there, and the menu does not explain what it
// does not offer.

import type {
  AcpChoice,
  AcpGoal,
  AcpKind, AddChoice, AwayChoice, ElementDetails, ElementKind, HeldLine, LineHolding, NodeKind, PublicModule, PublicNarrowing, RemovalCiter } from '../core/Core';
import { isMessageKey, type MessageKey } from '../i18n/messages';
import { KINDS } from '../shared/nodeNames';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

export interface AddItem {
  kind: ElementKind;
  label: string;
}

/**
 * The words for an `AF-EDIT-*`, `AF-TERM-*` or `AF-EVID-*` code, about a node
 * of `kind` (null for the canvas); `names`, the away elements a removal, or
 * clearing a public mark, is refused for (AF-EDIT-068, AF-EDIT-072).
 */
export function refusalText(code: string, kind: NodeKind | null, t: T, names?: string): string {
  const known = /^AF-(EDIT|TERM|EVID)-\d{3}$/.test(code) && isMessageKey(code);
  if (!known) return code;
  if (code === 'AF-EDIT-068' && names) return t('citedByAwayNamed', { names });
  if (code === 'AF-EDIT-072' && names) return t('publicCitedByAwayNamed', { names });
  return t(code, { kind: kind ? t(KINDS[kind]) : '' });
}

/** The change a line refuses (AF-EDIT-015, #940): what `heldText` says would change it. */
export type HeldChange = { kind: 'remove' | 'move' | 'connect'; identifier: string } | { kind: 'add' | 'removeLine' };

const HOLDINGS: Record<LineHolding, MessageKey> = {
  assumed: 'heldAssumed',
  axiomatic: 'heldAxiomatic',
  needsSupport: 'heldNeedsSupport',
  asCited: 'heldAsCited',
  abstract: 'heldAbstract',
  cited: 'heldCited',
  described: 'heldDescribed',
  reasoning: 'heldReasoning',
};

/** What a line holds, in the few words an unavailable menu item gives. */
const HELD_REASONS: Record<LineHolding, MessageKey> = {
  assumed: 'menuReasonHeldAssumed',
  axiomatic: 'menuReasonHeldAxiomatic',
  needsSupport: 'menuReasonHeldNeedsSupport',
  asCited: 'menuReasonHeldAsCited',
  abstract: 'menuReasonHeldAbstract',
  cited: 'menuReasonHeldCited',
  described: 'menuReasonHeldDescribed',
  reasoning: 'menuReasonHeldReasoning',
};

/** `items` as a list in words: "G5 and G6", "G5, G6 and G7". */
export function listed(items: readonly string[], t: T): string {
  if (items.length < 2) return items.join('');
  return `${items.slice(0, -1).join(t('heldList'))}${t('heldListLast')}${items[items.length - 1]}`;
}

/** A line by its ends, as the refusal names it: "G4's line to G5 and G6". */
export function heldLineName(held: Pick<HeldLine, 'from' | 'to'>, t: T): string {
  return t('heldLine', { from: held.from, to: listed(held.to, t) });
}

/** The element a line refers to unseen, as its refusal names it: "Strategy S1". */
function hiddenValues(held: HeldLine, t: T): { hidden: string; kind: string } {
  const hidden = held.hidden;
  return { hidden: hidden?.identifier ?? '', kind: t(hidden?.kind ? KINDS[hidden.kind] : 'heldHiddenElement') };
}

/** Why an item is unavailable for the line `held`, in a few words. */
export function heldReason(held: HeldLine, t: T): string {
  return t(HELD_REASONS[held.holding], { line: heldLineName(held, t), ...hiddenValues(held, t) });
}

/**
 * Why `change` is refused for the line `held` (AF-EDIT-015, #940): the line,
 * what it holds and what the change would do to it; for a declaration that
 * can be cleared, where. In place of the code's general words.
 */
export function heldText(held: HeldLine, change: HeldChange, t: T): string {
  const changed =
    'identifier' in change
      ? t(change.kind === 'remove' ? 'heldChangeRemove' : change.kind === 'move' ? 'heldChangeMove' : 'heldChangeConnect', { identifier: change.identifier })
      : t(change.kind === 'add' ? 'heldChangeAdd' : 'heldChangeRemoveLine');
  const said = t(HOLDINGS[held.holding], { line: heldLineName(held, t), change: changed, from: held.from, ...hiddenValues(held, t) });
  const clearable = held.holding === 'assumed' || held.holding === 'axiomatic' || held.holding === 'needsSupport';
  return clearable ? `${said}${t('sentenceJoin')}${t('heldClear')}` : said;
}

/**
 * Refusals an unavailable menu item or control says in a few words (UT4,
 * UT5): the code's own sentence is for the status line, where an edit tried
 * another way is refused.
 */
const MENU_REASONS: Partial<Record<string, MessageKey>> = {
  'AF-EDIT-052': 'menuReasonInstance',
  'AF-EDIT-053': 'menuReasonLine',
  'AF-EDIT-054': 'menuReasonSeveralParents',
  'AF-EDIT-061': 'menuReasonNotEmpty',
  'AF-EDIT-062': 'menuReasonInUse',
  'AF-EDIT-063': 'menuReasonOnlyModule',
  'AF-EDIT-071': 'menuReasonInterfaces',
  'AF-EDIT-106': 'menuReasonPatternInUse',
  'AF-EDIT-108': 'menuReasonUnread',
  'AF-EDIT-027': 'menuReasonFirstLine',
  'AF-EDIT-110': 'menuReasonChoiceTooFew',
  'AF-EDIT-111': 'menuReasonChoiceOnlyGoals',
  'AF-EDIT-112': 'menuReasonChoiceStrategy',
  'AF-EDIT-117': 'menuReasonNotDefeatable',
  'AF-EDIT-118': 'menuReasonNotChallenged',
  'AF-EDIT-119': 'menuReasonDefeatUnrecorded',
};

/**
 * Why a menu item or a control is unavailable, for its `reason` (UT4, UT5):
 * a phrase where the code has one, else the code's words as `refusalText`
 * gives them.
 */
export function reasonPhrase(code: string, kind: NodeKind | null, t: T, names?: string): string {
  // DF5: a Strategy's inference is marked on the line into the Strategy.
  if (code === 'AF-EDIT-117' && kind === 'strategy') return t('menuReasonStrategyLine');
  const short = MENU_REASONS[code];
  return short ? t(short) : refusalText(code, kind, t, names);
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
    .join(t('listSeparator'));
}

/** A node menu's public item (W67, MX16): to make the node public, or private, and why it cannot be. */
export interface PublicOffer {
  isPublic: boolean;
  identifier: string;
  /** The code that refuses the change, or null. */
  refusal: string | null;
  /** With AF-EDIT-072, the away elements that refuse it. */
  citedBy: RemovalCiter[];
  /** Making it public gives its module its first interface: asked first when away elements are affected (MX16). */
  narrowing: PublicNarrowing | null;
  /** Clearing it removes the interface the editor made: the module, which shares everything again (MX16). */
  widening: string | null;
  /** The modules it may be public in, where its own is held in others (W107). */
  publicIn?: PublicModule[];
}

/**
 * Refusals that say the node is not one to publish at all: no item is
 * offered for it, as no item is for a kind GSN does not allow (MX16).
 */
const NOT_PUBLISHED = new Set(['AF-EDIT-002', 'AF-EDIT-005', 'AF-EDIT-011', 'AF-EDIT-070']);

/**
 * The public item a node's menu offers: to clear the mark of a public node,
 * whether it can or not, saying why; to set it on a node that an away
 * element may repeat, refused only when its module's interface cannot be
 * told (AF-EDIT-071), and only in a case of more than one module (`modules`,
 * its argument packages): with one, no other module could cite it, so
 * making it public is not offered. Null for any other node.
 */
export function publicOffered(details: ElementDetails | null, modules: number): PublicOffer | null {
  if (!details || details.acpDescription) return null;
  if (!details.public && modules < 2) return null;
  if (!details.public && details.publicRefusal !== null && NOT_PUBLISHED.has(details.publicRefusal)) return null;
  return {
    isPublic: details.public,
    identifier: details.identifier,
    refusal: details.publicRefusal,
    citedBy: details.publicCitedBy,
    narrowing: details.publicNarrowing ?? null,
    widening: details.publicWidening ?? null,
    publicIn: details.publicIn?.length > 1 ? details.publicIn : undefined,
  };
}

/** A Goal's menu item to mark it to be supported by contract, or clear the mark (W70, MX18). */
export interface ContractOffer {
  marked: boolean;
  identifier: string;
  /** Marking it replaces its undeveloped mark, the two being exclusive (GSN v3 Table 1:4-1): said in the status. */
  undeveloped: boolean;
}

/**
 * The to-be-supported-by-contract item a node's menu offers: on a Goal
 * whose mark can be changed, as the undeveloped item is offered. Not on a
 * Goal the core refuses it for, which is supported (AF-EDIT-077), an away
 * goal (AF-EDIT-067) or a counter goal (AF-EDIT-078): as with the
 * undeveloped mark, the menu does not offer what GSN does not allow there.
 * Clearing is never refused, so a marked Goal always offers it.
 */
export function contractOffered(details: ElementDetails | null): ContractOffer | null {
  if (!details || details.acpDescription || details.kind !== 'goal' || details.supportedByContractRefusal !== null) return null;
  return { marked: details.supportedByContract, identifier: details.identifier, undeveloped: details.undeveloped };
}

/** The menu's challenge items: the challengers that may challenge there, in the core's order. */
export function challengeItems(choices: readonly AddChoice[], t: T): AddItem[] {
  return choices
    .filter((choice) => choice.refusal === null)
    .map((choice) => ({ kind: choice.kind, label: t(choice.kind === 'solution' ? 'addCounterEvidence' : 'addCounterGoal') }));
}

const ACP_KIND_ITEMS: Record<AcpKind, MessageKey> = {
  description: 'addAcpDescription',
  localGoal: 'addAcpLocalGoal',
  argument: 'addAcpArgument',
};

/** The line menu's ACP items: the kinds of argument an ACP may be added with there, in the core's order (GSN v3 §1:5.2.3's). */
export function acpItems(choices: readonly AcpChoice[], t: T): { kind: AcpKind; label: string }[] {
  return choices.filter((choice) => choice.refusal === null).map((choice) => ({ kind: choice.kind, label: t(ACP_KIND_ITEMS[choice.kind]) }));
}

/** The line menu's goals an ACP may link to there (W36), the line's own package's among them (A9), in the core's order, labelled as the ACP would be. */
export function acpGoalItems(goals: readonly AcpGoal[]): { claim: string; label: string }[] {
  return goals.filter((goal) => goal.refusal === null).map((goal) => ({ claim: goal.claim, label: goal.label }));
}

/** The menu's away items (W60): the kinds that can be added there, joined as their kind is or, for a goal, as context. */
export function awayItems(choices: readonly AwayChoice[], t: T): AddItem[] {
  return choices
    .filter((choice) => choice.refusal === null || choice.contextRefusal === null)
    .map((choice) => ({ kind: choice.kind, label: t('addAwayKind', { kind: t(KINDS[choice.kind]) }) }));
}

/**
 * The kinds refused for what a line holds (AF-EDIT-015, #940): a Goal under
 * a Strategy whose line is declared. Offered unavailable, with why in a few
 * words (UT4, UT5), where any other refused kind is left out: the user may
 * clear the declaration.
 */
export function heldAddItems(choices: readonly AddChoice[], t: T): (AddItem & { reason: string })[] {
  return choices.flatMap((choice) =>
    choice.refusal !== null && choice.held
      ? [{ kind: choice.kind, label: t('addKind', { kind: t(KINDS[choice.kind]) }), reason: heldReason(choice.held, t) }]
      : [],
  );
}

/** The menu's items for `choices`: the kinds that can be added, in the core's order. */
export function addItems(choices: readonly AddChoice[], t: T): AddItem[] {
  return choices
    .filter((choice) => choice.refusal === null)
    .map((choice) => ({ kind: choice.kind, label: t('addKind', { kind: t(KINDS[choice.kind]) }) }));
}

/**
 * The kinds a node's menu keeps on its first level (#1450): GSN's core
 * structure, the ones most added. The rest are under Add ▸.
 */
const FIRST: readonly ElementKind[] = ['goal', 'strategy', 'solution', 'context'];

/** A node's menu, first level: of `addItems`, the core kinds (#1450). */
export function firstAddItems(choices: readonly AddChoice[], t: T): AddItem[] {
  return addItems(choices, t).filter((item) => FIRST.includes(item.kind));
}

/** A node's Add ▸ submenu: the other kinds that can be added, named by their kind alone (#1450). */
export function moreAddItems(choices: readonly AddChoice[], t: T): AddItem[] {
  return choices
    .filter((choice) => choice.refusal === null && !FIRST.includes(choice.kind))
    .map((choice) => ({ kind: choice.kind, label: t(KINDS[choice.kind]) }));
}

/** A node's Add ▸ submenu: the away kinds, without "Add" (#1450). */
export function awaySubItems(choices: readonly AwayChoice[], t: T): AddItem[] {
  return awayItems(choices, t).map((item) => ({ kind: item.kind, label: t('awayKindItem', { kind: t(KINDS[item.kind]) }) }));
}

/** A node's Challenge ▸ submenu: its challenges, without "Add" (#1450). */
export function challengeSubItems(choices: readonly AddChoice[], t: T): AddItem[] {
  return challengeItems(choices, t).map((item) => ({ kind: item.kind, label: t(item.kind === 'solution' ? 'counterEvidenceItem' : 'counterGoalItem') }));
}
