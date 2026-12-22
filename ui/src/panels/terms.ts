// The terms a node's statement uses (L6 of the terminology plan), from what
// the core found (L4): each once, in the order the statement first uses it.

import type { Glossary, GlossaryTerm, TermUses } from '../core/Core';

/** The terms the statement of `node` uses, each once, in order of first use; a term the glossary no longer has is left out. */
export function statementTerms(uses: TermUses | null, glossary: Glossary | null, node: string): GlossaryTerm[] {
  const found = uses?.nodes.find((each) => each.node === node);
  if (!found || !glossary) return [];
  const byId = new Map(glossary.packages.flatMap((entry) => entry.terms.map((term) => [term.id, term] as const)));
  const seen = new Set<string>();
  const terms: GlossaryTerm[] = [];
  for (const use of found.uses) {
    const term = byId.get(use.term);
    if (!term || seen.has(term.id)) continue;
    seen.add(term.id);
    terms.push(term);
  }
  return terms;
}

/** Whether the glossary has any term at all. */
export function hasTerms(glossary: Glossary | null): boolean {
  return glossary?.packages.some((entry) => entry.terms.length > 0) ?? false;
}

/** A term's definition as shown, or null when it has none or only spaces. */
export function definitionOf(term: GlossaryTerm): string | null {
  return term.definition?.trim() ? term.definition : null;
}
