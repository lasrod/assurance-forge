import { describe, expect, it } from 'vitest';
import type { ElementDetails, RemovalCiter } from '../core/Core';
import { translate } from '../i18n/messages';
import { sharingChanged, sharingText } from './moduleSharing';

const en = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('en', key, values);
const ja = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('ja', key, values);

const steering: RemovalCiter = { id: 'away_steering', kind: 'goal', identifier: 'SG1', module: 'Vehicle' };
const braking: RemovalCiter = { id: 'away_braking', kind: 'goal', identifier: 'BG2', module: 'Vehicle' };
const node = (id: string, isPublic: boolean, more: Partial<ElementDetails> = {}) =>
  ({ id, identifier: id, public: isPublic, publicNarrowing: null, publicWidening: null, ...more }) as unknown as ElementDetails;
const everyone = () => true;

describe('what a public mark changes in a module’s sharing, said with an accept (MX16, #753)', () => {
  it('names the module a first public mark narrows, and the away elements then reported', () => {
    const before = node('SSn1', false, { publicNarrowing: { module: 'Steering', affected: [steering] } });
    const changed = sharingChanged([{ before, after: node('SSn1', true) }], everyone, en);
    expect(changed).toEqual([{ module: 'Steering', narrowed: true, cited: 'SG1 (Vehicle)' }]);
    expect(sharingText(changed[0], en)).toBe('Steering now shares only its public elements. Away elements reported: SG1 (Vehicle).');
    expect(sharingText(changed[0], ja)).toBe('Steering は公開要素だけを共有します。報告される外部要素: SG1 (Vehicle)。');
  });

  it('leaves out an away element whose element the same accept made public too, and says a module once', () => {
    const one = node('SSn1', false, { publicNarrowing: { module: 'Steering', affected: [steering, braking] } });
    const two = node('SG2', false, { publicNarrowing: { module: 'Steering', affected: [steering] } });
    const changed = sharingChanged(
      [
        { before: one, after: node('SSn1', true) },
        { before: two, after: node('SG2', true) },
      ],
      (citer) => citer.id !== 'away_steering',
      en,
    );
    expect(changed).toEqual([{ module: 'Steering', narrowed: true, cited: 'BG2 (Vehicle)' }]);
    // None reported: the module is still said narrowed.
    const none = sharingChanged([{ before: two, after: node('SG2', true) }], () => false, en);
    expect(none).toEqual([{ module: 'Steering', narrowed: true, cited: undefined }]);
    expect(sharingText(none[0], en)).toBe('Steering now shares only its public elements.');
  });

  it('names a module whose last public mark went, which shares everything again', () => {
    const before = node('SG1', true, { publicWidening: 'Steering' });
    const after = node('SG1', false, { publicNarrowing: { module: 'Steering', affected: [] } });
    const changed = sharingChanged([{ before, after }], everyone, en);
    expect(changed).toEqual([{ module: 'Steering', narrowed: false }]);
    expect(sharingText(changed[0], en)).toBe('Steering shares all its elements again.');
  });

  it('says nothing of a mark that changed no module’s sharing, or that the accept did not make', () => {
    // Braking has an interface already: the mark only adds to it.
    expect(sharingChanged([{ before: node('BG2', false), after: node('BG2', true) }], everyone, en)).toEqual([]);
    // Not made after all, or a node the case does not hold.
    const narrowing = { module: 'Steering', affected: [steering] };
    expect(sharingChanged([{ before: node('SSn1', false, { publicNarrowing: narrowing }), after: node('SSn1', false, { publicNarrowing: narrowing }) }], everyone, en)).toEqual([]);
    expect(sharingChanged([{ before: null, after: node('X', true) }], everyone, en)).toEqual([]);
  });
});
