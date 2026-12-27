// One editable text of the selected element: a single line (the identifier,
// the name) or prose (the description). What is typed is a draft until it is
// applied: on leaving the field, on Enter in a single line, on Ctrl+Enter
// (⌘Enter) in prose, and when the field goes with its panel (keptDraft.ts). Escape puts back the element's text and keeps the focus
// in the field; a second Escape, with nothing to put back, is the panel's
// (DATUM's draft and commit). A text refused with a reason stays, marked
// invalid, with the reason under it, until it is changed (DATUM's
// ChoiceField does the same; #1300). What the draft does is decided in textDraft.ts.

import { createContext, useContext, useId, useLayoutEffect, useRef, useState, type KeyboardEvent, type ReactNode } from 'react';
import { FieldLabel } from '../design';
import { showAtOnce, useKeptDraft } from './keptDraft';
import { followAnswer, followValue, sendHearing, standing, toSend, type TextAnswer, type TextOutcome } from './textDraft';
import { langOf } from '../shared/caseText';
import type { NodeKind } from '../core/Core';

/** Why the core refused a text, in the interface's words, and what marks it as an error: for a field whose `onCommit` answers no reason (S11). */
export const RefusalWordsContext = createContext<{ reason: (code: string, about: NodeKind | null) => string; error: string; notApplied: string } | null>(null);

export interface TextPropertyProps {
  /** The interface's words, or a text of the case in its language, as what a report covers (#1489). */
  label: ReactNode;
  /** The element's text, as the core gave it. */
  value: string;
  /**
   * The answer `value` is of, such as its revision: when it changes the
   * field follows `value` even if the text is the same, since an answer in
   * between may have been dropped unseen (a text set, then taken back
   * before the answer that held it was read; RS5).
   */
  of?: unknown;
  /**
   * Which text of what the panel shows it is (`textNamed`), and the language
   * it writes, where the text is held in languages. What was typed in it is
   * never handed to a field of another (keptDraft.ts); null where the text
   * cannot be told from others, and then to none.
   */
  what: string | null;
  writes?: string;
  /**
   * Applies the text, and answers what the core made of it. A refusal with
   * its reason keeps what was typed, a single line too, marked invalid, and
   * says the reason under the field and to a screen reader (#1300). Answer
   * one only when `takes`, asked as the refusal comes, says the field will:
   * it is on the page, shows the text refused and nothing sent after it,
   * and can say an error (`errorLabel`). Otherwise another must say it.
   * `onMade` is told the revision an applied edit made, before the answer.
   * One the core did not answer (`sendHearing`), or that rejects, is no
   * refusal: with no reason given, what was typed is kept, not marked, and
   * sent again by an edit in the field or Enter, not as it is left (S11).
   */
  onCommit: (text: string, takes: () => boolean, onMade: (revision: number) => void) => Promise<TextAnswer>;
  /** What marks a reason as an error, in the interface's language ("Error"): given where `onCommit` can answer one. */
  errorLabel?: string;
  /** How it is applied and cancelled, for a screen reader. */
  hint: string;
  /** Prose, on several lines. */
  multiline?: boolean;
  /** The lines prose shows before it scrolls (3). */
  rows?: number;
  /** A (?) beside the label, straight after its word: what the text is for (UT2). */
  help?: ReactNode;
  /** An identifier: monospace. */
  mono?: boolean;
  /** A single line with its label above it, so that it has a side dock's whole width (#1610). */
  stacked?: boolean;
  /** What is shown while the field is empty, as a term context shows its term's text. */
  placeholder?: string;
  /** Shown, not edited: an away element's texts are the cited element's (W62). */
  readOnly?: boolean;
  /**
   * Shown, not edited for now: the panel still shows the element selected
   * before, while the details of the one selected are read (#737). Nothing
   * new is typed in. Unlike `readOnly`, it does not stop a commit: a draft
   * typed before, applied as the field is left, goes to its own element.
   */
  waiting?: boolean;
  /** More that describes the field, by id: what its row says of it, beside the hint. */
  describedBy?: string;
  /**
   * The language its text is in (LG2): the label shows its code, its name
   * says the language, and the control takes `lang`; null for none. Omit for
   * a text in no language, or one shown in a single field.
   */
  language?: string | null;
  /** How the language is said, in the interface's language: given with `language`. */
  languageCopy?: LanguageCopy;
  /** Something true of the value, at the label row's end: "Shown" (LG5). Its description, not its name. */
  status?: ReactNode;
  /**
   * A DATUM `FieldMenu` at the label row's end, after the (?) and the
   * status: commands on this field (decisions/0066 of DATUM).
   */
  action?: ReactNode;
  'data-testid'?: string;
}

/**
 * Puts `text` in `field` as typing would, the old text selected and
 * replaced, so the browser's own undo holds it as one more step: Ctrl+Z
 * then takes back the Escape and nothing else. A value set by script is
 * not in that history, and undo past it brought back text mixed with what
 * was put back in Chromium and WebKit (#861). Where the browser cannot,
 * the caller's draft sets it.
 */
function putBack(field: HTMLInputElement | HTMLTextAreaElement, text: string) {
  field.select();
  try {
    if (text === '') document.execCommand('delete');
    else document.execCommand('insertText', false, text);
  } catch {
    // Not offered: the draft sets the text.
  }
}

/**
 * Whether a field is seen, so that a live region beside it is heard: not in
 * a closed section or a hidden panel (#1300). A closed DATUM section's body
 * is `hidden` ("until-found"), which WebKit's checkVisibility reads as
 * visible: the attribute is looked for itself, and inert or aria-hidden
 * around it, which take the region out of the accessibility tree too.
 */
export function shown(field: Element | null | undefined): boolean {
  if (!field?.isConnected) return false;
  if (field.closest('[hidden], [inert], [aria-hidden="true"]') !== null) return false;
  return typeof field.checkVisibility === 'function' ? field.checkVisibility({ visibilityProperty: true, contentVisibilityAuto: true }) : true;
}

/** A text sent to the core, and its answer. */
interface Sent {
  text: string;
  answer: Promise<TextOutcome>;
  /** The answer, once it has come. */
  outcome?: TextOutcome;
  /** Why it was refused, when the answer said, for the field to say. */
  reason?: string;
  /** Why it was refused, however it was heard: shown at the field, said there or not. */
  why?: string;
  /** Its sending failed, which is no answer: it counts as typed and not sent (#1784). */
  failed?: boolean;
  /** The element's text was seen to be this one before the answer came: what is shown since is newer than the answer (#1784). */
  seen?: boolean;
  /** Another text has been seen since it (an Undo's, one sent after it): it is not the text that will stand. */
  past?: boolean;
  /** The revision it made, where the caller says it: one shown at it or later is not older than the text (#1769). */
  made?: number;
  /** Its edit was taken back before it was seen. */
  undone?: boolean;
}

/** The text on its way that will stand once it is applied: the last sent, unless another was seen since. */
function awaited(sent: readonly Sent[]): Sent | null {
  const last = sent.at(-1);
  return last === undefined || last.past === true ? null : last;
}

/** Whether its sending failed with nothing for the field to say of it. */
const unsaid = (sent: Sent) => sent.failed === true && sent.reason === undefined;

/** A text applied, and the revision its edit made, where the caller says it. */
interface Applied {
  text: string;
  made?: number;
}

/** Whether the answer `of` is older than the edit that made `made`: it says nothing of its text (#1812). */
const olderThan = (of: unknown, made: number | undefined) => made !== undefined && typeof of === 'number' && of < made;

/** Asks each field on the page whether it holds a text typed and not applied. */
const unapplied = new WeakMap<Element, () => boolean>();

/** Whether `field` holds a text typed and not applied. */
export function holdsTyped(field: Element | null | undefined): boolean {
  return !!field && (unapplied.get(field)?.() ?? false);
}

/** Whether the focus is in `field`, and it holds a text typed and not applied: it is not to be taken away (#1811). */
export function typedIn(field: Element | null | undefined): boolean {
  return !!field && field === document.activeElement && holdsTyped(field);
}

/** What a field that goes hands to the one drawn in its place (keptDraft.ts). */
interface Kept {
  /** What it showed. */
  text: string;
  refused: boolean;
  /** Why it was refused, when said. */
  reason: string | null;
  /** Sent and not yet answered, in the order sent (#1262, #1286). */
  sent: readonly Sent[];
  /** The one of them that `text` is, or null for a text typed since. */
  shows: Sent | null;
  /** Applied, with no answer yet that shows it; of the answer `at` (`of`), as a later one may have taken it back. */
  applied: Applied | null;
  at: unknown;
  /** Whether the text is the user's, not one the field only followed. */
  typed: boolean;
  /** Sent, and not answered for: it is not applied, and not refused (S11). */
  failed: boolean;
  /** The element's text it was sent over. */
  over: string;
}

/** How a field's language is said, in the interface's language (DATUM's LanguageProps). */
export interface LanguageCopy {
  /** The interface's language, which names the language. */
  locale: string;
  /** The spoken name's words after the label: ", English", 「（英語）」. */
  spoken: (name: string) => string;
  /** What the label says for a value in no language. */
  none: string;
}

export function TextProperty({
  label,
  value,
  of,
  what,
  writes,
  onCommit,
  errorLabel: errorSaid,
  hint,
  multiline = false,
  rows = 3,
  help,
  mono,
  stacked = false,
  placeholder,
  readOnly = false,
  waiting = false,
  describedBy,
  language,
  languageCopy,
  status,
  action,
  'data-testid': testId,
}: TextPropertyProps) {
  const id = useId();
  const words = useContext(RefusalWordsContext);
  const wordsNow = useRef(words);
  wordsNow.current = words;
  const errorLabel = errorSaid ?? words?.error;
  const [draft, setDraft] = useState(value);
  // The element's text the draft started from, and the texts sent and not
  // yet answered, in the order sent. The last is the text as it will stand;
  // refused, the one sent before it, while that is on its way (#1286).
  const base = useRef(value);
  const sending = useRef<readonly Sent[]>([]);
  const pending = () => awaited(sending.current)?.text ?? null;
  // How many texts this field has sent: a refusal of one sent before the last is not said at the field.
  const sends = useRef(0);
  // The text last applied, until an answer after it comes: the element's
  // text, whether or not an answer that holds it is ever shown.
  const applied = useRef<Applied | null>(null);
  const stands = () => applied.current?.text ?? null;
  // On the page: a field gone says no refusal, and its panel's status line does.
  const there = useRef(true);
  useLayoutEffect(() => {
    there.current = true;
    return () => {
      there.current = false;
    };
  }, []);
  // A text the core refused stays in the field, marked, until it is changed,
  // as it is nowhere else (S11); the reason is said under it.
  const [refused, setRefused] = useState(false);
  const [reason, setReason] = useState<string | null>(null);
  // A refusal as it comes, for a screen reader: said once, not again when
  // the field is drawn anew with it (DATUM's ChoiceField says it so).
  const [said, setSaid] = useState<{ text: string; key: number } | null>(null);
  // What the field shows, also before it is drawn: a key pressed just as it
  // goes, or a draft just taken over, is in no render of it.
  const newest = useRef({ text: draft, refused, reason });
  newest.current = { text: draft, refused, reason };
  // Whether what it shows is the user's: the element's text, followed or put
  // back, is never sent as typed, also while a text sent before it is on its
  // way and is the one that will stand (#1778).
  const own = useRef(false);
  const unsent = (text: string) =>
    !own.current && text === value ? null : toSend(text, standing(pending(), stands(), value), multiline);

  // The text sent that the field shows, until it is typed in or follows
  // another: an answer to one sent before it, or typed over since, is not of
  // what is shown, though it may read the same (#1784).
  const shows = useRef<Sent | null>(null);
  // Asked as an answer comes, which may be after the field was drawn otherwise.
  const says = useRef(false);
  // The text shown was sent and not answered for, until it is changed or sent again.
  const failed = useRef(false);
  // The element's text it was typed over: shown over another, it is marked.
  const over = useRef(value);
  says.current = !readOnly && errorSaid !== undefined;

  // The element's text changed (an applied edit, an undo, another language):
  // the field follows, unless that would lose what the user is typing.
  // A newer answer with the same text (`of`) is followed too, by its own rule.
  // Before anything round it acts on the same answer: Move to German takes
  // the field away, or the focus from it, as the text goes, and a field still
  // holding the old text then would send it back as typed (#1778).
  // Asked as the field is left too, as something before it in the page may
  // take the focus in the same drawing (#1784).
  const followed = useRef({ value, of });
  /** Marks the text shown, not answered for, where the element's text is another than it was typed over (S11). */
  const markNotApplied = () => {
    newest.current = { ...newest.current, refused: true, reason: wordsNow.current?.notApplied ?? null };
    setRefused(true);
    setReason(newest.current.reason);
  };
  const followText = () => {
    // Just drawn, it shows its text or what it took over: nothing to follow.
    if (followed.current.value === value && followed.current.of === of) return;
    followed.current = { value, of };
    // An answer older than the text applied, or on its way and made by now, says nothing of it: its own comes (#1812).
    if (olderThan(of, applied.current?.made) || olderThan(of, awaited(sending.current)?.made)) return;
    // One of an edit shown by now, the element's text another: an Undo of it
    // was drawn before its answer (#1769). It is not the text that will
    // stand, so it is sent when it is typed again (#1812).
    for (const each of sending.current) {
      if (each.seen || each.made === undefined || each.text === value || typeof of !== 'number' || olderThan(of, each.made)) continue;
      each.past = true;
      each.undone = true;
    }
    const undone = shows.current?.undone === true;
    const from = base.current;
    if (value !== from) {
      // The core takes them in the order sent: one sent before a text seen is not what is seen after it.
      for (const each of sending.current) if (each.seen) each.past = true;
      const now = sending.current.find((each) => !each.past && each.text === value && !olderThan(of, each.made));
      if (now) {
        now.seen = true;
        for (const each of sending.current.slice(0, sending.current.indexOf(now))) each.past = true;
      }
    }
    const sent = pending();
    const done = stands();
    // A text on its way stays until its answer, as the text that will
    // stand, over the answer of one sent before it, applied or on its way
    // (#1286). Any other text, an Undo's or another change's, is followed.
    const before = value === done || sending.current.some((each) => each.text === value);
    // Typed and not sent, it stays, also where it is the element's text
    // before, typed back over a text on its way.
    const { text: shownNow } = newest.current;
    const typedOver = own.current && shownNow !== standing(sent, done, from);
    const stays = typedOver || (sent !== null && shownNow === sent && before);
    // Read only by now, and another text: a draft that cannot be sent any more is not shown as the element's.
    // One refused is not either: it is marked, and kept (S11).
    const shut = readOnly && value !== from && sent === null && !newest.current.refused;
    const text = undone || shut ? value : stays ? shownNow : value !== from ? followValue(shownNow, from, sent, value, done) : followAnswer(shownNow, from, sent, value, done);
    setDraft(text);
    base.current = value;
    applied.current = null;
    // The text refused is the element's now (a Redo, a proposal taken): there
    // is nothing left of the refusal to say. Any other change leaves it, as
    // the text shown is still not applied; Enter asks the core again (#1394).
    if (newest.current.refused && newest.current.text === value) {
      newest.current = { text: value, refused: false, reason: null };
      setRefused(false);
      setReason(null);
    }
    // Known at once: the field may go, or be left, before it is drawn so.
    if (text !== newest.current.text) {
      own.current = false;
      shows.current = null;
    }
    newest.current = { ...newest.current, text };
    if (failed.current && own.current && value !== over.current) markNotApplied();
  };
  useLayoutEffect(followText, [value, of, readOnly]);
  const latest = useRef(value);
  latest.current = value;
  const ofNow = useRef(of);
  ofNow.current = of;
  useLayoutEffect(() => {
    if (field.current) unapplied.set(field.current, () => !readOnly && own.current && unsent(newest.current.text) !== null);
  });

  const commit = (draft: string) => {
    if (readOnly) return;
    // Against the text as it will stand, not the one the answers still show:
    // a text on its way or applied is not sent again, and the text before
    // it, typed back, is.
    const text = unsent(draft);
    if (text === null) {
      // The text on its way, typed back: its answer is of what is shown again.
      const sent = awaited(sending.current);
      if (own.current && sent !== null) {
        shows.current = sent;
        newest.current = { ...newest.current, text: sent.text };
        setDraft(sent.text);
      }
      return;
    }
    // A single line shows what is sent, without the space around it.
    if (!multiline) {
      setDraft(text);
      // Known at once: a refusal may come before it is drawn so, and asks what the field shows (`takes`).
      newest.current = { ...newest.current, text };
    }
    const sent: Sent = { text, answer: Promise.resolve('refused') };
    shows.current = sent;
    failed.current = false;
    over.current = latest.current;
    // Asked as a refusal comes: what `follow` will do with one with a reason.
    const order = (sends.current += 1);
    const takes = () =>
      there.current && says.current && shows.current === sent && latest.current !== text && sends.current === order && shown(field.current);
    sent.answer = sendHearing(
      () => onCommit(text, takes, (revision) => (sent.made = revision)),
      () => (sent.failed = true),
      (code, about) => (sent.why = wordsNow.current?.reason(code, about)),
    )
      .then(
        (answer): TextOutcome => {
          if (typeof answer === 'string') return answer;
          sent.why = answer.reason;
          // A reason it did not take is the status line's to say.
          if (answer.said !== false) sent.reason = answer.reason;
          return answer.outcome;
        },
        () => {
          sent.failed = true;
          return 'refused' as const;
        },
      )
      .then((outcome) => {
        sent.outcome = outcome;
        return outcome;
      });
    follow(sent);
  };
  // Waits for the answer to a text sent, by this field or the one it was drawn in the place of.
  const follow = (sent: Sent) => {
    const { text } = sent;
    sending.current = [...sending.current, sent];
    void sent.answer.then((outcome) => {
      const place = sending.current.indexOf(sent);
      // A text sent after it was applied first: that one stands, not this.
      if (place < 0) return;
      // Applied, the texts sent before it are behind it too, whatever their
      // answers; refused, the others stay on their way.
      sending.current = outcome === 'applied' ? sending.current.slice(place + 1) : sending.current.filter((each) => each !== sent);
      // Never shown, and what is shown is of its edit or a later one: an Undo
      // of it was drawn first (#1769). It is behind what is shown, not ahead.
      const overtaken = outcome === 'applied' && !sent.seen && sent.made !== undefined && typeof ofNow.current === 'number' && ofNow.current >= sent.made;
      // Seen already, what is shown since stands (an Undo's, another edit's).
      if (outcome === 'applied' && !sent.seen && !sent.past && !overtaken) applied.current = { text, made: sent.made };
      // Refused, it keeps the text (S11); Escape shows the one that stands.
      const now = standing(pending(), stands(), latest.current);
      // What was typed since is not what was refused: it is sent as it is left.
      const still = shows.current === sent;
      const why = outcome === 'refused' ? (sent.why ?? wordsNow.current?.notApplied ?? null) : null;
      // Any other answer for the text shown clears a mark it had: applied or unchanged.
      // The element's own text by now, another change's, is not marked.
      const marked = outcome === 'refused' && !unsaid(sent) && latest.current !== text;
      if (!still) return;
      setRefused(marked);
      setReason(marked ? why : null);
      if (marked && why !== null && sent.reason !== undefined) setSaid((last) => ({ text: why, key: (last?.key ?? 0) + 1 }));
      const after = overtaken ? now : newest.current.text;
      if (overtaken) own.current = false;
      if (unsaid(sent)) {
        shows.current = null;
        failed.current = true;
      }
      setDraft(after);
      // Not kept, it shows the one sent before it, which may read the same.
      if (after !== text) shows.current = awaited(sending.current);
      // Known at once: the field may go before it is drawn so, and sends nothing refused again.
      newest.current = { text: after, refused: marked, reason: marked ? why : null };
      if (failed.current && over.current !== latest.current && latest.current !== text) markNotApplied();
    });
  };

  const field = useRef<HTMLInputElement & HTMLTextAreaElement>(null);
  const typed = useKeptDraft<Kept>({
    field: () => field.current,
    of: value,
    what,
    writes,
    language,
    draft: () => {
      const { text, refused, reason } = newest.current;
      const ahead = sending.current.length > 0 || (applied.current !== null && stands() !== value);
      if (!refused && (readOnly || !(ahead || unsent(text) !== null))) return undefined;
      return { text, refused, reason, sent: sending.current, shows: shows.current, applied: applied.current, at: of, typed: own.current, failed: failed.current, over: over.current };
    },
    kept: (left) => (left ? left.refused || left.failed : newest.current.refused || (failed.current && own.current && unsent(newest.current.text) !== null)),
    apply: (left) => {
      // Tried again and not answered yet, its answer says whether it is still refused.
      const retried = left.shows !== null && left.shows.outcome === undefined && left.sent.includes(left.shows);
      if ((left.refused || left.failed) && !retried) return { now: left };
      // Sent already: its answer may have come since the field went.
      const alone = left.sent.at(-1)?.text === left.text && left.sent.at(-1)?.past !== true;
      if (!alone) commit(left.text);
      const sent = alone ? left.sent : sending.current;
      // One an Undo has taken back is not shown again, nor sent (#1812).
      const last = awaited(sent);
      if (!last) return undefined;
      const now: Kept = { text: last.text, refused: false, reason: null, sent, shows: last, applied: applied.current, at: of, typed: true, failed: false, over: over.current };
      // Refused with no field to be marked in, it is marked in the next (S11).
      const then = last.answer.then((outcome): Kept | undefined => {
        if (outcome !== 'refused') return undefined;
        const on = sent.filter((each) => each.outcome !== 'refused');
        if (unsaid(last)) return { ...now, sent: on, shows: null, failed: true };
        // Marked, and the texts sent before it still followed.
        return { ...now, refused: true, reason: last.why ?? wordsNow.current?.notApplied ?? null, sent: on };
      });
      return { now, then };
    },
    take: (left) => {
      const done = of !== undefined && (left.at === of || olderThan(of, left.applied?.made)) ? left.applied : null;
      // Refused since it was sent, it is marked here.
      const late = left.shows?.outcome === 'refused' && !unsaid(left.shows);
      // The element's text by now: there is nothing left of a refusal.
      const unanswered = left.failed || (left.shows !== null && unsaid(left.shows));
      const moved = unanswered && left.over !== value;
      const refused = (left.refused || late || moved) && left.text !== value;
      const why = late ? left.shows?.why : left.reason;
      const reason = refused ? (why ?? words?.notApplied ?? null) : null;
      // Applied, and since then answered for: the field's own text says what became of it.
      if (!refused && left.sent.length === 0 && done === null && left.text === left.applied?.text) return;
      applied.current = done;
      const on = left.sent.filter((each) => each.outcome !== 'refused');
      for (const each of on) follow(each);
      const { text } = left;
      shows.current = left.shows && unsaid(left.shows) ? null : left.shows;
      newest.current = { text, refused, reason };
      own.current = left.typed;
      failed.current = unanswered;
      over.current = left.over;
      setDraft(text);
      setRefused(refused);
      setReason(reason);
      showAtOnce(field.current, text);
    },
  });

  const onKeyDown = (event: KeyboardEvent<HTMLInputElement | HTMLTextAreaElement>) => {
    // While an input method is composing, Enter and Escape are its own.
    if (event.nativeEvent.isComposing) return;
    // What it holds now, as a key just before may not be drawn yet.
    const { text: draft, refused } = newest.current;
    if (event.key === 'Escape') {
      // The text as it stands: one applied or on its way, not an older answer's.
      const current = standing(pending(), stands(), value);
      // Nothing to put back: the key goes on, to the panel (#861).
      if (!refused && (draft === current || (!own.current && draft === value))) return;
      event.preventDefault();
      event.stopPropagation();
      // The focus stays in the field, so a screen reader still has it, and
      // the text is put back as an edit of the field's own (#861).
      putBack(event.currentTarget, current);
      // Known at once: the field may be left, or go, before it is drawn so.
      newest.current = { text: current, refused: false, reason: null };
      own.current = false;
      failed.current = false;
      // Put back to the text on its way, it shows that one, and its answer.
      shows.current = awaited(sending.current);
      setDraft(current);
      setRefused(false);
      setReason(null);
    } else if (event.key === 'Enter' && (!multiline || event.ctrlKey || event.metaKey)) {
      event.preventDefault();
      commit(draft);
    }
  };

  const onChange = (text: string) => {
    typed();
    own.current = true;
    shows.current = null;
    failed.current = false;
    newest.current = { text, refused: false, reason: null };
    setDraft(text);
    setRefused(false);
    setReason(null);
  };

  const statusId = `${id}-status`;
  const labelId = `${id}-label`;
  const messageId = `${id}-message`;
  const described = [`${id}-hint`, status ? statusId : null, describedBy, reason !== null ? messageId : null].filter(Boolean).join(' ');
  const shared = {
    id,
    ref: field,
    lang: langOf(language),
    className: 'datum-input af-text-input',
    value: draft,
    spellCheck: multiline,
    placeholder,
    readOnly: readOnly || waiting,
    'aria-describedby': described,
    'aria-invalid': refused || undefined,
    'data-mono': mono ? '' : undefined,
    'data-testid': testId,
    // One not applied, refused or not answered, is not sent by its field
    // being left, where it may be only passed through: an edit in it, or
    // Enter, sends it (S11).
    // What it holds now: a text just followed may not be drawn yet.
    onBlur: () => {
      followText();
      if (!newest.current.refused && !failed.current) commit(newest.current.text);
    },
    onKeyDown,
  };
  return (
    // Prose has its label above it, as in DATUM's field; a single line, beside it.
    <div className={multiline ? 'af-text-property datum-field' : 'af-text-property'} data-multiline={multiline ? '' : undefined} data-stacked={stacked ? '' : undefined} data-help={help ? '' : undefined}>
      {help || status || action || language !== undefined ? (
        // One item of the grid, so the (?) stays beside its word.
        <FieldLabel
          htmlFor={id}
          className="af-field-label-row"
          toggletip={help}
          status={status}
          statusId={statusId}
          labelId={labelId}
          action={action}
          language={language}
          locale={languageCopy?.locale}
          languageLabel={languageCopy?.spoken}
          noLanguageLabel={languageCopy?.none}
        >
          {label}
        </FieldLabel>
      ) : (
        <label id={labelId} className="af-text-label" htmlFor={id}>
          {label}
        </label>
      )}
      {multiline ? (
        <textarea {...shared} rows={rows} onChange={(event) => onChange(event.target.value)} />
      ) : (
        // In DATUM's input group, as its Field draws a single line: the group draws the boundary, an invalid one too.
        <div className="datum-input-group">
          <input {...shared} type="text" autoComplete="off" onChange={(event) => onChange(event.target.value)} />
        </div>
      )}
      <span id={`${id}-hint`} hidden>
        {hint}
      </span>
      {/* Why the text was refused, under the field, as DATUM's field says an error (#1300). */}
      {reason !== null && (
        <p id={messageId} className="datum-field-message af-text-error" data-tone="error">
          {errorLabel !== undefined && <strong>{errorLabel}: </strong>}
          {reason}
        </p>
      )}
      {errorLabel !== undefined && !readOnly && (
        <span role="status" className="af-visually-hidden">
          {said && reason !== null ? (
            <span key={said.key}>
              {errorLabel}: {said.text}
            </span>
          ) : null}
        </span>
      )}
    </div>
  );
}
