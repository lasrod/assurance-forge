// A new contract module (W71): its name, and the modules it relates, two or
// more, each through its interface. A module that cannot take part, and
// Create while it cannot make one, are unavailable and say why on hover,
// focus and click (UT4). A refusal of the core is said in the dialog, and
// the dialog stays.

import { useState } from 'react';
import { refusalText } from './addMenu';
import type { ContractParticipant } from './core/Core';
import { Button, Checkbox, Dialog, Field } from './design';
import type { MessageKey } from './i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** What the dialog asks: a new contract module's name, offered, and the modules it may relate. */
export interface ContractModuleAsk {
  name: string;
  modules: readonly ContractParticipant[];
}

/**
 * Why Create cannot be chosen: AF-EDIT-058 for a blank name, AF-EDIT-084
 * for fewer than two modules chosen; null when it can (W71).
 */
export function createRefusal(name: string, chosen: readonly string[]): string | null {
  if (name.trim() === '') return 'AF-EDIT-058';
  if (new Set(chosen).size < 2) return 'AF-EDIT-084';
  return null;
}

/** The chosen modules' identifiers, in the order the dialog lists them, for the status line. */
export function chosenNames(modules: readonly ContractParticipant[], chosen: readonly string[]): string {
  return modules
    .filter((module) => chosen.includes(module.id))
    .map((module) => module.identifier)
    .join(', ');
}

export function ContractModuleDialog(props: {
  ask: ContractModuleAsk | null;
  t: T;
  onCancel: () => void;
  /** Makes it; answers why it was not, in words, or null. */
  onDone: (name: string, chosen: string[]) => Promise<string | null>;
  /** Where the focus goes once it closes: the row whose menu it was chosen from (#1242). */
  returnFocus?: () => HTMLElement | null;
}) {
  // A fresh body for each ask, so the name is there when the field takes the
  // focus and selects it.
  const key = props.ask ? `${props.ask.name}|${props.ask.modules.map((module) => module.id).join(',')}` : 'closed';
  return <ContractModuleDialogBody key={key} {...props} />;
}

function ContractModuleDialogBody({
  ask,
  t,
  onCancel,
  onDone,
  returnFocus,
}: {
  ask: ContractModuleAsk | null;
  t: T;
  onCancel: () => void;
  onDone: (name: string, chosen: string[]) => Promise<string | null>;
  returnFocus?: () => HTMLElement | null;
}) {
  const [name, setName] = useState(ask?.name ?? '');
  const [chosen, setChosen] = useState<string[]>([]);
  // A refusal of the core, or why Enter made nothing: cleared by the next
  // change.
  const [said, setSaid] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const refused = createRefusal(name, chosen);
  const reason = (code: string) => refusalText(code, null, t);
  const done = () => {
    if (!ask || busy) return;
    if (refused) {
      setSaid(reason(refused));
      return;
    }
    setBusy(true);
    void onDone(name, chosen).then((why) => {
      setBusy(false);
      setSaid(why);
    });
  };
  const toggle = (id: string, on: boolean) => {
    setChosen((now) => (on ? [...now.filter((each) => each !== id), id] : now.filter((each) => each !== id)));
    setSaid(null);
  };
  return (
    <Dialog
      title={t('contractModuleAddTitle')}
      open={ask !== null}
      returnFocus={returnFocus}
      onOpenChange={(next) => {
        if (!next) onCancel();
      }}
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button
            variant="primary"
            unavailable={refused !== null}
            reason={refused ? reason(refused) : undefined}
            loading={busy}
            onClick={done}
            data-testid="contract-module-confirm"
          >
            {t('contractModuleAdd')}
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
          label={t('moduleName')}
          value={name}
          required
          autoFocus
          autoComplete="off"
          onChange={(event) => {
            setName(event.target.value);
            setSaid(null);
          }}
          onFocus={(event) => event.target.select()}
          data-testid="contract-module-name"
        />
        <fieldset className="af-contract-participants" data-testid="contract-module-participants">
          <legend>{t('contractModuleParticipants')}</legend>
          {ask?.modules.map((module) => {
            const why = module.refusal ? reason(module.refusal) : null;
            return (
              <Checkbox
                key={module.id}
                label={module.identifier}
                checked={chosen.includes(module.id)}
                unavailable={why !== null}
                reason={why ?? undefined}
                onChange={(event) => toggle(module.id, event.target.checked)}
                data-testid={`contract-module-participant-${module.id}`}
              />
            );
          })}
        </fieldset>
        {said && (
          <p className="af-away-refusal" role="alert" data-testid="contract-module-refusal">
            {said}
          </p>
        )}
        {/* Enter in the field confirms. */}
        <button type="submit" hidden />
      </form>
    </Dialog>
  );
}
