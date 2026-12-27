// Pattern Properties (pattern templates plan, T2: TP4; R33, W77): the
// description GSN v3 §1:3.4 asks a pattern to have, shown and set in the
// pattern editor only (TP19). The name, identifier, version and aliases
// first, then the topics of the description as prose. One switch at the top
// chooses the language they are all shown in (#1570), as Element Properties'
// (#1454): the name takes it (LG6), the aliases and each topic are a field in
// it, and the values in other languages are read only (LG2, LG7); a field applies as Element
// Properties' do (TextProperty), one undo step each.
//
// Its parameters (T3: TP5, R34, W79) between the two: each token its texts
// use, with the definition of the abstract term that declares it, set here
// as in the Glossary (W41). A token no term declares offers Declare, and a
// parameter no text uses offers Remove: the two repairs of AF-GSN-027 and
// AF-GSN-028, each one undo step. There is no free Add: a parameter comes
// from a token written in the argument.

import { useEffect, useId, useRef, useState } from 'react';
import { reasonPhrase } from '../diagram/addMenu';
import { IN_NO_LANGUAGE, langOf } from '../shared/caseText';
import type { EditLanguages, PatternFile, PatternParameter, PatternTopic } from '../core/Core';
import { Button, FieldLabelRow, HelpTip, Section, Status } from '../design';
import type { MessageKey } from '../i18n/messages';
import { PATTERN_TOPICS } from './patternEditor';
import { TextProperty } from '../properties/TextProperty';
import { NameInLanguages, TextInLanguages } from '../properties/LanguageFields';
import { LANGUAGES_UNKNOWN } from '../languages/languages';
import { LanguageSwitch } from '../languages/LanguageSwitch';
import { LanguageViewContext, type LanguageView } from '../languages/languageView';
import { FIELDS_OF, textNamed } from '../properties/keptDraft';
import type { TextOutcome } from '../properties/textDraft';
import { applyShortcut } from '../shell/shortcuts';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** What the pattern is: one line each. */
const HEADING: readonly PatternTopic[] = ['name', 'identifier', 'version', 'alias'];
/** What it says of itself: prose (§1:3.4.3 to §1:3.4.13; the structure is the diagram). */
const DESCRIPTION: readonly PatternTopic[] = [
  'intent',
  'motivation',
  'participants',
  'collaboration',
  'applicability',
  'consequences',
  'implementation',
  'examples',
  'knownUses',
  'relatedPatterns',
];

/**
 * Applies a topic's text in `language`, one of the case's two (LG2), which
 * the name takes (LG6), and answers what the core made of it; `onMade` hears
 * the revision an applied edit made, for its Undo.
 */
export type OnPatternText = (topic: PatternTopic, text: string, language: string, onMade?: (revision: number) => void) => Promise<TextOutcome>;

/** What the parameters' rows do, each an edit of the glossary. */
export interface ParameterActions {
  /** Declares the token (W79): answers the term made, or null. */
  declare: (token: string) => Promise<{ element: string | null }>;
  /** Sets a parameter's definition (W41) in `language`, one of the two (LG2); `onMade` hears the revision an applied edit made. */
  define: (term: string, text: string, language: string, onMade?: (revision: number) => void) => Promise<TextOutcome>;
  /** Removes a parameter no text uses (W43): answers what the core made of it. */
  remove: (term: string, token: string) => Promise<{ outcome: TextOutcome }>;
  /** Nodes by their identifiers, as the diagram shows them, in a list. */
  nodes: (ids: string[]) => string;
}

export function PatternProperties({
  pattern,
  revision,
  t,
  onText,
  onUndo = () => {},
  languages,
  languageView,
  holds,
  parameters,
}: {
  pattern: PatternFile;
  revision: number | null;
  t: T;
  onText: OnPatternText;
  /** Takes back the edit that made `revision`: a name's language replaced says so with Undo. */
  onUndo?: (revision: number) => unknown;
  /** The file's two languages and the others it holds (LG2, LG4); English alone when not given. */
  languages?: EditLanguages | null;
  /** The language its texts are shown in (#1570): a field for each language of each text when not given. */
  languageView?: LanguageView;
  /** Which file's pattern it is: a replacement of its name being typed is its own. */
  holds?: string;
  parameters: ParameterActions;
}) {
  const langs = languages ?? LANGUAGES_UNKNOWN;
  const field = (topic: PatternTopic, multiline: boolean) => {
    const words = PATTERN_TOPICS[topic];
    const label = t(words.label);
    const hint = multiline ? t('statementHint', { apply: applyShortcut() }) : t('fieldHint');
    const help = words.tip ? <HelpTip label={t('patternTopicAbout', { topic: label })} text={t(words.tip)} data-testid={`pattern-topic-${topic}-tip`} /> : undefined;
    if (topic === 'name') {
      return (
        <NameInLanguages
          key={topic}
          label={label}
          name={pattern.name}
          nameLanguage={pattern.nameLanguage}
          holds={holds}
          what={textNamed(`pattern ${topic}`)}
          stacked
          languages={langs}
          t={t}
          revision={revision}
          onCommit={(text, language, onMade) => onText(topic, text, language, onMade)}
          onUndo={onUndo}
          hint={hint}
          data-testid={`pattern-topic-${topic}`}
        />
      );
    }
    if (topic === 'identifier' || topic === 'version') {
      // In no language: written as English, which the core accepts.
      return (
        <TextProperty
          key={topic}
          label={label}
          value={pattern[topic] ?? ''}
          of={revision}
          what={textNamed(`pattern ${topic}`)}
          onCommit={(text, _takes, onMade) => onText(topic, text, langs.english, onMade)}
          hint={hint}
          help={help}
          mono={topic === 'identifier'}
          stacked={topic === 'identifier'}
          data-testid={`pattern-topic-${topic}`}
        />
      );
    }
    return (
      <TextInLanguages
        key={topic}
        label={label}
        texts={pattern.topicTexts.find((held) => held.topic === topic)?.texts}
        languages={langs}
        t={t}
        of={revision}
        what={textNamed(`pattern ${topic}`)}
        onCommit={(text, language, onMade) => onText(topic, text, language, onMade)}
        hint={hint}
        help={help}
        multiline={multiline}
        // Ten topics, most of them empty at first: two lines each keeps the section short.
        rows={2}
        data-testid={`pattern-topic-${topic}`}
      />
    );
  };
  return (
    <div {...{ [FIELDS_OF]: 'pattern' }} data-testid="pattern-properties">
      <LanguageViewContext.Provider value={languageView ?? null}>
        {languageView && <LanguageSwitch view={languageView} languages={langs} t={t} data-testid="pattern-language-switch" />}
        <Section title={t('sectionPattern')}>
          <div className="af-text-properties">{HEADING.map((topic) => field(topic, false))}</div>
        </Section>
        <Section title={t('sectionPatternParameters')}>
          <Parameters rows={pattern.parameters} revision={revision} t={t} actions={parameters} languages={langs} />
        </Section>
        <Section title={t('sectionPatternDescription')}>
          <div className="af-text-properties">{DESCRIPTION.map((topic) => field(topic, true))}</div>
        </Section>
      </LanguageViewContext.Provider>
    </div>
  );
}

/**
 * The pattern's parameters, in the order its texts first use them, then
 * those no text uses. Each row is the token (its definition's field once
 * declared), what it lacks with the button that repairs it, and where it
 * is used, always in that order. A token just declared takes the focus to
 * its definition, which is what is written next; a parameter removed gives
 * it to the row that takes its place, else the one before, else the count.
 */
function Parameters({ rows, revision, t, actions, languages }: { rows: PatternParameter[]; revision: number | null; t: T; actions: ParameterActions; languages: EditLanguages }) {
  const list = useRef<HTMLDivElement>(null);
  const ids = useId();
  // The token whose definition takes the focus once its term is shown, and
  // the revision it was declared from: a later one that does not show it
  // declared (undone, or the token edited away) ends the wait.
  const [defining, setDefining] = useState<{ token: string; from: number | null } | null>(null);
  // The token removed, and the row it was: the focus goes on from there once it is gone.
  const [removing, setRemoving] = useState<{ token: string; at: number } | null>(null);
  useEffect(() => {
    if (defining === null) return;
    const at = rows.findIndex((row) => row.token === defining.token);
    if (at < 0 || rows[at].term === null) {
      if (revision !== defining.from) setDefining(null);
      return;
    }
    list.current?.querySelector<HTMLTextAreaElement>(`textarea:is([data-testid="pattern-parameter-${at}"], [data-testid="pattern-parameter-${at}-second"])`)?.focus();
    setDefining(null);
  }, [rows, revision, defining]);
  useEffect(() => {
    if (removing === null || rows.some((row) => row.token === removing.token)) return;
    const at = Math.min(removing.at, rows.length - 1);
    const next = at < 0 ? null : list.current?.querySelector<HTMLElement>(`[data-testid="pattern-parameter-row-${at}"] :is(textarea, button)`);
    (next ?? list.current?.querySelector<HTMLElement>('[data-testid="pattern-parameters-count"]'))?.focus();
    setRemoving(null);
  }, [rows, removing]);
  return (
    <div className="af-pattern-parameters" ref={list} data-testid="pattern-parameters">
      {/* How many, and what a parameter is behind the (?): the section says nothing standing. */}
      <FieldLabelRow>
        <span className="datum-meta" tabIndex={-1} data-testid="pattern-parameters-count">
          {rows.length === 0 ? t('patternParametersNone') : t('patternParametersCount', { count: rows.length })}
        </span>
        <HelpTip label={t('patternParametersAbout')} text={t('patternParametersTip')} data-testid="pattern-parameters-tip" />
      </FieldLabelRow>
      {rows.map((row, at) => {
        const used = row.nodes.length > 0 ? t('parameterUsedBy', { nodes: actions.nodes(row.nodes) }) : null;
        const reason = row.refusal ? reasonPhrase(row.refusal, null, t) : undefined;
        const term = row.term;
        const lacks = term === null || row.nodes.length === 0;
        const blank = term !== null && !row.definition;
        // What the row says of itself, read with its field (1.3.1).
        const stateId = `${ids}-state-${at}`;
        const usesId = `${ids}-uses-${at}`;
        // The token describes its row's button, whose name leaves it out (#1190).
        const tokenId = `${ids}-token-${at}`;
        const described = [lacks || blank ? stateId : null, used ? usesId : null].filter(Boolean).join(' ') || undefined;
        return (
          <div className="af-pattern-parameter" key={row.token} {...{ [FIELDS_OF]: term ?? row.token }} data-testid={`pattern-parameter-row-${at}`}>
            {term !== null ? (
              <TextInLanguages
                label={row.token}
                texts={row.definitionTexts}
                languages={languages}
                t={t}
                of={revision}
                what={textNamed('definition')}
                onCommit={(text, language, onMade) => actions.define(term, text, language, onMade)}
                hint={`${t('parameterDefinitionOf', { token: row.token })} ${t('statementHint', { apply: applyShortcut() })}`}
                describedBy={described}
                multiline
                rows={2}
                data-testid={`pattern-parameter-${at}`}
              />
            ) : (
              <span className="af-text-label">{row.token}</span>
            )}
            {(lacks || blank) && (
              <div className="af-pattern-parameter-state" id={stateId}>
                {lacks ? (
                  <Status tone="warning" data-testid={`pattern-parameter-state-${at}`}>
                    {t(term === null ? 'parameterNotDeclared' : 'parameterNotUsed')}
                  </Status>
                ) : null}
                {blank ? (
                  // AF-GLOS-002 says it too: the row is not clean while the case is not.
                  <Status tone="info" data-testid={`pattern-parameter-undefined-${at}`}>
                    {t('parameterNoDefinition')}
                  </Status>
                ) : null}
                {lacks && (
                  <Button
                    variant="secondary"
                    unavailable={reason !== undefined}
                    reason={reason}
                    aria-describedby={used ? `${tokenId} ${usesId}` : tokenId}
                    onClick={() => {
                      if (term === null) {
                        const from = revision;
                        void actions.declare(row.token).then((answer) => {
                          if (answer.element !== null) setDefining({ token: row.token, from });
                        });
                      } else {
                        setRemoving({ token: row.token, at });
                        void actions.remove(term, row.token).then((answer) => {
                          // Refused or unchanged, the button stays, and so does the focus.
                          if (answer.outcome !== 'applied') setRemoving(null);
                        });
                      }
                    }}
                    data-testid={`pattern-parameter-action-${at}`}
                  >
                    {t(term === null ? 'parameterDeclare' : 'parameterRemove')}
                  </Button>
                )}
              </div>
            )}
            {used && (
              <p className="datum-meta af-pattern-parameter-uses" id={usesId}>
                {used}
              </p>
            )}
            {/* Last, so that the rules for what follows the row's fields still meet what is shown. */}
            {lacks && (
              <span id={tokenId} hidden lang={langOf(IN_NO_LANGUAGE)}>
                {row.token}
              </span>
            )}
          </div>
        );
      })}
    </div>
  );
}
