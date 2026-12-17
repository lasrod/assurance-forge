import { useEffect, useRef, useState, type ReactNode } from 'react';
import { quoting, slot, type Quoted } from './caseText';
import { unslotted } from './slots';
import type { Problem, ProblemElement, ProblemRepair, ProblemSeverity, ProblemSource, Problems } from './core/Core';
import { heldText, refusalText } from './addMenu';
import { Button, ChevronDown, CircleX, HelpTip, Info, ListBox, Menu, MenuItem, Toolbar, ToolbarGroup, TriangleAlert } from './design';
import { SEVERITY_FILTERS, SOURCE_FILTERS, type ProblemFilters, type SeverityFilter, type SourceFilter } from './layout';
import type { Language, MessageKey } from './i18n/messages';
import { problemMeta, problemTip } from './i18n/problems';
import { problemWords } from './problemWords';
import { actionable, type Freshness } from './checking';
import { CheckingNote, CheckingSlot, checkingClass } from './CheckingNote';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** Where a problem's source is looked for, as the filters name it (PL8). */
export function sourceFilter(source: ProblemSource): SourceFilter {
  switch (source) {
    case 'gsn':
      return 'argument';
    case 'sacm':
    case 'read':
      return 'file';
    default:
      return source;
  }
}

/** Whether the filters show a problem: its severity and its source both on. */
export function shown(problem: Problem, filters: ProblemFilters): boolean {
  return !filters.severities.includes(problem.severity) && !filters.sources.includes(sourceFilter(problem.source));
}

/** `filters` with one severity or source turned on, or off. */
export function toggled(filters: ProblemFilters, filter: { severity: SeverityFilter } | { source: SourceFilter }): ProblemFilters {
  if ('severity' in filter) {
    const off = filters.severities.includes(filter.severity);
    return { ...filters, severities: off ? filters.severities.filter((each) => each !== filter.severity) : [...filters.severities, filter.severity] };
  }
  const off = filters.sources.includes(filter.source);
  return { ...filters, sources: off ? filters.sources.filter((each) => each !== filter.source) : [...filters.sources, filter.source] };
}

const SEVERITY_WORDS: Record<SeverityFilter, MessageKey> = { error: 'filterErrors', warning: 'filterWarnings', info: 'filterInfo' };
const SOURCE_WORDS: Record<SourceFilter, MessageKey> = {
  argument: 'filterArgument',
  file: 'filterFile',
  diagram: 'filterDiagram',
  evidence: 'filterEvidence',
  glossary: 'filterGlossary',
  guidelines: 'filterGuidelines',
  review: 'filterReview',
  cse: 'filterCse',
};

/** How many frames a problem asked for from the diagram waits for its row to be shown. */
const REVEAL_FRAMES = 10;

/** The browser's animation frames, or a test's. */
export interface Frames {
  request: (run: () => void) => number;
  cancel: (frame: number) => void;
}

const BROWSER_FRAMES: Frames = { request: (run) => requestAnimationFrame(run), cancel: (frame) => cancelAnimationFrame(frame) };

/**
 * Brings the row `find` answers into view once it is shown, then calls
 * `done`. A row not there yet, as one not drawn chosen yet, or not shown, as
 * one in a panel its dock shows after this render, is waited for up to
 * `REVEAL_FRAMES` frames; after them, `done` is called all the same.
 * Answers a function that stops the waiting.
 */
export function revealWhenShown(find: () => Element | null, done: () => void, frames: Frames = BROWSER_FRAMES): () => void {
  let frame = 0;
  let waited = 0;
  const bring = () => {
    const row = find();
    if ((!row || row.getClientRects().length === 0) && waited++ < REVEAL_FRAMES) {
      frame = frames.request(bring);
      return;
    }
    row?.scrollIntoView({ block: 'nearest' });
    done();
  };
  bring();
  return () => frames.cancel(frame);
}

/** The problems about a term (AF-GLOS-001, 002; a parameter, AF-GSN-028): opened in the Glossary tab (PL13). */
const TERM_PROBLEMS = new Set(['AF-GLOS-001', 'AF-GLOS-002', 'AF-GSN-028']);

const MARKS: Record<ProblemSeverity, { icon: typeof CircleX; name: MessageKey }> = {
  error: { icon: CircleX, name: 'severityError' },
  warning: { icon: TriangleAlert, name: 'severityWarning' },
  info: { icon: Info, name: 'severityInfo' },
};

/**
 * The problem list (plan decision P7): one row per problem, errors first,
 * each with its severity, its words and its code. Choosing a row shows the
 * first element it names. The list follows the revision on screen. A
 * problem the editor can repair offers it above the list once it is chosen:
 * a button that names the repair and makes it (`onRepair`), or a Repair
 * menu of several; or, when none can be made here, Repair unavailable,
 * saying why when it is tried (F4 of the repair plan; R8 and PP1 to PP4 of
 * docs/roadmap/ui-text.md).
 */
export function ProblemsPanel({
  problems,
  language,
  t,
  onShow,
  onRepair,
  onOpenTerm,
  filters,
  onFilters,
  cseOn,
  reveal = null,
  onRevealed,
  prechecks = null,
  onOpenFinding,
  freshness = 'current',
  unread = false,
  proposalOpen = false,
}: {
  problems: Problems | null;
  language: Language;
  t: T;
  /** Show the element with this SACM id, the first `problem` names. */
  onShow: (id: string, problem: Problem) => void;
  /** Make the repair a problem of `revision` offers. */
  /**
   * Make the repair a problem of `revision` offers. It answers when it is
   * done, and its button is on again: one refused, or a line removal whose
   * question is cancelled, makes no new revision that would.
   */
  onRepair: (repair: ProblemRepair, revision: number, problem: Problem) => Promise<unknown> | void;
  /** Open a term in the Glossary tab, from a problem about it (PL13). */
  onOpenTerm: (term: string) => void;
  /** What the user has turned off, kept as the layout is (PL8). */
  filters: ProblemFilters;
  onFilters: (filters: ProblemFilters) => void;
  /** The Claims and evidence tab is on: its source is offered (CS11). */
  cseOn: boolean;
  /** A problem to choose, by its place in the list of `revision`: a mark clicked on the diagram (PL5). */
  reveal?: { revision: number; row: number } | null;
  onRevealed?: () => void;
  /**
   * SCCG's pre-checks: each one's interpretation, which goes with its
   * candidates (SG6), and the way to open a guideline in its tab.
   */
  prechecks?: { interpretation: (check: string) => string | null; onOpen: (guideline: string) => void } | null;
  /** Opens a review finding in the Review tab (FI10). */
  onOpenFinding?: (id: string) => void;
  /** Whether the list is of the revision on screen: while it is made again, its repairs are unavailable (RS10). */
  freshness?: Freshness;
  /** The list could not be read: with none held, the panel says so. */
  unread?: boolean;
  /** A proposal is shown: the texts with no language are not tagged from here then (#1307). */
  proposalOpen?: boolean;
}) {
  // The row chosen, by its place in the list of the revision it was chosen in.
  const [chosen, setChosen] = useState<{ revision: number; row: string } | null>(null);
  // The problem a repair was asked for, by its row in the revision it was
  // asked at: its repairs are off until the list of the repaired revision
  // comes, so a second click does not ask again. Other problems keep theirs.
  const [repairing, setRepairing] = useState<{ revision: number; row: string } | null>(null);
  // The sources turned on from here: each keeps its toggle, so the focus is
  // not lost when one with no problems is turned on.
  const [kept, setKept] = useState<ReadonlySet<SourceFilter>>(new Set());
  // A problem asked for from the diagram: chosen, and brought into view.
  const [revealing, setRevealing] = useState<{ revision: number; row: string } | null>(null);
  // The revision a repair was asked at: when the list of the next comes,
  // the focus the repair's button took with it goes to the list (#860),
  // to its row in tab order, or to the note that none is shown; never left
  // on the page. Focus the user has put elsewhere meanwhile stays there.
  const panel = useRef<HTMLDivElement>(null);
  const [refocus, setRefocus] = useState<number | null>(null);
  useEffect(() => {
    if (refocus === null || problems === null || problems.revision === refocus) return;
    setRefocus(null);
    const lost = document.activeElement === null || document.activeElement === document.body;
    if (!lost) return;
    const target = panel.current?.querySelector<HTMLElement>('[role="listbox"] [role="option"][tabindex="0"], [data-testid="problems-none-shown"], [data-testid="problems-none"]');
    target?.focus();
  }, [problems, refocus]);
  useEffect(() => {
    if (!reveal) return;
    const asked = { revision: reveal.revision, row: String(reveal.row) };
    setChosen(asked);
    setRevealing(asked);
  }, [reveal]);
  // Once the row is drawn chosen, after the render that chose it: brought
  // into view, and only then is the request done. Not on the next frame:
  // nothing makes that render come before it, and with the core in a worker
  // (P5) it came after, so the list did not move. A row not there or not
  // shown yet is waited for a few frames (`revealWhenShown`).
  useEffect(() => {
    if (!revealing) return;
    return revealWhenShown(
      () => document.querySelector('.af-problems [aria-selected="true"]'),
      () => {
        setRevealing(null);
        onRevealed?.();
      },
    );
  }, [revealing, onRevealed]);
  // Not read yet: an open's list comes after its diagram (RS7), and says
  // nothing until it does, or that it could not be read.
  if (!problems) {
    return (
      <>
        <CheckingNote freshness={freshness} t={t} />
        {unread && freshness !== 'checking' && <p className="datum-meta af-dock-empty">{t('problemsUnread')}</p>}
      </>
    );
  }
  if (problems.problems.length === 0) {
    return (
      // The panel's box even so: a repair that leaves no problem gives the focus here (#860).
      <div className="af-problems-panel" ref={panel}>
        <p className={checkingClass(freshness, 'datum-meta af-dock-empty')} tabIndex={-1} data-testid="problems-none">
          {t('problemsNone')}
        </p>
        <CheckingSlot freshness={freshness} t={t} under />
      </div>
    );
  }
  const all = problems.problems;
  const chosenRow = chosen?.revision === problems.revision ? chosen.row : null;
  // Each row keeps its place in the whole list as its value.
  const rows = all.map((problem, index) => ({ problem, value: String(index) })).filter(({ problem }) => shown(problem, filters));
  // A row the filters hide is not chosen.
  const value = chosenRow !== null && rows.some((row) => row.value === chosenRow) ? chosenRow : null;
  // The row Tab reaches in the list: the chosen one, else the first.
  const tabStop = value ?? rows[0]?.value ?? null;
  // Its meta is its code and requirement, then, where its words leave the
  // standard out, a toggletip with the clause (U8). Tab reaches only the
  // tab stop row's, so the list stays one stop and one more; pressing it
  // opens the tip and leaves the row as it is.
  const items = rows.map(({ problem, value: row }) => {
    const tip = problemTip(problem, language);
    return {
      value: row,
      label: problemWords(problem, language),
      icon: <Mark problem={problem} t={t} />,
      meta: tip ? (
        <>
          {problemMeta(problem, language)}
          <HelpTip label={t('problemTipAbout', { code: problem.code })} text={tip} tabbable={row === tabStop} data-testid="problem-tip" />
        </>
      ) : (
        problemMeta(problem, language)
      ),
    };
  });
  const picked = value === null ? undefined : problems.problems[Number(value)];
  const repairs = picked?.repairs ?? [];
  const refusalOf = (repair: ProblemRepair) => repairRefusal(repair, proposalOpen);
  const offered = repairs.map((repair, index) => ({ repair, index })).filter(({ repair }) => refusalOf(repair) === null);
  // None can be made here: why, from the first refused; a line removal
  // refused for what the line holds names it (#940).
  const first = offered.length === 0 ? repairs.find((repair) => refusalOf(repair) !== null) : undefined;
  const refused = first ? refusalOf(first) : undefined;
  const heldBy = first?.kind === 'removeLine' ? first.held : null;
  const refusedText = (code: string) =>
    code === UNTAGGED_IN_PROPOSAL
      ? t(UNTAGGED_IN_PROPOSAL)
      : heldBy && code === 'AF-EDIT-015'
        ? heldText(heldBy, { kind: 'removeLine' }, t)
        : refusalText(code, null, t);
  const named = (id: string) => problemElementName(picked?.elements ?? [], id, t);
  // Off once asked, until the list of the repaired revision comes.
  const busy = repairing?.revision === problems.revision && repairing.row === value;
  // A list being made again offers nothing to repair: it may be of an older revision.
  const checking = freshness === 'checking';
  const make = (repair: ProblemRepair) => {
    if (!picked || value === null || busy || !actionable(freshness)) return;
    const asked = { revision: problems.revision, row: value };
    setRepairing(asked);
    setRefocus(problems.revision);
    const done = onRepair(repair, problems.revision, picked);
    // A new revision turns it on anyway; with none, the answer does.
    if (done) void done.finally(() => setRepairing((now) => (now === asked ? null : now)));
    // Not applied (refused, unchanged, or a question that answers for
    // itself): the list does not take the focus at some later revision.
    const kept = () => setRefocus((now) => (now === asked.revision ? null : now));
    if (done) void done.then((answer) => (applied(answer) ? undefined : kept()), kept);
    else kept();
  };
  // A problem about a term: the term is edited in the Glossary tab, opened
  // from here, not by choosing the row, so the arrows stay in the list.
  const term = picked && TERM_PROBLEMS.has(picked.code) ? picked.elements[0] : undefined;
  // A pre-check's candidate: what the catalogue says it means, and its guideline.
  const precheck = picked && picked.source === 'guidelines' && prechecks ? picked : undefined;
  // A review finding: opened in its tab.
  const findingId = picked?.source === 'review' ? picked.arguments.find((each) => each.name === 'finding')?.value.value : undefined;
  // Each count is of the whole list, whatever the other filters (PL9).
  const severityCount = (severity: SeverityFilter) => all.filter((problem) => problem.severity === severity).length;
  const sourceCount = (source: SourceFilter) => all.filter((problem) => sourceFilter(problem.source) === source).length;
  // A source is offered while it has problems, or while it is off, so that
  // it can be turned on again, or once it is turned on from here; Claims and
  // evidence only while its tab is on.
  const sources = SOURCE_FILTERS.filter(
    (source) => (source !== 'cse' || cseOn) && (sourceCount(source) > 0 || filters.sources.includes(source) || kept.has(source)),
  );
  const toggleSource = (source: SourceFilter) => {
    if (filters.sources.includes(source)) setKept((now) => new Set(now).add(source));
    onFilters(toggled(filters, { source }));
  };
  const filtered = items.length < all.length;
  return (
    // A box of no layout of its own, so the list can be found to give it the focus.
    <div className="af-problems-panel" ref={panel}>
      <Toolbar label={t('problemFilters')} className="af-problem-filters">
        <ToolbarGroup>
          {SEVERITY_FILTERS.map((severity) => {
            const { icon: Icon } = MARKS[severity];
            return (
              <Button
                key={severity}
                variant="ghost"
                pressed={!filters.severities.includes(severity)}
                icon={<Icon aria-hidden size="1em" />}
                data-severity={severity}
                onClick={() => onFilters(toggled(filters, { severity }))}
              >
                {t(SEVERITY_WORDS[severity])} <span className="af-filter-count">{severityCount(severity)}</span>
              </Button>
            );
          })}
        </ToolbarGroup>
        <ToolbarGroup>
          {sources.map((source) => (
            <Button key={source} variant="ghost" pressed={!filters.sources.includes(source)} onClick={() => toggleSource(source)}>
              {t(SOURCE_WORDS[source])} <span className="af-filter-count">{sourceCount(source)}</span>
            </Button>
          ))}
        </ToolbarGroup>
        <CheckingSlot freshness={freshness} t={t} />
      </Toolbar>
      {filtered && (
        <div className="af-problem-repair" data-testid="problems-filtered">
          <span>{t('problemsShowing', { shown: items.length, total: all.length })}</span>
          <Button onClick={() => onFilters({ severities: [], sources: [] })}>{t('problemsShowAll')}</Button>
        </div>
      )}
      {precheck && prechecks && (
        <div className="af-problem-repair" data-testid="problem-precheck">
          <span lang="en">{prechecks.interpretation(precheck.code)}</span>
          {precheck.requirement && (
            <Button onClick={() => prechecks.onOpen(precheck.requirement ?? '')}>{t('problemOpenGuideline', { id: precheck.requirement })}</Button>
          )}
        </div>
      )}
      {typeof findingId === 'string' && onOpenFinding && (
        <div className="af-problem-repair" data-testid="problem-finding">
          <Button onClick={() => onOpenFinding(findingId)}>{t('problemOpenFinding', { id: findingId })}</Button>
        </div>
      )}
      {term && (
        <div className="af-problem-repair" data-testid="problem-term">
          <Button onClick={() => onOpenTerm(term.id)}>{t('problemOpenTerm')}</Button>
        </div>
      )}
      {picked && offered.length === 1 && (
        // The button is the repair: it says what it does (R8).
        <div className="af-problem-repair" data-testid="problem-repair">
          <Button loading={busy} unavailable={checking} reason={t('checking')} onClick={() => make(offered[0].repair)}>
            {repairShown(offered[0].repair, named, t)}
          </Button>
        </div>
      )}
      {picked && offered.length > 1 && (
        // Several, as a cycle's lines: a menu of them, so the list stays in
        // view.
        <div className="af-problem-repair" data-testid="problem-repair">
          <Menu
            label={t('repairs')}
            trigger={
              <Button icon={<ChevronDown />} loading={busy} unavailable={checking} reason={t('checking')}>
                {t('repair')}
              </Button>
            }
            onAction={(id) => {
              const chosen = offered[Number(id)];
              if (chosen) make(chosen.repair);
            }}
          >
            {offered.map(({ repair }, index) => (
              // DATUM opens no menu from a trigger at work or unavailable (lasrod/datum-ui#225), but one
              // open as a check starts stays open (lasrod/datum-ui#245): its items say why they do nothing then.
              <MenuItem key={index} id={String(index)} textValue={repairText(repair, named, t)} unavailable={checking} reason={t('checking')}>
                {repairShown(repair, named, t)}
              </MenuItem>
            ))}
          </Menu>
        </div>
      )}
      {picked && refused && (
        // None can be made here: Repair is there, unavailable, and says why
        // when it is tried (PP4, UT4).
        <div className="af-problem-repair" data-testid="problem-repair-refused">
          <Button unavailable reason={refusedText(refused)}>
            {t('repair')}
          </Button>
        </div>
      )}
      {items.length === 0 ? (
        <p className="datum-meta af-dock-empty" tabIndex={-1} data-testid="problems-none-shown">
          {t('problemsNoneShown')}
        </p>
      ) : (
        <ListBox
          label={t('problems')}
          className={checkingClass(freshness, 'af-problems')}
          items={items}
          value={value}
          onChange={(row) => {
            setChosen({ revision: problems.revision, row });
            const problem = problems.problems[Number(row)];
            const first = problem?.elements[0];
            if (problem && first) onShow(first.id, problem);
          }}
        />
      )}
    </div>
  );
}

function Mark({ problem, t }: { problem: Problem; t: T }) {
  const { icon: Icon, name } = MARKS[problem.severity];
  return (
    <span className="af-problem-mark" data-severity={problem.severity} role="img" aria-label={t(name)} title={t(name)}>
      <Icon aria-hidden size="1em" />
    </span>
  );
}

/** Whether an edit's answer says it applied: a text's outcome, or a glossary edit's. */
function applied(answer: unknown): boolean {
  if (answer === 'applied') return true;
  return typeof answer === 'object' && answer !== null && (answer as { outcome?: unknown }).outcome === 'applied';
}

/** What `repairRefusal` gives the repair of AF-LANG-001 while a proposal is shown: a message key, not a core code. */
export const UNTAGGED_IN_PROPOSAL = 'exportSvgProposalOpen';

/**
 * Why a repair cannot be made, null when it can: the core's refusal, or,
 * for the dialog that tags the texts with no language (#1307), a proposal
 * shown, as Edit ▸ Set language of untagged texts… was off then (#1195).
 */
export function repairRefusal(repair: ProblemRepair, proposalOpen: boolean): string | null {
  if (repair.kind === 'tagUntagged') return proposalOpen ? UNTAGGED_IN_PROPOSAL : null;
  return repair.kind === 'makeContext' ? null : repair.refusal;
}

/** The name an AF-REG-003 problem gives its resource, or null when it has none. */
export function problemName(problem: Problem): string | null {
  const named = problem.arguments.find((argument) => argument.name === 'name')?.value;
  return named?.type === 'text' && named.value !== '' ? named.value : null;
}

/** The language of the name `problemName` gives (#1190): null for none. */
export function problemNameLanguage(problem: Problem): string | null | undefined {
  return problem.arguments.find((argument) => argument.name === 'name')?.language;
}

/**
 * A node of a problem by its identifier; a choice, which shows none, by the
 * Goal above it among the problem's nodes, as a ball on the line into it is
 * named (G5-Q1): "G1’s choice".
 */
export function problemElementName(elements: readonly ProblemElement[], id: string, t: T): string {
  const element = elements.find((each) => each.id === id);
  if (element?.kind === 'choice') {
    const goal = elements.find((each) => each.id !== id && each.kind === 'goal' && each.identifier);
    if (goal?.identifier) return t('choiceName', { identifier: goal.identifier });
  }
  return element?.identifier ?? id;
}

/** What a repair does, naming nodes by their identifiers. */
export function repairText(repair: ProblemRepair, named: (id: string) => string, t: T): string {
  const { text, quoted } = repairWords(repair, named, t);
  return unslotted(text, quoted);
}

/** What a repair does on the page: a node's name it quotes in its language (#1190). */
export function repairShown(repair: ProblemRepair, named: (id: string) => string, t: T): ReactNode {
  const { text, quoted } = repairWords(repair, named, t);
  return quoting(text, quoted);
}

/** What a repair does, each case's text it quotes held by its slot. */
function repairWords(repair: ProblemRepair, named: (id: string) => string, t: T): { text: string; quoted: Quoted[] } {
  if (repair.kind === 'renumber') {
    // Each by its name, in its language: the others all read as the identifier they share.
    const quoted: Quoted[] = [];
    const identifiers = repair.given
      .map((node) => {
        if (!node.name) return node.identifier;
        quoted.push({ text: node.name, language: node.nameLanguage });
        return t('renumberedAs', { name: slot(quoted.length - 1), identifier: node.identifier });
      })
      .join(t('listSeparator'));
    return { text: t('repairRenumber', { identifier: named(repair.nodes[0] ?? ''), identifiers }), quoted };
  }
  return { text: repairPlain(repair, named, t), quoted: [] };
}

/** What a repair that quotes no case text does. */
function repairPlain(repair: Exclude<ProblemRepair, { kind: 'renumber' }>, named: (id: string) => string, t: T): string {
  switch (repair.kind) {
    case 'makeContext':
      return t('repairJoin', { identifier: named(repair.element) });
    case 'removeLine':
      return t('repairRemoveLine', { from: named(repair.from), to: named(repair.to) });
    case 'clearUndeveloped':
      return t('repairClearUndeveloped', { identifier: named(repair.element) });
    case 'markUninstantiated':
      return t('repairMarkUninstantiated', { identifier: named(repair.element) });
    case 'removeLabel':
      return t(repair.marks ? 'repairRemoveLabelMarks' : 'repairRemoveLabel', { from: named(repair.from), to: named(repair.to) });
    case 'removeBall':
      return t(repair.labelled ? 'repairRemoveBallLabelled' : 'repairRemoveBall', { from: named(repair.from), to: named(repair.to) });
    case 'clearLabel':
      return t('repairClearLabel', { identifier: named(repair.element) });
    case 'clearAwayText':
      return t('repairClearAwayText', { identifier: named(repair.element) });
    case 'removeAway':
      return t('repairRemoveAway', { identifier: named(repair.element) });
    case 'foldStrategy':
      return t('repairFoldStrategy', { strategy: named(repair.strategy), goal: repair.goalIdentifier ?? named(repair.goal ?? '') });
    case 'removeResource':
      // Nothing draws a resource: it is named as its problem names it.
      return t('repairRemoveResource');
    case 'declareParameter':
      return t('repairDeclareParameter', { token: repair.token });
    case 'removeParameter':
      return t('repairRemoveParameter', { token: repair.token });
    case 'tagUntagged':
      // AF-LANG-001 (#1307): the dialog that asks the language, named as it is.
      return t('untaggedMenu');
  }
}
