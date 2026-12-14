// Edit ▸ Set language of untagged texts… (#1195, W92): the person chooses
// the language the case's texts with none are written in, sees how many it
// tags, and how many it must leave, before tagging them in one undo step.
// Nothing is chosen at first (LG8); the choices are those of `untagged.ts`.

import { useEffect, useState } from 'react';
import type { EditLanguages, UntaggedTexts } from './core/Core';
import { Button, Dialog, Field, HelpTip, PropertyGrid, PropertyRow, Select, languageCode, languageName, type SelectItem } from './design';
import type { MessageKey } from './i18n/messages';
import { OTHER_LANGUAGE, askedLanguage, checkTypedAtOnce, untaggedOffer, untaggedTagReason } from './untagged';

/** The language's control, which has the focus as the dialog opens. */
const LANGUAGE_ID = 'af-untagged-language';
/** The tag's field, which has the focus once "Other language" is chosen. */
const TAG_ID = 'af-untagged-tag';
/** How long a tag being typed rests before it is counted and checked. */
const TYPING_PAUSE_MS = 600;

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** What the dialog asks about: the case's languages and the count it was opened on. */
export interface UntaggedAsk {
  languages: EditLanguages;
  untagged: UntaggedTexts;
}

export function UntaggedDialog(props: {
  ask: UntaggedAsk | null;
  t: T;
  /** The interface's language, which the languages are named in. */
  locale: string;
  /** The core's count for a language asked; null when it did not answer. */
  count: (language: string) => Promise<UntaggedTexts | null>;
  onCancel: () => void;
  /** Tags them; answers why not, in words, or null when they were tagged. */
  onDone: (language: string, revision: number, count: number) => Promise<string | null>;
  /** Where the focus goes once it closes: where the command was chosen from (#1157). */
  returnFocus: () => HTMLElement | null;
}) {
  // A fresh body for each ask: nothing chosen when it opens (LG8).
  const key = props.ask ? `open|${props.ask.untagged.revision}` : 'closed';
  return <UntaggedDialogBody key={key} {...props} />;
}

function UntaggedDialogBody({
  ask,
  t,
  locale,
  count,
  onCancel,
  onDone,
  returnFocus,
}: {
  ask: UntaggedAsk | null;
  t: T;
  locale: string;
  count: (language: string) => Promise<UntaggedTexts | null>;
  onCancel: () => void;
  onDone: (language: string, revision: number, count: number) => Promise<string | null>;
  returnFocus: () => HTMLElement | null;
}) {
  const [choice, setChoice] = useState<string | null>(null);
  // The tag as typed, and as last checked: typing is checked once it rests.
  const [typed, setTyped] = useState('');
  const [checked, setChecked] = useState('');
  const [counted, setCounted] = useState<{ language: string; answer: UntaggedTexts } | null>(null);
  const [refusal, setRefusal] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [focusTag, setFocusTag] = useState(false);
  // Counted again after a refusal: the case may have moved on since the count.
  const [recount, setRecount] = useState(0);
  const other = choice === OTHER_LANGUAGE;
  const asked = askedLanguage(choice, other ? checked : '');
  const resting = !other || checked === typed;
  useEffect(() => {
    if (resting) return;
    if (checkTypedAtOnce(typed)) {
      setChecked(typed);
      return;
    }
    const timer = setTimeout(() => setChecked(typed), TYPING_PAUSE_MS);
    return () => clearTimeout(timer);
  }, [resting, typed]);
  useEffect(() => {
    if (asked === null) return;
    let live = true;
    void count(asked).then(
      (answer) => {
        if (live && answer) setCounted({ language: asked, answer });
      },
      () => undefined,
    );
    return () => {
      live = false;
    };
  }, [asked, count, recount]);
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
  const offer = ask ? untaggedOffer(ask.languages, ask.untagged.held) : { tags: [], other: false };
  const named = (tag: string) => languageName(tag, locale);
  const options: SelectItem<string>[] = offer.tags.map((tag) => ({ value: tag, label: named(tag), detail: languageCode(tag), textValue: named(tag) }));
  // Its own group, ruled off from the languages: one option needs no heading.
  if (offer.other) options.push({ options: [{ value: OTHER_LANGUAGE, label: t('untaggedOther') }] });
  const answer = resting && counted && counted.language === asked ? counted.answer : null;
  const counts = answer !== null && answer.refusal === null ? answer : null;
  // A tag that is none is said on its field, once typing rests; any other refusal on the language.
  const malformed = answer?.refusal === 'AF-EDIT-128';
  const typedError = other && malformed ? t('untaggedTagBad') : other ? refusal : null;
  const choiceError = !other ? refusal : null;
  const why = untaggedTagReason(choice, asked, answer);
  const reason = why === null ? null : why === 'untaggedNothingIn' ? t(why, { language: asked !== null ? named(asked) : '' }) : t(why);
  // What a screen reader hears: one sentence once the count is in, or what is wrong.
  const said = busy ? '' : (refusal ?? (malformed ? t('untaggedTagBad') : counts && asked !== null ? t('untaggedSaid', { count: counts.tagged, language: named(asked), left: counts.left }) : ''));
  const done = () => {
    if (!ask || why !== null || busy || asked === null || counts === null) return;
    setBusy(true);
    void onDone(asked, counts.revision, counts.tagged).then((refused) => {
      setBusy(false);
      setRefusal(refused);
      if (refused !== null) setRecount((n) => n + 1);
    });
  };
  const notCounted = t('untaggedNotCounted');
  return (
    <Dialog
      title={t('untaggedTitle')}
      titleTip={<HelpTip label={t('untaggedAbout')} text={t('untaggedTip')} data-testid="untagged-tip" />}
      open={ask !== null}
      // The language is the first thing asked: it starts there.
      initialFocus={LANGUAGE_ID}
      returnFocus={returnFocus}
      onOpenChange={(next) => {
        if (!next) onCancel();
      }}
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button variant="primary" unavailable={why !== null} reason={reason ?? undefined} loading={busy} onClick={done} data-testid="untagged-confirm">
            {counts && counts.tagged > 0 ? t('untaggedTag', { count: counts.tagged }) : t('untaggedTagNone')}
          </Button>
        </>
      )}
    >
      <form
        className="af-untagged"
        data-testid="untagged-dialog"
        onSubmit={(event) => {
          event.preventDefault();
          // Enter in the tag's field checks a tag still being typed first.
          if (!resting) setChecked(typed);
          else done();
        }}
      >
        <div data-testid="untagged-language">
          <Select
            id={LANGUAGE_ID}
            label={t('untaggedLanguage')}
            options={options}
            value={choice}
            placeholder={t('untaggedChoose')}
            error={choiceError ?? undefined}
            errorLabel={t('severityError')}
            onChange={(value) => {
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
            toggletip={<HelpTip label={t('untaggedTagAbout')} text={t('untaggedTagTip')} data-testid="untagged-tag-tip" />}
            status={counts && asked !== null ? named(asked) : undefined}
            value={typed}
            error={typedError ?? undefined}
            errorLabel={t('severityError')}
            autoComplete="off"
            spellCheck={false}
            className="af-untagged-tag"
            onChange={(event) => {
              setTyped(event.target.value);
              setRefusal(null);
            }}
            onBlur={() => setChecked(typed)}
            data-testid="untagged-tag"
          />
        )}
        {/* Always there, so nothing moves as the count comes; a dash until it does. */}
        <PropertyGrid data-testid="untagged-counts">
          <PropertyRow label={t('untaggedWithout')} value={ask ? String((counts ?? ask.untagged).texts) : null} data-testid="untagged-without" />
          <PropertyRow label={t('untaggedToTag')} value={counts ? String(counts.tagged) : null} missingLabel={notCounted} data-testid="untagged-to-tag" />
          <PropertyRow
            label={
              <>
                {t('untaggedLeft')}
                <HelpTip label={t('untaggedLeftAbout')} text={asked !== null ? t('untaggedLeftTip', { language: named(asked) }) : t('untaggedLeftTipAny')} />
              </>
            }
            value={counts ? String(counts.left) : null}
            missingLabel={notCounted}
            data-testid="untagged-left"
          />
        </PropertyGrid>
        <p role="status" className="af-visually-hidden" data-testid="untagged-said">
          {said}
        </p>
        {/* Enter in the field tags. */}
        <button type="submit" hidden />
      </form>
    </Dialog>
  );
}
