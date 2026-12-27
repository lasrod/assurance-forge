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

/** Which field `field` is, the same wherever its panel is drawn: whose, its test id, and which of those that share it. */
function placeOf(field: HTMLElement | null | undefined): string | null {
  const whose = field?.closest(`[${FIELDS_OF}]`);
  const id = field?.dataset.testid;
  if (!field || !whose || !id) return null;
  return [whose.getAttribute(FIELDS_OF), id, [...whose.querySelectorAll(`[data-testid="${id}"]`)].indexOf(field)].join(' ');
}

/** The drafts of the fields that went in the commit being made, each until a field takes it or the commit is over. */
const left = new Set<{ place: string | null; id: string | undefined; of: string; file: number; draft: unknown; apply: () => Remains<unknown> | void }>();

/** What a draft no field took leaves for the field drawn later in its place: `now`, and once the core has answered for it, `then`; undefined for nothing. */
export interface Remains<D> {
  now: D;
  then?: Promise<D | undefined>;
}

/** What is held for a field not on the page, by its place: the last of each. */
const held = new Map<string, { of: string; draft: unknown }>();

/** Holds what a draft of `place`, typed over the text `of`, leaves. */
function hold(place: string, of: string, remains: Remains<unknown>) {
  const entry = { of, draft: remains.now };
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
  /** The text the draft was typed over: a field of another is not given it. */
  of: string;
  /** What was typed and not sent; undefined for nothing. Asked as the field goes. */
  draft: () => D | undefined;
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
    const place = left.size > 0 || held.size > 0 ? placeOf(field()) : null;
    for (const each of left) {
      if (place === null || each.place !== place || each.of !== of || each.file !== files) continue;
      left.delete(each);
      typedFor.current = files;
      take(each.draft as D);
    }
    const kept = place === null ? undefined : held.get(place);
    if (place !== null && kept) {
      // Over another text, the element has changed since: let go.
      held.delete(place);
      if (kept.of === of) {
        typedFor.current = files;
        take(kept.draft as D);
      }
    }
    return () => {
      const { field, of, draft: asked, apply } = latest.current;
      const draft = typedFor.current === files ? asked() : undefined;
      if (draft === undefined) return;
      const each = { place: placeOf(field()), id: field()?.dataset.testid, of, file: files, draft, apply: () => apply(draft) };
      left.add(each);
      queueMicrotask(() => {
        if (!left.delete(each) || each.file !== files) return;
        const remains = each.apply();
        if (remains && each.place !== null) hold(each.place, of, remains);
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
