// Pattern Properties (pattern templates plan, T2: TP4; R33, W77): the
// description GSN v3 §1:3.4 asks a pattern to have, shown and set in the
// pattern editor only (TP19). The name, identifier, version and aliases
// first, then the topics of the description as prose. Each text is the
// file's, in the interface language as a statement is (T3); a field applies
// as Element Properties' do (TextProperty), one undo step each.

import type { PatternFile, PatternTopic } from './core/Core';
import { HelpTip, Section } from './design';
import type { MessageKey } from './i18n/messages';
import { PATTERN_TOPICS } from './patternEditor';
import { TextProperty } from './TextProperty';
import type { TextOutcome } from './textDraft';
import { applyShortcut } from './shortcuts';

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

/** Applies a topic's text, and answers what the core made of it. */
export type OnPatternText = (topic: PatternTopic, text: string) => Promise<TextOutcome>;

export function PatternProperties({ pattern, revision, t, onText }: { pattern: PatternFile; revision: number | null; t: T; onText: OnPatternText }) {
  const field = (topic: PatternTopic, multiline: boolean) => {
    const words = PATTERN_TOPICS[topic];
    const label = t(words.label);
    return (
      <TextProperty
        key={topic}
        label={label}
        value={pattern[topic] ?? ''}
        of={revision}
        onCommit={(text) => onText(topic, text)}
        hint={multiline ? t('statementHint', { apply: applyShortcut() }) : t('fieldHint')}
        help={words.tip ? <HelpTip label={t('patternTopicAbout', { topic: label })} text={t(words.tip)} data-testid={`pattern-topic-${topic}-tip`} /> : undefined}
        multiline={multiline}
        // Ten topics, most of them empty at first: two lines each keeps the section short.
        rows={2}
        mono={topic === 'identifier'}
        data-testid={`pattern-topic-${topic}`}
      />
    );
  };
  return (
    <div data-testid="pattern-properties">
      <Section title={t('sectionPattern')}>
        <div className="af-text-properties">{HEADING.map((topic) => field(topic, false))}</div>
      </Section>
      <Section title={t('sectionPatternDescription')}>
        <div className="af-text-properties">{DESCRIPTION.map((topic) => field(topic, true))}</div>
      </Section>
    </div>
  );
}
