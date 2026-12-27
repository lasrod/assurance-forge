// @vitest-environment happy-dom
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { translate, type MessageKey } from '../i18n/messages';
import { CoversFields, type CoversAnswer, type OnCovers } from './Covers';

const en = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);
const thing = (input: string, key: string | null, version: string | null) => ({ input, key, name: input, nameLanguage: 'en', version });

describe('the fields of what a report covers (#1489)', () => {
  let host: HTMLDivElement;
  let root: Root;
  beforeEach(() => {
    host = document.createElement('div');
    document.body.append(host);
    root = createRoot(host);
  });
  afterEach(() => {
    act(() => root.unmount());
    host.remove();
  });
  const draw = (covers: ReturnType<typeof thing>[], onCovers: OnCovers) =>
    act(() =>
      root.render(
        <CoversFields artifact="ART" label="Covers" report={{ text: 'Report', language: 'en' }} covers={covers} revision={1} waiting={false} onCovers={onCovers} onAdd={() => {}} t={en} />,
      ),
    );
  const row = (id: string) => host.querySelector(`[data-covered="${id}"]`)!;
  const none: OnCovers = async () => ({ outcome: 'unchanged', code: null, publish: null });

  it('types in one known version, and shows several, or a thing with no key, read only', () => {
    draw([thing('Unit', 'unit', '4.2'), thing('Old rig', 'rig', '1'), thing('New rig', 'rig', '2'), thing('Pump', 'pump', '7'), thing('Pump B', 'pump', null), thing('Loose', null, '3')], none);
    const field = (id: string) => row(id).querySelector('input')!;
    expect([field('key:unit').value, field('key:unit').readOnly]).toEqual(['4.2', false]);
    expect([field('key:rig').value, field('key:rig').readOnly]).toEqual(['1, 2', true]);
    // One version is not known: not hidden behind the one that is.
    expect([field('key:pump').value, field('key:pump').readOnly]).toEqual(['7, not known', true]);
    expect([field('id:Loose').value, field('id:Loose').readOnly]).toEqual(['3', true]);
    expect(row('key:rig').querySelector('[data-testid="stop-covering"]')).not.toBeNull();
    // Nothing can name it to the core.
    expect(row('id:Loose').querySelector('[data-testid="stop-covering"]')).toBeNull();
  });

  it('says that the version is not known where it is the only one, also read only (#1769)', () => {
    draw([thing('Unit', 'unit', null), thing('Loose', null, null)], none);
    const field = (id: string) => row(id).querySelector('input')!;
    // Nothing can name it to the core: read only, never blank.
    expect([field('id:Loose').value, field('id:Loose').readOnly]).toEqual(['not known', true]);
    // Typed in, the words are no text of its own, which leaving it would send.
    expect([field('key:unit').value, field('key:unit').placeholder, field('key:unit').readOnly]).toEqual(['', 'not known', false]);
  });

  it('shows the key of things that share a name', () => {
    const twice = ['a', 'b'].map((key) => ({ ...thing(key, key, '1'), name: 'Unit' }));
    draw([...twice, thing('Rig', 'rig', '1')], none);
    expect([...host.querySelectorAll('label')].map((label) => label.textContent)).toEqual(['Unit a version', 'Unit b version', 'Rig version']);
  });

  it('one stopped leaves the focus in the field typed in by then (#1769)', async () => {
    const things = [thing('Unit', 'unit', '1'), thing('Rig', 'rig', '2'), thing('Pump', 'pump', '3')];
    const applied: OnCovers = () => new Promise(() => {});
    draw(things, applied);
    await act(async () => row('key:unit').querySelector<HTMLButtonElement>('[data-testid="stop-covering"]')!.click());
    act(() => row('key:pump').querySelector('input')!.focus());
    draw(things.slice(1), applied);
    expect(document.activeElement).toBe(row('key:pump').querySelector('input'));
  });

  it('sends one stop for a double press', async () => {
    const asked: unknown[] = [];
    let answer: (value: CoversAnswer) => void = () => {};
    draw([thing('Unit', 'unit', '4.2')], (artifact, key, version) => {
      asked.push([artifact, key, version]);
      return new Promise((resolve) => (answer = resolve));
    });
    const stop = row('key:unit').querySelector<HTMLButtonElement>('[data-testid="stop-covering"]')!;
    await act(async () => {
      stop.click();
      stop.click();
    });
    expect(asked).toEqual([['ART', 'unit', null]]);
    // Refused, it can be asked again.
    await act(async () => answer({ outcome: 'refused', code: 'AF-EVID-023', publish: null }));
    await act(async () => stop.click());
    expect(asked).toHaveLength(2);
  });
});
