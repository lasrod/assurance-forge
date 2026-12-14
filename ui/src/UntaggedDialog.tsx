// Edit ▸ Set language of untagged texts… (#1195, W92): the person chooses
// the language the case's texts with none are written in, sees how many it
// tags, and how many it must leave, before tagging them in one undo step.
// Nothing is chosen at first (LG8); the choices are those of `untagged.ts`.

import { useEffect, useState } from 'react';
import type { EditLanguages, UntaggedTexts } from './core/Core';
import { Button, Dialog, Field, HelpTip, PropertyGrid, PropertyRow, Select, languageName, type SelectItem } from './design';
import type { MessageKey } from './i18n/messages';
import { OTHER_LANGUAGE, askedLanguage, untaggedOffer } from './untagged';

/** The language's control, which has the focus as the dialog opens. */
const LANGUAGE_ID = 'af-untagged-language';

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
  const [typed, setTyped] = useState('');
  const [counted, setCounted] = useState<{ language: string; answer: UntaggedTexts } | null>(null);
  const [refusal, setRefusal] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const asked = askedLanguage(choice, typed);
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
  }, [asked, count]);
  const offer = ask ? untaggedOffer(ask.languages, ask.untagged.held) : { tags: [], other: false };
  const named = (tag: string) => languageName(tag, locale);
  const options: SelectItem<string>[] = offer.tags.map((tag) => ({ value: tag, label: named(tag), detail: tag, textValue: named(tag) }));
  if (offer.other) options.push({ label: t('untaggedOtherGroup'), options: [{ value: OTHER_LANGUAGE, label: t('untaggedOther') }] });
  const answer = counted && counted.language === asked ? counted.answer : null;
  // A tag typed that is no tag is said on its field; any other refusal on the language.
  const malformed = answer?.refusal === 'AF-EDIT-128';
  const typedError = choice === OTHER_LANGUAGE && malformed ? t('AF-EDIT-128') : refusal !== null && choice === OTHER_LANGUAGE ? refusal : null;
  const choiceError = refusal !== null && choice !== OTHER_LANGUAGE ? refusal : null;
  const ready = ask !== null && asked !== null && answer !== null && answer.refusal === null && answer.tagged > 0 && !busy;
  const done = () => {
    if (!ask || !ready || asked === null || answer === null) return;
    setBusy(true);
    void onDone(asked, answer.revision, answer.tagged).then((why) => {
      setBusy(false);
      setRefusal(why);
    });
  };
  return (
    <Dialog
      title={t('untaggedTitle')}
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
          <Button variant="primary" disabled={!ready} onClick={done} data-testid="untagged-confirm">
            {answer && answer.refusal === null && answer.tagged > 0 ? t('untaggedTag', { count: answer.tagged }) : t('untaggedTagNone')}
          </Button>
        </>
      )}
    >
      <form
        className="af-untagged"
        data-testid="untagged-dialog"
        onSubmit={(event) => {
          event.preventDefault();
          done();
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
            }}
          />
        </div>
        {choice === OTHER_LANGUAGE && (
          <Field
            label={t('untaggedTagField')}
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
            data-testid="untagged-tag"
          />
        )}
        <div role="status" aria-live="polite" data-testid="untagged-counts">
          {asked !== null && answer !== null && answer.refusal === null && (
            <PropertyGrid data-values="text">
              <PropertyRow label={t('untaggedLanguage')} value={`${named(asked)} · ${asked}`} />
              <PropertyRow label={t('untaggedToTag')} value={String(answer.tagged)} data-testid="untagged-to-tag" />
              <PropertyRow
                label={
                  <>
                    {t('untaggedLeft')}
                    <HelpTip label={t('untaggedLeftAbout')} text={t('untaggedLeftTip', { language: named(asked) })} />
                  </>
                }
                value={String(answer.left)}
                data-testid="untagged-left"
              />
            </PropertyGrid>
          )}
        </div>
        {/* Enter in the field tags. */}
        <button type="submit" hidden />
      </form>
    </Dialog>
  );
}
