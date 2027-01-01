// A text field taken off the page with a draft in it (#1251). DATUM's
// Workspace draws its panels anew when the window's width changes its tier,
// as narrowing the window or zooming does, and React sends no blur for a
// field removed with the focus in it. Where the panel is drawn in both
// widths, the same field is drawn again at once and DATUM gives it the focus
// back: it takes the draft over, so the person types on, and Escape still
// cancels. Where no field takes it, the panel has gone, and what was typed is
// applied, as when the field is left. A text on its way then, or one the core
// refuses, has no field to be shown in: it is held for the one drawn later in
// the same text of the case, as when the panel is opened again (#1262). Each
// field names that text as the case does, not by where it is drawn, which an
// edit or an Undo changes (S11).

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
  onWay.clear();
}

/** The attribute of what opens the field of a text that has none on the page: the text, as {@link textNamed} names it. */
export const OPENS = 'data-opens';

/**
 * Names a text of what the fields round it are of (`FIELDS_OF`): the
 * attribute, and the ids of the parts it is of, such as an artifact, as the
 * commands name them; a null part is one still to be made. Never by where
 * the field is drawn or numbered, which an edit or an Undo changes. Null
 * where a part has no id: the text is then shown in no other field.
 */
export function textNamed(attribute: string, ...parts: (string | null)[]): string | null {
  return parts.includes('') ? null : JSON.stringify([attribute, ...parts]);
}

/** Which text a field writes: whose, which of its texts, and in which language, '' for none. */
export interface FieldPlace {
  whose: string;
  what: string;
  writes: string;
  /** The language the field says it writes, where it says one; null is a text in none. */
  language?: string | null;
  /** The field's test id, which says the panel that draws it. */
  id: string;
}

function placeOf(field: HTMLElement | null | undefined, { what, writes = '', language }: Pick<KeptDraft<unknown>, 'what' | 'writes' | 'language'>): FieldPlace | null {
  const whose = field?.closest(`[${FIELDS_OF}]`)?.getAttribute(FIELDS_OF);
  if (!field || !whose || what === null) return null;
  return { whose, what, writes, language, id: field.dataset.testid ?? '' };
}

/** Which text it is, by which one is held and told from another. */
export const keyOf = ({ whose, what, writes }: FieldPlace) => JSON.stringify([whose, what, writes]);

/** Whether both are the same text's field. */
export const samePlace = (a: FieldPlace, b: FieldPlace) => keyOf(a) === keyOf(b);

/** The drafts of the fields that went in the commit being made, each until a field takes it or the commit is over. */
const left = new Set<{ place: string | null; id: string | undefined; of: string; file: number; draft: unknown; kept: boolean; apply: () => Remains<unknown> | void }>();

/** What a draft no field took leaves for the field drawn later in its place: `now`, and once the core has answered for it, `then`; undefined for nothing. */
export interface Remains<D> {
  now: D;
  then?: Promise<D | undefined>;
}

interface Held {
  of: string;
  draft: unknown;
  parts: FieldPlace | null;
  kept: () => boolean;
  /** Looked for by the user and found in no field: not counted, until one shows it again. */
  passed: boolean;
}

/** What is held for a field not on the page, by the text it is of: the last of each. One of a text not known is held for no field. */
const held = new Map<string | symbol, Held>();

/** A text the core refused, or did not answer for, which is in its field alone: `field`, on the page, or the one drawn later in `place`. */
export interface UnappliedText {
  field: HTMLElement | null;
  place: FieldPlace | null;
  /** No field was found for it: it is not counted any more, unless one shows it later. */
  pass?: () => void;
}

/** The fields on the page, each answering its text where that is kept there alone. */
const onPage = new Set<() => UnappliedText | null>();

/** The texts of the file shown that were sent and not applied, and are in their fields alone (S11): those on the page, then those of fields drawn later. */
export function unappliedTexts(): UnappliedText[] {
  const shown = [...onPage].map((each) => each()).filter((each) => each !== null);
  const waiting = [...held.values()].filter((each) => each.kept() && !each.passed);
  return [...shown, ...waiting.map((each) => ({ field: null, place: each.parts, pass: () => void (each.passed = true) }))];
}

/** The texts of the file shown sent and not answered, each until it is. */
const onWay = new Set<object>();

/** How many there are: known as one is sent, before anything says what became of it. */
export const textsOnWay = () => onWay.size;

/** Counts a text sent now. Answers what to call when it is answered. */
export function sentNow(): () => void {
  const sent = {};
  onWay.add(sent);
  return () => void onWay.delete(sent);
}

/** Holds what a draft for the text `parts`, typed over `of`, leaves. */
function hold(parts: FieldPlace | null, of: string, remains: Remains<unknown>, kept: (draft: unknown) => boolean) {
  const place = parts === null ? Symbol() : keyOf(parts);
  const entry: Held = { of, draft: remains.now, parts, kept: () => kept(entry.draft), passed: false };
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
  /** The text the draft was typed over: a field drawn at once over another is not given it, unless it is kept (`kept`). */
  of: string;
  /** The text it writes, as {@link textNamed} names it, and in which language. */
  what: string | null;
  writes?: string;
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
    const { field, of, take } = latest.current;
    const parts = left.size > 0 || held.size > 0 ? placeOf(field(), latest.current) : null;
    const place = parts && keyOf(parts);
    for (const each of left) {
      if (place === null || each.place !== place || (each.of !== of && !each.kept) || each.file !== files) continue;
      left.delete(each);
      typedFor.current = files;
      take(each.draft as D);
    }
    const waiting = place === null ? undefined : held.get(place);
    if (waiting) {
      held.delete(place!);
      // Over another text too: it was not applied, or its answer, to come, may say so.
      typedFor.current = files;
      take(waiting.draft as D);
    }
    const keptHere = () => {
      const { field, kept } = latest.current;
      return typedFor.current === files && kept() ? { field: field() ?? null, place: placeOf(field(), latest.current) } : null;
    };
    onPage.add(keptHere);
    return () => {
      onPage.delete(keptHere);
      const { field, of, draft: asked, apply, kept } = latest.current;
      const draft = typedFor.current === files ? asked() : undefined;
      if (draft === undefined) return;
      const parts = placeOf(field(), latest.current);
      const each = { place: parts && keyOf(parts), id: field()?.dataset.testid, of, file: files, draft, kept: kept(draft), apply: () => apply(draft) };
      left.add(each);
      queueMicrotask(() => {
        if (!left.delete(each) || each.file !== files) return;
        const remains = each.apply();
        if (remains) hold(parts, of, remains, (draft) => kept(draft as D));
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
