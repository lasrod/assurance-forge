import { useEffect, useRef, useState, type ReactNode } from 'react';
import { quoting, slot, type Quoted } from '../shared/caseText';
import { unslotted } from '../shared/slots';
import type { Problem, ProblemElement, ProblemRepair, ProblemSeverity, Problems } from '../core/Core';
import { heldText, refusalText } from '../diagram/addMenu';
import {
  Button,
  CircleX,
  ContextMenu,
  HelpTip,
  Info,
  ListBox,
  Menu,
  MenuItem,
  MenuSection,
  MenuSeparator,
  Toolbar,
  ToolbarGroup,
  TriangleExclamationPoint,
  useContextMenu,
} from '../design';
import { DEFAULT_FILTERS, SEVERITY_FILTERS, type ProblemFilters, type SeverityFilter } from '../shell/layout';
import type { Language, MessageKey } from '../i18n/messages';
import { problemMeta, problemTip, wordProblem } from '../i18n/problems';
import { problemKind } from '../i18n/problemKinds';
import { problemWords } from './problemWords';
import { actionable, type Freshness } from '../shell/checking';
import { CheckingNote, CheckingSlot, checkingClass } from '../shell/CheckingNote';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** Whether the filters show a problem: its severity on, and its kind, its code, not hidden (PL8, PF2). */
export function shown(problem: Problem, filters: ProblemFilters): boolean {
  return !filters.severities.includes(problem.severity) && !filters.kinds.includes(problem.code);
}

/** `filters` with one severity turned on, or off. */
export function toggled(filters: ProblemFilters, severity: SeverityFilter): ProblemFilters {
  const off = filters.severities.includes(severity);
  return { ...filters, severities: off ? filters.severities.filter((each) => each !== severity) : [...filters.severities, severity] };
}

/** `filters` with the kind `code` hidden (PF2): every problem of that code. */
export function hiding(filters: ProblemFilters, code: string): ProblemFilters {
  return filters.kinds.includes(code) ? filters : { ...filters, kinds: [...filters.kinds, code] };
}

/** `filters` with the kind `code` shown again (PF3). */
export function showing(filters: ProblemFilters, code: string): ProblemFilters {
  return { ...filters, kinds: filters.kinds.filter((each) => each !== code) };
}

/** A kind hidden, as the Hidden kinds menu lists it: how many problems of it this list has, and their severity. */
export interface HiddenKind {
  code: string;
  count: number;
  /** The severity of its problems here; null when it has none here. */
  severity: ProblemSeverity | null;
}

/**
 * The kinds `filters` hides, those with the most problems in `problems`
 * first, then those with none here, which can still be shown again from
 * here (PF3). Equal counts keep the order they were hidden in.
 */
export function hiddenKinds(problems: readonly Problem[], filters: ProblemFilters): HiddenKind[] {
  return filters.kinds
    .map((code) => {
      const of = problems.filter((problem) => problem.code === code);
      return { code, count: of.length, severity: of[0]?.severity ?? null };
    })
    .sort((a, b) => b.count - a.count);
}

const SEVERITY_WORDS: Record<SeverityFilter, MessageKey> = { error: 'filterErrors', warning: 'filterWarnings', info: 'filterInfo' };

/** The one item of a row's menu: every problem of its code hidden (PF2). */
const HIDE_KIND = 'hide-kind';
/** The Hidden kinds menu's items: a kind shown again, by its code after this, or all of them. */
const SHOW_KIND = 'show-kind:';
const SHOW_ALL_KINDS = 'show-all-kinds';

/** A row's value in the list: its problem's place in the whole list, and its code. */
export function rowValue(place: number, problem: Problem): string {
  return `${place}:${problem.code}`;
}

/** The place in the whole list a row's value names. */
export function rowPlace(value: string): number {
  return Number(value.slice(0, value.indexOf(':')));
}

/** The code a row's value names: the kind its menu hides. */
export function rowCode(value: string): string {
  return value.slice(value.indexOf(':') + 1);
}

/** The problem a row's value names, while the list holds it there: none once another is in its place. */
export function rowProblem(problems: readonly Problem[], value: string): Problem | undefined {
  const problem = problems[rowPlace(value)];
  return problem?.code === rowCode(value) ? problem : undefined;
}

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
  warning: { icon: TriangleExclamationPoint, name: 'severityWarning' },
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
  reveal = null,
  onRevealed,
  onChosen,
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
  /** A problem to choose, by its place in the list of `revision`: a mark clicked on the diagram (PL5). */
  reveal?: { revision: number; row: number } | null;
  onRevealed?: () => void;
  /** The problem chosen, by its place in the list, or null. */
  onChosen?: (row: number | null) => void;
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
  // The row a context menu is open for, by its place in the whole list of
  // its revision: it acts on that row without choosing it, so the diagram
  // stays (PF2). Of another revision, it is no row.
  const [menuAt, setMenuAt] = useState<{ revision: number; row: string } | null>(null);
  const shownRevision = useRef<number | null>(null);
  // What a kind hidden or shown again said, for a screen reader: a polite
  // status, each time anew.
  const [said, setSaid] = useState<{ text: string; key: number } | null>(null);
  // Where the focus goes when a kind's change took its control away with
  // it, once the list has settled: to the list first after a hide, to Show
  // all first after a kind is shown again (#860's rule). Never taken from
  // where the user has put it.
  const [regain, setRegain] = useState<{ first: 'list' | 'showAll'; key: number } | null>(null);
  // The rows the list shows, by their places in the whole list: an option's
  // `data-index` is its place among them.
  const shownRows = useRef<readonly string[]>([]);
  // The chosen row, while the list shows it: the row its ⋯ is for.
  const chosenShown = useRef<string | null>(null);
  const rowMenu = useContextMenu({
    onOpen: (request) => {
      // The row under the pointer, or the chosen row's, from its ⋯; none
      // elsewhere, where the browser's own menu stays. The ⋯ under the pointer alone is no row's here.
      const option = request.target.closest<HTMLElement>('[role="option"]');
      const onMore = request.target.closest('.datum-list-row-action:not([data-hover])') !== null;
      const row = option ? shownRows.current[Number(option.dataset.index)] : onMore ? (chosenShown.current ?? undefined) : undefined;
      if (row === undefined) return false;
      setMenuAt({ revision: shownRevision.current ?? -1, row });
      return true;
    },
  });
  // A context menu whose row has gone, or is another problem now, closes:
  // it would act on what it no longer names.
  const staleMenu = useRef(false);
  useEffect(() => {
    if (staleMenu.current && rowMenu.menuProps.open) rowMenu.close();
  });
  useEffect(() => {
    if (!regain) return;
    let frame = requestAnimationFrame(() => {
      frame = requestAnimationFrame(() => {
        const active = document.activeElement;
        if (active && active !== document.body && active.isConnected) return;
        const box = panel.current;
        const list = box?.querySelector<HTMLElement>('[role="listbox"] [role="option"][tabindex="0"], [data-testid="problems-none-shown"]');
        const showAll = box?.querySelector<HTMLElement>('[data-testid="problems-show-all"]');
        const [first, second] = regain.first === 'list' ? [list, showAll] : [showAll, list];
        (first ?? second)?.focus();
      });
    });
    return () => cancelAnimationFrame(frame);
  }, [regain]);
  const chosenNow = chosen !== null && chosen.revision === problems?.revision ? Number.parseInt(chosen.row, 10) : null;
  useEffect(() => onChosen?.(chosenNow), [onChosen, chosenNow]);
  // A problem asked for from the diagram: chosen, and brought into view.
  const [asked, setAsked] = useState<{ revision: number; row: string } | null>(null);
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
    const row = { revision: reveal.revision, row: String(reveal.row) };
    setAsked(row);
    setChosen(row);
    setRevealing(row);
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
  // The lines over the list change with the row chosen, and WebKit moves the
  // list by one's height where another takes its place, after a key has
  // brought its row into view: a row left behind them is brought out again.
  useEffect(() => {
    if (!chosen) return undefined;
    const frame = requestAnimationFrame(() => {
      const row = document.activeElement;
      const head = panel.current?.querySelector('.af-problem-head');
      if (!row || !head || !panel.current?.contains(row) || row.getAttribute('role') !== 'option') return;
      if (row.getBoundingClientRect().top < head.getBoundingClientRect().bottom) row.scrollIntoView({ block: 'nearest' });
    });
    return () => cancelAnimationFrame(frame);
  }, [chosen]);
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
  // One asked for from elsewhere is shown while it is chosen, whatever the filters hide.
  const isAskedFor = (index: number) => asked?.revision === problems.revision && asked.row === chosenRow && Number(asked.row) === index;
  // Each row's value is its place in the whole list and its code
  // (`rowValue`): a row whose problem changes under a menu open on it is
  // another row, so the menu goes with it rather than act on another kind.
  const rows = all.map((problem, index) => ({ problem, value: rowValue(index, problem) })).filter(({ problem }, index) => shown(problem, filters) || isAskedFor(index));
  shownRows.current = rows.map((row) => row.value);
  shownRevision.current = problems.revision;
  const menuRow = menuAt?.revision === problems.revision && shownRows.current.includes(menuAt.row) ? menuAt.row : null;
  staleMenu.current = menuAt !== null && menuRow === null;
  // A row the filters hide is not chosen.
  const value = chosenRow !== null ? (rows.find((row) => rowPlace(row.value) === Number(chosenRow))?.value ?? null) : null;
  chosenShown.current = value;
  const items = rows.map(({ problem, value: row }) => ({
    value: row,
    label: problemWords(problem, language),
    icon: <Mark problem={problem} t={t} />,
    meta: problemMeta(problem, language),
  }));
  const picked = value === null ? undefined : problems.problems[rowPlace(value)];
  const repairs = picked?.repairs ?? [];
  // Where the chosen problem's words leave the standard out, its clause
  // (U8): above the list with what else is offered of it, as an option of a
  // list box holds no control (#1398).
  const clause = picked ? problemTip(picked, language) : null;
  const about = picked && clause && (
    <span className="af-problem-clause">
      {t('problemTipAbout', { code: picked.code })}
      <HelpTip label={t('problemTipAbout', { code: picked.code })} text={clause} data-testid="problem-tip" />
    </span>
  );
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
  const filtered = items.length < all.length;
  const hidden = hiddenKinds(all, filters);
  // A kind hidden, or shown again: the filters kept, and said politely.
  const change = (next: ProblemFilters, words: MessageKey, code: string, first: 'list' | 'showAll') => {
    onFilters(next);
    const count = all.filter((problem) => shown(problem, next)).length;
    const kind = code === '' ? '' : problemKind(code, language);
    setSaid((now) => ({ text: t(words, { kind, code, shown: count, total: all.length }), key: (now?.key ?? 0) + 1 }));
    setRegain((now) => ({ first, key: (now?.key ?? 0) + 1 }));
  };
  // Once its menu has closed and given the focus back: a focus that would
  // go with the row, on the row or its ⋯, is put on the row first, so the
  // list moves it to the row that takes its place, without choosing it
  // (DATUM's decisions/0050). A focus elsewhere stays where it is.
  const hide = (row: string) => {
    // The kind the menu named, from its row's value, never from the list
    // as it is now; a row no longer listed hides nothing.
    const code = rowCode(row);
    if (!shownRows.current.includes(row)) return;
    const next = hiding(filters, code);
    requestAnimationFrame(() =>
      requestAnimationFrame(() => {
        const place = shownRows.current.indexOf(row);
        const option = panel.current?.querySelector<HTMLElement>(`[role="listbox"] [role="option"][data-index="${place}"]`);
        const active = document.activeElement;
        const goes = !active || active === document.body || active === option || active.closest('.datum-list-row-action') !== null;
        if (goes && option) option.focus({ preventScroll: true });
        change(next, 'problemKindHidden', code, 'list');
      }),
    );
  };
  // The menu of a row, from its context menu or its ⋯: the one command,
  // which says what it hides and how many, as data, not as a hint.
  const rowMenuItems = (row: string) => {
    const problem = rowProblem(all, row);
    if (!problem) return null;
    const count = all.filter((each) => each.code === problem.code).length;
    return (
      <MenuItem id={HIDE_KIND} note={t('problemKindCount', { code: problem.code, count })} noteMono>
        {t('problemHideKind')}
      </MenuItem>
    );
  };
  // A row's name for its menu, in words a screen reader says.
  const rowName = (row: string) => {
    const problem = rowProblem(all, row);
    return t('problemMore', { problem: problem ? wordProblem(problem, language) : '' });
  };
  return (
    // A box of no layout of its own, so the list can be found to give it the focus.
    <div className="af-problems-panel" ref={panel}>
      {/* The filters and what they hide stay in view while the list scrolls (PF3): a hidden kind is never forgotten. */}
      <div className="af-problem-head" ref={measuredHead}>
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
                  onClick={() => onFilters(toggled(filters, severity))}
                >
                  {t(SEVERITY_WORDS[severity])} <span className="af-filter-count">{severityCount(severity)}</span>
                </Button>
              );
            })}
          </ToolbarGroup>
          <CheckingSlot freshness={freshness} t={t} />
        </Toolbar>
        {filtered && (
          // How many are shown, what is hidden and the way back, in one line beside the list (PL9, PF3).
          <div className="af-problem-repair" data-testid="problems-filtered">
            <span>{t('problemsShowing', { shown: items.length, total: all.length })}</span>
            <span className="af-problem-filtered-actions">
              {hidden.length > 0 && (
                <Menu
                  label={t('problemHiddenKinds')}
                  placement="bottom end"
                  trigger={
                    <Button data-testid="problems-hidden-kinds">
                      {t('problemHiddenKinds')} <span className="af-filter-count">{hidden.length}</span>
                    </Button>
                  }
                  onAction={(id) => {
                    const chosen = String(id);
                    if (chosen === SHOW_ALL_KINDS) change({ ...filters, kinds: [] }, 'problemKindsShown', '', 'showAll');
                    else if (chosen.startsWith(SHOW_KIND)) {
                      const code = chosen.slice(SHOW_KIND.length);
                      change(showing(filters, code), 'problemKindShown', code, 'showAll');
                    }
                  }}
                >
                  <MenuSection title={t('problemShowAgain')} label={t('problemShowAgain')}>
                    {hidden.map((kind) => {
                      const Icon = kind.severity ? MARKS[kind.severity].icon : null;
                      return (
                        <MenuItem
                          key={kind.code}
                          id={`${SHOW_KIND}${kind.code}`}
                          textValue={problemKind(kind.code, language)}
                          icon={Icon ? <Icon aria-hidden size="1em" className="af-kind-mark" data-severity={kind.severity} /> : undefined}
                          note={t('problemKindCount', { code: kind.code, count: kind.count })}
                          noteMono
                        >
                          {problemKind(kind.code, language)}
                        </MenuItem>
                      );
                    })}
                  </MenuSection>
                  <MenuSeparator />
                  <MenuItem id={SHOW_ALL_KINDS}>{t('problemShowAllKinds')}</MenuItem>
                </Menu>
              )}
              <Button data-testid="problems-show-all" onClick={() => change(DEFAULT_FILTERS, 'problemsAllShown', '', 'list')}>
                {t('problemsShowAll')}
              </Button>
            </span>
          </div>
        )}
        {/* What is offered of the problem chosen, in view while the list scrolls; its clause on the repair's line where there is one. */}
        {about && offered.length === 0 && !refused && <div className="af-problem-repair">{about}</div>}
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
          <div className="af-problem-repair">
            <span data-testid="problem-repair">
              <Button loading={busy} unavailable={checking} reason={t('checking')} onClick={() => make(offered[0].repair)}>
                {repairShown(offered[0].repair, named, t)}
              </Button>
            </span>
            {about}
          </div>
        )}
        {picked && offered.length > 1 && (
          // Several, as a cycle's lines: a menu of them, so the list stays in
          // view.
          <div className="af-problem-repair">
            <span data-testid="problem-repair">
              <Menu
                label={t('repairs')}
                trigger={
                  <Button loading={busy} unavailable={checking} reason={t('checking')}>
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
            </span>
            {about}
          </div>
        )}
        {picked && refused && (
          // None can be made here: Repair is there, unavailable, and says why
          // when it is tried (PP4, UT4).
          <div className="af-problem-repair">
            <span data-testid="problem-repair-refused">
              <Button unavailable reason={refusedText(refused)}>
                {t('repair')}
              </Button>
            </span>
            {about}
          </div>
        )}
      </div>
      {items.length === 0 ? (
        <p className="datum-meta af-dock-empty" tabIndex={-1} data-testid="problems-none-shown">
          {t('problemsNoneShown')}
        </p>
      ) : (
        // The row's menu from a right-click (PF2). The row's ⋯ holds the same,
        // for touch and the Tab key, and is what Shift+F10 and the Menu key
        // open on a row (DATUM 0.6.6).
        <div className="af-problems-rows" {...rowMenu.triggerProps}>
          <ListBox
            label={t('problems')}
            className={checkingClass(freshness, 'af-problems')}
            items={items}
            value={value}
            onChange={(row) => {
              setChosen({ revision: problems.revision, row: String(rowPlace(row)) });
              const problem = problems.problems[rowPlace(row)];
              const first = problem?.elements[0];
              if (problem && first) onShow(first.id, problem);
            }}
            rowAction={{
              label: (item) => rowName(item.value),
              children: (item) => rowMenuItems(item.value),
              onAction: (id, row) => {
                if (String(id) === HIDE_KIND) hide(row);
              },
            }}
          />
        </div>
      )}
      {/* Beside the list, not in it: the menu's keys must not reach the list. */}
      <ContextMenu
        label={menuRow === null ? t('problems') : rowName(menuRow)}
        {...rowMenu.menuProps}
        onAction={(id) => {
          if (String(id) === HIDE_KIND && menuRow !== null) hide(menuRow);
        }}
      >
        {menuRow !== null && rowMenuItems(menuRow)}
      </ContextMenu>
      <span role="status" className="af-visually-hidden" data-testid="problems-said">
        {said && <span key={said.key}>{said.text}</span>}
      </span>
    </div>
  );
}

/** Tells the rows how high the block over them is, so one a key moves to stops under it, not behind it. */
function measuredHead(head: HTMLDivElement | null) {
  if (!head || typeof ResizeObserver === 'undefined') return undefined;
  const panel = head.parentElement;
  const observer = new ResizeObserver(() => panel?.style.setProperty('--af-problem-head', `${head.offsetHeight}px`));
  observer.observe(head);
  return () => observer.disconnect();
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

/** The name an AF-REG-003 or AF-REG-005 problem gives its resource or artifact, or null when it has none. */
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
    case 'removeArtifact':
      // Nor an artifact (W103, #1380).
      return t('repairRemoveArtifact');
    case 'declareParameter':
      return t('repairDeclareParameter', { token: repair.token });
    case 'removeParameter':
      return t('repairRemoveParameter', { token: repair.token });
    case 'tagUntagged':
      // AF-LANG-001 (#1307): the dialog that asks the language, named as it is.
      return t('untaggedMenu');
  }
}
