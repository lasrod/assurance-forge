// The filters of Find (#1918, step 5 of docs/roadmap/find.md): one menu with a
// list of values for each, and a button for each value chosen, which removes
// it. A filter stays until it is removed, whatever is typed or selected, and
// one whose module or element is gone stays too: dropped, it would silently
// widen the search.

import { useLayoutEffect, useRef, type ReactNode } from 'react';

import type { FindFilters, FindKind, FindState as StateKind } from '../core/Core';
import { Button, languageName, Menu, MenuItem, MenuSection, MenuSeparator, Submenu, Toolbar, X } from '../design';
import type { MessageKey } from '../i18n/messages';
import { quoting, slot } from '../shared/caseText';
import type { Say } from '../shared/nodeNames';
import { filterCount, LISTS, NO_FILTERS, type FilterList, type FindState } from './finder';
import { findKindName } from './results';

const STATES: Record<StateKind, MessageKey> = {
  undeveloped: 'legendUndeveloped',
  supportedByContract: 'legendSupportedByContract',
  uninstantiated: 'legendUninstantiated',
  defeated: 'legendDefeated',
};

const NAMES: Record<FilterList, MessageKey> = { kinds: 'findListType', states: 'findListState', modules: 'findListModule', languages: 'findListLanguage', under: 'findListUnder' };

interface Value {
  id: string;
  name: string;
  /** The `lang` of a name that is the case's own text. */
  language?: string | null;
  count: number;
}

/** A value and its count, the name in its own language. */
function offeredWords({ name, language, count }: Value, t: Say): ReactNode {
  if (language === undefined) return t('findOffered', { name, count });
  return quoting(t('findOffered', { name: slot(0), count }), [{ text: name, language }]);
}

export interface FilterBarProps {
  state: FindState;
  t: Say;
  language: string;
  moduleLanguage: (id: string) => string | null;
  /** The filters chosen now, and what to say of the change, where the filters left do not say it. */
  onFilter: (filters: FindFilters, words?: string) => void;
  onChoosing: (open: boolean) => void;
}

export function FilterBar({ state, t, language, moduleLanguage, onFilter, onChoosing }: FilterBarProps) {
  const { filters, lists, names } = state;
  const chosen = filterCount(filters);
  const bar = useRef<HTMLDivElement>(null);
  // The place of the filter just removed: the one there now takes the focus.
  const left = useRef<number | null>(null);
  useLayoutEffect(() => {
    const at = left.current;
    if (at === null) return;
    left.current = null;
    const buttons = [...(bar.current?.querySelectorAll<HTMLElement>('.datum-button') ?? [])];
    // The first is Filter itself.
    (buttons[at + 1] ?? buttons.at(-1))?.focus();
  }, [filters]);

  /** What a value is called: in the menu, and beside it once chosen. */
  const nameOf = (list: FilterList, id: string): string => {
    if (list === 'kinds') return findKindName(id as FindKind, t);
    if (list === 'states') return t(STATES[id as StateKind]);
    if (list === 'languages') return languageName(id, language);
    return names[id] ?? id;
  };
  const isGone = (list: FilterList, id: string) => (list === 'modules' || list === 'under') && (state.answer?.found.gone.includes(id) ?? false);
  // A module may be called what a type or a state is, and a language is a name alone: their list is said.
  const saidOf = (list: FilterList, name: string) =>
    list === 'under' ? t('findUnder', { ids: name }) : list === 'modules' ? t('findInModule', { name }) : list === 'languages' ? t('findInLanguage', { name }) : name;
  const plainOf = (list: FilterList, id: string) => saidOf(list, nameOf(list, id));
  const offeredIn = (list: FilterList): Value[] => {
    if (lists === null) return [];
    if (list === 'kinds') return lists.kinds.map(({ kind, count }) => ({ id: kind, name: nameOf(list, kind), count }));
    if (list === 'states') return lists.states.map(({ state: id, count }) => ({ id, name: nameOf(list, id), count }));
    if (list === 'modules') return lists.modules.map(({ module, count }) => ({ id: module.id, name: module.identifier, language: moduleLanguage(module.id), count }));
    if (list === 'languages') return lists.languages.map(({ language: id, count }) => ({ id, name: nameOf(list, id), count }));
    return lists.under.map(({ element, count }) => ({ id: element.id, name: t('findUnder', { ids: element.identifier }), count }));
  };
  // One chosen that is gone is still chosen, and is taken away where it was put.
  const valuesOf = (list: FilterList): Value[] => {
    const values = offeredIn(list);
    const gone = (filters[list] as string[]).filter((id) => isGone(list, id) && !values.some((value) => value.id === id));
    return [...values, ...gone.map((id) => ({ id, name: t('findRemovedFilter', { name: plainOf(list, id) }), count: 0 }))];
  };
  const set = (list: FilterList, ids: readonly string[]) => {
    // Kept in the order they were chosen in.
    const kept = (filters[list] as string[]).filter((id) => ids.includes(id));
    onFilter({ ...filters, [list]: [...kept, ...ids.filter((id) => !kept.includes(id))] });
  };

  // One language is no choice, unless it is chosen already.
  const offered = LISTS.filter((list) => (list === 'under' ? true : list === 'languages' ? valuesOf(list).length > 1 || filters.languages.length > 0 : valuesOf(list).length > 0));
  let place = -1;
  return (
    <div ref={bar} data-testid="find-filters">
      <Toolbar label={t('findFilters')} className="af-find-filters">
        <Menu
          label={t('findFilter')}
          onOpenChange={onChoosing}
          trigger={
            <Button aria-label={chosen > 0 ? t('findFilterChosen', { count: chosen }) : undefined}>
              {t('findFilter')}
            </Button>
          }
        >
          {offered.map((list) => {
            const values = valuesOf(list);
            return (
              <Submenu key={list} id={list} label={t(NAMES[list])}>
                {values.length === 0 ? (
                  <MenuItem id="none" unavailable>
                    {t('findSelectFirst')}
                  </MenuItem>
                ) : (
                  <MenuSection label={t(NAMES[list])} selection="multiple" selected={filters[list]} onSelectionChange={(ids) => set(list, ids)}>
                    {values.map((value) => (
                      <MenuItem key={value.id} id={value.id} textValue={t('findOffered', { name: value.name, count: value.count })}>
                        {offeredWords(value, t)}
                      </MenuItem>
                    ))}
                  </MenuSection>
                )}
              </Submenu>
            );
          })}
          {chosen > 0 && <MenuSeparator />}
          {chosen > 0 && (
            <MenuItem id="clear" onAction={() => onFilter(NO_FILTERS)}>
              {t('findClearFilters')}
            </MenuItem>
          )}
        </Menu>
        {/* These alone scroll: Filter stays in sight (DATUM's toolbar never scrolls a control away). */}
        {chosen > 0 && (
          <div className="af-find-chosen">
            {LISTS.flatMap((list) =>
              filters[list].map((id) => {
                place += 1;
                const at = place;
                const plain = plainOf(list, id);
                const name = isGone(list, id) ? t('findRemovedFilter', { name: plain }) : plain;
                return (
                  <Button
                    key={`${list} ${id}`}
                    wrap
                    icon={<X />}
                    onClick={() => {
                      left.current = at;
                      onFilter({ ...filters, [list]: (filters[list] as string[]).filter((each) => each !== id) }, t('findFilterRemoved', { name: plain }));
                    }}
                  >
                    {list === 'modules' && !isGone(list, id) ? quoting(saidOf(list, slot(0)), [{ text: nameOf(list, id), language: moduleLanguage(id) }]) : name}
                    <span className="af-visually-hidden">{t('findRemoveFilter')}</span>
                  </Button>
                );
              }),
            )}
          </div>
        )}
      </Toolbar>
    </div>
  );
}
