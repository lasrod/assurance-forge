// The Glossary tab of the bottom dock (milestone 3, step 1, G2): the case's
// terms, grouped by package, and its categories, with the selected one's
// details beside them. Terms and categories are added, changed and removed
// here, and glossaries added and renamed (#1602), each one command. What is removed while something still uses it is
// refused, and the refusal names what uses it (L9). The list and the detail
// are side by side; in a narrow dock, one at a time. In a file open
// read-only (a GSN Metamodel file, GF-1), nothing is added, changed or
// removed: the commands are unavailable with the reason, and the detail shows
// the values (#972).

import { Fragment, useEffect, useRef, useState, type KeyboardEvent, type ReactNode } from 'react';
import { flushSync } from 'react-dom';
import { LabelledRow } from '../properties/LabelledRow';
import type { EditLanguages, Glossary, GlossaryCategory, GlossaryPackage, GlossaryTerm, GlossaryUse, GlossaryUses, TermField } from '../core/Core';
import {
  Button,
  ChevronLeft,
  CircleX,
  Menu,
  MenuItem,
  MenuSection,
  MenuSeparator,
  Plus,
  ReferenceLink,
  SegmentedControl,
  Trash2,
  Tree,
  type TreeNode,
} from '../design';
import { translate, type MessageKey } from '../i18n/messages';
import { IN_NO_LANGUAGE, caseText, langOf } from '../shared/caseText';
import { applyShortcut } from '../shell/shortcuts';
import { TextProperty } from '../properties/TextProperty';
import { NameInLanguages, TextInLanguages } from '../properties/LanguageFields';
import { LanguageSwitch } from '../languages/LanguageSwitch';
import { LanguageViewContext, tagOf, type LanguageSide, type LanguageView } from '../languages/languageView';
import { LANGUAGES_UNKNOWN, primary } from '../languages/languages';
import { FIELDS_OF } from '../properties/keptDraft';
import type { TextOutcome } from '../properties/textDraft';
import type { GlossaryAnswer } from '../document/documentState';
import { actionable, type Freshness } from '../shell/checking';
import { CheckingSlot, checkingClass } from '../shell/CheckingNote';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** What the list shows. */
export type GlossaryMode = 'terms' | 'categories';

/** A row of the list: a package, a term or a category, by SACM id. */
type Row = `p:${string}` | `t:${string}` | `c:${string}`;

/** How many uses a refusal names before it says how many more. */
const NAMED_USES = 5;

export interface GlossaryActions {
  /** `newGlossary` when the file has none: one is made for the term, and the status says so. */
  addTerm: (packageId: string | null, text: string, definition: string, language: string, newGlossary: boolean) => Promise<GlossaryAnswer>;
  /** A definition in `language`, one of the two (LG2); a name taking it (LG6). `onMade` hears the revision it made. */
  setTermText: (id: string, field: TermField, text: string, language: string, onMade?: (revision: number) => void) => Promise<TextOutcome>;
  setTermCategories: (id: string, categories: string[]) => Promise<GlossaryAnswer>;
  /** `name` in `language`, for the status (#1190). */
  removeTerm: (id: string, name: string, language?: string | null) => Promise<GlossaryAnswer>;
  addCategory: (packageId: string | null, name: string, language: string) => Promise<GlossaryAnswer>;
  /** The name taking `language` (LG6); `onMade` hears the revision it made. */
  setCategoryName: (id: string, name: string, language: string, onMade?: (revision: number) => void) => Promise<TextOutcome>;
  removeCategory: (id: string, name: string, language?: string | null) => Promise<GlossaryAnswer>;
  /** A glossary renamed, as `pkg` shows it (W111); the name taking `language` (LG6). */
  setGlossaryName: (pkg: GlossaryPackage, name: string, language: string, onMade?: (revision: number) => void) => Promise<TextOutcome>;
  uses: (id: string) => Promise<GlossaryUses | null>;
  /** Shows the node with this SACM id, as the Problems panel does. */
  showNode: (id: string) => void;
}

/**
 * A new category's name: `base`, or `base 2`, `base 3`… when a category of
 * the package it goes in has it (W42 refuses two alike).
 */
export function freshName(base: string, taken: readonly (string | null)[]): string {
  const names = new Set(taken.map((name) => name?.trim()));
  if (!names.has(base)) return base;
  let n = 2;
  while (names.has(`${base} ${n}`)) n += 1;
  return `${base} ${n}`;
}

/** A term as the list and the status name it: as the statements write it (L2), or its full name when its text is empty, which only another tool writes. */
export function termLabel(term: GlossaryTerm): string {
  return term.value.trim() || (term.name ?? term.value);
}

/** A category a term's menu offers: its name, else its id, and its name's language (undefined for an id, which is no case text). */
export interface CategoryChoice {
  id: string;
  name: string;
  language: string | null | undefined;
}

/**
 * The categories a term's menu offers: its package's, then any other the
 * term names, each looked up in every package of the glossary for its name
 * and language (#1171); one found nowhere by the name the term gives.
 */
export function categoryChoices(term: GlossaryTerm, pkg: Pick<GlossaryPackage, 'categories'>, packages: readonly GlossaryPackage[]): CategoryChoice[] {
  const choice = (category: GlossaryCategory): CategoryChoice =>
    category.name !== null ? { id: category.id, name: category.name, language: category.nameLanguage } : { id: category.id, name: category.id, language: undefined };
  const others = term.categories
    .filter((each) => !pkg.categories.some((own) => own.id === each.id))
    .map((each) => {
      const found = packages.flatMap((held) => held.categories).find((category) => category.id === each.id);
      // Not in the glossary shown: its name as the term gives it, in a language not known, marked unknown.
      return found ? choice(found) : { id: each.id, name: each.name, language: each.name === each.id ? undefined : IN_NO_LANGUAGE };
    });
  return [...pkg.categories.map(choice), ...others];
}

/** The categories a term names, in its own order, each with its name's language as `categoryChoices` finds it (#1609). */
export function termCategories(term: GlossaryTerm, packages: readonly GlossaryPackage[]): CategoryChoice[] {
  const all = categoryChoices(term, { categories: [] }, packages);
  return term.categories.flatMap((each) => all.find((choice) => choice.id === each.id) ?? []);
}

/** Categories' names in a line, each marked with its own language (#1609). */
const categoryName = (each: CategoryChoice) => (each.language === undefined ? each.name : caseText(each.name, each.language));
const categoryNames = (categories: readonly CategoryChoice[], separator: string): ReactNode =>
  categories.map((each, index) => (
    <Fragment key={each.id}>
      {index > 0 && separator}
      {categoryName(each)}
    </Fragment>
  ));

/** The language of `termLabel` (#1171): none for a term's text (LG7); its name's where that stands in for it. */
export function termLabelLanguage(term: GlossaryTerm): string | null | undefined {
  return term.value.trim() || term.name === null ? IN_NO_LANGUAGE : term.nameLanguage;
}

/**
 * Where an add goes (L1): the glossary selected, the selected element's, or
 * the file's one; null when the file has none, or several and none chosen.
 * `ask` lists the glossaries wherever there are several, so that an add says
 * which it goes to (#1602).
 */
export function termPlace(glossary: Glossary | null, selected: string | null): { place: GlossaryPackage | null; ask: GlossaryPackage[] | null } {
  const addable = (glossary?.packages ?? []).filter((pkg) => pkg.addable);
  const holds = (pkg: GlossaryPackage) => [pkg, ...pkg.terms, ...pkg.categories].some((each) => each.id === selected);
  const place = (selected === null ? undefined : addable.find(holds)) ?? (addable.length === 1 ? addable[0]! : null);
  return { place, ask: addable.length > 1 ? addable : null };
}

/** A term to show in the Glossary tab, once. */
export interface GlossaryReveal {
  term: string;
  focus: boolean;
}

/** A term just added, and the side its definition is still to be written in, or null when it was given one (#1586); or a glossary just added, with null. */
export interface TermMade {
  term: string;
  define: LanguageSide | null;
}

export function GlossaryPanel({
  glossary,
  t,
  mode,
  onMode,
  selected,
  onSelect,
  actions,
  reveal = null,
  onRevealed,
  onAddTerm,
  onAddGlossary,
  made = null,
  onMade,
  freshness = 'current',
  languages,
  languageView,
  onUndo = () => {},
  readOnly = null,
}: {
  glossary: Glossary | null;
  t: T;
  mode: GlossaryMode;
  onMode: (mode: GlossaryMode) => void;
  /** The SACM id of the package, term or category selected. */
  selected: string | null;
  onSelect: (id: string | null) => void;
  actions: GlossaryActions;
  /**
   * A term opened from elsewhere (L5, L6), selected already: shown, its
   * package opened, and focused when `focus`.
   */
  reveal?: GlossaryReveal | null;
  /** The term to reveal has been shown: it is not shown again. */
  onRevealed?: () => void;
  /** Asks for a new term, in a dialog drawn outside the panel (#1243). */
  onAddTerm: () => void;
  /** Asks for a new glossary's name, in a dialog drawn outside the panel (W110). */
  onAddGlossary: () => void;
  /** The term just added, selected already: its row focused, or its definition where that is still to be written. */
  made?: TermMade | null;
  /** The term just added has been taken up: it is not shown again. */
  onMade?: () => void;
  /**
   * Whether the glossary is of the revision on screen: while it is made
   * again, nothing is added or removed from it, nor a term's categories
   * chosen from it (RS10). Its texts can still be typed: each is the
   * element's whole text, and is sent to the core as the case is then.
   */
  freshness?: Freshness;
  /** The case's two languages and the others it holds (LG2, LG4); English alone when not given. */
  languages?: EditLanguages | null;
  /** The language its texts are shown in (#1570): a field for each language of each text when not given. */
  languageView?: LanguageView;
  /** Takes back the edit that made `revision`: a name's language replaced says so with Undo. */
  onUndo?: (revision: number) => unknown;
  /**
   * Why nothing in the file is edited, when nothing is (a GSN Metamodel
   * file, GF-1, #972): adding and removing are unavailable with it, and the
   * detail shows its values, as Element Properties does.
   */
  readOnly?: string | null;
}) {
  const langs = languages ?? LANGUAGES_UNKNOWN;
  const editable = readOnly === null;
  const acting = actionable(freshness) && editable;
  const checking = freshness === 'checking';
  // Unavailable while the glossary is checked, or in a file never edited; the reason the second.
  const held = checking || !editable;
  const heldReason = readOnly ?? t('checking');
  const packages = glossary?.packages ?? [];
  const terms = packages.flatMap((pkg) => pkg.terms.map((term) => ({ term, pkg })));
  const categories = packages.flatMap((pkg) => pkg.categories.map((category) => ({ category, pkg })));
  const term = terms.find((entry) => entry.term.id === selected) ?? null;
  const category = categories.find((entry) => entry.category.id === selected) ?? null;
  const pkg = packages.find((entry) => entry.id === selected) ?? null;
  const separator = t('listSeparator');

  // The list's rows: packages are branches, open unless closed.
  const [closed, setClosed] = useState<ReadonlySet<string>>(new Set());
  const nodes: TreeNode<Row>[] = packages.map((entry) => {
    const children: TreeNode<Row>[] =
      mode === 'terms'
        ? entry.terms.map((each) => ({
            value: `t:${each.id}`,
            label: caseText(termLabel(each), termLabelLanguage(each), termLabel(each)),
            textValue: termLabel(each),
            // A pattern's parameter is marked as one (TP5), before its categories.
            // Its kind apart from the list of its categories, which a category named alike would join.
            meta:
              each.parameter || each.categories.length > 0 ? (
                <>
                  {each.parameter && t('glossaryParameter')}
                  {each.parameter && each.categories.length > 0 && ' · '}
                  {categoryNames(termCategories(each, packages), separator)}
                </>
              ) : undefined,
          }))
        : entry.categories.map((each) => ({
            value: `c:${each.id}`,
            label: each.name !== null ? caseText(each.name, each.nameLanguage, each.name) : each.id,
            textValue: each.name ?? each.id,
            meta: String(each.uses),
          }));
    return {
      value: `p:${entry.id}`,
      label: entry.name !== null ? caseText(entry.name, entry.nameLanguage, entry.name) : t('glossaryPackageUnnamed'),
      textValue: entry.name ?? t('glossaryPackageUnnamed'),
      meta: String(children.length),
      children,
    };
  });
  const expanded = new Set<Row>(packages.filter((entry) => !closed.has(entry.id)).map((entry) => `p:${entry.id}` as Row));
  const row: Row | null = term && mode === 'terms' ? `t:${term.term.id}` : category && mode === 'categories' ? `c:${category.category.id}` : pkg ? `p:${pkg.id}` : null;

  // One pane at a time in a narrow dock: the list, or the detail.
  const [pane, setPane] = useState<'list' | 'detail'>('list');
  const list = useRef<HTMLDivElement>(null);
  const detail = useRef<HTMLDivElement>(null);
  // The selected row is kept in view, whoever chose it.
  useEffect(() => {
    list.current?.querySelector<HTMLElement>('[aria-selected="true"]')?.scrollIntoView?.({ block: 'nearest' });
  }, [row]);

  // A term opened from the canvas or Element Properties: its package open,
  // its detail shown where the panes are one at a time, its row in view, and
  // the focus on it when asked: on its row, or on the way back to the list
  // when the list is not shown.
  const [focusRow, setFocusRow] = useState<string | null>(null);
  const holder = reveal ? packages.find((entry) => entry.terms.some((each) => each.id === reveal.term)) : undefined;
  useEffect(() => {
    if (!reveal || !glossary) return;
    // Handled once: the owner forgets it, so a panel shown again later does
    // not open it again.
    onRevealed?.();
    if (!holder) return;
    setClosed((before) => {
      if (!before.has(holder.id)) return before;
      const next = new Set(before);
      next.delete(holder.id);
      return next;
    });
    setPane('detail');
    list.current?.querySelector<HTMLElement>('[aria-selected="true"]')?.scrollIntoView?.({ block: 'nearest' });
    setFocusRow(reveal.focus ? reveal.term : null);
  }, [reveal, holder, glossary, onRevealed]);
  // Once its row is there: in view, and focused when asked.
  const focusHolder = focusRow ? packages.find((entry) => entry.terms.some((each) => each.id === focusRow)) : undefined;
  // A glossary just added is a row of its own (#1602).
  const focusValue = focusRow && `${packages.some((entry) => entry.id === focusRow) ? 'p' : 't'}:${focusRow}`;
  useEffect(() => {
    if (!focusRow || !focusValue) return;
    const shown = list.current?.querySelector<HTMLElement>(`[data-value="${CSS.escape(focusValue)}"]`);
    if (!shown && focusHolder && closed.has(focusHolder.id)) return;
    setFocusRow(null);
    if (shown && shown.getClientRects().length > 0) {
      shown.scrollIntoView?.({ block: 'nearest' });
      shown.focus();
    } else detail.current?.querySelector<HTMLElement>('.af-glossary-back')?.focus();
  }, [focusRow, focusValue, focusHolder, closed, pane]);

  // A removal refused because something uses it: shown by its subject until
  // the selection or the revision changes.
  const [inUse, setInUse] = useState<{ element: string; uses: GlossaryUse[]; revision: number } | null>(null);
  const shownInUse = inUse && inUse.element === selected && inUse.revision === glossary?.revision ? inUse : null;

  // A field to focus once the element just made is shown.
  const [focus, setFocus] = useState<{ id: string; field: string | null } | null>(null);
  useEffect(() => {
    if (!focus || focus.id !== selected) return;
    // Added with its definition (#1586), nothing waits to be typed: its row,
    // in its package opened, once the glossary holds it.
    if (focus.field === null) {
      const holds = glossary?.packages.find((entry) => entry.id === focus.id || entry.terms.some((each) => each.id === focus.id));
      if (!holds) return;
      setFocus(null);
      setClosed((before) => (before.has(holds.id) ? new Set([...before].filter((id) => id !== holds.id)) : before));
      setFocusRow(focus.id);
      return;
    }
    const field = detail.current?.querySelector<HTMLInputElement | HTMLTextAreaElement>(`[data-testid="${focus.field}"]`);
    if (!field) {
      // Shown without it, the switch moved meanwhile: not taken later, when the switch is on it again (#1570).
      if (glossary?.packages.some((entry) => [...entry.terms, ...entry.categories].some((each) => each.id === focus.id))) setFocus(null);
      return;
    }
    setFocus(null);
    field.focus();
    field.select();
  }, [focus, selected, glossary, languageView]);

  useEffect(() => {
    if (made === null) return;
    setPane('detail');
    // The switch follows to the language the definition is asked in (#1570).
    if (made.define !== null && languageView && languageView.on !== made.define) languageView.choose(made.define);
    setFocus({ id: made.term, field: made.define === null ? null : made.define === 'second' ? 'glossary-definition-second' : 'glossary-definition' });
    onMade?.();
  }, [made, onMade, languageView]);

  const { place, ask } = termPlace(glossary, selected);
  // Asked only where none is selected: a category added is shown in its glossary at once.
  const places = place === null ? ask : null;
  const addCategory = (packageId: string | null) => {
    if (!acting) return;
    const taken = packages.find((entry) => entry.id === packageId)?.categories.map((each) => each.name) ?? [];
    // Named in the language the switch is on, which its name takes (LG6), in
    // words of that language; where the interface has none, in English, which
    // the switch then follows to.
    const tag = languageView ? tagOf(languageView.on, langs) : langs.english;
    const worded = primary(tag) === 'ja' ? 'ja' : 'en';
    const language = worded === primary(tag) ? tag : langs.english;
    void actions.addCategory(packageId, freshName(translate(worded, 'glossaryNewCategory'), taken), language).then((answer) => {
      if (!answer.element) return;
      if (language !== tag) languageView?.choose('english');
      onSelect(answer.element);
      setPane('detail');
      setFocus({ id: answer.element, field: 'glossary-category-name' });
    });
  };

  const remove = () => {
    if (!acting) return;
    const id = mode === 'terms' ? term?.term.id : category?.category.id;
    if (!id) return;
    const name = term && mode === 'terms' ? termLabel(term.term) : (category?.category.name ?? id);
    // Its name's language; a category named by its id, none (#1190).
    const language = term && mode === 'terms' ? termLabelLanguage(term.term) : category?.category.name != null ? category.category.nameLanguage : undefined;
    const run = mode === 'terms' ? actions.removeTerm(id, name, language) : actions.removeCategory(id, name, language);
    void run.then(async (answer) => {
      if (answer.outcome === 'applied') {
        // The next of its package takes its place, or the one before, or
        // the package: where an add goes stays where the user was.
        const holder = mode === 'terms' ? term?.pkg : category?.pkg;
        const siblings = holder ? (mode === 'terms' ? holder.terms : holder.categories).map((each) => each.id) : [];
        const at = siblings.indexOf(id);
        onSelect(siblings[at + 1] ?? siblings[at - 1] ?? holder?.id ?? null);
        setInUse(null);
        return;
      }
      if (answer.code !== 'AF-TERM-009') return;
      const found = await actions.uses(id);
      if (found) setInUse({ element: id, uses: found.uses, revision: found.revision });
    });
  };
  const removable = mode === 'terms' ? term !== null : category !== null;

  const onListKey = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.nativeEvent.isComposing || event.target instanceof HTMLInputElement) return;
    if (event.key === 'Delete' && removable && editable) {
      event.preventDefault();
      remove();
    } else if ((event.key === 'Enter' || event.key === 'F2') && selected) {
      event.preventDefault();
      setPane('detail');
      // After the detail is shown: its first field; in a file open read-only, which has none, the way
      // back to the list where the list is no longer shown (#972), else the focus stays in it.
      requestAnimationFrame(() => {
        // A glossary's or a category's name in the other language: shown in it first, as Element Properties' (#1454).
        const held = row?.startsWith('t:') ? null : detail.current?.querySelector<HTMLElement>('[data-testid$="-name-held"][data-side]');
        if (held && languageView) flushSync(() => languageView.choose(held.dataset.side as LanguageSide));
        // Not the choice of the language shown, above it.
        const field = detail.current?.querySelector<HTMLElement>('input:not([type="radio"]), textarea')
          // A name in neither language has no field: the command that replaces it (#1454).
          ?? detail.current?.querySelector<HTMLElement>('[data-testid$="-name-replace"]');
        if (field) field.focus();
        else if (list.current?.getClientRects().length === 0) detail.current?.querySelector<HTMLElement>('.af-glossary-back')?.focus();
      });
    }
  };

  /** Back to the list, where it is shown alone: the focus, which was in the detail, on its selected row. */
  const toList = () => {
    const alone = list.current?.getClientRects().length === 0;
    flushSync(() => setPane('list'));
    if (alone) list.current?.querySelector<HTMLElement>('[aria-selected="true"]')?.focus();
  };

  const select = (value: Row) => {
    onSelect(value.slice(2));
  };

  const empty = mode === 'terms' ? terms.length === 0 : categories.length === 0;
  return (
    <div className="af-glossary" data-pane={pane} data-revision={glossary?.revision} data-testid="glossary-panel">
      <div className="af-glossary-bar">
        <SegmentedControl
          legend={t('glossaryShow')}
          showLegend={false}
          options={[
            { value: 'terms', label: t('glossaryTerms') },
            { value: 'categories', label: t('glossaryCategories') },
          ]}
          value={mode}
          onChange={(next) => {
            onMode(next);
            setPane('list');
          }}
        />
        <CheckingSlot freshness={freshness} t={t} />
        <span className="af-glossary-actions">
          {mode === 'terms' ? (
            <Button icon={<Plus />} onClick={onAddTerm} unavailable={held} reason={heldReason} data-testid="glossary-add">
              {t('glossaryAddTerm')}
            </Button>
          ) : places ? (
            <Menu label={t('glossaryChoosePackage')} trigger={
                <Button icon={<Plus />} unavailable={held} reason={heldReason} data-testid="glossary-add">
                  {t('glossaryAddCategory')}
                </Button>
              } onAction={addCategory}>
              {places.map((entry) => (
                <MenuItem key={entry.id} id={entry.id} textValue={entry.name ?? t('glossaryPackageUnnamed')} unavailable={held} reason={heldReason}>
                  {entry.name !== null ? caseText(entry.name, entry.nameLanguage) : t('glossaryPackageUnnamed')}
                </MenuItem>
              ))}
            </Menu>
          ) : (
            <Button icon={<Plus />} onClick={() => addCategory(place?.id ?? null)} unavailable={held} reason={heldReason} data-testid="glossary-add">
              {t('glossaryAddCategory')}
            </Button>
          )}
          <Button
            icon={<Trash2 />}
            onClick={remove}
            unavailable={!removable || held}
            reason={readOnly ?? t(checking ? 'checking' : mode === 'terms' ? 'glossaryRemoveTermMissing' : 'glossaryRemoveCategoryMissing')}
            data-testid="glossary-remove"
          >
            {t('remove')}
          </Button>
        </span>
      </div>
      <div className="af-glossary-body">
        <div
          className={checkingClass(freshness, 'af-glossary-list')}
          ref={list}
          onKeyDown={onListKey}
          onDoubleClick={() => selected && setPane('detail')}
          data-testid="glossary-list"
        >
          {packages.length === 0 ? (
            <p className="datum-meta af-dock-empty">{t(mode === 'terms' ? 'glossaryNone' : 'glossaryNoCategories')}</p>
          ) : (
            <Tree
              label={t('glossary')}
              nodes={nodes}
              selected={row}
              onSelect={select}
              expanded={expanded}
              onExpandedChange={(open) => setClosed(new Set(packages.filter((entry) => !open.has(`p:${entry.id}`)).map((entry) => entry.id)))}
            />
          )}
        </div>
        <div className="af-glossary-detail" ref={detail} data-testid="glossary-detail" onKeyDown={(event) => {
          // Not from a field, where Escape takes back what is typed; the switch's choices are inputs too.
          if (event.key === 'Escape' && pane === 'detail' && !(event.target as HTMLElement).matches('input:not([type="radio"]), textarea')) toList();
        }}>
          <Button variant="ghost" icon={<ChevronLeft />} className="af-glossary-back" onClick={toList}>
            {t('glossaryBack')}
          </Button>
          {shownInUse && <InUse uses={shownInUse.uses} t={t} separator={separator} onUse={(use) => {
            if (use.kind === 'node') actions.showNode(use.element);
            else if (use.kind === 'term') {
              onMode('terms');
              onSelect(use.element);
            } else if (use.kind === 'category') {
              onMode('categories');
              onSelect(use.element);
            }
          }} />}
          <LanguageViewContext.Provider value={languageView ?? null}>
            {/* Not over a name read only alone, which it would not change. */}
            {languageView && row !== null && (term !== null && mode === 'terms' || editable) && (pkg === null || pkg.addable) && (
              <LanguageSwitch view={languageView} languages={langs} t={t} data-testid="glossary-language-switch" />
            )}
            {mode === 'terms' && term ? (
              <TermDetail term={term.term} pkg={term.pkg} packages={glossary?.packages ?? []} t={t} separator={separator} actions={actions} revision={glossary?.revision ?? 0} acting={acting} editable={editable} languages={langs} onUndo={onUndo} onManage={() => {
                onMode('categories');
                onSelect(term.pkg.id);
              }} onCategory={(id) => {
                onMode('categories');
                onSelect(id);
              }} />
            ) : mode === 'categories' && category ? (
              <div className="af-text-properties" key={category.category.id} {...{ [FIELDS_OF]: category.category.id }}>
                {!editable ? (
                  category.category.name !== null ? (
                    <ValueRow label={t('glossaryName')} text={category.category.name} lang={langOf(category.category.nameLanguage)} data-testid="glossary-category-name" />
                  ) : (
                    // No name: its identifier, said to be one, as Element Properties shows it.
                    <LabelledRow label={t('propertyId')}>
                      <p className="af-text-value" data-mono="" data-testid="glossary-category-id">
                        {category.category.id}
                      </p>
                    </LabelledRow>
                  )
                ) : (
                  <NameInLanguages
                    label={t('glossaryName')}
                    name={category.category.name}
                    nameLanguage={category.category.nameLanguage}
                    holds={category.category.id}
                    languages={langs}
                    t={t}
                    revision={glossary?.revision ?? 0}
                    onCommit={(text, language, onMade) => actions.setCategoryName(category.category.id, text, language, onMade)}
                    onUndo={onUndo}
                    hint={t('fieldHint')}
                    data-testid="glossary-category-name"
                  />
                )}
                <LabelledRow label={t('glossaryCategoryUses')}>
                  <p className="af-text-value" data-testid="glossary-category-uses">{category.category.uses}</p>
                </LabelledRow>
              </div>
            ) : pkg ? (
              // The glossary itself (#1602): its name, and another added beside it.
              <div className="af-text-properties" key={pkg.id} {...{ [FIELDS_OF]: pkg.id }}>
                {editable && pkg.addable ? (
                  <NameInLanguages
                    label={t('glossaryName')}
                    name={pkg.name}
                    nameLanguage={pkg.nameLanguage}
                    holds={pkg.id}
                    languages={langs}
                    t={t}
                    revision={glossary?.revision ?? 0}
                    onCommit={(text, language, onMade) => actions.setGlossaryName(pkg, text, language, onMade)}
                    onUndo={onUndo}
                    hint={t('fieldHint')}
                    data-testid="glossary-package-name"
                  />
                ) : (
                  <ValueRow label={t('glossaryName')} text={pkg.name ?? t('glossaryPackageUnnamed')} lang={pkg.name === null ? undefined : langOf(pkg.nameLanguage)} data-testid="glossary-package-name" />
                )}
                <div className="af-glossary-another">
                  <Button icon={<Plus />} onClick={onAddGlossary} unavailable={held} reason={heldReason} data-testid="glossary-add-package">
                    {t('glossaryAddPackage')}
                  </Button>
                </div>
              </div>
            ) : (
              packages.length > 0 && (
                <p className="datum-meta af-dock-empty">
                  {t(mode === 'terms' ? (empty ? 'glossaryNone' : 'glossaryChoose') : empty ? 'glossaryNoCategories' : 'glossaryChooseCategory')}
                </p>
              )
            )}
          </LanguageViewContext.Provider>
        </div>
      </div>
    </div>
  );
}

/** What still uses an element whose removal was refused (L9): the first few as links. */
function InUse({ uses, t, separator, onUse }: { uses: GlossaryUse[]; t: T; separator: string; onUse: (use: GlossaryUse) => void }) {
  const MARK = '';
  const [before, after] = t('glossaryInUse', { uses: MARK }).split(MARK);
  const named = uses.slice(0, NAMED_USES);
  const words = (use: GlossaryUse) =>
    use.kind === 'node'
      ? use.inText
        ? t('glossaryUseStatement', { identifier: use.label })
        : use.label
      : use.kind === 'term'
        ? t('glossaryUseTerm', { name: use.label })
        : use.kind === 'category'
          ? t('glossaryUseCategory', { name: use.label })
          : t('glossaryUseOther', { id: use.label });
  return (
    <p className="af-glossary-refusal" role="alert" data-testid="glossary-in-use">
      <CircleX aria-hidden="true" />
      <span>
        {before}
        {named.map((use, index) => (
          <span key={`${use.element}-${index}`}>
            {index > 0 && separator}
            {use.kind === 'other' ? words(use) : <ReferenceLink onClick={() => onUse(use)}>{words(use)}</ReferenceLink>}
          </span>
        ))}
        {uses.length > NAMED_USES && `${separator}${t('glossaryInUseMore', { count: uses.length - NAMED_USES })}`}
        {after}
      </span>
    </p>
  );
}

function TermDetail({
  term,
  pkg,
  packages,
  t,
  separator,
  actions,
  revision,
  acting,
  editable,
  languages,
  onUndo,
  onManage,
  onCategory,
}: {
  term: GlossaryTerm;
  pkg: GlossaryPackage;
  /** Every package of the glossary shown, where a category of another is looked up. */
  packages: readonly GlossaryPackage[];
  t: T;
  separator: string;
  actions: GlossaryActions;
  /** The revision of the glossary the texts are of: a field follows a newer one even when its text is the same. */
  revision: number;
  /** Whether the glossary is current: its categories are chosen only then (RS10). */
  acting: boolean;
  /** False in a file never edited (#972): each value shown, nothing to type in or choose. */
  editable: boolean;
  languages: EditLanguages;
  onUndo: (revision: number) => unknown;
  onManage: () => void;
  /** Opens one of the term's categories. */
  onCategory: (id: string) => void;
}) {
  // A text in no language (the term's text, its source) is written as English, which the core accepts.
  const set = (field: TermField) => (text: string, language: string = languages.english) => actions.setTermText(term.id, field, text, language);
  const categories = termCategories(term, packages);
  const kind = (
    <LabelledRow label={t('glossaryKind')}>
      <p className="af-text-value" data-testid="glossary-kind">
        {t(term.parameter ? 'glossaryKindParameter' : term.kind === 'term' ? 'glossaryKindTerm' : 'glossaryKindExpression')}
      </p>
    </LabelledRow>
  );
  if (!editable)
    return (
      // As Element Properties shows a node of such a file: its values, each under its label.
      <div className="af-text-properties" key={term.id}>
        <ValueRow label={t('glossaryText')} text={term.value} lang={IN_NO_LANGUAGE} data-testid="glossary-text" />
        <TextInLanguages label={t('glossaryDefinition')} texts={term.definitionTexts} languages={languages} t={t} onCommit={set('definition')} hint="" multiline readOnly data-testid="glossary-definition" />
        {term.name !== null && <ValueRow label={t('glossaryFullName')} text={term.name} lang={langOf(term.nameLanguage)} data-testid="glossary-name" />}
        {term.kind === 'term' && term.source && <ValueRow label={t('glossarySource')} text={term.source} lang={IN_NO_LANGUAGE} data-testid="glossary-source" />}
        <LabelledRow label={t('glossaryTermCategories')}>
          {/* Nothing to change here, but each category can still be opened. */}
          <p className="af-text-value" data-testid="glossary-term-categories">
            {categories.length === 0
              ? t('glossaryNoCategory')
              : categories.map((each, index) => (
                  <span key={each.id}>
                    {index > 0 && separator}
                    <ReferenceLink onClick={() => onCategory(each.id)}>{categoryName(each)}</ReferenceLink>
                  </span>
                ))}
          </p>
        </LabelledRow>
        {kind}
      </div>
    );
  const named = term.categories.map((each) => each.id);
  // The package's categories, then any other the term names.
  const offered = categoryChoices(term, pkg, packages);
  return (
    // Keyed by the term, so a draft never moves to another one.
    <div className="af-text-properties" key={term.id} {...{ [FIELDS_OF]: term.id }}>
      <TextProperty
        label={t('glossaryText')}
        value={term.value}
        of={revision}
        onCommit={(text) => set('text')(text)}
        hint={`${t('glossaryTextHint')} ${t('fieldHint')}`}
        data-testid="glossary-text"
      />
      <TextInLanguages
        label={t('glossaryDefinition')}
        texts={term.definitionTexts}
        languages={languages}
        t={t}
        of={revision}
        onCommit={set('definition')}
        hint={t('statementHint', { apply: applyShortcut() })}
        multiline
        data-testid="glossary-definition"
      />
      <NameInLanguages
        label={t('glossaryFullName')}
        name={term.name}
        nameLanguage={term.nameLanguage}
        holds={term.id}
        languages={languages}
        t={t}
        revision={revision}
        onCommit={(text, language, onMade) => actions.setTermText(term.id, 'name', text, language, onMade)}
        onUndo={onUndo}
        hint={t('fieldHint')}
        data-testid="glossary-name"
      />
      {term.kind === 'term' && (
        <TextProperty label={t('glossarySource')} value={term.source ?? ''} of={revision} onCommit={(text) => set('source')(text)} hint={t('fieldHint')} data-testid="glossary-source" />
      )}
      <LabelledRow label={t('glossaryTermCategories')}>
        <span className="af-glossary-categories">
          <span className="af-text-value" data-testid="glossary-term-categories">
            {categories.length === 0 ? t('glossaryNoCategory') : categoryNames(categories, separator)}
          </span>
          <Menu
            label={t('glossaryTermCategories')}
            trigger={<Button variant="ghost" data-testid="glossary-categories-menu">{t('glossaryChange')}</Button>}
            onAction={(id) => {
              if (id === 'manage') onManage();
            }}
          >
            {offered.length > 0 && (
              <MenuSection
                label={t('glossaryTermCategories')}
                selection="multiple"
                selected={named}
                onSelectionChange={(next) => {
                  if (!acting) return;
                  // Kept in the order the term names them; a new one last.
                  const ordered = [...named.filter((id) => next.includes(id)), ...next.filter((id) => !named.includes(id))];
                  void actions.setTermCategories(term.id, ordered);
                }}
              >
                {offered.map((each) => (
                  <MenuItem key={each.id} id={each.id} textValue={each.name}>
                    {categoryName(each)}
                  </MenuItem>
                ))}
              </MenuSection>
            )}
            {offered.length > 0 && <MenuSeparator />}
            <MenuItem id="manage">{t('glossaryManageCategories')}</MenuItem>
          </Menu>
        </span>
      </LabelledRow>
      {kind}
    </div>
  );
}

/** A text shown, not edited, under its label: `lang` its language, none for a text in no language. */
function ValueRow({ label, text, lang, 'data-testid': testId }: { label: string; text: string; lang?: string; 'data-testid': string }) {
  return (
    <LabelledRow label={label}>
      <p className="af-text-value" lang={lang} data-testid={testId}>
        {text}
      </p>
    </LabelledRow>
  );
}
