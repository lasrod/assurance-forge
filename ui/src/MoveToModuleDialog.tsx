// Move to Module… (W105, #1359): a node, with what is drawn under it only
// through it, moved into another module of the case, chosen from a list of
// the modules as the away dialog lists its elements. Every module is listed,
// in the case's order; one that cannot take the node stays listed, and says
// why, and the Move action is unavailable on it. The move is one undo step;
// a refusal is shown and the dialog stays.

import { useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import type { ModuleTarget, ModuleTargets, NodeKind } from './core/Core';
import { refusalText } from './addMenu';
import { Button, Dialog, Table, type TableColumn } from './design';
import { DialogForm } from './DialogForm';
import type { MessageKey } from './i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** What the dialog asks for: a module for the node `targets.id`, from what `targets.revision` lists. */
export interface MoveToModuleAsk {
  targets: ModuleTargets;
  /** The node's identifier, which the title names. */
  identifier: string;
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
  const short = REASONS[module.refusal];
  return short ? t(short) : refusalText(module.refusal, about, t);
}

/** The module chosen first: the first that can take the node, else the first listed. */
export function firstModule(modules: readonly ModuleTarget[]): string | null {
  return (modules.find((module) => module.refusal === null) ?? modules[0])?.package ?? null;
}

/** What moves, said under the list: the node alone, or with how many under it. */
export function movingText(ask: MoveToModuleAsk, t: T): string {
  const more = ask.targets.nodes.length - 1;
  return more > 0 ? t('moveToModuleCount', { identifier: ask.identifier, count: more }) : t('moveToModuleAlone', { identifier: ask.identifier });
}

function columnsOf(t: T, about: NodeKind | null): TableColumn<ModuleTarget>[] {
  const module = (row: ModuleTarget): ReactNode => {
    const reason = moduleReason(row, about, t);
    return (
      <>
        <span>{row.identifier}</span>
        {reason !== null && <span className="af-away-none af-move-module-reason">{reason}</span>}
      </>
    );
  };
  return [
    {
      id: 'module',
      header: t('moveToModuleModule'),
      icon: () => <span className="af-away-radio" aria-hidden="true" />,
      cell: module,
      rowHeader: true,
    },
  ];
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
  const modules = useMemo(() => ask?.targets.modules ?? [], [ask]);
  const [moduleId, setModuleId] = useState<string | null>(() => firstModule(modules));
  const chosen = modules.find((module) => module.package === moduleId) ?? null;
  const action = useRef<HTMLButtonElement>(null);
  const list = useRef<HTMLDivElement>(null);
  // The list has the focus when the dialog opens, on its chosen row, so the
  // arrows choose and Enter moves: the dialog has no field to start in.
  const open = ask !== null;
  useEffect(() => {
    if (!open) return;
    const frame = requestAnimationFrame(() => list.current?.querySelector<HTMLElement>('[role="grid"] [tabindex="0"]')?.focus());
    return () => cancelAnimationFrame(frame);
  }, [open]);
  // The core's refusal, an error; apart from why the module chosen cannot take it, which is no error.
  const [refusal, setRefusal] = useState<string | null>(null);
  const [unavailable, setUnavailable] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const columns = useMemo(() => columnsOf(t, about), [t, about]);
  const why = chosen === null ? t('moveToModuleNone') : (moduleReason(chosen, about, t) ?? '');
  const missing = chosen === null || chosen.refusal !== null;
  const clear = () => {
    setRefusal(null);
    setUnavailable(null);
  };
  const move = (module: ModuleTarget | null) => {
    if (!ask || !module || busy) return;
    // One that cannot take it: said where the choice is, nothing sent.
    const reason = moduleReason(module, about, t);
    if (reason !== null) {
      setRefusal(null);
      setUnavailable(reason);
      return;
    }
    setUnavailable(null);
    setBusy(true);
    void onDone(ask, module).then((reason) => {
      setBusy(false);
      setRefusal(reason);
    });
  };
  return (
    <Dialog
      className="af-away-dialog af-move-module-dialog"
      title={ask ? t('moveToModuleTitle', { identifier: ask.identifier }) : ''}
      open={ask !== null}
      focusAfter={focusAfter}
      onOpenChange={(next) => {
        if (!next) onCancel();
      }}
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button ref={action} variant="primary" unavailable={missing} reason={why} loading={busy} onClick={() => move(chosen)} data-testid="move-module-confirm">
            {t('moveToModuleAction')}
          </Button>
        </>
      )}
    >
      <DialogForm action={action} missing={missing} className="af-away-add" onDone={() => move(chosen)} data-testid="move-module-dialog">
        <div ref={list} className="af-away-table af-move-module-table" data-testid="move-module-list">
          <Table
            label={t('moveToModuleTable')}
            columns={columns}
            rows={modules}
            getRowId={(row) => row.package}
            selected={chosen?.package ?? null}
            onSelect={(id) => {
              setModuleId(id);
              clear();
            }}
            onAction={(id) => move(modules.find((module) => module.package === id) ?? null)}
            actionHint={t('moveToModuleActionHint')}
            emptyLabel={t('moveToModuleNone')}
          />
        </div>
        {ask && (
          <p className="datum-meta af-away-count" role="status" data-testid="move-module-count">
            {movingText(ask, t)}
          </p>
        )}
        {unavailable && (
          <p className="datum-meta" role="status" data-testid="move-module-unavailable">
            {unavailable}
          </p>
        )}
        {refusal && (
          <p className="af-away-refusal" role="alert" data-testid="move-module-refusal">
            {refusal}
          </p>
        )}
      </DialogForm>
    </Dialog>
  );
}
