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

import { useEffect, useId, useLayoutEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { flushSync } from 'react-dom';
import type { EditLanguages, LangText } from './core/Core';
import { Button, ChoiceField, Consequence, Ellipsis, FieldLabel, HelpTip, Menu, MenuItem, MenuSeparator, ReadOnlyField, Status, languageName, type ChoiceFieldOption, type ChoiceFieldValue } from './design';
import { LabelledRow } from './LabelledRow';
import { letGo, showAtOnce, useKeptDraft } from './keptDraft';
import type { MessageKey } from './i18n/messages';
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
} from './languages';
import { TextProperty, shown, type LanguageCopy } from './TextProperty';
import type { TextAnswer, TextOutcome } from './textDraft';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** How a field's language is said in the interface's language. */
export function languageCopy(languages: EditLanguages, t: T): LanguageCopy {
  return { locale: languages.interface, spoken: (name) => t('languageSpoken', { name }), none: t('languageNone') };
}

/** Applies a text in `language`, one of the case's two, and answers what the core made of it. */
export type OnTextIn = (text: string, language: string) => Promise<TextOutcome>;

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
  holds?: string;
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
   * Its test id is the first field's with `-menu`; the item's id `remove`.
   */
  removeMenu?: RemoveMenuProps;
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
  holds = '',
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
  'data-testid': testId,
}: TextInLanguagesProps) {
  const fields = textFields(texts, languages);
  // The statement's language menu (#1307): on the two fields and the rows
  // that hold text, where the text is split by language and edited.
  const group = useRef<HTMLDivElement>(null);
  const [said, setSaid] = useState<{ made: number; text: string } | null>(null);
  const [focusAfter, setFocusAfter] = useState<{ made: number; testId: string } | null>(null);
  const revision = languageMenu?.revision ?? null;
  // Before the frame is drawn, so the focus does not rest on the page as
  // the menu it was chosen in goes.
  useLayoutEffect(() => {
    setSaid((now) => (now && revision !== null && revision > now.made ? null : now));
    // The field the text went to, or the one it left, once the edit is
    // shown; unless the person has moved on meanwhile, out of the text.
    if (focusAfter && revision !== null && revision >= focusAfter.made) {
      const at = document.activeElement;
      const here = group.current;
      if (here && (at === null || at === document.body || here.contains(at))) {
        (here.querySelector<HTMLElement>(`[data-testid="${focusAfter.testId}"]`) ?? here.querySelector<HTMLElement>(`[data-testid="${testId}"]`))?.focus();
      }
      setFocusAfter(null);
    }
  }, [revision, focusAfter, testId]);
  // The English field sits in the same box with a menu or none, so it is
  // never drawn anew, losing its draft, as the case gains a language.
  const boxed = (!!languageMenu || !!removeMenu) && !readOnly;
  // A further description's menu (#1364), on its first field.
  const removing =
    removeMenu && !readOnly ? (
      <Menu
        placement="bottom end"
        label={removeMenu.label}
        tooltip={removeMenu.label}
        trigger={<Button variant="ghost" iconOnly icon={<Ellipsis />} aria-label={removeMenu.label} data-testid={`${testId}-menu`} />}
        onAction={(chosen) => {
          if (chosen === 'remove') removeMenu.onRemove();
        }}
      >
        <MenuItem id="remove">{removeMenu.item}</MenuItem>
      </Menu>
    ) : null;
  const menus = boxed && fields.tagged && !languagesUnknown(languages);
  const menuOn = (on: 'english' | 'second' | LanguageRow, at: string): ReactNode => {
    if (!languageMenu || !menus) return null;
    const source = languageSource(fields, on);
    const actions = languageActions(fields, on);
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
      const into = target === null ? (on === 'second' ? `${testId}-second` : testId) : target === fields.english.writes ? testId : `${testId}-second`;
      setFocusAfter({ made, testId: into });
    };
    return <LanguageMenu fields={fields} on={on} source={source} actions={actions} label={label} languages={languages} t={t} onChoose={(action) => void act(action)} data-testid={at} />;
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
    <WithMenu key={`other-${index}`} on={boxed} after menu={rowFound(texts, row) ? menuOn(row, `${testId}-other-language`) : null}>
      <OtherRow
        label={label}
        row={row}
        copy={copy}
        multiline={multiline}
        mono={mono}
        status={shown(row.shown)}
        help={index !== 0 ? undefined : !readOnly ? <HelpTip label={t('languagesOtherAbout')} text={t('languagesOtherTip')} data-testid={`${testId}-other-tip`} /> : heldNone ? help : undefined}
        data-testid={`${testId}-other`}
      />
    </WithMenu>
  ));
  if (readOnly) {
    const held = [fields.english, ...(fields.second ? [fields.second] : [])].filter((field) => field.text !== '');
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
  if (!fields.tagged || unknown) {
    // In the group's box too, so the field is not made again, losing its
    // draft and focus, when the case's languages come and it gains a pair.
    return (
      <div className="af-language-group" data-single="" ref={group}>
        <WithMenu on={boxed} menu={removing}>
          <TextProperty
            label={label}
            value={english.text}
            of={of}
            holds={`${holds} ${english.writes}`}
            waiting={waiting}
            onCommit={(text) => onCommit(text, english.writes)}
            hint={hint}
            multiline={multiline}
            rows={rows}
            help={help}
            placeholder={placeholder?.(english.writes)}
            describedBy={describedBy}
            mono={mono}
            status={unknown ? undefined : shown(english.shown)}
            data-testid={testId}
          />
        </WithMenu>
        {languageMenu && (
          // Under the whole text, so it covers none of its fields (#1307).
          <Consequence
            open={said !== null && said.made === revision}
            anchor={group}
            action={said ? { label: t('undo'), onClick: () => languageMenu.onUndo(said.made) } : undefined}
            onDismiss={() => setSaid(null)}
          >
            {said?.text}
          </Consequence>
        )}
      </div>
    );
  }
  const second = fields.second;
  return (
    <div className="af-language-group" ref={group}>
      <WithMenu on={boxed} menu={menuOn('english', `${testId}-language`) ?? removing}>
        <TextProperty
          label={label}
          value={english.text}
          of={of}
          holds={`${holds} ${english.writes}`}
          waiting={waiting}
          onCommit={(text) => onCommit(text, english.writes)}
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
          data-testid={testId}
        />
      </WithMenu>
      {second && (
        <WithMenu key={second.writes} on={boxed} menu={menuOn('second', `${testId}-second-language`)}>
          <TextProperty
            // Keyed by its language: the second one can become another, and a draft never moves to it.
            key={second.writes}
            label={label}
            value={second.text}
            of={of}
            holds={`${holds} ${second.writes}`}
            waiting={waiting}
            onCommit={(text) => onCommit(text, second.writes)}
            hint={hint}
            multiline={multiline}
            rows={rows}
            placeholder={placeholder?.(second.writes)}
            describedBy={describedBy}
            mono={mono}
            language={second.lang}
            languageCopy={copy}
            status={shown(second.shown)}
            data-testid={`${testId}-second`}
          />
        </WithMenu>
      )}
      {others}
      {languageMenu && (
        // Under the whole text, so it covers none of its fields (#1307).
        <Consequence
          open={said !== null && said.made === revision}
          anchor={group}
          action={said ? { label: t('undo'), onClick: () => languageMenu.onUndo(said.made) } : undefined}
          onDismiss={() => setSaid(null)}
        >
          {said?.text}
        </Consequence>
      )}
    </div>
  );
}

/**
 * A field or row with its language menu before it, drawn at its label
 * row's end. Where the text has menus the box is always there, with a menu
 * or none, so a field is never drawn anew, losing its focus, as its text
 * comes or goes.
 */
function WithMenu({ on, menu, after = false, children }: { on: boolean; menu: ReactNode; after?: boolean; children: ReactNode }) {
  if (!on) return <>{children}</>;
  // A field's menu comes before its control, as its label does; a row's
  // after the row, so its (?) is reached first, in the order they are seen.
  return (
    <div className="af-language-field">
      {!after && menu && <div className="af-language-menu">{menu}</div>}
      {children}
      {after && menu && <div className="af-language-menu">{menu}</div>}
    </div>
  );
}

/**
 * A statement's language menu (#1307), until DATUM's field label can hold
 * one (lasrod/datum-ui#250): "⋯" at the label row's end, named for the
 * text and its language. A field moves its text to the other language, or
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
  'data-testid': testId,
}: {
  fields: TextFields;
  on: 'english' | 'second' | LanguageRow;
  source: LanguageSource;
  actions: LanguageAction[];
  label: string;
  languages: EditLanguages;
  t: T;
  onChoose: (action: LanguageAction) => void;
  'data-testid': string;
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
    <Menu
      placement="bottom end"
      label={menuName}
      tooltip={menuName}
      trigger={<Button variant="ghost" iconOnly icon={<Ellipsis />} aria-label={menuName} data-testid={testId} />}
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
    </Menu>
  );
}

/** A value read only, labelled with its language: not a control, not a Tab stop. */
function OtherRow({
  label,
  row,
  copy,
  multiline,
  mono,
  status,
  help,
  'data-testid': testId,
}: {
  label: string;
  row: Pick<LanguageRow, 'lang' | 'text'>;
  copy: LanguageCopy;
  multiline: boolean;
  /** As the editable field's: an identifier-like text in the monospace face. */
  mono?: boolean;
  status?: ReactNode;
  help?: ReactNode;
  'data-testid': string;
}) {
  return (
    <div className="af-text-property" data-multiline={multiline ? '' : undefined}>
      <ReadOnlyField
        label={label}
        language={row.lang}
        locale={copy.locale}
        languageLabel={copy.spoken}
        noLanguageLabel={copy.none}
        status={status}
        toggletip={help}
        mono={mono}
        className="af-language-row"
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
  /** The revision it was refused at: a later one is a new question, and the name may be taken. */
  of: number | null;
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
  'data-testid': string;
}

/**
 * A name and its language (LG6): with a second language, the choice of
 * English or it (and the name's own language while it is neither) before
 * the text, one draft, committed together on Enter or when the focus
 * leaves both. Without one, the text alone, as before, keeping the name's
 * language (a new name takes English).
 */
export function NameInLanguages({
  label,
  name,
  nameLanguage,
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
  const value = onWay.at(-1)?.value ?? applied;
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
  // A refusal is an answer about the case at the revision the core judged
  // it against (`of`). Once a later revision is shown (an edit elsewhere,
  // an Undo, a proposal taken), or the name kept is the name stored, it is
  // stale: still shown, never sent unasked, but no longer marked, and
  // Enter asks the core again. It stays a refusal all its life, so a field
  // that goes holds it and never applies it. DATUM's field remembers a
  // refusal against the stored value alone, which may not have changed,
  // and gives the owner no way to withdraw it (lasrod/datum-ui#278): it is
  // drawn anew once the refusal is stale (`asked`), with the focus kept.
  const staleNow = (refusal: RefusedName) => sameName(refusal.next, stored) || (revision !== null && refusal.of !== null && revision > refusal.of);
  const live = kept && !staleNow(kept) ? kept : null;
  const asked = useRef('live');
  const refocus = useRef(false);
  if (kept && !live && asked.current !== `stale ${kept.of}`) {
    refocus.current = fieldRef.current?.contains(document.activeElement) ?? false;
    asked.current = `stale ${kept.of}`;
  }
  useLayoutEffect(() => {
    if (!refocus.current) return;
    refocus.current = false;
    const field = input();
    field?.focus();
    field?.setSelectionRange(field.value.length, field.value.length);
  });
  // The newest revision this field's own names made: a name sent after one
  // is judged against it, though it may not be shown yet.
  const made = useRef<number | null>(null);
  // Answers why the name was refused, when the core said: DATUM's field
  // keeps the draft, marked, and says the reason under it (#1300).
  const commit = async (next: ChoiceFieldValue<string>): Promise<string | void> => {
    // The name kept, sent again unchanged as the field is left, as DATUM's
    // field does: not sent to the core, as a single line left with a text
    // refused sends nothing, and not said again. DATUM's field, answered
    // nothing, lets its draft and its mark go, but the name kept is still
    // its draft and its error (`kept`), which say nothing as they are given.
    // Enter on it unchanged sends nothing either. DATUM's field commits a
    // refused draft again only once it has changed (lasrod/datum-ui#255),
    // but it remembers only a refusal it was answered with a reason: not
    // one refused as the field was left and said by the status line, nor
    // one kept for a field drawn anew in its place (#1251). Such a name,
    // committed with the focus in the field, is answered with its reason,
    // which the field then says and remembers, and the core is not asked.
    const text = next.text.trim();
    // Against the name as it will stand: the one before, typed back while another is on its way, is sent too.
    const standing = sent.current.at(-1)?.value ?? applied;
    if (text === standing.text.trim() && next.choice === standing.choice) {
      // Now the name stored (an Undo, a proposal taken): no longer refused.
      if (keptNow.current && sameName(keptNow.current.next, next)) setKept(null);
      return;
    }
    const refused = keptNow.current;
    const focused = fieldRef.current?.contains(document.activeElement) ?? false;
    // Stale, it is asked again, but only by Enter: leaving the field is no new decision.
    if (refused && sameName(refused.next, next) && (!focused || !staleNow(refused))) return focused ? refused.reason : undefined;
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
        made.current = Math.max(made.current ?? revision, revision);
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
    // Judged against the revision it was sent on, or a newer one an earlier name of this field made.
    const judged = on.of === null ? made.current : made.current === null ? on.of : Math.max(on.of, made.current);
    setKept({ next, reason: answered.reason, of: judged });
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
    draft: () => {
      if (readOnly || !choice.offered) return undefined;
      const on = sent.current;
      const draft = on.some((each) => each.next === newest.current) ? undefined : newest.current;
      const shown = held && held.of === revision ? held : null;
      const refused = keptNow.current;
      return draft || on.length > 0 || shown || refused ? { draft, sent: on, held: shown, kept: refused } : undefined;
    },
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
          waiting={waiting}
          readOnly={readOnly}
          onCommit={(text, takes) => onCommit(text, choice.choice, () => {}, takes)}
          errorLabel={t('severityError')}
          hint={hint}
          placeholder={placeholder}
          help={help}
          data-testid={testId}
        />
      </div>
    );
  }
  const replaced = said?.before;
  return (
    <div className="af-contents" ref={wrapRef}>
      <div className="af-text-property af-name-property" data-testid={`${testId}-row`}>
        <FieldLabel htmlFor={id} className="af-field-label-row" toggletip={help}>
          {label}
        </FieldLabel>
        <div className="af-name-field" ref={fieldRef}>
          <ChoiceField<string>
            key={asked.current}
            id={id}
            choiceLegend={t('nameLanguage')}
            options={options}
            value={value}
            draft={draft ?? kept?.next}
            onDraftChange={(next) => {
              typed();
              setDraft(next);
              // Changed, or put back by Escape, which needs the focus: the name
              // kept goes. Let go as the value changed without the focus, it stays.
              const focused = fieldRef.current?.contains(document.activeElement) ?? false;
              if (kept && (next !== undefined ? !sameName(next, kept.next) : focused)) setKept(null);
            }}
            error={live?.reason}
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
