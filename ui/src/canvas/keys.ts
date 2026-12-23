// The canvas's keys, in one table (#1453, MB7 of docs/architecture/menu-bar.md):
// what the canvas answers, what `aria-keyshortcuts` names and what
// Help ▸ Keyboard Shortcuts… lists are all read from it, so none of them can
// say another thing than the canvas does.

import type { RowMove } from './rows';

/** What a key of the canvas does, besides going to a node by typing its text (`typeahead`). */
export type CanvasCommand =
  | RowMove
  | 'line'
  | 'node'
  | 'details'
  | 'zoomIn'
  | 'zoomOut'
  | 'fit'
  | 'fitSelection'
  | 'actualSize'
  | 'clear'
  | 'menu'
  | 'remove';

/** One key, alone or with a modifier, that gives a command. Ctrl and ⌘ stay the browser's and the application's. */
interface Stroke {
  /** The key by what it types or is named, … */
  key?: string;
  /** … or by its place, so it is the same on every layout. */
  code?: string;
  alt?: true;
  /** Shift is needed; `either` for a key some layouts type with Shift. */
  shift?: true | 'either';
  /** The key's name in `aria-keyshortcuts`, its modifiers added; none for a tree's own keys, and for a second way to the same key. */
  aria?: string;
  /** The key's name as Keyboard Shortcuts shows it, its modifiers added; none where it is not shown on the platform. */
  shown?: (mac: boolean) => string | null;
}

const as = (name: string) => () => name;

/** The canvas's keys, in the order they are listed. The arrows are not mirrored for a right-to-left language: the canvas draws GSN top down. */
export const CANVAS_KEYS: readonly { does: CanvasCommand; strokes: readonly Stroke[] }[] = [
  { does: 'next', strokes: [{ key: 'ArrowDown', shown: as('↓') }] },
  { does: 'previous', strokes: [{ key: 'ArrowUp', shown: as('↑') }] },
  { does: 'child', strokes: [{ key: 'ArrowRight', shown: as('→') }] },
  { does: 'parent', strokes: [{ key: 'ArrowLeft', shown: as('←') }] },
  { does: 'first', strokes: [{ key: 'Home', shown: as('Home') }] },
  { does: 'last', strokes: [{ key: 'End', shown: as('End') }] },
  { does: 'line', strokes: [{ key: 'ArrowUp', alt: true, aria: 'ArrowUp', shown: as('↑') }] },
  { does: 'node', strokes: [{ key: 'ArrowDown', alt: true, aria: 'ArrowDown', shown: as('↓') }] },
  { does: 'details', strokes: [{ key: 'Enter', aria: 'Enter', shown: as('Enter') }] },
  // The plus key is `Plus` to aria-keyshortcuts, where `+` joins a key to its modifiers; `=` is the same key without Shift.
  { does: 'zoomIn', strokes: [{ key: '+', shift: 'either', aria: 'Plus', shown: as('+') }, { key: '=', shift: 'either' }] },
  { does: 'zoomOut', strokes: [{ key: '-', shift: 'either', aria: '-', shown: as('−') }] },
  { does: 'fit', strokes: [{ code: 'Digit1', shift: true, aria: '1', shown: as('1') }] },
  { does: 'fitSelection', strokes: [{ code: 'Digit2', shift: true, aria: '2', shown: as('2') }] },
  { does: 'actualSize', strokes: [{ code: 'Digit0', shift: true, aria: '0', shown: as('0') }] },
  { does: 'clear', strokes: [{ key: 'Escape', shift: 'either', aria: 'Escape', shown: as('Esc') }] },
  // The context-menu key is on some keyboards only, and says itself what it does.
  { does: 'menu', strokes: [{ key: 'F10', shift: true, aria: 'F10', shown: as('F10') }, { key: 'ContextMenu', shift: 'either', aria: 'ContextMenu' }] },
  // The key a Mac calls Delete is Backspace.
  { does: 'remove', strokes: [{ key: 'Delete', aria: 'Delete', shown: (mac) => (mac ? null : 'Delete') }, { key: 'Backspace', aria: 'Backspace', shown: (mac) => (mac ? 'Delete' : 'Backspace') }] },
];

/** What of a key press tells which key it is. */
export type Pressed = Pick<globalThis.KeyboardEvent, 'key' | 'code' | 'shiftKey' | 'ctrlKey' | 'metaKey' | 'altKey'>;

const answers = (stroke: Stroke, event: Pressed) =>
  (stroke.key !== undefined ? event.key === stroke.key : event.code === stroke.code) &&
  event.altKey === (stroke.alt === true) &&
  (stroke.shift === 'either' || event.shiftKey === (stroke.shift === true));

/**
 * What `event` does on the canvas, or null for a key it does not answer. A
 * key known by its place is asked first: Shift+0 types `=` on a Swedish or a
 * German keyboard, and Shift+1 `+` on a Swiss one, and neither zooms in.
 */
export function commandOf(event: Pressed): CanvasCommand | null {
  if (event.ctrlKey || event.metaKey) return null;
  const command = (placed: boolean) =>
    CANVAS_KEYS.find(({ strokes }) => strokes.some((stroke) => (stroke.code !== undefined) === placed && answers(stroke, event)))?.does;
  return command(true) ?? command(false) ?? null;
}

/** The canvas's keys beyond a tree's own (the arrows, Home, End and typing), as `aria-keyshortcuts` says them. */
export function ariaKeys(): string {
  return CANVAS_KEYS.flatMap(({ strokes }) => strokes)
    .filter((stroke) => stroke.aria !== undefined)
    .map((stroke) => `${stroke.alt ? 'Alt+' : ''}${stroke.shift === true ? 'Shift+' : ''}${stroke.aria}`)
    .join(' ');
}

/** The keys that give `does`, as a menu shows keys: `Shift+1`, and `⇧1` where `mac`. */
export function shownKeys(does: CanvasCommand, mac: boolean): string[] {
  const strokes = CANVAS_KEYS.find((each) => each.does === does)?.strokes ?? [];
  return strokes.flatMap((stroke) => {
    const name = stroke.shown?.(mac) ?? null;
    if (name === null) return [];
    return [`${stroke.alt ? (mac ? '⌥' : 'Alt+') : ''}${stroke.shift === true ? (mac ? '⇧' : 'Shift+') : ''}${name}`];
  });
}
