// @vitest-environment happy-dom
//
// Escape in a text field (#861): it puts back the element's text and keeps
// the focus in the field, as DATUM's draft and commit has it; a second
// Escape, with nothing to put back, goes on to the panel. The browser check
// is in e2e/editing.spec.ts.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { isMac } from './shortcuts';
import type { TextOutcome } from './textDraft';
import { TextProperty } from './TextProperty';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let panel: HTMLElement;
let host: HTMLElement;
let root: Root;
// What reached the panel: Escape presses the field let through.
let panelKeys: string[];
let commits: string[];

beforeEach(() => {
  // The panel around the field: React listens at its root, inside it.
  panel = document.createElement('div');
  panel.addEventListener('keydown', (event) => panelKeys.push(event.key));
  host = document.createElement('div');
  panel.append(host);
  document.body.append(panel);
  root = createRoot(host);
  panelKeys = [];
  commits = [];
});

afterEach(() => {
  act(() => root.unmount());
  panel.remove();
});

const onCommit = vi.fn(async (text: string): Promise<TextOutcome> => {
  commits.push(text);
  return 'applied';
});

function show(multiline = false) {
  act(() => root.render(<TextProperty label="Name" value="Braking is safe" onCommit={onCommit} hint="" multiline={multiline} data-testid="field" />));
  const field = host.querySelector('[data-testid="field"]') as HTMLInputElement | HTMLTextAreaElement;
  field.focus();
  return field;
}

async function type(field: HTMLInputElement | HTMLTextAreaElement, text: string) {
  await act(async () => {
    const prototype = field instanceof HTMLTextAreaElement ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
    Object.getOwnPropertyDescriptor(prototype, 'value')?.set?.call(field, text);
    field.dispatchEvent(new Event('input', { bubbles: true }));
  });
}

async function escape(field: HTMLElement) {
  let event!: KeyboardEvent;
  await act(async () => {
    event = new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true });
    field.dispatchEvent(event);
  });
  return event;
}

async function press(field: HTMLElement, key: string, shift = false) {
  let event!: KeyboardEvent;
  await act(async () => {
    event = new KeyboardEvent('keydown', { key, shiftKey: shift, ctrlKey: !isMac(), metaKey: isMac(), bubbles: true, cancelable: true });
    field.dispatchEvent(event);
  });
  return event;
}

async function leave(field: HTMLElement) {
  await act(async () => {
    field.blur();
  });
}

describe('Escape in a text field', () => {
  for (const multiline of [false, true]) {
    const kind = multiline ? 'prose' : 'a single line';
    it(`puts back the text and keeps the focus in ${kind}`, async () => {
      const field = show(multiline);
      await type(field, 'Not kept');
      const event = await escape(field);
      expect(field.value).toBe('Braking is safe');
      expect(document.activeElement).toBe(field);
      expect(event.defaultPrevented).toBe(true);
      // The first press is the field's alone.
      expect(panelKeys).toEqual([]);
    });
  }

  it('lets a second Escape, with nothing to put back, go on to the panel', async () => {
    const field = show();
    await type(field, 'Not kept');
    await escape(field);
    const second = await escape(field);
    expect(second.defaultPrevented).toBe(false);
    expect(panelKeys).toEqual(['Escape']);
    expect(document.activeElement).toBe(field);
  });

  it('puts the text back as an edit of the field’s own, the old text selected and replaced', async () => {
    const field = show();
    await type(field, 'Not kept');
    const calls: [string, unknown][] = [];
    const execCommand = vi.fn((command: string, _ui?: boolean, value?: string) => {
      calls.push([command, field.value.slice(field.selectionStart ?? 0, field.selectionEnd ?? 0)]);
      return command === 'insertText' && value !== undefined;
    });
    const before = document.execCommand;
    document.execCommand = execCommand as typeof document.execCommand;
    try {
      await escape(field);
    } finally {
      document.execCommand = before;
    }
    expect(execCommand).toHaveBeenCalledWith('insertText', false, 'Braking is safe');
    // What was typed was selected, so the text replaces it.
    expect(calls).toEqual([['insertText', 'Not kept']]);
    expect(field.value).toBe('Braking is safe');
  });

  it('leaves undo and redo to the browser, after Escape and after typing undone', async () => {
    const field = show();
    await type(field, 'Not kept');
    await escape(field);
    expect((await press(field, 'z')).defaultPrevented).toBe(false);
    expect((await press(field, 'y')).defaultPrevented).toBe(false);
    expect((await press(field, 'z', true)).defaultPrevented).toBe(false);
    // Typed, then deleted back to the element's text.
    await type(field, 'Braking is safex');
    await type(field, 'Braking is safe');
    expect((await press(field, 'z')).defaultPrevented).toBe(false);
    expect((await press(field, 'z', true)).defaultPrevented).toBe(false);
    // Right after Enter applied it.
    await type(field, 'Braking is always safe');
    await press(field, 'Enter');
    expect(commits).toEqual(['Braking is always safe']);
    expect((await press(field, 'z')).defaultPrevented).toBe(false);
  });

  it('applies nothing when the field is left after Escape', async () => {
    const field = show();
    await type(field, 'Not kept');
    await escape(field);
    await leave(field);
    expect(commits).toEqual([]);
  });

  it('applies what is typed after Escape', async () => {
    const field = show();
    await type(field, 'Not kept');
    await escape(field);
    await type(field, 'Braking is always safe');
    await leave(field);
    expect(commits).toEqual(['Braking is always safe']);
  });
});
