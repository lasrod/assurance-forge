// The Find panel (#1918, step 3 of docs/roadmap/find.md): a field, what the
// search came to, and the results in groups by why each is there, the most
// certain first. The arrows only move along the results; Enter or a click
// opens one on the diagram. An empty answer says what was looked through and
// what was not, from the answer itself, never "not in the case" (FN13).

import { Fragment, useEffect, useLayoutEffect, useMemo, useRef, useState, type ReactNode, type Ref } from 'react';

import type { FindExcerpt, FindField, FindFilters, FindGroupKind, FindHit, FindNotSearched, Found } from '../core/Core';
import { Button, ChevronLeft, HelpTip, languageCode, ListBox, MarkedText, SearchField, type ListBoxHandle, type ListGroup } from '../design';
import type { MessageKey } from '../i18n/messages';
import { caseText, langOf } from '../shared/caseText';
import { kindName, type Say } from '../shared/nodeNames';
import { CheckingSlot } from '../shell/CheckingNote';
import type { Freshness } from '../shell/checking';
import { FilterBar, type FilterBarProps } from './FilterBar';
import { filterCount, hitCount, MORE, NO_FILTERS, shownOf, type FindState } from './finder';

const GROUPS: Record<FindGroupKind, MessageKey> = { identifier: 'findIdentifier', cites: 'findCites', allWords: 'findAllWords', someWords: 'findSomeWords', filtered: 'findFiltered' };

const FIELDS: Record<FindField, MessageKey> = {
  identifier: 'findFieldIdentifier',
  name: 'findFieldName',
  statement: 'findFieldStatement',
  description: 'findFieldDescription',
  cited: 'findFieldCited',
  location: 'findFieldLocation',
};

const NOT_SEARCHED: Record<FindNotSearched, MessageKey> = {
  linkedContents: 'findLinkedContents',
  uncited: 'findUncited',
  glossary: 'findGlossary',
  modules: 'findModules',
  relationships: 'findRelationships',
  review: 'findReview',
  problems: 'findProblems',
  patternPackages: 'findPatternPackages',
  notDrawn: 'findNotDrawn',
};

/** Words in a list, as each language sets them. */
function list(words: readonly string[], language: string): string {
  return words.join(language === 'ja' ? '、' : ', ');
}

/** What was searched, and what was not, in words, from the answer itself. */
export function scopeWords(found: Found, t: Say, language: string): { searched: string; notSearched: string[] } {
  const fields = list(
    found.searched.map((field) => t(FIELDS[field])),
    language,
  );
  return { searched: t('findElements', { count: found.elements, fields }), notSearched: found.notSearched.map((what) => t(NOT_SEARCHED[what])) };
}

/** What a search came to, in one or two sentences: shown over the results, and said. */
export function outcomeWords(found: Found, t: Say, language: string, filters: FindFilters = NO_FILTERS, names: FindState['names'] = {}): string[] {
  if (found.tooLong) return [];
  const count = hitCount(found);
  const isFiltered = filterCount(filters) > 0;
  const total = found.unfiltered.reduce((sum, group) => sum + group.count, 0);
  const gone = found.gone.map((id) => t('findGone', { id: names[id] ?? id }));
  if (count === 0) {
    if (!isFiltered || (total === 0 && found.nowhere.length > 0)) return [t('findNoMatch'), ...gone];
    return [t('findNoMatchFiltered'), ...(total > 0 ? [t('findWithoutFilters', { count: total })] : []), ...gone];
  }
  const words = [isFiltered && total > 0 ? t('findCountOf', { shown: count, count: total }) : t('findCount', { count })];
  const only = found.groups.length === 1 && found.groups[0]?.kind === 'someWords';
  // Without the filters, another has them all.
  const isElsewhere = found.unfiltered.some((group) => group.kind !== 'someWords');
  if (found.nowhere.length > 0) words.push(t('findNowhere', { words: list(found.nowhere, language) }));
  else if (only) words.push(t(isElsewhere && isFiltered ? 'findNoneWithAllFiltered' : 'findNoneWithAll'));
  return [...words, ...gone];
}

/** Whether nothing was found for the words themselves, so that what was not searched matters: the filters did not cause it. */
function isNothing(found: Found, filters: FindFilters): boolean {
  return !found.tooLong && found.groups.length === 0 && found.unfiltered.length === 0 && (found.nowhere.length > 0 || filterCount(filters) === 0);
}

/** An excerpt, what was found in it marked, in its own language. */
function marked(excerpt: FindExcerpt): ReactNode {
  const pieces = [...(excerpt.startsLate ? [{ text: '…' }] : []), ...excerpt.pieces, ...(excerpt.endsEarly ? [{ text: '…' }] : [])];
  return <MarkedText pieces={pieces} lang={langOf(excerpt.language)} />;
}

/** Whether a text in `language` is read as one of `reads`, the language on screen: one with none is English. */
function isRead(language: string | null, reads: string): boolean {
  const primary = (tag: string) => tag.toLowerCase().split(/[-_]/)[0];
  return primary(language || 'en') === primary(reads);
}

function row(hit: FindHit, t: Say, language: string, reads: string, moduleLanguage: (id: string) => string | null) {
  const { excerpt } = hit;
  const inName = excerpt?.field === 'name';
  const name = inName ? marked(excerpt) : hit.name !== null && hit.name.trim() !== '' && hit.name.trim() !== hit.identifier ? caseText(hit.name, hit.nameLanguage) : null;
  const parents = hit.parents.map((parent) => parent.identifier);
  // `[Braking function]G4` names its module already.
  const module = hit.module && !hit.identifier.startsWith('[') ? caseText(hit.module.identifier, moduleLanguage(hit.module.id)) : null;
  const detail: ReactNode[] = [
    hit.lacks.length > 0 ? t('findLacks', { words: list(hit.lacks, language) }) : null,
    parents.length === 0 ? null : hit.moreParents > 0 ? t('findUnderMore', { ids: list(parents, language), more: hit.moreParents }) : t('findUnder', { ids: list(parents, language) }),
    module,
    excerpt?.field === 'description' ? t('findFurther') : null,
    excerpt?.field === 'cited' ? t('findCited') : excerpt?.field === 'location' ? t('findLocation') : null,
  ].filter((part) => part !== null);
  return {
    value: hit.id,
    label: (
      <>
        <span className="af-find-id">{hit.identifier}</span>
        {name && <> {name}</>}
        {/* Last, so that what is seen is heard as it stands (WCAG 2.5.3). */}
        <span className="af-visually-hidden">, {kindName(hit.kind, t)}</span>
      </>
    ),
    description:
      excerpt && !inName ? (
        <>
          {!isRead(excerpt.language, reads) && <span className="af-find-language">{languageCode(excerpt.language ?? 'en')} </span>}
          {marked(excerpt)}
        </>
      ) : undefined,
    detail:
      detail.length > 0
        ? detail.map((part, at) => (
            <Fragment key={at}>
              {at > 0 && ' · '}
              {part}
            </Fragment>
          ))
        : undefined,
  };
}

export interface FindPanelProps {
  state: FindState;
  t: Say;
  /** The interface's language, and the one the case is read in. */
  language: string;
  reads: string;
  /** A file is open. */
  open: boolean;
  /** Whether the results are of the case as it is now. */
  freshness: Freshness;
  /** The element Back goes to, or "" for a place with none; null with no place left. */
  back: string | null;
  /** There has been a place: Back stays, unavailable once none is left, for it may have the focus. */
  hadPlace: boolean;
  /** The element selected on the diagram: the result opened looks selected only while it is this. */
  selected: string | null;
  /** The language of a module's name, by its id. */
  moduleLanguage: (id: string) => string | null;
  /** F3 was at an end of the results: said there in sight too. */
  ended: string | null;
  fieldRef: Ref<HTMLInputElement>;
  listRef: Ref<ListBoxHandle<string>>;
  onType: (text: string) => void;
  onSearch: (text: string) => void;
  onFilter: FilterBarProps['onFilter'];
  /** The filters' menu opened, or closed. */
  onChoosing: (open: boolean) => void;
  /** Enter in the field: the first result of the text now in it. */
  onFirst: () => void;
  onOpen: (hit: FindHit) => void;
  onMore: (kind: FindGroupKind) => void;
  onBack: () => void;
  /** Escape: out of the panel, which stays. */
  onLeave: () => void;
}

export function FindPanel({ state, t, language, reads, open, freshness, back, hadPlace, selected, moduleLanguage, ended, fieldRef, listRef, onType, onSearch, onFilter, onChoosing, onFirst, onOpen, onMore, onBack, onLeave }: FindPanelProps) {
  const field = useRef<HTMLInputElement | null>(null);
  const results = useRef<ListBoxHandle<string>>(null);
  const found = state.answer?.found ?? null;
  const hits = useMemo(() => new Map((found?.groups ?? []).flatMap((group) => group.hits.map((hit) => [hit.id, hit] as const))), [found]);
  const groups = useMemo<ListGroup<string>[]>(
    () =>
      (found?.groups ?? []).map((group) => {
        const shown = Math.min(shownOf(state, group.kind), group.hits.length);
        const left = group.count - shown;
        return {
          id: group.kind,
          heading: t(GROUPS[group.kind]),
          // The one group's count is the outcome's.
          count: found && found.groups.length > 1 ? group.count : undefined,
          items: group.hits.slice(0, shown).map((hit) => row(hit, t, language, reads, moduleLanguage)),
          more: left > 0 ? { label: t('findMore', { count: Math.min(left, MORE) }), onMore: () => onMore(group.kind) } : undefined,
        };
      }),
    // Only what is shown of the results, not each key typed.
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [found, state.shown, t, language, reads, moduleLanguage, onMore],
  );
  const filters = state.answer?.filters ?? NO_FILTERS;
  const outcome = found ? outcomeWords(found, t, language, filters, state.names) : [];
  const nothing = found !== null && isNothing(found, filters);
  const isFilteredOut = found !== null && !found.tooLong && found.groups.length === 0 && !nothing && filterCount(state.filters) > 0;
  const scope = found && !found.tooLong ? scopeWords(found, t, language) : null;

  // The result opened with F3 from the diagram is kept in view here.
  useEffect(() => {
    if (state.opened !== null) results.current?.reveal(state.opened);
  }, [state.opened]);

  // Another search is read from its first result.
  const scroller = useRef<HTMLDivElement | null>(null);
  const answered = state.answer?.typed ?? null;
  const answeredBy = state.answer?.filters ?? null;
  useLayoutEffect(() => {
    if (scroller.current) scroller.current.scrollTop = 0;
  }, [answered, answeredBy]);

  // The results gone from under the focus, by an edit say, the field takes it.
  const inResults = useRef(false);
  const hasResults = groups.length > 0;
  useLayoutEffect(() => {
    if (hasResults || !inResults.current) return;
    inResults.current = false;
    field.current?.focus();
  }, [hasResults]);

  if (!open) return <p className="datum-meta af-dock-empty">{t('findNoCase')}</p>;
  return (
    <div
      className="af-find"
      data-testid="find"
      onKeyDown={(event) => {
        if (event.key !== 'Escape' || event.defaultPrevented || event.nativeEvent.isComposing) return;
        event.preventDefault();
        onLeave();
      }}
    >
      <div className="af-find-bar">
        <SearchField
          ref={(node) => {
            field.current = node;
            assign(fieldRef, node);
          }}
          label={t('findPanel')}
          value={state.typed}
          onChange={onType}
          onSearch={onSearch}
          onSubmit={onFirst}
          onEscape={onLeave}
          onMoveToResults={() => {
            if (state.opened === null || !results.current?.focus(state.opened)) results.current?.focus();
          }}
          clearLabel={t('findClear')}
          placeholder={t('findPlaceholder')}
          error={found?.tooLong ? t('findTooLong', { count: found.longest }) : undefined}
          errorLabel={t('severityError')}
          autoComplete="off"
          spellCheck={false}
          toggletip={
            <HelpTip
              label={t('findAbout')}
              text={scope ? `${t('findAboutPhrase')} ${t('findAboutNotSearched', { list: list(scope.notSearched, language) })}` : t('findAboutPhrase')}
            />
          }
        />
        <FilterBar state={state} t={t} language={language} moduleLanguage={moduleLanguage} onFilter={onFilter} onChoosing={onChoosing} />
        <div className="af-find-status">
          <div className="af-find-outcome datum-meta" data-testid="find-outcome">
            {state.failed ? <p>{t('findFailed')}</p> : state.slow && !found ? <p>{t('findSearching')}</p> : outcome.map((words) => <p key={words}>{words}</p>)}
            {ended !== null && <p>{ended}</p>}
            {isFilteredOut && (
              <Button
                onClick={() => {
                  onFilter(NO_FILTERS);
                  field.current?.focus();
                }}
              >
                {t('findClearFilters')}
              </Button>
            )}
          </div>
          {(back !== null || hadPlace) && (
            <Button icon={<ChevronLeft />} variant="ghost" onClick={onBack} unavailable={back === null} reason={t('findBackNone')} aria-label={back ? t('findBackTo', { id: back }) : undefined}>
              {t('findBack')}
            </Button>
          )}
        </div>
      </div>
      {nothing && scope && (
        <dl className="af-find-scope af-find-results" data-testid="find-scope">
          <dt>{t('findSearched')}</dt>
          <dd>{scope.searched}</dd>
          <dt>{t('findNotSearched')}</dt>
          <dd>{scope.notSearched.join(' · ')}</dd>
        </dl>
      )}
      {groups.length > 0 && (
        <div
          ref={scroller}
          className="af-find-results"
          data-testid="find-results"
          onFocus={() => {
            inResults.current = true;
          }}
          onBlur={() => {
            inResults.current = false;
          }}
        >
          <ListBox
            ref={(handle) => {
              results.current = handle;
              assign(listRef, handle);
            }}
            label={t('findPanel')}
            className={freshness === 'checking' ? 'af-checking' : undefined}
            activation="manual"
            descriptionLines={2}
            value={state.opened === selected ? state.opened : null}
            onChange={(id) => {
              const hit = hits.get(id);
              if (hit) onOpen(hit);
            }}
            onLeaveStart={() => field.current?.focus()}
            groups={groups}
          />
        </div>
      )}
      {groups.length > 0 && <CheckingSlot freshness={freshness} t={t} under />}
    </div>
  );
}

function assign<V>(ref: Ref<V> | undefined, value: V | null): void {
  if (typeof ref === 'function') ref(value);
  else if (ref) ref.current = value;
}

/** The words one after another, each a sentence of its own when heard. */
function asSentences(words: readonly string[], t: Say): string {
  const end = t('findSentenceEnd');
  return words.map((each) => (/[.。]$/.test(each) ? each : each + end)).join(t('sentenceJoin'));
}

/** How long the typing rests before what was found is said: never after each key. */
export const SAID_AFTER = 500;

/**
 * What the search came to, once the typing rests, or once the filters' menu is
 * closed: said for a text and its filters, `before` it what was done to the
 * filters, and not again for an edit of the case or a menu closed unchanged.
 */
export function useSpoken(state: FindState, t: Say, language: string, choosing: boolean, before: string | null): string {
  const [spoken, setSpoken] = useState<{ of: string; by: FindFilters; words: string } | null>(null);
  const found = state.answer?.found ?? null;
  const outcome = found ? outcomeWords(found, t, language, state.answer?.filters, state.names) : [];
  if (before !== null) outcome.unshift(before);
  if (found && isNothing(found, state.answer?.filters ?? NO_FILTERS)) outcome.push(t('findAboutNotSearched', { list: list(scopeWords(found, t, language).notSearched, language) }));
  const words = state.failed ? t('findFailed') : asSentences(outcome, t);
  // With no filter left and no text, what was done alone is said.
  const isIdle = state.answer === null && state.typed.trim() === '' && before !== null;
  const text = state.failed || isIdle ? state.typed : (state.answer?.typed ?? null);
  const by = state.failed || isIdle ? state.filters : (state.answer?.filters ?? null);
  const heard = useRef<{ of: string; by: FindFilters } | null>(null);
  const latest = useRef(words);
  latest.current = words;
  useEffect(() => {
    setSpoken(null);
    if (choosing) return;
    if (text === null || by === null || text !== state.typed || by !== state.filters) {
      heard.current = null;
      return;
    }
    if (!state.failed && heard.current?.of === text && heard.current.by === by) return;
    const timer = setTimeout(() => {
      heard.current = { of: text, by };
      setSpoken({ of: text, by, words: latest.current });
    }, SAID_AFTER);
    return () => clearTimeout(timer);
  }, [text, by, state.typed, state.filters, state.failed, choosing]);
  // Of the text in the field alone: never the last one's as another is typed.
  return spoken?.of === state.typed && spoken.by === state.filters ? spoken.words : '';
}
