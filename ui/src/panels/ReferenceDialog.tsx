// A module reference added from a node's menu (W68; modular plan M8, MX17):
// another module of this case, whose whole argument then supports the node
// (a Goal) or is its context (a Goal or a Strategy; GSN v3 Table 1:4-2). A
// module that may not be named, the node's own or one that holds it, is
// listed and says why. A refusal is shown and the dialog stays.

import { useRef, useState } from 'react';
import type { AwayChoices, NodeKind } from '../core/Core';
import { Button, Dialog, HelpTip, SegmentedControl, Select, type SelectItem } from '../design';
import { DialogForm } from '../shared/DialogForm';
import type { MessageKey } from '../i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** What the dialog asks for: a module reference under the node `parent`, from the menu of `revision`. */
export interface ReferenceAsk {
  parent: string;
  /** The parent's identifier, which the title names. */
  parentIdentifier: string;
  /** The parent's kind, which a refusal names. */
  about: NodeKind | null;
  revision: number;
  choices: AwayChoices;
}

export type ReferenceJoin = 'support' | 'context';

/** Whether the menu offers a module reference: in support or as context, with a module it may name. */
export function referenceOffered(choices: AwayChoices | null | undefined): boolean {
  if (!choices) return false;
  const { refusal, contextRefusal } = choices.reference;
  return (refusal === null || contextRefusal === null) && choices.modules.some((module) => module.referable);
}

/**
 * How the reference is joined at first, and whether the user may change it:
 * in support where it can be (a Goal), as context where only that can be (a
 * Strategy).
 */
export function referenceJoin(choices: AwayChoices): { join: ReferenceJoin; choosable: boolean } {
  const support = choices.reference.refusal === null;
  const context = choices.reference.contextRefusal === null;
  return { join: support ? 'support' : 'context', choosable: support && context };
}

/** The module select's entries: each module of this file but the node's, one that may not be named saying why; a linked file's module is never named by a module reference. */
export function referenceModuleOptions(choices: AwayChoices, t: T): SelectItem<string>[] {
  return choices.modules.filter((module) => module.file === null).map((module) =>
    module.referable ? { value: module.id, label: module.identifier } : { value: module.id, label: module.identifier, unavailable: t('referenceHoldsParent') },
  );
}

export function ReferenceDialog(props: {
  ask: ReferenceAsk | null;
  t: T;
  onCancel: () => void;
  /** Adds it; answers why it was not, in words, or null. */
  onDone: (ask: ReferenceAsk, module: string, asContext: boolean) => Promise<string | null>;
}) {
  // A fresh body for each ask, so its first module is chosen.
  const { ask } = props;
  const key = ask ? `${ask.parent}|${ask.revision}` : 'closed';
  return <ReferenceDialogBody key={key} {...props} />;
}

function ReferenceDialogBody({
  ask,
  t,
  onCancel,
  onDone,
}: {
  ask: ReferenceAsk | null;
  t: T;
  onCancel: () => void;
  onDone: (ask: ReferenceAsk, module: string, asContext: boolean) => Promise<string | null>;
}) {
  const first = ask?.choices.modules.find((module) => module.referable)?.id ?? null;
  const [moduleId, setModuleId] = useState<string | null>(first);
  const offered = ask ? referenceJoin(ask.choices) : { join: 'support' as ReferenceJoin, choosable: false };
  const [join, setJoin] = useState<ReferenceJoin>(offered.join);
  const [refusal, setRefusal] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const action = useRef<HTMLButtonElement>(null);
  const chosen = ask?.choices.modules.find((module) => module.id === moduleId && module.referable) ?? null;
  const add = () => {
    if (!ask || !chosen || busy) return;
    setBusy(true);
    void onDone(ask, chosen.id, join === 'context').then((why) => {
      setBusy(false);
      setRefusal(why);
    });
  };
  return (
    <Dialog
      className="af-reference-dialog"
      title={ask ? t('referenceAddTitle', { identifier: ask.parentIdentifier }) : ''}
      toggletip={<HelpTip label={t('referenceAbout')} text={t('referenceTip')} data-testid="reference-tip" />}
      open={ask !== null}
      onOpenChange={(next) => {
        if (!next) onCancel();
      }}
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button ref={action} variant="primary" unavailable={chosen === null} reason={t('referenceModuleMissing')} loading={busy} onClick={add} data-testid="reference-confirm">
            {t('referenceAdd')}
          </Button>
        </>
      )}
    >
      <DialogForm action={action} missing={chosen === null} className="af-reference-add" onDone={add} data-testid="reference-dialog">
        <div data-testid="reference-module">
          <Select
            label={t('referenceModule')}
            options={ask ? referenceModuleOptions(ask.choices, t) : []}
            value={moduleId ?? ''}
            onChange={(id) => {
              setModuleId(id);
              setRefusal(null);
            }}
          />
        </div>
        <div data-testid="reference-join">
          <SegmentedControl<ReferenceJoin>
            legend={t('referenceJoin')}
            showLegend
            name="reference-join"
            options={[
              {
                value: 'support',
                label: t('referenceInSupport'),
                unavailable: offered.choosable || offered.join === 'support' ? undefined : t('referenceSupportGoalOnly'),
              },
              {
                value: 'context',
                label: t('referenceAsContext'),
                unavailable: offered.choosable || offered.join === 'context' ? undefined : t('referenceContextRefused'),
              },
            ]}
            value={join}
            onChange={(next) => {
              setJoin(next);
              setRefusal(null);
            }}
          />
        </div>
        {refusal && (
          <p className="af-away-refusal" role="alert" data-testid="reference-refusal">
            {refusal}
          </p>
        )}
      </DialogForm>
    </Dialog>
  );
}
