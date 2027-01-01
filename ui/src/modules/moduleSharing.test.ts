import { describe, expect, it } from 'vitest';
import type { ElementDetails, PublicModule, RemovalCiter } from '../core/Core';
import { translate } from '../i18n/messages';
import { citerNames } from '../diagram/addMenu';
import { promotionOf, promotionSaid, promotionText, publicAfter, sharingChanged, sharingText } from './moduleSharing';

const en = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('en', key, values);
const ja = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('ja', key, values);

const steering: RemovalCiter = { id: 'away_steering', kind: 'goal', identifier: 'SG1', module: 'Vehicle' };
const braking: RemovalCiter = { id: 'away_braking', kind: 'goal', identifier: 'BG2', module: 'Vehicle' };
const node = (id: string, isPublic: boolean, more: Partial<ElementDetails> = {}) =>
  ({ id, identifier: id, public: isPublic, publicNarrowing: null, publicWidening: null, publicIn: [], ...more }) as unknown as ElementDetails;
const everyone = () => true;

describe('what a public mark changes in a module’s sharing, said with an accept (MX16, #753)', () => {
  it('names the module a first public mark narrows, and the away elements then reported', () => {
    const before = node('SSn1', false, { publicNarrowing: { module: 'Steering', affected: [steering], references: [] } });
    const changed = sharingChanged([{ before, after: node('SSn1', true) }], everyone, everyone, en);
    expect(changed).toEqual([{ module: 'Steering', narrowed: true, cited: 'SG1 (Vehicle)' }]);
    expect(sharingText(changed[0], en)).toBe('Steering now shares only its public elements. Away elements reported: SG1 (Vehicle).');
    expect(sharingText(changed[0], ja)).toBe('Steering は公開要素だけを共有します。報告される外部要素: SG1 (Vehicle)。');
  });

  it('leaves out an away element whose element the same accept made public too, and says a module once', () => {
    const one = node('SSn1', false, { publicNarrowing: { module: 'Steering', affected: [steering, braking], references: [] } });
    const two = node('SG2', false, { publicNarrowing: { module: 'Steering', affected: [steering], references: [] } });
    const changed = sharingChanged(
      [
        { before: one, after: node('SSn1', true) },
        { before: two, after: node('SG2', true) },
      ],
      (citer) => citer.id !== 'away_steering',
      everyone,
      en,
    );
    expect(changed).toEqual([{ module: 'Steering', narrowed: true, cited: 'BG2 (Vehicle)' }]);
    // None reported: the module is still said narrowed.
    const none = sharingChanged([{ before: two, after: node('SG2', true) }], () => false, everyone, en);
    expect(none).toEqual([{ module: 'Steering', narrowed: true, cited: undefined }]);
    expect(sharingText(none[0], en)).toBe('Steering now shares only its public elements.');
  });

  it('names the module references that stand for other goals after the accept, and none it left as they were (V16, #1771)', () => {
    const reference: RemovalCiter = { id: 'ref_steering', kind: 'moduleReference', identifier: 'Steering', module: 'Vehicle' };
    const before = node('SG2', false, { publicNarrowing: { module: 'Steering', affected: [], references: [reference] } });
    const changed = sharingChanged([{ before, after: node('SG2', true) }], everyone, everyone, en);
    expect(changed).toEqual([{ module: 'Steering', narrowed: true, cited: undefined, references: 'Steering (Vehicle)' }]);
    expect(sharingText(changed[0], en)).toBe('Steering now shares only its public elements. Module references whose goals changed: Steering (Vehicle).');
    expect(sharingText(changed[0], ja)).toBe('Steering は公開要素だけを共有します。表すゴールが変わったモジュール参照: Steering (Vehicle)。');
  });

  it('names a reference two marks change once, in the innermost module narrowed (#1771)', () => {
    const reference: RemovalCiter = { id: 'ref_inner', kind: 'moduleReference', identifier: 'Inner', module: 'Vehicle' };
    const module = (identifier: string, isPublic: boolean, narrows: boolean) => ({
      identifier,
      public: isPublic,
      widening: [],
      narrowing: narrows ? [{ module: identifier, affected: [], references: [reference] }] : [],
    });
    const publicIn = (...modules: object[]) => ({ publicIn: modules }) as unknown as Partial<ElementDetails>;
    // One of Other made public in Outer, which holds it and Inner; one of Inner in Inner.
    const other = {
      before: node('OG1', true, publicIn(module('Other', true, false), module('Outer', false, true))),
      after: node('OG1', true, publicIn(module('Other', true, false), module('Outer', true, false))),
    };
    const inner = {
      before: node('ISn1', false, publicIn(module('Inner', false, true), module('Outer', false, false))),
      after: node('ISn1', true, publicIn(module('Inner', true, false), module('Outer', false, false))),
    };
    for (const marks of [
      [other, inner],
      [inner, other],
    ]) {
      const changed = sharingChanged(marks, everyone, everyone, en);
      expect(changed.find((each) => each.module === 'Inner')?.references).toBe('Inner (Vehicle)');
      expect(changed.find((each) => each.module === 'Outer')).toEqual({ module: 'Outer', narrowed: true, cited: undefined, references: undefined });
    }
  });

  it('names a module whose last public marks went together (#1771)', () => {
    // Neither alone would have left its interface with nothing.
    const cleared = (id: string) => ({
      before: node(id, true),
      after: node(id, false, { publicNarrowing: { module: 'Steering', affected: [], references: [] } }),
    });
    expect(sharingChanged([cleared('SG1'), cleared('SG2')], everyone, everyone, en)).toEqual([{ module: 'Steering', narrowed: false }]);
    // The same of a node with a module around its own.
    const at = (isPublic: boolean, narrows: boolean) =>
      node('IG1', false, { publicIn: [{ identifier: 'Inner', public: isPublic, widening: [], narrowing: narrows ? [{ module: 'Inner', affected: [], references: [] }] : [] }] } as unknown as Partial<ElementDetails>);
    expect(sharingChanged([{ before: at(true, false), after: at(false, true) }], everyone, everyone, en)).toEqual([{ module: 'Inner', narrowed: false }]);
    // Another mark keeps the interface: nothing is shared again.
    expect(sharingChanged([{ before: at(true, false), after: at(false, false) }], everyone, everyone, en)).toEqual([]);
  });

  it('names a module whose last public mark went, which shares everything again', () => {
    const before = node('SG1', true, { publicWidening: 'Steering' });
    const after = node('SG1', false, { publicNarrowing: { module: 'Steering', affected: [], references: [] } });
    const changed = sharingChanged([{ before, after }], everyone, everyone, en);
    expect(changed).toEqual([{ module: 'Steering', narrowed: false }]);
    expect(sharingText(changed[0], en)).toBe('Steering shares all its elements again.');
  });

  it('says nothing of a mark that changed no module’s sharing, or that the accept did not make', () => {
    // Braking has an interface already: the mark only adds to it.
    expect(sharingChanged([{ before: node('BG2', false), after: node('BG2', true) }], everyone, everyone, en)).toEqual([]);
    // Not made after all, or a node the case does not hold.
    const narrowing = { module: 'Steering', affected: [steering], references: [] };
    expect(sharingChanged([{ before: node('SSn1', false, { publicNarrowing: narrowing }), after: node('SSn1', false, { publicNarrowing: narrowing }) }], everyone, everyone, en)).toEqual([]);
    expect(sharingChanged([{ before: null, after: node('X', true) }], everyone, everyone, en)).toEqual([]);
  });
});

describe('a node public in several modules (W107, #1361)', () => {
  const at = (identifier: string, isPublic: boolean, more: Partial<PublicModule> = {}): PublicModule => ({
    module: `pkg_${identifier.toLowerCase()}`,
    identifier,
    public: isPublic,
    refusal: null,
    citedBy: [],
    narrowing: [],
    widening: [],
    unpublished: [],
    with: [],
    ...more,
  });

  it('is published from the outermost module that does so out to the one chosen, and cleared from it out', () => {
    const none = [at('Sensors', false), at('Platform', false), at('Vehicle', false)];
    expect(publicAfter(none, 1, true)).toEqual([true, true, false]);
    expect(publicAfter([at('Sensors', true), at('Platform', false), at('Vehicle', false)], 2, true)).toEqual([true, true, true]);
    // An outer interface that cites the element itself: the one in it stays without it.
    expect(publicAfter([at('Sensors', false), at('Platform', true), at('Vehicle', false)], 2, true)).toEqual([false, true, true]);
    expect(publicAfter([at('Sensors', true), at('Platform', true), at('Vehicle', true)], 1, false)).toEqual([true, false, false]);
  });

  it('says the modules, the context with it and what each module then shares', () => {
    const narrowing = [
      { module: 'Sensors', affected: [], references: [] },
      { module: 'Platform', affected: [steering], references: [] },
    ];
    const set = promotionOf([at('Sensors', false), at('Platform', false, { narrowing, with: ['C1', 'A1'] })], 1, true, en);
    expect(promotionText('G1', true, set, en)).toBe(
      'G1 made public in Sensors, Platform. Its context is public there too: C1, A1. Sensors now shares only its public elements. Platform now shares only its public elements. Away elements reported: SG1 (Vehicle).',
    );
    const citer = { id: 'away', kind: 'goal' as const, identifier: 'G1', module: 'Operations' };
    const ended = promotionOf([at('Sensors', true), at('Platform', true, { unpublished: [citer] })], 1, false, en);
    expect(ended.unpublished).toBe(citerNames([citer], en));
    expect(promotionSaid(ended)).toBe(true);
    expect(promotionText('G1', false, ended, en)).toContain(`Away elements that now cite what is not public: ${ended.unpublished}.`);
    const cleared = promotionOf([at('Sensors', true), at('Platform', true, { widening: ['Platform'], with: ['C1'] })], 1, false, en);
    expect(promotionText('G1', false, cleared, en)).toBe('G1 is no longer public in Platform. Its context is withdrawn from the outer modules: C1. Platform shares all its elements again.');
    expect(promotionText('G1', false, cleared, ja)).toBe('G1 を Platform で非公開にしました。外側のモジュールでは、そのコンテキストの公開も取り消しました: C1。Platform はすべての要素を再び共有します。');
  });

  it('names what an accept narrows by the outermost module it is newly public in', () => {
    const before = node('G1', true, { publicIn: [at('Sensors', true), at('Platform', false, { narrowing: [{ module: 'Platform', affected: [steering], references: [] }] })] });
    const after = node('G1', true, { publicIn: [at('Sensors', true), at('Platform', true, { widening: ['Platform'] })] });
    expect(sharingChanged([{ before, after }], everyone, everyone, en)).toEqual([{ module: 'Platform', narrowed: true, cited: 'SG1 (Vehicle)' }]);
    expect(sharingChanged([{ before: after, after: before }], everyone, everyone, en)).toEqual([{ module: 'Platform', narrowed: false }]);
    expect(sharingChanged([{ before, after: before }], everyone, everyone, en)).toEqual([]);
  });
});
