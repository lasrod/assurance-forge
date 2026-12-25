// Add term… of the Glossary tab (milestone 3, step 1, G2): drawn by the
// application and not in the tab, which is made anew when the window's width
// puts it in another dock, and would take what is typed here along (#1243).

import { useEffect, useRef, useState } from 'react';
import type { EditLanguages, GlossaryCategory, GlossaryPackage } from '../core/Core';
import { Button, Dialog, Field, HelpTip, ListBox, languageName } from '../design';
import { LabelledRow } from '../properties/LabelledRow';
import { DialogForm } from '../shared/DialogForm';
import type { MessageKey } from '../i18n/messages';
import { primary } from '../languages/languages';
import { switched, tagOf, type LanguageSide } from '../languages/languageView';
import { caseText } from '../shared/caseText';
import { useRefusalFocus } from '../shared/refusalFocus';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/**
 * Why a term cannot be added yet, as a message key; null when it can: its
 * text not given, then the package not chosen where one is asked for, then
 * the glossary being checked (RS10).
 */
export function addTermMissing(text: string, unchosen: boolean, checking: boolean): MessageKey | null {
  if (text.trim() === '') return 'glossaryTextMissing';
  if (unchosen) return 'glossaryPackageMissing';
  return checking ? 'checking' : null;
}

/**
 * Asks for a new term and its definition, and the glossary it goes in when
 * the file has several, the one selected chosen already (L1, #1602). The definition is in the
 * language the language switch is on, which its label names in a case of two
 * (#1454); it may be left for later. A refusal is shown on the field,
 * which takes the focus, and the dialog stays. A file with no glossary gets one, said once the
 * term is added.
 */
export function AddTermDialog({
  open,
  t,
  place,
  ask,
  category,
  checking,
  languages,
  side,
  onCancel,
  onAdd,
}: {
  open: boolean;
  t: T;
  place: GlossaryPackage | null;
  /** The glossaries to choose from, or null when there is no question. */
  ask: GlossaryPackage[] | null;
  /** The category selected, which the term goes in too when it goes in its glossary (#1657). */
  category: (GlossaryCategory & { packageId: string }) | null;
  /** The glossary is being checked: the packages offered may be an older revision's, so nothing is added from them (RS10). */
  checking: boolean;
  /** The case's two languages, and the one the definition is written in. */
  languages: EditLanguages;
  side: LanguageSide;
  onCancel: () => void;
  /** Adds it; answers why it was not added, in words, or null. */
  onAdd: (packageId: string | null, text: string, definition: string, language: string) => Promise<string | null>;
}) {
  const [text, setText] = useState('');
  const [definition, setDefinition] = useState('');
  const [picked, setPicked] = useState<string | null>(null);
  const [refusal, setRefusal] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  // Each opening is a new form: an answer to one closed before it came is not this one's.
  const opening = useRef(0);
  useEffect(() => {
    if (!open) return;
    opening.current += 1;
    setText('');
    setDefinition('');
    setPicked(null);
    setRefusal(null);
    setBusy(false);
  }, [open]);
  const written = tagOf(side, languages);
  const packageId = picked ?? place?.id ?? null;
  const missing = addTermMissing(text, ask !== null && packageId === null, checking);
  const { field, action } = useRefusalFocus(busy, refusal);
  const add = () => {
    if (missing !== null || busy) return;
    setBusy(true);
    const asked = opening.current;
    void onAdd(packageId, text, definition, written).then((why) => {
      if (asked !== opening.current) return;
      setBusy(false);
      setRefusal(why);
    });
  };
  return (
    <Dialog
      title={t('glossaryAddTermTitle')}
      open={open}
      onOpenChange={(next) => {
        if (!next) onCancel();
      }}
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button
            ref={action}
            variant="primary"
            unavailable={missing !== null}
            reason={missing !== null ? t(missing) : undefined}
            loading={busy}
            onClick={add}
            data-testid="add-term-confirm"
          >
            {t('glossaryAddTerm')}
          </Button>
        </>
      )}
    >
      <DialogForm action={action} missing={missing !== null} className="af-glossary-add" onDone={add}>
        <Field
          ref={field}
          label={t('glossaryText')}
          toggletip={<HelpTip label={t('glossaryTextAbout')} text={t('glossaryTextHint')} data-testid="add-term-text-tip" />}
          error={refusal ?? undefined}
          errorLabel={t('severityError')}
          value={text}
          required
          autoFocus
          autoComplete="off"
          onChange={(event) => {
            setText(event.target.value);
            setRefusal(null);
          }}
          data-testid="add-term-text"
        />
        <Field
          multiline
          rows={3}
          label={switched(languages) ? `${t('glossaryDefinition')} · ${primary(written).toUpperCase()}` : t('glossaryDefinition')}
          aria-label={switched(languages) ? `${t('glossaryDefinition')} · ${languageName(written, languages.interface)}` : undefined}
          lang={written}
          value={definition}
          onChange={(event) => setDefinition(event.target.value)}
          data-testid="add-term-definition"
        />
        {ask && (
          <div className="af-glossary-add-package">
            {/* The list's label, seen: its name is the ListBox's own (DG2). */}
            <span className="datum-field-label" aria-hidden>
              {t('glossaryPackage')}
            </span>
            <ListBox
              label={t('glossaryPackage')}
              items={ask.map((entry) => ({ value: entry.id, label: entry.name !== null ? caseText(entry.name, entry.nameLanguage) : t('glossaryPackageUnnamed') }))}
              value={packageId}
              onChange={setPicked}
            />
          </div>
        )}
        {category && (
          <LabelledRow label={t('glossaryCategory')}>
            <p className="af-text-value" data-testid="add-term-category">
              {category.packageId !== packageId ? t('glossaryNoCategory') : category.name !== null ? caseText(category.name, category.nameLanguage) : category.id}
            </p>
          </LabelledRow>
        )}
      </DialogForm>
    </Dialog>
  );
}
