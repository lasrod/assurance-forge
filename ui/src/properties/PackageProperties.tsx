// Element Properties with nothing selected (#1358, W102): the module, the
// contract module or the case whose diagram is open. Its kind; its name,
// read only, with Rename… as the Case Explorer offers it (W58, W73, W93);
// and its description in English and the case's second language, the
// fields a node's statement uses (LG2), each applied as one undo step. A
// package with no description shows the empty fields, ready to type. The
// case's description is SACM's alone: no GSN symbol draws it.

import type { EditLanguages, Package } from '../core/Core';
import { langOf } from '../shared/caseText';
import { Button, Section } from '../design';
import type { MessageKey } from '../i18n/messages';
import { packageKind } from '../i18n/packages';
import { FIELDS_OF, textNamed } from './keptDraft';
import { LabelledRow } from './LabelledRow';
import { TextInLanguages } from './LanguageFields';
import { applyShortcut } from '../shell/shortcuts';
import type { TextOutcome } from './textDraft';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** The package whose diagram is open, as Element Properties shows it with nothing selected. */
export interface PackageShown {
  /** Its row: a module, a contract module or the case's own package, with its `description`. */
  package: Package;
  /** The revision its description is of. */
  revision: number | null;
  /** A file open read-only (GF-1): the description is read, not written. */
  readOnly: boolean;
  /** Writes the description in `language`, one of the case's two (W102); `onMade` hears the revision an applied edit made. */
  onDescription: (text: string, language: string, onMade?: (revision: number) => void) => Promise<TextOutcome>;
  /** Rename… as the Case Explorer's row offers it; null where it is not offered. */
  onRename: (() => void) | null;
}

/** The kind the panel says: a module, a contract module or the case. */
export function shownKind(item: Package, t: T): string {
  if (item.theCase) return packageKind(item.kind, t);
  return t(item.kind === 'ArgumentPackageBinding' ? 'kindContract' : 'kindModule');
}

/** The Rename… item's words for the package, as its row in the Case Explorer says them. */
export function renameWords(item: Package): MessageKey {
  if (item.theCase) return 'renameCase';
  return item.kind === 'ArgumentPackageBinding' ? 'renameContractModule' : 'renameModule';
}

export function PackageProperties({ shown, languages, t }: { shown: PackageShown; languages: EditLanguages; t: T }) {
  const { package: item, revision, readOnly } = shown;
  const name = item.name?.trim() ?? '';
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
          <LabelledRow label={t('propertyName')} data-testid="package-name-row">
            <p className="af-text-value" data-testid="package-name" lang={langOf(item.nameLanguage)}>
              {name || item.id}
            </p>
            {shown.onRename && (
              <Button className="af-package-rename" onClick={shown.onRename} unavailable={readOnly} reason={readOnly ? t('AF-EDIT-126') : undefined} data-testid="package-rename">
                {t(renameWords(item))}
              </Button>
            )}
          </LabelledRow>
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
