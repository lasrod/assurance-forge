import { describe, expect, it } from 'vitest';
import type { GlossaryPackage } from '../core/Core';
import { packageRows, placesOf, rowFor } from './glossaryTree';

const pkg = (id: string, categories: string[], terms: Record<string, string[]>) =>
  ({
    id,
    categories: categories.map((each) => ({ id: each, name: each })),
    terms: Object.entries(terms).map(([term, named]) => ({ id: term, categories: named.map((each) => ({ id: each, name: each })) })),
  }) as unknown as GlossaryPackage;

const packages = [
  pkg('p1', ['scope', 'risk', 'empty'], { free: [], odd: ['scope'], both: ['risk', 'scope'], hazard: ['risk'], away: ['norm'] }),
  pkg('p2', ['norm'], { iso: [] }),
];
const tree = packageRows(packages);
const places = placesOf(tree);

describe('the Glossary tab’s tree (#1657)', () => {
  it('has the categories first, then the terms in none of its glossary’s, in the file’s order', () => {
    expect([...places.keys()]).toEqual([
      'p:p1', 'c:scope', 't:odd scope', 't:both scope', 'c:risk', 't:both risk', 't:hazard risk', 'c:empty', 't:free', 't:away',
      // A category of one glossary holds no term of another.
      'p:p2', 'c:norm', 't:iso',
    ]);
  });
  it('knows what is above and beside a row', () => {
    expect(places.get('t:both risk')).toEqual({ id: 'both', above: ['c:risk', 'p:p1'], beside: ['t:both risk', 't:hazard risk'] });
    expect(places.get('t:free')?.above).toEqual(['p:p1']);
    expect(places.get('c:risk')?.beside).toEqual(['c:scope', 'c:risk', 'c:empty']);
  });
  it('shows a selection on the row it was chosen on, else on its first', () => {
    expect(rowFor(places, 'both', 't:both risk')).toBe('t:both risk');
    expect(rowFor(places, 'both', 't:odd scope')).toBe('t:both scope');
    expect(rowFor(places, 'both', 't:both gone')).toBe('t:both scope');
    expect(rowFor(places, 'gone', null)).toBeNull();
    expect(rowFor(places, null, 't:free')).toBeNull();
  });
});
