// The Find panel (#1918, step 3 of docs/roadmap/find.md): a field, what the
// search came to, and the results in groups by why each is there, the most
// certain first. The arrows only move along the results; Enter or a click
// opens one on the diagram. An empty answer says what was looked through and
// what was not, from the answer itself, never "not in the case" (FN13).

import { useEffect, useMemo, useRef, useState, type ReactNode, type Ref } from 'react';

import type { FindExcerpt, FindField, FindGroupKind, FindHit, FindNotSearched, Found } from '../core/Core';
import { Button, HelpTip, languageCode, ListBox, MarkedText, SearchField, type ListBoxHandle, type ListGroup } from '../design';
import type { MessageKey } from '../i18n/messages';
import { caseText, langOf } from '../shared/caseText';
import { kindName, type Say } from '../shared/nodeNames';
import { CheckingSlot } from '../shell/CheckingNote';
import type { Freshness } from '../shell/checking';
import { hitCount, MORE, shownOf, type FindState } from './finder';

const GROUPS: Record<FindGroupKind, MessageKey> = { identifier: 'findIdentifier', allWords: 'findAllWords', someWords: 'findSomeWords' };

const FIELDS: Record<FindField, MessageKey> = {
  identifier: 'findFieldIdentifier',
  name: 'findFieldName',
  statement: 'findFieldStatement',
  description: 'findFieldDescription',
};

const NOT_SEARCHED: Record<FindNotSearched, MessageKey> = {
  linkedContents: 'findLinkedContents',
  evidence: 'findEvidence',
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
export function outcomeWords(found: Found, t: Say, language: string): string[] {
  if (found.tooLong) return [];
  const count = hitCount(found);
  if (count === 0) return [t('findNoMatch')];
  const words = [t('findCount', { count })];
  const only = found.groups.length === 1 && found.groups[0]?.kind === 'someWords';
  if (found.nowhere.length > 0) words.push(t('findNowhere', { words: list(found.nowhere, language) }));
  else if (only) words.push(t('findNoneWithAll'));
  return words;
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

function row(hit: FindHit, t: Say, language: string, reads: string) {
  const { excerpt } = hit;
  const inName = excerpt?.field === 'name';
  const name = inName ? marked(excerpt) : hit.name !== null && hit.name.trim() !== '' && hit.name.trim() !== hit.identifier ? caseText(hit.name, hit.nameLanguage) : null;
  const parents = hit.parents.map((parent) => parent.identifier);
  // `[Braking function]G4` names its module already.
  const module = hit.module && !hit.identifier.startsWith('[') ? hit.module.identifier : null;
  const detail = [
    hit.lacks.length > 0 ? t('findLacks', { words: list(hit.lacks, language) }) : null,
    parents.length === 0 ? null : hit.moreParents > 0 ? t('findUnderMore', { ids: list(parents, language), more: hit.moreParents }) : t('findUnder', { ids: list(parents, language) }),
    module,
    excerpt?.field === 'description' ? t('findFurther') : null,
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
    detail: detail.length > 0 ? detail.join(' · ') : undefined,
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
  /** What was last done with the results, to say. */
  said: string;
  fieldRef: Ref<HTMLInputElement>;
  listRef: Ref<ListBoxHandle<string>>;
  onType: (text: string) => void;
  onSearch: (text: string) => void;
  /** Enter in the field: the first result of the text now in it. */
  onFirst: () => void;
  onOpen: (hit: FindHit) => void;
  onMore: (kind: FindGroupKind) => void;
  onBack: () => void;
  /** Escape: out of the panel, which stays. */
  onLeave: () => void;
}

export function FindPanel({ state, t, language, reads, open, freshness, back, said, fieldRef, listRef, onType, onSearch, onFirst, onOpen, onMore, onBack, onLeave }: FindPanelProps) {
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
          count: group.count,
          items: group.hits.slice(0, shown).map((hit) => row(hit, t, language, reads)),
          more: left > 0 ? { label: t('findMore', { count: Math.min(left, MORE) }), onMore: () => onMore(group.kind) } : undefined,
        };
      }),
    // Only what is shown of the results, not each key typed.
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [found, state.shown, t, language, reads, onMore],
  );
  const outcome = found ? outcomeWords(found, t, language) : [];
  const nothing = found !== null && !found.tooLong && found.groups.length === 0;
  const scope = found && !found.tooLong ? scopeWords(found, t, language) : null;
  const spoken = useSpoken(state, nothing && scope ? [...outcome, t('findAboutNotSearched', { list: list(scope.notSearched, language) })] : outcome, t);

  // The result opened with F3 from the diagram is kept in view here.
  useEffect(() => {
    if (state.opened !== null) results.current?.reveal(state.opened);
  }, [state.opened]);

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
          onMoveToResults={() => results.current?.focus()}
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
        <div className="af-find-status">
          <div className="af-find-outcome datum-meta" data-testid="find-outcome">
            {state.failed ? <p>{t('findFailed')}</p> : state.slow && !found ? <p>{t('findSearching')}</p> : outcome.map((words) => <p key={words}>{words}</p>)}
          </div>
          {(back !== null || state.opened !== null) && (
            <Button variant="ghost" onClick={onBack} unavailable={back === null} reason={t('findBackNone')} aria-label={back ? t('findBackTo', { id: back }) : undefined}>
              {t('findBack')}
            </Button>
          )}
        </div>
      </div>
      {nothing && scope && (
        <dl className="af-find-scope" data-testid="find-scope">
          <dt>{t('findSearched')}</dt>
          <dd>{scope.searched}</dd>
          <dt>{t('findNotSearched')}</dt>
          <dd>{scope.notSearched.join(' · ')}</dd>
        </dl>
      )}
      {groups.length > 0 && (
        <ListBox
          ref={(handle) => {
            results.current = handle;
            assign(listRef, handle);
          }}
          label={t('findPanel')}
          className={freshness === 'checking' ? 'af-checking' : undefined}
          activation="manual"
          descriptionLines={2}
          value={state.opened}
          onChange={(id) => {
            const hit = hits.get(id);
            if (hit) onOpen(hit);
          }}
          onLeaveStart={() => field.current?.focus()}
          groups={groups}
        />
      )}
      {groups.length > 0 && <CheckingSlot freshness={freshness} t={t} under />}
      <span className="af-visually-hidden" aria-live="polite" data-testid="find-said">
        {said || spoken}
      </span>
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

/** What the search came to, once the typing rests: said for a text, and not again for an edit of the case. */
function useSpoken(state: FindState, outcome: readonly string[], t: Say): string {
  const [spoken, setSpoken] = useState('');
  const words = state.failed ? t('findFailed') : asSentences(outcome, t);
  const text = state.failed ? state.typed : (state.answer?.typed ?? null);
  const latest = useRef(words);
  latest.current = words;
  useEffect(() => {
    setSpoken('');
    if (text === null || text !== state.typed) return;
    const timer = setTimeout(() => setSpoken(latest.current), SAID_AFTER);
    return () => clearTimeout(timer);
  }, [text, state.typed, state.failed]);
  return spoken;
}
