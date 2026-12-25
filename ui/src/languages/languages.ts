// The languages a text is edited in (docs/roadmap/languages.md, LG1 to LG8):
// what the fields of one text are, and the language each writes, decided
// apart from React so they can be tested.
//
// A case's texts are written in English and one second language, read from
// the file with nothing stored (LG4, `Core.editLanguages`). A description
// (any text held in several languages) is a field for each of the two,
// English first, then a row read only for each value in another language or
// in none (LG2, LG8). A name holds one language: its text and a choice of
// English or the second language, committed together (LG6). The field whose
// value the diagram shows, when that is not the language the case is read in
// (#1690), says so (LG5).

import type { EditLanguages, LangText } from '../core/Core';

/** The primary subtag of a language tag, lower case: `en` for `en-GB`; empty for none. */
export function primary(tag: string | null | undefined): string {
  return (tag ?? '').split('-')[0].toLowerCase();
}

/** The language the case's texts are read in, the diagram's among them (#1690). */
export function readIn(languages: EditLanguages): string {
  return languages.reads ?? languages.interface;
}

/** The two languages when the core has not said: English alone (nothing open, an older core). */
export const ENGLISH_ONLY: EditLanguages = { interface: 'en', english: 'en', second: null, others: [] };

/**
 * The languages while the core has not yet answered for the case open: a
 * text is shown in one field, English, and nothing is split by language or
 * shown read only until the answer comes. Known by identity.
 */
export const LANGUAGES_UNKNOWN: EditLanguages = Object.freeze({ interface: 'en', english: 'en', second: null, others: [] as string[] }) as EditLanguages;

/** Whether `languages` is the stand-in for an answer not yet come. */
export function languagesUnknown(languages: EditLanguages): boolean {
  return languages === LANGUAGES_UNKNOWN;
}

/** One of the two fields of a text: the language it writes, and its value in that language. */
export interface LanguageField {
  /** What an edit passes: `editLanguages`' own tag, always one of the two. */
  writes: string;
  /** What the label shows and the control's `lang`: the value's own tag (`en-GB`), else `writes`. */
  lang: string;
  text: string;
  /** The diagram shows this value, and it is not in the language the case is read in (LG5). */
  shown: boolean;
  /** Its place among the text's values; null for a field with no value yet. */
  index: number | null;
}

/** A value read only: in a language other than the two, or in none (null). */
export interface LanguageRow {
  lang: string | null;
  text: string;
  shown: boolean;
  /** Its place among the text's values. */
  index: number;
}

/** The fields and rows of one text held in several languages. */
export interface TextFields {
  english: LanguageField;
  /** Null when the case has no second language (LG4). */
  second: LanguageField | null;
  /** In the order the file holds them. */
  others: LanguageRow[];
  /** Whether the fields carry their language: more than one is shown. */
  tagged: boolean;
}

const NO_TEXT: LangText = { values: [], shown: null };

/**
 * The fields of `texts`: English, the value whose primary subtag is `en`;
 * the second language's likewise; every other value a row read only. The
 * value the core shows (LG5) marks its field or row when its language is
 * not the one the case is read in.
 */
export function textFields(texts: LangText | null | undefined, languages: EditLanguages): TextFields {
  const { values, shown } = texts ?? NO_TEXT;
  const ui = primary(readIn(languages));
  const marked = (index: number) => index === shown && primary(values[index]?.lang) !== ui;
  const taken = new Set<number>();
  // As the core picks the value an edit writes (`written_index`): the
  // exact tag first, then the first of the same primary subtag.
  const field = (writes: string): LanguageField => {
    const free = (index: number) => !taken.has(index);
    const exact = values.findIndex((value, index) => free(index) && value.lang !== null && value.lang.toLowerCase() === writes.toLowerCase());
    const at = exact >= 0 ? exact : values.findIndex((value, index) => free(index) && value.lang !== null && primary(value.lang) === primary(writes));
    if (at < 0) return { writes, lang: writes, text: '', shown: false, index: null };
    taken.add(at);
    return { writes, lang: values[at].lang ?? writes, text: values[at].text, shown: marked(at), index: at };
  };
  // A value with no language is read as English where none is tagged so
  // (#1307): the English field shows it, and an edit there writes it.
  const assumed = texts?.english ?? null;
  const readAsEnglish = (): LanguageField | null => {
    if (assumed === null || taken.has(assumed) || values[assumed] === undefined) return null;
    taken.add(assumed);
    // Shown in English: marked only where the interface is in another language (LG5).
    return { writes: languages.english, lang: languages.english, text: values[assumed].text, shown: assumed === shown && primary(languages.english) !== ui, index: assumed };
  };
  const english = readAsEnglish() ?? field(languages.english);
  const second = languages.second === null ? null : field(languages.second);
  const others = values.flatMap((value, index) => (taken.has(index) ? [] : [{ lang: value.lang, text: value.text, shown: marked(index), index }]));
  return { english, second, others, tagged: second !== null || others.length > 0 };
}

/** The value a name's choice holds for a name in no language. */
export const NO_LANGUAGE = '';

/** A name's choice: the languages offered, the one it is in, and whether it is drawn. */
export interface NameChoice {
  /** Language tags, English first; `NO_LANGUAGE` for a name with none. */
  options: string[];
  /** The option the stored name is in, or a name not yet written would take (Q4). */
  choice: string;
  /** Whether the choice is drawn: only when the case has a second language. */
  offered: boolean;
}

/**
 * The language a name not yet written is given (Q4): the interface
 * language when it is English or the second, else English.
 */
export function newNameLanguage(languages: EditLanguages): string {
  const ui = primary(languages.interface);
  if (languages.second !== null && primary(languages.second) === ui) return languages.second;
  return languages.english;
}

/**
 * A name's choice (LG6): English and the second language, and the name's
 * own language when it is another, so that it can be kept; a name with
 * none is English (#1307). With no second language nothing is chosen: the
 * name keeps its language, one with none takes English when it is edited,
 * and a new one takes English.
 */
export function nameChoice(name: string | null | undefined, nameLanguage: string | null | undefined, languages: EditLanguages): NameChoice {
  const written = (name ?? '') !== '';
  const two = languages.second === null ? [languages.english] : [languages.english, languages.second];
  // A name with no language is read as English (#1307): chosen as English,
  // and tagged so only when it is written.
  const own = nameLanguage ? nameLanguage : written ? languages.english : null;
  if (!written && own === null) return { options: two, choice: newNameLanguage(languages), offered: two.length > 1 };
  const held = own === null ? undefined : two.find((tag) => primary(tag) === primary(own));
  if (held !== undefined) return { options: two, choice: held, offered: two.length > 1 };
  const kept = own ?? NO_LANGUAGE;
  return { options: [...two, kept], choice: kept, offered: languages.second !== null };
}

/**
 * The language a name held in `own` has once it is written in `chosen`, as
 * the core writes it (W16): a tag of the same language is kept (`en-GB` in
 * `en`); null for none.
 */
export function nameWrittenIn(own: string | null | undefined, chosen: string): string | null {
  return own && primary(own) === primary(chosen) ? own : chosen || null;
}

/** Whether a name committed in `to` replaced one in another language (LG6): said with Undo. */
export function nameReplaced(before: { text: string; lang: string | null }, to: string): boolean {
  if (before.text === '') return false;
  // A name with no language is read as English (#1307).
  return primary(before.lang || 'en') !== primary(to);
}

/**
 * What a statement's language menu does (#1307, option A, decided by the
 * maintainer on 15 December 2026): the text moved to the other field's
 * language where that holds none; swapped with it, or moved replacing it,
 * where it holds one; a row made the English or the second text, replacing
 * one there (rows get replace, never swap); or the text removed. Each is
 * one edit of the core and one undo step.
 */
export type LanguageAction = { kind: 'move' | 'swap' | 'replace'; to: string } | { kind: 'remove' };

/** The value a menu is on: what the core names it by, and whether it is a row read only. */
export interface LanguageSource {
  /** The language tag the core finds it by: a field's `writes`, a row's own tag, empty for none. */
  from: string;
  /** The value's own tag, for its words; null for none. */
  lang: string | null;
  row: boolean;
  /** Its place among the text's values. */
  index: number;
}

/** The menu of the English field, the second's, or a row; empty for one that holds no text. */
export function languageActions(fields: TextFields, on: 'english' | 'second' | LanguageRow): LanguageAction[] {
  const row = typeof on !== 'string';
  const target = (field: LanguageField | null): LanguageAction[] => {
    if (field === null) return [];
    // A field moves to the other, or swaps with it; a row is made the field's text, replacing what it holds.
    if (field.text === '') return [{ kind: 'move', to: field.writes }];
    return row ? [{ kind: 'replace', to: field.writes }] : [{ kind: 'swap', to: field.writes }, { kind: 'replace', to: field.writes }];
  };
  if (on === 'english') return fields.english.text === '' ? [] : [...target(fields.second), { kind: 'remove' }];
  if (on === 'second') return !fields.second || fields.second.text === '' ? [] : [...target(fields.english), { kind: 'remove' }];
  if (on.text === '') return [];
  return [...target(fields.english), ...target(fields.second), { kind: 'remove' }];
}

/** The source the core names a field or row by, or null for one with no value. */
export function languageSource(fields: TextFields, on: 'english' | 'second' | LanguageRow): LanguageSource | null {
  if (typeof on !== 'string') return { from: on.lang ?? '', lang: on.lang, row: true, index: on.index };
  const field = on === 'english' ? fields.english : fields.second;
  if (!field || field.index === null) return null;
  return { from: field.writes, lang: field.lang, row: false, index: field.index };
}

/**
 * Whether the core finds the row `row` by its tag, as it finds a value to
 * move or remove (`text::held_index`): the first with text whose tag is
 * the row's, else the first of its primary subtag; for a row in no
 * language, the first with text in none that is not the one read as
 * English. Only such a row has a menu, so one never acts on another value
 * of the same tag.
 */
export function rowFound(texts: LangText | null | undefined, row: LanguageRow): boolean {
  const values = texts?.values ?? [];
  const reads = (at: number) => at >= 0 && (values[at]?.text ?? '') !== '';
  let at: number;
  if (!row.lang) {
    at = values.findIndex((value, index) => !value.lang && index !== texts?.english && value.text !== '');
  } else {
    const tag = row.lang.toLowerCase();
    const exact = values.findIndex((value) => (value.lang ?? '').toLowerCase() === tag);
    at = exact >= 0 ? exact : values.findIndex((value) => !!value.lang && primary(value.lang) === primary(tag));
  }
  return reads(at) && at === row.index;
}

/**
 * The value the diagram shows a statement in (LG5), as its language by its
 * primary subtag (English for a value with none, which is read as English,
 * #1307) and the value; null when no value holds text.
 */
function shownOf<V extends { lang: string | null; text: string }>(values: readonly V[], ui: string): { language: string; value: V } | null {
  const held = values.filter((value) => value.text !== '');
  const tag = (value: { lang: string | null }) => (value.lang ? primary(value.lang) : '');
  const found =
    held.find((value) => (value.lang ?? '').toLowerCase() === ui.toLowerCase()) ??
    held.find((value) => tag(value) === primary(ui)) ??
    held.find((value) => tag(value) === 'en') ??
    held.find((value) => tag(value) === '') ??
    held[0];
  if (found === undefined) return null;
  return { language: tag(found) || 'en', value: found };
}

/**
 * Whether `action` on `source` changes the language the diagram shows the
 * statement in (LG5), as a move that empties English does in a case read
 * in English: the language it shows after, or `''` for no text at all;
 * undefined when it stays.
 */
export function shownChange(texts: LangText | null | undefined, languages: EditLanguages, source: LanguageSource, action: LanguageAction, fields: TextFields): string | undefined {
  const values = (texts?.values ?? []).map((value) => ({ ...value }));
  const ui = readIn(languages);
  const before = shownOf(values, ui);
  const moved = values[source.index];
  if (moved === undefined) return undefined;
  let held: (typeof values)[number] | undefined;
  if (action.kind === 'remove') {
    values.splice(source.index, 1);
  } else {
    const target = [fields.english, fields.second].find((field) => field?.writes === action.to);
    const at = target?.index ?? null;
    held = at === null ? undefined : values[at];
    if (action.kind === 'swap' && at !== null) values[at].lang = source.lang ?? source.from;
    moved.lang = action.to;
    if (action.kind !== 'swap' && at !== null && at !== source.index) values.splice(at, 1);
  }
  // Said where the language changes; or where, in the same one, another
  // value than the two acted on is shown, as when a row in no language
  // becomes the text read as English.
  const after = shownOf(values, ui);
  if (after === null) return before === null ? undefined : '';
  if (after.language !== before?.language) return after.language;
  const acted = after.value === moved || after.value === held || after.value === before?.value;
  return acted ? undefined : after.language;
}

/** What `tagUntagged` answers when there was nothing left to tag: not a code, which starts with AF-. */
export const UNTAGGED_UNCHANGED = 'unchanged';
