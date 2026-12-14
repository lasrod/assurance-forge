// The Glossary tab of the bottom dock (milestone 3, step 1, G2): the case's
// terms, grouped by package, and its categories, with the selected one's
// details beside them. Terms and categories are added, changed and removed
// here, each one command. What is removed while something still uses it is
// refused, and the refusal names what uses it (L9). The list and the detail
// are side by side; in a narrow dock, one at a time.

import { useEffect, useRef, useState, type KeyboardEvent } from 'react';
import type { EditLanguages, Glossary, GlossaryCategory, GlossaryPackage, GlossaryTerm, GlossaryUse, GlossaryUses, TermField } from './core/Core';
import {
  Button,
  ChevronLeft,
  CircleX,
  Dialog,
  Field,
  HelpTip,
  ListBox,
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
} from './design';
import type { Language, MessageKey } from './i18n/messages';
import { caseText } from './caseText';
import { refusalText } from './addMenu';
import { applyShortcut } from './shortcuts';
import { TextProperty } from './TextProperty';
import { NameInLanguages, TextInLanguages } from './LanguageFields';
import { LANGUAGES_UNKNOWN } from './languages';
import type { TextOutcome } from './textDraft';
import type { GlossaryAnswer } from './useDocument';
import { actionable, type Freshness } from './checking';
import { CheckingNote, checkingClass } from './CheckingNote';
import { useRefusalFocus } from './refusalFocus';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** What the list shows. */
export type GlossaryMode = 'terms' | 'categories';

/** A row of the list: a package, a term or a category, by SACM id. */
type Row = `p:${string}` | `t:${string}` | `c:${string}`;

/** How many uses a refusal names before it says how many more. */
const NAMED_USES = 5;

export interface GlossaryActions {
  /** `newGlossary` when the file has none: one is made for the term, and the status says so. */
  addTerm: (packageId: string | null, name: string, text: string, newGlossary: boolean) => Promise<GlossaryAnswer>;
  /** A definition in `language`, one of the two (LG2); a name taking it (LG6). `onMade` hears the revision it made. */
  setTermText: (id: string, field: TermField, text: string, language: string, onMade?: (revision: number) => void) => Promise<TextOutcome>;
  setTermCategories: (id: string, categories: string[]) => Promise<GlossaryAnswer>;
  /** `name` in `language`, for the status (#1190). */
  removeTerm: (id: string, name: string, language?: string | null) => Promise<GlossaryAnswer>;
  addCategory: (packageId: string | null, name: string) => Promise<GlossaryAnswer>;
  /** The name taking `language` (LG6); `onMade` hears the revision it made. */
  setCategoryName: (id: string, name: string, language: string, onMade?: (revision: number) => void) => Promise<TextOutcome>;
  removeCategory: (id: string, name: string, language?: string | null) => Promise<GlossaryAnswer>;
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

/** A term as the list and the status name it: its name, or its text when it has none (L2). */
export function termLabel(term: GlossaryTerm): string {
  return term.name ?? term.value;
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
export function categoryChoices(term: GlossaryTerm, pkg: GlossaryPackage, packages: readonly GlossaryPackage[]): CategoryChoice[] {
  const choice = (category: GlossaryCategory): CategoryChoice =>
    category.name !== null ? { id: category.id, name: category.name, language: category.nameLanguage } : { id: category.id, name: category.id, language: undefined };
  const others = term.categories
    .filter((each) => !pkg.categories.some((own) => own.id === each.id))
    .map((each) => {
      const found = packages.flatMap((held) => held.categories).find((category) => category.id === each.id);
      // Not in the glossary shown: its name as the term gives it, in a language not known.
      return found ? choice(found) : { id: each.id, name: each.name, language: each.name === each.id ? undefined : null };
    });
  return [...pkg.categories.map(choice), ...others];
}

/** The language of `termLabel` (#1171): its name's; a term's text is in no language (LG7). */
export function termLabelLanguage(term: GlossaryTerm): string | null | undefined {
  return term.name !== null ? term.nameLanguage : null;
}

/** A term to show in the Glossary tab, once. */
export interface GlossaryReveal {
  term: string;
  focus: boolean;
}

export function GlossaryPanel({
  glossary,
  language,
  t,
  mode,
  onMode,
  selected,
  onSelect,
  actions,
  reveal = null,
  onRevealed,
  freshness = 'current',
  languages,
  onUndo = () => {},
}: {
  glossary: Glossary | null;
  language: Language;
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
  /**
   * Whether the glossary is of the revision on screen: while it is made
   * again, nothing is added or removed from it, nor a term's categories
   * chosen from it (RS10). Its texts can still be typed: each is the
   * element's whole text, and is sent to the core as the case is then.
   */
  freshness?: Freshness;
  /** The case's two languages and the others it holds (LG2, LG4); English alone when not given. */
  languages?: EditLanguages | null;
  /** Takes back the edit that made `revision`: a name's language replaced says so with Undo. */
  onUndo?: (revision: number) => unknown;
}) {
  const langs = languages ?? LANGUAGES_UNKNOWN;
  const acting = actionable(freshness);
  const checking = freshness === 'checking';
  const packages = glossary?.packages ?? [];
  const addable = packages.filter((pkg) => pkg.addable);
  const terms = packages.flatMap((pkg) => pkg.terms.map((term) => ({ term, pkg })));
  const categories = packages.flatMap((pkg) => pkg.categories.map((category) => ({ category, pkg })));
  const term = terms.find((entry) => entry.term.id === selected) ?? null;
  const category = categories.find((entry) => entry.category.id === selected) ?? null;
  const pkg = packages.find((entry) => entry.id === selected) ?? null;
  const separator = language === 'ja' ? '、' : ', ';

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
              [each.parameter ? t('glossaryParameter') : null, each.categories.map((named) => named.name).join(separator) || null]
                .filter((part) => part !== null)
                .join(' · ') || undefined,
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
  useEffect(() => {
    if (!focusRow) return;
    const shown = list.current?.querySelector<HTMLElement>(`[data-value="t:${CSS.escape(focusRow)}"]`);
    if (!shown && focusHolder && closed.has(focusHolder.id)) return;
    setFocusRow(null);
    if (shown && shown.getClientRects().length > 0) {
      shown.scrollIntoView?.({ block: 'nearest' });
      shown.focus();
    } else detail.current?.querySelector<HTMLElement>('.af-glossary-back')?.focus();
  }, [focusRow, focusHolder, closed, pane]);

  // A removal refused because something uses it: shown by its subject until
  // the selection or the revision changes.
  const [inUse, setInUse] = useState<{ element: string; uses: GlossaryUse[]; revision: number } | null>(null);
  const shownInUse = inUse && inUse.element === selected && inUse.revision === glossary?.revision ? inUse : null;

  // A field to focus once the element just made is shown.
  const [focus, setFocus] = useState<{ id: string; field: string } | null>(null);
  useEffect(() => {
    if (!focus || focus.id !== selected) return;
    const field = detail.current?.querySelector<HTMLInputElement | HTMLTextAreaElement>(`[data-testid="${focus.field}"]`);
    if (!field) return;
    field.focus();
    field.select();
    setFocus(null);
  }, [focus, selected, glossary]);

  // Where an add goes (L1): the package chosen, the selected element's, or
  // the file's one; null when the file has none, or several and none chosen.
  const chosen = (pkg?.addable ? pkg : null) ?? (term?.pkg.addable ? term.pkg : null) ?? (category?.pkg.addable ? category.pkg : null);
  const place = chosen ?? (addable.length === 1 ? addable[0] : null);
  const mustAsk = place === null && addable.length > 1;

  const [adding, setAdding] = useState(false);
  // How many times Add a term was opened: an add of an earlier one leaves this one, and what is typed in it, open.
  const openings = useRef(0);
  const openAdd = () => {
    if (!acting) return;
    openings.current += 1;
    setAdding(true);
  };
  const addCategory = (packageId: string | null) => {
    if (!acting) return;
    const taken = packages.find((entry) => entry.id === packageId)?.categories.map((each) => each.name) ?? [];
    void actions.addCategory(packageId, freshName(t('glossaryNewCategory'), taken)).then((answer) => {
      if (!answer.element) return;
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
    if (event.key === 'Delete' && removable) {
      event.preventDefault();
      remove();
    } else if ((event.key === 'Enter' || event.key === 'F2') && selected) {
      event.preventDefault();
      setPane('detail');
      // After the detail is shown: its first field.
      requestAnimationFrame(() => detail.current?.querySelector<HTMLElement>('input, textarea')?.focus());
    }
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
        <span className="af-glossary-actions">
          {mode === 'terms' ? (
            <Button icon={<Plus />} onClick={openAdd} unavailable={checking} data-testid="glossary-add">
              {t('glossaryAddTerm')}
            </Button>
          ) : mustAsk ? (
            <Menu label={t('glossaryChoosePackage')} trigger={
                <Button icon={<Plus />} unavailable={checking} data-testid="glossary-add">
                  {t('glossaryAddCategory')}
                </Button>
              } onAction={addCategory}>
              {addable.map((entry) => (
                <MenuItem key={entry.id} id={entry.id} textValue={entry.name ?? t('glossaryPackageUnnamed')}>
                  {entry.name !== null ? caseText(entry.name, entry.nameLanguage) : t('glossaryPackageUnnamed')}
                </MenuItem>
              ))}
            </Menu>
          ) : (
            <Button icon={<Plus />} onClick={() => addCategory(place?.id ?? null)} unavailable={checking} data-testid="glossary-add">
              {t('glossaryAddCategory')}
            </Button>
          )}
          <Button icon={<Trash2 />} onClick={remove} unavailable={!removable || checking} data-testid="glossary-remove">
            {t('remove')}
          </Button>
        </span>
        <CheckingNote freshness={freshness} t={t} />
      </div>
      <div className="af-glossary-body">
        <div
          className={checkingClass(freshness, 'af-glossary-list')}
          ref={list}
          onKeyDown={onListKey}
          onDoubleClick={() => selected && setPane('detail')}
          data-testid="glossary-list"
        >
          {empty ? (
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
          if (event.key === 'Escape' && pane === 'detail' && !(event.target instanceof HTMLInputElement || event.target instanceof HTMLTextAreaElement)) setPane('list');
        }}>
          <Button variant="ghost" icon={<ChevronLeft />} className="af-glossary-back" onClick={() => setPane('list')}>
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
          {mode === 'terms' && term ? (
            <TermDetail term={term.term} pkg={term.pkg} packages={glossary?.packages ?? []} t={t} separator={separator} actions={actions} revision={glossary?.revision ?? 0} acting={acting} languages={langs} onUndo={onUndo} onManage={() => {
              onMode('categories');
              onSelect(term.pkg.id);
            }} />
          ) : mode === 'categories' && category ? (
            <div className="af-text-properties" key={category.category.id}>
              <NameInLanguages
                label={t('glossaryName')}
                name={category.category.name}
                nameLanguage={category.category.nameLanguage}
                languages={langs}
                t={t}
                revision={glossary?.revision ?? 0}
                onCommit={(text, language, onMade) => actions.setCategoryName(category.category.id, text, language, onMade)}
                onUndo={onUndo}
                hint={t('fieldHint')}
                data-testid="glossary-category-name"
              />
              <div className="af-text-property">
                <span className="af-text-label">{t('glossaryCategoryUses')}</span>
                <p className="af-text-value" data-testid="glossary-category-uses">{category.category.uses}</p>
              </div>
            </div>
          ) : (
            !empty && <p className="datum-meta af-dock-empty">{t(mode === 'terms' ? 'glossaryChoose' : 'glossaryChooseCategory')}</p>
          )}
        </div>
      </div>
      <AddTermDialog
        open={adding}
        t={t}
        place={place}
        ask={mustAsk ? addable : null}
        checking={checking}
        onCancel={() => setAdding(false)}
        onAdd={async (packageId, name, text) => {
          // With no glossary in the file, one is made: said after (DG3).
          const opening = openings.current;
          const answer = await actions.addTerm(packageId, name, text, addable.length === 0);
          if (answer.element) {
            if (opening !== openings.current) return null;
            setAdding(false);
            onSelect(answer.element);
            setPane('detail');
            setFocus({ id: answer.element, field: 'glossary-definition' });
            return null;
          }
          if (answer.outcome !== 'refused') return null;
          return answer.code ? refusalText(answer.code, null, t) : t('glossaryNotAdded');
        }}
      />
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
  languages,
  onUndo,
  onManage,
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
  languages: EditLanguages;
  onUndo: (revision: number) => unknown;
  onManage: () => void;
}) {
  // A text in no language (the term's text, its source) is written as English, which the core accepts.
  const set = (field: TermField) => (text: string, language: string = languages.english) => actions.setTermText(term.id, field, text, language);
  const named = term.categories.map((each) => each.id);
  // The package's categories, then any other the term names.
  const offered = categoryChoices(term, pkg, packages);
  return (
    // Keyed by the term, so a draft never moves to another one.
    <div className="af-text-properties" key={term.id}>
      <NameInLanguages
        label={t('glossaryName')}
        name={term.name}
        nameLanguage={term.nameLanguage}
        languages={languages}
        t={t}
        revision={revision}
        onCommit={(text, language, onMade) => actions.setTermText(term.id, 'name', text, language, onMade)}
        onUndo={onUndo}
        hint={t('fieldHint')}
        data-testid="glossary-name"
      />
      <TextProperty
        label={t('glossaryText')}
        value={term.value}
        of={revision}
        onCommit={set('text')}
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
      {term.kind === 'term' && (
        <TextProperty label={t('glossarySource')} value={term.source ?? ''} of={revision} onCommit={set('source')} hint={t('fieldHint')} data-testid="glossary-source" />
      )}
      <div className="af-text-property">
        <span className="af-text-label">{t('glossaryTermCategories')}</span>
        <span className="af-glossary-categories">
          <span className="af-text-value" data-testid="glossary-term-categories">
            {term.categories.map((each) => each.name).join(separator) || t('glossaryNoCategory')}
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
                    {each.language === undefined ? each.name : caseText(each.name, each.language)}
                  </MenuItem>
                ))}
              </MenuSection>
            )}
            {offered.length > 0 && <MenuSeparator />}
            <MenuItem id="manage">{t('glossaryManageCategories')}</MenuItem>
          </Menu>
        </span>
      </div>
      <div className="af-text-property">
        <span className="af-text-label">{t('glossaryKind')}</span>
        <p className="af-text-value" data-testid="glossary-kind">
          {t(term.parameter ? 'glossaryKindParameter' : term.kind === 'term' ? 'glossaryKindTerm' : 'glossaryKindExpression')}
        </p>
      </div>
    </div>
  );
}

/**
 * Why a term cannot be added yet, as a message key; null when it can: its
 * text not given, then the package not chosen where one is asked for, then
 * the glossary being checked (RS10).
 */
export function addTermMissing(text: string, unchosen: boolean, checking: boolean): MessageKey | null {
  if (text.trim() === '') return 'glossaryTextMissing';
  if (unchosen) return 'glossaryPackageMissing';
  return checking ? 'checking' : null;
}

/**
 * Asks for a new term's text and name, and the package it goes in when the
 * file has several and none is chosen (L1). A refusal is shown on the field,
 * which takes the focus, and the dialog stays. A file with no glossary gets one, said once the
 * term is added.
 */
export function AddTermDialog({
  open,
  t,
  place,
  ask,
  checking,
  onCancel,
  onAdd,
}: {
  open: boolean;
  t: T;
  place: GlossaryPackage | null;
  /** The packages to choose from, or null when there is no question. */
  ask: GlossaryPackage[] | null;
  /** The glossary is being checked: the packages offered may be an older revision's, so nothing is added from them (RS10). */
  checking: boolean;
  onCancel: () => void;
  /** Adds it; answers why it was not added, in words, or null. */
  onAdd: (packageId: string | null, name: string, text: string) => Promise<string | null>;
}) {
  const [text, setText] = useState('');
  const [name, setName] = useState('');
  const [picked, setPicked] = useState<string | null>(null);
  const [refusal, setRefusal] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  // Each opening is a new form: an answer to one closed before it came is not this one's.
  const opening = useRef(0);
  useEffect(() => {
    if (!open) return;
    opening.current += 1;
    setText('');
    setName('');
    setPicked(null);
    setRefusal(null);
    setBusy(false);
  }, [open]);
  const packageId = ask ? picked : (place?.id ?? null);
  const missing = addTermMissing(text, ask !== null && picked === null, checking);
  const { field, action } = useRefusalFocus(busy, refusal);
  const add = () => {
    if (missing !== null || busy) return;
    setBusy(true);
    const asked = opening.current;
    void onAdd(packageId, name, text).then((why) => {
      if (asked !== opening.current) return;
      setBusy(false);
      setRefusal(why);
    });
  };
  return (
    <Dialog
      title={t('glossaryAddTermTitle')}
      open={open}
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
            onClick={add}
            data-testid="add-term-confirm"
          >
            {t('glossaryAddTerm')}
          </Button>
        </>
      )}
    >
      <form
        className="af-glossary-add"
        onSubmit={(event) => {
          event.preventDefault();
          add();
        }}
      >
        <Field
          ref={field}
          label={t('glossaryText')}
          toggletip={<HelpTip label={t('glossaryTextAbout')} text={t('glossaryTextHint')} data-testid="add-term-text-tip" />}
          error={refusal ?? undefined}
          errorLabel={t('severityError')}
          value={text}
          required
          autoFocus
          autoComplete="off"
          onChange={(event) => {
            setText(event.target.value);
            setRefusal(null);
          }}
          data-testid="add-term-text"
        />
        <Field label={t('glossaryName')} value={name} autoComplete="off" onChange={(event) => setName(event.target.value)} data-testid="add-term-name" />
        {ask && (
          <div className="af-glossary-add-package">
            {/* The list's label, seen: its name is the ListBox's own (DG2). */}
            <span className="datum-field-label" aria-hidden>
              {t('glossaryPackage')}
            </span>
            <ListBox
              label={t('glossaryPackage')}
              items={ask.map((entry) => ({ value: entry.id, label: entry.name !== null ? caseText(entry.name, entry.nameLanguage) : t('glossaryPackageUnnamed') }))}
              value={picked}
              onChange={setPicked}
            />
          </div>
        )}
        {/* Enter in a field adds. */}
        <button type="submit" hidden />
      </form>
    </Dialog>
  );
}
