// @vitest-environment happy-dom
//
// Where the focus goes when Use pattern… closes (#1157, WCAG 2.4.3): left
// with nothing as a dialog goes, it is given to where the command was chosen,
// or to the canvas when that has left the page; and nothing is moved while
// the dialog is closed. DATUM's Dialog gives it, by the dialog's returnFocus
// (lasrod/datum-ui#174), a frame after the dialog goes.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, expect, it } from 'vitest';
import { translate, type MessageKey } from './i18n/messages';
import { UsePatternDialog, type UsePatternAsk } from './UsePatternDialog';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLDivElement;
let root: Root;
let canvas: HTMLCanvasElement;
let origin: HTMLButtonElement;

beforeEach(() => {
  canvas = document.createElement('canvas');
  canvas.className = 'af-canvas';
  canvas.tabIndex = 0;
  origin = document.createElement('button');
  origin.textContent = 'Use pattern…';
  host = document.createElement('div');
  document.body.append(canvas, origin, host);
  root = createRoot(host);
});

afterEach(() => {
  act(() => root.unmount());
  host.remove();
  canvas.remove();
  origin.remove();
});

const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);
const refused: UsePatternAsk = { file: 'case.sacm', text: '', result: { kind: 'refused', code: 'AF-PATTERN-001' }, revision: 1, goal: null };

function shown(ask: UsePatternAsk | null, returnTo: HTMLElement | null) {
  act(() =>
    root.render(
      <UsePatternDialog
        returnTo={returnTo}
        ask={ask}
        t={t}
        refusal={() => 'The file is not a pattern file.'}
        preview={() => new Promise(() => undefined)}
        onApply={async () => null}
        onChooseAnother={() => undefined}
        onCancel={() => undefined}
      />,
    ),
  );
}

/** A frame later, when a dialog that went has given the focus back. */
async function aFrameLater() {
  await act(() => new Promise<void>((done) => requestAnimationFrame(() => done())));
}

/** The focus on nothing, as a dialog that went leaves it. */
function lost() {
  (document.activeElement as HTMLElement | null)?.blur();
  expect(document.activeElement).toBe(document.body);
}

it('gives the focus back to where the command was chosen as the dialog goes', async () => {
  shown(refused, origin);
  shown(null, origin);
  await aFrameLater();
  expect(document.activeElement).toBe(origin);
});

it('gives the focus to the canvas when where the command was chosen has left the page', async () => {
  shown(refused, origin);
  // The Patterns panel's list drawn again while the dialog was open.
  origin.remove();
  lost();
  shown(null, origin);
  await aFrameLater();
  expect(document.activeElement).toBe(canvas);
});

it('gives the focus to the canvas when no place was named', async () => {
  shown(refused, null);
  lost();
  shown(null, null);
  await aFrameLater();
  expect(document.activeElement).toBe(canvas);
});

it('moves no focus while the dialog is closed, as the command names where it goes back', async () => {
  shown(null, null);
  lost();
  shown(null, origin);
  await aFrameLater();
  expect(document.activeElement).toBe(document.body);
});
