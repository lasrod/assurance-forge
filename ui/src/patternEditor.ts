// What the pattern editor offers and the case editor does not (pattern
// templates plan, TP19, TP20; W65 of the mapping record). The core decides:
// in a case it refuses adding pattern notation with AF-EDIT-069, and the
// menus then offer only its removal, never an item that would be refused.

import type { ElementDetails, MultiplicityChoices } from './core/Core';

/** The core's refusal of pattern notation added in a case (W65). */
export const PATTERN_ONLY = 'AF-EDIT-069';

/**
 * The node menu's uninstantiated mark (W54): offered to set and clear in a
 * pattern file, and in a case only to clear it. Null where no item is shown:
 * a neutral node or none (AF-EDIT-002, AF-EDIT-011), and in a case a node
 * that is not marked.
 */
export function markOffered(details: Pick<ElementDetails, 'uninstantiated' | 'uninstantiatedRefusal' | 'identifier'> | null) {
  if (!details) return null;
  const refusal = details.uninstantiatedRefusal;
  if (refusal === 'AF-EDIT-002' || refusal === 'AF-EDIT-011' || refusal === PATTERN_ONLY) return null;
  return { marked: details.uninstantiated, identifier: details.identifier };
}

/**
 * A line's Multiplicity (W55): every ball in a pattern file, those refused
 * shown with why; in a case None alone, and only where the node records a
 * ball to remove. Null where the menu shows no Multiplicity at all: in a
 * case also where the core refuses the line outright (several parents, a
 * challenge), since nothing would be removed there.
 */
export function ballsOffered(offered: MultiplicityChoices, pattern: boolean): MultiplicityChoices | null {
  if (pattern) return offered;
  if (!offered.removable) return null;
  return { ...offered, choices: offered.choices.filter((choice) => choice.kind === null) };
}

/**
 * A solid ball's label in Element Properties (W56): typed in a pattern file;
 * in a case shown with Remove label where there is one, and not shown where
 * there is none.
 */
export function labelShown(details: Pick<ElementDetails, 'multiplicity' | 'multiplicityLabel' | 'multiplicityLabelRefusal'>): 'edit' | 'remove' | null {
  if (details.multiplicity !== 'many') return null;
  if (details.multiplicityLabelRefusal === PATTERN_ONLY) return details.multiplicityLabel ? 'remove' : null;
  return 'edit';
}
