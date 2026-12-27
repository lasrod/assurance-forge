// A pre-check's candidate in words as Element Properties reads it beside
// its node, and as the finding filed from it starts (#1119): the node is
// the panel's subject, and the guideline is on the marks line under the
// words and on the finding filed, so neither is said again. One sentence,
// so the candidate and its finding's summary read alike. The Problems
// panel, a list of every node, keeps its own words, which name both
// (`wordProblem`).
//
// Kept apart from problems.ts, which an export's viewer carries (X7).

import type { Language } from './messages';
import { wordProblem, type WordedProblem } from './problems';

type Words = Record<string, string>;

const en: Words = {
  'check-explicit-strategy': 'Supported directly by a sub-claim, with no strategy saying how.',
  'check-evidence-trace': 'Has no evidence below it and is not marked undeveloped or to be supported by contract.',
  'check-evidence-citation-precision':
    'Cites a whole artifact, with no section, table, figure, test identifier or fragment, and no non-document file path.',
  'check-evidence-control-attributes': 'Gives no owner, version, status, date or location.',
  'check-evidence-state-fixed': 'Cites content that may change, with no fixed version or date.',
  'check-evidence-state-fixed-branch': 'Cites a location on the branch “{branch}”, which moves.',
  'check-evidence-restated': 'Restates its work product, with identifiers, a file path or numbers, instead of naming and locating it.',
  'check-claim-requirement-phrasing': 'Uses “shall”, “must”, “is required to” or “needs to”, so may state a requirement, not what holds.',
  'check-challenge-requirement-phrasing': 'Uses “shall”, “must”, “is required to” or “needs to”, so may state a requirement, not what could fail.',
};

const ja: Words = {
  'check-explicit-strategy': '戦略を介さずに下位の主張で直接支持されています。',
  'check-evidence-trace': '配下に証拠がなく、未展開の印も契約による支持予定の印もありません。',
  'check-evidence-citation-precision': '節・表・図・試験 ID・フラグメントも、文書以外のファイルのパスも示さずに成果物全体を引用しています。',
  'check-evidence-control-attributes': '所有者・版・状態・日付・場所のいずれも示していません。',
  'check-evidence-state-fixed': '版も日付も固定せずに、変わりうる内容を引用しています。',
  'check-evidence-state-fixed-branch': 'ブランチ「{branch}」上の場所を引用しており、その内容は固定されていません。',
  'check-evidence-restated': '作業成果物を名指しして場所を示す代わりに、識別子・ファイルのパス・数値でその内容を書き写しています。',
  'check-claim-requirement-phrasing': '“shall”・“must”・“is required to”・“needs to” のいずれかを使っており、成り立つことではなく要求を述べている可能性があります。',
  'check-challenge-requirement-phrasing': '“shall”・“must”・“is required to”・“needs to” のいずれかを使っており、起こりうる不成立ではなく要求を述べている可能性があります。',
};

/** The candidate in words, without its node or its guideline; a code with no such words, as the Problems panel words it. */
export function wordCandidate(problem: WordedProblem, language: Language): string {
  const branch = problem.arguments.find((argument) => argument.name === 'branch')?.value.value;
  // A location on a branch (EV.8, #998): which branch.
  const key = problem.code === 'check-evidence-state-fixed' && branch !== undefined ? 'check-evidence-state-fixed-branch' : problem.code;
  const known = (language === 'ja' ? ja : en)[key];
  if (known === undefined) return wordProblem(problem, language);
  // A function, so a `$` in the branch's name is no replacement pattern.
  return known.replace('{branch}', () => String(branch ?? ''));
}
