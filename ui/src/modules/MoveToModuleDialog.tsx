// Move to Module… (W105, #1359): a node, with what is drawn under it only
// through it, moved into another module of the case, chosen from a select of
// the modules, as the module reference dialog chooses one. Every module is
// listed, in the case's order; one that cannot take the node stays listed,
// unavailable, with why. Where the move leaves away elements citing what is
// not public, they are named and the user is asked first (#1771). The move is
// one undo step; a refusal is shown and the dialog stays.

import { useEffect, useRef, useState } from 'react';
import type { ModuleTarget, ModuleTargets, NodeKind } from '../core/Core';
import { citerNames, listed, refusalText } from '../diagram/addMenu';
import { Button, Consequence, Dialog, HelpTip, Select, type SelectItem } from '../design';
import { DialogForm } from '../shared/DialogForm';
import type { MessageKey } from '../i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** What the dialog asks for: a module for the node `targets.id`, from what `targets.revision` lists. */
export interface MoveToModuleAsk {
  targets: ModuleTargets;
  /** The node's identifier, which the title names. */
  identifier: string;
  /** The identifiers of what moves, `targets.nodes` in its order. */
  names: string[];
  /** The node's kind, which the status names. */
  about: NodeKind | null;
}

/** Why a module cannot take the node, in the few words a row gives, by the core's code. */
const REASONS: Record<string, MessageKey> = {
  'AF-EDIT-019': 'moveToModuleHere',
  'AF-EDIT-080': 'moveToModuleContract',
  'AF-EDIT-086': 'moveToModuleHoldsModules',
  'AF-EDIT-103': 'moveToModulePattern',
  'AF-EDIT-140': 'moveToModuleIdentifier',
  'AF-EDIT-142': 'moveToModuleAway',
  'AF-EDIT-076': 'moveToModuleReference',
};

/** Why `module` cannot take the node, in words; null when it can. */
export function moduleReason(module: ModuleTarget, about: NodeKind | null, t: T): string | null {
  if (module.refusal === null) return null;
  // The away element that would cite its own module, by its identifier.
  if (module.refusal === 'AF-EDIT-142' && module.away) return t('moveToModuleAwayNamed', { identifier: module.away });
  // The module reference that would stand for other goals.
  if (module.refusal === 'AF-EDIT-143' && module.reference) return t('moveToModuleReferenced', { identifier: module.reference });
  const short = REASONS[module.refusal];
  return short ? t(short) : refusalText(module.refusal, about, t);
}

/** The module chosen first: the first that can take the node, else none. */
export function firstModule(modules: readonly ModuleTarget[]): string | null {
  return modules.find((module) => module.refusal === null)?.package ?? null;
}

/** Why the menu's Move to Module… is unavailable, in a menu's few words, by the core's code for the node. */
const MENU_REASONS: Record<string, MessageKey> = {
  'AF-EDIT-141': 'moveToModuleMenuPublic',
  'AF-EDIT-079': 'moveToModuleMenuContract',
  'AF-EDIT-103': 'moveToModulePattern',
};

/** The menu item's reason: checking, not checked, or why the node cannot be moved; null when it can. */
export function moveMenuReason(state: ModuleTargets | 'checking' | 'failed', about: NodeKind | null, t: T, phrase: (code: string, kind: NodeKind | null, t: T) => string): string | null {
  if (state === 'checking') return t('checking');
  if (state === 'failed') return t('moveToModuleUnchecked');
  if (state.refusal === null) return null;
  const short = MENU_REASONS[state.refusal];
  return short ? t(short) : phrase(state.refusal, about, t);
}

/** The select's entries: every module, one that cannot take the node unavailable with why. */
export function moduleOptions(modules: readonly ModuleTarget[], about: NodeKind | null, t: T): SelectItem<string>[] {
  return modules.map((module) => {
    const reason = moduleReason(module, about, t);
    return reason === null ? { value: module.package, label: module.identifier } : { value: module.package, label: module.identifier, unavailable: reason };
  });
}

/** What moves, said under the select: named when three or fewer, else the node and how many under it. */
export function movingText(ask: MoveToModuleAsk, t: T): string {
  const more = ask.targets.nodes.length - 1;
  if (more <= 0) return t('moveToModuleAlone', { identifier: ask.identifier });
  if (ask.names.length === ask.targets.nodes.length && ask.names.length <= 3) return t('moveToModuleNamed', { names: listed(ask.names, t) });
  return t('moveToModuleCount', { identifier: ask.identifier, count: more });
}

/**
 * What is asked before the move: the away elements it leaves citing what is
 * not public (AF-GSN-016, #1771); null when none. One of `moving` goes with
 * the node, and cites what stays; any other cites what `module` then holds.
 */
export function moveQuestion(module: ModuleTarget, moving: readonly string[], t: T): string | null {
  const named = (citers: ModuleTarget['unpublished']) => ({ module: module.identifier, names: citerNames(citers, t) });
  const goes = module.unpublished.filter((citer) => moving.includes(citer.id));
  const stays = module.unpublished.filter((citer) => !moving.includes(citer.id));
  const said = [];
  if (stays.length > 0) said.push(t('moveToModuleUnpublished', named(stays)));
  if (goes.length > 0) said.push(t('moveToModuleUnpublishedThere', named(goes)));
  return said.length > 0 ? said.join(t('sentenceJoin')) : null;
}

export function MoveToModuleDialog(props: {
  ask: MoveToModuleAsk | null;
  t: T;
  onCancel: () => void;
  /** Moves it; answers why it was not, in words, or null. */
  onDone: (ask: MoveToModuleAsk, module: ModuleTarget) => Promise<string | null>;
  /** Where the focus goes when the dialog closes after a move: the canvas. */
  focusAfter?: () => HTMLElement | null;
}) {
  // A fresh body for each ask, so its first module that can take the node is chosen.
  const { ask } = props;
  const key = ask ? `${ask.targets.id}|${ask.targets.revision}` : 'closed';
  return <MoveToModuleDialogBody key={key} {...props} />;
}

function MoveToModuleDialogBody({
  ask,
  t,
  onCancel,
  onDone,
  focusAfter,
}: {
  ask: MoveToModuleAsk | null;
  t: T;
  onCancel: () => void;
  onDone: (ask: MoveToModuleAsk, module: ModuleTarget) => Promise<string | null>;
  focusAfter?: () => HTMLElement | null;
}) {
  const about = ask?.about ?? null;
  const modules = ask?.targets.modules ?? [];
  const [moduleId, setModuleId] = useState<string | null>(() => firstModule(modules));
  const chosen = modules.find((module) => module.package === moduleId && module.refusal === null) ?? null;
  const action = useRef<HTMLButtonElement>(null);
  const field = useRef<HTMLDivElement>(null);
  // The select has the focus when the dialog opens, so the arrows choose:
  // the dialog has no text field to start in.
  const open = ask !== null;
  useEffect(() => {
    if (!open) return;
    const frame = requestAnimationFrame(() => field.current?.querySelector<HTMLElement>('button.datum-select')?.focus());
    return () => cancelAnimationFrame(frame);
  }, [open]);
  const [refusal, setRefusal] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  // Asked at the Move button first, where the move leaves away elements
  // citing what is not public (#1771): what they cite is no longer seen.
  const question = chosen && moveQuestion(chosen, ask?.targets.nodes ?? [], t);
  const [asking, setAsking] = useState(false);
  const move = (confirmed: boolean) => {
    if (!ask || !chosen || busy) return;
    if (question !== null && !confirmed) {
      setRefusal(null);
      setAsking(true);
      return;
    }
    setAsking(false);
    setBusy(true);
    void onDone(ask, chosen).then((reason) => {
      setBusy(false);
      setRefusal(reason);
    });
  };
  return (
    <Dialog
      className="af-move-module-dialog"
      title={ask ? t('moveToModuleTitle', { identifier: ask.identifier }) : ''}
      toggletip={<HelpTip label={t('moveToModuleAbout')} text={t('moveToModuleTip')} data-testid="move-module-tip" />}
      open={ask !== null}
      focusAfter={focusAfter}
      onOpenChange={(next) => {
        if (!next) onCancel();
      }}
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button ref={action} variant="primary" unavailable={chosen === null} reason={t('moveToModuleNone')} loading={busy} onClick={() => move(false)} data-testid="move-module-confirm">
            {t('moveToModuleAction')}
          </Button>
        </>
      )}
    >
      <DialogForm action={action} missing={chosen === null} className="af-move-module" onDone={() => move(false)} data-testid="move-module-dialog">
        <div ref={field} className="af-move-module-field" data-testid="move-module-select">
          <Select
            label={t('moveToModuleModule')}
            options={moduleOptions(modules, about, t)}
            value={moduleId ?? ''}
            onChange={(id) => {
              setModuleId(id);
              setRefusal(null);
            }}
            // What moves, under the field and its description, read with it.
            hint={ask ? <span data-testid="move-module-count">{movingText(ask, t)}</span> : undefined}
          />
        </div>
        {refusal && (
          <p className="af-away-refusal" role="alert" data-testid="move-module-refusal">
            {refusal}
          </p>
        )}
        <Consequence
          open={asking && question !== null}
          anchor={action}
          confirm={{ label: t('moveToModuleAnyway'), keepLabel: t('moveToModuleKeep'), onConfirm: () => move(true), risky: true }}
          onDismiss={() => {
            setAsking(false);
            // Answered to keep things as they are, the focus goes back to the
            // Move button: DATUM returns it to where it was outside the
            // dialog, which the dialog takes back to itself.
            const dialog = action.current?.closest('[role="dialog"]');
            const active = document.activeElement;
            if (dialog && (active === dialog || !dialog.contains(active))) action.current?.focus();
          }}
        >
          {question}
        </Consequence>
      </DialogForm>
    </Dialog>
  );
}
