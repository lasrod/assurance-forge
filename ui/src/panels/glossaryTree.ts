// The Glossary tab's tree (#1657): under each glossary its categories, each
// with its terms, then the terms in none of them, all in the file's order.

import type { GlossaryCategory, GlossaryPackage, GlossaryTerm } from '../core/Core';

/**
 * A row of the tree, by SACM id: a glossary, a category or a term. A term in
 * several categories has a row in each, which says the category too: no two
 * rows are alike, and none changes with the term's other categories.
 */
export type Row = `p:${string}` | `c:${string}` | `t:${string}`;

export interface TermRow {
  row: Row;
  term: GlossaryTerm;
}

export interface PackageRows {
  pkg: GlossaryPackage;
  categories: { row: Row; category: GlossaryCategory; terms: TermRow[] }[];
  /** The terms in no category of this glossary; one in another glossary's only is among them. */
  others: TermRow[];
}

export function packageRows(packages: readonly GlossaryPackage[]): PackageRows[] {
  return packages.map((pkg) => {
    const own = new Set(pkg.categories.map((category) => category.id));
    const categories = pkg.categories.map((category) => ({
      row: `c:${category.id}` as Row,
      category,
      terms: pkg.terms.filter((term) => term.categories.some((each) => each.id === category.id)).map((term) => ({ row: `t:${term.id} ${category.id}` as Row, term })),
    }));
    return { pkg, categories, others: pkg.terms.filter((term) => !term.categories.some((each) => own.has(each.id))).map((term) => ({ row: `t:${term.id}` as Row, term })) };
  });
}

/** What a row stands for and where it is. */
export interface Place {
  /** The SACM id it shows. */
  id: string;
  /** The rows above it, the nearest first. */
  above: Row[];
  /** The rows of its kind beside it, itself among them, in order. */
  beside: Row[];
}

/** Every row of the tree, open or not, in the tree's order. */
export function placesOf(tree: readonly PackageRows[]): Map<Row, Place> {
  const places = new Map<Row, Place>();
  const terms = (rows: readonly TermRow[], above: Row[]) => {
    const beside = rows.map((each) => each.row);
    for (const { row, term } of rows) places.set(row, { id: term.id, above, beside });
  };
  const glossaries = tree.map(({ pkg }): Row => `p:${pkg.id}`);
  for (const { pkg, categories, others } of tree) {
    const top: Row = `p:${pkg.id}`;
    places.set(top, { id: pkg.id, above: [], beside: glossaries });
    const beside = categories.map((each) => each.row);
    for (const { row, category, terms: held } of categories) {
      places.set(row, { id: category.id, above: [top], beside });
      terms(held, [row, top]);
    }
    terms(others, [top]);
  }
  return places;
}

/** The row that shows `selected`: the one it was chosen on while that is there, else its first. */
export function rowFor(places: ReadonlyMap<Row, Place>, selected: string | null, chosen: Row | null): Row | null {
  if (selected === null) return null;
  if (chosen !== null && places.get(chosen)?.id === selected) return chosen;
  for (const [row, place] of places) if (place.id === selected) return row;
  return null;
}
