// @vitest-environment happy-dom
//
// File ▸ Import GSN Metamodel File… (GF-2): the name offered, what refuses
// the file, and each choice and away context listed as it is carried, with
// nothing to decide.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { translate, type MessageKey } from './i18n/messages';
import { ImportDialog, importName, importReason, type ImportAsk } from './ImportDialog';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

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

const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);

function shown(ask: ImportAsk, handlers: { onImport?: () => void; onShow?: (id: string) => void } = {}) {
  act(() =>
    root.render(
      <ImportDialog ask={ask} t={t} downloads={false} onImport={handlers.onImport ?? (() => undefined)} onShow={handlers.onShow ?? (() => undefined)} onCancel={() => undefined} returnFocus={() => null} />,
    ),
  );
  return document.querySelector('[role="dialog"]')!;
}

const ask = (over: Partial<ImportAsk>): ImportAsk => ({ source: 'argument.xmi', listed: [], refused: [], after: null, busy: false, ...over });

describe('importName', () => {
  it('offers the file’s stem as .sacm, never the file’s own name', () => {
    expect(importName('argument.xmi')).toBe('argument.sacm');
    expect(importName('argument.gsn.xmi')).toBe('argument.gsn.sacm');
    expect(importName('argument')).toBe('argument.sacm');
    expect(importName('argument.sacm')).toBe('argument-imported.sacm');
    expect(importName('Argument.SACM')).toBe('Argument-imported.sacm');
  });
});

describe('importReason', () => {
  it('words each code, and names the linked file a save would write over', () => {
    expect(importReason({ code: 'AF-IMPORT-001', element: 'S2', detail: null }, t)).toBe(translate('en', 'AF-IMPORT-001'));
    expect(importReason({ code: 'AF-SAVE-010', element: '', detail: 'other.sacm' }, t)).toContain('other.sacm');
    expect(importReason({ code: 'AF-UNKNOWN-001', element: '', detail: null }, t)).toBe('AF-UNKNOWN-001');
  });
});

it('lists a choice and an away context as each is carried, with Import as its action', () => {
  const onImport = vi.fn();
  const dialog = shown(
    ask({
      listed: [
        { id: 'Ch1', class: 'choice', name: null, nameLanguage: null, statement: '1 of 2', statementLanguage: 'en', cites: null },
        { id: 'AC1', class: 'awayContext', name: 'Away', nameLanguage: 'en', statement: 'Its own text', statementLanguage: 'en', cites: 'C2' },
      ],
    }),
    { onImport },
  );
  expect(dialog.querySelector('.datum-dialog-title, h2')?.textContent).toContain('Import argument.xmi');
  const items = [...dialog.querySelectorAll('[data-testid="import-item"]')];
  expect(items.map((item) => item.getAttribute('data-id'))).toEqual(['Ch1', 'AC1']);
  expect(items[0]?.querySelector('[data-testid="import-carried"]')?.textContent).toBe('Becomes the editor’s own choice.');
  expect(items[1]?.querySelector('[data-testid="import-carried"]')?.textContent).toBe('Cites C2, drawn with C2’s identifier and text.');
  // Its own text kept in the file, not drawn: said so, in the case's language.
  expect(items[1]?.textContent).toContain('Its own text, kept in the new case, not drawn:');
  expect(items[1]?.querySelector('[lang="en"]')?.textContent).toBe('Away');
  // Nothing to decide: no radio, no segmented control.
  expect(dialog.querySelector('input')).toBeNull();
  act(() => (dialog.querySelector('[data-testid="import-confirm"]') as HTMLButtonElement).click());
  expect(onImport).toHaveBeenCalledTimes(1);
});

it('shows each identifier in the diagram', () => {
  const onShow = vi.fn();
  const dialog = shown(ask({ listed: [{ id: 'Ch1', class: 'choice', name: null, nameLanguage: null, statement: null, statementLanguage: null, cites: null }] }), { onShow });
  const link = dialog.querySelector('[aria-label="Ch1: show in the diagram"]') as HTMLButtonElement;
  act(() => link.click());
  expect(onShow).toHaveBeenCalledWith('Ch1');
});

it('refused before anything is made, lists why, and offers only Close', () => {
  const dialog = shown(ask({ refused: [{ code: 'AF-IMPORT-001', element: 'S2', detail: null }, { code: 'AF-IMPORT-002', element: 'G1', detail: 'colour' }] }));
  expect(dialog.textContent).toContain('Cannot import argument.xmi');
  const said = document.getElementById(dialog.getAttribute('aria-describedby')!);
  expect(said?.textContent).toBe('The file is not imported, for 2 reasons.');
  const table = dialog.querySelector('[data-testid="import-refusals"]')!;
  expect(table.textContent).toContain('S2');
  expect(table.textContent).toContain(translate('en', 'AF-IMPORT-001'));
  expect(table.textContent).toContain('colour');
  expect(table.textContent).toContain('AF-IMPORT-002');
  expect(dialog.querySelector('[data-testid="import-confirm"]')).toBeNull();
  expect(dialog.querySelector('[data-testid="import-close"]')).not.toBeNull();
});

it('refused when Import was pressed, says so as an alert above why, and Import stays', () => {
  const dialog = shown(ask({ after: [{ code: 'AF-IMPORT-009', element: '', detail: null }] }));
  const alert = dialog.querySelector('[role="alert"]');
  expect(alert?.textContent).toBe('Not imported: ' + translate('en', 'AF-IMPORT-009'));
  const table = dialog.querySelector('[data-testid="import-refusals"]')!;
  expect(table.textContent).toContain('(the file)');
  expect(table.textContent).toContain(translate('en', 'AF-IMPORT-009'));
  expect(dialog.querySelector('[data-testid="import-confirm"]')).not.toBeNull();
});
