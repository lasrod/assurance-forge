// Find in the application (#1918, step 3 of docs/roadmap/find.md): the
// panel's state and focus, a result opened on the diagram, the keys, and the
// way back to the place the user chose before.

import { useCallback, useEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react';

import type { FoundMarks, Viewport } from '../canvas/draw';
import type { Core, FindConnection, FindFilters, FindGroupKind, FindHit, Problems } from '../core/Core';
import type { ListBoxHandle } from '../design';
import type { DiagramAt } from '../core/Core';
import type { Say } from '../shared/nodeNames';
import { useFreshness } from '../shell/checking';
import type { FindCommand } from '../shell/shortcuts';
import { connectionOpened, Connections, shownBy } from './connections';
import { filterCount, Finder, hitOpened, placeOf } from './finder';
import { useSpoken } from './FindPanel';
import { keepPlace, takePlace } from './places';
import { keyOf, packageOf, panelOf, problemsInWords, selectedBy, type Shown } from './results';
import type { Language } from '../i18n/messages';

/** What was on screen, to come back to. */
export interface Place {
  /** The view over the diagram, or null for the diagram. */
  centre: string | null;
  package: string | null;
  architecture: boolean;
  viewport: Viewport | null;
  /** The size of the diagram's room that `viewport` is for. */
  room: { width: number; height: number };
  selected: string | null;
  /** The bottom dock is open: closed again where a result opened it. */
  dockOpen: boolean;
  /** The panel in front in the bottom dock, which a result may have changed. */
  front: string | null;
  /** Not the user's own: a result, by its key, that a connection was followed from. */
  result?: string;
}

/** Whether both are the same element, or the same view with none: moving the diagram about makes no other place. */
const isSamePlace = (a: Place, b: Place) =>
  a.centre === b.centre &&
  a.package === b.package &&
  a.architecture === b.architecture &&
  a.selected === b.selected &&
  a.dockOpen === b.dockOpen &&
  // None seen, in a narrow window say, is none known.
  (a.front === b.front || a.front === null || b.front === null);

function openedWords(hit: FindHit, place: number, total: number, t: Say): string {
  const panel = panelOf(hit.kind);
  // Many problems have one code: its words tell which.
  const id = hit.kind === 'problem' && hit.excerpt ? hit.excerpt.pieces.map((piece) => piece.text).join('') : hit.identifier;
  // Not what was typed: said, as its row says it (FN8).
  if (hit.through.some((each) => each.how === 'similar')) return t(panel ? 'findOpenedSimilarIn' : 'findOpenedSimilar', { id, panel: panel ? t(panel.name) : '', place, total });
  if (panel) return t('findOpenedIn', { id, panel: t(panel.name), place, total });
  return t('findOpened', { id: hit.identifier, place, total });
}

/** How long until a menu closed has given the focus back. */
const MENU_CLOSED = 150;

/** How many frames the panel may take to be drawn before its field is given the focus. */
const FRAMES = 60;

interface FindInApp {
  core: Core | null;
  /** The file open: another starts Find anew. */
  opened: unknown;
  diagram: DiagramAt | null;
  /** The language the case's texts are read in, and the interface's. */
  reads: string;
  language: Language;
  /** The problem list and the review's revision: both are looked through. */
  problems: Problems | null;
  reviewRevision: number | null;
  here: Omit<Place, 'front'>;
  /** The panel in front in the bottom dock now. */
  front: () => string | null;
  /** Shows a result where it is read, the focus staying where it is. */
  show: (hit: Shown) => void;
  /** Shows what the element selected cites, where it is read. */
  showCited: (hit: FindHit) => 'evidence' | 'elementProperties';
  /** Whether what a result showed is still what is chosen there. */
  isShown: (hit: Shown) => boolean;
  /** Gives the focus to what a result chose in its panel: false with nothing there. */
  focusPanel: (panel: 'glossary' | 'review' | 'problems' | 'evidence' | 'elementProperties') => boolean;
  /** Shows the diagram of a package, with nothing selected yet: false when it could not be. */
  showDiagram: (pkg: string | null, architecture: boolean) => Promise<boolean>;
  /** Puts back what was selected, the view of the diagram and what lay over it. */
  restore: (place: Place) => void;
  isThere: (place: Place) => boolean;
  /** An element by its identifier, or null for one that is gone. */
  nameOf: (id: string) => string | null;
  /** A module by its name, or null for one that has none. */
  moduleName: (id: string) => string | null;
  showPanel: () => void;
  focusCanvas: () => void;
  t: Say;
}

export function useFind({ core, opened, diagram, reads, language, problems, reviewRevision, here, front, show, showCited, isShown, focusPanel, showDiagram, restore, isThere, nameOf, moduleName, showPanel, focusCanvas, t }: FindInApp) {
  const coreNow = useRef(core);
  coreNow.current = core;
  // The element to count the results under: the one selected.
  const near = useRef(here.selected);
  near.current = here.selected;
  // The problems are in the interface's words, which the core is given once it is to look through them.
  const words = useRef({ problems, language });
  words.current = { problems, language };
  const given = useRef<{ core: Core; problems: Problems; language: string } | null>(null);
  const [finder] = useState(
    () =>
      new Finder(async (typed, limit, filters) => {
        const core = coreNow.current;
        if (!core) return null;
        const { problems, language } = words.current;
        const last = given.current;
        if (problems && (last?.core !== core || last.problems !== problems || last.language !== language)) {
          given.current = { core, problems, language };
          await core.findInProblems(problemsInWords(problems, language));
        }
        return core.find(typed, limit, filters, near.current);
      }),
  );
  const state = useSyncExternalStore(finder.subscribe, () => finder.state);
  const [connections] = useState(() => new Connections(async (id) => (await coreNow.current?.connections(id)) ?? null));
  // What a connection of a result led to last, which leaves that result marked.
  // `leaving` is what was selected then, until it is shown: its diagram may be yet to come.
  const [followed, setFollowed] = useState<{ from: string; to: Shown; leaving: { selected: string | null } | null } | null>(null);
  const hasArrived = followed !== null && followed.leaving !== null && isShown(followed.to);
  useEffect(() => {
    if (hasArrived) setFollowed((now) => now && { ...now, leaving: null });
  }, [hasArrived]);
  const isOnItsWay = followed?.leaving != null && (here.selected === null || here.selected === followed.leaving.selected);
  const [places, setPlaces] = useState<Place[]>([]);
  const [said, setSaid] = useState('');
  // The filters' menu is open, over which nothing said would be heard; and what is said of the filters' last change.
  const [choosing, setChoosing] = useState(false);
  const [change, setChange] = useState<{ words: string; by: FindFilters } | null>(null);
  const spoken = useSpoken(state, t, language, choosing, change?.by === state.filters ? change.words : null);
  // Kept until another file: Back may have the focus as its last place goes.
  const [hadPlace, setHadPlace] = useState(false);
  const [ended, setEnded] = useState<string | null>(null);
  const field = useRef<HTMLInputElement>(null);
  const list = useRef<ListBoxHandle<string>>(null);
  // Where Find or Back led last: no place of the user's own.
  const led = useRef<Place | null>(null);
  // Where Ctrl+F was pressed, for Escape.
  const cameFrom = useRef<HTMLElement | null>(null);
  // Set by Back, until its diagram is the one shown.
  const returning = useRef<Place | null>(null);
  const now = useRef({ here, front, show, showCited, isShown, focusPanel, showDiagram, restore, isThere, nameOf, moduleName, showPanel, focusCanvas, t });
  now.current = { here, front, show, showCited, isShown, focusPanel, showDiagram, restore, isThere, nameOf, moduleName, showPanel, focusCanvas, t };

  // Said again when it is the same as before: a live region says only a change.
  const say = useCallback((words: string) => setSaid((last) => (last === words ? `${words}\u00a0` : words)), []);

  useEffect(() => {
    finder.reset();
    setChange(null);
    given.current = null;
    setPlaces([]);
    setHadPlace(false);
    setFollowed(null);
    setEnded(null);
    setSaid('');
    led.current = null;
    returning.current = null;
    cameFrom.current = null;
  }, [finder, opened]);
  const revision = diagram?.revision ?? null;
  // The problems of a new revision come after it: looked for once, when both are there.
  const isListed = problems === null || problems.revision === revision;
  useEffect(() => {
    if (revision !== null && isListed) finder.again();
  }, [finder, revision, isListed, problems, reviewRevision, reads, language]);
  // What a filter names goes by an edit, which says nothing of the results: this is said, once.
  const gone = state.answer?.found.gone;
  const knownGone = useRef<readonly string[]>([]);
  useEffect(() => {
    const fresh = (gone ?? []).filter((id) => !knownGone.current.includes(id));
    knownGone.current = gone ?? [];
    if (fresh.length > 0) say(fresh.map((id) => now.current.t('findGone', { id: finder.state.names[id] ?? id })).join(now.current.t('sentenceJoin')));
  }, [finder, gone, say]);
  const answered = state.answer?.found.revision ?? null;
  const freshness = useFreshness(answered !== null && revision !== null && answered < revision);

  // In a narrow window the panel opened lies over this one: the focus goes with it, never to the page (WCAG 2.4.3).
  const follow = useCallback((panel: 'glossary' | 'review' | 'problems') => {
    const from = document.activeElement;
    if (!(from instanceof HTMLElement) || !from.closest('[data-testid="find"]')) return;
    let frames = FRAMES;
    let given: Element | null = null;
    const attempt = () => {
      const at = document.activeElement;
      // The user has gone elsewhere meanwhile.
      if (at !== from && at !== document.body && at !== null && at !== given) return;
      const isHidden = !from.isConnected || from.getClientRects().length === 0;
      // The panel may put its detail in place of its list once it is drawn: looked at until it is still.
      if (isHidden && at !== given && now.current.focusPanel(panel)) given = document.activeElement;
      if (--frames > 0) requestAnimationFrame(attempt);
    };
    requestAnimationFrame(attempt);
  }, []);
  const open = useCallback(
    (hit: FindHit) => {
      const from = { ...now.current.here, front: now.current.front() };
      // Read now: React may make the change after `led` has moved on.
      const before = led.current;
      // The list still has the results between.
      setPlaces((kept) => keepPlace(kept.filter((place) => place.result === undefined), from, before, isSamePlace));
      setHadPlace(true);
      setEnded(null);
      setFollowed(null);
      const selected = selectedBy(hit);
      const panel = panelOf(hit.kind);
      // What opening it makes of the dock is not the user's doing.
      const dock = panel ? { dockOpen: true, front: panel.id } : { dockOpen: from.dockOpen, front: from.front };
      led.current = selected === undefined ? { ...from, ...dock } : { ...from, centre: null, package: packageOf(hit), architecture: false, viewport: null, selected, ...dock };
      cameFrom.current = null;
      returning.current = null;
      finder.open(hit);
      now.current.show(hit);
      if (panel) follow(panel.id);
    },
    [finder, follow],
  );
  const opens = useCallback(
    (hit: FindHit) => {
      open(hit);
      const { answer } = finder.state;
      const of = answer ? answer.found.groups.reduce((sum, group) => sum + group.count, 0) : 0;
      say(openedWords(hit, placeOf(finder.state, keyOf(hit)), of, now.current.t));
    },
    [finder, open, say],
  );
  const connect = useCallback(
    (hit: FindHit, connection: FindConnection) => {
      const { here, front, isShown, show, showCited, t } = now.current;
      const from = { ...here, front: front() };
      const before = led.current;
      const isHere = from.centre === null && isShown(hit);
      const at: Place = isHere ? from : { ...from, centre: null, package: packageOf(hit), architecture: false, viewport: null, selected: hit.id };
      const to = shownBy(connection);
      // The result is a place to come back to, once, however many are followed from it.
      setPlaces((kept) => {
        const own = kept.filter((place) => place.result === undefined);
        const places = isHere ? own : keepPlace(own, from, before, isSamePlace);
        return to === null ? places : [...places, { ...at, result: keyOf(hit) }];
      });
      setHadPlace(true);
      setEnded(null);
      setFollowed(to && { from: keyOf(hit), to, leaving: { selected: here.selected } });
      cameFrom.current = null;
      returning.current = null;
      finder.open(hit);
      let citedIn: 'evidence' | 'elementProperties' | null = null;
      if (to) {
        led.current = { ...at, package: packageOf(to), viewport: null, selected: selectedBy(to) ?? null };
        show(to);
      } else {
        if (!isHere) show(hit);
        const panel = showCited(hit);
        citedIn = panel;
        led.current = panel === 'evidence' ? { ...at, dockOpen: true, front: panel } : at;
        // In a narrow window the panel lies over this one, and the menu had nowhere to give the focus back to.
        setTimeout(() => {
          const has = document.activeElement;
          if (has === null || has === document.body || has.getClientRects().length === 0) now.current.focusPanel(panel);
        }, MENU_CLOSED);
      }
      say(connectionOpened(connection, hit, t(citedIn === 'evidence' ? 'evidence' : 'elementProperties'), t));
    },
    [finder, say],
  );
  const first = useCallback(() => {
    void finder.first().then((hit) => hit && opens(hit));
  }, [finder, opens]);

  const focusField = useCallback(() => {
    let frames = FRAMES;
    const attempt = () => {
      const node = field.current;
      if (node && node.getClientRects().length > 0) {
        node.focus();
        node.select();
      } else if (--frames > 0) requestAnimationFrame(attempt);
    };
    attempt();
  }, []);
  const start = useCallback(
    (from: HTMLElement | null) => {
      if (!from?.closest('[data-testid="find"]')) cameFrom.current = from === document.body ? null : from;
      now.current.showPanel();
      focusField();
    },
    [focusField],
  );

  const step = useCallback(
    async (by: 1 | -1) => {
      const at = document.activeElement;
      const inList = at?.closest('[data-testid="find"] [role="listbox"]') != null;
      // The diagram and the list read the element themselves.
      const isRead = inList || at?.closest('.af-canvas-host') != null;
      const to = await finder.step(by);
      if (to === null) {
        start(document.activeElement instanceof HTMLElement ? document.activeElement : null);
        return;
      }
      if (to === 'first' || to === 'last') {
        const words = now.current.t(to === 'first' ? 'findFirst' : 'findLast');
        // Seen as well as heard, in the panel, were it hidden.
        now.current.showPanel();
        setEnded(words);
        say(words);
        return;
      }
      open(to.hit);
      // The diagram reads only what is on it.
      const isHeard = inList || (isRead && panelOf(to.hit.kind) === null);
      say(isHeard ? now.current.t('findPlace', { place: to.place, total: to.of }) : openedWords(to.hit, to.place, to.of, now.current.t));
      // The row is drawn first where the step showed more of its group.
      if (inList) requestAnimationFrame(() => list.current?.focus(keyOf(to.hit)));
    },
    [finder, open, say, start],
  );

  const arrive = useCallback(
    (place: Place) => {
      returning.current = null;
      now.current.restore(place);
    },
    [],
  );
  const shownPackage = diagram?.package ?? null;
  const shownArchitecture = diagram?.architecture === true;
  useEffect(() => {
    const place = returning.current;
    if (place && place.package === shownPackage && place.architecture === shownArchitecture) arrive(place);
  }, [arrive, shownPackage, shownArchitecture]);
  const last = takePlace(places, isThere);
  const back = useCallback(() => {
    const taken = takePlace(places, now.current.isThere);
    if (!taken) return;
    const { place } = taken;
    const name = place.selected === null ? null : now.current.nameOf(place.selected);
    // An element since removed: the view alone.
    const to = name === null ? { ...place, selected: null } : place;
    setPlaces(taken.left);
    setEnded(null);
    led.current = to;
    const { here: from } = now.current;
    cameFrom.current = null;
    const module = to.package === null || to.package === from.package ? null : now.current.moduleName(to.package);
    if (name === null) say(now.current.t('findBackDone'));
    else say(module === null ? now.current.t('findBackAt', { id: name }) : now.current.t('findBackAtIn', { id: name, module }));
    if (from.package === to.package && from.architecture === to.architecture) {
      arrive(to);
      return;
    }
    returning.current = to;
    void now.current.showDiagram(to.package, to.architecture).then((done) => {
      if (!done && returning.current === to) returning.current = null;
    });
  }, [places, arrive, say]);

  const leave = useCallback(() => {
    const from = cameFrom.current;
    // Nothing was opened since Find was gone to.
    if (from?.isConnected && from.getClientRects().length > 0) {
      from.focus();
      return;
    }
    const hit = hitOpened(finder.state);
    const panel = hit && panelOf(hit.kind);
    if (panel && now.current.isShown(hit) && now.current.focusPanel(panel.id)) return;
    now.current.focusCanvas();
  }, [finder]);

  const drawn = state.answer?.found.drawn;
  const marks = useMemo<FoundMarks | null>(() => (drawn && drawn.whole.length + drawn.part.length > 0 ? { whole: new Set(drawn.whole), part: new Set(drawn.part) } : null), [drawn]);

  return {
    /** What the diagram marks of the results listed (FN14). */
    marks,
    /** Edit ▸ Find… and its keys, from the element that had the focus. */
    command: (command: FindCommand, from: HTMLElement | null) => {
      if (command === 'find') start(from);
      else void step(command === 'next' ? 1 : -1);
    },
    hasResults: (state.answer?.found.groups.length ?? 0) > 0,
    back,
    hasPlace: last !== null,
    /** What is said of Find, in a region that is there with its panel hidden too. */
    said: said || spoken,
    panel: {
      state,
      freshness,
      back: last === null ? null : { id: last.place.selected === null ? null : nameOf(last.place.selected), module: last.place.package === null || last.place.package === here.package ? null : moduleName(last.place.package) },
      hadPlace,
      isShown: (hit: FindHit) => isShown(hit) || (followed?.from === keyOf(hit) && (isOnItsWay || isShown(followed.to))),
      ended,
      fieldRef: field,
      listRef: list,
      onType: (text: string) => {
        setSaid('');
        setEnded(null);
        setChange(null);
        finder.type(text);
      },
      onSearch: (text: string) => finder.search(text),
      onFilter: (filters: FindFilters, words?: string) => {
        setSaid('');
        setEnded(null);
        const said = words ?? (filterCount(filters) === 0 ? now.current.t('findFiltersCleared') : null);
        setChange(said === null ? null : { words: said, by: filters });
        finder.filter(filters);
      },
      onChoosing: (open: boolean) => {
        if (open) {
          finder.offer();
          setChange(null);
        }
        setChoosing(open);
      },
      onFirst: first,
      onOpen: opens,
      connections,
      onConnection: connect,
      onMore: useCallback((kind: FindGroupKind) => void finder.more(kind), [finder]),
      onBack: back,
      onLeave: leave,
    },
  };
}
