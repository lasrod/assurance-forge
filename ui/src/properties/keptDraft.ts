// A text field taken off the page with a draft in it (#1251). DATUM's
// Workspace draws its panels anew when the window's width changes its tier,
// as narrowing the window or zooming does, and React sends no blur for a
// field removed with the focus in it. Where the panel is drawn in both
// widths, the same field is drawn again at once and DATUM gives it the focus
// back: it takes the draft over, so the person types on, and Escape still
// cancels. Where no field takes it, the panel has gone, and what was typed is
// applied, as when the field is left. A text on its way then, or one the core
// refuses, has no field to be shown in: it is held for the one drawn later in
// the same place over the same text, as when the panel is opened again (#1262).

import { useLayoutEffect, useRef } from 'react';

/**
 * The attribute that says whose texts the fields in it are: an element's, a
 * term's, the pattern's. A draft is taken over by a field of the same one
 * only; a field in none only applies its own.
 */
export const FIELDS_OF = 'data-af-fields-of';

/** Counts the files opened: a draft typed in one is never taken or applied in the next. */
let files = 0;

/** Which file is shown, by a count of those opened: what is kept of one is not of the next. */
export const filesShown = () => files;

/** Another file is shown from now on. */
export function fileShown() {
  files += 1;
  held.clear();
}

/**
 * Which field a field is, the same wherever its panel is drawn: whose, its
 * test id, which of those that share it, and which of the texts shown there
 * it writes, as of a name in one of two languages.
 */
export interface FieldPlace {
  whose: string;
  id: string;
  at: number;
  holds: string;
  /** The language it writes, where it says one; null is a text in none. */
  language?: string | null;
}

function partsOf(field: HTMLElement | null | undefined, { holds = '', language }: { holds?: string; language?: string | null }): FieldPlace | null {
  const whose = field?.closest(`[${FIELDS_OF}]`);
  const id = field?.dataset.testid;
  if (!field || !whose || !id) return null;
  return { whose: whose.getAttribute(FIELDS_OF)!, id, at: [...whose.querySelectorAll(`[data-testid="${id}"]`)].indexOf(field), holds, language };
}

const spotOf = (place: FieldPlace) => [place.whose, place.id, place.at].join(' ');
const keyOf = (place: FieldPlace) => `${spotOf(place)} ${place.holds}`;

/** The field on the page where `place` is, whichever of its texts it writes, or null. */
export function fieldAt({ whose, id, at }: FieldPlace): HTMLElement | null {
  for (const round of document.querySelectorAll(`[${FIELDS_OF}="${CSS.escape(whose)}"]`)) {
    const field = round.querySelectorAll<HTMLElement>(`[data-testid="${CSS.escape(id)}"]`)[at];
    if (field) return field;
  }
  return null;
}

/** Whether both are the same text's field. */
export const samePlace = (a: FieldPlace, b: FieldPlace) => keyOf(a) === keyOf(b);

/** The drafts of the fields that went in the commit being made, each until a field takes it or the commit is over. */
const left = new Set<{ place: string | null; id: string | undefined; of: string; file: number; draft: unknown; kept: boolean; apply: () => Remains<unknown> | void }>();

/** What a draft no field took leaves for the field drawn later in its place: `now`, and once the core has answered for it, `then`; undefined for nothing. */
export interface Remains<D> {
  now: D;
  then?: Promise<D | undefined>;
}

/** What is held for a field not on the page, by its place: the last of each. */
const held = new Map<string, { of: string; draft: unknown; parts: FieldPlace; kept: () => boolean }>();

/** A text the core refused, or did not answer for, which is in its field alone: `field`, on the page, or the one drawn later in `place`. */
export interface UnappliedText {
  field: HTMLElement | null;
  place: FieldPlace | null;
}

/** The fields on the page, each answering its text where that is kept there alone. */
const onPage = new Set<() => UnappliedText | null>();

/** The texts of the file shown that were sent and not applied, and are in their fields alone (S11): those on the page, then those of fields drawn later. */
export function unappliedTexts(): UnappliedText[] {
  const shown = [...onPage].map((each) => each()).filter((each) => each !== null);
  return [...shown, ...[...held.values()].filter((each) => each.kept()).map(({ parts }) => ({ field: null, place: parts }))];
}

/** Holds what a draft of `place`, typed over the text `of`, leaves. */
function hold(parts: FieldPlace, of: string, remains: Remains<unknown>, kept: (draft: unknown) => boolean) {
  const place = keyOf(parts);
  const entry = { of, draft: remains.now, parts, kept: () => kept(entry.draft) };
  held.set(place, entry);
  void remains.then?.then((draft) => {
    if (held.get(place) !== entry) return;
    if (draft === undefined) held.delete(place);
    else entry.draft = draft;
  });
}

export interface KeptDraft<D> {
  /** The field on the page. */
  field: () => HTMLInputElement | HTMLTextAreaElement | null | undefined;
  /** The text the draft was typed over: a field of another is not given it, unless it is kept (`kept`). */
  of: string;
  /** Which of the texts shown in its place it is of, and the language it writes. */
  holds?: string;
  language?: string | null;
  /** What was typed and not sent; undefined for nothing. Asked as the field goes. */
  draft: () => D | undefined;
  /** Whether the text the field shows, or that of `draft`, held for one drawn later, was not applied and is there alone: it is never let go for a field of it being drawn. */
  kept: (draft?: D) => boolean;
  /** Applies it, no field having taken it. Answers what is left of it to show, for a field drawn later. */
  apply: (draft: D) => Remains<D> | void;
  /** Takes over the draft of the field this one was drawn in the place of, at once or later. */
  take: (draft: D) => void;
}

/** Keeps a field's draft as the field goes. Answers what the field calls as it is typed in. */
export function useKeptDraft<D>(kept: KeptDraft<D>): () => void {
  const typedFor = useRef<number | null>(null);
  const latest = useRef(kept);
  latest.current = kept;
  // Of one commit, React runs every removed field's cleanup first, then each
  // new field's effect, then the Workspace's, which moves the focus.
  useLayoutEffect(() => {
    const { field, of, take, kept: isKept } = latest.current;
    const parts = left.size > 0 || held.size > 0 ? partsOf(field(), latest.current) : null;
    const place = parts && keyOf(parts);
    for (const each of left) {
      if (place === null || each.place !== place || (each.of !== of && !each.kept) || each.file !== files) continue;
      left.delete(each);
      typedFor.current = files;
      take(each.draft as D);
    }
    for (const [key, each] of parts === null ? [] : [...held]) {
      if (spotOf(each.parts) !== spotOf(parts!)) continue;
      const kept = isKept(each.draft as D);
      // One kept for another text shown here, as in the other language, waits for its own field.
      if (key !== place && kept) continue;
      held.delete(key);
      // Over another text, the element has changed since: let go, unless it is kept.
      if (key !== place || (each.of !== of && !kept)) continue;
      typedFor.current = files;
      take(each.draft as D);
    }
    const keptHere = () => {
      const { field, kept } = latest.current;
      return typedFor.current === files && kept() ? { field: field() ?? null, place: partsOf(field(), latest.current) } : null;
    };
    onPage.add(keptHere);
    return () => {
      onPage.delete(keptHere);
      const { field, of, draft: asked, apply, kept } = latest.current;
      const draft = typedFor.current === files ? asked() : undefined;
      if (draft === undefined) return;
      const parts = partsOf(field(), latest.current);
      const each = { place: parts && keyOf(parts), id: field()?.dataset.testid, of, file: files, draft, kept: kept(draft), apply: () => apply(draft) };
      left.add(each);
      queueMicrotask(() => {
        if (!left.delete(each) || each.file !== files) return;
        const remains = each.apply();
        if (remains && parts !== null) hold(parts, of, remains, (draft) => kept(draft as D));
      });
    };
  }, []);
  return () => {
    typedFor.current = files;
  };
}

/** Lets go of the draft of the field of test id `id`: what drew it has taken it over. */
export function letGo(id: string) {
  for (const each of left) if (each.id === id) left.delete(each);
}

/**
 * Shows a draft taken over in the field at once, before React draws it, so
 * that DATUM finds the two fields alike and moves the caret too.
 */
export function showAtOnce(field: HTMLInputElement | HTMLTextAreaElement | null | undefined, text: string) {
  if (field) field.value = text;
}
