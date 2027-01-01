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

import { startTransition, useEffect, useRef, useState } from 'react';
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

/**
 * What an entry of the window's history holds: whose it is, its number, and
 * its place among every entry made here, which goes on counting over files
 * and a page loaded again, so how far one is from another is always known.
 */
interface Entry {
  afDiagram: { of: string; at: number; place: number };
}

/** An entry gone to, whose diagram is asked for. */
interface Going {
  to: number;
  /** The diagram shown as it was asked. */
  from: DiagramOf | null;
  /** No other was on its way: the first draw of it is its own. */
  alone: boolean;
}

const entryOf = (state: unknown): Entry['afDiagram'] | null => {
  const entry = (state as Partial<Entry> | null)?.afDiagram;
  return entry && Number.isInteger(entry.at) && Number.isInteger(entry.place) ? entry : null;
};

/** How long a move made here is waited for: a browser keeps some fifty entries, and says nothing of a move past them. */
const ARRIVES_MS = 1000;
const same = (a: DiagramOf, b: DiagramOf) => a.package === b.package && a.architecture === b.architecture;

/** Over everything: what is behind it does not change. */
const MODAL = '[role="dialog"], [role="alertdialog"], dialog[open]';

/** Which way a key goes: -1 back, 1 forward; null for another key. Not while an input method composes. */
export function historyKey(event: KeyboardEvent, mac = isMac()): -1 | 1 | null {
  if (composing(event) || event.shiftKey) return null;
  // The brackets need ⌥ on many layouts, the Swedish and the German among them.
  if (mac) return event.metaKey && !event.ctrlKey ? (event.key === '[' ? -1 : event.key === ']' ? 1 : null) : null;
  return event.altKey && !event.ctrlKey && !event.metaKey ? (event.key === 'ArrowLeft' ? -1 : event.key === 'ArrowRight' ? 1 : null) : null;
}

/** The keys as they are shown, back's first. */
export const historyShortcuts = (mac = isMac()): [string, string] => (mac ? ['⌘[', '⌘]'] : ['Alt+←', 'Alt+→']);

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
  /** The place of the first entry. */
  const base = useRef(0);
  /** Whose the entries are: this page, this file. */
  const whose = useRef('');
  const going = useRef<Going | null>(null);
  /** Moves of the history made here, not arrived yet: their `popstate` says nothing. */
  const own = useRef(0);
  /** The first entry is to be written once those moves have arrived: a file was opened. */
  const anew = useRef(false);
  /** Entries to be made once they have: a diagram was opened meanwhile. */
  const owed = useRef(0);
  const last = useRef<{ opened: number; left: DiagramLeft<V> } | null>(null);
  const latest = useRef({ isThere, show, restore });
  latest.current = { isThere, show, restore };
  const waits = useRef<number | undefined>(undefined);
  /**
   * The ask answered last, as of this render: what is drawn in it is then what
   * there is. A state and no mark on the ask: the effects of a render
   * before the answer may run after it.
   */
  const [answered, setAnswered] = useState<Going | null>(null);
  const write = useRef({
    state: (at: number): Entry => ({ afDiagram: { of: whose.current, at, place: base.current + at } }),
    /** A move of the history by `steps`, whose arrival is not the user's. */
    move: (steps: number) => {
      if (steps === 0) return;
      own.current += 1;
      window.history.go(steps);
      window.clearTimeout(waits.current);
      waits.current = window.setTimeout(() => {
        // It went nowhere: the entry it is at is the first's, or stays as it is.
        own.current = 0;
        if (anew.current) base.current = entryOf(window.history.state)?.place ?? base.current;
        write.settle();
      }, ARRIVES_MS);
    },
    /** What waited for the moves made here. */
    settle: () => {
      if (own.current > 0) return;
      window.clearTimeout(waits.current);
      if (anew.current) window.history.replaceState(write.state(0), '');
      anew.current = false;
      for (; owed.current > 0; owed.current -= 1) window.history.pushState(write.state(at.current - owed.current + 1), '');
    },
  }).current;

  useEffect(() => {
    if (shown === null) return;
    const now: DiagramLeft<V> = { package: shown.package, architecture: shown.architecture, selected, view };
    const before = last.current;
    last.current = { opened, left: now };
    /** `now` shown after what is at the entry come to. */
    const push = () => {
      entries.current = [...entries.current.slice(0, at.current + 1), now];
      at.current += 1;
      owed.current += 1;
      write.settle();
    };
    if (before === null || before.opened !== opened) {
      // Another file: its first diagram takes the first entry's place.
      if (before === null) base.current = entryOf(window.history.state)?.place ?? 0;
      const back = at.current - owed.current;
      whose.current = `${performance.timeOrigin} ${opened}`;
      entries.current = [now];
      at.current = 0;
      owed.current = 0;
      going.current = null;
      anew.current = true;
      write.move(-back);
      write.settle();
      return;
    }
    const gone = going.current;
    if (gone !== null) {
      const to = entries.current[gone.to]!;
      if (same(to, now) && (gone.alone || answered === gone)) {
        going.current = null;
        latest.current.restore(to);
      } else if (answered === gone) {
        // Not shown: what was drawn stays, and is what this entry is of now.
        // Or another was opened meanwhile, which comes after it.
        going.current = null;
        if (gone.from && same(gone.from, now)) entries.current[gone.to] = now;
        else push();
      }
      return;
    }
    if (same(before.left, now)) return;
    entries.current[at.current] = before.left;
    push();
  });

  useEffect(() => {
    /** Back to where the diagram shown is, without a word. */
    const stay = (place: number) => write.move(base.current + at.current - place);
    const onPop = (event: PopStateEvent) => {
      const entry = entryOf(event.state);
      if (own.current > 0) {
        own.current -= 1;
        write.settle();
        return;
      }
      if (entry === null) return;
      // One of a file opened before this one, or of this page before it was loaded again.
      if (entry.of !== whose.current || entry.place !== base.current + entry.at || entry.at >= entries.current.length) {
        // At the first diagram there is nothing to come back to: the entry is the first's from now on, so the next Back goes on.
        if (at.current > 0) return stay(entry.place);
        base.current = entry.place;
        window.history.replaceState(write.state(0), '');
        return;
      }
      if (document.querySelector(MODAL)) return stay(entry.place);
      const way = entry.at < at.current ? -1 : 1;
      let to = entry.at;
      while (entries.current[to] && !latest.current.isThere(entries.current[to])) to += way;
      const place = entries.current[to];
      if (!place) return stay(entry.place);
      const left = last.current?.left ?? null;
      const before = going.current;
      // Where it is left now is where Forward, or Back, comes to.
      if (left && before === null) entries.current[at.current] = left;
      at.current = to;
      stay(entry.place);
      if (left && before === null && same(left, place)) return latest.current.restore(place);
      const mine: Going = { to, from: left, alone: before === null };
      going.current = mine;
      const settled = () => {
        // Looked at with what it drew: a transition is never rendered before
        // the diagram, which was set before it and is no transition.
        if (going.current === mine) startTransition(() => setAnswered(mine));
      };
      void latest.current.show(place).then(settled, settled);
    };
    window.addEventListener('popstate', onPop);
    return () => window.removeEventListener('popstate', onPop);
  }, [write]);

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
