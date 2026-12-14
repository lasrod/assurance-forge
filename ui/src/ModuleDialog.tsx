// The name of a module (W57, W58): asked for when one is added from the Case
// Explorer, and when one is renamed; and the case's own (W93), which is the
// case's text, so its language is chosen before it as any name's is (LG6).
// Without a name its button is unavailable
// and says so (UT4). A refusal is shown on the field, which takes the focus,
// and the dialog stays.

import { useState, type ReactNode } from 'react';
import { quoting, slot } from './caseText';
import type { EditLanguages, Package } from './core/Core';
import { Button, Dialog, Field, SegmentedControl } from './design';
import type { MessageKey } from './i18n/messages';
import { nameOptions } from './LanguageFields';
import { ENGLISH_ONLY, nameChoice } from './languages';
import { useRefusalFocus } from './refusalFocus';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/**
 * What the dialog asks for: a new module's name, beside `beside` or inside
 * the argument package `inside` (MX21 a), or another for the module, or the
 * contract module (W73), `id`; or another for the case, whose package is
 * `id`, held in `language` (W93).
 */
export type ModuleAsk =
  | { mode: 'add'; beside: string | null; inside?: { id: string; name: string | null; language: string | null | undefined }; name: string }
  | { mode: 'rename'; id: string; name: string; contract?: boolean }
  | { mode: 'case'; id: string; name: string; language: string | null | undefined };

/** The packages MX5 counts as modules: argument packages and their interfaces. */
export function isModule(item: Package): boolean {
  return item.kind === 'ArgumentPackage' || item.kind === 'ArgumentPackageInterface';
}

/**
 * A new module's or contract module's name: `base`, or `base 2`, `base 3`…
 * when a module or contract module has it as its name or its id (W57 and
 * W71 refuse one alike, AF-EDIT-059).
 */
export function freshModuleName(base: string, packages: readonly Package[]): string {
  const named = (item: Package) => isModule(item) || item.kind === 'ArgumentPackageBinding';
  const taken = new Set(packages.filter(named).flatMap((item) => [item.id, item.name?.trim() ?? '']));
  if (!taken.has(base)) return base;
  let n = 2;
  while (taken.has(`${base} ${n}`)) n += 1;
  return `${base} ${n}`;
}

/** The dialog's title: a new module, one inside a module (MX21 a), or a module, a contract module or the case renamed. The name it quotes is in its language (#1190); an id in its place is no case text. */
export function moduleDialogTitle(ask: ModuleAsk | null, t: T): ReactNode {
  if (ask?.mode === 'rename') return t(ask.contract ? 'contractModuleRenameTitle' : 'moduleRenameTitle');
  if (ask?.mode === 'case') return t('caseRenameTitle');
  if (ask?.inside) {
    const { id, name, language } = ask.inside;
    return name === null ? t('moduleAddInsideTitle', { name: id }) : quoting(t('moduleAddInsideTitle', { name: slot(0) }), [{ text: name, language }]);
  }
  return t('moduleAddTitle');
}

interface ModuleDialogProps {
  ask: ModuleAsk | null;
  t: T;
  /** The case's languages, for the case's own name (LG6); null until the core says. */
  languages?: EditLanguages | null;
  onCancel: () => void;
  /** Adds or renames it, the case in `language`; answers why it was not, in words, or null. */
  onDone: (ask: ModuleAsk, name: string, language: string) => Promise<string | null>;
  /** Where the focus goes once it closes: the row whose menu it was chosen from (#1242). */
  returnFocus?: () => HTMLElement | null;
}

export function ModuleDialog(props: ModuleDialogProps) {
  // A fresh body for each ask, so the name is there when the field takes the
  // focus and selects it: typing replaces it.
  const { ask } = props;
  const key = ask ? `${ask.mode}|${ask.mode === 'add' ? `${ask.beside ?? ''}|${ask.inside?.id ?? ''}` : ask.id}|${ask.name}` : 'closed';
  return <ModuleDialogBody key={key} {...props} />;
}

function ModuleDialogBody({ ask, t, languages, onCancel, onDone, returnFocus }: ModuleDialogProps) {
  const [name, setName] = useState(ask?.name ?? '');
  const spoken = languages ?? ENGLISH_ONLY;
  const choice = ask?.mode === 'case' ? nameChoice(ask.name, ask.language, spoken) : null;
  const [chosen, setChosen] = useState<string | null>(null);
  const language = chosen ?? choice?.choice ?? '';
  const [refusal, setRefusal] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const { field, action } = useRefusalFocus(busy, refusal);
  const named = name.trim() !== '';
  const done = () => {
    if (!ask || !named || busy) return;
    setBusy(true);
    void onDone(ask, name, language).then((why) => {
      setBusy(false);
      setRefusal(why);
    });
  };
  const adding = ask === null || ask.mode === 'add';
  return (
    <Dialog
      title={moduleDialogTitle(ask, t)}
      open={ask !== null}
      returnFocus={returnFocus}
      onOpenChange={(next) => {
        if (!next) onCancel();
      }}
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button ref={action} variant="primary" unavailable={!named} reason={t('nameMissing')} loading={busy} onClick={done} data-testid="module-confirm">
            {t(adding ? 'moduleAdd' : 'moduleRename')}
          </Button>
        </>
      )}
    >
      {choice?.offered && (
        <SegmentedControl<string>
          legend={t('nameLanguage')}
          showLegend
          name="module-name-language"
          options={nameOptions(choice.options, spoken.interface, t)}
          value={language}
          onChange={(next) => {
            setChosen(next);
            setRefusal(null);
          }}
        />
      )}
      <form
        onSubmit={(event) => {
          event.preventDefault();
          done();
        }}
      >
        <Field
          ref={field}
          label={t('moduleName')}
          error={refusal ?? undefined}
          errorLabel={t('severityError')}
          value={name}
          lang={choice?.offered ? language : undefined}
          required
          autoFocus
          autoComplete="off"
          onChange={(event) => {
            setName(event.target.value);
            setRefusal(null);
          }}
          onFocus={(event) => event.target.select()}
          data-testid="module-name"
        />
        {/* Enter in the field confirms. */}
        <button type="submit" hidden />
      </form>
    </Dialog>
  );
}
