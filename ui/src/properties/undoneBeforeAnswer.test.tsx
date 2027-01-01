// @vitest-environment happy-dom
//
// The location of evidence and the description of a module hear the revision
// their text made (#1812): undone before its answer, it does not come back.

import { act, type ReactNode } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, expect, it } from 'vitest';
import type { EditLanguages, EvidenceRow, Package } from '../core/Core';
import { translate, type MessageKey } from '../i18n/messages';
import { EvidenceSection } from './ElementProperties';
import { fileShown } from './keptDraft';
import { PackageProperties } from './PackageProperties';
import type { TextOutcome } from './textDraft';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);
const languages: EditLanguages = { interface: 'en', english: 'en', second: null, others: [] };
const texts = { values: [{ lang: 'en', text: 'old' }], shown: 0 };
const row = { id: 'Sn1', identifier: 'Sn1', cites: [{ id: 'R1', class: 'Resource', name: null, nameLanguage: null }], hrefs: [], locations: [{ resource: 'R1', text: 'old', texts }], artifacts: [] } as unknown as EvidenceRow;
const opener = { open: () => {}, link: () => ({ onClick: () => {}, opensLabel: '' }) };

let host: HTMLElement;
let root: Root;
beforeEach(() => {
  fileShown();
  host = document.body.appendChild(document.createElement('div'));
  root = createRoot(host);
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

type Send = (text: string, onMade?: (revision: number) => void) => Promise<TextOutcome>;
const panels: Record<string, (revision: number, send: Send) => ReactNode> = {
  'element-location': (revision, send) => (
    <EvidenceSection
      row={row}
      rows={[row]}
      revision={revision}
      onLocation={(_evidence, _resource, text, _shared, _language, onMade) => send(text, onMade)}
      onArtifact={async () => 'applied'}
      onUndo={() => {}}
      opener={opener as never}
      waiting={false}
      languages={languages}
      t={t}
    />
  ),
  'package-description': (revision, send) => (
    <PackageProperties
      shown={{ package: { id: 'M1', name: 'Module', kind: 'ArgumentPackage', description: texts } as unknown as Package, revision, readOnly: false, onDescription: (text, _language, onMade) => send(text, onMade), onName: async () => 'unchanged', onUndo: () => {} }}
      languages={languages}
      t={t}
    />
  ),
};

it.each(Object.keys(panels))('%s', async (id) => {
  let answer: (outcome: TextOutcome) => void = () => {};
  const sent: string[] = [];
  const send: Send = (text, onMade) => {
    sent.push(text);
    onMade?.(2);
    return new Promise((resolve) => (answer = resolve));
  };
  const draw = (revision: number) => act(async () => root.render(panels[id]!(revision, send)));
  await draw(1);
  const field = host.querySelector<HTMLInputElement | HTMLTextAreaElement>(`[data-testid="${id}"]`)!;
  const type = (text: string) =>
    act(async () => {
      field.focus();
      Object.getOwnPropertyDescriptor(field instanceof HTMLTextAreaElement ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype, 'value')!.set!.call(field, text);
      field.dispatchEvent(new Event('input', { bubbles: true }));
    });
  const key = (name: string) => act(async () => void field.dispatchEvent(new KeyboardEvent('keydown', { key: name, ctrlKey: name === 'Enter', bubbles: true })));
  await type('new');
  await key('Enter');
  expect(sent).toEqual(['new']);
  await draw(3);
  await act(async () => answer('applied'));
  await type('newer');
  await key('Escape');
  expect(field.value).toBe('old');
});
