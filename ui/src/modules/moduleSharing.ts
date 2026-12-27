// What a public mark changes in what a module shares (MX16 of the modular
// plan), said when the mark is made: from the menu, from Element Properties,
// or by accepting a proposal that sets it (#753).

import type { ElementDetails, PublicModule, RemovalCiter } from '../core/Core';
import { citerNames } from '../diagram/addMenu';
import type { MessageKey } from '../i18n/messages';
import type { ModuleSharing, Promotion } from '../document/documentState';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** How a module's sharing changed, in a sentence (MX16), and what its first interface changes in others, in a sentence each. */
export function sharingText(sharing: ModuleSharing, t: T): string {
  if (!sharing.narrowed) return t('moduleSharedAgain', { module: sharing.module });
  const said = sharing.cited ? t('moduleNarrowedCited', { module: sharing.module, names: sharing.cited }) : t('moduleNarrowed', { module: sharing.module });
  return withReferences(said, sharing.references, t);
}

/** `said`, then which module references stand for other goals, or for none (V16, #1771), when any does. */
export function withReferences(said: string, references: string | undefined, t: T): string {
  return references ? [said, t('narrowedReferences', { names: references })].join(t('sentenceJoin')) : said;
}

/** What the public mark set in one module of several changed, in sentences (W107): in which modules, the goal's context with it, and each module's sharing. */
export function promotionText(identifier: string, isPublic: boolean, promotion: Promotion, t: T): string {
  const listed = (names: readonly string[]) => names.join(t('listSeparator'));
  const said = [t(isPublic ? 'madePublicIn' : 'clearedPublicIn', { identifier, modules: listed(promotion.modules) })];
  if (promotion.context.length > 0) said.push(t(isPublic ? 'promotedContext' : 'unpromotedContext', { names: listed(promotion.context) }));
  said.push(...promotion.sharing.map((sharing) => sharingText(sharing, t)));
  if (promotion.unpublished) said.push(t('unpublishedCited', { names: promotion.unpublished }));
  return said.join(t('sentenceJoin'));
}

/** Whether it changed more than the mark in the module chosen: said in a popup too (UT3). */
export function promotionSaid(promotion: Promotion): boolean {
  return promotion.modules.length > 1 || promotion.context.length > 0 || promotion.sharing.length > 0 || promotion.unpublished !== undefined;
}

/**
 * Whether each module of `modules`, a node's `publicIn`, publishes it once
 * the mark is set to `to` in the one at `at` (W107): set, it is published
 * from the outermost that does so already out to that one; cleared, no
 * longer in that one nor in any around it.
 */
export function publicAfter(modules: readonly Pick<PublicModule, 'public'>[], at: number, to: boolean): boolean[] {
  if (!to) return modules.map((module, index) => module.public && index < at);
  const from = modules.slice(0, at + 1).map((module) => module.public).lastIndexOf(true);
  return modules.map((module, index) => module.public || (index > from && index <= at));
}

/** What setting the mark to `to` in the module at `at` of a node's `publicIn` changes. */
export function promotionOf(modules: readonly PublicModule[], at: number, to: boolean, t: T): Promotion {
  const chosen = modules[at];
  const after = publicAfter(modules, at, to);
  return {
    modules: modules.filter((module, index) => module.public !== after[index]).map((module) => module.identifier),
    context: chosen.with,
    sharing: to
      ? chosen.narrowing.map(({ module, affected, references }) => ({
          module,
          narrowed: true,
          cited: citerNames(affected, t) || undefined,
          references: citerNames(references, t) || undefined,
        }))
      : chosen.widening.map((module) => ({ module, narrowed: false })),
    unpublished: citerNames(chosen.unpublished, t) || undefined,
  };
}

/**
 * The modules that making the node of `before` public as `after` has it
 * gave a first interface, with the away elements each narrowing names: by
 * the outermost module it became public in, where it has several (W107).
 */
export function narrowedBy(before: ElementDetails, after: ElementDetails): ElementDetails['publicIn'][number]['narrowing'] {
  if (before.publicIn.length > 0) return before.publicIn.filter((module, index) => !module.public && after.publicIn[index]?.public).at(-1)?.narrowing ?? [];
  return !before.public && after.public && before.publicNarrowing ? [before.publicNarrowing] : [];
}

/**
 * The modules that share everything again since the node of `before` is no
 * longer public as `after` has it: the next mark would narrow them, so they
 * have no interface now. Not read from what clearing this one mark alone
 * would do: several cleared together leave an interface with nothing (#1771).
 */
function widenedBy(before: ElementDetails, after: ElementDetails): string[] {
  if (before.publicIn.length > 0) {
    const shared = new Set(after.publicIn.flatMap((module) => module.narrowing.map((narrowing) => narrowing.module)));
    return before.publicIn.filter((module, index) => module.public && !after.publicIn[index]?.public && shared.has(module.identifier)).map((module) => module.identifier);
  }
  return before.public && !after.public && after.publicNarrowing ? [after.publicNarrowing.module] : [];
}

/**
 * What accepting proposals changed in modules' sharing (MX16, #753): for
 * each node a `setPublic` of theirs names, read before and after, a module
 * given its first interface, with the away elements then reported, or one
 * whose interface went, which shares everything again. `reported` says
 * whether an away element is reported after the accept, and `changedGoals`
 * whether a module reference stands for other goals than before it: it is
 * named once, in the innermost module narrowed that changes it.
 */
export function sharingChanged(
  marked: readonly { before: ElementDetails | null; after: ElementDetails | null }[],
  reported: (citer: RemovalCiter) => boolean,
  changedGoals: (reference: RemovalCiter) => boolean,
  t: T,
): ModuleSharing[] {
  const changed = new Map<string, { narrowed: boolean; depth: number; citers: RemovalCiter[]; references: RemovalCiter[] }>();
  for (const { before, after } of marked) {
    if (!before || !after) continue;
    for (const { module, affected, references } of narrowedBy(before, after)) {
      // A node's modules are listed from its own out.
      const depth = before.publicIn.length - before.publicIn.findIndex((each) => each.identifier === module);
      const held = changed.get(module) ?? { narrowed: true, depth, citers: [], references: [] };
      for (const citer of affected) if (!held.citers.some((each) => each.id === citer.id)) held.citers.push(citer);
      for (const reference of references) if (!held.references.some((each) => each.id === reference.id)) held.references.push(reference);
      changed.set(module, held);
    }
    for (const module of widenedBy(before, after)) if (!changed.has(module)) changed.set(module, { narrowed: false, depth: 0, citers: [], references: [] });
  }
  const innermost = new Map<string, { module: string; depth: number }>();
  for (const [module, { depth, references }] of changed) {
    for (const { id } of references) if ((innermost.get(id)?.depth ?? -1) < depth) innermost.set(id, { module, depth });
  }
  return [...changed].map(([module, { narrowed, citers, references }]) => {
    const cited = citerNames(citers.filter(reported), t);
    const changedReferences = citerNames(references.filter((reference) => changedGoals(reference) && innermost.get(reference.id)?.module === module), t);
    return narrowed ? { module, narrowed, cited: cited || undefined, references: changedReferences || undefined } : { module, narrowed };
  });
}
