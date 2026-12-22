// File ▸ Add a second language…, or Second language… once the case has one
// (#1322, decided 15 December 2026, option B): the person chooses the
// language the case is written in besides English, for the session. English
// is shown as the first, read only; the second is one of ten common
// languages, another typed as a tag, or, once there is one to take back,
// None (English only). A tag is checked as Set language of untagged texts…
// checks one. The action is named for the choice. A file that holds another
// second language refuses it, said on the language with how many texts hold
// that one. Nothing is stored in the file until a text is written in the
// language chosen (LG4).

import { useEffect, useRef, useState } from 'react';
import type { EditLanguages } from '../core/Core';
import { Button, Dialog, Field, HelpTip, ReadOnlyField, Select, languageCode, languageName, type SelectItem } from '../design';
import { DialogForm } from '../shared/DialogForm';
import type { MessageKey } from '../i18n/messages';
import { ENGLISH_ALONE, OTHER_LANGUAGE, askedSecond, initialChoice, offeredLanguages, unchanged, type SecondRefusal } from './secondLanguage';
import { checkTypedAtOnce } from './untagged';

/** The language's control, which has the focus as the dialog opens. */
const LANGUAGE_ID = 'af-second-language';
/** The tag's field, which has the focus once "Other language" is chosen. */
const TAG_ID = 'af-second-language-tag';
/** How long a tag being typed rests before it is checked. */
const TYPING_PAUSE_MS = 600;

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

export interface SecondLanguageProps {
  /** The case's languages as the dialog opens; null while it is closed. */
  ask: EditLanguages | null;
  t: T;
  /** The interface's language, which the languages are named in. */
  locale: string;
  onCancel: () => void;
  /** Chooses `language`, null for English alone; answers why not, or null when it was chosen. */
  onDone: (language: string | null) => Promise<SecondRefusal | null>;
  /** Where the focus goes once a choice has closed it, as the new language's field: null for where it was. */
  focusAfter?: () => HTMLElement | null;
}

export function SecondLanguageDialog(props: SecondLanguageProps) {
  // A fresh body for each ask: it opens on the case's languages as they are.
  const [opened, setOpened] = useState(0);
  const open = props.ask !== null;
  const [was, setWas] = useState(open);
  if (open !== was) {
    setWas(open);
    if (open) setOpened((n) => n + 1);
  }
  return <SecondLanguageBody key={opened} {...props} />;
}

function SecondLanguageBody({ ask, t, locale, onCancel, onDone, focusAfter }: SecondLanguageProps) {
  const [choice, setChoice] = useState(() => initialChoice(ask));
  // Kept as it opened, so nothing in it changes as it closes.
  const [adding] = useState(() => ask?.second === null);
  // A second language the offer does not hold opens as Other language, typed.
  const offered = offeredLanguages(ask);
  const [typed, setTyped] = useState('');
  const [checked, setChecked] = useState('');
  const [refusal, setRefusal] = useState<SecondRefusal | null>(null);
  const [busy, setBusy] = useState(false);
  const [focusTag, setFocusTag] = useState(false);
  const chosen = useRef(false);
  const action = useRef<HTMLButtonElement>(null);
  const other = choice === OTHER_LANGUAGE;
  const resting = !other || checked === typed;
  const asked = askedSecond(choice, other ? checked : '');
  useEffect(() => {
    if (resting) return;
    if (checkTypedAtOnce(typed)) {
      setChecked(typed);
      return;
    }
    const timer = setTimeout(() => setChecked(typed), TYPING_PAUSE_MS);
    return () => clearTimeout(timer);
  }, [resting, typed]);
  // The Select gives the focus back to itself as it closes: the tag's field
  // takes it after that, so the field that came is where the person types.
  useEffect(() => {
    if (!focusTag) return;
    const timer = setTimeout(() => {
      document.getElementById(TAG_ID)?.focus();
      setFocusTag(false);
    }, 0);
    return () => clearTimeout(timer);
  }, [focusTag]);
  const named = (tag: string) => languageName(tag, locale);
  const options: SelectItem<string>[] = [
    // English alone is what a case with no second language is already.
    ...(adding ? [] : [{ value: ENGLISH_ALONE, label: t('secondLanguageNone'), textValue: t('secondLanguageNone') }]),
    { options: offered.map((tag) => ({ value: tag, label: named(tag), detail: languageCode(tag), textValue: named(tag) })) },
    // Its own group, ruled off from the languages: one option needs no heading.
    { options: [{ value: OTHER_LANGUAGE, label: t('untaggedOther') }] },
  ];
  // A shape no tag has is said on the field at once; whether it is a
  // language is the core's to say (AF-EDIT-128), as it is chosen.
  const shapeBad = other && checked.trim() !== '' && checkTypedAtOnce(checked);
  const refusedText = refusal === null ? null : refusalWords(refusal, t, named);
  // A refusal is said where the language was given: the tag's field, or the choice.
  const typedError = other ? (shapeBad ? t('untaggedTagBad') : refusedText) : null;
  const choiceError = other ? null : refusedText;
  // Why the action cannot be pressed: nothing chosen or no tag typed yet, one being typed, the
  // choice refused, or it is the one there is, which would change nothing.
  const reason =
    asked === undefined
      ? t(choice === null ? 'untaggedChoose' : 'untaggedTagReason')
      : !resting
        ? t('patternChecking')
        : shapeBad
          ? t('untaggedTagBad')
          : refusal !== null
            ? (refusedText ?? '')
            : unchanged(ask, asked)
              ? t('secondLanguageSame')
              : null;
  // A tag still being typed, or not one, is not named on the action.
  const label = asked === null ? t('secondLanguageUseNone') : asked === undefined || !resting || shapeBad ? t('secondLanguageUseTyped') : t('secondLanguageUse', { language: named(asked) });
  const done = () => {
    if (ask === null || reason !== null || busy || asked === undefined) return;
    setBusy(true);
    void onDone(asked).then(
      (refused) => {
        setBusy(false);
        chosen.current = refused === null;
        setRefusal(refused);
      },
      // The core could not be asked: nothing was chosen, and it may be tried again.
      () => setBusy(false),
    );
  };
  return (
    <Dialog
      title={t(adding ? 'secondLanguageAddTitle' : 'secondLanguageTitle')}
      description={t('secondLanguageDescription')}
      toggletip={<HelpTip label={t('secondLanguageAbout')} text={t(adding ? 'secondLanguageAddTip' : 'secondLanguageTip')} data-testid="second-language-tip" />}
      open={ask !== null}
      // The language is the one thing asked: it starts there.
      initialFocus={LANGUAGE_ID}
      // Chosen, to the new language's field where there is one (#1322).
      focusAfter={() => (chosen.current ? (focusAfter?.() ?? null) : null)}
      onOpenChange={(next) => {
        if (!next) onCancel();
      }}
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button ref={action} variant="primary" unavailable={reason !== null} reason={reason ?? undefined} loading={busy} onClick={done} data-testid="second-language-confirm">
            {label}
          </Button>
        </>
      )}
    >
      <DialogForm
        action={action}
        missing={reason !== null && typedError === null}
        className="af-second-language"
        data-testid="second-language-dialog"
        // Enter in the tag's field checks a tag still being typed first.
        onDone={() => (resting ? done() : setChecked(typed))}
      >
        <ReadOnlyField label={t('secondLanguageFirst')} data-testid="second-language-first">
          {ask ? named(ask.english) : null}
        </ReadOnlyField>
        <div data-testid="second-language-choice">
          <Select
            id={LANGUAGE_ID}
            label={t('secondLanguageField')}
            options={options}
            value={choice}
            placeholder={t('untaggedChoose')}
            error={choiceError ?? undefined}
            errorLabel={t('severityError')}
            onChange={(value) => {
              if (value === null) return;
              setChoice(value);
              setRefusal(null);
              if (value === OTHER_LANGUAGE) setFocusTag(true);
            }}
          />
        </div>
        {other && (
          <Field
            id={TAG_ID}
            label={t('untaggedTagField')}
            toggletip={<HelpTip label={t('untaggedTagAbout')} text={t('untaggedTagTip')} data-testid="second-language-tag-tip" />}
            value={typed}
            error={typedError ?? undefined}
            errorLabel={t('severityError')}
            autoComplete="off"
            spellCheck={false}
            onChange={(event) => {
              setTyped(event.target.value);
              setRefusal(null);
            }}
            onBlur={() => setChecked(typed)}
            mono
            data-testid="second-language-tag"
          />
        )}
      </DialogForm>
    </Dialog>
  );
}

/** A refusal in words: the language the file holds and how many texts hold it (AF-EDIT-132), English (AF-EDIT-133), or the code's own words. */
export function refusalWords(refusal: SecondRefusal, t: T, named: (tag: string) => string): string {
  const [language, count] = refusal.arguments;
  if (refusal.code === 'AF-EDIT-132' && language !== undefined && count !== undefined) return t('secondLanguageHeld', { language: named(language), count: Number(count) });
  if (refusal.code === 'AF-EDIT-133') return t('secondLanguageEnglish');
  if (refusal.code === 'AF-EDIT-128') return t('untaggedTagBad');
  return /^AF-/.test(refusal.code) ? t(refusal.code as MessageKey) : refusal.code;
}
