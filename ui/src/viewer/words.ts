// The viewer's own words (DX23 of docs/roadmap/diagram-export.md), in English
// and Japanese: its buttons, its panes, the GSN kinds and, for what readers
// can see (X4), the glossary, the views of modules and the SACM details; and
// the headings of evidence locations, problems and findings (X7), whose
// problems it words with the app's own (src/i18n/problems.ts). The data
// carries codes and the case's text, never sentences; the page is in the
// language it was exported in.

import type { DiagramNode, Kind } from './data';

const en = {
  toolbar: 'Diagram controls',
  zoomIn: 'Zoom in',
  zoomOut: 'Zoom out',
  fit: 'Fit to view',
  panLeft: 'Pan left',
  panRight: 'Pan right',
  panUp: 'Pan up',
  panDown: 'Pan down',
  navigator: 'Argument Navigator',
  drawing: 'Diagram',
  details: 'Details',
  close: 'Close',
  dark: 'Dark',
  identifier: 'Identifier',
  kind: 'Kind',
  name: 'Name',
  statement: 'Description',
  module: 'Module',
  view: 'Diagram',
  openModule: 'Open module {module}',
  glossary: 'Glossary',
  termText: 'Text',
  noDefinition: 'No definition',
  sacmClass: 'SACM class',
  declaration: 'Declaration',
  sacmId: 'SACM ID',
  marks: 'Marks',
  listSeparator: ', ',
  undeveloped: 'Undeveloped',
  uninstantiated: 'Uninstantiated',
  public: 'Public',
  supportedByContract: 'To be supported by contract',
  defeated: 'Defeated',
  reference: 'also here',
  goal: 'Goal',
  strategy: 'Strategy',
  solution: 'Solution',
  context: 'Context',
  assumption: 'Assumption',
  justification: 'Justification',
  moduleReference: 'Module reference',
  contractReference: 'Contract reference',
  choice: 'Choice',
  contract: 'Contract module',
  neutral: 'GSN type unknown',
  away: 'Away {kind}',
  location: 'Location',
  problems: 'Problems',
  error: 'Error',
  warning: 'Warning',
  findings: 'Review findings',
  finding: 'Finding {id}',
  stale: 'Changed since it was filed',
  repair: 'Suggested fix',
  zoomLevel: 'Zoom {percent}%',
  hint: 'Arrow keys move between elements; Enter shows the details.',
  panHint: 'Arrow keys pan the diagram; + and − zoom.',
  noSuchNode: 'This diagram has no element {name}.',
  refusedFormat: 'This file does not hold a diagram this viewer can show.',
  refusedVersion: 'This diagram is of format version {version}, which this viewer cannot show. Export it again, or open it with the viewer of that version.',
  refusedLoad: 'The diagram could not be loaded.',
  // The Legend (#1320): the app's words for each symbol (src/i18n/messages.ts), by its code.
  legend: 'Legend',
  legendGroupElements: 'Elements',
  legendGroupRelationships: 'Relationships',
  legendGroupDecorators: 'Decorators',
  legendGroupModules: 'Modules',
  legendGroupArchitecture: 'Architecture view',
  legendGroupConfidence: 'Confidence and challenge',
  legendGoal: 'Goal',
  legendGoalMeaning: 'A claim the argument shows to be true.',
  legendStrategy: 'Strategy',
  legendStrategyMeaning: 'How a goal is broken into the goals under it.',
  legendSolution: 'Solution',
  legendSolutionMeaning: 'Evidence that a goal is true.',
  legendContext: 'Context',
  legendContextMeaning: 'The scope or definitions a claim is read in.',
  legendAssumption: 'Assumption',
  legendAssumptionMeaning: 'Taken as true without support.',
  legendJustification: 'Justification',
  legendJustificationMeaning: 'Why a goal or strategy is fit to use.',
  legendNeutral: 'Element not drawn as GSN',
  legendNeutralMeaning: 'Its GSN type is unknown, or could not be drawn.',
  legendSupportedBy: 'Supported by',
  legendSupportedByMeaning: 'The element at the arrow supports the claim.',
  legendInContextOf: 'In context of',
  legendInContextOfMeaning: 'The claim is read in the context at the arrow.',
  legendNeutralRelationship: 'Relationship not drawn as GSN',
  legendNeutralRelationshipMeaning: 'A cited relationship, which GSN has no line for.',
  legendUndeveloped: 'Undeveloped',
  legendUndevelopedMeaning: 'Support still to be given.',
  legendUninstantiated: 'Uninstantiated',
  legendUninstantiatedMeaning: 'A pattern element still to be filled in.',
  legendMultiplicity: 'Multiplicity',
  legendMultiplicityMeaning: 'The relationship is repeated, one for each.',
  legendOptionality: 'Optionality',
  legendOptionalityMeaning: 'The relationship may be left out.',
  legendChoice: 'Choice',
  legendChoiceMeaning: 'Some of the lines below it are chosen.',
  legendAwayGoal: 'Away goal',
  legendAwayGoalMeaning: 'A goal of the module named below, cited here.',
  legendAwaySolution: 'Away solution',
  legendAwaySolutionMeaning: 'A solution of the module named below, cited here.',
  legendAwayContext: 'Away context',
  legendAwayContextMeaning: 'A context of the module named below, cited here.',
  legendAwayAssumption: 'Away assumption',
  legendAwayAssumptionMeaning: 'An assumption of the module named below, cited here.',
  legendAwayJustification: 'Away justification',
  legendAwayJustificationMeaning: 'A justification of the module named below, cited here.',
  legendModuleReference: 'Module reference',
  legendModuleReferenceMeaning: 'The whole argument of another module.',
  legendContractReference: 'Contract reference',
  legendContractReferenceMeaning: 'A contract module between modules.',
  legendPublic: 'Public',
  legendPublicMeaning: 'Other modules can cite it.',
  legendSupportedByContract: 'To be supported by contract',
  legendSupportedByContractMeaning: 'Support is to come from another module by a contract.',
  legendModule: 'Module',
  legendModuleMeaning: 'A part of the case that holds an argument, or other modules.',
  legendContractModule: 'Contract module',
  legendContractModuleMeaning: 'How goals of one module are supported by goals of others.',
  legendInterfaceConnector: 'Interface connector',
  legendInterfaceConnectorMeaning: 'Where a line meets an interface of the module.',
  legendModuleSupportedBy: 'Module supported by',
  legendModuleSupportedByMeaning: 'The module at the arrow supports the other.',
  legendModuleInContextOf: 'Module in context of',
  legendModuleInContextOfMeaning: 'The module at the arrow gives context to the other.',
  legendModuleComposite: 'Composite module relationship',
  legendModuleCompositeMeaning: 'The module at the arrow supports the other and gives it context.',
  legendModuleBothWays: 'Module relationships both ways',
  legendModuleBothWaysMeaning: 'Each arrowhead is read by itself: support, context or both.',
  legendAssuranceClaimPoint: 'Assurance claim point (ACP)',
  legendAssuranceClaimPointMeaning: 'Where a confidence argument is attached.',
  legendChallenge: 'Challenge',
  legendChallengeMeaning: 'Counter-evidence or a counter goal against what it points at.',
  legendDefeated: 'Defeated',
  legendDefeatedMeaning: 'No longer valid: a challenge of it holds.',
};

export type Words = typeof en;

const ja: Words = {
  toolbar: 'ダイアグラムの操作',
  zoomIn: '拡大',
  zoomOut: '縮小',
  fit: '全体を表示',
  panLeft: '左へ移動',
  panRight: '右へ移動',
  panUp: '上へ移動',
  panDown: '下へ移動',
  navigator: '論証ナビゲーター',
  drawing: 'ダイアグラム',
  details: '詳細',
  close: '閉じる',
  dark: 'ダーク',
  identifier: '識別子',
  kind: '種別',
  name: '名前',
  statement: '説明',
  module: 'モジュール',
  view: 'ダイアグラム',
  openModule: 'モジュール {module} を開く',
  glossary: '用語集',
  termText: 'テキスト',
  noDefinition: '定義なし',
  sacmClass: 'SACM クラス',
  declaration: '宣言',
  sacmId: 'SACM ID',
  marks: '印',
  listSeparator: '、',
  undeveloped: '未展開',
  uninstantiated: '未具体化',
  public: '公開',
  supportedByContract: '契約による支持予定',
  defeated: '反駁済み',
  reference: 'ここにも',
  goal: 'ゴール',
  strategy: '戦略',
  solution: 'ソリューション',
  context: 'コンテキスト',
  assumption: '仮定',
  justification: '正当化',
  moduleReference: 'モジュール参照',
  contractReference: '契約参照',
  choice: '選択',
  contract: '契約モジュール',
  neutral: 'GSN 種別不明',
  away: '外部{kind}',
  location: '場所',
  problems: '問題',
  error: 'エラー',
  warning: '警告',
  findings: 'レビューの指摘',
  finding: '指摘 {id}',
  stale: '記録後の変更',
  repair: '修正案',
  zoomLevel: '{percent}% 表示',
  hint: '矢印キーで要素を移動し、Enter で詳細を表示します。',
  panHint: '矢印キーでダイアグラムを動かし、+ と − で拡大・縮小します。',
  noSuchNode: 'このダイアグラムに要素 {name} はありません。',
  refusedFormat: 'このファイルには、このビューアーで表示できるダイアグラムがありません。',
  refusedVersion: 'このダイアグラムは形式バージョン {version} で、このビューアーでは表示できません。もう一度書き出すか、そのバージョンのビューアーで開いてください。',
  refusedLoad: 'ダイアグラムを読み込めませんでした。',
  legend: '凡例',
  legendGroupElements: '要素',
  legendGroupRelationships: '関係',
  legendGroupDecorators: '装飾',
  legendGroupModules: 'モジュール',
  legendGroupArchitecture: 'アーキテクチャビュー',
  legendGroupConfidence: '確信と異議',
  legendGoal: 'ゴール',
  legendGoalMeaning: '論証が真であると示す主張。',
  legendStrategy: '戦略',
  legendStrategyMeaning: 'ゴールを下位のゴールに分ける論じ方。',
  legendSolution: 'ソリューション',
  legendSolutionMeaning: 'ゴールが真である証拠。',
  legendContext: 'コンテキスト',
  legendContextMeaning: '主張を読む範囲や定義。',
  legendAssumption: '仮定',
  legendAssumptionMeaning: '裏付けなしに真とするもの。',
  legendJustification: '正当化',
  legendJustificationMeaning: 'ゴールや戦略が妥当である理由。',
  legendNeutral: 'GSN として描画しない要素',
  legendNeutralMeaning: 'GSN の種別が不明、または描画できない要素。',
  legendSupportedBy: 'サポート関係',
  legendSupportedByMeaning: '矢の先の要素が主張を支える。',
  legendInContextOf: 'コンテキスト関係',
  legendInContextOfMeaning: '矢の先を文脈として主張を読む。',
  legendNeutralRelationship: 'GSN として描画しない関係',
  legendNeutralRelationshipMeaning: '引用された関係。GSN にはこれを表す線がない。',
  legendUndeveloped: '未展開',
  legendUndevelopedMeaning: '支持がまだ与えられていない。',
  legendUninstantiated: '未具体化',
  legendUninstantiatedMeaning: 'まだ埋められていないパターンの要素。',
  legendMultiplicity: '多重度',
  legendMultiplicityMeaning: '関係をそれぞれについて繰り返す。',
  legendOptionality: '任意',
  legendOptionalityMeaning: '関係を省いてもよい。',
  legendChoice: '選択',
  legendChoiceMeaning: '下の線のうちいくつかを選ぶ。',
  legendAwayGoal: '外部ゴール',
  legendAwayGoalMeaning: '下に名前のあるモジュールのゴールを、ここで引用したもの。',
  legendAwaySolution: '外部ソリューション',
  legendAwaySolutionMeaning: '下に名前のあるモジュールのソリューションを、ここで引用したもの。',
  legendAwayContext: '外部コンテキスト',
  legendAwayContextMeaning: '下に名前のあるモジュールのコンテキストを、ここで引用したもの。',
  legendAwayAssumption: '外部仮定',
  legendAwayAssumptionMeaning: '下に名前のあるモジュールの仮定を、ここで引用したもの。',
  legendAwayJustification: '外部正当化',
  legendAwayJustificationMeaning: '下に名前のあるモジュールの正当化を、ここで引用したもの。',
  legendModuleReference: 'モジュール参照',
  legendModuleReferenceMeaning: '他のモジュールの論証全体。',
  legendContractReference: '契約参照',
  legendContractReferenceMeaning: 'モジュール間の契約モジュール。',
  legendPublic: '公開',
  legendPublicMeaning: '他のモジュールから引用できる。',
  legendSupportedByContract: '契約による支持予定',
  legendSupportedByContractMeaning: '支持は契約により他のモジュールから与えられる。',
  legendModule: 'モジュール',
  legendModuleMeaning: '論証または他のモジュールを含む、ケースの一部。',
  legendContractModule: '契約モジュール',
  legendContractModuleMeaning: 'モジュールのゴールが、他のモジュールのゴールにどう支えられるかを示す。',
  legendInterfaceConnector: 'インターフェースコネクタ',
  legendInterfaceConnectorMeaning: '線がモジュールのインターフェースにつながる箇所。',
  legendModuleSupportedBy: 'モジュールのサポート関係',
  legendModuleSupportedByMeaning: '矢の先のモジュールがもう一方を支える。',
  legendModuleInContextOf: 'モジュールのコンテキスト関係',
  legendModuleInContextOfMeaning: '矢の先のモジュールがもう一方に文脈を与える。',
  legendModuleComposite: 'モジュールの複合関係',
  legendModuleCompositeMeaning: '矢の先のモジュールがもう一方を支え、文脈も与える。',
  legendModuleBothWays: 'モジュールの双方向の関係',
  legendModuleBothWaysMeaning: '矢じりごとに読む。支持、文脈、またはその両方。',
  legendAssuranceClaimPoint: '保証主張点（ACP）',
  legendAssuranceClaimPointMeaning: '確信論証を結びつける箇所。',
  legendChallenge: '異議',
  legendChallengeMeaning: '矢の先に対する反証や反論ゴール。',
  legendDefeated: '反駁済み',
  legendDefeatedMeaning: 'それへの異議が成り立ち、もはや有効でない。',
};

/** The words for `language`, a BCP 47 tag: Japanese for `ja`, else English. */
export function wordsFor(language: string): Words {
  return languageOf(language) === 'ja' ? ja : en;
}

/** The interface language of `language`, a BCP 47 tag: Japanese for `ja`, else English. */
export function languageOf(language: string): 'en' | 'ja' {
  return language.toLowerCase().split('-')[0] === 'ja' ? 'ja' : 'en';
}

/** `template` with each `{name}` of `values` put in. */
export function fill(template: string, values: Record<string, string | number>): string {
  return template.replace(/\{(\w+)\}/g, (whole, name: string) => (name in values ? String(values[name]) : whole));
}

/** The kind of `node` in GSN words: an away element's as "Away goal". */
export function kindWords(words: Words, node: Pick<DiagramNode, 'kind' | 'away'>): string {
  // A kind a later minor adds is shown as one GSN does not name.
  const kind = words[node.kind as Kind] ?? words.neutral;
  if (!node.away) return kind;
  // English lowers the kind after "Away"; Japanese joins it as written.
  return fill(words.away, { kind: words === ja ? kind : kind.toLowerCase() });
}

/** What a Navigator's row says of its node to a screen reader before its text, which the drawing shows: its kind and marks, and the worst of its problems and findings (X7), which the drawing marks. */
export function kindAndMarks(
  words: Words,
  node: Pick<DiagramNode, 'kind' | 'away' | 'undeveloped' | 'supportedByContract' | 'uninstantiated' | 'defeated'>,
  worst: 'error' | 'warning' | null = null,
): string {
  const marks = [
    node.defeated ? words.defeated : null,
    node.undeveloped ? words.undeveloped : null,
    node.supportedByContract ? words.supportedByContract : null,
    node.uninstantiated ? words.uninstantiated : null,
    worst === 'error' ? words.error : worst === 'warning' ? words.warning : null,
  ].filter(Boolean);
  const kind = kindWords(words, node);
  return marks.length > 0 ? `${kind} (${marks.join(words.listSeparator)})` : kind;
}

/**
 * What a row of the Argument Navigator says beside its identifier, as the
 * app's does: the node's name, else its statement, else nothing; a name that
 * is the identifier again, or only spaces, says nothing more. The data says
 * it as `label` since X4, so it is there with Descriptions off.
 */
export function rowLabel(node: Pick<DiagramNode, 'identifier' | 'name' | 'statement' | 'label'>): string {
  // The core's, written whatever is chosen; an earlier page's from its name and statement.
  if (node.label !== undefined) return node.label;
  const name = node.name && node.name.trim() !== '' && node.name.trim() !== node.identifier.trim() ? node.name : null;
  const text = name || node.statement || '';
  return text.trim() === node.identifier.trim() ? '' : text;
}

/** The words of a legend entry (#1320), keyed by its codes as the app's are: its name, its meaning and its group's; null for a code the viewer has no words for. */
export function legendWords(words: Words, symbol: string, group: string): { name: string; meaning: string; group: string } | null {
  const capital = (code: string) => code.charAt(0).toUpperCase() + code.slice(1);
  const all = words as unknown as Record<string, string | undefined>;
  const name = all[`legend${capital(symbol)}`];
  const meaning = all[`legend${capital(symbol)}Meaning`];
  const named = all[`legendGroup${capital(group)}`];
  return name && meaning && named ? { name, meaning, group: named } : null;
}
