// The fields of a text held in languages (docs/roadmap/languages.md, LG1 to
// LG8; the interface design accepted on 13 December 2026), shared by Element
// Properties, Pattern Properties and the Glossary.
//
// A description is stacked fields, English first, then the second language,
// each its own draft and commit, one undo step each; then a row read only for
// each value in another language or in none. A case in English alone shown
// in English has one field, untagged, as before. A name is one text with one
// language: the language choice comes before the text, and the two are one
// draft, committed together as one edit. A commit that changes the name's
// language says the name it replaced, under the field, with Undo (UT3). The
// field whose value the diagram shows, when that is not in the interface
// language, carries "Shown" (LG5); nothing is drawn on the canvas.
//
// In the panels one switch chooses the language of every text (#1454,
// #1570, languageView.ts): each has one field, in that language, and a text
// written only in the other is a row read only where the missing one would
// be, so it is never taken for a text of the language chosen.

import { appliedInPlace } from '../shared/applyTyped';
import { composing } from '../shared/composing';
import { useCallback, useEffect, useId, useLayoutEffect, useMemo, useRef, useState, type ReactNode, type RefObject } from 'react';
import { flushSync } from 'react-dom';
import { sideOf, switched, tagOf, useLanguageView, type LanguageSide } from '../languages/languageView';
import type { EditLanguages, LangText } from '../core/Core';
import { ChoiceField, Consequence, FieldAction, FieldLabel, FieldMenu, HelpTip, MenuItem, MenuSeparator, ReadOnlyField, Status, languageName, type ChoiceFieldOption, type ChoiceFieldValue } from '../design';
import { LabelledRow } from './LabelledRow';
import { OPENS, filesShown, letGo, showAtOnce, useKeptDraft } from './keptDraft';
import type { MessageKey } from '../i18n/messages';
import {
  NO_LANGUAGE,
  languageActions,
  languageSource,
  languagesUnknown,
  nameChoice,
  nameReplaced,
  primary,
  rowFound,
  shownChange,
  textFields,
  type LanguageAction,
  type LanguageRow,
  type LanguageSource,
  type TextFields,
} from '../languages/languages';
import { TextProperty, holdsTyped, typedIn, shown, type LanguageCopy } from './TextProperty';
import type { TextAnswer, TextOutcome } from './textDraft';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** How a field's language is said in the interface's language. */
export function languageCopy(languages: EditLanguages, t: T): LanguageCopy {
  return { locale: languages.interface, spoken: (name) => t('languageSpoken', { name }), none: t('languageNone') };
}

/** Applies a text in `language`, one of the case's two, and answers what the core made of it; `onMade` hears the revision an applied edit made. */
export type OnTextIn = (text: string, language: string, onMade?: (revision: number) => void) => Promise<TextOutcome>;

/**
 * Applies a statement's language menu's action to the value `source` names
 * (#1307), saying `shownNow` where the diagram then shows the statement in
 * another language (LG5); answers the revision it made, or null.
 */
export type OnLanguageAction = (source: LanguageSource, action: LanguageAction, shownNow: string | undefined) => Promise<number | null>;

/** A statement's language menu (#1307): how an action is applied, and how its popup's Undo takes it back. */
export interface LanguageMenuProps {
  onAction: OnLanguageAction;
  onUndo: (revision: number) => unknown;
  /** The revision shown: the popup is said once the one an action made is. */
  revision: number | null;
}

export interface TextInLanguagesProps {
  label: string;
  /** The text's values, each with its language, and the one the diagram shows. */
  texts: LangText | null | undefined;
  languages: EditLanguages;
  t: T;
  /** The answer the texts are of, as `TextProperty`'s. */
  of?: unknown;
  /** Which text it is, as `TextProperty`'s; each field adds its language. */
  what: string | null;
  onCommit: OnTextIn;
  hint: string;
  multiline?: boolean;
  rows?: number;
  /** A (?) on the first field's label. */
  help?: ReactNode;
  /** What an empty field shows, in its language: a term context shows its term's definition in that language (T4). */
  placeholder?: (language: string) => string | undefined;
  /** Shown, not edited: each value that holds text, as a row (an away element's, a pattern's copy). */
  readOnly?: boolean;
  waiting?: boolean;
  describedBy?: string;
  /** An identifier-like text, such as a location: monospace. */
  mono?: boolean;
  /**
   * A menu on each field and row that holds text, which moves the text to
   * the other language, swaps the two, makes a row the English or the second
   * text, or removes it (#1307): a statement's, in Element Properties.
   */
  languageMenu?: LanguageMenuProps;
  /**
   * A "⋯" menu on the first field that removes the whole text, every
   * language of it (#1364): a further description's, in Element Properties.
   * Its item's id is `remove`.
   */
  removeMenu?: RemoveMenuProps;
  /**
   * At the first field's label row's end, where it has no menu of its own:
   * a DATUM `FieldCommand` or `FieldMenu` on what holds the text, such as Stop citing a
   * Resource (W104, #1380). A location is given neither `languageMenu` nor
   * `removeMenu`, so its Stop citing is never left out; a text given one of
   * them and this too would show only its own, so its commands go into
   * that menu instead (ElementProperties.stopCiting.test.tsx).
   */
  labelAction?: ReactNode;
  'data-testid': string;
}

/** A menu that removes a whole text (#1364): its name, its one item's words, and what it does. */
export interface RemoveMenuProps {
  /** The menu's accessible name and tooltip: "Description 2 actions". */
  label: string;
  /** The item: "Remove description 2". */
  item: string;
  onRemove: () => void;
}

/**
 * A text held in languages: the English field, the second language's, and
 * the other values read only. The English field keeps the test id given;
 * the second's adds `-second`, each other row `-other`.
 */
export function TextInLanguages({
  label,
  texts,
  languages,
  t,
  of,
  what,
  onCommit,
  hint,
  multiline = false,
  rows,
  help,
  placeholder,
  readOnly = false,
  waiting,
  describedBy,
  mono,
  languageMenu,
  removeMenu,
  labelAction,
  'data-testid': testId,
}: TextInLanguagesProps) {
  const fields = textFields(texts, languages);
  // The one language shown, where a switch chooses it (#1454).
  const view = useLanguageView();
  const on = view && switched(languages) ? view.on : null;
  const choose = view?.choose;
  const writtenIn = useId();
  // The statement's language menu (#1307): on the two fields and the rows
  // that hold text, where the text is split by language and edited.
  const group = useRef<HTMLDivElement>(null);
  const [said, setSaid] = useState<{ made: number; text: string } | null>(null);
  const [focusAfter, setFocusAfter] = useState<{ made: number; testId: string; side: LanguageSide } | null>(null);
  const revision = languageMenu?.revision ?? null;
  const rowGone = useRowFocus(group);
  // Before the frame is drawn, so the focus does not rest on the page as
  // the menu it was chosen in goes.
  useLayoutEffect(() => {
    setSaid((now) => (now && revision !== null && revision > now.made ? null : now));
    // The field the text went to, or the one it left, once the edit is
    // shown; unless the person has moved on meanwhile, out of the text.
    if (focusAfter && revision !== null && revision >= focusAfter.made) {
      // The switch follows the text to its language (#1454), and the field
      // is drawn before the focus goes to it.
      // Not while the person types by now, elsewhere (#1769) or in the
      // field the text was in (#1811): the panel stays as it is.
      if (on !== null && on !== focusAfter.side) {
        if (typesOutside(group.current) || typedIn(document.activeElement)) setFocusAfter(null);
        else choose?.(focusAfter.side);
        return;
      }
      const at = document.activeElement;
      const here = group.current;
      if (here && (at === null || at === document.body || here.contains(at))) {
        (here.querySelector<HTMLElement>(`[data-testid="${focusAfter.testId}"]`) ?? here.querySelector<HTMLElement>(`[data-testid="${testId}"]`))?.focus();
      }
      setFocusAfter(null);
    }
  }, [revision, focusAfter, testId, on, choose]);
  // A further description's menu (#1364), on its first field: DATUM's
  // field menu, named for the whole text, since it acts on every language.
  const removing =
    removeMenu && !readOnly ? (
      <FieldMenu
        label={removeMenu.label}
        onAction={(chosen) => {
          if (chosen === 'remove') removeMenu.onRemove();
        }}
      >
        <MenuItem id="remove">{removeMenu.item}</MenuItem>
      </FieldMenu>
    ) : null;
  // The first field's own menu, then the command on what holds the text.
  // Its own menu where it has one, else the menu on what holds the text:
  // one menu at the label row's end.
  const withAction = (menu: ReactNode): ReactNode => menu ?? (readOnly ? undefined : labelAction);
  const menus = !!languageMenu && !readOnly && fields.tagged && !languagesUnknown(languages);
  const menuOn = (from: LanguageSide | LanguageRow): ReactNode => {
    if (!languageMenu || !menus) return null;
    const source = languageSource(fields, from);
    const actions = languageActions(fields, from);
    if (source === null || actions.length === 0) return null;
    const act = async (action: LanguageAction) => {
      const shownNow = shownChange(texts, languages, source, action, fields);
      const made = await languageMenu.onAction(source, action, shownNow);
      if (made === null) return;
      const ui = languages.interface;
      const target = action.kind === 'remove' ? null : action.to;
      // A replace says so at the control, with Undo (#1307), and what the diagram shows then.
      if (action.kind === 'replace' && target !== null) {
        const shown = shownNow === undefined ? '' : shownNow ? t('statementShownNow', { language: languageName(shownNow, ui) }) : t('statementShownNone');
        setSaid({ made, text: [t('statementReplaced', { language: languageName(target, ui) }), shown].filter(Boolean).join(t('sentenceJoin')) });
      }
      // A swap keeps both texts and the menu: the focus stays on it.
      if (action.kind === 'swap') return;
      // Removed, the switch stays: the focus is in the language shown.
      const side: LanguageSide = target !== null ? (target === fields.english.writes ? 'english' : 'second') : (on ?? (from === 'second' ? 'second' : 'english'));
      setFocusAfter({ made, testId: side === 'second' ? `${testId}-second` : testId, side });
    };
    return <LanguageMenu fields={fields} on={from} source={source} actions={actions} label={label} languages={languages} t={t} onChoose={(action) => void act(action)} />;
  };
  // Before the core says the case's languages, one field, English, as a
  // case in English alone has: nothing is split or read only on a guess.
  const unknown = languagesUnknown(languages);
  const copy = languageCopy(languages, t);
  // "Shown" on the screen; where it is shown, read with the field.
  // Read only with nothing in English or the second language, the first
  // other row carries the text's (?).
  const heldNone = readOnly && [fields.english, fields.second].every((field) => !field || field.text === '');
  const shown = (on: boolean) =>
    on ? (
      <Status data-testid={`${testId}-shown`}>
        <span aria-hidden="true">{t('languageShown')}</span>
        <span className="af-visually-hidden">{t('languageShownSpoken')}</span>
      </Status>
    ) : undefined;
  // A second value in no language is named as the first is (`from` empty): only the first has a menu.
  // Only a row the core finds by its tag has a menu: of two values in one
  // language, or two in none, the later is named as the first is.
  const others = fields.others.filter((row) => !readOnly || row.text !== '').map((row, index) => (
    <OtherRow
      key={`other-${index}`}
      label={label}
      row={row}
      copy={copy}
      multiline={multiline}
      mono={mono}
      status={shown(row.shown)}
      help={index !== 0 ? undefined : !readOnly ? <HelpTip label={t('languagesOtherAbout')} text={t('languagesOtherTip')} data-testid={`${testId}-other-tip`} /> : heldNone ? help : undefined}
      action={rowFound(texts, row) ? menuOn(row) : null}
      data-testid={`${testId}-other`}
    />
  ));
  if (readOnly) {
    const both = [fields.english, ...(fields.second ? [fields.second] : [])].filter((field) => field.text !== '');
    // With a switch, the text in its language, else the one there is.
    const chosen = on === 'second' ? fields.second : fields.english;
    const held = on === null ? both : both.includes(chosen!) ? [chosen!] : both;
    if (!fields.tagged || unknown) {
      // One language, or the languages not yet known: as the panel shows a
      // text read only, the value the diagram shows.
      const values = texts?.values ?? [];
      const text = unknown ? (values[texts?.shown ?? -1]?.text ?? values.find((value) => value.text !== '')?.text ?? '') : (held[0]?.text ?? '');
      return text === '' ? null : (
        <LabelledRow label={label} data-multiline={multiline ? '' : undefined}>
          <p className="af-text-value" data-prose={multiline ? '' : undefined} data-mono={mono ? '' : undefined} data-testid={testId}>
            {text}
          </p>
        </LabelledRow>
      );
    }
    if (held.length === 0 && others.length === 0) return null;
    return (
      <div className="af-language-group">
        {held.map((field, index) => (
          <OtherRow
            key={field.writes}
            label={label}
            row={field}
            copy={copy}
            multiline={multiline}
            mono={mono}
            status={shown(field.shown)}
            help={index === 0 ? help : undefined}
            data-testid={index === 0 && field === fields.english ? testId : `${testId}-second`}
          />
        ))}
        {others}
      </div>
    );
  }
  const english = fields.english;
  // Under the whole text, so it covers none of its fields (#1307).
  const consequence = languageMenu && (
    <Consequence
      open={said !== null && said.made === revision}
      anchor={group}
      action={said ? { label: t('undo'), onClick: () => languageMenu.onUndo(said.made) } : undefined}
      onDismiss={() => setSaid(null)}
    >
      {said?.text}
    </Consequence>
  );
  if (!fields.tagged || unknown) {
    // In the group's box too, so the field is not made again, losing its
    // draft and focus, when the case's languages come and it gains a pair.
    return (
      <div className="af-language-group" data-single="" ref={group}>
        <TextProperty
          key="english"
          label={label}
          value={english.text}
          of={of}
          what={what}
          writes={english.writes}
          waiting={waiting}
          onCommit={(text, _takes, onMade) => onCommit(text, english.writes, onMade)}
          hint={hint}
          multiline={multiline}
          rows={rows}
          help={help}
          placeholder={placeholder?.(english.writes)}
          describedBy={describedBy}
          mono={mono}
          status={unknown ? undefined : shown(english.shown)}
          action={withAction(removing)}
          data-testid={testId}
        />
        {consequence}
      </div>
    );
  }
  const second = fields.second;
  if (on !== null && second) {
    const field = on === 'second' ? second : english;
    const other = on === 'second' ? english : second;
    // Written in the other language only: shown under the empty field, which says so to a screen reader.
    const elsewhere = field.text === '' && other.text !== '';
    return (
      <div className="af-language-group" data-single={multiline || elsewhere || others.length > 0 ? undefined : ''} ref={group}>
        <TextProperty
          // Keyed by its language: what is typed in one never moves to the other.
          key={on === 'english' ? 'english' : field.writes}
          label={label}
          value={field.text}
          of={of}
          what={what}
          writes={field.writes}
          waiting={waiting}
          onCommit={(text, _takes, onMade) => onCommit(text, field.writes, onMade)}
          hint={hint}
          multiline={multiline}
          rows={rows}
          help={help}
          placeholder={placeholder?.(field.writes)}
          describedBy={[describedBy, elsewhere ? writtenIn : null].filter(Boolean).join(' ') || undefined}
          mono={mono}
          language={field.lang}
          languageCopy={copy}
          status={shown(field.shown)}
          action={withAction(menuOn(on) ?? removing)}
          data-testid={on === 'english' ? testId : `${testId}-second`}
        />
        {elsewhere && (
          <>
            <span id={writtenIn} hidden>
              {t('languageWrittenIn', { language: languageName(other.lang, languages.interface) })}
            </span>
            <OtherRow
              label={label}
              row={other}
              copy={copy}
              multiline={multiline}
              mono={mono}
              status={shown(other.shown)}
              action={menuOn(on === 'english' ? 'second' : 'english')}
              onGone={rowGone}
              data-testid={`${testId}-held`}
            />
          </>
        )}
        {others}
        {consequence}
      </div>
    );
  }
  return (
    <div className="af-language-group" ref={group}>
      <TextProperty
        key="english"
        label={label}
        value={english.text}
        of={of}
        what={what}
          writes={english.writes}
        waiting={waiting}
        onCommit={(text, _takes, onMade) => onCommit(text, english.writes, onMade)}
        hint={hint}
        multiline={multiline}
        rows={rows}
        help={help}
        placeholder={placeholder?.(english.writes)}
        describedBy={describedBy}
        mono={mono}
        language={english.lang}
        languageCopy={copy}
        status={shown(english.shown)}
        action={withAction(menuOn('english') ?? removing)}
        data-testid={testId}
      />
      {second && (
        <TextProperty
          // Keyed by its language: the second one can become another, and a draft never moves to it.
          key={second.writes}
          label={label}
          value={second.text}
          of={of}
          what={what}
          writes={second.writes}
          waiting={waiting}
          onCommit={(text, _takes, onMade) => onCommit(text, second.writes, onMade)}
          hint={hint}
          multiline={multiline}
          rows={rows}
          placeholder={placeholder?.(second.writes)}
          describedBy={describedBy}
          mono={mono}
          language={second.lang}
          languageCopy={copy}
          status={shown(second.shown)}
          action={menuOn('second')}
          data-testid={`${testId}-second`}
        />
      )}
      {others}
      {consequence}
    </div>
  );
}

/**
 * A statement's language menu (#1307): DATUM's field menu, "⋯" at the label
 * row's end (decisions/0066 of DATUM), named for the text and its language,
 * as before. A field moves its text to the other language, or
 * swaps the two, or replaces the other; a row is made the English or the
 * second text; each removes its own.
 */
function LanguageMenu({
  fields,
  on,
  source,
  actions,
  label,
  languages,
  t,
  onChoose,
}: {
  fields: TextFields;
  on: 'english' | 'second' | LanguageRow;
  source: LanguageSource;
  actions: LanguageAction[];
  label: string;
  languages: EditLanguages;
  t: T;
  onChoose: (action: LanguageAction) => void;
}) {
  const ui = languages.interface;
  const name = (tag: string) => languageName(tag, ui);
  const row = typeof on !== 'string';
  const own = source.lang ?? (row ? null : on === 'english' ? fields.english.lang : (fields.second?.lang ?? null));
  const menuName = own ? t('statementLanguageMenu', { field: label, language: name(own) }) : t('statementLanguageMenuNone', { field: label });
  const moves = actions.filter((action): action is Extract<LanguageAction, { to: string }> => action.kind !== 'remove');
  const words = (action: LanguageAction) => {
    if (action.kind === 'remove') return own ? t('statementRemove', { language: name(own) }) : t('statementRemoveNone');
    if (row) return t('statementMakeThe', { language: name(action.to) });
    if (action.kind === 'swap') return t('statementSwapWith', { language: name(action.to) });
    return t(action.kind === 'replace' ? 'statementMoveReplacing' : 'statementMoveTo', { language: name(action.to) });
  };
  const id = (action: LanguageAction) => (action.kind === 'remove' ? 'remove' : `${action.kind}-${action.to}`);
  return (
    <FieldMenu
      label={menuName}
      onAction={(chosen) => {
        const action = actions.find((each) => id(each) === chosen);
        if (action) onChoose(action);
      }}
    >
      {moves.map((action) => (
        <MenuItem key={id(action)} id={id(action)}>
          {words(action)}
        </MenuItem>
      ))}
      {moves.length > 0 && <MenuSeparator />}
      <MenuItem id="remove">{words({ kind: 'remove' })}</MenuItem>
    </FieldMenu>
  );
}

/**
 * Keeps the focus as a row read only goes with the focus in it, as when Tab
 * from the field applies the text the row was there for want of: it goes to
 * the menu now on the field, the same command in its new place, else to the
 * field. Answers what the row calls as it goes with the focus.
 */
function useRowFocus(box: RefObject<HTMLElement | null>): () => void {
  const lost = useRef(false);
  // In the commit that takes the row away, after its own cleanup.
  useLayoutEffect(() => {
    if (!lost.current) return;
    lost.current = false;
    const field = box.current?.querySelector('.af-text-property');
    (field?.querySelector<HTMLElement>('.datum-field-label-action') ?? field?.querySelector<HTMLElement>('input, textarea'))?.focus();
  });
  return useCallback(() => {
    lost.current = true;
  }, []);
}

/** Whether the focus is in a field to type or choose in outside `box`. */
export function typesOutside(box: HTMLElement | null): boolean {
  const at = document.activeElement;
  return at !== null && at.matches('input, textarea, select, [contenteditable]') && !box?.contains(at);
}

/** A value read only, labelled with its language: not a control, not a Tab stop. */
function OtherRow({
  label,
  row,
  copy,
  multiline,
  stacked = false,
  mono,
  status,
  help,
  action,
  after,
  side,
  onGone,
  'data-testid': testId,
}: {
  label: string;
  row: Pick<LanguageRow, 'lang' | 'text'>;
  copy: LanguageCopy;
  multiline: boolean;
  /** Its label above it, as the field's (`TextProperty`). */
  stacked?: boolean;
  /** As the editable field's: an identifier-like text in the monospace face. */
  mono?: boolean;
  status?: ReactNode;
  help?: ReactNode;
  /** Its language menu, at the label row's end (#1307). */
  action?: ReactNode;
  /** Under the value: a command that opens something (DATUM's FieldAction). */
  after?: ReactNode;
  /** Which of the case's two languages it is in, for what looks for it. */
  side?: LanguageSide;
  /** It goes with the focus in it. */
  onGone?: () => void;
  'data-testid': string;
}) {
  const at = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const drawn = at.current;
    return () => {
      if (drawn?.contains(document.activeElement)) onGone?.();
    };
  }, [onGone]);
  return (
    <div className="af-text-property" ref={at} data-multiline={multiline ? '' : undefined} data-stacked={stacked ? '' : undefined}>
      <ReadOnlyField
        label={label}
        language={row.lang}
        locale={copy.locale}
        languageLabel={copy.spoken}
        noLanguageLabel={copy.none}
        status={status}
        toggletip={help}
        action={action}
        after={after}
        mono={mono}
        className="af-language-row"
        data-side={side}
        data-prose={multiline ? '' : undefined}
        data-testid={testId}
      >
        {row.text}
      </ReadOnlyField>
    </div>
  );
}

/** A name's choice as a control's options (LG6): each language by its code, named in the interface's language, `ui`. */
export function nameOptions(tags: readonly string[], ui: string, t: T): ChoiceFieldOption<string>[] {
  return tags.map((tag) => ({
    value: tag,
    label: tag === NO_LANGUAGE ? '—' : primary(tag).toUpperCase(),
    accessibleName: tag === NO_LANGUAGE ? t('languageNone') : languageName(tag, ui),
    lang: tag,
  }));
}

/** A name sent and not yet answered: the field's draft it was, what is sent of it, and the answer. */
interface SentName {
  next: ChoiceFieldValue<string>;
  value: ChoiceFieldValue<string>;
  /** The revision shown as it was sent, and the one it made, once it has. */
  of: number | null;
  made: number | null;
  answer: Promise<TextOutcome>;
  /** The answer, once it has come. */
  outcome?: TextOutcome;
}

/** A name applied, shown while the name of revision `of`, older than it, is the one read. */
interface HeldName {
  of: number | null;
  value: ChoiceFieldValue<string>;
}

/** What a name's field that goes hands to the one drawn in its place (keptDraft.ts): what is typed, and each name on its way, in the order sent (#1262, #1271). */
interface KeptName {
  draft: ChoiceFieldValue<string> | undefined;
  sent: readonly SentName[];
  held: HeldName | null;
  /** A name refused and kept, marked, with why (#1300). */
  kept: RefusedName | null;
}

/** A name refused and kept in its field until it is changed, with why (#1300). */
interface RefusedName {
  next: ChoiceFieldValue<string>;
  reason: string;
}

/**
 * Applies a name and its language as one edit; `onMade` hears the revision
 * it made, for Undo. A refusal with its reason is said at the field, which
 * keeps the name typed (#1300), only when `takes`, asked as the refusal
 * comes, says the field will; without it, or when it says no, the status
 * line says it, as before.
 */
export type OnNameIn = (text: string, language: string, onMade: (revision: number) => void, takes?: () => boolean) => Promise<TextAnswer>;

export interface NameInLanguagesProps {
  label: string;
  name: string | null | undefined;
  /** The name's `lang`; null for none. */
  nameLanguage: string | null | undefined;
  /** Whose name it is, by id: a replacement being typed is its own (#1454). */
  holds?: string;
  /** Which text it is, as `TextProperty`'s. */
  what: string | null;
  languages: EditLanguages;
  t: T;
  /** The revision the name is of: the consequence of a commit is said once it is shown. */
  revision: number | null;
  onCommit: OnNameIn;
  /** Takes back the edit that made `revision`. */
  onUndo: (revision: number) => unknown;
  hint: string;
  placeholder?: string;
  waiting?: boolean;
  readOnly?: boolean;
  /** What the name is, behind a (?) after the label (an Artifact's, #1362). */
  help?: ReactNode;
  /** At the label row's end: a DATUM `FieldCommand` on what holds the name, such as Stop citing an Artifact (W104, #1380). */
  labelAction?: ReactNode;
  /** The same command as an item of the name's menu, where it has one (#1454): its words, and what it does. */
  menuCommand?: { label: string; onChoose: () => void };
  /** Under the switch, its label above it, so that it has a side dock's whole width (#1612). */
  stacked?: boolean;
  'data-testid': string;
}

/**
 * A name and its language: with a switch, in a panel, the name in the
 * language it is on (#1454, #1570); without one, its own language choice.
 */
export function NameInLanguages(props: NameInLanguagesProps) {
  return useLanguageView() ? <SwitchedName {...props} /> : <ChosenName {...props} />;
}

/** A name sent, and its answer. */
interface NameOnWay {
  text: string;
  made: number | null;
  answer: Promise<TextAnswer>;
  /** Refused with a reason: its field keeps it until it is given up. */
  refused?: boolean;
  /** Its answer has come. */
  answered?: boolean;
}

/** What is known of a name beyond the revision shown: the one last sent, the one last applied with the revision it made, and the one read. */
interface NameKnown {
  sent: NameOnWay | null;
  applied: { text: string; made: number } | null;
  shown: { name: string | null | undefined; revision: number | null };
}

/** The names of the file open, by what they are of: known as well where their panel is drawn anew before an answer (#1812). */
let known = { file: -1, names: new Map<string, NameKnown>() };
function nameKnown(of: string): NameKnown {
  if (known.file !== filesShown()) known = { file: filesShown(), names: new Map() };
  const held = known.names.get(of) ?? { sent: null, applied: null, shown: { name: null, revision: null } };
  known.names.set(of, held);
  return held;
}

/** The names on the page, by what they are of: one drawn anew with its panel is there again at once. */
const namesDrawn = new Map<string, number>();

/** The words of the command that writes a name in `tag` in place of the one there is. */
function replaceWords(tag: string, ui: string, t: T): string {
  if (primary(tag) === 'en') return t('nameReplaceWithEnglish');
  if (primary(tag) === 'ja') return t('nameReplaceWithJapanese');
  return t('nameReplaceWith', { language: languageName(tag, ui) });
}

/**
 * A name under the language switch (#1454). It holds one language (LG6): in
 * the switch's, or not yet written, it is a field; in another it is read
 * only, with a command that opens an empty field above it, whose name takes
 * its place. Its menu says it is in another language than it is tagged.
 */
function SwitchedName({
  label,
  name,
  nameLanguage,
  holds = '',
  what,
  languages,
  t,
  revision,
  onCommit,
  onUndo,
  hint,
  placeholder,
  waiting = false,
  readOnly = false,
  help,
  labelAction,
  menuCommand,
  stacked,
  'data-testid': testId,
}: NameInLanguagesProps) {
  const view = useLanguageView()!;
  const ui = languages.interface;
  const two = switched(languages);
  const on: LanguageSide = two ? view.on : 'english';
  const to = tagOf(on, languages);
  const written = (name ?? '') !== '';
  const own = written ? nameLanguage || languages.english : null;
  const side = own === null ? on : sideOf(own, languages);
  // Without a second language, one field: a name keeps the language it has.
  const here = !two || side === on;
  const box = useRef<HTMLDivElement>(null);
  const replacesId = useId();
  const rowGone = useRowFocus(box);
  const { choose, replacing, replace } = view;
  // The replacement being typed: of this name, in the language shown.
  const mine = `${testId} ${holds} `;
  const key = `${mine}${on}`;
  const [said, setSaid] = useState<{ made: number; text: string } | null>(null);
  // Where the focus goes once a revision is shown: the name, in its field or its row.
  const [focusAfter, setFocusAfter] = useState<{ after: number | null; side: LanguageSide | null } | null>(null);
  const field = () => box.current?.querySelector<HTMLInputElement>('input[type="text"]') ?? null;
  // Its language changed while it is typed in: what is typed stays, in the
  // place of a name to put in place of it (#1811).
  const wasHere = useRef(here);
  const typedOn = !here && wasHere.current && typedIn(field());
  const typing = !here && (replacing === key || typedOn);
  useLayoutEffect(() => {
    wasHere.current = here;
    if (typedOn) replace(key);
  }, [here, typedOn, replace, key]);
  const openReplacing = () => {
    flushSync(() => replace(key));
    field()?.focus();
  };
  useEffect(() => {
    // The name is in this language now, or another language is shown: nothing is being replaced.
    if (!typing && replacing?.startsWith(mine)) replace(null);
  }, [typing, replacing, mine, replace]);
  // Gone, and not drawn anew at once with its panel: it is not open on coming back.
  useLayoutEffect(() => {
    namesDrawn.set(mine, (namesDrawn.get(mine) ?? 0) + 1);
    return () => {
      const left = (namesDrawn.get(mine) ?? 1) - 1;
      if (left > 0) namesDrawn.set(mine, left);
      else namesDrawn.delete(mine);
      if (openNow.current?.startsWith(mine)) queueMicrotask(() => !namesDrawn.has(mine) && replace(null));
    };
  }, [mine, replace]);
  const openNow = useRef(replacing);
  openNow.current = replacing;
  // The popup is placed under the name as it is drawn, its field or its row:
  // the box round them has no place of its own.
  const anchor = useRef<HTMLElement | null>(null);
  useLayoutEffect(() => {
    anchor.current = [...(box.current?.querySelectorAll<HTMLElement>('.af-text-property') ?? [])].at(-1) ?? null;
  });
  useLayoutEffect(() => {
    setSaid((now) => (now && revision !== null && revision > now.made ? null : now));
    if (!focusAfter || revision === null || revision <= (focusAfter.after ?? -1)) return;
    // Not while the person types by now, elsewhere (#1769) or in the name itself (#1811).
    if (focusAfter.side !== null && focusAfter.side !== on) {
      if (typesOutside(box.current) || typedIn(field())) setFocusAfter(null);
      else choose(focusAfter.side);
      return;
    }
    const at = document.activeElement;
    // Unless the person has moved on meanwhile, out of the name.
    if (at === null || at === document.body || box.current?.contains(at)) {
      (field() ?? box.current?.querySelector<HTMLElement>(`[data-testid="${testId}-replace"]`))?.focus();
    }
    setFocusAfter(null);
  }, [revision, focusAfter, on, choose, testId]);
  // The name last sent: until the revision it made is shown, it is the name, not the one read.
  const now = nameKnown(mine);
  useLayoutEffect(() => {
    now.shown = { name, revision };
  }, [now, name, revision]);
  const commit = async (text: string, takes: () => boolean, onMade: (revision: number) => void): Promise<TextAnswer> => {
    // An empty field in place of a name in another language replaces nothing.
    if (!here && text.trim() === '') return 'unchanged';
    let made: number | null = null;
    const before = { text: name ?? '', lang: nameLanguage ?? null };
    // One language: the name keeps its own. Two: the one shown (LG6).
    const language = two ? to : nameChoice(name, nameLanguage, languages).choice;
    const on: NameOnWay = { text, made: null, answer: Promise.resolve('refused') };
    on.answer = onCommit(
      text,
      language,
      (revision) => {
        made = on.made = revision;
        if (revision > (now.applied?.made ?? -1)) now.applied = { text, made: revision };
        onMade(revision);
      },
      takes,
    );
    now.sent = on;
    const answer = await on.answer.finally(() => (on.answered = true));
    on.refused = typeof answer !== 'string';
    if (answer === 'applied' && made !== null && nameReplaced(before, language)) {
      setSaid({ made, text: t('nameReplaced', { language: languageName(before.lang || languages.english, ui) }) });
    }
    return answer;
  };
  const mark = async (into: LanguageSide) => {
    const language = tagOf(into, languages);
    let made: number | null = null;
    // A name typed just before, applied as the menu was opened: that one is marked, never the one it replaced.
    // One typed and applied while it waits is newer still, and is waited for too (#1769).
    // One refused and given up since, by Escape, is no name any more.
    if (now.sent?.refused && field()?.getAttribute('aria-invalid') !== 'true' && !holdsTyped(field())) now.sent = null;
    const file = filesShown();
    let before = now.sent;
    const waited = before !== null && !before.answered;
    const first = before;
    const appliedBefore = now.applied;
    let answered = await before?.answer.catch((): TextAnswer => 'refused');
    while (before !== now.sent) {
      before = now.sent;
      answered = await before?.answer.catch((): TextAnswer => 'refused');
    }
    // Another file was opened meanwhile: the name is not of it (#1812).
    if (file !== filesShown()) return;
    if (answered !== undefined && typeof answered !== 'string') return;
    // The name asked for, or one sent while it was waited for, was made: the
    // last made is marked, whatever became of those after it (#1812).
    const named = (first !== null && first.made !== null) || now.applied !== appliedBefore;
    // Refused, or not answered, while it was waited for: the name asked to be marked was never made (#1812).
    if (answered === 'refused' && before?.made === null && waited && !named) return;
    // Not answered, and its field holds it still: it is seen to first, as one refused is (#1812).
    if (answered === 'refused' && before?.made === null && holdsTyped(field())) return;
    if (answered === 'refused' && before?.made === null && field()?.getAttribute('aria-invalid') === 'true') return;
    const { applied: last, shown: read } = now;
    const text = last && (read.revision ?? 0) < last.made ? last.text : (read.name ?? '');
    const answer = await onCommit(text, language, (revision) => (made = revision));
    if (answer !== 'applied' || made === null) return;
    setSaid({ made, text: t('nameMarked', { language: languageName(language, ui) }) });
    // The switch follows the name to its language.
    setFocusAfter({ after: made - 1, side: into });
  };
  const marks = two && written && !readOnly ? (['english', 'second'] as const).filter((each) => each !== side) : [];
  const menu =
    marks.length > 0 && !waiting ? (
      <FieldMenu
        label={t('statementLanguageMenu', { field: label, language: languageName(own!, ui) })}
        onAction={(chosen) => {
          if (chosen === 'command') menuCommand?.onChoose();
          else void mark(chosen as LanguageSide);
        }}
      >
        {marks.map((each) => (
          <MenuItem key={each} id={each}>
            {t('nameMarkAs', { language: languageName(tagOf(each, languages), ui) })}
          </MenuItem>
        ))}
        {menuCommand && <MenuSeparator />}
        {menuCommand && <MenuItem id="command">{menuCommand.label}</MenuItem>}
      </FieldMenu>
    ) : null;
  const action = readOnly ? undefined : (menu ?? labelAction);
  const copy = languageCopy(languages, t);
  const fieldShown = here || typing;
  return (
    <div
      className="af-contents"
      ref={box}
      data-name-of={testId}
      onKeyDown={(event) => {
        // Escape with nothing typed: the name stays as it is.
        // While an input method is composing, Escape is its own.
        if (event.key !== 'Escape' || composing(event.nativeEvent) || !typing || event.target !== field() || field()?.value !== '') return;
        event.preventDefault();
        event.stopPropagation();
        flushSync(() => replace(null));
        box.current?.querySelector<HTMLElement>(`[data-testid="${testId}-replace"]`)?.focus();
      }}
      onBlur={(event) => {
        // The window left, not the field: it is still there on coming back.
        if (!typing || event.target !== field() || !document.hasFocus()) return;
        if (field()?.value.trim() === '') replace(null);
      }}
    >
      {fieldShown && (
        <TextProperty
          // Keyed by its language: what is typed in one never moves to the other.
          key={on === 'english' ? 'english' : to}
          label={label}
          value={here ? (name ?? '') : ''}
          of={revision}
          what={what}
          writes={to}
          waiting={waiting}
          readOnly={readOnly}
          onCommit={commit}
          errorLabel={t('severityError')}
          hint={hint}
          placeholder={placeholder}
          describedBy={here ? undefined : replacesId}
          help={help}
          stacked={stacked}
          {...(two ? { language: here ? (own ?? to) : to, languageCopy: copy } : {})}
          action={here ? action : undefined}
          data-testid={testId}
        />
      )}
      {typing && (
        <span id={replacesId} hidden>
          {t('nameReplaces', { language: languageName(own!, ui) })}
        </span>
      )}
      {!here && (
        <OtherRow
          label={label}
          row={{ lang: own, text: name ?? '' }}
          copy={copy}
          multiline={false}
          stacked={stacked}
          help={fieldShown ? undefined : help}
          action={action}
          after={
            typing || readOnly || waiting ? undefined : (
              <FieldAction onClick={openReplacing} {...{ [OPENS]: what ?? undefined }} data-testid={`${testId}-replace`}>
                {replaceWords(to, ui, t)}
              </FieldAction>
            )
          }
          side={side ?? undefined}
          onGone={rowGone}
          data-testid={`${testId}-held`}
        />
      )}
      <Consequence
        open={said !== null && said.made === revision && !waiting}
        anchor={anchor}
        action={
          said
            ? {
                label: t('undo'),
                onClick: () => {
                  // The name goes back to its own language, which the switch may not be on.
                  setFocusAfter({ after: revision, side: null });
                  onUndo(said.made);
                },
              }
            : undefined
        }
        onDismiss={() => setSaid(null)}
      >
        {said?.text}
      </Consequence>
    </div>
  );
}

/**
 * A name and its language (LG6): with a second language, the choice of
 * English or it (and the name's own language while it is neither) before
 * the text, one draft, committed together on Enter or when the focus
 * leaves both. Without one, the text alone, as before, keeping the name's
 * language (a new name takes English).
 */
function ChosenName({
  label,
  name,
  nameLanguage,
  what,
  languages,
  t,
  revision,
  onCommit,
  onUndo,
  hint,
  placeholder,
  waiting = false,
  readOnly = false,
  help,
  labelAction,
  'data-testid': testId,
}: NameInLanguagesProps) {
  const id = useId();
  const choice = nameChoice(name, nameLanguage, languages);
  const stored: ChoiceFieldValue<string> = { text: name ?? '', choice: choice.choice };
  // The names on their way, in the order sent. The last is shown whatever
  // comes before its answer, so that what is typed next goes on from it;
  // refused, the one sent before it, while that is on its way (#1271); then,
  // applied, until the name of the revision it made comes. The name before
  // them is never shown in between.
  const [onWay, setOnWay] = useState<readonly SentName[]>([]);
  const [held, setHeld] = useState<HeldName | null>(null);
  const applied = held && held.of === revision ? held.value : stored;
  const named = onWay.at(-1)?.value ?? applied;
  // The name applied with the focus kept, by Ctrl+S (#1958): shown as typed,
  // with the space around it, until it is typed in or left.
  const [asTyped, setAsTyped] = useState<{ text: string; shown: string } | null>(null);
  const value = asTyped?.text === named.text ? { ...named, text: asTyped.shown } : named;
  const shownAt = useRef(revision);
  shownAt.current = revision;
  // The name a commit replaced in another language, said under the field
  // with Undo once the revision it made is shown, until the next change.
  const [said, setSaid] = useState<{ made: number; before: { text: string; lang: string | null } } | null>(null);
  useEffect(() => {
    setSaid((now) => (now && revision !== null && revision > now.made ? null : now));
    setHeld((now) => (now && now.of !== revision ? null : now));
  }, [revision]);
  // The popup is placed under the whole field, choice and text, so it never
  // covers the name it speaks of when the choice is on a line of its own.
  const fieldRef = useRef<HTMLDivElement>(null);
  const ui = languages.interface;
  const options = useMemo(() => nameOptions(choice.options, ui, t), [choice.options, t, ui]);
  // Without a second language the name is the text alone, the product's
  // field, as before: while the panel waits for the details of a node just
  // picked, it takes no typing but still applies a draft typed before as it
  // is left (#737). DATUM's ChoiceField, read only then, does the same
  // (#1196). When the case's languages come and offer a
  // choice, a name being typed goes on in the choice's field: its draft and
  // focus are carried over, read from the field it leaves.
  const wrapRef = useRef<HTMLDivElement>(null);
  const wasOffered = useRef(choice.offered);
  const carried = useRef<{ text: string; focused: boolean } | null>(null);
  // The draft of the choice's field, held here so that it outlives a field
  // drawn anew with its panel (#1251), and the one sent and not yet answered.
  const [draft, drawDraft] = useState<ChoiceFieldValue<string>>();
  // The same, as last changed: a key pressed as the field goes is in no render of it.
  const newest = useRef(draft);
  const setDraft = (next: ChoiceFieldValue<string> | undefined) => {
    newest.current = next;
    drawDraft(next);
  };
  const sent = useRef<readonly SentName[]>([]);
  // How many names this field has sent: a refusal of one sent before the last is not said at the field.
  const sends = useRef(0);
  // A name refused, kept in the field, marked, with why, until it is changed
  // or Escape puts the name back (#1300). Held here as well as by DATUM's
  // field, which drops a draft whose value changes while it does not have
  // the focus, as this one's does when the name sent and shown is refused.
  const [kept, setKept] = useState<RefusedName | null>(null);
  const keptNow = useRef(kept);
  keptNow.current = kept;
  const sameName = (a: ChoiceFieldValue<string> | undefined, b: ChoiceFieldValue<string>) => a !== undefined && a.text === b.text && a.choice === b.choice;
  // Answers why the name was refused, when the core said: DATUM's field
  // keeps the draft, marked, and says the reason under it (#1300).
  const commit = async (next: ChoiceFieldValue<string>): Promise<string | void> => {
    // The name kept, sent again unchanged as the field is left, as DATUM's
    // field does: not sent to the core, as a single line left with a text
    // refused sends nothing, and not said again. DATUM's field, answered
    // nothing, lets its draft and its mark go, but the name kept is still
    // its draft and its error (`kept`), which say nothing as they are given.
    // Enter sends it again, which can now be taken: DATUM's field commits on
    // Enter with the focus in it, and as it is left without (#1300), except
    // a draft it was itself answered with a refusal for and that has not
    // changed since (lasrod/datum-ui#255).
    const refused = keptNow.current;
    const focused = fieldRef.current?.contains(document.activeElement) ?? false;
    if (refused && sameName(refused.next, next) && !focused) return;
    const text = next.text.trim();
    // Against the name as it will stand: the one before, typed back while another is on its way, is sent too.
    const standing = sent.current.at(-1)?.value ?? applied;
    if (text === standing.text.trim() && next.choice === standing.choice) return;
    const before = { text: name ?? '', lang: nameLanguage ?? null };
    const on: SentName = { next, value: { text, choice: next.choice }, of: revision, made: null, answer: Promise.resolve('refused') };
    // Whether a refusal can be kept: the field is on the page and seen, its
    // draft is the name refused, or none, DATUM having let it go as the name
    // sent was shown, and no name was sent after it. Asked as the refusal
    // comes (`takes`), it is said by DATUM's field only while the field has
    // the focus; otherwise by the status line, and the field still keeps it.
    const order = (sends.current += 1);
    const keepable = () => {
      const now = newest.current;
      return there.current && shown(input()) && sends.current === order && (now === undefined || sameName(now, next));
    };
    const takes = () => keepable() && (fieldRef.current?.contains(document.activeElement) ?? false);
    const answer = onCommit(
      text,
      next.choice,
      (revision) => {
        on.made = revision;
      },
      takes,
    );
    on.answer = answer
      .then((answered): TextOutcome => (typeof answered === 'string' ? answered : answered.outcome))
      .catch(() => 'refused' as const)
      .then((outcome) => {
        on.outcome = outcome;
        return outcome;
      });
    follow(on);
    // Rejected, it throws, and DATUM's field keeps the draft, not applied.
    const answered = await answer;
    if (answered === 'applied' && on.made !== null && nameReplaced(before, next.choice)) setSaid({ made: on.made, before });
    if (typeof answered === 'string' || !keepable()) {
      // Sent again with Enter and taken, or refused with nothing said: no longer marked.
      if (keptNow.current && sameName(keptNow.current.next, next)) setKept(null);
      return;
    }
    // Known at once: what asks before the file is left may ask before it is drawn so (#1775).
    keptNow.current = { next, reason: answered.reason };
    setKept(keptNow.current);
    if (answered.said === false) return;
    // Said at the field: DATUM's field keeps its draft, marked, and says the
    // reason, if it holds the draft as it hears it. It let it go when the
    // name sent was shown as the one that will stand: it is given back first.
    flushSync(() => setDraft(next));
    return answered.reason;
  };
  // Shows a name on its way, sent by this field or the one it was drawn in the place of, until its answer.
  const follow = (on: SentName) => {
    sent.current = [...sent.current, on];
    setOnWay(sent.current);
    void on.answer.then((outcome) => {
      const place = sent.current.indexOf(on);
      // A name sent after it was applied first: that one stands, not this.
      if (place < 0) return;
      // Applied, the names sent before it are behind it too, whatever their answers.
      const left = outcome === 'applied' ? sent.current.slice(place + 1) : sent.current.filter((each) => each !== on);
      sent.current = left;
      setOnWay((now) => now.filter((each) => left.includes(each)));
      const at = shownAt.current;
      const shown = on.made === null ? at !== on.of : at !== null && at >= on.made;
      if (outcome === 'applied' && !shown) setHeld({ of: at, value: on.value });
    });
  };
  const input = () => fieldRef.current?.querySelector<HTMLInputElement>('input[type="text"]');
  const typed = useKeptDraft<KeptName>({
    field: input,
    of: `${stored.choice} ${stored.text}`,
    what,
    draft: () => {
      if (readOnly || !choice.offered) return undefined;
      const on = sent.current;
      const draft = on.some((each) => each.next === newest.current) ? undefined : newest.current;
      const shown = held && held.of === revision ? held : null;
      const refused = keptNow.current;
      return draft || on.length > 0 || shown || refused ? { draft, sent: on, held: shown, kept: refused } : undefined;
    },
    kept: (left) => (left ? left.kept : keptNow.current) !== null,
    apply: (left) => {
      // A name refused and kept is not sent again: it is held, marked, for the field drawn later in its place.
      if (left.kept && (!left.draft || sameName(left.draft, left.kept.next))) return { now: left };
      if (left.draft) void commit(left.draft);
      const on = sent.current;
      if (on.length === 0) return undefined;
      // Once all are answered, the last applied is held until its revision is shown, as a field on the page holds it.
      const then = Promise.all(on.map((each) => each.answer)).then((): KeptName | undefined => {
        const last = [...on].reverse().find((each) => each.outcome === 'applied');
        return last ? { draft: undefined, sent: [], held: { of: shownAt.current, value: last.value }, kept: null } : undefined;
      });
      return { now: { draft: undefined, sent: on, held: left.held, kept: null }, then };
    },
    take: (left) => {
      // A name refused meanwhile is not shown, not even for a moment.
      const on = left.sent.filter((each) => each.outcome !== 'refused');
      const shown = on.at(-1) ?? (left.held?.of === revision ? left.held : null);
      if (left.held) setHeld(left.held);
      for (const each of on) follow(each);
      if (left.draft) setDraft(left.draft);
      // A name refused and kept stays so, marked, with why.
      if (left.kept) setKept(left.kept);
      const text = left.draft?.text ?? left.kept?.next.text ?? shown?.value.text;
      if (text !== undefined) showAtOnce(input(), text);
    },
  });
  // DATUM's field can commit once more, on a timer, after it has gone.
  const there = useRef(true);
  useLayoutEffect(() => {
    there.current = true;
    return () => {
      there.current = false;
    };
  }, []);
  if (choice.offered && !wasOffered.current) {
    const input = wrapRef.current?.querySelector('input');
    const focused = input !== null && input !== undefined && document.activeElement === input;
    carried.current = input && (focused || input.value !== (name ?? '')) ? { text: input.value, focused } : null;
    if (carried.current && carried.current.text !== stored.text) {
      typed();
      setDraft({ text: carried.current.text, choice: stored.choice });
    }
  }
  // The choice's field is gone: its draft with it.
  if (!choice.offered && draft) setDraft(undefined);
  wasOffered.current = choice.offered;
  useLayoutEffect(() => {
    if (!choice.offered || !carried.current) return;
    letGo(testId);
    if (carried.current.focused) fieldRef.current?.querySelector<HTMLInputElement>('input[type="text"]')?.focus();
    carried.current = null;
  }, [choice.offered, testId]);
  if (!choice.offered) {
    return (
      <div className="af-contents" ref={wrapRef}>
        <TextProperty
          label={label}
          value={name ?? ''}
          of={revision}
          what={what}
          waiting={waiting}
          readOnly={readOnly}
          onCommit={(text, takes, onMade) => onCommit(text, choice.choice, onMade, takes)}
          errorLabel={t('severityError')}
          hint={hint}
          placeholder={placeholder}
          help={help}
          action={readOnly ? undefined : labelAction}
          data-testid={testId}
        />
      </div>
    );
  }
  const replaced = said?.before;
  return (
    <div className="af-contents" ref={wrapRef}>
      <div className="af-text-property af-name-property" data-testid={`${testId}-row`}>
        <FieldLabel htmlFor={id} className="af-field-label-row" toggletip={help} action={readOnly ? undefined : labelAction}>
          {label}
        </FieldLabel>
        <div
          className="af-name-field"
          ref={fieldRef}
          // After DATUM's field has applied it, by the same blur.
          onBlur={(event) => {
            const field = input();
            const typed = field?.value ?? '';
            const text = typed.trim();
            setAsTyped(event.target === field && appliedInPlace(field) && typed !== text ? { text, shown: typed } : null);
          }}
        >
          <ChoiceField<string>
            id={id}
            choiceLegend={t('nameLanguage')}
            options={options}
            value={value}
            draft={draft ?? kept?.next}
            onDraftChange={(next) => {
              typed();
              setDraft(next);
              if (next !== undefined) setAsTyped(null);
              // Changed, or put back by Escape, which needs the focus: the name
              // kept goes. Let go as the value changed without the focus, it stays.
              const focused = fieldRef.current?.contains(document.activeElement) ?? false;
              if (kept && (next !== undefined ? !sameName(next, kept.next) : focused)) setKept(null);
            }}
            error={kept?.reason}
            onCommit={(next) => (there.current ? commit(next) : undefined)}
            readOnly={readOnly || waiting}
            aria-describedby={`${id}-hint`}
            pendingLabel={t('notApplied')}
            errorLabel={t('severityError')}
            className="af-name-choice"
            inputProps={{ 'data-testid': testId, placeholder }}
          />
          <span id={`${id}-hint`} hidden>
            {hint}
          </span>
          <Consequence
            open={said !== null && said.made === revision && !waiting}
            anchor={fieldRef}
            action={said ? { label: t('undo'), onClick: () => onUndo(said.made) } : undefined}
            onDismiss={() => setSaid(null)}
          >
            {replaced && t('nameReplaced', { language: languageName(replaced.lang || languages.english, ui) })}
          </Consequence>
        </div>
      </div>
    </div>
  );
}
