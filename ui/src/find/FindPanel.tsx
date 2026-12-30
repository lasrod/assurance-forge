// The Find panel (#1918, step 3 of docs/roadmap/find.md): a field, what the
// search came to, and the results in groups by why each is there, the most
// certain first. The arrows only move along the results; Enter or a click
// opens one on the diagram. An empty answer says what was looked through and
// what was not, from the answer itself, never "not in the case" (FN13).

import { Fragment, useEffect, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore, type ReactNode, type Ref } from 'react';

import type { FindConnection, FindExcerpt, FindFilters, FindGroupKind, FindHit, FindKind, FindNotSearched, FindThrough, Found } from '../core/Core';
import { Button, ChevronLeft, HelpTip, languageCode, ListBox, MarkedText, SearchField, type ListBoxHandle, type ListGroup } from '../design';
import type { MessageKey } from '../i18n/messages';
import { caseText, IN_NO_LANGUAGE, langOf, quoting, slot } from '../shared/caseText';
import type { Say } from '../shared/nodeNames';
import { slotted } from '../shared/slots';
import { CheckingSlot } from '../shell/CheckingNote';
import type { Freshness } from '../shell/checking';
import { connectionAt, connectionItems, type Connections } from './connections';
import { FilterBar, type FilterBarProps } from './FilterBar';
import { filterCount, hitCount, MORE, NO_FILTERS, shownOf, type FindState } from './finder';
import { findKindName, isElement, keyOf, STANDINGS, THINGS } from './results';

const GROUPS: Record<FindGroupKind, MessageKey> = { identifier: 'findIdentifier', cites: 'findCites', allWords: 'findAllWords', someWords: 'findSomeWords', similar: 'findSimilar', patterns: 'findPatternPackages', filtered: 'findFiltered' };

const NOT_SEARCHED: Record<FindNotSearched, MessageKey> = {
  linkedContents: 'findLinkedContents',
  uncited: 'findUncited',
  assessments: 'findAssessments',
  problems: 'findProblems',
  notDrawn: 'findNotDrawn',
  theCase: 'findTheCase',
};

/** Words in a list, as each language sets them. */
function list(words: readonly string[], language: string): string {
  return words.join(language === 'ja' ? '、' : ', ');
}

/** What was searched, and what was not, in words, from the answer itself. */
export function scopeWords(found: Found, t: Say): { searched: string[]; notSearched: string[] } {
  return { searched: found.looked.map(({ what, count }) => t(THINGS[what], { count })), notSearched: found.notSearched.map((what) => t(NOT_SEARCHED[what])) };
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
function marked(excerpt: FindExcerpt, t: Say): ReactNode {
  const all: Piece[] = [...(excerpt.startsLate ? [{ text: '…' }] : []), ...excerpt.pieces, ...(excerpt.endsEarly ? [{ text: '…' }] : [])];
  const runs: Piece[][] = [];
  for (const piece of all) {
    const last = runs.at(-1);
    if (last && (last[0]!.part ?? null) === (piece.part ?? null)) last.push(piece);
    else runs.push([piece]);
  }
  return runs.map((pieces, at) => {
    const text = <MarkedText key={at} pieces={pieces} lang={langOf(excerpt.language)} />;
    const { part } = pieces[0]!;
    // A bare "5" says nothing: the words round it are the interface's.
    if (part === 'version') return <Fragment key={at}>{slotted(t('findCitedVersion', { version: slot(0) })).map((words, place) => (typeof words === 'string' ? words : <Fragment key={place}>{text}</Fragment>))}</Fragment>;
    return part === 'date' ? <span key={at} className="af-find-date">{text}</span> : text;
  });
}

type Piece = Pick<FindExcerpt['pieces'][number], 'text'> & Partial<FindExcerpt['pieces'][number]>;

/** Whether a text in `language` is read as one of `reads`, the language on screen: one with none is English. */
function isRead(language: string | null, reads: string): boolean {
  const primary = (tag: string) => tag.toLowerCase().split(/[-_]/)[0];
  return primary(language || 'en') === primary(reads);
}

/** Why a result without a word typed is there: what it has in its place. */
function throughWords({ through, excerpt }: FindHit, t: Say, language: string): ReactNode[] {
  const of = (how: FindThrough['how']) => through.filter((each) => each.how === how);
  const [alike, forms, joined] = (['similar', 'form', 'glossary'] as const).map((how) => of(how).map((each) => each.found));
  return [
    ...(alike!.length > 0 ? [quoting(t('findAlike', { words: slot(0) }), [{ text: list(alike!, language), language: excerpt?.language ?? null }])] : []),
    // Only English words have their forms looked for.
    ...(forms!.length > 0 ? [quoting(t('findForm', { words: slot(0) }), [{ text: list(forms!, language), language: 'en' }])] : []),
    ...(joined!.length > 0 ? [quoting(t('findGlossary', { words: slot(0) }), [{ text: list(joined!, language), language: IN_NO_LANGUAGE }])] : []),
  ];
}

/** What the menu of a result's connections is called: its module too, where another result has its identifier. */
function connectionsLabel(hit: FindHit | undefined, shared: ReadonlySet<string>, t: Say): string {
  if (!hit) return t('findConnections', { id: '' });
  return !shared.has(hit.identifier) || !hit.module ? t('findConnections', { id: hit.identifier }) : t('findConnectionsIn', { id: hit.identifier, module: hit.module.identifier });
}

/** The identifiers that more than one of `hits` has, among those with connections. */
export function sharedIdentifiers(hits: Iterable<FindHit>): ReadonlySet<string> {
  const [once, shared] = [new Set<string>(), new Set<string>()];
  for (const { identifier, connected } of hits) {
    if (connected.length === 0) continue;
    if (once.has(identifier)) shared.add(identifier);
    once.add(identifier);
  }
  return shared;
}

/** What is called by a name, and not by an identifier. */
const NAMED: ReadonlySet<FindKind> = new Set<FindKind>(['term', 'caseModule', 'patternPackage']);

/** The most elements a row names that it is about. */
const MOST_ON = 3;

function row(hit: FindHit, t: Say, language: string, reads: string, moduleLanguage: (id: string) => string | null, group: FindGroupKind) {
  const { excerpt } = hit;
  const inCase = isElement(hit.kind) && hit.pattern === null;
  const kind = findKindName(hit.kind, t);
  const on = hit.on.slice(0, MOST_ON).map((each) => each.identifier);
  // A problem is told from others by its words: they come first, as in Problems, and its code after.
  const isProblem = hit.kind === 'problem' && excerpt !== null;
  const inName = isElement(hit.kind) && excerpt?.field === 'name';
  const name = inName ? marked(excerpt, t) : hit.name !== null && hit.name.trim() !== '' && hit.name.trim() !== hit.identifier ? caseText(hit.name, hit.nameLanguage) : null;
  const parents = hit.parents.map((parent) => parent.identifier);
  // `[Braking function]G4` names its module already.
  const module = hit.module && !hit.identifier.startsWith('[') ? caseText(hit.module.identifier, moduleLanguage(hit.module.id)) : null;
  const detail: ReactNode[] = [
    hit.lacks.length > 0 ? t('findLacks', { words: list(hit.lacks, language) }) : null,
    ...throughWords(hit, t, language),
    parents.length === 0 ? null : hit.moreParents > 0 ? t('findUnderMore', { ids: list(parents, language), more: hit.moreParents }) : t('findUnder', { ids: list(parents, language) }),
    isProblem && hit.standing ? t(STANDINGS[hit.standing]) : null,
    isProblem ? hit.identifier : null,
    // A line is called by its ends, and an assurance claim point is on one.
    hit.kind === 'claimPoint'
      ? t('findOn', { ids: on.join(' \u2192 ') })
      : hit.kind === 'line' || on.length === 0
        ? null
        : hit.on.length > on.length
          ? t('findOnMore', { ids: list(on, language), more: hit.on.length - on.length })
          : t('findOn', { ids: list(on, language) }),
    hit.standing && !isProblem && t(hit.kind === 'proposal' && hit.standing === 'open' ? 'findStandingUndecided' : STANDINGS[hit.standing]),
    hit.within,
    module,
    hit.pattern && isElement(hit.kind) ? hit.pattern.identifier : null,
    inCase && excerpt?.field === 'description' ? t('findFurther') : null,
    // Its group says so already.
    excerpt?.field === 'cited' ? group !== 'cites' && t('findCited') : excerpt?.field === 'location' ? t('findLocation') : null,
  ].filter((part) => part !== null && part !== false);
  return {
    value: keyOf(hit),
    meta: isElement(hit.kind) ? undefined : kind,
    label: (
      <>
        {isProblem ? marked(excerpt, t) : NAMED.has(hit.kind) ? <span>{caseText(hit.identifier, hit.kind === 'term' ? '' : moduleLanguage(hit.id))}</span> : <span className="af-find-id">{hit.identifier}</span>}
        {name && <> {name}</>}
        {/* Last, so that what is seen is heard as it stands (WCAG 2.5.3). */}
        {isElement(hit.kind) && <span className="af-visually-hidden">, {kind}</span>}
      </>
    ),
    description:
      excerpt && !inName && !isProblem ? (
        <>
          {excerpt.language !== '' && !isRead(excerpt.language, reads) && <span className="af-find-language">{languageCode(excerpt.language ?? 'en')} </span>}
          {marked(excerpt, t)}
        </>
      ) : undefined,
    detail:
      detail.length > 0
        ? detail.map((part, at) => (
            <Fragment key={at}>
              <span className="af-find-part">
                {part}
                {at < detail.length - 1 && ' ·'}
              </span>{' '}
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
  /** The element Back goes to, if the place has one, and its module when that is another; null with no place left. */
  back: { id: string | null; module: string | null } | null;
  /** There has been a place: Back stays, unavailable once none is left, for it may have the focus. */
  hadPlace: boolean;
  /** Whether what a result showed is still chosen there: it looks selected only while it is. */
  isShown: (hit: FindHit) => boolean;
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
  connections: Connections;
  /** A connection of a result chosen, from its menu. */
  onConnection: (hit: FindHit, connection: FindConnection) => void;
  onMore: (kind: FindGroupKind) => void;
  onBack: () => void;
  /** Escape: out of the panel, which stays. */
  onLeave: () => void;
}

export function FindPanel({ state, t, language, reads, open, freshness, back, hadPlace, isShown, moduleLanguage, ended, fieldRef, listRef, onType, onSearch, onFilter, onChoosing, onFirst, onOpen, connections, onConnection, onMore, onBack, onLeave }: FindPanelProps) {
  const field = useRef<HTMLInputElement | null>(null);
  const results = useRef<ListBoxHandle<string>>(null);
  const found = state.answer?.found ?? null;
  const hits = useMemo(() => new Map((found?.groups ?? []).flatMap((group) => group.hits.map((hit) => [keyOf(hit), hit] as const))), [found]);
  const shared = useMemo(() => sharedIdentifiers(hits.values()), [hits]);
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
          items: group.hits.slice(0, shown).map((hit) => row(hit, t, language, reads, moduleLanguage, group.kind)),
          more: left > 0 ? { label: t('findMore', { count: Math.min(left, MORE) }), onMore: () => onMore(group.kind) } : undefined,
        };
      }),
    // Only what is shown of the results, not each key typed.
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [found, state.shown, t, language, reads, moduleLanguage, onMore],
  );
  // The menu open is drawn again once what it leads to is there.
  useSyncExternalStore(connections.subscribe, () => connections.version);
  const openedHit = state.opened === null ? undefined : hits.get(state.opened);
  const filters = state.answer?.filters ?? NO_FILTERS;
  const outcome = found ? outcomeWords(found, t, language, filters, state.names) : [];
  const nothing = found !== null && isNothing(found, filters);
  const isFilteredOut = found !== null && !found.tooLong && found.groups.length === 0 && !nothing && filterCount(state.filters) > 0;
  const scope = found && !found.tooLong ? scopeWords(found, t) : null;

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
              text={[t('findAboutPhrase'), t('findAboutMarks'), ...(scope ? [t('findAboutNotSearched', { list: list(scope.notSearched, language) })] : [])].join(t('sentenceJoin'))}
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
            <Button icon={<ChevronLeft />} variant="ghost" onClick={onBack} unavailable={back === null} reason={t('findBackNone')} aria-label={back === null || back.id === null ? undefined : back.module === null ? t('findBackTo', { id: back.id }) : t('findBackToIn', { id: back.id, module: back.module })}>
              {t('findBack')}
            </Button>
          )}
        </div>
      </div>
      {nothing && scope && (
        <dl className="af-find-scope af-find-results" data-testid="find-scope">
          <dt>{t('findSearched')}</dt>
          <dd>{scope.searched.join(' · ')}</dd>
          <dt>{t('findNotSearched')}</dt>
          <dd>{scope.notSearched.join(' · ')}</dd>
        </dl>
      )}
      {groups.length > 0 && (
        <div
          ref={scroller}
          className="af-find-results"
          data-testid="find-results"
          // Firefox makes what scrolls a Tab stop, with no name.
          tabIndex={-1}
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
            value={openedHit && isShown(openedHit) ? state.opened : null}
            onChange={(id) => {
              const hit = hits.get(id);
              if (hit) onOpen(hit);
            }}
            onLeaveStart={() => field.current?.focus()}
            rowAction={{
              when: ({ value }) => (hits.get(value)?.connected.length ?? 0) > 0,
              label: ({ value }) => connectionsLabel(hits.get(value), shared, t),
              children: ({ value }) => {
                const hit = hits.get(value);
                return hit ? connectionItems(hit, connections.read(found, hit.id), moduleLanguage, t) : null;
              },
              onAction: (item, value) => {
                const hit = hits.get(value);
                const connection = hit && connectionAt(connections.read(found, hit.id), item);
                if (connection) onConnection(hit, connection);
              },
            }}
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
  if (found && isNothing(found, state.answer?.filters ?? NO_FILTERS)) outcome.push(t('findAboutNotSearched', { list: list(scopeWords(found, t).notSearched, language) }));
  if (found?.groups.length === 1 && found.groups[0]?.kind === 'similar') outcome.push(t('findSimilarOnly'));
  const words = state.failed ? t('findFailed') : asSentences(outcome, t);
  // With no filter left and no text, what was done alone is said.
  const isIdle = state.answer === null && state.typed.trim() === '' && before !== null;
  const text = state.failed || isIdle ? state.typed : (state.answer?.typed ?? null);
  const by = state.failed || isIdle ? state.filters : (state.answer?.filters ?? null);
  // Nothing found, or something: said again when an edit or a finding filed makes it the other (WCAG 4.1.3).
  const none = found !== null && hitCount(found) === 0;
  const heard = useRef<{ of: string; by: FindFilters; none: boolean } | null>(null);
  const latest = useRef(words);
  latest.current = words;
  useEffect(() => {
    setSpoken(null);
    if (choosing) return;
    if (text === null || by === null || text !== state.typed || by !== state.filters) {
      heard.current = null;
      return;
    }
    if (!state.failed && heard.current?.of === text && heard.current.by === by && heard.current.none === none) return;
    const timer = setTimeout(() => {
      heard.current = { of: text, by, none };
      setSpoken({ of: text, by, words: latest.current });
    }, SAID_AFTER);
    return () => clearTimeout(timer);
  }, [text, by, none, state.typed, state.filters, state.failed, choosing]);
  // Of the text in the field alone: never the last one's as another is typed.
  return spoken?.of === state.typed && spoken.by === state.filters ? spoken.words : '';
}
