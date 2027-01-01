// Back and Forward between the diagrams shown (#2020): the browser's own
// buttons, keys and gestures, and on the desktop, whose window has no such
// buttons, Alt+← and Alt+→ (⌘[ and ⌘] on macOS) and a mouse's. Each diagram
// shown after another, however it was asked for, is one entry of the
// window's history, which holds a number alone; what it was, with the
// selection and the view it was left with, is kept here. Going back shows
// it again and edits nothing.
//
// Opening a file starts anew: the entries of the file before are left
// behind, and one gone to all the same shows nothing. An entry whose
// diagram is no longer in the case, its module removed, is passed over.

import { useEffect, useRef } from 'react';
import { composing } from '../shared/composing';
import { isMac } from './shortcuts';

/** What tells one diagram from another. */
export interface DiagramOf {
  package: string | null;
  architecture: boolean;
}

/** A diagram as it was left. */
export interface DiagramLeft<V> extends DiagramOf {
  selected: string | null;
  view: V;
}

/** What an entry of the window's history holds: whose it is, and its number. */
interface Entry {
  afDiagram: { of: string; at: number };
}

const entryOf = (state: unknown): Entry['afDiagram'] | null => (state as Partial<Entry> | null)?.afDiagram ?? null;
const same = (a: DiagramOf, b: DiagramOf) => a.package === b.package && a.architecture === b.architecture;

/** Over everything: what is behind it does not change. */
const MODAL = '[role="dialog"], [role="alertdialog"], dialog[open]';

/** Which way a key goes: -1 back, 1 forward; null for another key. Not while an input method composes. */
export function historyKey(event: KeyboardEvent, mac = isMac()): -1 | 1 | null {
  if (composing(event) || event.shiftKey) return null;
  if (mac) return event.metaKey && !event.ctrlKey && !event.altKey ? (event.key === '[' ? -1 : event.key === ']' ? 1 : null) : null;
  return event.altKey && !event.ctrlKey && !event.metaKey ? (event.key === 'ArrowLeft' ? -1 : event.key === 'ArrowRight' ? 1 : null) : null;
}

export function useDiagramHistory<V>({ opened, shown, selected, view, isThere, show, restore, keys }: {
  /** Goes up with each file opened. */
  opened: number;
  /** The diagram drawn; null for none. */
  shown: DiagramOf | null;
  selected: string | null;
  view: V;
  isThere: (diagram: DiagramOf) => boolean;
  /** Shows a diagram: false when it was not. */
  show: (diagram: DiagramOf) => Promise<boolean>;
  /** Puts the selection and the view back, once the diagram is drawn. */
  restore: (left: DiagramLeft<V>) => void;
  /** The window has no Back of its own: its keys are heard here. */
  keys: boolean;
}) {
  const entries = useRef<DiagramLeft<V>[]>([]);
  const at = useRef(0);
  /** Whose the entries are: this page, this file. */
  const whose = useRef('');
  /** The entry gone to, until its diagram is drawn. */
  const going = useRef<number | null>(null);
  /** Moves of the history made here, whose `popstate` says nothing. */
  const own = useRef(0);
  const last = useRef<{ opened: number; left: DiagramLeft<V> } | null>(null);
  const latest = useRef({ isThere, show, restore });
  latest.current = { isThere, show, restore };

  useEffect(() => {
    if (shown === null) return;
    const now: DiagramLeft<V> = { package: shown.package, architecture: shown.architecture, selected, view };
    const before = last.current;
    last.current = { opened, left: now };
    const stateOf = (at: number): Entry => ({ afDiagram: { of: whose.current, at } });
    if (before === null || before.opened !== opened) {
      // Another file: its first diagram takes the first entry's place.
      const back = at.current;
      whose.current = `${performance.timeOrigin} ${opened}`;
      entries.current = [now];
      at.current = 0;
      going.current = null;
      if (back === 0) window.history.replaceState(stateOf(0), '');
      else {
        own.current += 1;
        window.history.go(-back);
      }
      return;
    }
    if (going.current !== null) {
      const to = entries.current[going.current]!;
      if (!same(to, now)) return;
      going.current = null;
      latest.current.restore(to);
      return;
    }
    if (same(before.left, now)) return;
    entries.current = [...entries.current.slice(0, at.current), before.left, now];
    at.current += 1;
    window.history.pushState(stateOf(at.current), '');
  });

  useEffect(() => {
    /** Back to where the diagram shown is, without a word. */
    const stay = (from: number) => {
      if (from === at.current) return;
      own.current += 1;
      window.history.go(at.current - from);
    };
    const onPop = (event: PopStateEvent) => {
      const entry = entryOf(event.state);
      if (own.current > 0) {
        own.current -= 1;
        // The first entry, come back to for the file opened since: now its own.
        if (at.current === 0 && entry?.at === 0) window.history.replaceState({ afDiagram: { of: whose.current, at: 0 } } satisfies Entry, '');
        return;
      }
      if (entry === null) return;
      // One of a file opened before this one.
      if (entry.of !== whose.current || entry.at >= entries.current.length) return stay(entry.at);
      if (document.querySelector(MODAL)) return stay(entry.at);
      const way = entry.at < at.current ? -1 : 1;
      let to = entry.at;
      while (entries.current[to] && !latest.current.isThere(entries.current[to])) to += way;
      const place = entries.current[to];
      if (!place) return stay(entry.at);
      const from = at.current;
      const left = last.current?.left;
      // Where it is left now is where Forward, or Back, comes to.
      if (left && going.current === null) entries.current[from] = left;
      at.current = to;
      stay(entry.at);
      if (left && same(left, place)) {
        going.current = null;
        latest.current.restore(place);
        return;
      }
      going.current = to;
      void latest.current.show(place).then((done) => {
        // Not shown: what is drawn stays, and is what this entry is of now.
        if (done || going.current !== to) return;
        going.current = null;
        if (last.current) entries.current[to] = last.current.left;
      });
    };
    window.addEventListener('popstate', onPop);
    return () => window.removeEventListener('popstate', onPop);
  }, []);

  useEffect(() => {
    if (!keys) return;
    const onKey = (event: KeyboardEvent) => {
      const way = historyKey(event);
      if (way === null || event.defaultPrevented) return;
      event.preventDefault();
      const to = at.current + way;
      if (!document.querySelector(MODAL) && to >= 0 && to < entries.current.length) window.history.go(way);
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [keys]);
}
