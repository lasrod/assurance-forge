// A problem in words (plan decision P5, docs/roadmap/milestone-1-problems.md).
// The core sends a code, its arguments and the elements it is about; this
// words it in the interface language. A GSN code names its elements by kind
// and identifier, as the diagram shows them. libSACM's codes are worded by
// code, as a refusal is, with the arguments that name what is wrong.

import type { NodeKind, Problem, ProblemElement } from '../core/Core';
import type { Language } from './messages';

type Words = Record<string, string>;

const en: Words = {
  'AF-GSN-001': 'Circular support: {all} support each other, so none of them is established.',
  'AF-GSN-001-self': 'Circular support: {a} supports itself, so it establishes nothing.',
  'AF-GSN-002': '{a} is supported by {b}, but in GSN nothing goes under a Solution, Context, Assumption or Justification.',
  'AF-GSN-003': '{a} has the context {b}, but in GSN nothing is joined to a Solution, Context, Assumption or Justification.',
  'AF-GSN-004': '{a} is supported by {b}, but in GSN a Context, Assumption or Justification is joined by InContextOf, not SupportedBy.',
  'AF-GSN-005': '{a} has {b} as its context, but in GSN only a Context, Assumption or Justification is context.',
  'AF-GSN-006': '{a} is supported by {b}, but in GSN a Strategy is supported only by Goals.',
  'AF-GSN-007': '{all} is a premise or conclusion of a relationship, but in GSN a Strategy is the reasoning between a Goal and its sub-goals.',
  'AF-GSN-007-many': '{all} are premises or conclusions of a relationship, but in GSN a Strategy is the reasoning between a Goal and its sub-goals.',
  'AF-GSN-008': '{a} supports nothing: a Strategy needs a Goal under it.',
  'AF-GSN-009': '{all} share the ID {identifier}: in GSN each element of a module has its own.',
  'AF-GSN-010': '{a} is marked undeveloped but is supported: the mark or the support is out of date.',
  'AF-GSN-011': '{a} is pattern notation: it is uninstantiated, or has a multiplicity ball. A delivered argument instantiates or removes it (GSN 1:3.1.3).',
  'AF-GSN-012': 'The line from {a} to {b} has a multiplicity ball, but {b} is not uninstantiated: what is below a ball stands for many instances.',
  'AF-GSN-013': 'The line from {a} to {b} has a hollow ball (optional) with a label, but only a solid ball takes a label.',
  'AF-GSN-014': '{a} is an away element with a line from it to {b}, but in GSN an away element is developed in the module that holds what it cites, not where it is repeated (GSN 1:4.3.2).',
  'AF-GSN-016': '{a} is an away element citing an element that {module} does not publish: the module has an interface, and only what an interface publishes is cited (GSN 2:9.6.7).',
  'AF-GSN-015': '{a} is an away element whose own text in the file does not match the element it cites ({differs}): GSN repeats that element’s exactly (GSN Table 1:4-1), and the diagram draws the cited element’s.',
  'AF-GSN-017': '{a} has a line from it to {b}, but in GSN nothing is joined under a module or contract reference: it stands for the whole argument of what it names, developed there (GSN Table 1:4-2).',
  'AF-GSN-018': '{a} has {b} as its context, but in GSN a contract reference only supports a goal (GSN Table 1:4-2).',
  'AF-GSN-019': '{a} names the module that holds it, or one that holds that module, or one whose module references lead back to them: the argument would support itself (GSN 1:4.3.7).',
  'AF-GSN-020': '{a} is marked to be supported by contract, yet it is supported in its own module: a goal whose support is to come by contract is not decomposed where it is (GSN 1:4.3.2). Clear the mark, or remove the support.',
  'AF-GSN-021': '{a} is a module or contract reference in a contract module, where neither can be used (GSN Table 1:4-1).',
  'AF-GSN-022': '{a} is marked to be supported by contract in a contract module, where that mark cannot be used (GSN Table 1:4-1).',
  'AF-GSN-023': '{a} is public, but a contract module cannot publish public elements (GSN 1:4.7.3).',
  'AF-GSN-024': '{a} is an away element citing an element that no interface taking part in its contract module publishes (GSN 1:4.7.3).',
  'AF-GSN-025': 'Circular support across modules: {all} support each other through away elements, references or contracts.',
  'AF-GSN-025-self': 'Circular support across modules: {a} supports itself through away elements, references or contracts.',
  'AF-GSN-026': '{a} is supported in its own module, yet the contract module {contract} cites it as a goal requiring support.',
  'AF-REG-001': '{a} is evidence for nothing: it supports and challenges nothing.',
  'AF-REG-002': '{a} has no location: it cites no resource with a location, and no other document.',
  'AF-REG-003': 'The resource “{name}” is cited by nothing.',
  'AF-REG-003-id': 'A resource ({a}) is cited by nothing.',
  'AF-REG-004': '{a} has no evidence and no argument under it, and is not marked undeveloped or to be supported by contract.',
  'AF-GLOS-001': '{count} terms have the text “{text}”, so where it is used it could mean any of them.',
  'AF-GLOS-002': 'The term “{text}” has no definition.',
  'AF-GLOS-003': '{a} uses “{text}”, which the glossary does not define.',
  'check-explicit-strategy': '{a} is supported directly by a sub-claim, with no strategy saying how: a candidate for AR.2.',
  'check-evidence-trace': '{a} has no evidence below it and is not marked undeveloped or to be supported by contract: a candidate for EV.1.',
  'check-evidence-citation-precision': '{a} cites an artifact without a section, table, figure or test identifier: a candidate for EV.4.',
  'check-evidence-control-attributes': '{a} gives no owner, version, status, date or location: a candidate for EV.7.',
  'check-evidence-state-fixed': '{a} cites content that may change, with no fixed version: a candidate for EV.8.',
  'AF-REVIEW-101': 'Finding {finding} on {a}: {problem}',
  'AF-REVIEW-101-agent': 'Finding {finding} on {a}, by the agent {client}: {problem}',
  'AF-REVIEW-102': 'Finding {finding} on {a}, which has changed since it was filed: {problem}',
  'AF-REVIEW-102-agent': 'Finding {finding} on {a}, by the agent {client}, which has changed since it was filed: {problem}',
  'AF-VIEW-001': '{a}: the GSN type the file records for it does not agree with what it is, so it is not used.',
  'AF-VIEW-002': '{a} is declared defeated, or as cited without being a citation, which the diagram does not draw yet: it is drawn neutral.',
  'AF-VIEW-003': '{a} is neither plainly evidence nor plainly context: it is drawn neutral.',
  'AF-VIEW-004': '{a} is a citation that is not an away element: it cites an element of its own package, or is a cited relationship. It is drawn neutral.',
  'AF-VIEW-005': '{a} is an abstract (uninstantiated) relationship, which the diagram does not mark on its line.',
  'AF-VIEW-006': '{a} is of a kind the diagram does not draw.',
  'AF-VIEW-008': 'The declaration of the relationship {a} is not drawn.',
  'AF-VIEW-009': 'An end of the relationship {a} cannot be placed in the diagram.',
  'AF-VIEW-009-end': 'The end {end} of the relationship {a} cannot be placed in the diagram.',
  'AF-VIEW-010': 'The relationship {a} is between artifacts, which the diagram does not draw.',
  'AF-VIEW-011': 'The relationship {a} is defeated: it is drawn neutral.',
  'AF-VIEW-012': 'The meta-claims of {a} are not drawn.',
  'AF-VIEW-013': 'The structure of the Strategy {a} is not drawn.',
  'AF-VIEW-016': 'The multiplicity of {a} is not drawn: its value is neither many nor optional, or no line of support or context reaches it.',
  'AF-VIEW-017': 'The multiplicity of {a} is not drawn: several lines reach it, and the file does not say which one it is on.',
  'AF-VIEW-018': 'The multiplicity label of {a} is not drawn: it has no solid ball, or the label does not name one of its implementation constraints with text to show.',
  'AF-VIEW-019': '{a} is a citation but not an away element, so it is drawn neutral: it cites nothing, an element the diagram does not draw, an element of a kind no away element repeats (a reference citing a goal, an assumption or a justification, a claim citing a solution or a context, a counter goal or counter evidence), an away element of another module, or a chain of interface citations that does not end in the module it publishes.',
  'AF-VIEW-020': '{a} cites an element of another file, which is not opened: it is drawn neutral.',
  'AF-VIEW-021': '{a} cites an element of another module but is declared neither as cited nor as the kind of that element: it is drawn neutral.',
  'AF-VIEW-022': '{a} is a contract reference whose contract module is held in an interface, or in an assurance case package\'s binding, which is not drawn, so it does not open.',
  'AF-VIEW-023': '{a} has the to-be-supported-by-contract tag, but it is not drawn: {a} is not a goal declared as needing support, it is a counter goal, or the tag does not say true. The tag is kept as the file has it.',
  'SACM-ABS-001': 'An element is abstract where SACM 2.3 does not allow it, or the other way round.',
  'SACM-CITE-001': 'An element cites another but is not marked as a citation.',
  'SACM-CITE-002': 'An assertion is declared as cited but does not cite an assertion.',
  'SACM-EXPR-001': 'A text has both an expression and a content, and SACM 2.3 says it has one or the other.',
  'SACM-ID-002': 'An id is not a valid XML name.',
  'SACM-ID-003': 'Elements share a gid, which must be unique.',
  'SACM-ID-004': 'An id has white space around it, which is read and saved without it.',
  'SACM-MULT-001': 'An element has more or fewer of something than SACM 2.3 allows.',
  'SACM-PKG-001': 'A package holds an element SACM 2.3 does not allow in it.',
  'SACM-PKG-002': 'An interface is not inside the package it implements.',
  'SACM-REF-001': 'A reference names no element of the file.',
  'SACM-REF-002': 'A reference names an element of the wrong kind.',
  'SACM-REF-003': 'A reference names content the file keeps but this version does not read, so it is not checked.',
  'SACM-XMI-004': 'An element has no id: it is given one, which a save writes.',
};

const ja: Words = {
  'AF-GSN-001': '循環した支持：{all} が互いを支持しているため、どれも立証されません。',
  'AF-GSN-001-self': '循環した支持：{a} が自分自身を支持しているため、何も立証しません。',
  'AF-GSN-002': '{a} は {b} に支持されていますが、GSN では{kindA}は末端です。下には何も置けません。',
  'AF-GSN-003': '{a} にはコンテキスト {b} がありますが、GSN では{kindA}は末端です。何も結び付けられません。',
  'AF-GSN-004': '{a} は {b} に支持されていますが、{kindB}はコンテキストを与えるものです。GSN では SupportedBy ではなく InContextOf で結びます。',
  'AF-GSN-005': '{a} のコンテキストが {b} ですが、GSN でコンテキストになるのはコンテキスト、前提、正当化だけです。',
  'AF-GSN-006': '{a} は {b} に支持されていますが、GSN では戦略を支えられるのはゴールだけです。',
  'AF-GSN-007': '{all} が関係の前提または結論になっていますが、GSN では戦略はゴールとサブゴールの間の推論です。',
  'AF-GSN-007-many': '{all} が関係の前提または結論になっていますが、GSN では戦略はゴールとサブゴールの間の推論です。',
  'AF-GSN-008': '{a} は何も支持していません。戦略の下にはゴールが必要です。',
  'AF-GSN-009': '{all} が ID {identifier} を共有しています。GSN ではモジュール内の要素ごとに固有の ID を持ちます。',
  'AF-GSN-010': '{a} は未展開の印が付いていますが、支持されています。印か支持のどちらかが古くなっています。',
  'AF-GSN-011': '{a} はパターンの記法です（未具体化、または多重度の丸が付いています）。提出する論証では具体化するか削除します（GSN 1:3.1.3）。',
  'AF-GSN-012': '{a} から {b} への線に多重度の丸がありますが、{b} は未具体化ではありません。丸の下の要素は多数のインスタンスを表します。',
  'AF-GSN-013': '{a} から {b} への線の白丸（任意）にラベルがありますが、ラベルを付けられるのは黒丸だけです。',
  'AF-GSN-014': '{a} は外部要素ですが、{b} への線が出ています。GSN では外部要素は引用先の要素を持つモジュールで展開し、繰り返した場所では展開しません（GSN 1:4.3.2）。',
  'AF-GSN-016': '{a} は、{module} が公開していない要素を引用する外部要素です。このモジュールにはインターフェースがあり、引用できるのはインターフェースが公開する要素だけです（GSN 2:9.6.7）。',
  'AF-GSN-017': '{a} から {b} への線がありますが、GSN ではモジュール参照や契約参照の下には何もつなぎません。参照は参照先の論証全体を表し、その論証は参照先で展開されます（GSN 表 1:4-2）。',
  'AF-GSN-018': '{a} は {b} をコンテキストとしていますが、GSN では契約参照はゴールを支持するだけです（GSN 表 1:4-2）。',
  'AF-GSN-019': '{a} は、自身を含むモジュール、それを含むモジュール、またはモジュール参照によってそれらに戻ってくるモジュールを参照しています。その論証が自分自身を支持することになります（GSN 1:4.3.7）。',
  'AF-GSN-020': '{a} は契約による支持予定の印が付いていますが、自身のモジュールで支持されています。契約で支持する予定のゴールは、そのモジュールでは分解しません（GSN 1:4.3.2）。印を外すか、支持を取り除いてください。',
  'AF-GSN-021': '{a} は契約モジュールの中のモジュール参照または契約参照です。契約モジュールではどちらも使えません（GSN 表 1:4-1）。',
  'AF-GSN-022': '{a} は契約モジュールの中で契約による支持予定の印が付いています。契約モジュールではこの印は使えません（GSN 表 1:4-1）。',
  'AF-GSN-023': '{a} は公開されていますが、契約モジュールは公開要素を公開できません（GSN 1:4.7.3）。',
  'AF-GSN-024': '{a} は、その契約モジュールに参加するどのインターフェースも公開していない要素を引用する外部要素です（GSN 1:4.7.3）。',
  'AF-GSN-025': 'モジュールをまたぐ循環した支持：{all} が外部要素・参照・契約を通じて互いを支持しています。',
  'AF-GSN-025-self': 'モジュールをまたぐ循環した支持：{a} が外部要素・参照・契約を通じて自分自身を支持しています。',
  'AF-GSN-026': '{a} は自身のモジュールで支持されていますが、契約モジュール {contract} が支持を要するゴールとして引用しています。',
  'AF-GSN-015': '{a} は外部要素ですが、ファイル内の自身の文が引用先の要素と一致しません（{differs}）。GSN では引用先をそのまま繰り返し（GSN 表 1:4-1）、図には引用先の要素の文を描いています。',
  'AF-REG-001': '{a} は何も支持せず、何にも異議を唱えていない証拠です。',
  'AF-REG-002': '{a} には場所がありません。場所のあるリソースも、他の文書も引用していません。',
  'AF-REG-003': 'リソース「{name}」はどこからも引用されていません。',
  'AF-REG-003-id': 'リソース（{a}）はどこからも引用されていません。',
  'AF-REG-004': '{a} には証拠もその下の論証もなく、未展開の印も契約による支持予定の印もありません。',
  'AF-GLOS-001': '{count} 個の用語が「{text}」という語を持つため、使われた箇所でどれを指すか決まりません。',
  'AF-GLOS-002': '用語「{text}」に定義がありません。',
  'AF-GLOS-003': '{a} が使う「{text}」は用語集で定義されていません。',
  'check-explicit-strategy': '{a} は戦略を介さずに下位の主張で直接支持されています（AR.2 の候補）。',
  'check-evidence-trace': '{a} の下に証拠がなく、未展開の印も契約による支持予定の印もありません（EV.1 の候補）。',
  'check-evidence-citation-precision': '{a} は節・表・図・試験 ID を示さずに成果物を引用しています（EV.4 の候補）。',
  'check-evidence-control-attributes': '{a} には所有者・版・状態・日付・場所のいずれもありません（EV.7 の候補）。',
  'check-evidence-state-fixed': '{a} は変わりうる内容を、固定した版なしに引用しています（EV.8 の候補）。',
  'AF-REVIEW-101': '{a} への指摘 {finding}：{problem}',
  'AF-REVIEW-101-agent': '{a} への指摘 {finding}（エージェント {client}）：{problem}',
  'AF-REVIEW-102': '{a} への指摘 {finding}（記録後に {a} が変更されました）：{problem}',
  'AF-REVIEW-102-agent': '{a} への指摘 {finding}（エージェント {client}、記録後に {a} が変更されました）：{problem}',
  'AF-VIEW-001': '{a}：ファイルに記録された GSN の種類が要素と一致しないため、使っていません。',
  'AF-VIEW-002': '{a} は反駁済みとして、または引用ではないのに引用として宣言されており、図ではまだ描けないため中立の形で描いています。',
  'AF-VIEW-003': '{a} は証拠ともコンテキストとも明確でないため、中立の形で描いています。',
  'AF-VIEW-004': '{a} は外部要素ではない引用です。同じパッケージの要素を引用しているか、引用された関係です。中立の形で描いています。',
  'AF-VIEW-005': '{a} は抽象（未具体化）の関係ですが、図ではその線に印を付けていません。',
  'AF-VIEW-006': '{a} は図で描かない種類の要素です。',
  'AF-VIEW-008': '関係 {a} の宣言は描いていません。',
  'AF-VIEW-009': '関係 {a} の端を図に置けません。',
  'AF-VIEW-009-end': '関係 {a} の端 {end} を図に置けません。',
  'AF-VIEW-010': '関係 {a} は成果物どうしの関係で、図では描きません。',
  'AF-VIEW-011': '関係 {a} は反駁済みのため、中立の形で描いています。',
  'AF-VIEW-012': '{a} のメタ主張は描いていません。',
  'AF-VIEW-013': '戦略 {a} の構造は描いていません。',
  'AF-VIEW-016': '{a} の多重度は描いていません。値が many でも optional でもないか、支持またはコンテキストの線が届いていません。',
  'AF-VIEW-017': '{a} の多重度は描いていません。複数の線が届いており、ファイルはどの線のものかを示していません。',
  'AF-VIEW-018': '{a} の多重度のラベルは描いていません。黒丸がないか、ラベルが、その要素の実装制約のうち文のあるものの 1 つを指していません。',
  'AF-VIEW-019': '{a} は引用ですが外部要素ではないため、中立の形で描いています。何も引用していないか、図で描かない要素や、外部要素が繰り返せない種類の要素(ゴール・前提・正当化を引用する参照、ソリューション・コンテキストを引用する主張、反論ゴール、反証)を引用しているか、別のモジュールの外部要素を引用しているか、インターフェースの引用の連鎖が公開するモジュールで終わっていません。',
  'AF-VIEW-020': '{a} は別のファイルの要素を引用しています。そのファイルは開かないため、中立の形で描いています。',
  'AF-VIEW-021': '{a} は別のモジュールの要素を引用していますが、引用としても、その要素の種類としても宣言されていないため、中立の形で描いています。',
  'AF-VIEW-022': '{a} は契約参照ですが、参照先の契約モジュールは描画されないインターフェースまたは保証ケースパッケージのバインディングの中にあるため、開けません。',
  'AF-VIEW-023': '{a} には契約による支持予定のタグがありますが、描いていません。{a} が支持を要すると宣言されたゴールでないか、反論ゴールであるか、タグの値が true ではありません。タグはファイルのとおりに残しています。',
  'SACM-ABS-001': 'SACM 2.3 が認めない箇所で要素が抽象になっている、またはその逆です。',
  'SACM-CITE-001': '要素が別の要素を引用していますが、引用として示されていません。',
  'SACM-CITE-002': '主張が引用として宣言されていますが、主張を引用していません。',
  'SACM-EXPR-001': '文に式と内容の両方がありますが、SACM 2.3 ではどちらか一方です。',
  'SACM-ID-002': 'ID が有効な XML 名ではありません。',
  'SACM-ID-003': '要素が gid を共有していますが、gid は一意でなければなりません。',
  'SACM-ID-004': 'ID の前後に空白があり、空白を除いて読み込み、保存します。',
  'SACM-MULT-001': '要素が持つものの数が SACM 2.3 の認める数と合いません。',
  'SACM-PKG-001': 'パッケージに SACM 2.3 が認めない要素があります。',
  'SACM-PKG-002': 'インターフェースが実装するパッケージの中にありません。',
  'SACM-REF-001': '参照がファイル内のどの要素も指していません。',
  'SACM-REF-002': '参照が種類の異なる要素を指しています。',
  'SACM-REF-003': '参照が、ファイルには残っているがこのバージョンでは読めない内容を指しているため、確認していません。',
  'SACM-XMI-004': 'ID のない要素があります。ID を付けて読み込み、保存時に書き出します。',
};

const fallback: Record<Language, string> = {
  en: 'libSACM reported a finding about the file.',
  ja: 'libSACM がファイルについて指摘しました。',
};

const KINDS: Record<Language, Record<NodeKind, string>> = {
  en: {
    goal: 'Goal',
    strategy: 'Strategy',
    solution: 'Solution',
    context: 'Context',
    assumption: 'Assumption',
    justification: 'Justification',
    moduleReference: 'Module Reference',
    contractReference: 'Contract Reference',
    neutral: 'element',
    module: 'Module',
    contract: 'Contract Module',
  },
  ja: {
    goal: 'ゴール',
    strategy: '戦略',
    solution: 'ソリューション',
    context: 'コンテキスト',
    assumption: '前提',
    justification: '正当化',
    moduleReference: 'モジュール参照',
    contractReference: '契約参照',
    neutral: '要素',
    module: 'モジュール',
    contract: '契約モジュール',
  },
};

const LIST: Record<Language, string> = { en: ', ', ja: '、' };

/** An away element's own texts that differ (AF-GSN-015's `differs`), as Element Properties names them. */
const OWN_TEXTS: Record<Language, Record<string, string>> = {
  en: { identifier: 'ID', name: 'name', statement: 'description' },
  ja: { identifier: 'ID', name: '名前', statement: '説明' },
};

/** The `differs` argument's texts in words, in the order the core gives them. */
function ownTexts(differs: string, language: Language): string {
  return differs
    .split(' ')
    .filter(Boolean)
    .map((text) => OWN_TEXTS[language][text] ?? text)
    .join(LIST[language]);
}

/** Arguments whose values are libSACM's English prose, not names. */
const PROSE = new Set(['error', 'message', 'reason', 'detail', 'label']);

/** An element as the diagram shows it: its kind and identifier, or its SACM id when it is not drawn. */
export function elementName(element: ProblemElement, language: Language): string {
  if (element.identifier === null) return element.id;
  return element.kind ? `${KINDS[language][element.kind]} ${element.identifier}` : element.identifier;
}

/** The problem in words, without its code: what the Problems panel shows. */
export function wordProblem(problem: Problem, language: Language): string {
  const words = language === 'ja' ? ja : en;
  const [a, b] = problem.elements;
  const argument = (name: string) => problem.arguments.find((each) => each.name === name)?.value.value;
  const end = argument('end');
  const key = variant(problem, end !== undefined);
  const known = words[key];
  if (known !== undefined) {
    const values: Record<string, string> = {
      a: a ? elementName(a, language) : '',
      b: b ? elementName(b, language) : '',
      kindA: KINDS[language][a?.kind ?? 'neutral'],
      kindB: KINDS[language][b?.kind ?? 'neutral'],
      all: problem.elements.map((element) => elementName(element, language)).join(LIST[language]),
      identifier: a?.identifier ?? a?.id ?? '',
      end: end === undefined ? '' : String(end),
      text: String(argument('text') ?? ''),
      name: String(argument('name') ?? ''),
      count: String(problem.elements.length),
      // A review finding (FI10): its id and its problem's first line.
      finding: String(argument('finding') ?? ''),
      problem: String(argument('problem') ?? ''),
      // The agent that filed it, if one did (FI5).
      client: String(argument('client') ?? ''),
      // An away element's own texts that differ (AF-GSN-015).
      differs: ownTexts(String(argument('differs') ?? ''), language),
      // The module that does not publish what an away element cites (AF-GSN-016).
      module: String(argument('module') ?? ''),
      // The contract module whose top away goal cites a supported goal (AF-GSN-026).
      contract: String(argument('contract') ?? ''),
    };
    const sentence = known.replace(/\{(\w+)\}/g, (_, name: string) => values[name] ?? `{${name}}`);
    // libSACM's own codes are general; the arguments say what is wrong.
    return problem.code.startsWith('SACM-') ? withArguments(sentence, problem) : sentence;
  }
  return withArguments(fallback[language], problem);
}

/** Which form of the code's words fits: one element or several, an end named or not. */
function variant(problem: Problem, hasEnd: boolean): string {
  const many = problem.elements.length > 1;
  if ((problem.code === 'AF-GSN-001' || problem.code === 'AF-GSN-025') && !many) return `${problem.code}-self`;
  if (problem.code === 'AF-GSN-007' && many) return 'AF-GSN-007-many';
  if (problem.code === 'AF-VIEW-009' && hasEnd) return 'AF-VIEW-009-end';
  if (problem.code === 'AF-REG-003' && !problem.arguments.some((argument) => argument.name === 'name')) return 'AF-REG-003-id';
  if ((problem.code === 'AF-REVIEW-101' || problem.code === 'AF-REVIEW-102') && problem.arguments.some((argument) => argument.name === 'client')) return `${problem.code}-agent`;
  return problem.code;
}

/** `sentence`, then the arguments that name what is wrong: ids, names, counts. */
function withArguments(sentence: string, problem: Problem): string {
  const named = problem.arguments
    .filter((argument) => !PROSE.has(argument.name))
    .filter((argument) => argument.value.type === 'count' || argument.value.value.length <= 80)
    .map((argument) => `${argument.name}: ${String(argument.value.value)}`);
  return named.length > 0 ? `${sentence} (${named.join(', ')})` : sentence;
}

/** The code, its requirement and, for what was read, where in the file: the row's meta. */
export function problemMeta(problem: Problem, language: Language): string {
  const parts = [problem.code];
  if (problem.requirement) parts.push(problem.requirement);
  if (problem.line !== null) parts.push(language === 'ja' ? `${problem.line} 行` : `line ${problem.line}`);
  return parts.join(' · ');
}
