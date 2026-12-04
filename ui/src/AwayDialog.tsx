// An away goal, assumption or justification added from a node's menu (W60
// to W62; modular plan MX6, MX7): a module of this case, then an element of
// it of the kind chosen; for an away goal, whether it supports the node or
// is its context (GSN v3 §1:4.3.8). A refusal is shown and the dialog stays.

import { useState } from 'react';
import type { AwayCandidate, AwayChoice, AwayChoices, ElementKind, NodeKind } from './core/Core';
import { Button, Checkbox, Dialog, ListBox } from './design';
import type { MessageKey } from './i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** What the dialog asks for: an away element of `kind` under the node `parent`, from the menu of `revision`. */
export interface AwayAsk {
  parent: string;
  /** The parent's identifier, which the title names. */
  parentIdentifier: string;
  /** The parent's kind, which a refusal names. */
  about: NodeKind | null;
  kind: ElementKind;
  revision: number;
  choice: AwayChoice;
  choices: AwayChoices;
}

/** The modules with an element the kind may cite, each with those elements only (MX7). */
export function awayModules(choices: AwayChoices, kind: ElementKind): { id: string; identifier: string; elements: AwayCandidate[] }[] {
  return choices.modules
    .map((module) => ({ id: module.id, identifier: module.identifier, elements: module.elements.filter((element) => element.kind === kind) }))
    .filter((module) => module.elements.length > 0);
}

/**
 * How an away element of the choice is joined: as context when its own join
 * is refused (an away goal under a Strategy of no one inference), and
 * whether the user may change it (an away goal with both joins allowed).
 */
export function awayJoin(choice: AwayChoice): { asContext: boolean; choosable: boolean } {
  if (choice.kind !== 'goal') return { asContext: true, choosable: false };
  const support = choice.refusal === null;
  const context = choice.contextRefusal === null;
  return { asContext: !support, choosable: support && context };
}

/** One element as the list shows it: its identifier and name, its statement under them. */
function elementItem(element: AwayCandidate, t: T) {
  const name = element.name?.trim();
  const statement = element.statement?.trim();
  return {
    value: element.id,
    label: (
      <span className="af-away-element">
        <span data-mono="">{element.identifier}</span>
        {name ? <span>{name}</span> : null}
      </span>
    ),
    meta: statement || t('awayNoStatement'),
  };
}

export function AwayDialog(props: {
  ask: AwayAsk | null;
  t: T;
  onCancel: () => void;
  /** Adds it; answers why it was not, in words, or null. */
  onDone: (ask: AwayAsk, cites: string, asContext: boolean) => Promise<string | null>;
}) {
  // A fresh body for each ask, so its first module and element are chosen.
  const { ask } = props;
  const key = ask ? `${ask.parent}|${ask.kind}|${ask.revision}` : 'closed';
  return <AwayDialogBody key={key} {...props} />;
}

function AwayDialogBody({
  ask,
  t,
  onCancel,
  onDone,
}: {
  ask: AwayAsk | null;
  t: T;
  onCancel: () => void;
  onDone: (ask: AwayAsk, cites: string, asContext: boolean) => Promise<string | null>;
}) {
  const modules = ask ? awayModules(ask.choices, ask.kind) : [];
  const join = ask ? awayJoin(ask.choice) : { asContext: false, choosable: false };
  const [moduleId, setModuleId] = useState<string | null>(modules[0]?.id ?? null);
  const shownModule = modules.find((module) => module.id === moduleId) ?? modules[0];
  const [elementId, setElementId] = useState<string | null>(shownModule?.elements[0]?.id ?? null);
  const element = shownModule?.elements.find((candidate) => candidate.id === elementId) ?? null;
  const [asContext, setAsContext] = useState(join.asContext);
  const [refusal, setRefusal] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const ready = ask !== null && element !== null && !busy;
  const kindKey: Record<ElementKind, MessageKey> = {
    goal: 'awayGoal',
    assumption: 'awayAssumption',
    justification: 'awayJustification',
    strategy: 'awayGoal',
    solution: 'awayGoal',
    context: 'awayGoal',
  };
  const done = () => {
    if (!ask || !element || !ready) return;
    setBusy(true);
    void onDone(ask, element.id, asContext).then((why) => {
      setBusy(false);
      setRefusal(why);
    });
  };
  return (
    <Dialog
      title={ask ? t('awayAddTitle', { kind: t(kindKey[ask.kind]), identifier: ask.parentIdentifier }) : ''}
      open={ask !== null}
      onOpenChange={(next) => {
        if (!next) onCancel();
      }}
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button variant="primary" disabled={!ready} onClick={done} data-testid="away-confirm">
            {t('awayAdd')}
          </Button>
        </>
      )}
    >
      <form
        className="af-away-add"
        onSubmit={(event) => {
          event.preventDefault();
          done();
        }}
        data-testid="away-dialog"
      >
        <p className="datum-meta">{t('awayHint')}</p>
        <div data-testid="away-modules">
          <ListBox
            label={t('awayModule')}
            items={modules.map((module) => ({ value: module.id, label: module.identifier, meta: t('awayCount', { count: module.elements.length }) }))}
            value={shownModule?.id ?? null}
            onChange={(id) => {
              setModuleId(id);
              setElementId(modules.find((module) => module.id === id)?.elements[0]?.id ?? null);
              setRefusal(null);
            }}
          />
        </div>
        <div data-testid="away-elements">
          <ListBox
            label={t('awayElement')}
            items={(shownModule?.elements ?? []).map((candidate) => elementItem(candidate, t))}
            value={element?.id ?? null}
            onChange={(id) => {
              setElementId(id);
              setRefusal(null);
            }}
          />
        </div>
        {ask?.kind === 'goal' && (
          <div>
            <Checkbox
              label={t('awayAsContext')}
              checked={asContext}
              disabled={!join.choosable}
              onChange={(event) => {
                setAsContext(event.target.checked);
                setRefusal(null);
              }}
              data-testid="away-as-context"
            />
            <p className="datum-meta">{t('awayAsContextHint')}</p>
          </div>
        )}
        {refusal && (
          <p className="af-away-refusal" role="alert" data-testid="away-refusal">
            {refusal}
          </p>
        )}
        {/* Enter confirms. */}
        <button type="submit" hidden />
      </form>
    </Dialog>
  );
}
