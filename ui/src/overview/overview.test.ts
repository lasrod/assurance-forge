// The overview's lists and table (#1488), from the core's figures and the
// outline: what is listed first, what a claim holds, and where a review
// goes on in a case too large for pictures.

import { describe, expect, it } from 'vitest';
import type { OutlineRow, Overview, OverviewElement } from '../core/Core';
import { Case, firstOf, NOT_FINISHED, PICTURE_MOST, TO_RESOLVE, countsOf, toResolve } from './overview';

const row = (id: string, level: number, kind: OutlineRow['kind'] = 'goal', more: Partial<OutlineRow> = {}) =>
  ({ id, level, kind, identifier: id.toUpperCase(), name: null, statement: null, reference: false, away: null, ...more }) as OutlineRow;
const element = (id: string, module = 'm', more: Partial<OverviewElement> = {}): OverviewElement => ({
  id,
  module,
  notJudged: false,
  errors: 0,
  warnings: 0,
  findings: 0,
  unanswered: false,
  gap: null,
  incomplete: [],
  review: 'never',
  changed: false,
  ...more,
});
const overviewOf = (elements: OverviewElement[]): Overview => ({
  revision: 1,
  reviewRevision: 0,
  unplacedErrors: 0,
  unplacedWarnings: 0,
  counts: countsOf(elements),
  modules: [...new Set(elements.map((each) => each.module!))].map((id) => ({
    id,
    identifier: id,
    counts: countsOf(elements.filter((each) => each.module === id)),
  })),
  elements,
});
const said = (read: Case, which: typeof TO_RESOLVE | typeof NOT_FINISHED) => read.items(which).map((item) => `${item.concern} ${item.row.id}`);
const ids = (claims: { row: OutlineRow }[]) => claims.map((claim) => claim.row.id);

describe('the overview', () => {
  it('holds an ACP’s description with the node its line leaves (#1595)', () => {
    const outline = [row('g1', 1), row('g2', 2), row('g3', 2)];
    const described = { id: 'a', identifier: 'ACP1', from: ['g2'], name: null, nameLanguage: null, statement: 'By HAZOP.', statementLanguage: 'en' };
    const read = new Case(overviewOf([element('g1'), element('g2'), element('g3', 'm', { findings: 1 }), element('a', 'm', { findings: 1 })]), outline, [described]);
    expect(said(read, TO_RESOLVE)).toEqual(['finding a', 'finding g3']);
    expect(read.claim('g2').nodes).toEqual(['g2', 'a']);
    expect(read.claim('g3').nodes).toEqual(['g3']);
    expect(read.claim('g1').counts.never).toBe(4);
    // On lines from two nodes, it is in the branch of each, once in the case's, and after the first of them.
    const shared = new Case(read.overview, outline, [{ ...described, from: ['g3', 'g2'] }]);
    expect(shared.claim('g2').nodes).toEqual(['g2', 'a']);
    expect(shared.claim('g3').nodes).toEqual(['g3', 'a']);
    expect(shared.claim('g1').counts.never).toBe(4);
    expect(said(shared, TO_RESOLVE)).toEqual(['finding a', 'finding g3']);
    // What is left to review may be the description alone.
    const rest = overviewOf([element('g1', 'm', { review: 'reviewed' }), element('g2', 'm', { review: 'reviewed' }), element('g3', 'm', { review: 'reviewed' }), element('a')]);
    expect(new Case(rest, outline, [described]).next()?.nodes).toContain('a');
  });

  it('lists by concern, errors and decided gaps first, then in the argument’s order', () => {
    const outline = [row('g1', 1), row('g2', 2), row('g3', 2), row('s1', 3, 'solution')];
    const read = new Case(
      overviewOf([
        // The document's order is not the argument's.
        element('s1', 'm', { incomplete: ['noLocation'], findings: 1 }),
        element('g3', 'm', { gap: 'undeveloped', warnings: 1 }),
        element('g2', 'm', { incomplete: ['noSupport', 'noText'], findings: 1, errors: 2 }),
        element('g1'),
      ]),
      outline,
    );
    expect(said(read, TO_RESOLVE)).toEqual(['error g2', 'warning g3', 'finding g2', 'finding s1']);
    expect(said(read, NOT_FINISHED)).toEqual(['undeveloped g3', 'noSupport g2', 'noText g2', 'noLocation s1']);
    expect(toResolve(read.overview.counts)).toBe(5);
    // An element lacking two things is incomplete once.
    expect(read.overview.counts).toMatchObject({ gaps: 1, incomplete: 2, never: 4 });
  });

  it('shortens a list to some of each kind, in its order', () => {
    const many = (concern: 'undeveloped' | 'noSupport' | 'noText', count: number) => Array.from({ length: count }, (_, at) => ({ concern, row: row(`${concern}${at}`, 1) }));
    const first = firstOf([...many('undeveloped', 79), ...many('noSupport', 2), ...many('noText', 1)], 5);
    expect(first.map((item) => item.row.id)).toEqual(['undeveloped0', 'undeveloped1', 'undeveloped2', 'noSupport0', 'noText0']);
    expect(firstOf(many('noText', 5), 5)).toHaveLength(5);
  });

  it('counts under a claim what its own module holds, an element shown twice once', () => {
    const outline = [
      row('g1', 1),
      row('st', 2, 'strategy'),
      row('g2', 3),
      row('sn', 4, 'solution'),
      row('g3', 3),
      row('sn', 4, 'solution', { reference: true }),
      row('other', 3),
    ];
    const read = new Case(overviewOf([element('g1'), element('st'), element('g2'), element('sn', 'm', { review: 'reviewed' }), element('g3'), element('other', 'n')]), outline);
    expect(read.claim('g1').counts).toMatchObject({ elements: 5, reviewed: 1, never: 4 });
    // The module's only top goal says no more than the module: its claims are shown.
    expect(ids(read.claimsOf('m'))).toEqual(['g2', 'g3']);
    // A goal under another module's is a claim of its own module.
    expect(ids(read.claimsOf('n'))).toEqual(['other']);
  });

  it('suggests the first claim never reviewed, of one too large for a picture the first under it', () => {
    const outline = [row('g1', 1)];
    const elements = [element('g1', 'm', { review: 'reviewed' })];
    for (const branch of ['a', 'b']) {
      outline.push(row(branch, 2));
      elements.push(element(branch, 'm', { review: 'reviewed' }));
      for (let at = 0; at < PICTURE_MOST - 10; at += 1) {
        outline.push(row(`${branch}${at}`, 3, 'solution'));
        elements.push(element(`${branch}${at}`, 'm', { review: branch === 'a' ? 'reviewed' : 'never' }));
      }
    }
    const read = new Case(overviewOf(elements), outline);
    expect(read.pictured).toBe(false);
    expect(read.next()?.row.id).toBe('b');
    const done = new Case(overviewOf(elements.map((each) => ({ ...each, review: 'reviewed' }))), outline);
    expect(done.next()).toBeNull();
  });

  it('suggests a claim under the one reviewed already, or that one when nothing under it is a claim', () => {
    const outline = [row('g1', 1), row('g2', 2), row('g3', 2), row('sn', 3, 'solution')];
    const reviewed = { review: 'reviewed' } as const;
    expect(new Case(overviewOf([element('g1', 'm', reviewed), element('g2', 'm', reviewed), element('g3'), element('sn')]), outline).next()?.row.id).toBe('g3');
    expect(new Case(overviewOf([element('g1', 'm', reviewed), element('g2', 'm', reviewed), element('g3', 'm', reviewed), element('sn')]), outline).next()?.row.id).toBe('g3');
  });

  it('reads an outline and figures of two revisions without failing', () => {
    const read = new Case(overviewOf([element('g1'), element('gone', 'm', { errors: 1 })]), [row('g1', 1), row('new', 2)]);
    expect(said(read, TO_RESOLVE)).toEqual([]);
    expect(read.next()?.nodes).toEqual(['g1']);
  });
});
