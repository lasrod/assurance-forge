// A text field taken off the page with a draft in it (#1251). DATUM's
// Workspace draws its panels anew when the window's width changes its tier,
// as narrowing the window or zooming does, and React sends no blur for a
// field removed with the focus in it. Where the panel is drawn in both
// widths, the same field is drawn again at once and DATUM gives it the focus
// back: it takes the draft over, so the person types on, and Escape still
// cancels. Where no field takes it, the panel has gone, and what was typed is
// applied, as when the field is left.

import { useLayoutEffect, useRef } from 'react';

/** Counts the files opened: a draft typed in one is never taken or applied in the next. */
let files = 0;

/** Another file is shown from now on. */
export function fileShown() {
  files += 1;
}

/** The drafts of the fields that went in the commit being made, each until a field takes it or the commit is over. */
const left = new Set<{ field: string; of: string; file: number; draft: unknown; apply: () => void }>();

export interface KeptDraft<D> {
  /** The field's test id, the same wherever its panel is drawn. */
  field: string;
  /** The text the draft was typed over: with `field`, what says it is the same one. */
  of: string;
  /** What was typed and not sent; undefined for nothing. Asked as the field goes. */
  draft: () => D | undefined;
  /** Applies it, no field having taken it. */
  apply: (draft: D) => void;
  /** Takes over the draft of the field this one was drawn in the place of. */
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
    for (const each of left) {
      if (each.field !== field || each.of !== of || each.file !== files) continue;
      left.delete(each);
      typedFor.current = files;
      take(each.draft as D);
    }
    return () => {
      const { field, of, draft: asked, apply } = latest.current;
      const draft = typedFor.current === files ? asked() : undefined;
      if (draft === undefined) return;
      const each = { field, of, file: files, draft, apply: () => apply(draft) };
      left.add(each);
      queueMicrotask(() => {
        if (left.delete(each) && each.file === files) each.apply();
      });
    };
  }, []);
  return () => {
    typedFor.current = files;
  };
}

/** Lets go of `field`'s draft: something that was on the page already has taken it over. */
export function letGo(field: string) {
  for (const each of left) if (each.field === field) left.delete(each);
}

/**
 * Shows a draft taken over in the field at once, before React draws it, so
 * that DATUM finds the two fields alike and moves the caret too.
 */
export function showAtOnce(field: HTMLInputElement | HTMLTextAreaElement | null | undefined, text: string) {
  if (field) field.value = text;
}
