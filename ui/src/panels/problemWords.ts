import type { ReactNode } from 'react';
import { quoting } from '../shared/caseText';
import type { Language } from '../i18n/messages';
import { wordProblemQuoting, type WordedProblem } from '../i18n/problems';

/**
 * A problem in words on the page: each case's text it quotes in a span with
 * its `lang` (WCAG 3.1.2, #1190), as `wordProblem` says it in plain words.
 */
export function problemWords(problem: WordedProblem, language: Language): ReactNode {
  const { text, quoted } = wordProblemQuoting(problem, language);
  return quoting(text, quoted);
}
