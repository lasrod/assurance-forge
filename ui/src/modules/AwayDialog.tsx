// An away goal, solution, context, assumption or justification added from a
// node's menu (W60 to W62, W66; modular plan MX6, MX7): an element of another
// module of this case, or of a linked file read (module files plan SF4),
// of the kind chosen, from a table of a module's elements or of every
// module's; for an away goal, whether it supports the node or is its context
// (GSN v3 §1:4.3.8), chosen as the module reference dialog's join is (R5 of
// docs/roadmap/ui-text.md). A refusal is shown and the dialog stays.

import { useMemo, useRef, useState, type ReactNode } from 'react';
import type { AwayCandidate, AwayChoice, AwayChoices, ElementKind, NodeKind } from '../core/Core';
import { reasonPhrase } from '../diagram/addMenu';
import { caseText } from '../shared/caseText';
import { Button, Dialog, Field, HelpTip, SegmentedControl, Select, Table, type SelectItem, type TableColumn } from '../design';
import { DialogForm } from '../shared/DialogForm';
import type { MessageKey } from '../i18n/messages';
import { allowedJoin, type ReferenceJoin } from '../panels/ReferenceDialog';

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

/** An element the away element may cite, with the module that holds it. */
export interface AwayRow {
  /**
   * The table's id of the row: the element's, or, where an earlier module of
   * a contract lists the same element (a module and one around it may both
   * publish it, #1771), the element's and the module's. A SACM id holds no
   * space.
   */
  id: string;
  element: AwayCandidate;
  /** `file`: the linked file that holds it, or null for this file's (SF4). */
  module: { id: string; identifier: string; file: string | null };
}

/** A module of the case, with the rows of its elements of the kind: none when it holds none. */
export interface AwayModuleRows {
  id: string;
  identifier: string;
  rows: AwayRow[];
  /** It has an interface: only what the interface publishes is listed (MX6, GSN v3 §2:9.6.7). */
  interface: boolean;
  /** The linked file that holds it, by the case's reference, or null for a module of this file (SF4). */
  file: string | null;
}

/** The module select's entry for every module at once. Not a SACM id: those are XML names, with no colon. */
export const ALL_MODULES = ':all';

/**
 * Every module the core offers, each with its elements of the kind only
 * (MX7). A module with none of the kind is kept: the select lists it as
 * unavailable, saying why. A module of modules with nothing of its own to
 * cite is left out: its elements are its modules', each listed by itself
 * (MX21 a).
 */
export function awayModules(choices: AwayChoices, kind: ElementKind): AwayModuleRows[] {
  const listed = new Set<string>();
  const idOf = (element: string, module: string) => {
    if (listed.has(element)) return `${element} ${module}`;
    listed.add(element);
    return element;
  };
  return choices.modules.filter((module) => !module.holdsModules || module.elements.length > 0).map((module) => {
    const holder = { id: module.id, identifier: module.identifier, file: module.file };
    return {
      ...holder,
      rows: module.elements.filter((element) => element.kind === kind).map((element) => ({ id: idOf(element.id, module.id), element, module: holder })),
      interface: module.interface,
    };
  });
}

/** The module chosen first: the first with something to cite, else every module. */
export function awayFirstModule(modules: readonly AwayModuleRows[]): string {
  return modules.find((module) => module.rows.length > 0)?.id ?? ALL_MODULES;
}

/** The rows of the module `moduleId`, or of every module, in the core's order. */
export function awayModuleRows(modules: readonly AwayModuleRows[], moduleId: string): AwayRow[] {
  if (moduleId === ALL_MODULES) return modules.flatMap((module) => module.rows);
  return modules.find((module) => module.id === moduleId)?.rows ?? [];
}

/**
 * Text as the filter compares it: full-width letters and digits as their
 * ASCII, and case ignored the same way in every locale (a Turkish one would
 * lower I to one without its dot, and a typed i would not find it).
 */
function folded(text: string): string {
  return text.normalize('NFKC').toLowerCase();
}

/** The rows whose identifier, name or statement holds `text`; all of them when it is blank. */
export function awayFilter(rows: readonly AwayRow[], text: string): readonly AwayRow[] {
  const wanted = folded(text.trim());
  if (!wanted) return rows;
  return rows.filter(({ element }) => [element.identifier, element.name ?? '', element.statement ?? ''].some((held) => folded(held).includes(wanted)));
}

/** The noun of a kind, whose singular the count chooses. */
const NOUNS: Partial<Record<ElementKind, MessageKey>> = {
  goal: 'awayNounGoal',
  solution: 'awayNounSolution',
  context: 'awayNounContext',
  assumption: 'awayNounAssumption',
  justification: 'awayNounJustification',
};

function noun(t: T, kind: ElementKind, count: number): string {
  return t(NOUNS[kind] ?? 'awayNounGoal', { count });
}

/** "2 goals", or with a filter "1 of 2 goals". */
export function awayCountText(t: T, kind: ElementKind, total: number, shown: number | null = null): string {
  return shown === null ? t('awayCount', { count: total, kinds: noun(t, kind, total) }) : t('awayShown', { shown, total, kinds: noun(t, kind, total) });
}

/** A module as the dialog names it: a linked file's with the file (SF4). */
export function awayModuleName(module: { identifier: string; file: string | null }, t: T): string {
  return module.file === null ? module.identifier : t('awayInFile', { module: module.identifier, file: module.file });
}

/**
 * Why nothing can be added, where no row is shown to choose, in words: the
 * filter's text matches none, or the module shown has none of the kind.
 */
export function awayNothingToAdd(kind: ElementKind, text: string, t: T): string {
  return text.trim() ? t('awayNoMatch', { text: text.trim() }) : t('awayNone', { kinds: noun(t, kind, 0) });
}

/**
 * The module select's entries: every module, set apart after it, the
 * modules of this file each with its count, then those of each linked file
 * read under its name (SF4); one with nothing of the kind is there, and
 * says so, and cannot be chosen.
 */
export function awayModuleOptions(modules: readonly AwayModuleRows[], kind: ElementKind, t: T): SelectItem<string>[] {
  const total = modules.reduce((sum, module) => sum + module.rows.length, 0);
  // A linked file's module names its file: the group's name is not shown.
  const option = (module: AwayModuleRows) =>
    module.rows.length > 0
      ? { value: module.id, label: awayModuleName(module, t), detail: awayCountText(t, kind, module.rows.length) }
      : {
          value: module.id,
          label: awayModuleName(module, t),
          unavailable: t(module.interface ? 'awayNonePublished' : 'awayNone', { kinds: noun(t, kind, 0) }),
        };
  const own = modules.filter((module) => module.file === null);
  const files = [...new Set(modules.flatMap((module) => (module.file === null ? [] : [module.file])))];
  return [
    { value: ALL_MODULES, label: t('awayAllModules'), detail: awayCountText(t, kind, total) },
    ...(own.length > 0 || files.length === 0 ? [{ label: t('awayModules'), options: own.map(option) }] : []),
    ...files.map((file) => ({ label: t('awayLinkedModules', { file }), options: modules.filter((module) => module.file === file).map(option) })),
  ];
}

/**
 * What the toggletip by Module says of interfaces (MX6, GSN v3 §2:9.6.7): of
 * the module shown, that it lists only what its interface publishes; of
 * every module, that a module with an interface lists only that. Null when
 * no module shown has one, and there is no toggletip.
 */
export function interfaceHint(modules: readonly AwayModuleRows[], moduleId: string, t: T): string | null {
  if (moduleId === ALL_MODULES) return modules.some((module) => module.interface) ? t('awayPublishedAll') : null;
  return modules.find((module) => module.id === moduleId)?.interface ? t('awayPublished') : null;
}

/**
 * How an away element of the choice is joined: as context when its own join
 * is refused (an away goal under a Strategy of no one inference), and
 * whether the user may change it (an away goal with both joins allowed). An
 * away solution is always evidence, the others always context.
 */
export function awayJoin(choice: AwayChoice): { asContext: boolean; choosable: boolean } {
  if (choice.kind === 'solution') return { asContext: false, choosable: false };
  if (choice.kind !== 'goal') return { asContext: true, choosable: false };
  const support = choice.refusal === null;
  const context = choice.contextRefusal === null;
  return { asContext: !support, choosable: support && context };
}

/**
 * Why an away element of the choice cannot cite `element` by each join, or
 * null: the element's own reason (a circle through another module), then the
 * node's, which may be of the elements together.
 */
export function awayRefusals(choice: AwayChoice, element: AwayCandidate | null): Record<ReferenceJoin, string | null> {
  return { support: element?.refusal ?? choice.refusal, context: element?.contextRefusal ?? choice.contextRefusal };
}

const KIND_KEY: Record<ElementKind, MessageKey> = {
  goal: 'awayGoal',
  assumption: 'awayAssumption',
  justification: 'awayJustification',
  strategy: 'awayGoal',
  solution: 'awaySolution',
  context: 'awayContext',
};

const rowId = (row: AwayRow) => row.id;

/** A row's name, in its language (WCAG 3.1.2, #1190); nothing for none. */
export function awayNameCell(element: AwayCandidate): ReactNode {
  const name = element.name?.trim();
  return name ? caseText(name, element.nameLanguage) : '';
}

/** A row's statement, in its language (#1190); the dialog's words for none. */
export function awayStatementCell(element: AwayCandidate, t: T): ReactNode {
  const statement = element.statement?.trim();
  return statement ? caseText(statement, element.statementLanguage) : <span className="af-away-none">{t('awayNoStatement')}</span>;
}

/**
 * The table's columns. A name or a module identifier is one line, cut with
 * an ellipsis, as an identifier is: the table shows the whole text on hover
 * and on the row with keyboard focus. A statement wraps between words. The
 * radio mark, which says the rows are one choice, stands before the
 * identifier: the row's selection is what a screen reader hears.
 */
function columnsOf(t: T, everyModule: boolean): TableColumn<AwayRow>[] {
  return [
    {
      id: 'identifier',
      header: t('awayIdentifier'),
      width: '8.5rem',
      icon: () => <span className="af-away-radio" aria-hidden="true" />,
      cell: (row) => row.element.identifier,
      className: 'datum-mono',
      truncate: true,
      rowHeader: true,
    },
    ...(everyModule ? [{ id: 'module', header: t('awayModule'), share: 2, minWidth: '6rem', cell: (row: AwayRow) => awayModuleName(row.module, t), truncate: true }] : []),
    { id: 'name', header: t('awayName'), share: 2, minWidth: '7rem', cell: (row) => awayNameCell(row.element), truncate: true },
    {
      id: 'statement',
      header: t('awayStatement'),
      share: 5,
      minWidth: '12rem',
      cell: (row) => awayStatementCell(row.element, t),
    },
  ];
}

export function AwayDialog(props: {
  ask: AwayAsk | null;
  t: T;
  onCancel: () => void;
  /**
   * Adds it, citing `cites` of the module `module` it was chosen in: a
   * contract cites it through that module's interface (#1771). Answers why
   * it was not, in words, or null.
   */
  onDone: (ask: AwayAsk, cites: string, asContext: boolean, module: string) => Promise<string | null>;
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
  onDone: (ask: AwayAsk, cites: string, asContext: boolean, module: string) => Promise<string | null>;
}) {
  const kind = ask?.kind ?? 'goal';
  const modules = useMemo(() => (ask ? awayModules(ask.choices, ask.kind) : []), [ask]);
  const options = useMemo(() => awayModuleOptions(modules, kind, t), [modules, kind, t]);
  const join = ask ? awayJoin(ask.choice) : { asContext: false, choosable: false };
  const [moduleId, setModuleId] = useState(() => awayFirstModule(modules));
  const [text, setText] = useState('');
  const inModule = useMemo(() => awayModuleRows(modules, moduleId), [modules, moduleId]);
  const rows = useMemo(() => awayFilter(inModule, text), [inModule, text]);
  const [chosenId, setChosenId] = useState<string | null>(() => rows[0]?.id ?? null);
  const chosen = rows.find((row) => row.id === chosenId) ?? null;
  const [wantedContext, setWantedContext] = useState(join.asContext);
  const joinedAsContext = (element: AwayCandidate | null) =>
    ask?.kind === 'goal' ? allowedJoin(wantedContext ? 'context' : 'support', awayRefusals(ask.choice, element)) === 'context' : wantedContext;
  const action = useRef<HTMLButtonElement>(null);
  const published = interfaceHint(modules, moduleId, t);
  const [refusal, setRefusal] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const everyModule = moduleId === ALL_MODULES;
  const columns = useMemo(() => columnsOf(t, everyModule), [t, everyModule]);
  const one = noun(t, kind, 1);
  const refusals = ask ? awayRefusals(ask.choice, chosen?.element ?? null) : { support: null, context: null };
  const shownModule = modules.find((module) => module.id === moduleId);

  /**
   * What `next` shows keeps the row chosen when it is there, else the same
   * element in another module; otherwise its first is chosen. When it shows nothing, the choice waits, for the
   * filter's next text.
   */
  const keepOrFirst = (next: readonly AwayRow[]) => {
    if (next.length === 0 || next.some((row) => row.id === chosenId)) return;
    const same = inModule.find((row) => row.id === chosenId)?.element.id;
    setChosenId((next.find((row) => row.element.id === same) ?? next[0]!).id);
  };
  const add = (row: AwayRow | null) => {
    if (!ask || !row || busy) return;
    setBusy(true);
    void onDone(ask, row.element.id, joinedAsContext(row.element), row.module.id).then((why) => {
      setBusy(false);
      setRefusal(why);
    });
  };
  return (
    <Dialog
      className="af-away-dialog"
      title={ask ? t('awayAddTitle', { kind: t(KIND_KEY[ask.kind]), identifier: ask.parentIdentifier }) : ''}
      toggletip={<HelpTip label={t('awayAbout')} text={t('awayTip')} data-testid="away-tip" />}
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
            unavailable={chosen === null}
            reason={awayNothingToAdd(kind, text, t)}
            loading={busy}
            onClick={() => add(chosen)}
            data-testid="away-confirm"
          >
            {t('awayAdd')}
          </Button>
        </>
      )}
    >
      {/* Enter in the filter adds the element chosen. */}
      <DialogForm action={action} missing={chosen === null} className="af-away-add" onDone={() => add(chosen)} data-testid="away-dialog">
        <div className="af-away-bar">
          {/* MX6: with an interface, only what it publishes is cited;
              said behind DATUM's (?) by Module, out of the select's name. */}
          <div data-testid="away-module">
            <Select
              label={t('awayModule')}
              toggletip={published === null ? undefined : <HelpTip label={t('awayPublishedAbout')} text={published} data-testid="away-published-hint" />}
              options={options}
              value={moduleId}
              onChange={(id) => {
                setModuleId(id);
                keepOrFirst(awayFilter(awayModuleRows(modules, id), text));
                setRefusal(null);
              }}
            />
          </div>
          <Field
            label={t('awayFilter')}
            placeholder={t('awayFilterHint')}
            value={text}
            autoFocus
            autoComplete="off"
            spellCheck={false}
            onChange={(event) => {
              setText(event.target.value);
              keepOrFirst(awayFilter(inModule, event.target.value));
              setRefusal(null);
            }}
            data-testid="away-filter"
          />
        </div>
        <div className="af-away-table" data-testid="away-elements">
          <Table
            label={everyModule ? t('awayTableAll', { kind: one }) : t('awayTable', { kind: one, module: shownModule ? awayModuleName(shownModule, t) : '' })}
            columns={columns}
            rows={rows}
            getRowId={rowId}
            selected={chosen?.id ?? null}
            onSelect={(id) => {
              setChosenId(id);
              setRefusal(null);
            }}
            onAction={(id) => add(rows.find((row) => row.id === id) ?? null)}
            actionHint={t('awayActionHint')}
            emptyLabel={t('awayNoMatch', { text: text.trim() })}
          />
        </div>
        <p className="datum-meta af-away-count" role="status" data-testid="away-count">
          {awayCountText(t, kind, inModule.length, text.trim() ? rows.length : null)}
        </p>
        {/* R5: in support or as context, as a module reference is joined;
            a join refused here is unavailable, with its reason. */}
        {ask?.kind === 'goal' && (
          <div data-testid="away-join">
            <SegmentedControl<ReferenceJoin>
              legend={t('referenceJoin')}
              showLegend
              name="away-join"
              options={[
                {
                  value: 'support',
                  label: t('referenceInSupport'),
                  unavailable: refusals.support === null ? undefined : reasonPhrase(refusals.support, ask.about, t),
                },
                {
                  value: 'context',
                  label: t('referenceAsContext'),
                  unavailable: refusals.context === null ? undefined : reasonPhrase(refusals.context, ask.about, t),
                },
              ]}
              value={joinedAsContext(chosen?.element ?? null) ? 'context' : 'support'}
              onChange={(next) => {
                setWantedContext(next === 'context');
                setRefusal(null);
              }}
            />
          </div>
        )}
        {refusal && (
          <p className="af-away-refusal" role="alert" data-testid="away-refusal">
            {refusal}
          </p>
        )}
      </DialogForm>
    </Dialog>
  );
}
