// The viewer's own words (DX23 of docs/roadmap/diagram-export.md), in English
// and Japanese: its buttons, its panes, the GSN kinds and, for what readers
// can see (X4), the glossary, the views of modules and the SACM details. The data carries
// codes and the case's text, never sentences; the page is in the language it
// was exported in.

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
  outline: 'Outline',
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
  undeveloped: 'Undeveloped',
  uninstantiated: 'Uninstantiated',
  public: 'Public',
  supportedByContract: 'To be supported by contract',
  repeated: 'repeated',
  goal: 'Goal',
  strategy: 'Strategy',
  solution: 'Solution',
  context: 'Context',
  assumption: 'Assumption',
  justification: 'Justification',
  moduleReference: 'Module reference',
  contractReference: 'Contract reference',
  neutral: 'GSN type unknown',
  away: 'Away {kind}',
  zoomLevel: 'Zoom {percent}%',
  hint: 'Arrow keys move between elements; Enter shows the details.',
  noSuchNode: 'This diagram has no element {name}.',
  refusedFormat: 'This file does not hold a diagram this viewer can show.',
  refusedVersion: 'This diagram is of format version {version}, which this viewer cannot show. Export it again, or open it with the viewer of that version.',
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
  outline: 'アウトライン',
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
  undeveloped: '未展開',
  uninstantiated: '未具体化',
  public: '公開',
  supportedByContract: '契約による支持予定',
  repeated: '再掲',
  goal: 'ゴール',
  strategy: '戦略',
  solution: 'ソリューション',
  context: 'コンテキスト',
  assumption: '仮定',
  justification: '正当化',
  moduleReference: 'モジュール参照',
  contractReference: '契約参照',
  neutral: 'GSN 種別不明',
  away: '外部{kind}',
  zoomLevel: '{percent}% 表示',
  hint: '矢印キーで要素を移動し、Enter で詳細を表示します。',
  noSuchNode: 'このダイアグラムに要素 {name} はありません。',
  refusedFormat: 'このファイルには、このビューアーで表示できるダイアグラムがありません。',
  refusedVersion: 'このダイアグラムは形式バージョン {version} で、このビューアーでは表示できません。もう一度書き出すか、そのバージョンのビューアーで開いてください。',
};

/** The words for `language`, a BCP 47 tag: Japanese for `ja`, else English. */
export function wordsFor(language: string): Words {
  return language.toLowerCase().split('-')[0] === 'ja' ? ja : en;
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

/** What a node is called to a screen reader and in the details' heading: its kind, identifier and name, or statement when it has no name. */
export function nodeLabel(words: Words, node: DiagramNode): string {
  const text = (node.name?.trim() || node.statement?.trim()) ?? '';
  const marks = [
    node.undeveloped ? words.undeveloped : null,
    node.supportedByContract ? words.supportedByContract : null,
    node.uninstantiated ? words.uninstantiated : null,
  ].filter(Boolean);
  const head = [kindWords(words, node), node.identifier.trim()].filter(Boolean).join(' ');
  const withMarks = marks.length > 0 ? `${head} (${marks.join(', ')})` : head;
  return text ? `${withMarks}: ${text}` : withMarks;
}
