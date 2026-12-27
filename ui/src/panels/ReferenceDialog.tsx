// A module reference added from a node's menu (W68; modular plan M8, MX17):
// another module of this case, whose whole argument then supports the node
// (a Goal) or is its context (a Goal or a Strategy; GSN v3 Table 1:4-2). A
// module that may not be named, the node's own, one that holds it or one
// that would close a circle, is listed and says why; one that may be named
// by one join alone is joined so. A refusal is shown and the dialog stays.

import { useRef, useState } from 'react';
import type { AwayChoices, AwayModule, NodeKind } from '../core/Core';
import { reasonPhrase } from '../diagram/addMenu';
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

/** The code that refuses a reference naming `module` by each join, or null: the module's own, then the node's, which may be of the modules together. */
function joinRefusals(choices: AwayChoices, module: AwayModule): Record<ReferenceJoin, string | null> {
  return {
    support: module.referenceRefusal ?? choices.reference.refusal,
    context: module.referenceContextRefusal ?? choices.reference.contextRefusal,
  };
}

/** Whether a module reference may name `module`, by either join. */
function nameable(choices: AwayChoices, module: AwayModule): boolean {
  const { support, context } = joinRefusals(choices, module);
  return support === null || context === null;
}

/** Whether the menu offers a module reference: in support or as context, with a module it may name. */
export function referenceOffered(choices: AwayChoices | null | undefined): boolean {
  return choices?.modules.some((module) => nameable(choices, module)) ?? false;
}

/**
 * How a reference naming `module` is joined, where the user asked for
 * `wanted`: so where it can be, else by the other join (as context alone
 * under a Strategy, or where the module rests on the node); and why each
 * join is refused, or null.
 */
export function referenceJoin(
  choices: AwayChoices,
  module: AwayModule | null,
  wanted: ReferenceJoin,
): { join: ReferenceJoin; refusals: Record<ReferenceJoin, string | null> } {
  const refusals = module
    ? joinRefusals(choices, module)
    : { support: choices.reference.refusal, context: choices.reference.contextRefusal };
  return { join: allowedJoin(wanted, refusals), refusals };
}

/** The join the user asked for, else the other where only that one is allowed. */
export function allowedJoin(wanted: ReferenceJoin, refusals: Record<ReferenceJoin, string | null>): ReferenceJoin {
  const other = wanted === 'support' ? 'context' : 'support';
  return refusals[wanted] !== null && refusals[other] === null ? other : wanted;
}

/** A circle, whose words say why more than those of the node's kind do. */
const CIRCLES: readonly string[] = ['AF-EDIT-018', 'AF-EDIT-122'];

/** The module select's entries: each module of this file but the node's, one that may not be named saying why; a linked file's module is never named by a module reference. */
export function referenceModuleOptions(choices: AwayChoices, about: NodeKind | null, t: T): SelectItem<string>[] {
  return choices.modules
    .filter((module) => module.file === null)
    .map((module) => {
      const entry = { value: module.id, label: module.identifier };
      if (nameable(choices, module)) return entry;
      const { support, context } = joinRefusals(choices, module);
      const circle = [support, context].find((code) => code !== null && CIRCLES.includes(code));
      return { ...entry, unavailable: circle ? reasonPhrase(circle, about, t) : t('referenceHoldsParent') };
    });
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
  const first = ask?.choices.modules.find((module) => nameable(ask.choices, module))?.id ?? null;
  const [moduleId, setModuleId] = useState<string | null>(first);
  const [wanted, setWanted] = useState<ReferenceJoin>('support');
  const [refusal, setRefusal] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const action = useRef<HTMLButtonElement>(null);
  const chosen = ask?.choices.modules.find((module) => module.id === moduleId && nameable(ask.choices, module)) ?? null;
  const { join, refusals } = ask
    ? referenceJoin(ask.choices, chosen, wanted)
    : { join: wanted, refusals: { support: null, context: null } };
  const reason = (code: string | null, otherwise: MessageKey) =>
    code === null ? undefined : CIRCLES.includes(code) ? reasonPhrase(code, ask?.about ?? null, t) : t(otherwise);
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
            options={ask ? referenceModuleOptions(ask.choices, ask.about, t) : []}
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
                unavailable: reason(refusals.support, 'referenceSupportGoalOnly'),
              },
              {
                value: 'context',
                label: t('referenceAsContext'),
                unavailable: reason(refusals.context, 'referenceContextRefused'),
              },
            ]}
            value={join}
            onChange={(next) => {
              setWanted(next);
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
