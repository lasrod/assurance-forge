// What an editable text field does with its draft: the decisions of
// TextProperty.tsx, apart from React so they can be tested.
//
// The draft is what the field shows. `base` is the element's text the draft
// started from; `pending` is a text sent to the core and not yet answered.

/** What the core made of a text sent to it. */
export type TextOutcome = 'applied' | 'unchanged' | 'refused';

/**
 * The text to send when the field is applied, or null when there is nothing
 * to send. A draft the user has not changed is never sent, even when the
 * element's text has space around it that a single line would trim. A single
 * line is sent without the space around it; prose is sent as typed.
 */
export function toSend(draft: string, value: string, pending: string | null, multiline: boolean): string | null {
  if (draft === value) return null;
  const text = multiline ? draft : draft.trim();
  if (text === value || text === pending) return null;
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

/**
 * The draft once the core has answered for `sent`. Applied or unchanged, it
 * stays. Refused, a single line shows the element's text again, if the user
 * has not typed since; prose keeps what was written, which would otherwise
 * be lost, for the user to change or cancel with Escape.
 */
export function afterAnswer(draft: string, sent: string, outcome: TextOutcome, value: string, multiline: boolean): string {
  if (outcome !== 'refused' || multiline) return draft;
  return draft === sent ? value : draft;
}
