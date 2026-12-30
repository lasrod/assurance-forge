import { describe, expect, it } from 'vitest';
import {
  editShortcut,
  findShortcutOf,
  isApplyShortcut,
  languageShortcutOf,
  isNewCaseShortcut,
  isOpenShortcut,
  newCaseKeyShortcuts,
  newCaseShortcut,
  openKeyShortcuts,
  openShortcut,
  redoShortcut,
  saveAsShortcut,
  saveShortcut,
  saveShortcutOf,
  undoShortcut,
} from './shortcuts';

const key = (event: Partial<KeyboardEvent>) =>
  ({ ctrlKey: false, metaKey: false, shiftKey: false, altKey: false, isComposing: false, repeat: false, key: '', code: '', ...event }) as KeyboardEvent;

describe('the open shortcut', () => {
  it('is Ctrl+O on Windows and Linux, as the menu says', () => {
    expect(openShortcut(false)).toBe('Ctrl+O');
    expect(openKeyShortcuts(false)).toBe('Control+O');
    expect(isOpenShortcut(key({ ctrlKey: true, key: 'o', code: 'KeyO' }), false)).toBe(true);
    expect(isOpenShortcut(key({ ctrlKey: true, key: 'O', code: 'KeyO' }), false)).toBe(true);
    expect(isOpenShortcut(key({ metaKey: true, key: 'o', code: 'KeyO' }), false)).toBe(false);
    expect(isOpenShortcut(key({ key: 'o', code: 'KeyO' }), false)).toBe(false);
    expect(isOpenShortcut(key({ ctrlKey: true, shiftKey: true, key: 'O', code: 'KeyO' }), false)).toBe(false);
  });

  it('is ⌘O on macOS, as the menu says', () => {
    expect(openShortcut(true)).toBe('⌘O');
    expect(openKeyShortcuts(true)).toBe('Meta+O');
    expect(isOpenShortcut(key({ metaKey: true, key: 'o', code: 'KeyO' }), true)).toBe(true);
    expect(isOpenShortcut(key({ ctrlKey: true, key: 'o', code: 'KeyO' }), true)).toBe(false);
  });

  it('finds O by its place on a layout that is not Latin', () => {
    expect(isOpenShortcut(key({ ctrlKey: true, key: '\u0449', code: 'KeyO' }), false)).toBe(true);
    // On a Latin layout the letter decides, wherever it is (AZERTY, Dvorak).
    expect(isOpenShortcut(key({ ctrlKey: true, key: 'r', code: 'KeyO' }), false)).toBe(false);
  });

  it('ignores a held key and an IME that is composing', () => {
    expect(isOpenShortcut(key({ ctrlKey: true, key: 'o', code: 'KeyO', repeat: true }), false)).toBe(false);
    expect(isOpenShortcut(key({ ctrlKey: true, key: 'o', code: 'KeyO', isComposing: true }), false)).toBe(false);
  });
});

describe('the new case shortcut', () => {
  it('is Ctrl+N on Windows and Linux and ⌘N on macOS, as the menu says', () => {
    expect([newCaseShortcut(false), newCaseKeyShortcuts(false)]).toEqual(['Ctrl+N', 'Control+N']);
    expect([newCaseShortcut(true), newCaseKeyShortcuts(true)]).toEqual(['⌘N', 'Meta+N']);
    expect(isNewCaseShortcut(key({ ctrlKey: true, key: 'n', code: 'KeyN' }), false)).toBe(true);
    expect(isNewCaseShortcut(key({ metaKey: true, key: 'n', code: 'KeyN' }), true)).toBe(true);
    expect(isNewCaseShortcut(key({ ctrlKey: true, key: 'n', code: 'KeyN' }), true)).toBe(false);
    expect(isNewCaseShortcut(key({ metaKey: true, key: 'n', code: 'KeyN' }), false)).toBe(false);
    expect(isNewCaseShortcut(key({ key: 'n', code: 'KeyN' }), false)).toBe(false);
  });

  it('is not Ctrl+Shift+N, a held key, an IME composing, or N moved on the layout', () => {
    expect(isNewCaseShortcut(key({ ctrlKey: true, shiftKey: true, key: 'N', code: 'KeyN' }), false)).toBe(false);
    expect(isNewCaseShortcut(key({ ctrlKey: true, key: 'n', code: 'KeyN', repeat: true }), false)).toBe(false);
    expect(isNewCaseShortcut(key({ ctrlKey: true, key: 'n', code: 'KeyN', isComposing: true }), false)).toBe(false);
    expect(isNewCaseShortcut(key({ ctrlKey: true, key: '\u0442', code: 'KeyN' }), false)).toBe(true);
    expect(isNewCaseShortcut(key({ ctrlKey: true, key: 'b', code: 'KeyN' }), false)).toBe(false);
  });
});

describe('the Find shortcuts', () => {
  it('are Ctrl+F, F3 and Shift+F3, and on macOS ⌘F, ⌘G and ⇧⌘G', () => {
    expect(findShortcutOf(key({ ctrlKey: true, key: 'f', code: 'KeyF' }), false)).toBe('find');
    expect(findShortcutOf(key({ key: 'F3', code: 'F3' }), false)).toBe('next');
    expect(findShortcutOf(key({ shiftKey: true, key: 'F3', code: 'F3' }), false)).toBe('previous');
    expect(findShortcutOf(key({ metaKey: true, key: 'f', code: 'KeyF' }), true)).toBe('find');
    expect(findShortcutOf(key({ metaKey: true, key: 'g', code: 'KeyG' }), true)).toBe('next');
    expect(findShortcutOf(key({ metaKey: true, shiftKey: true, key: 'G', code: 'KeyG' }), true)).toBe('previous');
  });

  it('are no other key, nor one an input method is composing with', () => {
    expect(findShortcutOf(key({ ctrlKey: true, shiftKey: true, key: 'F', code: 'KeyF' }), false)).toBeNull();
    expect(findShortcutOf(key({ ctrlKey: true, key: 'f', code: 'KeyF' }), true)).toBeNull();
    expect(findShortcutOf(key({ ctrlKey: true, key: 'g', code: 'KeyG' }), false)).toBeNull();
    expect(findShortcutOf(key({ ctrlKey: true, key: 'f', code: 'KeyF', isComposing: true }), false)).toBeNull();
  });
});

describe('the undo and redo shortcuts', () => {
  it('are Ctrl+Z and Ctrl+Y on Windows and Linux, and Ctrl+Shift+Z redoes too', () => {
    expect([undoShortcut(false), redoShortcut(false)]).toEqual(['Ctrl+Z', 'Ctrl+Y']);
    expect(editShortcut(key({ ctrlKey: true, key: 'z', code: 'KeyZ' }), false)).toBe('undo');
    expect(editShortcut(key({ ctrlKey: true, key: 'y', code: 'KeyY' }), false)).toBe('redo');
    expect(editShortcut(key({ ctrlKey: true, shiftKey: true, key: 'Z', code: 'KeyZ' }), false)).toBe('redo');
    expect(editShortcut(key({ metaKey: true, key: 'z', code: 'KeyZ' }), false)).toBeNull();
    expect(editShortcut(key({ key: 'z', code: 'KeyZ' }), false)).toBeNull();
  });

  it('are ⌘Z and ⇧⌘Z on macOS', () => {
    expect([undoShortcut(true), redoShortcut(true)]).toEqual(['⌘Z', '⇧⌘Z']);
    expect(editShortcut(key({ metaKey: true, key: 'z', code: 'KeyZ' }), true)).toBe('undo');
    expect(editShortcut(key({ metaKey: true, shiftKey: true, key: 'Z', code: 'KeyZ' }), true)).toBe('redo');
    expect(editShortcut(key({ metaKey: true, key: 'y', code: 'KeyY' }), true)).toBeNull();
    expect(editShortcut(key({ ctrlKey: true, key: 'z', code: 'KeyZ' }), true)).toBeNull();
  });

  it('repeat while held, find Z by its place on a layout that is not Latin, and wait for an IME', () => {
    expect(editShortcut(key({ ctrlKey: true, key: 'z', code: 'KeyZ', repeat: true }), false)).toBe('undo');
    expect(editShortcut(key({ ctrlKey: true, key: '\u044F', code: 'KeyZ' }), false)).toBe('undo');
    expect(editShortcut(key({ ctrlKey: true, key: 'z', code: 'KeyZ', isComposing: true }), false)).toBeNull();
  });
});

describe('the save shortcuts', () => {
  it('are Ctrl+S and Ctrl+Shift+S on Windows and Linux, as the menu says', () => {
    expect(saveShortcut(false)).toBe('Ctrl+S');
    expect(saveAsShortcut(false)).toBe('Ctrl+Shift+S');
    expect(saveShortcutOf(key({ ctrlKey: true, key: 's', code: 'KeyS' }), false)).toBe('save');
    expect(saveShortcutOf(key({ ctrlKey: true, shiftKey: true, key: 'S', code: 'KeyS' }), false)).toBe('saveAs');
    expect(saveShortcutOf(key({ metaKey: true, key: 's', code: 'KeyS' }), false)).toBeNull();
    expect(saveShortcutOf(key({ ctrlKey: true, altKey: true, key: 's', code: 'KeyS' }), false)).toBeNull();
  });

  it('are ⌘S and ⇧⌘S on macOS, as the menu says', () => {
    expect(saveShortcut(true)).toBe('⌘S');
    expect(saveAsShortcut(true)).toBe('⇧⌘S');
    expect(saveShortcutOf(key({ metaKey: true, key: 's', code: 'KeyS' }), true)).toBe('save');
    expect(saveShortcutOf(key({ metaKey: true, shiftKey: true, key: 'S', code: 'KeyS' }), true)).toBe('saveAs');
    expect(saveShortcutOf(key({ ctrlKey: true, key: 's', code: 'KeyS' }), true)).toBeNull();
  });

  it('find S by its place on a layout that is not Latin, and are a held key too, kept from the browser', () => {
    expect(saveShortcutOf(key({ ctrlKey: true, key: '\u044B', code: 'KeyS' }), false)).toBe('save');
    expect(saveShortcutOf(key({ ctrlKey: true, key: 's', code: 'KeyS', repeat: true }), false)).toBe('save');
    expect(saveShortcutOf(key({ ctrlKey: true, key: 's', code: 'KeyS', isComposing: true }), false)).toBeNull();
  });
});

describe('keys owned by the input method', () => {
  for (const mac of [false, true]) {
    it(`ignores the last conversion key even after composition ends on ${mac ? 'Mac' : 'Windows or Linux'}`, () => {
      const converting = (letter: string) => key({
        key: 'Process', code: 'Key' + letter, keyCode: 229, ctrlKey: !mac, metaKey: mac,
      });
      expect(isOpenShortcut(converting('O'), mac)).toBe(false);
      expect(isNewCaseShortcut(converting('N'), mac)).toBe(false);
      expect(editShortcut(converting('Z'), mac)).toBeNull();
      expect(saveShortcutOf(converting('S'), mac)).toBeNull();
      expect(isApplyShortcut(key({ key: 'Enter', keyCode: 229, ctrlKey: !mac, metaKey: mac }), mac)).toBe(false);
      expect(languageShortcutOf(key({ key: 'F8', keyCode: 229 }))).toBeNull();
    });
  }
});
