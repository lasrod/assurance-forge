import { describe, expect, it } from 'vitest';
import { ariaKeys, CANVAS_KEYS, commandOf, shownKeys } from './keys';

const key = (key: string, code: string, modifiers: Partial<{ shiftKey: boolean; ctrlKey: boolean; metaKey: boolean; altKey: boolean }> = {}) =>
  commandOf({ key, code, shiftKey: false, ctrlKey: false, metaKey: false, altKey: false, ...modifiers });

describe('the canvas keys', () => {
  it('fit, fit the selection and return to 100% with Shift and a digit, by key position', () => {
    expect(key('!', 'Digit1', { shiftKey: true })).toBe('fit');
    // A Japanese or French layout gives other characters on the same keys.
    expect(key('"', 'Digit2', { shiftKey: true })).toBe('fitSelection');
    expect(key('0', 'Digit0', { shiftKey: true })).toBe('actualSize');
    // By place on every layout: Shift+0 types `=` in Sweden, Shift+1 `+` in Switzerland.
    expect(key('=', 'Digit0', { shiftKey: true })).toBe('actualSize');
    expect(key('+', 'Digit1', { shiftKey: true })).toBe('fit');
    expect(key('1', 'Digit1')).toBeNull();
  });

  it('zoom with + and −, and clear with Esc', () => {
    expect(key('+', 'Equal', { shiftKey: true })).toBe('zoomIn');
    expect(key('=', 'Equal')).toBe('zoomIn');
    expect(key('+', 'NumpadAdd')).toBe('zoomIn');
    expect(key('-', 'Minus')).toBe('zoomOut');
    expect(key('Escape', 'Escape')).toBe('clear');
  });

  it('leave Ctrl or ⌘ with + − 0 to the browser', () => {
    expect(key('+', 'Equal', { ctrlKey: true })).toBeNull();
    expect(key('-', 'Minus', { metaKey: true })).toBeNull();
    expect(key('0', 'Digit0', { ctrlKey: true })).toBeNull();
  });

  it('are the Tree’s without modifiers, so Shift with an arrow is left to others', () => {
    expect(['ArrowDown', 'ArrowUp', 'ArrowRight', 'ArrowLeft', 'Home', 'End'].map((each) => key(each, each))).toEqual(['next', 'previous', 'child', 'parent', 'first', 'last']);
    expect(key('ArrowDown', 'ArrowDown', { shiftKey: true })).toBeNull();
  });

  it('go to a line with Alt+↑ and back with Alt+↓, with no other modifier (#1291)', () => {
    expect(key('ArrowUp', 'ArrowUp', { altKey: true })).toBe('line');
    expect(key('ArrowDown', 'ArrowDown', { altKey: true })).toBe('node');
    expect(key('ArrowLeft', 'ArrowLeft', { altKey: true })).toBeNull();
    expect(key('ArrowUp', 'ArrowUp', { altKey: true, shiftKey: true })).toBeNull();
    expect(key('ArrowUp', 'ArrowUp', { altKey: true, ctrlKey: true })).toBeNull();
  });

  it('open the menu, the details, and remove', () => {
    expect(key('F10', 'F10', { shiftKey: true })).toBe('menu');
    expect(key('F10', 'F10')).toBeNull();
    expect(key('ContextMenu', 'ContextMenu')).toBe('menu');
    expect(key('Enter', 'Enter')).toBe('details');
    expect(key('Enter', 'Enter', { shiftKey: true })).toBeNull();
    expect([key('Delete', 'Delete'), key('Backspace', 'Backspace')]).toEqual(['remove', 'remove']);
    expect(key('Delete', 'Delete', { shiftKey: true })).toBeNull();
  });

  it('are named for aria-keyshortcuts, those of a tree left out', () => {
    expect(ariaKeys()).toBe('Alt+ArrowUp Alt+ArrowDown Enter Plus - Shift+1 Shift+2 Shift+0 Escape Shift+F10 ContextMenu Delete Backspace');
  });

  it('are each shown by a name, as the platform writes them', () => {
    for (const mac of [false, true]) for (const { does } of CANVAS_KEYS) expect(shownKeys(does, mac), does).not.toEqual([]);
    expect(shownKeys('line', false)).toEqual(['Alt+↑']);
    expect(shownKeys('line', true)).toEqual(['⌥↑']);
    expect(shownKeys('fit', false)).toEqual(['Shift+1']);
    expect(shownKeys('fit', true)).toEqual(['⇧1']);
    expect(shownKeys('remove', false)).toEqual(['Delete', 'Backspace']);
    expect(shownKeys('remove', true)).toEqual(['Delete']);
  });
});
