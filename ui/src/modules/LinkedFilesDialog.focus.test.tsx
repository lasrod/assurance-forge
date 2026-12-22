// @vitest-environment happy-dom
//
// Where the focus goes in Linked files as a file is read and its button goes
// with it (#1257, WCAG 2.4.3). In a browser: e2e/linked-files.spec.ts.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, expect, it } from 'vitest';
import type { LinkedFile } from '../core/Core';
import { translate, type MessageKey } from '../i18n/messages';
import { LinkedFilesDialog } from './LinkedFilesDialog';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);
const file = (document: string, state: LinkedFile['state']) => ({ document, state, citations: 1, code: null, cause: null, path: null, changed: false }) as unknown as LinkedFile;

let host: HTMLElement;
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

/** The dialog of files a to d, those named read. */
const show = (...read: string[]) =>
  act(() =>
    root.render(
      <LinkedFilesDialog
        files={['a', 'b', 'c', 'd'].map((name) => file(name, read.includes(name) ? 'read' : 'unread'))}
        t={t}
        reads={false}
        onRead={() => {}}
        onPick={() => {}}
        onClose={() => {}}
      />,
    ),
  );
const choose = (name: string) => document.querySelector<HTMLElement>(`[data-document="${name}"] [data-testid="linked-choose"]`)!;
const close = () => document.querySelector<HTMLElement>('[data-testid="linked-close"]')!;

it('goes to the next file still to be read, round to the first, and last to Close', () => {
  show();
  choose('b').focus();
  show('b');
  expect(document.activeElement).toBe(choose('c'));
  show('b', 'c');
  expect(document.activeElement).toBe(choose('d'));
  show('b', 'c', 'd');
  expect(document.activeElement).toBe(choose('a'));
  show('a', 'b', 'c', 'd');
  expect(document.activeElement).toBe(close());
});

it('two read at once, goes on from the one the person was at', () => {
  show();
  choose('a').focus();
  choose('c').focus();
  show('a', 'c');
  expect(document.activeElement).toBe(choose('d'));
});

it('stays where the person has gone meanwhile', () => {
  show();
  close().focus();
  show('a');
  expect(document.activeElement).toBe(close());
});
