// A problem in words (plan decision P5, docs/roadmap/milestone-1-problems.md).
// The core sends a code, its arguments and the elements it is about; this
// words it in the interface language. A GSN code names its elements by kind
// and identifier, as the diagram shows them. libSACM's codes are worded by
// code, as a refusal is, with the arguments that name what is wrong.
//
// The interactive export's viewer words the problems it carries with these
// same words (X7 of docs/roadmap/diagram-export.md), so this module imports
// nothing but types, a finding's summary and the slots of quoted texts, which
// import nothing: the viewer holds nothing of the app's design system (DX20).

import { codeList } from '../shared/codeList';
import { findingSummary } from '../shared/findingSummary';
import { slot, unslotted } from '../shared/slots';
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
  'AF-GSN-007': '{all} is a premise or conclusion of a relationship, but in GSN a Strategy or choice is the reasoning between a Goal and its sub-goals.',
  'AF-GSN-007-many': '{all} are premises or conclusions of a relationship, but in GSN a Strategy or choice is the reasoning between a Goal and its sub-goals.',
  'AF-GSN-008': '{a} supports nothing: a Strategy or choice needs a Goal under it.',
  'AF-GSN-009': '{all} share the ID {identifier}: in GSN each element of a module has its own.',
  'AF-GSN-010': '{a} is marked undeveloped but is supported: the mark or the support is out of date.',
  'AF-GSN-011': '{a} is pattern notation: it is uninstantiated, has a multiplicity ball, or is a choice. A delivered argument instantiates or removes it.',
  'AF-GSN-012': 'The line from {a} to {b} has a multiplicity ball, but {b} is not uninstantiated: what is below a ball stands for many instances.',
  'AF-GSN-013': 'The line from {a} to {b} has a hollow ball (optional) with a label, but only a solid ball takes a label.',
  'AF-GSN-014': '{a} is an away element with a line from it to {b}, but an away element is not developed where it is repeated.',
  'AF-GSN-016': '{a} is an away element citing an element that the interface of {module} does not publish.',
  'AF-GSN-016-file': '{a} is an away element citing an element that the interface of {module}, in {file}, does not publish.',
  'AF-GSN-015': '{a} is an away element whose own text in the file does not match the element it cites ({differs}). The diagram draws what it cites.',
  'AF-GSN-017': '{a} has a line from it to {b}, but in GSN nothing is joined under a module or contract reference.',
  'AF-GSN-018': '{a} has {b} as its context, but in GSN a contract reference only supports a goal.',
  'AF-GSN-019': '{a} names its own module, a module holding that one, or one whose module references lead back to them: the argument would support itself.',
  'AF-GSN-020': '{a} is marked to be supported by contract, yet it is supported in its own module. Clear the mark, or remove the support.',
  'AF-GSN-021': '{a} is a module or contract reference in a contract module, where neither can be used.',
  'AF-GSN-022': '{a} is marked to be supported by contract in a contract module, where that mark cannot be used.',
  'AF-GSN-023': '{a} is public, but a contract module cannot publish public elements.',
  'AF-GSN-024': '{a} is an away element citing an element that no interface taking part in its contract module publishes.',
  'AF-GSN-025': 'Circular support across modules: {all} support each other through away elements, references or contracts.',
  'AF-GSN-025-self': 'Circular support across modules: {a} supports itself through away elements, references or contracts.',
  'AF-GSN-026': '{a} is supported in its own module, yet the contract module {contract} cites it as a goal requiring support.',
  'AF-GSN-034': '{a} is marked defeated, but no challenge targets it.',
  'AF-GSN-034-line': 'The line from {a} to {b} is marked defeated, but no challenge targets it.',
  'AF-GSN-034-challenge': 'The challenge from {a} is marked defeated, but no challenge targets it.',
  'AF-GSN-035': '{a} is the confidence argument of the line from {b} to {c}, but holds that line in its own argument: the confidence is circular.',
  'AF-GSN-036': '{a} is an away element joined to nothing: no line reaches it.',
  'AF-GSN-037': '{a} is a counter goal with no argument or evidence under it, and is not marked undeveloped.',
  'AF-GSN-027': '{all} uses {token}, which no parameter declares.',
  'AF-GSN-027-many': '{all} use {token}, which no parameter declares.',
  'AF-GSN-028': 'No name, statement or label uses the parameter {token}.',
  'AF-GSN-029': '{a} uses {tokens}, but is not marked uninstantiated.',
  'AF-GSN-030': '{a} is at the pattern’s top, where one Goal belongs.',
  'AF-GSN-030-none': 'The pattern has no Goal at its top.',
  'AF-GSN-030-many': 'Several nodes are at the pattern’s top, where one Goal belongs: {all}.',
  'AF-GSN-031': 'The pattern has no {topic}.',
  'AF-GSN-032': 'The pattern’s description has no {topic}.',
  'AF-GSN-033': '{a} still holds {tokens}, a parameter of its pattern left unfilled.',
  'AF-GSN-033-many': '{a} still holds {tokens}, parameters of its pattern left unfilled.',
  'AF-REG-001': '{a} is evidence for nothing: it supports and challenges nothing.',
  'AF-REG-002': '{a} has no location: it cites no resource with a location, and no other document.',
  'AF-REG-003': 'Nothing in this file cites the resource “{name}”.',
  'AF-LANG-001': 'The case has texts with no language, so they are treated as English.',
  'AF-REG-003-id': 'Nothing in this file cites an unnamed resource ({a}).',
  'AF-REG-005': 'Nothing in this file cites the artifact “{name}”.',
  'AF-REG-005-id': 'Nothing in this file cites an unnamed artifact ({a}).',
  'AF-GLOS-001': '{count} terms have the text “{text}”, so where it is used it could mean any of them.',
  'AF-GLOS-002': 'The term “{text}” has no definition.',
  'AF-GLOS-003': '{a} uses “{text}”, which the glossary does not define.',
  'check-explicit-strategy': '{a} is supported directly by a sub-claim, with no strategy saying how: a candidate for AR.2.',
  'check-evidence-trace': '{a} has no evidence below it and is not marked undeveloped or to be supported by contract: a candidate for EV.1.',
  'check-evidence-citation-precision': '{a} cites a whole artifact, with no section, table, figure, test identifier or fragment, and no non-document file path: a candidate for EV.4.',
  'check-evidence-control-attributes': '{a} gives no owner, version, status, date or location: a candidate for EV.7.',
  'check-evidence-state-fixed': '{a} cites content that may change, with no fixed version or date: a candidate for EV.8.',
  'check-evidence-state-fixed-branch': '{a} cites a location on the branch “{branch}”, which moves: a candidate for EV.8. Pin it to a tag or a commit.',
  'check-evidence-restated': '{a} restates its work product, with identifiers, a file path or numbers, instead of naming and locating it: a candidate for EV.10.',
  'check-claim-requirement-phrasing': '{a} uses “shall”, “must”, “is required to” or “needs to”, so may state a requirement, not what holds: a candidate for CL.1.',
  'check-challenge-requirement-phrasing': '{a} uses “shall”, “must”, “is required to” or “needs to”, so may state a requirement, not what could fail: a candidate for CL.1.',
  'AF-REVIEW-101': 'Finding {finding} on {a}: {problem}',
  'AF-REVIEW-101-agent': 'Finding {finding} on {a}, by the agent {client}: {problem}',
  'AF-REVIEW-102': 'Finding {finding} on {a}, which has changed since it was filed: {problem}',
  'AF-REVIEW-102-agent': 'Finding {finding} on {a}, by the agent {client}, which has changed since it was filed: {problem}',
  'AF-VIEW-001': '{a}: the GSN type the file records for it does not agree with what it is, so it is not used.',
  'AF-VIEW-002': '{a} is drawn neutral: it is defeated with no record of its kind, or declared as cited without being a citation.',
  'AF-VIEW-003': '{a} is neither plainly evidence nor plainly context: it is drawn neutral.',
  'AF-VIEW-004': '{a} is a citation that is not an away element: it cites within its own package, or is a cited relationship. It is drawn neutral.',
  'AF-VIEW-005': '{a} is an abstract (uninstantiated) relationship, which the diagram does not mark on its line.',
  'AF-VIEW-006': '{a} is of a kind the diagram does not draw.',
  'AF-VIEW-008': 'The declaration of the relationship {a} is not drawn.',
  'AF-VIEW-009': 'An end of the relationship {a} cannot be placed in the diagram.',
  'AF-VIEW-009-end': 'The end {end} of the relationship {a} cannot be placed in the diagram.',
  'AF-VIEW-010': 'The relationship {a} is between artifacts, which the diagram does not draw.',
  'AF-VIEW-012': 'The meta-claims of {a} are not drawn.',
  'AF-VIEW-013': 'The structure of the Strategy {a} is not drawn.',
  'AF-VIEW-016': 'The multiplicity of {a} is not drawn: its value is neither many nor optional, or no line of support or context reaches it.',
  'AF-VIEW-017': 'The multiplicity of {a} is not drawn: several lines reach it, and the file does not say which one it is on.',
  'AF-VIEW-018': 'The multiplicity label of {a} is not drawn: it has no solid ball, or the label names none of its implementation constraints with text.',
  'AF-VIEW-019': '{a} is a citation but not an away element, so it is drawn neutral: its citation is not one an away element makes.',
  'AF-VIEW-020': '{a} cites an element of another file, which is not read here: it is drawn neutral.',
  'AF-VIEW-021': '{a} cites an element of another module but is declared neither as cited nor as the kind of that element: it is drawn neutral.',
  'AF-VIEW-022': '{a} is a contract reference whose contract module is in an interface or an assurance case package’s binding, not drawn, so it does not open.',
  'AF-VIEW-023': '{a}’s to-be-supported-by-contract tag is not drawn: {a} is not a goal declared as needing support, is a counter goal, or the tag is not true.',
  'AF-VIEW-024': '{a} is tagged as a choice, but no choice is drawn: it is not reasoning drawn as a Strategy, or another role tag differs.',
  'AF-VIEW-025': '{a}’s bounds are not what its label says.',
  'AF-VIEW-026': '{a} cites an element of a linked file that could not be read: it is drawn neutral.',
  'AF-VIEW-027': '{a} cites an element the linked file does not hold: it is drawn neutral.',
  'AF-VIEW-028': '{a} is a GSN Context, which SACM 2.3 has no class for: it is drawn neutral, with its text.',
  'AF-VIEW-029': '{a} is a GSN Metamodel choice, which SACM 2.3 has no class for: it is drawn neutral, with its text.',
  'AF-VIEW-030': '{a} is a GSN away context, whose SACM 2.3 class is not settled: it is drawn neutral, with its text.',
  'AF-VIEW-031': '{a}’s undeveloped tag is not drawn: {a} is not a strategy, or the tag is not true.',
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
  'SACM-SEC-004': 'The file has more findings than are listed: libSACM’s check stopped at its limit of {limit} on what it lists.',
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
  'AF-GSN-007': '{all} が関係の前提または結論になっていますが、GSN では戦略と選択はゴールとサブゴールの間の推論です。',
  'AF-GSN-007-many': '{all} が関係の前提または結論になっていますが、GSN では戦略と選択はゴールとサブゴールの間の推論です。',
  'AF-GSN-008': '{a} は何も支持していません。戦略と選択の下にはゴールが必要です。',
  'AF-GSN-009': '{all} が ID {identifier} を共有しています。GSN ではモジュール内の要素ごとに固有の ID を持ちます。',
  'AF-GSN-010': '{a} は未展開の印が付いていますが、支持されています。印か支持のどちらかが古くなっています。',
  'AF-GSN-011': '{a} はパターンの記法です（未具体化、多重度の丸が付いている、または選択です）。提出する論証では具体化するか削除します。',
  'AF-GSN-012': '{a} から {b} への線に多重度の丸がありますが、{b} は未具体化ではありません。丸の下の要素は多数のインスタンスを表します。',
  'AF-GSN-013': '{a} から {b} への線の白丸（任意）にラベルがありますが、ラベルを付けられるのは黒丸だけです。',
  'AF-GSN-014': '{a} は外部要素ですが、{b} への線が出ています。外部要素は繰り返した場所では展開しません。',
  'AF-GSN-016': '{a} は、{module} のインターフェースが公開していない要素を引用する外部要素です。',
  'AF-GSN-016-file': '{a} は、{file} の {module} のインターフェースが公開していない要素を引用する外部要素です。',
  'AF-GSN-017': '{a} から {b} への線がありますが、GSN ではモジュール参照や契約参照の下には何もつなぎません。',
  'AF-GSN-018': '{a} は {b} をコンテキストとしていますが、GSN では契約参照はゴールを支持するだけです。',
  'AF-GSN-019': '{a} は、自身のモジュール、それを含むモジュール、またはモジュール参照でそれらに戻るモジュールを参照しています。論証が自分自身を支持することになります。',
  'AF-GSN-020': '{a} は契約による支持予定の印が付いていますが、自身のモジュールで支持されています。印を外すか、支持を取り除いてください。',
  'AF-GSN-021': '{a} は契約モジュールの中のモジュール参照または契約参照です。契約モジュールではどちらも使えません。',
  'AF-GSN-022': '{a} は契約モジュールの中で契約による支持予定の印が付いています。契約モジュールではこの印は使えません。',
  'AF-GSN-023': '{a} は公開されていますが、契約モジュールは公開要素を公開できません。',
  'AF-GSN-024': '{a} は、その契約モジュールに参加するどのインターフェースも公開していない要素を引用する外部要素です。',
  'AF-GSN-025': 'モジュールをまたぐ循環した支持：{all} が外部要素・参照・契約を通じて互いを支持しています。',
  'AF-GSN-025-self': 'モジュールをまたぐ循環した支持：{a} が外部要素・参照・契約を通じて自分自身を支持しています。',
  'AF-GSN-026': '{a} は自身のモジュールで支持されていますが、契約モジュール {contract} が支持を要するゴールとして引用しています。',
  'AF-GSN-034': '{a} は反駁済みですが、これを対象とする異議がありません。',
  'AF-GSN-034-line': '{a} から {b} への線は反駁済みですが、これを対象とする異議がありません。',
  'AF-GSN-034-challenge': '{a} からの異議は反駁済みですが、これを対象とする異議がありません。',
  'AF-GSN-035': '{a} は {b} から {c} への線の確信論証ですが、自身の論証にその線を含んでいるため、確信が循環しています。',
  'AF-GSN-036': '{a} は何にもつながっていない外部要素です。どの線もつながっていません。',
  'AF-GSN-037': '{a} は反論ゴールですが、その下に論証も証拠もなく、未展開の印もありません。',
  'AF-GSN-027': '{all} が使う {token} を宣言するパラメータがありません。',
  'AF-GSN-027-many': '{all} が使う {token} を宣言するパラメータがありません。',
  'AF-GSN-028': 'パラメータ {token} を使う名前・説明・ラベルがありません。',
  'AF-GSN-029': '{a} は {tokens} を使っていますが、未具体化の印がありません。',
  'AF-GSN-030': '{a} がパターンの最上位にありますが、最上位には一つのゴールが必要です。',
  'AF-GSN-030-none': 'パターンの最上位にゴールがありません。',
  'AF-GSN-030-many': 'パターンの最上位に複数のノードがあります。最上位には一つのゴールが必要です：{all}。',
  'AF-GSN-031': 'パターンに{topic}がありません。',
  'AF-GSN-032': 'パターンの説明に{topic}がありません。',
  'AF-GSN-033': '{a} にパターンのパラメータ {tokens} が値を入れないまま残っています。',
  'AF-GSN-033-many': '{a} にパターンのパラメータ {tokens} が値を入れないまま残っています。',
  'AF-GSN-015': '{a} は外部要素ですが、ファイル内の自身の文が引用先の要素と一致しません（{differs}）。図には引用先の要素の文を描いています。',
  'AF-REG-001': '{a} は何も支持せず、何にも異議を唱えていない証拠です。',
  'AF-REG-002': '{a} には場所がありません。場所のあるリソースも、他の文書も引用していません。',
  'AF-REG-003': 'このファイルにはリソース「{name}」を引用しているものがありません。',
  'AF-LANG-001': 'ケースに言語のないテキストがあるため、英語として扱っています。',
  'AF-REG-003-id': 'このファイルには名前のないリソース（{a}）を引用しているものがありません。',
  'AF-REG-005': 'このファイルには成果物「{name}」を引用しているものがありません。',
  'AF-REG-005-id': 'このファイルには名前のない成果物（{a}）を引用しているものがありません。',
  'AF-GLOS-001': '{count} 個の用語が「{text}」という語を持つため、使われた箇所でどれを指すか決まりません。',
  'AF-GLOS-002': '用語「{text}」に定義がありません。',
  'AF-GLOS-003': '{a} が使う「{text}」は用語集で定義されていません。',
  'check-explicit-strategy': '{a} は戦略を介さずに下位の主張で直接支持されています（AR.2 の候補）。',
  'check-evidence-trace': '{a} の配下に証拠がなく、未展開の印も契約による支持予定の印もありません（EV.1 の候補）。',
  'check-evidence-citation-precision': '{a} は節・表・図・試験 ID・フラグメントも、文書以外のファイルのパスも示さずに成果物全体を引用しています（EV.4 の候補）。',
  'check-evidence-control-attributes': '{a} は所有者・版・状態・日付・場所のいずれも示していません（EV.7 の候補）。',
  'check-evidence-state-fixed': '{a} は版も日付も固定せずに、変わりうる内容を引用しています（EV.8 の候補）。',
  'check-evidence-state-fixed-branch': '{a} はブランチ「{branch}」上の場所を引用しており、その内容は固定されていません（EV.8 の候補）。タグかコミットに固定してください。',
  'check-evidence-restated': '{a} は作業成果物を名指しして場所を示す代わりに、識別子・ファイルのパス・数値でその内容を書き写しています（EV.10 の候補）。',
  'check-claim-requirement-phrasing': '{a} は“shall”・“must”・“is required to”・“needs to” のいずれかを使っており、成り立つことではなく要求を述べている可能性があります（CL.1 の候補）。',
  'check-challenge-requirement-phrasing': '{a} は“shall”・“must”・“is required to”・“needs to” のいずれかを使っており、起こりうる不成立ではなく要求を述べている可能性があります（CL.1 の候補）。',
  'AF-REVIEW-101': '{a} への指摘 {finding}：{problem}',
  'AF-REVIEW-101-agent': '{a} への指摘 {finding}（エージェント {client}）：{problem}',
  'AF-REVIEW-102': '{a} への指摘 {finding}（記録後に {a} が変更されました）：{problem}',
  'AF-REVIEW-102-agent': '{a} への指摘 {finding}（エージェント {client}、記録後に {a} が変更されました）：{problem}',
  'AF-VIEW-001': '{a}：ファイルに記録された GSN の種類が要素と一致しないため、使っていません。',
  'AF-VIEW-002': '{a} は反駁済みで元の要素の種類がファイルに記録されていないか、引用ではないのに引用として宣言されているため、中立の形で描いています。',
  'AF-VIEW-003': '{a} は証拠ともコンテキストとも明確でないため、中立の形で描いています。',
  'AF-VIEW-004': '{a} は外部要素ではない引用です。同じパッケージの要素を引用しているか、引用された関係です。中立の形で描いています。',
  'AF-VIEW-005': '{a} は抽象（未具体化）の関係ですが、図ではその線に印を付けていません。',
  'AF-VIEW-006': '{a} は図で描かない種類の要素です。',
  'AF-VIEW-008': '関係 {a} の宣言は描いていません。',
  'AF-VIEW-009': '関係 {a} の端を図に置けません。',
  'AF-VIEW-009-end': '関係 {a} の端 {end} を図に置けません。',
  'AF-VIEW-010': '関係 {a} は成果物どうしの関係で、図では描きません。',
  'AF-VIEW-012': '{a} のメタ主張は描いていません。',
  'AF-VIEW-013': '戦略 {a} の構造は描いていません。',
  'AF-VIEW-016': '{a} の多重度は描いていません。値が many でも optional でもないか、支持またはコンテキストの線が届いていません。',
  'AF-VIEW-017': '{a} の多重度は描いていません。複数の線が届いており、ファイルはどの線のものかを示していません。',
  'AF-VIEW-018': '{a} の多重度のラベルは描いていません。黒丸がないか、ラベルが文のある実装制約のどれも指していません。',
  'AF-VIEW-019': '{a} は引用ですが外部要素ではないため、中立の形で描いています。その引用は外部要素の引用の形ではありません。',
  'AF-VIEW-020': '{a} は別のファイルの要素を引用していますが、ここでは読み込まないため、中立の形で描いています。',
  'AF-VIEW-021': '{a} は別のモジュールの要素を引用していますが、引用としても、その要素の種類としても宣言されていないため、中立の形で描いています。',
  'AF-VIEW-022': '{a} は契約参照ですが、その契約モジュールは描かないインターフェースか保証ケースパッケージのバインディングの中にあるため、開きません。',
  'AF-VIEW-023': '{a} の契約による支持予定のタグは描いていません。{a} が支持を要すると宣言されたゴールでないか、反論ゴールであるか、タグの値が true ではありません。',
  'AF-VIEW-024': '{a} には選択のタグがありますが、選択として描いていません。戦略として描く推論でないか、別の役割のタグがあります。',
  'AF-VIEW-025': '{a} の上限・下限がラベルの示す数と合いません。',
  'AF-VIEW-026': '{a} はリンクされたファイルの要素を引用していますが、そのファイルを読めなかったため、中立の形で描いています。',
  'AF-VIEW-027': '{a} はリンクされたファイルにない要素を引用しているため、中立の形で描いています。',
  'AF-VIEW-028': '{a} は GSN のコンテキストで、SACM 2.3 に対応するクラスがないため、テキストとともに中立の形で描いています。',
  'AF-VIEW-029': '{a} は GSN メタモデルの選択で、SACM 2.3 に対応するクラスがないため、テキストとともに中立の形で描いています。',
  'AF-VIEW-030': '{a} は GSN のアウェイコンテキストで、SACM 2.3 のクラスが定まっていないため、テキストとともに中立の形で描いています。',
  'AF-VIEW-031': '{a} の未展開のタグは描いていません。{a} が戦略でないか、タグの値が true ではありません。',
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
  'SACM-SEC-004': 'ファイルには一覧にない指摘もあります。libSACM の確認が一覧の上限（{limit}）で止まりました。',
  'SACM-XMI-004': 'ID のない要素があります。ID を付けて読み込み、保存時に書き出します。',
};

/**
 * What a problem row's toggletip says (U8 of docs/roadmap/ui-text.md): the
 * standard's clause, and the rule a long sentence carried, short, so that
 * the row says only what is wrong and where. By code, for each variant.
 */
const enTips: Words = {
  'AF-GSN-011': 'GSN 1:3.1.3',
  'AF-GSN-014': 'GSN 1:4.3.2: an away element is developed in the module that holds what it cites.',
  'AF-GSN-015': 'GSN Table 1:4-1: an away element repeats the element it cites exactly.',
  'AF-GSN-016': 'GSN 2:9.6.7: where a module has an interface, only what the interface publishes is cited.',
  'AF-GSN-017': 'GSN Table 1:4-2: a reference stands for the whole argument of what it names, developed there.',
  'AF-GSN-018': 'GSN Table 1:4-2',
  'AF-GSN-019': 'GSN 1:4.3.7',
  'AF-GSN-020': 'GSN 1:4.3.2: a goal to be supported by contract is not decomposed in its own module.',
  'AF-GSN-027': 'GSN Table 1:3-2: a token in curly brackets is instantiated. Its parameter says what it means.',
  'AF-GSN-029': 'GSN Table 1:3-2: a token belongs in an uninstantiated element. A concrete one is copied as it is.',
  'AF-GSN-032': 'GSN 1:3.4: a pattern should say what it is for, when it applies, and what work remains.',
  'AF-GSN-033': 'GSN 1:3.1.3: a delivered argument holds every pattern element instantiated. Type the value in its place.',
  'AF-GSN-021': 'GSN Table 1:4-1',
  'AF-GSN-022': 'GSN Table 1:4-1',
  'AF-GSN-023': 'GSN 1:4.7.3',
  'AF-GSN-024': 'GSN 1:4.7.3',
  'AF-GSN-034': 'GSN 1:6.3.7, 1:6.3.11: defeat is the outcome of a valid challenge. Challenge it, or clear the defeat where its menu offers it.',
  'AF-GSN-035': 'GSN 1:5.1.1: a confidence argument argues about the line its ACP is on. Remove the ACP, or a line that closes the circle.',
  'AF-GSN-036': 'An away element cites an element of another module where this module uses it. Connect it under a goal or strategy, or remove it.',
  'AF-GSN-037': 'GSN 1:6.3.8: a challenge is complete only once an argument supporting it is developed and evidenced. Develop it, or mark it undeveloped.',
  'AF-LANG-001': 'The file names no language for them, so they are shown and edited as English. The file is not changed until you set their language.',
  'AF-VIEW-019': 'It cites nothing, an undrawn element, another module’s away element, a kind no away element repeats, or interface citations not ending in the publishing module.',
  'AF-VIEW-023': 'The tag is kept as the file has it.',
  'AF-VIEW-031': 'A goal is marked undeveloped by its declaration, not by this tag. The tag is kept as the file has it.',
  'AF-VIEW-024': 'The tag is kept as the file has it.',
  'AF-VIEW-025': 'A label "m of n" is an upper bound of m. The tags are kept as the file has them.',
  'check-evidence-state-fixed-branch': 'A URL cannot tell a branch from a tag: a version number (v0.7.0) reads as a tag, 7 to 40 hex digits as a commit.',
};

const jaTips: Words = {
  'AF-GSN-011': 'GSN 1:3.1.3',
  'AF-GSN-014': 'GSN 1:4.3.2：外部要素は、引用先の要素を持つモジュールで展開します。',
  'AF-GSN-015': 'GSN 表 1:4-1：外部要素は引用先の要素をそのまま繰り返します。',
  'AF-GSN-016': 'GSN 2:9.6.7：モジュールにインターフェースがあれば、引用できるのはインターフェースが公開する要素だけです。',
  'AF-GSN-017': 'GSN 表 1:4-2：参照は参照先の論証全体を表し、その論証は参照先で展開されます。',
  'AF-GSN-018': 'GSN 表 1:4-2',
  'AF-GSN-019': 'GSN 1:4.3.7',
  'AF-GSN-020': 'GSN 1:4.3.2：契約で支持する予定のゴールは、自身のモジュールでは分解しません。',
  'AF-GSN-027': 'GSN 表 1:3-2：波括弧の中のトークンは具体化されます。その意味はパラメータが示します。',
  'AF-GSN-029': 'GSN 表 1:3-2：トークンは未具体化の要素に書きます。具体的な要素はそのまま写されます。',
  'AF-GSN-032': 'GSN 1:3.4：パターンは、目的、適用できる場面、残る作業を述べるべきです。',
  'AF-GSN-033': 'GSN 1:3.1.3：提出する論証では、パターンの要素はすべて具体化されています。トークンの代わりに値を書きます。',
  'AF-GSN-021': 'GSN 表 1:4-1',
  'AF-GSN-022': 'GSN 表 1:4-1',
  'AF-GSN-023': 'GSN 1:4.7.3',
  'AF-GSN-024': 'GSN 1:4.7.3',
  'AF-GSN-034': 'GSN 1:6.3.7、1:6.3.11：反駁は妥当な異議の結果です。異議を唱えるか、メニューで外せる場合は反駁済みの印を外します。',
  'AF-GSN-035': 'GSN 1:5.1.1：確信論証は、その ACP が付いた線について論じます。ACP か、循環を閉じる線を削除します。',
  'AF-GSN-036': '外部要素は、他のモジュールの要素をこのモジュールが使う場所で引用します。ゴールか戦略の下につなぐか、削除します。',
  'AF-GSN-037': 'GSN 1:6.3.8：異議は、それを支持する論証が展開され証拠で裏付けられて初めて完結します。展開するか、未展開の印を付けます。',
  'AF-LANG-001': 'ファイルにはその言語が書かれていないため、英語として表示・編集します。言語を設定するまで、ファイルは変更しません。',
  'AF-VIEW-019': '何も引用していないか、描かない要素、別のモジュールの外部要素、外部要素が繰り返せない種類の要素、または公開するモジュールで終わらないインターフェースの引用を引用しています。',
  'AF-VIEW-023': 'タグはファイルのとおりに残しています。',
  'AF-VIEW-031': 'ゴールの未展開の印は、このタグではなく宣言で表します。タグはファイルのとおりに残しています。',
  'AF-VIEW-024': 'タグはファイルのとおりに残しています。',
  'AF-VIEW-025': 'ラベル「m of n」は上限 m です。タグはファイルのとおりに残しています。',
  'check-evidence-state-fixed-branch': 'URL ではブランチとタグを区別できません。版番号（v0.7.0）を含む参照はタグ、7〜40 桁の 16 進数はコミットとみなします。',
};

/** Every problem's words and every row's toggletip, by language: for the test of their length (UT11). */
export const PROBLEM_WORDS: Record<Language, Readonly<Words>> = { en, ja };
export const PROBLEM_TIPS: Record<Language, Readonly<Words>> = { en: enTips, ja: jaTips };

/** What the problem row's toggletip says, or null when it has none: the standard's clause, and the rule. */
export function problemTip(problem: Problem, language: Language): string | null {
  const tips = PROBLEM_TIPS[language];
  // A form of the code with a tip of its own (EV.8 on a branch, #998).
  return tips[variant(problem, false)] ?? tips[problem.code] ?? null;
}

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
    choice: 'Choice',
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
    choice: '選択',
    neutral: '要素',
    module: 'モジュール',
    contract: '契約モジュール',
  },
};

const LIST: Record<Language, string> = { en: ', ', ja: '、' };

/** An agent with no name, which the core stamps blank (#965), after "the agent": as `agentsUnnamedAfterAgent` says it, kept here since these words import nothing. */
const UNNAMED_AGENT: Record<Language, string> = { en: 'with no name', ja: '（名前なし）' };

/** An away element's own texts that differ (AF-GSN-015's `differs`), as Element Properties names them. */
const OWN_TEXTS: Record<Language, Record<string, string>> = {
  en: { identifier: 'ID', name: 'name', statement: 'description' },
  ja: { identifier: 'ID', name: '名前', statement: '説明' },
};

/** A topic the pattern's own checks name (AF-GSN-031, AF-GSN-032), as Pattern Properties labels it. */
const PATTERN_TOPICS: Record<Language, Record<string, string>> = {
  en: { identifier: 'identifier', version: 'version', intent: 'intent', applicability: 'applicability', consequences: 'consequences' },
  ja: { identifier: '識別子', version: 'バージョン', intent: '意図', applicability: '適用可能性', consequences: '結果' },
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

/** What a problem's words read of it: its code, its arguments and the elements it names. */
export type WordedProblem = Pick<Problem, 'code' | 'arguments' | 'elements'>;

/** The problem in words, without its code: what the Problems panel shows, and an export's viewer (X7). */
export function wordProblem(problem: WordedProblem, language: Language): string {
  const { text, quoted } = wordProblemQuoting(problem, language);
  return unslotted(text, quoted);
}

/** A case's text a problem's words quote, with its language: null for none, marked English (#1307); "" for a term's text, in no language (LG7). */
export interface ProblemQuote {
  text: string;
  language: string | null;
}

/**
 * The problem in words, each case's text it quotes held by its `slot`, with
 * the texts and their languages (WCAG 3.1.2, #1190): an argument the core
 * gives a language (a resource's name, a glossary finding's text).
 */
export function wordProblemQuoting(problem: WordedProblem, language: Language): { text: string; quoted: ProblemQuote[] } {
  const words = language === 'ja' ? ja : en;
  const [a, b, c] = problem.elements;
  const quoted: ProblemQuote[] = [];
  const argument = (name: string) => problem.arguments.find((each) => each.name === name)?.value.value;
  // A case's text: its slot, in the order the sentence meets it.
  const quoting = (name: string) => {
    const given = problem.arguments.find((each) => each.name === name);
    const value = String(given?.value.value ?? '');
    if (given?.language === undefined || value === '') return value;
    quoted.push({ text: value, language: given.language });
    return slot(quoted.length - 1);
  };
  const end = argument('end');
  const key = variant(problem, end !== undefined);
  const known = words[key];
  if (known !== undefined) {
    const values: Record<string, string> = {
      a: a ? elementName(a, language) : '',
      b: b ? elementName(b, language) : '',
      // The lower end of a line part of its own confidence argument (AF-GSN-035).
      c: c ? elementName(c, language) : '',
      kindA: KINDS[language][a?.kind ?? 'neutral'],
      kindB: KINDS[language][b?.kind ?? 'neutral'],
      all: problem.elements.map((element) => elementName(element, language)).join(LIST[language]),
      identifier: a?.identifier ?? a?.id ?? '',
      end: end === undefined ? '' : String(end),
      text: quoting('text'),
      name: quoting('name'),
      count: String(problem.elements.length),
      // What libSACM's validation lists at most, in bytes, as MiB (SACM-SEC-004).
      limit: `${Math.round(Number(argument('max') ?? 0) / (1024 * 1024))} MiB`,
      // A review finding (FI10): its id, and its problem's first line, which
      // the core gives, said as its summary, as the Review tab's row says it (#1031).
      finding: String(argument('finding') ?? ''),
      problem: findingSummary(String(argument('problem') ?? '')),
      // The agent that filed it, if one did (FI5).
      // One with no name, which the core stamps blank (#965), as one.
      client: String(argument('client') ?? '').trim() === '' ? UNNAMED_AGENT[language] : String(argument('client')),
      // An away element's own texts that differ (AF-GSN-015).
      differs: ownTexts(String(argument('differs') ?? ''), language),
      // The module that does not publish what an away element cites (AF-GSN-016).
      module: String(argument('module') ?? ''),
      // The linked file that module is in (SF4), as Element Properties names it.
      file: String(argument('file') ?? ''),
      // The contract module whose top away goal cites a supported goal (AF-GSN-026).
      contract: String(argument('contract') ?? ''),
      // A pattern's token, and the tokens a concrete node uses (AF-GSN-027 to 029).
      token: String(argument('token') ?? ''),
      // The branch a location of a piece of evidence is on (EV.8, #998).
      branch: String(argument('branch') ?? ''),
      tokens: String(argument('tokens') ?? '')
        .split(' {')
        .map((each, at) => (at === 0 ? each : `{${each}`))
        .join(LIST[language]),
      // What the pattern lacks (AF-GSN-031, AF-GSN-032).
      topic: PATTERN_TOPICS[language][String(argument('topic') ?? '')] ?? String(argument('topic') ?? ''),
    };
    // A slot a sentence does not say is no quote of it: the texts are numbered by their slots.
    const sentence = known.replace(/\{(\w+)\}/g, (_, name: string) => values[name] ?? `{${name}}`);
    // libSACM's own codes are general; the arguments say what is wrong.
    // SACM-SEC-004's one argument, its limit, is in the sentence with its unit.
    if (problem.code.startsWith('SACM-') && problem.code !== 'SACM-SEC-004') return { text: withArguments(unslotted(sentence, quoted), problem), quoted: [] };
    return { text: sentence, quoted };
  }
  return { text: withArguments(fallback[language], problem), quoted: [] };
}

/** Which form of the code's words fits: one element or several, an end named or not. */
function variant(problem: WordedProblem, hasEnd: boolean): string {
  const many = problem.elements.length > 1;
  if ((problem.code === 'AF-GSN-001' || problem.code === 'AF-GSN-025') && !many) return `${problem.code}-self`;
  // A module of a linked file: one of this case may have the same name (SF4).
  if (problem.code === 'AF-GSN-016' && problem.arguments.some((argument) => argument.name === 'file')) return 'AF-GSN-016-file';
  if (problem.code === 'AF-GSN-007' && many) return 'AF-GSN-007-many';
  if (problem.code === 'AF-GSN-027' && many) return 'AF-GSN-027-many';
  // Several tokens left in one instance (T5): the core joins them with a space.
  if (problem.code === 'AF-GSN-033' && problem.arguments.some((argument) => argument.name === 'tokens' && String(argument.value.value).includes(' {')))
    return 'AF-GSN-033-many';
  if (problem.code === 'AF-GSN-030') return problem.elements.length === 0 ? 'AF-GSN-030-none' : many ? 'AF-GSN-030-many' : problem.code;
  // A defeated line, or a challenge of a line, which names only its challenger (G7).
  if (problem.code === 'AF-GSN-034' && problem.arguments.some((argument) => argument.name === 'line'))
    return many ? 'AF-GSN-034-line' : 'AF-GSN-034-challenge';
  if (problem.code === 'AF-VIEW-009' && hasEnd) return 'AF-VIEW-009-end';
  // A Resource or an Artifact with no name (#1380): by its id, as the dialog names one.
  if ((problem.code === 'AF-REG-003' || problem.code === 'AF-REG-005') && !problem.arguments.some((argument) => argument.name === 'name'))
    return `${problem.code}-id`;
  // A location on a branch (EV.8, #998): which branch, and to pin it.
  if (problem.code === 'check-evidence-state-fixed' && problem.arguments.some((argument) => argument.name === 'branch')) return 'check-evidence-state-fixed-branch';
  if ((problem.code === 'AF-REVIEW-101' || problem.code === 'AF-REVIEW-102') && problem.arguments.some((argument) => argument.name === 'client')) return `${problem.code}-agent`;
  return problem.code;
}

/** `sentence`, then the arguments that name what is wrong: ids, names, counts. */
function withArguments(sentence: string, problem: WordedProblem): string {
  const named = problem.arguments
    .filter((argument) => !PROSE.has(argument.name))
    .filter((argument) => argument.value.type === 'count' || argument.value.value.length <= 80)
    .map((argument) => `${argument.name}: ${String(argument.value.value)}`);
  return named.length > 0 ? `${sentence} (${codeList(named)})` : sentence;
}

/** The code, its requirement and, for what was read, where in the file: the row's meta. */
export function problemMeta(problem: Problem, language: Language): string {
  const parts = [problem.code];
  if (problem.requirement) parts.push(problem.requirement);
  if (problem.line !== null) parts.push(language === 'ja' ? `${problem.line} 行` : `line ${problem.line}`);
  return parts.join(' · ');
}
