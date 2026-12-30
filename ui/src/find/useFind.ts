// Find in the application (#1918, step 3 of docs/roadmap/find.md): the
// panel's state and focus, a result opened on the diagram, the keys, and the
// way back to the place the user chose before.

import { useCallback, useEffect, useRef, useState, useSyncExternalStore } from 'react';

import type { Viewport } from '../canvas/draw';
import type { Core, FindFilters, FindGroupKind, FindHit, Problems } from '../core/Core';
import type { ListBoxHandle } from '../design';
import type { DiagramAt } from '../core/Core';
import type { Say } from '../shared/nodeNames';
import { useFreshness } from '../shell/checking';
import type { FindCommand } from '../shell/shortcuts';
import { filterCount, Finder, hitOpened, placeOf } from './finder';
import { useSpoken } from './FindPanel';
import { keepPlace, takePlace } from './places';
import { keyOf, packageOf, panelOf, problemsInWords, selectedBy } from './results';
import type { Language } from '../i18n/messages';

/** What was on screen, to come back to. */
export interface Place {
  /** The view over the diagram, or null for the diagram. */
  centre: string | null;
  package: string | null;
  architecture: boolean;
  viewport: Viewport | null;
  selected: string | null;
  /** The bottom dock is open: closed again where a result opened it. */
  dockOpen: boolean;
}

/** Whether both are the same element, or the same view with none: moving the diagram about makes no other place. */
const isSamePlace = (a: Place, b: Place) => a.centre === b.centre && a.package === b.package && a.architecture === b.architecture && a.selected === b.selected;

function openedWords(hit: FindHit, place: number, total: number, t: Say): string {
  const panel = panelOf(hit.kind);
  if (panel) return t('findOpenedIn', { id: hit.identifier, panel: t(panel.name), place, total });
  return t('findOpened', { id: hit.identifier, place, total });
}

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
  here: Place;
  /** Shows a result where it is read, the focus staying where it is. */
  show: (hit: FindHit) => void;
  /** Whether what a result showed is still what is chosen there. */
  isShown: (hit: FindHit) => boolean;
  /** Gives the focus to what a result chose in its panel: false with nothing there. */
  focusPanel: (panel: 'glossary' | 'review' | 'problems') => boolean;
  /** Shows the diagram of a package, with nothing selected yet: false when it could not be. */
  showDiagram: (pkg: string | null, architecture: boolean) => Promise<boolean>;
  /** Puts back what was selected, the view of the diagram and what lay over it. */
  restore: (place: Place) => void;
  isThere: (place: Place) => boolean;
  /** An element by its identifier, or null for one that is gone. */
  nameOf: (id: string) => string | null;
  showPanel: () => void;
  focusCanvas: () => void;
  t: Say;
}

export function useFind({ core, opened, diagram, reads, language, problems, reviewRevision, here, show, isShown, focusPanel, showDiagram, restore, isThere, nameOf, showPanel, focusCanvas, t }: FindInApp) {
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
  const now = useRef({ here, show, focusPanel, showDiagram, restore, isThere, nameOf, showPanel, focusCanvas, t });
  now.current = { here, show, focusPanel, showDiagram, restore, isThere, nameOf, showPanel, focusCanvas, t };

  // Said again when it is the same as before: a live region says only a change.
  const say = useCallback((words: string) => setSaid((last) => (last === words ? `${words}\u00a0` : words)), []);

  useEffect(() => {
    finder.reset();
    setChange(null);
    given.current = null;
    setPlaces([]);
    setHadPlace(false);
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

  const open = useCallback(
    (hit: FindHit) => {
      const { here: from } = now.current;
      // Read now: React may make the change after `led` has moved on.
      const before = led.current;
      setPlaces((kept) => keepPlace(kept, from, before, isSamePlace));
      setHadPlace(true);
      setEnded(null);
      const selected = selectedBy(hit);
      led.current = selected === undefined ? from : { centre: null, package: packageOf(hit), architecture: false, viewport: null, selected, dockOpen: true };
      returning.current = null;
      finder.open(hit);
      now.current.show(hit);
    },
    [finder],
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
    say(now.current.t(name === null ? 'findBackDone' : 'findBackAt', name === null ? undefined : { id: name }));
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
    const hit = hitOpened(finder.state);
    const panel = hit && panelOf(hit.kind);
    if (panel && now.current.focusPanel(panel.id)) return;
    if (finder.state.opened === null && from?.isConnected && from.getClientRects().length > 0) from.focus();
    else now.current.focusCanvas();
  }, [finder]);

  return {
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
      back: last === null ? null : last.place.selected === null ? '' : (nameOf(last.place.selected) ?? ''),
      hadPlace,
      isShown,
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
      onMore: useCallback((kind: FindGroupKind) => void finder.more(kind), [finder]),
      onBack: back,
      onLeave: leave,
    },
  };
}
