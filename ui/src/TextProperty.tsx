// One editable text of the selected element: a single line (the identifier,
// the name) or prose (the description). What is typed is a draft until it is
// applied: on leaving the field, on Enter in a single line, on Ctrl+Enter
// (⌘Enter) in prose, and when the field goes with its panel (keptDraft.ts). Escape puts back the element's text and keeps the focus
// in the field; a second Escape, with nothing to put back, is the panel's
// (DATUM's draft and commit). What the draft does is decided in textDraft.ts.

import { useEffect, useId, useLayoutEffect, useRef, useState, type KeyboardEvent, type ReactNode } from 'react';
import { FieldLabel } from './design';
import { showAtOnce, useKeptDraft } from './keptDraft';
import { afterAnswer, followAnswer, followValue, standing, toSend, type TextOutcome } from './textDraft';
import { langOf } from './caseText';

export interface TextPropertyProps {
  label: string;
  /** The element's text, as the core gave it. */
  value: string;
  /**
   * The answer `value` is of, such as its revision: when it changes the
   * field follows `value` even if the text is the same, since an answer in
   * between may have been dropped unseen (a text set, then taken back
   * before the answer that held it was read; RS5).
   */
  of?: unknown;
  /** Applies the text, and answers what the core made of it. */
  onCommit: (text: string) => Promise<TextOutcome>;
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
  onCommit,
  hint,
  multiline = false,
  rows = 3,
  help,
  mono,
  placeholder,
  readOnly = false,
  waiting = false,
  describedBy,
  language,
  languageCopy,
  status,
  'data-testid': testId,
}: TextPropertyProps) {
  const id = useId();
  const [draft, setDraft] = useState(value);
  // The element's text the draft started from, and a text sent and not yet answered.
  const base = useRef(value);
  const pending = useRef<string | null>(null);
  // The text last applied, until an answer after it comes: the element's
  // text, whether or not an answer that holds it is ever shown.
  const applied = useRef<string | null>(null);
  // Prose the core refused: it stays in the field, marked, until it is changed.
  const [refused, setRefused] = useState(false);

  // The element's text changed (an applied edit, an undo, another language):
  // the field follows, unless that would lose what the user is typing.
  // A newer answer with the same text (`of`) is followed too, by its own rule.
  useEffect(() => {
    // Read now: React may run the update later, when `base` is already the
    // new text and the draft would look typed over.
    const from = base.current;
    const sent = pending.current;
    const done = applied.current;
    setDraft((current) => (value !== from ? followValue(current, from, sent, value, done) : followAnswer(current, from, sent, value, done)));
    base.current = value;
    applied.current = null;
  }, [value, of]);
  const latest = useRef(value);
  latest.current = value;

  const commit = (draft: string) => {
    if (readOnly) return;
    // Against the text as it will stand, not the one the answers still show:
    // a text on its way or applied is not sent again, and the text before
    // it, typed back, is.
    const text = toSend(draft, standing(pending.current, applied.current, value), multiline);
    if (text === null) return;
    // A single line shows what is sent, without the space around it.
    if (!multiline) setDraft(text);
    pending.current = text;
    const answered = (outcome: TextOutcome) => {
      if (pending.current === text) pending.current = null;
      if (outcome === 'applied') applied.current = text;
      // Refused, a single line shows the text as it stands, not an older answer's.
      const now = standing(pending.current, applied.current, latest.current);
      setDraft((current) => afterAnswer(current, text, outcome, now, multiline));
      if (multiline) setRefused(outcome === 'refused');
    };
    onCommit(text).then(answered, () => answered('refused'));
  };

  // Refused prose was said so as it was sent: it is not sent again.
  const field = useRef<HTMLInputElement & HTMLTextAreaElement>(null);
  // What was typed since the field was last drawn: a key pressed just as it goes is in no render of it.
  const undrawn = useRef<string | null>(null);
  useLayoutEffect(() => {
    undrawn.current = null;
  });
  const typed = useKeptDraft<{ text: string; refused: boolean }>({
    field: () => field.current,
    of: value,
    draft: () => {
      const text = undrawn.current ?? draft;
      const unsent = toSend(text, standing(pending.current, applied.current, value), multiline) !== null;
      return unsent && !readOnly ? { text, refused: refused && text === draft } : undefined;
    },
    apply: (left) => !left.refused && commit(left.text),
    take: (left) => {
      setDraft(left.text);
      setRefused(left.refused);
      showAtOnce(field.current, left.text);
    },
  });

  const onKeyDown = (event: KeyboardEvent<HTMLInputElement | HTMLTextAreaElement>) => {
    // While an input method is composing, Enter and Escape are its own.
    if (event.nativeEvent.isComposing) return;
    if (event.key === 'Escape') {
      // The text as it stands: one applied or on its way, not an older answer's.
      const current = standing(pending.current, applied.current, value);
      // Nothing to put back: the key goes on, to the panel (#861).
      if (draft === current && !refused) return;
      event.preventDefault();
      event.stopPropagation();
      // The focus stays in the field, so a screen reader still has it, and
      // the text is put back as an edit of the field's own (#861).
      putBack(event.currentTarget, current);
      setDraft(current);
      setRefused(false);
    } else if (event.key === 'Enter' && (!multiline || event.ctrlKey || event.metaKey)) {
      event.preventDefault();
      commit(draft);
    }
  };

  const onChange = (text: string) => {
    typed();
    undrawn.current = text;
    setDraft(text);
    setRefused(false);
  };

  const statusId = `${id}-status`;
  const described = [`${id}-hint`, status ? statusId : null, describedBy].filter(Boolean).join(' ');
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
    onBlur: () => commit(draft),
    onKeyDown,
  };
  return (
    // Prose has its label above it, as in DATUM's field; a single line, beside it.
    <div className={multiline ? 'af-text-property datum-field' : 'af-text-property'} data-multiline={multiline ? '' : undefined} data-help={help ? '' : undefined}>
      {help || status || language !== undefined ? (
        // One item of the grid, so the (?) stays beside its word.
        <FieldLabel
          htmlFor={id}
          className="af-field-label-row"
          toggletip={help}
          status={status}
          statusId={statusId}
          language={language}
          locale={languageCopy?.locale}
          languageLabel={languageCopy?.spoken}
          noLanguageLabel={languageCopy?.none}
        >
          {label}
        </FieldLabel>
      ) : (
        <label className="af-text-label" htmlFor={id}>
          {label}
        </label>
      )}
      {multiline ? (
        <textarea {...shared} rows={rows} onChange={(event) => onChange(event.target.value)} />
      ) : (
        <input {...shared} type="text" autoComplete="off" onChange={(event) => onChange(event.target.value)} />
      )}
      <span id={`${id}-hint`} hidden>
        {hint}
      </span>
    </div>
  );
}
