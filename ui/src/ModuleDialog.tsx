// The name of a module (W57, W58): asked for when one is added from the Case
// Explorer, and when one is renamed. Without a name its button is unavailable
// and says so (UT4). A refusal is shown on the field, which takes the focus,
// and the dialog stays.

import { useEffect, useRef, useState, type ReactNode } from 'react';
import { quoting, slot } from './caseText';
import type { Package } from './core/Core';
import { Button, Dialog, Field } from './design';
import type { MessageKey } from './i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/**
 * What the dialog asks for: a new module's name, beside `beside` or inside
 * the argument package `inside` (MX21 a), or another for the module, or the
 * contract module (W73), `id`.
 */
export type ModuleAsk =
  | { mode: 'add'; beside: string | null; inside?: { id: string; name: string | null; language: string | null | undefined }; name: string }
  | { mode: 'rename'; id: string; name: string; contract?: boolean };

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

/** The dialog's title: a new module, one inside a module (MX21 a), or a module or contract module renamed. The name it quotes is in its language (#1190); an id in its place is no case text. */
export function moduleDialogTitle(ask: ModuleAsk | null, t: T): ReactNode {
  if (ask?.mode === 'rename') return t(ask.contract ? 'contractModuleRenameTitle' : 'moduleRenameTitle');
  if (ask?.inside) {
    const { id, name, language } = ask.inside;
    return name === null ? t('moduleAddInsideTitle', { name: id }) : quoting(t('moduleAddInsideTitle', { name: slot(0) }), [{ text: name, language }]);
  }
  return t('moduleAddTitle');
}

export function ModuleDialog(props: {
  ask: ModuleAsk | null;
  t: T;
  onCancel: () => void;
  /** Adds or renames it; answers why it was not, in words, or null. */
  onDone: (ask: ModuleAsk, name: string) => Promise<string | null>;
}) {
  // A fresh body for each ask, so the name is there when the field takes the
  // focus and selects it: typing replaces it.
  const { ask } = props;
  const key = ask ? `${ask.mode}|${ask.mode === 'add' ? `${ask.beside ?? ''}|${ask.inside?.id ?? ''}` : ask.id}|${ask.name}` : 'closed';
  return <ModuleDialogBody key={key} {...props} />;
}

function ModuleDialogBody({
  ask,
  t,
  onCancel,
  onDone,
}: {
  ask: ModuleAsk | null;
  t: T;
  onCancel: () => void;
  onDone: (ask: ModuleAsk, name: string) => Promise<string | null>;
}) {
  const [name, setName] = useState(ask?.name ?? '');
  const [refusal, setRefusal] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const field = useRef<HTMLInputElement>(null);
  // A refusal is the field's error: said as the field takes the focus, as a finding's is (#991).
  useEffect(() => {
    if (!busy && refusal !== null) field.current?.focus();
  }, [busy, refusal]);
  const named = name.trim() !== '';
  const done = () => {
    if (!ask || !named || busy) return;
    setBusy(true);
    void onDone(ask, name).then((why) => {
      setBusy(false);
      setRefusal(why);
    });
  };
  const adding = ask?.mode !== 'rename';
  return (
    <Dialog
      title={moduleDialogTitle(ask, t)}
      open={ask !== null}
      onOpenChange={(next) => {
        if (!next) onCancel();
      }}
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button variant="primary" unavailable={!named} reason={t('nameMissing')} loading={busy} onClick={done} data-testid="module-confirm">
            {t(adding ? 'moduleAdd' : 'moduleRename')}
          </Button>
        </>
      )}
    >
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
