// What an editable text field does with its draft: the decisions of
// TextProperty.tsx, apart from React so they can be tested.
//
// The draft is what the field shows. `base` is the element's text the draft
// started from; `pending` is a text sent to the core and not yet answered.

import type { NodeKind } from '../core/Core';

/** What the core made of a text sent to it. */
export type TextOutcome = 'applied' | 'unchanged' | 'refused';

/**
 * A text refused, with why in the interface's words: the field keeps what
 * was typed, marked invalid, and says the reason beside it (#1300).
 */
export interface TextRefusal {
  outcome: 'refused';
  reason: string;
  /**
   * Whether the field said it would say the reason, asked as the refusal
   * came; false: the status line says it, and the field shows it only if it
   * can keep the text all the same. Absent is true.
   */
  said?: boolean;
}

/** Told what became of an edit beside its outcome: not answered, or refused with this code, of an element of this kind. */
interface Hearing {
  unanswered: () => void;
  refused?: (code: string, about: NodeKind | null) => void;
}

let hearing: Hearing | null = null;

/**
 * Sends a text with `send`, and calls `unanswered` when the core does not
 * answer the edit it asks for, before that edit's outcome is given: the
 * outcome is a refusal's then, as every other caller reads it, and a field
 * is not to take it for one (#1784). The edit is the one `send` asks for
 * before it first waits. `refused` is told why the core refused it, for the
 * field to show also where its answer does not say (S11).
 */
export function sendHearing<T>(send: () => T, unanswered: () => void, refused?: Hearing['refused']): T {
  const before = hearing;
  hearing = { unanswered, refused };
  try {
    return send();
  } finally {
    hearing = before;
  }
}

/** What to call if the core does not answer the edit asked for now: asked before anything is waited for. */
export const heardBy = (): (() => void) | null => hearing?.unanswered ?? null;

/** What to tell why the core refused the edit asked for now: asked before anything is waited for. */
export const refusalHeardBy = (): Hearing['refused'] | null => hearing?.refused ?? null;

/** What a field hears of a text sent: its outcome, or a refusal it says. */
export type TextAnswer = TextOutcome | TextRefusal;

/**
 * The element's text once the answers on their way are read: the text sent
 * last and not yet answered, else the one last applied (which an answer may
 * not show yet), else the one shown.
 */
export function standing(pending: string | null, applied: string | null, value: string): string {
  return pending ?? applied ?? value;
}

/**
 * The text to send when the field is applied, or null when there is nothing
 * to send: none when the draft is the element's text as it will stand
 * (`current`, {@link standing}). A draft the user has not changed is never
 * sent, even when the element's text has space around it that a single line
 * would trim. A single line is sent without the space around it; prose is
 * sent as typed.
 */
export function toSend(draft: string, current: string, multiline: boolean): string | null {
  if (draft === current) return null;
  const text = multiline ? draft : draft.trim();
  if (text === current) return null;
  return text;
}

/**
 * The draft once the element's text has become `value`: it follows, unless
 * the user has typed since the text it started from, the one sent and the
 * one last applied (`applied`, which an answer may not have shown yet),
 * which would be lost.
 */
export function followValue(draft: string, base: string, pending: string | null, value: string, applied: string | null = null): string {
  return draft === base || draft === pending || draft === applied ? value : draft;
}

/**
 * The draft once a newer answer holds the same text as the one before. An
 * answer between them, which held the text last applied, may have been
 * dropped unseen (a text set, then taken back before it was read; RS5): the
 * draft follows if nothing is on its way and it is the text it started from
 * or the one applied. A text on its way is left to its own answer.
 */
export function followAnswer(draft: string, base: string, pending: string | null, value: string, applied: string | null): string {
  return pending !== null ? draft : followValue(draft, base, null, value, applied);
}
