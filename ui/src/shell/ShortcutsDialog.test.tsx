// @vitest-environment happy-dom
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { CANVAS_KEYS } from '../canvas/keys';
import { translate, type MessageKey } from '../i18n/messages';
import { ShortcutsDialog } from './ShortcutsDialog';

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

const shown = (language: 'en' | 'ja', desktop: boolean, mac: boolean) => {
  act(() => root.render(<ShortcutsDialog open t={(key: MessageKey, values) => translate(language, key, values)} desktop={desktop} savesAs={desktop} mac={mac} onClose={() => {}} />));
  return new Map([...document.querySelectorAll('[data-does]')].map((row) => [row.getAttribute('data-does')!, [row.querySelector('dt')!.textContent!, row.querySelector('dd')!.textContent!]]));
};

describe('Help ▸ Keyboard Shortcuts… (#1453)', () => {
  it('lists every key the canvas answers, each said once, in both languages', () => {
    for (const language of ['en', 'ja'] as const) {
      const rows = shown(language, true, false);
      for (const { does } of CANVAS_KEYS) expect(rows.get(does)?.every((text) => text !== ''), does).toBe(true);
      const words = [...rows.values()].map(([word]) => word);
      expect(new Set(words).size).toBe(words.length);
    }
  });

  it('writes the keys as the platform does, and lists New Case’s and Save As’s only where the application has them', () => {
    const windows = shown('en', true, false);
    expect(windows.get('fit')).toEqual(['Fit to view', 'Shift+1']);
    expect(windows.get('remove')?.[1]).toBe('Delete or Backspace');
    expect(windows.get('saveAs')).toEqual(['Save As', 'Ctrl+Shift+S']);
    expect(windows.get('new')?.[1]).toBe('Ctrl+N');
    expect(windows.get('acceptNext')).toEqual(['Accept and open next', 'Ctrl+Enter']);
    expect(windows.get('confirmNext')).toEqual(['Confirm and open next', 'Ctrl+Enter']);
    const mac = shown('en', false, true);
    expect(mac.get('fit')?.[1]).toBe('⇧1');
    expect(mac.get('remove')?.[1]).toBe('Delete');
    expect(mac.has('new')).toBe(false);
    expect(mac.has('saveAs')).toBe(false);
  });
});
