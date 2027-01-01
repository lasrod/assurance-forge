// Keyboard shortcuts, in one place, so the label a menu shows and the key it
// listens for cannot disagree. The platform is a parameter, defaulting to
// the one the page runs on, so tests can name either.

import { composing } from '../shared/composing';

export function isMac(): boolean {
  if (typeof navigator === 'undefined') return false;
  const hinted = (navigator as Navigator & { userAgentData?: { platform?: string } }).userAgentData?.platform;
  return /mac|iphone|ipad/i.test(hinted || navigator.platform || navigator.userAgent);
}

/** The platform the page runs on, read once. */
const MAC = isMac();

/** `⌘O` on macOS, `Ctrl+O` elsewhere, as the File menu shows it. */
export function openShortcut(mac = MAC): string {
  return mac ? '⌘O' : 'Ctrl+O';
}

/** The open shortcut as `aria-keyshortcuts` says it: `Meta+O` on macOS, `Control+O` elsewhere. */
export function openKeyShortcuts(mac = MAC): string {
  return mac ? 'Meta+O' : 'Control+O';
}

/** `⌘Enter` on macOS, `Ctrl+Enter` elsewhere: what applies prose being written. */
export function applyShortcut(mac = MAC): string {
  return mac ? '⌘Enter' : 'Ctrl+Enter';
}

/** Whether `event` is the apply shortcut: ⌘Enter on macOS, Ctrl+Enter elsewhere. Not while an IME composes. */
export function isApplyShortcut(event: KeyboardEvent, mac = MAC): boolean {
  const modifier = mac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey;
  return modifier && event.key === 'Enter' && !event.shiftKey && !event.altKey && !composing(event);
}

/** The apply shortcut as `aria-keyshortcuts` says it. */
export function applyKeyShortcuts(mac = MAC): string {
  return mac ? 'Meta+Enter' : 'Control+Enter';
}

/**
 * Whether `event` is the open shortcut: ⌘O on macOS, Ctrl+O elsewhere. Not
 * while an IME composes, and not a held key's repeats. The key is O by its
 * letter, or by its place when the layout is not Latin (the O key on a Russian one).
 */
export function isOpenShortcut(event: KeyboardEvent, mac = MAC): boolean {
  const modifier = mac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey;
  const latin = /^[\x20-\x7e]$/.test(event.key);
  const o = latin ? event.key.toLowerCase() === 'o' : event.code === 'KeyO';
  return modifier && o && !event.shiftKey && !event.altKey && !composing(event) && !event.repeat;
}

/**
 * File ▸ New Case's shortcut as the menu shows it: `⌘N` on macOS, `Ctrl+N`
 * elsewhere. Only the desktop window takes it: a browser keeps Ctrl+N for a
 * new window of its own and never hands it to the page, so the browser's
 * menu shows none.
 */
export function newCaseShortcut(mac = MAC): string {
  return mac ? '⌘N' : 'Ctrl+N';
}

/** The new case shortcut as `aria-keyshortcuts` says it. */
export function newCaseKeyShortcuts(mac = MAC): string {
  return mac ? 'Meta+N' : 'Control+N';
}

/**
 * Whether `event` is the new case shortcut: ⌘N on macOS, Ctrl+N elsewhere.
 * Not while an IME composes, and not a held key's repeats.
 */
export function isNewCaseShortcut(event: KeyboardEvent, mac = MAC): boolean {
  const modifier = mac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey;
  return modifier && isLetter(event, 'n') && !event.shiftKey && !event.altKey && !composing(event) && !event.repeat;
}

/** The key `letter` (lower case) by its letter, or by its place when the layout is not Latin. */
function isLetter(event: KeyboardEvent, letter: string): boolean {
  const latin = /^[\x20-\x7e]$/.test(event.key);
  return latin ? event.key.toLowerCase() === letter : event.code === `Key${letter.toUpperCase()}`;
}

/** The key that swaps the case's two languages (#1690), the same on every platform; a Mac's keyboard may want Fn with it. */
export const LANGUAGE_SHORTCUT = 'F8';

/**
 * Whether `event` is the language key, or null: `held` for a held key's
 * repeats, which swap nothing. Not while an IME composes: some browsers say
 * so only by the key code 229.
 */
export function languageShortcutOf(event: KeyboardEvent): 'swap' | 'held' | null {
  if (event.key !== LANGUAGE_SHORTCUT || event.ctrlKey || event.shiftKey || event.altKey || event.metaKey) return null;
  if (composing(event)) return null;
  return event.repeat ? 'held' : 'swap';
}

/** Edit ▸ Undo's shortcut as the menu shows it: `⌘Z` on macOS, `Ctrl+Z` elsewhere. */
export function undoShortcut(mac = MAC): string {
  return mac ? '⌘Z' : 'Ctrl+Z';
}

/** Edit ▸ Redo's shortcut as the menu shows it: `⇧⌘Z` on macOS, `Ctrl+Y` elsewhere. */
export function redoShortcut(mac = MAC): string {
  return mac ? '⇧⌘Z' : 'Ctrl+Y';
}

/**
 * Whether `event` is undo or redo, or null. Undo is ⌘Z on macOS and Ctrl+Z
 * elsewhere; redo is ⇧⌘Z on macOS, and Ctrl+Y or Ctrl+Shift+Z elsewhere.
 * A held key repeats, as it does in other editors; not while an IME composes.
 */
export function editShortcut(event: KeyboardEvent, mac = MAC): 'undo' | 'redo' | null {
  const modifier = mac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey;
  if (!modifier || event.altKey || composing(event)) return null;
  if (isLetter(event, 'z')) return event.shiftKey ? 'redo' : 'undo';
  if (!mac && !event.shiftKey && isLetter(event, 'y')) return 'redo';
  return null;
}

/** File ▸ Save's shortcut as the menu shows it: `⌘S` on macOS, `Ctrl+S` elsewhere. */
export function saveShortcut(mac = MAC): string {
  return mac ? '⌘S' : 'Ctrl+S';
}

/** File ▸ Save As…'s shortcut as the menu shows it: `⇧⌘S` on macOS, `Ctrl+Shift+S` elsewhere. */
export function saveAsShortcut(mac = MAC): string {
  return mac ? '⇧⌘S' : 'Ctrl+Shift+S';
}

/**
 * Whether `event` is save or save as, or null: ⌘S and ⇧⌘S on macOS, Ctrl+S
 * and Ctrl+Shift+S elsewhere. Not while an IME composes. A held key's
 * repeats are the shortcut too, so the page keeps them from the browser's
 * own Save Page; it saves once.
 */
export function saveShortcutOf(event: KeyboardEvent, mac = MAC): 'save' | 'saveAs' | null {
  const modifier = mac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey;
  if (!modifier || event.altKey || composing(event) || !isLetter(event, 's')) return null;
  return event.shiftKey ? 'saveAs' : 'save';
}

/** Edit ▸ Find…'s shortcut as the menu shows it: `⌘F` on macOS, `Ctrl+F` elsewhere. */
export function findShortcut(mac = MAC): string {
  return mac ? '⌘F' : 'Ctrl+F';
}

/** Edit ▸ Next Result's: `⌘G` on macOS, `F3` elsewhere. */
export function findNextShortcut(mac = MAC): string {
  return mac ? '⌘G' : 'F3';
}

/** Edit ▸ Previous Result's: `⇧⌘G` on macOS, `Shift+F3` elsewhere. */
export function findPreviousShortcut(mac = MAC): string {
  return mac ? '⇧⌘G' : 'Shift+F3';
}

/** What Find's keys, and Edit's items for them, ask for. */
export type FindCommand = 'find' | 'next' | 'previous';

/**
 * Whether `event` is Find, or the next or the previous result, or null. Not
 * while an IME composes. A held key's repeats step on; Find is opened once.
 */
export function findShortcutOf(event: KeyboardEvent, mac = MAC): FindCommand | null {
  if (event.altKey || composing(event)) return null;
  const modifier = mac ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey;
  if (modifier && !event.shiftKey && isLetter(event, 'f')) return 'find';
  const next = mac ? modifier && isLetter(event, 'g') : event.key === 'F3' && !event.ctrlKey && !event.metaKey;
  if (!next) return null;
  return event.shiftKey ? 'previous' : 'next';
}
