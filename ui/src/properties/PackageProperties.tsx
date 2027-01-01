// Element Properties with nothing selected (#1358, W102): the module, the
// contract module or the case whose diagram is open. Its kind; its name, a
// field as an element's (#2016): the case's with its language (W93, LG6), a
// module's or a contract module's in none (W58, W73); and its description in English and the case's second language, the
// fields a node's statement uses (LG2), each applied as one undo step. A
// package with no description shows the empty fields, ready to type. The
// case's description is SACM's alone: no GSN symbol draws it.

import type { EditLanguages, Package } from '../core/Core';
import { Section } from '../design';
import type { MessageKey } from '../i18n/messages';
import { packageKind } from '../i18n/packages';
import { FIELDS_OF, textNamed } from './keptDraft';
import { LabelledRow } from './LabelledRow';
import { NameInLanguages, TextInLanguages } from './LanguageFields';
import { TextProperty } from './TextProperty';
import { applyShortcut } from '../shell/shortcuts';
import type { TextOutcome } from './textDraft';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** The package whose diagram is open, as Element Properties shows it with nothing selected. */
export interface PackageShown {
  /** Its row: a module, a contract module or the case's own package, with its `description`. */
  package: Package;
  /** The revision its description is of. */
  revision: number | null;
  /** A file open read-only (GF-1): the texts are read, not written. */
  readOnly: boolean;
  /** Writes the description in `language`, one of the case's two (W102); `onMade` hears the revision an applied edit made. */
  onDescription: (text: string, language: string, onMade?: (revision: number) => void) => Promise<TextOutcome>;
  /** Writes the name: the case's in `language`; a module's keeps the language it has. */
  onName: (text: string, language: string, onMade: (revision: number) => void) => Promise<TextOutcome>;
  /** Takes back the edit that made `revision`. */
  onUndo: (revision: number) => unknown;
}

/** The kind the panel says: a module, a contract module or the case. */
export function shownKind(item: Package, t: T): string {
  if (item.theCase) return packageKind(item.kind, t);
  return t(item.kind === 'ArgumentPackageBinding' ? 'kindContract' : 'kindModule');
}

export function PackageProperties({ shown, languages, t }: { shown: PackageShown; languages: EditLanguages; t: T }) {
  const { package: item, revision, readOnly } = shown;
  const name = {
    label: t('propertyName'),
    what: textNamed('name'),
    hint: t('fieldHint'),
    // With none, the case's rows show its id.
    placeholder: item.id,
    readOnly,
    'data-testid': 'package-name',
  };
  return (
    <div data-testid="package-properties">
      <Section title={t('sectionShown')}>
        {/* Keyed by the package, so a draft never moves to another one. */}
        <div className="af-text-properties" key={item.id} {...{ [FIELDS_OF]: item.id }}>
          <LabelledRow label={t('propertyType')}>
            <p className="af-text-value" data-testid="package-type">
              {shownKind(item, t)}
            </p>
          </LabelledRow>
          {item.theCase ? (
            <NameInLanguages {...name} holds={item.id} name={item.name} nameLanguage={item.nameLanguage} languages={languages} t={t} revision={revision} onCommit={shown.onName} onUndo={shown.onUndo} />
          ) : (
            <TextProperty {...name} value={item.name ?? ''} of={revision} lang={item.nameLanguage} onCommit={(text, _takes, onMade) => shown.onName(text, languages.english, onMade)} />
          )}
          <TextInLanguages
            label={t('propertyStatement')}
            texts={item.description ?? undefined}
            languages={languages}
            t={t}
            of={revision}
            what={textNamed('description')}
            onCommit={(text, language, onMade) => shown.onDescription(text, language, onMade)}
            hint={t('statementHint', { apply: applyShortcut() })}
            multiline
            readOnly={readOnly}
            data-testid="package-description"
          />
        </div>
      </Section>
    </div>
  );
}
