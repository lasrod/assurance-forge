// A new contract module (W71): its name, and the modules it relates, two or
// more, each through its interface. A module that cannot take part, and
// Create while it cannot make one, are unavailable and say why on hover,
// focus and click (UT4): the core's refusal of the module, and what Create
// still needs, which, while fewer than two modules are chosen, is also said
// beside the list (#1308). A (?) by the title says what a contract module is
// (GSN v3 §2:9.4). A refusal of the core is said in the dialog, and the
// dialog stays.

import { useId, useRef, useState } from 'react';
import { refusalText } from '../diagram/addMenu';
import type { ContractParticipant } from '../core/Core';
import { Button, Checkbox, Dialog, Field, HelpTip } from '../design';
import { DialogForm } from '../shared/DialogForm';
import type { MessageKey } from '../i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** The status line's place kept, its words gone: one line's height, nothing said. */
const NO_BREAK_SPACE = String.fromCharCode(0xa0);

/** What the dialog asks: a new contract module's name, offered, and the modules it may relate. */
export interface ContractModuleAsk {
  name: string;
  modules: readonly ContractParticipant[];
}

/**
 * What Create still needs, the first in the dialog's order, as a message
 * key: a name, or two modules (W71; the core refuses them as AF-EDIT-058 and
 * AF-EDIT-084); null when it can be chosen.
 */
export function contractMissing(name: string, chosen: readonly string[], modules?: readonly ContractParticipant[]): MessageKey | null {
  if (name.trim() === '') return 'nameMissing';
  if (tooFewModules(chosen)) return missingModules(modules);
  return null;
}

/**
 * What the list still needs, while fewer than two modules are chosen: two
 * chosen, or, where fewer than two can take part (a module with no
 * interface, W71), that it cannot be done here, each refused module saying
 * why on its own box (#1308).
 */
export function missingModules(modules?: readonly ContractParticipant[]): MessageKey {
  return modules && modules.filter((module) => module.refusal === null).length < 2 ? 'contractModulesTooFew' : 'contractModulesMissing';
}

/** Whether fewer than two modules are chosen: a contract relates two or more (W71, AF-EDIT-084). */
export function tooFewModules(chosen: readonly string[]): boolean {
  return new Set(chosen).size < 2;
}

/**
 * Why New Contract Module… is unavailable, as a message key: the case has
 * fewer than two modules to relate (#1308); null when it has two.
 */
export function contractMenuReason(modules: number): MessageKey | null {
  return modules < 2 ? 'contractModuleTwoModules' : null;
}

/** The chosen modules' identifiers, in the order the dialog lists them, for the status line. */
export function chosenNames(modules: readonly ContractParticipant[], chosen: readonly string[]): string[] {
  return modules
    .filter((module) => chosen.includes(module.id))
    .map((module) => module.identifier);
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
  // A refusal of the core: cleared by the next change.
  const [said, setSaid] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const missing = contractMissing(name, chosen, ask?.modules);
  const modulesMissing = tooFewModules(chosen);
  const action = useRef<HTMLButtonElement>(null);
  const missingId = useId();
  const done = () => {
    if (!ask || missing !== null || busy) return;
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
      // What a contract module is, beside the title: what the dialog makes (GSN v3 §2:9.4).
      toggletip={<HelpTip label={t('contractModuleAbout')} text={t('contractModuleTip')} data-testid="contract-module-tip" />}
      open={ask !== null}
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
            onClick={done}
            data-testid="contract-module-confirm"
          >
            {t('contractModuleAdd')}
          </Button>
        </>
      )}
    >
      <DialogForm action={action} missing={missing !== null} onDone={done}>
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
        <fieldset className="af-contract-participants" aria-describedby={missingId} data-testid="contract-module-participants">
          <legend>{t('contractModuleParticipants')}</legend>
          {ask?.modules.map((module) => {
            const why = module.refusal ? refusalText(module.refusal, null, t) : null;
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
        {/* What Create still needs of the list, beside it as on the button (#1308). In the page from the
            start and only its words changed, so it is announced when they come back and its line is kept:
            nothing moves when two are chosen. */}
        <p id={missingId} className="datum-meta" role="status" data-testid="contract-module-missing">
          {modulesMissing ? t(missingModules(ask?.modules)) : NO_BREAK_SPACE}
        </p>
        {said && (
          <p className="af-away-refusal" role="alert" data-testid="contract-module-refusal">
            {said}
          </p>
        )}
      </DialogForm>
    </Dialog>
  );
}
