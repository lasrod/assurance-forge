// What a public mark changes in what a module shares (MX16 of the modular
// plan), said when the mark is made: from the menu, from Element Properties,
// or by accepting a proposal that sets it (#753).

import type { ElementDetails, RemovalCiter } from '../core/Core';
import { citerNames } from '../diagram/addMenu';
import type { MessageKey } from '../i18n/messages';
import type { ModuleSharing } from '../document/documentState';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** How a module's sharing changed, in a sentence (MX16). */
export function sharingText(sharing: ModuleSharing, t: T): string {
  if (!sharing.narrowed) return t('moduleSharedAgain', { module: sharing.module });
  return sharing.cited ? t('moduleNarrowedCited', { module: sharing.module, names: sharing.cited }) : t('moduleNarrowed', { module: sharing.module });
}

/**
 * What accepting proposals changed in modules' sharing (MX16, #753): for
 * each node a `setPublic` of theirs names, read before and after, a module
 * given its first interface, with the away elements then reported, or one
 * whose interface went, which shares everything again. `reported` says
 * whether an away element is reported after the accept.
 */
export function sharingChanged(
  marked: readonly { before: ElementDetails | null; after: ElementDetails | null }[],
  reported: (citer: RemovalCiter) => boolean,
  t: T,
): ModuleSharing[] {
  const changed = new Map<string, { narrowed: boolean; citers: RemovalCiter[] }>();
  for (const { before, after } of marked) {
    if (!before || !after) continue;
    if (!before.public && after.public && before.publicNarrowing) {
      const module = before.publicNarrowing.module;
      const held = changed.get(module) ?? { narrowed: true, citers: [] };
      for (const citer of before.publicNarrowing.affected) if (!held.citers.some((each) => each.id === citer.id)) held.citers.push(citer);
      changed.set(module, held);
    } else if (before.public && !after.public && before.publicWidening && after.publicNarrowing) {
      if (!changed.has(before.publicWidening)) changed.set(before.publicWidening, { narrowed: false, citers: [] });
    }
  }
  return [...changed].map(([module, { narrowed, citers }]) => {
    const cited = citerNames(citers.filter(reported), t);
    return narrowed ? { module, narrowed, cited: cited || undefined } : { module, narrowed };
  });
}
