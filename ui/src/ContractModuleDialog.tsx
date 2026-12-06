// A new contract module (W71): its name, and the modules it relates, two or
// more, each through its interface. A module that cannot take part is
// offered unavailable: its reason is its title, and is said in the dialog
// when it is focused or clicked. A refusal of the core is said there too and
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
}: {
  ask: ContractModuleAsk | null;
  t: T;
  onCancel: () => void;
  onDone: (name: string, chosen: string[]) => Promise<string | null>;
}) {
  const [name, setName] = useState(ask?.name ?? '');
  const [chosen, setChosen] = useState<string[]>([]);
  // A refusal, of the core or of an unavailable control: said once it is
  // asked for, cleared by the next change.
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
      onOpenChange={(next) => {
        if (!next) onCancel();
      }}
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          {/* Unavailable while it cannot make one, as DATUM's `unavailable`
              draws it, but a click and the focus still say why. */}
          <Button
            variant="primary"
            aria-disabled={refused ? true : undefined}
            disabled={busy}
            title={refused ? reason(refused) : undefined}
            onClick={done}
            onFocus={() => {
              if (refused) setSaid(reason(refused));
            }}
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
                aria-disabled={why ? true : undefined}
                title={why ?? undefined}
                onChange={(event) => {
                  if (why) return;
                  toggle(module.id, event.target.checked);
                }}
                onClick={(event) => {
                  if (!why) return;
                  // Unavailable, not disabled: it keeps the focus and says why.
                  event.preventDefault();
                  setSaid(why);
                }}
                onFocus={() => {
                  if (why) setSaid(why);
                }}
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
