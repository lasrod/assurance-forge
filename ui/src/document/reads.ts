// What the core derives from the case, read again as it changes: the review, the
// registers, the glossary, the languages and the selection's details.
import { useCallback, useEffect, useRef, useState } from 'react';
import { findEdge } from '../canvas/draw';
import type { Core, DiagramAt, EditLanguages, UntaggedTexts, CseRegister, EvidenceRegister, Glossary, Guidelines, TermUses, Proposing, Review } from '../core/Core';
import { DROPPED, type Derived as DerivedName, type DerivedAnswer, type Laned } from '../core/lanes';
import type { Details } from '../properties/ElementProperties';

/** A derived answer as the page holds it: the last one, and whether it is being made again (RS10). */
export interface Derived<V> {
  value: V | null;
  /** Asked again and not yet answered: the value is kept, and is not to be acted on. */
  checking: boolean;
}

/**
 * What the core derives from the case, read again whenever the diagram is:
 * at each revision, in the interface language after a change of it, and
 * after a layout. Each read waits in the second lane (core/lanes.ts) and is
 * dropped unsent once a newer one is asked. The answers that come are shown
 * in the order they were asked, an older one only before a newer, and the
 * value is marked as being checked until the last one asked is answered.
 */
function useRead<K extends DerivedName>(core: Laned | null, diagram: DiagramAt | null, method: K, on = true): Derived<NonNullable<DerivedAnswer<K>>> {
  type V = NonNullable<DerivedAnswer<K>>;
  const [value, setValue] = useState<V | null>(null);
  const [checking, setChecking] = useState(false);
  const asked = useRef(0);
  const shown = useRef(0);
  useEffect(() => {
    asked.current += 1;
    const request = asked.current;
    const show = (next: V | null) => {
      if (request === asked.current) setChecking(false);
      if (request < shown.current) return;
      shown.current = request;
      setValue(next);
    };
    if (!core || !diagram) {
      show(null);
      return;
    }
    // Not read while off: the last answer stays, to be read again when on.
    if (!on) {
      setChecking(false);
      return;
    }
    setChecking(true);
    core.derived(method, diagram.revision, () => request === asked.current).then(
      (next) => {
        if (next !== DROPPED) show((next ?? null) as V | null);
        // Dropped for another revision with nothing asked since (the
        // diagram of an edit that could not be read): the value is checked
        // by its revision alone.
        else if (request === asked.current) setChecking(false);
      },
      () => show(null),
    );
  }, [core, diagram, method, on]);
  return { value, checking };
}

/**
 * The SCCG catalogue built in (milestone 3, step 5): asked for once the
 * core is there; the same for every case, with none open too.
 */
export function useGuidelines(core: Core | null) {
  const [guidelines, setGuidelines] = useState<Guidelines | null | 'unavailable'>(null);
  useEffect(() => {
    if (!core) return;
    let current = true;
    // None, or no answer: the panel says the catalogue is unavailable.
    core.guidelines().then(
      (found) => {
        if (current) setGuidelines(found ?? 'unavailable');
      },
      () => {
        if (current) setGuidelines('unavailable');
      },
    );
    return () => {
      current = false;
    };
  }, [core]);
  return guidelines;
}

/**
 * The open case's review (milestone 4, step 1): read again when the
 * document changes, since a finding's state is against the case as it is,
 * when the review does (`reviewRevision`, from the problem list), and once
 * every open proposal, or one asked for before the others, is made again
 * after a change (`rebased`, RS6).
 */
export function useReview(
  core: Laned | null,
  diagram: DiagramAt | null,
  reviewRevision: number | null,
  of = 0,
  rebased = 0,
  /** Which review is open now (`reviewsNow` of the document). */
  now: () => number = () => 0,
): Derived<Review> & { /** The case's revision the review shown was read at (the browser tests read it). */ at: number | null; /** Which review it is, at least: asked before it was read (#1783). */ reviews: number } {
  // Held with the file it was read for (`of`, the count of files opened):
  // an earlier file's review is none, from the render that shows the new
  // file, so what it holds (the active review request, DL16) is never taken
  // for the new file's while the new one is read.
  const [review, setReview] = useState<{ found: Review | null; of: number; at: number | null; reviews: number }>({ found: null, of, at: null, reviews: 0 });
  const [checking, setChecking] = useState(false);
  const asked = useRef(0);
  useEffect(() => {
    asked.current += 1;
    const request = asked.current;
    const reviews = now();
    if (!core || !diagram) {
      setReview({ found: null, of, at: null, reviews });
      setChecking(false);
      return;
    }
    setChecking(true);
    // In the second lane, dropped unsent once a newer read is asked.
    core.derived('review', diagram.revision, () => request === asked.current).then(
      (found) => {
        if (request !== asked.current) return;
        if (found !== DROPPED) setReview({ found, of, at: diagram.revision, reviews });
        setChecking(false);
      },
      () => {
        if (request !== asked.current) return;
        setReview({ found: null, of, at: null, reviews });
        setChecking(false);
      },
    );
  }, [core, diagram, reviewRevision, of, rebased, now]);
  return { value: review.of === of ? review.found : null, checking: review.of === of && checking, at: review.of === of ? review.at : null, reviews: review.reviews };
}

/** The case's glossary. */
export function useGlossary(core: Laned | null, diagram: DiagramAt | null): Derived<Glossary> {
  return useRead(core, diagram, 'glossary');
}

/** Where the statements use the glossary's terms (L4). */
export function useTermUses(core: Laned | null, diagram: DiagramAt | null): Derived<TermUses> {
  return useRead(core, diagram, 'termUses');
}

/**
 * The proposal open and what it adds, changes and removes (PP4), read at
 * each revision; null when none is open.
 */
export function useProposing(core: Laned | null, diagram: DiagramAt | null): Derived<Proposing> {
  return useRead(core, diagram, 'proposing');
}

/**
 * The evidence register: each node drawn as a Solution (EV1), its locations
 * in the interface language. Read only while `on`: while the register is
 * shown or a Solution's locations are (RS11). While it is off the core is
 * not asked and the last answer stays, so the tab and Element Properties
 * show it until the read made when it is on again comes.
 */
export function useEvidence(core: Laned | null, diagram: DiagramAt | null, on: boolean): Derived<EvidenceRegister> {
  return useRead(core, diagram, 'evidence', on);
}

/**
 * The CSE register: each pairing of evidence with a claim (CS1). Read only
 * while the user has it on (CS11); while it is off the core is not asked.
 */
export function useCse(core: Laned | null, diagram: DiagramAt | null, on: boolean): Derived<CseRegister> {
  return useRead(core, on ? diagram : null, 'cse');
}

/**
 * The two languages the open case's texts are written in, and the others
 * it holds (LG2, LG4): read again with each diagram, since a text written
 * in a language the file did not hold, or the interface language changed,
 * can change them. Null while nothing is open. The languages of the file
 * before stay until the core answers for the one opened: the last answered
 * for is the third, as `opened` counts them.
 */
export function useEditLanguages(core: Core | null, diagram: DiagramAt | null, opened: number): [EditLanguages | null, (next: EditLanguages) => void, number | null] {
  const [languages, setLanguages] = useState<EditLanguages | null>(null);
  const [answered, setAnswered] = useState<number | null>(null);
  // What a choice of the second language answered (#1322): the revision,
  // and so the diagram, stay, and the core's answer is taken as it is.
  // A read begun before it is not taken after it.
  const taken = useRef(0);
  const take = useCallback((next: EditLanguages) => {
    taken.current += 1;
    setLanguages((now) => (sameLanguages(now, next) ? now : next));
  }, []);
  useEffect(() => {
    if (!core || !diagram) {
      setLanguages(null);
      return;
    }
    let current = true;
    const asked = taken.current;
    core.editLanguages().then(
      (next) => {
        if (!current) return;
        setAnswered(opened);
        if (asked === taken.current) setLanguages((now) => (sameLanguages(now, next) ? now : next));
      },
      () => {
        if (current) setLanguages(null);
      },
    );
    return () => {
      current = false;
    };
  }, [core, diagram, opened]);
  return [languages, take, answered];
}

/**
 * How many of the open case's texts have no language (#1195), with the
 * languages its file holds, for Edit ▸ Set language of untagged texts…:
 * counted only when `ask` is called, as the menu bar is used, and once for
 * each revision, never after every edit on its own. Null while nothing is
 * open, or the count for the diagram shown has not been asked or answered.
 */
export function useUntaggedTexts(core: Core | null, diagram: DiagramAt | null): [UntaggedTexts | null, () => void] {
  const [untagged, setUntagged] = useState<UntaggedTexts | null>(null);
  // The revision last asked about, so that one is asked once.
  const asked = useRef<{ core: Core; revision: number } | null>(null);
  const revision = diagram?.revision ?? null;
  const ask = useCallback(() => {
    if (!core || revision === null) return;
    if (asked.current?.core === core && asked.current.revision === revision) return;
    const mine = { core, revision };
    asked.current = mine;
    core.untaggedTexts(null).then(
      (next) => {
        // An answer overtaken by a later revision's is not shown over it.
        if (next && asked.current === mine) setUntagged(next);
      },
      () => {
        // Asked again the next time the menu bar is used.
        if (asked.current === mine) asked.current = null;
      },
    );
  }, [core, revision]);
  return [untagged && revision !== null && untagged.revision === revision ? untagged : null, ask];
}

function sameLanguages(a: EditLanguages | null, b: EditLanguages | null): boolean {
  if (a === null || b === null) return a === b;
  return a.interface === b.interface && a.reads === b.reads && a.english === b.english && a.second === b.second && (a.secondFrom ?? null) === (b.secondFrom ?? null) && a.others.join() === b.others.join();
}

/**
 * What Element Properties shows: the core's details of the selected node or
 * relationship, read again when the diagram is (its text follows the
 * language). An answer for a selection that has since changed is dropped.
 * Null while nothing is selected or the first answer is awaited; `none` when
 * the core has nothing to say of what is selected, or could not be asked. A line of the
 * architecture view is of no SACM element, and is read as one of that view
 * (#1684).
 */
export function useDetails(core: Core | null, selected: string | null, diagram: DiagramAt | null) {
  const [details, setDetails] = useState<Details | null>(null);
  useEffect(() => {
    if (!core || !selected || !diagram) {
      setDetails(null);
      return;
    }
    let current = true;
    // A node by its id; else one edge, whose relationship the core describes.
    const edge = diagram.diagram.nodes.some((node) => node.id === selected) ? null : findEdge(diagram.diagram, selected);
    const read = async (): Promise<Details | null> => {
      if (!edge) {
        const element = await core.element(selected);
        return element && { type: 'element', element, revision: diagram.revision };
      }
      if (diagram.architecture) {
        const line = await core.moduleLine(edge.relationship);
        return line && { type: 'moduleLine', line, edge };
      }
      const [relationship, below] = await Promise.all([
        core.relationship(edge.relationship),
        // A solid ball's label is the element's below the line (W56, #1579): without it, the line alone.
        edge.multiplicity?.kind === 'many' ? core.element(edge.to).catch(() => null) : null,
      ]);
      return relationship && { type: 'relationship', relationship, edge, below, revision: diagram.revision };
    };
    read().then(
      (next) => {
        if (current) setDetails(next ?? { type: 'none', selected });
      },
      () => {
        if (current) setDetails({ type: 'none', selected, failed: true });
      },
    );
    return () => {
      current = false;
    };
  }, [core, selected, diagram]);
  return details;
}
