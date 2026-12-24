// @vitest-environment happy-dom
//
// Stop citing (W104, #1380): how the menu and the status name what is no
// longer cited, where the focus goes once it is gone, and that the status
// is said even when the section goes before the core answers.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import type { EditLanguages, EvidenceRow } from '../core/Core';
import { translate, type MessageKey } from '../i18n/messages';
import { citedName, EvidenceSection, nextCited, type StopCitingSaid } from './ElementProperties';
import type { TextOutcome } from './textDraft';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const row = {
  id: 'Sn1',
  identifier: 'Sn1',
  cites: [
    { id: 'RES_named', class: 'Resource', name: 'Field data', nameLanguage: 'en' },
    { id: 'RES_path', class: 'Resource', name: null, nameLanguage: null },
    { id: 'RES_bare', class: 'Resource', name: null, nameLanguage: null },
    { id: 'ART_report', class: 'Artifact', name: '試験報告書', nameLanguage: 'ja' },
    { id: 'ART_bare', class: 'Artifact', name: null, nameLanguage: null },
  ],
  locations: [
    { resource: 'RES_named', text: 'data/field.csv' },
    { resource: 'RES_path', text: 'reports/run.pdf' },
  ],
  artifacts: [
    { artifact: 'ART_report', name: '試験報告書', nameLanguage: 'ja', version: null, date: null, owner: null, status: null },
    { artifact: 'ART_bare', name: null, nameLanguage: null, version: '2', date: null, owner: null, status: null },
  ],
} as unknown as EvidenceRow;

describe('Stop citing (W104, #1380)', () => {
  it('names a Resource by its name, else its location, else its id', () => {
    expect(citedName(row, 'RES_named', true)).toEqual({ text: 'Field data', language: 'en' });
    expect(citedName(row, 'RES_path', true)).toEqual({ text: 'reports/run.pdf', language: undefined });
    expect(citedName(row, 'RES_bare', true)).toEqual({ text: 'RES_bare', language: undefined });
  });

  it('names an Artifact by its name in its language, else its id', () => {
    expect(citedName(row, 'ART_report', false)).toEqual({ text: '試験報告書', language: 'ja' });
    expect(citedName(row, 'ART_bare', false)).toEqual({ text: 'ART_bare', language: undefined });
  });

  it('names the command in both languages', () => {
    expect(translate('en', 'stopCiting')).toBe('Stop citing');
    expect(translate('ja', 'stopCiting')).toBe('引用をやめる');
  });

  it('moves the focus to the next element cited, else the one before, else none', () => {
    const order = ['RES_named', 'RES_path', 'ART_report'];
    expect(nextCited(order, 'RES_named')).toBe('RES_path');
    expect(nextCited(order, 'RES_path')).toBe('ART_report');
    expect(nextCited(order, 'ART_report')).toBe('RES_path');
    expect(nextCited(['RES_named'], 'RES_named')).toBeNull();
    expect(nextCited(order, 'gone')).toBeNull();
  });
});

const en = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);
const opener = { open: () => {}, link: () => ({ onClick: () => {}, opensLabel: '' }) };
const english: EditLanguages = { interface: 'en', english: 'en', second: null, others: [] } as unknown as EditLanguages;
const bilingual: EditLanguages = { interface: 'en', english: 'en', second: 'ja', others: [] } as unknown as EditLanguages;

/** Sn4 citing one Resource, its location in English and Japanese. */
const shared = {
  id: 'Sn4',
  identifier: 'Sn4',
  cites: [{ id: 'RES_shared', class: 'Resource', name: 'Field data', nameLanguage: 'en' }],
  hrefs: [],
  locations: [
    {
      resource: 'RES_shared',
      text: 'field/2026/braking-events.csv',
      texts: { values: [{ lang: 'en', text: 'field/2026/braking-events.csv' }, { lang: 'ja', text: 'field/2026/ja.csv' }], shown: 0 },
    },
  ],
  artifacts: [],
} as unknown as EvidenceRow;

describe('Stop citing in the Evidence section (W104, #1380)', () => {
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

  const section = (
    languages: EditLanguages,
    onStopCiting: (evidence: string, element: string, said: StopCitingSaid) => Promise<{ outcome: TextOutcome; code: string | null; publish: (() => void) | null }>,
    row: EvidenceRow = shared,
    revision = 1,
  ) => (
    <EvidenceSection
      row={row}
      rows={[row]}
      revision={revision}
      onLocation={async () => 'applied'}
      onArtifact={async () => 'applied'}
      onStopCiting={onStopCiting}
      onUndo={() => {}}
      opener={opener}
      waiting={false}
      languages={languages}
      t={en}
    />
  );

  const choose = async () => {
    const command = host.querySelector<HTMLButtonElement>('button[aria-label="Stop citing"]');
    expect(command).not.toBeNull();
    await act(async () => command!.click());
  };

  it('sends one stop for a double press, and says what it did', async () => {
    type Answer = { outcome: TextOutcome; code: string | null; publish: (() => void) | null };
    let answer: (value: Answer) => void = () => {};
    let asked = 0;
    const stopping = () =>
      new Promise<Answer>((resolve) => {
        asked += 1;
        answer = resolve;
      });
    act(() => root.render(section(english, stopping)));
    const command = host.querySelector<HTMLButtonElement>('button[aria-label="Stop citing"]');
    expect(command).not.toBeNull();
    // Twice before the answer, as a double click or a held Enter presses it.
    await act(async () => {
      command!.click();
      command!.click();
    });
    expect(asked).toBe(1);
    let said = 0;
    await act(async () => answer({ outcome: 'applied', code: null, publish: () => (said += 1) }));
    // The edit's revision comes, the resource no longer cited: what it did is said, once.
    act(() => root.render(section(english, stopping, { ...shared, cites: [], locations: [] } as unknown as EvidenceRow, 2)));
    await act(async () => new Promise((resolve) => setTimeout(resolve, 50)));
    expect(said).toBe(1);
  });

  it('offers Stop citing on a location written in two languages', () => {
    act(() => root.render(section(bilingual, async () => ({ outcome: 'applied', code: null, publish: null }))));
    expect(host.querySelectorAll('button[aria-label="Stop citing"]')).toHaveLength(1);
  });

  it('says the status when the section goes before the core answers', async () => {
    let answer: (value: { outcome: TextOutcome; code: string | null; publish: (() => void) | null }) => void = () => {};
    const asked: StopCitingSaid[] = [];
    act(() =>
      root.render(
        section(english, (_evidence, _element, said) => {
          asked.push(said);
          return new Promise((resolve) => (answer = resolve));
        }),
      ),
    );
    await choose();
    expect(asked).toEqual([{ kind: 'evidenceUncited', identifier: 'Sn4', resource: true, name: 'Field data', language: 'en', still: [] }]);
    // Another node selected: the section goes, then the answer comes.
    act(() => root.render(<p>Goal</p>));
    let said = 0;
    await act(async () => answer({ outcome: 'applied', code: null, publish: () => (said += 1) }));
    expect(said).toBe(1);
  });
});
