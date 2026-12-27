// @vitest-environment happy-dom
//
// A pattern file refused (T10): the dialog is described by why, its whole
// message, and by nothing while it has nothing to say: never by an empty
// paragraph (#1148).

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, expect, it } from 'vitest';
import { translate, type MessageKey } from '../i18n/messages';
import { UsePatternDialog, type UsePatternAsk } from './UsePatternDialog';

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

function shown(ask: UsePatternAsk, words: string) {
  act(() =>
    root.render(
      <UsePatternDialog
        ask={ask}
        t={t}
        refusal={() => words}
        preview={() => new Promise(() => undefined)}
        onApply={async () => null}
        onChooseAnother={() => undefined}
        onCancel={() => undefined}
      />,
    ),
  );
  return document.querySelector('[role="dialog"]')!;
}

const refused = (file: string): UsePatternAsk => ({ file, text: '', result: { kind: 'refused', code: 'AF-PATTERN-001' }, revision: 1, goal: null, instantiate: file === '' });

it('is described by why it is refused', () => {
  const dialog = shown(refused('pattern-use.sacm.xmi'), 'The file is not a pattern file.');
  const said = document.getElementById(dialog.getAttribute('aria-describedby')!);
  expect(said?.textContent).toBe('pattern-use.sacm.xmi cannot be used as a pattern. The file is not a pattern file.');
});

it('is described by nothing, with no empty paragraph, while it has nothing to say', () => {
  const dialog = shown(refused(''), '');
  expect(dialog.hasAttribute('aria-describedby')).toBe(false);
  expect(dialog.querySelector('.datum-dialog-body > p')).toBeNull();
});

it('names the line it is refused for (#1770)', () => {
  const ask = refused('pattern-use.sacm.xmi');
  const dialog = shown({ ...ask, result: { kind: 'refused', code: 'AF-EDIT-145', line: 'G1 – S1, G2' } }, 'A line cannot be built.');
  const said = document.getElementById(dialog.getAttribute('aria-describedby')!);
  expect(said?.textContent).toBe('pattern-use.sacm.xmi cannot be used as a pattern. A line cannot be built. The line: G1 – S1, G2.');
});
