function ie(e) {
	return e.module ? `[${e.module}]${e.identifier}` : e.identifier;
}
var b = (e) => typeof e == "object" && !!e && !Array.isArray(e);
function K(e) {
	return "refused" in e;
}
function r(e) {
	return b(e) && b(e.drawing) && Array.isArray(e.nodes) && Array.isArray(e.outline) && typeof e.title == "string";
}
var i = /* @__PURE__ */ new Set([
	"goal",
	"strategy",
	"solution",
	"context",
	"assumption",
	"justification",
	"moduleReference",
	"contractReference",
	"choice",
	"neutral",
	"module",
	"contract"
]);
function a(e) {
	if (!b(e) || typeof e.name != "string" || !b(e.value)) return null;
	let { type: t, value: n } = e.value;
	return t === "text" && typeof n == "string" || t === "count" && typeof n == "number" && Number.isFinite(n) ? {
		name: e.name,
		value: {
			type: t,
			value: n
		}
	} : null;
}
function o(e) {
	return !b(e) || typeof e.id != "string" ? null : {
		id: e.id,
		...typeof e.identifier == "string" ? { identifier: e.identifier } : {},
		...typeof e.kind == "string" && i.has(e.kind) ? { kind: e.kind } : {}
	};
}
function s(e) {
	return e.name?.trim() || e.value;
}
function c(e) {
	return e.name?.trim() ? e.nameLanguage : "";
}
function l(e, t) {
	return t === null ? e.setAttribute("lang", "en") : typeof t == "string" && e.setAttribute("lang", t.replace(/_/g, "-")), e;
}
function u({ title: e, titleParts: t }) {
	return Array.isArray(t) && t.every((e) => b(e) && typeof e.text == "string") && t.map((e) => e.text).join("") === e ? t : [{ text: typeof e == "string" ? e : "" }];
}
function d(e, t = []) {
	let n = t.filter((t) => Number.isInteger(t.start) && Number.isInteger(t.end) && t.start >= 0 && t.end > t.start && t.end <= e.length).sort((e, t) => e.start - t.start), r = [], i = 0;
	for (let t of n) t.start < i || (t.start > i && r.push(e.slice(i, t.start)), r.push({
		use: t,
		text: e.slice(t.start, t.end)
	}), i = t.end);
	return i < e.length && r.push(e.slice(i)), r;
}
// ui/src/viewer/links.ts
function f(e, t) {
	if (t === "") return -1;
	let n = e.map((e, t) => ({
		node: e,
		index: t
	})).filter(({ node: n, index: r }) => n.identifier.trim() === t && e.findIndex((e) => e.id === n.id) === r);
	if (n.length === 1) return n[0].index;
	let r = n.filter(({ node: e }) => !e.away);
	return r.length === 1 ? r[0].index : -1;
}
// ui/src/viewer/subset.ts
function p(e, t) {
	let n = t.trim();
	if (n === "") return -1;
	let r = f(e, n);
	if (r >= 0) return r;
	let i = e.findIndex((e) => e.module !== void 0 && ie(e) === n);
	return i >= 0 ? i : e.findIndex((e) => e.id === n);
}
function m(e) {
	return (e ?? "").split(/[\s,]+/).filter(Boolean);
}
function h(e, t) {
	let n = e[t]?.id;
	return e.flatMap((e, t) => e.id === n ? [t] : []);
}
function ee(e, t, n) {
	return h(e, t).find((e) => n[e]) ?? t;
}
function te(e, t, n = []) {
	if (t.every(Boolean)) return [...e];
	let r = [], i = [];
	for (let a of e) {
		let e = a.node < n.length ? ee(n, a.node, t) : a.node;
		if (t[e]) {
			for (; i.length > 0 && i[i.length - 1] >= a.level;) i.pop();
			r.push({
				...a,
				node: e,
				level: i.length + 1
			}), i.push(a.level);
		}
	}
	return r;
}
var g = 120, ne = typeof Intl.Segmenter == "function" ? new Intl.Segmenter(void 0, { granularity: "sentence" }) : null, _ = typeof Intl.Segmenter == "function" ? new Intl.Segmenter(void 0, { granularity: "grapheme" }) : null, v = /(?:(?:^|[\s(])(?:[Ee]\.[Gg]|[Ii]\.[Ee]|[Cc]f|[Vv]iz|[Vv]s|Mr|Mrs|Ms|Dr|Rev)|^(?:[0-9]+|[A-Za-z]))\.$/, y = 57345, [re, e, t, x] = [
	57344,
	y,
	57354,
	57355
].map((e) => String.fromCharCode(e)), S = RegExp(`${re}([${e}-${t}]+)${x}`);
function C(e) {
	return re + String(e).replace(/\d/g, (e) => String.fromCharCode(y + Number(e))) + x;
}
function w(e, t) {
	return e.split(S).map((e, t) => t % 2 == 0 ? e : Number([...e].map((e) => e.charCodeAt(0) - y).join(""))).map((e) => typeof e == "string" ? e : t[e]?.text ?? C(e)).join("");
}
// ui/src/i18n/problems.ts
var T = {
	"AF-GSN-001": "Circular support: {all} support each other, so none of them is established.",
	"AF-GSN-001-self": "Circular support: {a} supports itself, so it establishes nothing.",
	"AF-GSN-002": "{a} is supported by {b}, but in GSN nothing goes under a Solution, Context, Assumption or Justification.",
	"AF-GSN-003": "{a} has the context {b}, but in GSN nothing is joined to a Solution, Context, Assumption or Justification.",
	"AF-GSN-004": "{a} is supported by {b}, but in GSN a Context, Assumption or Justification is joined by InContextOf, not SupportedBy.",
	"AF-GSN-005": "{a} has {b} as its context, but in GSN only a Context, Assumption or Justification is context.",
	"AF-GSN-006": "{a} is supported by {b}, but in GSN a Strategy is supported only by Goals.",
	"AF-GSN-007": "{all} is a premise or conclusion of a relationship, but in GSN a Strategy or choice is the reasoning between a Goal and its sub-goals.",
	"AF-GSN-007-many": "{all} are premises or conclusions of a relationship, but in GSN a Strategy or choice is the reasoning between a Goal and its sub-goals.",
	"AF-GSN-008": "{a} supports nothing: a Strategy or choice needs a Goal under it.",
	"AF-GSN-009": "{all} share the ID {identifier}: in GSN each element of a module has its own.",
	"AF-GSN-010": "{a} is marked undeveloped but is supported: the mark or the support is out of date.",
	"AF-GSN-011": "{a} is pattern notation: it is uninstantiated, has a multiplicity ball, or is a choice. A delivered argument instantiates or removes it.",
	"AF-GSN-012": "The line from {a} to {b} has a multiplicity ball, but {b} is not uninstantiated: what is below a ball stands for many instances.",
	"AF-GSN-013": "The line from {a} to {b} has a hollow ball (optional) with a label, but only a solid ball takes a label.",
	"AF-GSN-014": "{a} is an away element with a line from it to {b}, but an away element is not developed where it is repeated.",
	"AF-GSN-016": "{a} is an away element citing an element that the interface of {module} does not publish.",
	"AF-GSN-016-file": "{a} is an away element citing an element that the interface of {module}, in {file}, does not publish.",
	"AF-GSN-015": "{a} is an away element whose own text in the file does not match the element it cites ({differs}). The diagram draws what it cites.",
	"AF-GSN-017": "{a} has a line from it to {b}, but in GSN nothing is joined under a module or contract reference.",
	"AF-GSN-018": "{a} has {b} as its context, but in GSN a contract reference only supports a goal.",
	"AF-GSN-019": "{a} names its own module, a module holding that one, or one whose module references lead back to them: the argument would support itself.",
	"AF-GSN-020": "{a} is marked to be supported by contract, yet it is supported in its own module. Clear the mark, or remove the support.",
	"AF-GSN-021": "{a} is a module or contract reference in a contract module, where neither can be used.",
	"AF-GSN-022": "{a} is marked to be supported by contract in a contract module, where that mark cannot be used.",
	"AF-GSN-023": "{a} is public, but a contract module cannot publish public elements.",
	"AF-GSN-024": "{a} is an away element citing an element that no interface taking part in its contract module publishes.",
	"AF-GSN-025": "Circular support across modules: {all} support each other through away elements, references or contracts.",
	"AF-GSN-025-self": "Circular support across modules: {a} supports itself through away elements, references or contracts.",
	"AF-GSN-026": "{a} is supported in its own module, yet the contract module {contract} cites it as a goal requiring support.",
	"AF-GSN-034": "{a} is marked defeated, but no challenge targets it.",
	"AF-GSN-034-line": "The line from {a} to {b} is marked defeated, but no challenge targets it.",
	"AF-GSN-034-challenge": "The challenge from {a} is marked defeated, but no challenge targets it.",
	"AF-GSN-035": "{a} is the confidence argument of the line from {b} to {c}, but holds that line in its own argument: the confidence is circular.",
	"AF-GSN-036": "{a} is an away element joined to nothing: no line reaches it.",
	"AF-GSN-037": "{a} is a counter goal with no argument or evidence under it, and is not marked undeveloped.",
	"AF-GSN-027": "{all} uses {token}, which no parameter declares.",
	"AF-GSN-027-many": "{all} use {token}, which no parameter declares.",
	"AF-GSN-028": "No name, statement or label uses the parameter {token}.",
	"AF-GSN-029": "{a} uses {tokens}, but is not marked uninstantiated.",
	"AF-GSN-030": "{a} is at the pattern’s top, where one Goal belongs.",
	"AF-GSN-030-none": "The pattern has no Goal at its top.",
	"AF-GSN-030-many": "Several nodes are at the pattern’s top, where one Goal belongs: {all}.",
	"AF-GSN-031": "The pattern has no {topic}.",
	"AF-GSN-032": "The pattern’s description has no {topic}.",
	"AF-GSN-033": "{a} still holds {tokens}, a parameter of its pattern left unfilled.",
	"AF-GSN-033-many": "{a} still holds {tokens}, parameters of its pattern left unfilled.",
	"AF-REG-001": "{a} is evidence for nothing: it supports and challenges nothing.",
	"AF-REG-002": "{a} has no location: it cites no resource with a location, and no other document.",
	"AF-REG-003": "Nothing in this file cites the resource “{name}”.",
	"AF-LANG-001": "The case has texts with no language, so they are treated as English.",
	"AF-REG-003-id": "Nothing in this file cites an unnamed resource ({a}).",
	"AF-REG-005": "Nothing in this file cites the artifact “{name}”.",
	"AF-REG-005-id": "Nothing in this file cites an unnamed artifact ({a}).",
	"AF-GLOS-001": "{count} terms have the text “{text}”, so where it is used it could mean any of them.",
	"AF-GLOS-002": "The term “{text}” has no definition.",
	"AF-GLOS-003": "{a} uses “{text}”, which the glossary does not define.",
	"check-explicit-strategy": "{a} is supported directly by a sub-claim, with no strategy saying how: a candidate for AR.2.",
	"check-evidence-trace": "{a} has no evidence below it and is not marked undeveloped or to be supported by contract: a candidate for EV.1.",
	"check-evidence-citation-precision": "{a} cites a whole artifact, with no section, table, figure, test identifier or fragment, and no non-document file path: a candidate for EV.4.",
	"check-evidence-control-attributes": "{a} gives no owner, version, status, date or location: a candidate for EV.7.",
	"check-evidence-state-fixed": "{a} cites content that may change, with no fixed version or date: a candidate for EV.8.",
	"check-evidence-state-fixed-branch": "{a} cites a location on the branch “{branch}”, which moves: a candidate for EV.8. Pin it to a tag or a commit.",
	"check-evidence-restated": "{a} restates its work product, with identifiers, a file path or numbers, instead of naming and locating it: a candidate for EV.10.",
	"check-claim-requirement-phrasing": "{a} uses “shall”, “must”, “is required to” or “needs to”, so may state a requirement, not what holds: a candidate for CL.1.",
	"check-challenge-requirement-phrasing": "{a} uses “shall”, “must”, “is required to” or “needs to”, so may state a requirement, not what could fail: a candidate for CL.1.",
	"AF-REVIEW-101": "Finding {finding} on {a}: {problem}",
	"AF-REVIEW-101-agent": "Finding {finding} on {a}, by the agent {client}: {problem}",
	"AF-REVIEW-102": "Finding {finding} on {a}, which has changed since it was filed: {problem}",
	"AF-REVIEW-102-agent": "Finding {finding} on {a}, by the agent {client}, which has changed since it was filed: {problem}",
	"AF-VIEW-001": "{a}: the GSN type the file records for it does not agree with what it is, so it is not used.",
	"AF-VIEW-002": "{a} is drawn neutral: it is defeated with no record of its kind, or declared as cited without being a citation.",
	"AF-VIEW-003": "{a} is neither plainly evidence nor plainly context: it is drawn neutral.",
	"AF-VIEW-004": "{a} is a citation that is not an away element: it cites within its own package, or is a cited relationship. It is drawn neutral.",
	"AF-VIEW-005": "{a} is an abstract (uninstantiated) relationship, which the diagram does not mark on its line.",
	"AF-VIEW-006": "{a} is of a kind the diagram does not draw.",
	"AF-VIEW-008": "The declaration of the relationship {a} is not drawn.",
	"AF-VIEW-009": "An end of the relationship {a} cannot be placed in the diagram.",
	"AF-VIEW-009-end": "The end {end} of the relationship {a} cannot be placed in the diagram.",
	"AF-VIEW-010": "The relationship {a} is between artifacts, which the diagram does not draw.",
	"AF-VIEW-012": "The meta-claims of {a} are not drawn.",
	"AF-VIEW-013": "The structure of the Strategy {a} is not drawn.",
	"AF-VIEW-016": "The multiplicity of {a} is not drawn: its value is neither many nor optional, or no line of support or context reaches it.",
	"AF-VIEW-017": "The multiplicity of {a} is not drawn: several lines reach it, and the file does not say which one it is on.",
	"AF-VIEW-018": "The multiplicity label of {a} is not drawn: it has no solid ball, or the label names none of its implementation constraints with text.",
	"AF-VIEW-019": "{a} is a citation but not an away element, so it is drawn neutral: its citation is not one an away element makes.",
	"AF-VIEW-020": "{a} cites an element of another file, which is not read here: it is drawn neutral.",
	"AF-VIEW-021": "{a} cites an element of another module but is declared neither as cited nor as the kind of that element: it is drawn neutral.",
	"AF-VIEW-022": "{a} is a contract reference whose contract module is in an interface or an assurance case package’s binding, not drawn, so it does not open.",
	"AF-VIEW-023": "{a}’s to-be-supported-by-contract tag is not drawn: {a} is not a goal declared as needing support, is a counter goal, or the tag is not true.",
	"AF-VIEW-024": "{a} is tagged as a choice, but no choice is drawn: it is not reasoning drawn as a Strategy, or another role tag differs.",
	"AF-VIEW-025": "{a}’s bounds are not what its label says.",
	"AF-VIEW-026": "{a} cites an element of a linked file that could not be read: it is drawn neutral.",
	"AF-VIEW-027": "{a} cites an element the linked file does not hold: it is drawn neutral.",
	"AF-VIEW-028": "{a} is a GSN Context, which SACM 2.3 has no class for: it is drawn neutral, with its text.",
	"AF-VIEW-029": "{a} is a GSN Metamodel choice, which SACM 2.3 has no class for: it is drawn neutral, with its text.",
	"AF-VIEW-030": "{a} is a GSN away context, whose SACM 2.3 class is not settled: it is drawn neutral, with its text.",
	"AF-VIEW-031": "{a}’s undeveloped tag is not drawn: {a} is not a strategy, or the tag is not true.",
	"SACM-ABS-001": "An element is abstract where SACM 2.3 does not allow it, or the other way round.",
	"SACM-CITE-001": "An element cites another but is not marked as a citation.",
	"SACM-CITE-002": "An assertion is declared as cited but does not cite an assertion.",
	"SACM-EXPR-001": "A text has both an expression and a content, and SACM 2.3 says it has one or the other.",
	"SACM-ID-002": "An id is not a valid XML name.",
	"SACM-ID-003": "Elements share a gid, which must be unique.",
	"SACM-ID-004": "An id has white space around it, which is read and saved without it.",
	"SACM-MULT-001": "An element has more or fewer of something than SACM 2.3 allows.",
	"SACM-PKG-001": "A package holds an element SACM 2.3 does not allow in it.",
	"SACM-PKG-002": "An interface is not inside the package it implements.",
	"SACM-REF-001": "A reference names no element of the file.",
	"SACM-REF-002": "A reference names an element of the wrong kind.",
	"SACM-REF-003": "A reference names content the file keeps but this version does not read, so it is not checked.",
	"SACM-SEC-004": "The file has more findings than are listed: libSACM’s check stopped at its limit of {limit} on what it lists.",
	"SACM-XMI-004": "An element has no id: it is given one, which a save writes."
}, ae = {
	"AF-GSN-001": "循環した支持：{all} が互いを支持しているため、どれも立証されません。",
	"AF-GSN-001-self": "循環した支持：{a} が自分自身を支持しているため、何も立証しません。",
	"AF-GSN-002": "{a} は {b} に支持されていますが、GSN では{kindA}は末端です。下には何も置けません。",
	"AF-GSN-003": "{a} にはコンテキスト {b} がありますが、GSN では{kindA}は末端です。何も結び付けられません。",
	"AF-GSN-004": "{a} は {b} に支持されていますが、{kindB}はコンテキストを与えるものです。GSN では SupportedBy ではなく InContextOf で結びます。",
	"AF-GSN-005": "{a} のコンテキストが {b} ですが、GSN でコンテキストになるのはコンテキスト、前提、正当化だけです。",
	"AF-GSN-006": "{a} は {b} に支持されていますが、GSN では戦略を支えられるのはゴールだけです。",
	"AF-GSN-007": "{all} が関係の前提または結論になっていますが、GSN では戦略と選択はゴールとサブゴールの間の推論です。",
	"AF-GSN-007-many": "{all} が関係の前提または結論になっていますが、GSN では戦略と選択はゴールとサブゴールの間の推論です。",
	"AF-GSN-008": "{a} は何も支持していません。戦略と選択の下にはゴールが必要です。",
	"AF-GSN-009": "{all} が ID {identifier} を共有しています。GSN ではモジュール内の要素ごとに固有の ID を持ちます。",
	"AF-GSN-010": "{a} は未展開の印が付いていますが、支持されています。印か支持のどちらかが古くなっています。",
	"AF-GSN-011": "{a} はパターンの記法です（未具体化、多重度の丸が付いている、または選択です）。提出する論証では具体化するか削除します。",
	"AF-GSN-012": "{a} から {b} への線に多重度の丸がありますが、{b} は未具体化ではありません。丸の下の要素は多数のインスタンスを表します。",
	"AF-GSN-013": "{a} から {b} への線の白丸（任意）にラベルがありますが、ラベルを付けられるのは黒丸だけです。",
	"AF-GSN-014": "{a} は外部要素ですが、{b} への線が出ています。外部要素は繰り返した場所では展開しません。",
	"AF-GSN-016": "{a} は、{module} のインターフェースが公開していない要素を引用する外部要素です。",
	"AF-GSN-016-file": "{a} は、{file} の {module} のインターフェースが公開していない要素を引用する外部要素です。",
	"AF-GSN-017": "{a} から {b} への線がありますが、GSN ではモジュール参照や契約参照の下には何もつなぎません。",
	"AF-GSN-018": "{a} は {b} をコンテキストとしていますが、GSN では契約参照はゴールを支持するだけです。",
	"AF-GSN-019": "{a} は、自身のモジュール、それを含むモジュール、またはモジュール参照でそれらに戻るモジュールを参照しています。論証が自分自身を支持することになります。",
	"AF-GSN-020": "{a} は契約による支持予定の印が付いていますが、自身のモジュールで支持されています。印を外すか、支持を取り除いてください。",
	"AF-GSN-021": "{a} は契約モジュールの中のモジュール参照または契約参照です。契約モジュールではどちらも使えません。",
	"AF-GSN-022": "{a} は契約モジュールの中で契約による支持予定の印が付いています。契約モジュールではこの印は使えません。",
	"AF-GSN-023": "{a} は公開されていますが、契約モジュールは公開要素を公開できません。",
	"AF-GSN-024": "{a} は、その契約モジュールに参加するどのインターフェースも公開していない要素を引用する外部要素です。",
	"AF-GSN-025": "モジュールをまたぐ循環した支持：{all} が外部要素・参照・契約を通じて互いを支持しています。",
	"AF-GSN-025-self": "モジュールをまたぐ循環した支持：{a} が外部要素・参照・契約を通じて自分自身を支持しています。",
	"AF-GSN-026": "{a} は自身のモジュールで支持されていますが、契約モジュール {contract} が支持を要するゴールとして引用しています。",
	"AF-GSN-034": "{a} は反駁済みですが、これを対象とする異議がありません。",
	"AF-GSN-034-line": "{a} から {b} への線は反駁済みですが、これを対象とする異議がありません。",
	"AF-GSN-034-challenge": "{a} からの異議は反駁済みですが、これを対象とする異議がありません。",
	"AF-GSN-035": "{a} は {b} から {c} への線の確信論証ですが、自身の論証にその線を含んでいるため、確信が循環しています。",
	"AF-GSN-036": "{a} は何にもつながっていない外部要素です。どの線もつながっていません。",
	"AF-GSN-037": "{a} は反論ゴールですが、その下に論証も証拠もなく、未展開の印もありません。",
	"AF-GSN-027": "{all} が使う {token} を宣言するパラメータがありません。",
	"AF-GSN-027-many": "{all} が使う {token} を宣言するパラメータがありません。",
	"AF-GSN-028": "パラメータ {token} を使う名前・説明・ラベルがありません。",
	"AF-GSN-029": "{a} は {tokens} を使っていますが、未具体化の印がありません。",
	"AF-GSN-030": "{a} がパターンの最上位にありますが、最上位には一つのゴールが必要です。",
	"AF-GSN-030-none": "パターンの最上位にゴールがありません。",
	"AF-GSN-030-many": "パターンの最上位に複数のノードがあります。最上位には一つのゴールが必要です：{all}。",
	"AF-GSN-031": "パターンに{topic}がありません。",
	"AF-GSN-032": "パターンの説明に{topic}がありません。",
	"AF-GSN-033": "{a} にパターンのパラメータ {tokens} が値を入れないまま残っています。",
	"AF-GSN-033-many": "{a} にパターンのパラメータ {tokens} が値を入れないまま残っています。",
	"AF-GSN-015": "{a} は外部要素ですが、ファイル内の自身の文が引用先の要素と一致しません（{differs}）。図には引用先の要素の文を描いています。",
	"AF-REG-001": "{a} は何も支持せず、何にも異議を唱えていない証拠です。",
	"AF-REG-002": "{a} には場所がありません。場所のあるリソースも、他の文書も引用していません。",
	"AF-REG-003": "このファイルにはリソース「{name}」を引用しているものがありません。",
	"AF-LANG-001": "ケースに言語のないテキストがあるため、英語として扱っています。",
	"AF-REG-003-id": "このファイルには名前のないリソース（{a}）を引用しているものがありません。",
	"AF-REG-005": "このファイルには成果物「{name}」を引用しているものがありません。",
	"AF-REG-005-id": "このファイルには名前のない成果物（{a}）を引用しているものがありません。",
	"AF-GLOS-001": "{count} 個の用語が「{text}」という語を持つため、使われた箇所でどれを指すか決まりません。",
	"AF-GLOS-002": "用語「{text}」に定義がありません。",
	"AF-GLOS-003": "{a} が使う「{text}」は用語集で定義されていません。",
	"check-explicit-strategy": "{a} は戦略を介さずに下位の主張で直接支持されています（AR.2 の候補）。",
	"check-evidence-trace": "{a} の配下に証拠がなく、未展開の印も契約による支持予定の印もありません（EV.1 の候補）。",
	"check-evidence-citation-precision": "{a} は節・表・図・試験 ID・フラグメントも、文書以外のファイルのパスも示さずに成果物全体を引用しています（EV.4 の候補）。",
	"check-evidence-control-attributes": "{a} は所有者・版・状態・日付・場所のいずれも示していません（EV.7 の候補）。",
	"check-evidence-state-fixed": "{a} は版も日付も固定せずに、変わりうる内容を引用しています（EV.8 の候補）。",
	"check-evidence-state-fixed-branch": "{a} はブランチ「{branch}」上の場所を引用しており、その内容は固定されていません（EV.8 の候補）。タグかコミットに固定してください。",
	"check-evidence-restated": "{a} は作業成果物を名指しして場所を示す代わりに、識別子・ファイルのパス・数値でその内容を書き写しています（EV.10 の候補）。",
	"check-claim-requirement-phrasing": "{a} は“shall”・“must”・“is required to”・“needs to” のいずれかを使っており、成り立つことではなく要求を述べている可能性があります（CL.1 の候補）。",
	"check-challenge-requirement-phrasing": "{a} は“shall”・“must”・“is required to”・“needs to” のいずれかを使っており、起こりうる不成立ではなく要求を述べている可能性があります（CL.1 の候補）。",
	"AF-REVIEW-101": "{a} への指摘 {finding}：{problem}",
	"AF-REVIEW-101-agent": "{a} への指摘 {finding}（エージェント {client}）：{problem}",
	"AF-REVIEW-102": "{a} への指摘 {finding}（記録後に {a} が変更されました）：{problem}",
	"AF-REVIEW-102-agent": "{a} への指摘 {finding}（エージェント {client}、記録後に {a} が変更されました）：{problem}",
	"AF-VIEW-001": "{a}：ファイルに記録された GSN の種類が要素と一致しないため、使っていません。",
	"AF-VIEW-002": "{a} は反駁済みで元の要素の種類がファイルに記録されていないか、引用ではないのに引用として宣言されているため、中立の形で描いています。",
	"AF-VIEW-003": "{a} は証拠ともコンテキストとも明確でないため、中立の形で描いています。",
	"AF-VIEW-004": "{a} は外部要素ではない引用です。同じパッケージの要素を引用しているか、引用された関係です。中立の形で描いています。",
	"AF-VIEW-005": "{a} は抽象（未具体化）の関係ですが、図ではその線に印を付けていません。",
	"AF-VIEW-006": "{a} は図で描かない種類の要素です。",
	"AF-VIEW-008": "関係 {a} の宣言は描いていません。",
	"AF-VIEW-009": "関係 {a} の端を図に置けません。",
	"AF-VIEW-009-end": "関係 {a} の端 {end} を図に置けません。",
	"AF-VIEW-010": "関係 {a} は成果物どうしの関係で、図では描きません。",
	"AF-VIEW-012": "{a} のメタ主張は描いていません。",
	"AF-VIEW-013": "戦略 {a} の構造は描いていません。",
	"AF-VIEW-016": "{a} の多重度は描いていません。値が many でも optional でもないか、支持またはコンテキストの線が届いていません。",
	"AF-VIEW-017": "{a} の多重度は描いていません。複数の線が届いており、ファイルはどの線のものかを示していません。",
	"AF-VIEW-018": "{a} の多重度のラベルは描いていません。黒丸がないか、ラベルが文のある実装制約のどれも指していません。",
	"AF-VIEW-019": "{a} は引用ですが外部要素ではないため、中立の形で描いています。その引用は外部要素の引用の形ではありません。",
	"AF-VIEW-020": "{a} は別のファイルの要素を引用していますが、ここでは読み込まないため、中立の形で描いています。",
	"AF-VIEW-021": "{a} は別のモジュールの要素を引用していますが、引用としても、その要素の種類としても宣言されていないため、中立の形で描いています。",
	"AF-VIEW-022": "{a} は契約参照ですが、その契約モジュールは描かないインターフェースか保証ケースパッケージのバインディングの中にあるため、開きません。",
	"AF-VIEW-023": "{a} の契約による支持予定のタグは描いていません。{a} が支持を要すると宣言されたゴールでないか、反論ゴールであるか、タグの値が true ではありません。",
	"AF-VIEW-024": "{a} には選択のタグがありますが、選択として描いていません。戦略として描く推論でないか、別の役割のタグがあります。",
	"AF-VIEW-025": "{a} の上限・下限がラベルの示す数と合いません。",
	"AF-VIEW-026": "{a} はリンクされたファイルの要素を引用していますが、そのファイルを読めなかったため、中立の形で描いています。",
	"AF-VIEW-027": "{a} はリンクされたファイルにない要素を引用しているため、中立の形で描いています。",
	"AF-VIEW-028": "{a} は GSN のコンテキストで、SACM 2.3 に対応するクラスがないため、テキストとともに中立の形で描いています。",
	"AF-VIEW-029": "{a} は GSN メタモデルの選択で、SACM 2.3 に対応するクラスがないため、テキストとともに中立の形で描いています。",
	"AF-VIEW-030": "{a} は GSN のアウェイコンテキストで、SACM 2.3 のクラスが定まっていないため、テキストとともに中立の形で描いています。",
	"AF-VIEW-031": "{a} の未展開のタグは描いていません。{a} が戦略でないか、タグの値が true ではありません。",
	"SACM-ABS-001": "SACM 2.3 が認めない箇所で要素が抽象になっている、またはその逆です。",
	"SACM-CITE-001": "要素が別の要素を引用していますが、引用として示されていません。",
	"SACM-CITE-002": "主張が引用として宣言されていますが、主張を引用していません。",
	"SACM-EXPR-001": "文に式と内容の両方がありますが、SACM 2.3 ではどちらか一方です。",
	"SACM-ID-002": "ID が有効な XML 名ではありません。",
	"SACM-ID-003": "要素が gid を共有していますが、gid は一意でなければなりません。",
	"SACM-ID-004": "ID の前後に空白があり、空白を除いて読み込み、保存します。",
	"SACM-MULT-001": "要素が持つものの数が SACM 2.3 の認める数と合いません。",
	"SACM-PKG-001": "パッケージに SACM 2.3 が認めない要素があります。",
	"SACM-PKG-002": "インターフェースが実装するパッケージの中にありません。",
	"SACM-REF-001": "参照がファイル内のどの要素も指していません。",
	"SACM-REF-002": "参照が種類の異なる要素を指しています。",
	"SACM-REF-003": "参照が、ファイルには残っているがこのバージョンでは読めない内容を指しているため、確認していません。",
	"SACM-SEC-004": "ファイルには一覧にない指摘もあります。libSACM の確認が一覧の上限（{limit}）で止まりました。",
	"SACM-XMI-004": "ID のない要素があります。ID を付けて読み込み、保存時に書き出します。"
}, oe = {
	en: "libSACM reported a finding about the file.",
	ja: "libSACM がファイルについて指摘しました。"
}, se = {
	en: {
		goal: "Goal",
		strategy: "Strategy",
		solution: "Solution",
		context: "Context",
		assumption: "Assumption",
		justification: "Justification",
		moduleReference: "Module Reference",
		contractReference: "Contract Reference",
		choice: "Choice",
		neutral: "element",
		module: "Module",
		contract: "Contract Module"
	},
	ja: {
		goal: "ゴール",
		strategy: "戦略",
		solution: "ソリューション",
		context: "コンテキスト",
		assumption: "前提",
		justification: "正当化",
		moduleReference: "モジュール参照",
		contractReference: "契約参照",
		choice: "選択",
		neutral: "要素",
		module: "モジュール",
		contract: "契約モジュール"
	}
}, ce = {
	en: ", ",
	ja: "、"
}, le = {
	en: "with no name",
	ja: "（名前なし）"
}, ue = {
	en: {
		identifier: "ID",
		name: "name",
		statement: "description"
	},
	ja: {
		identifier: "ID",
		name: "名前",
		statement: "説明"
	}
}, E = {
	en: {
		identifier: "identifier",
		version: "version",
		intent: "intent",
		applicability: "applicability",
		consequences: "consequences"
	},
	ja: {
		identifier: "識別子",
		version: "バージョン",
		intent: "意図",
		applicability: "適用可能性",
		consequences: "結果"
	}
}, D = /* @__PURE__ */ new Set([
	"error",
	"message",
	"reason",
	"detail",
	"label"
]);
function de(e, t) {
	return e.identifier === null ? e.id : e.kind ? `${se[t][e.kind]} ${e.identifier}` : e.identifier;
}
function et(e, t) {
	let { text: n, quoted: r } = function(e, t) {
		let n = t === "ja" ? ae : T, [r, i, a] = e.elements, o = [], s = (t) => e.arguments.find((e) => e.name === t)?.value.value, c = (t) => {
			let n = e.arguments.find((e) => e.name === t), r = String(n?.value.value ?? "");
			return n?.language === void 0 || r === "" ? r : (o.push({
				text: r,
				language: n.language
			}), C(o.length - 1));
		}, l = s("end"), u = n[function(e, t) {
			let n = e.elements.length > 1;
			return (e.code === "AF-GSN-001" || e.code === "AF-GSN-025") && !n ? `${e.code}-self` : e.code === "AF-GSN-016" && e.arguments.some((e) => e.name === "file") ? "AF-GSN-016-file" : e.code === "AF-GSN-007" && n ? "AF-GSN-007-many" : e.code === "AF-GSN-027" && n ? "AF-GSN-027-many" : e.code === "AF-GSN-033" && e.arguments.some((e) => e.name === "tokens" && String(e.value.value).includes(" {")) ? "AF-GSN-033-many" : e.code === "AF-GSN-030" ? e.elements.length === 0 ? "AF-GSN-030-none" : n ? "AF-GSN-030-many" : e.code : e.code === "AF-GSN-034" && e.arguments.some((e) => e.name === "line") ? n ? "AF-GSN-034-line" : "AF-GSN-034-challenge" : e.code === "AF-VIEW-009" && t ? "AF-VIEW-009-end" : (e.code === "AF-REG-003" || e.code === "AF-REG-005") && !e.arguments.some((e) => e.name === "name") ? `${e.code}-id` : e.code === "check-evidence-state-fixed" && e.arguments.some((e) => e.name === "branch") ? "check-evidence-state-fixed-branch" : (e.code === "AF-REVIEW-101" || e.code === "AF-REVIEW-102") && e.arguments.some((e) => e.name === "client") ? `${e.code}-agent` : e.code;
		}(e, l !== void 0)];
		if (u !== void 0) {
			let n = {
				a: r ? de(r, t) : "",
				b: i ? de(i, t) : "",
				c: a ? de(a, t) : "",
				kindA: se[t][r?.kind ?? "neutral"],
				kindB: se[t][i?.kind ?? "neutral"],
				all: e.elements.map((e) => de(e, t)).join(ce[t]),
				identifier: r?.identifier ?? r?.id ?? "",
				end: l === void 0 ? "" : String(l),
				text: c("text"),
				name: c("name"),
				count: String(e.elements.length),
				limit: `${Math.round(Number(s("max") ?? 0) / 1048576)} MiB`,
				finding: String(s("finding") ?? ""),
				problem: function(e) {
					let t = function(e) {
						let t = function(e) {
							return e.split(/\r\n|[\r\n\u2028\u2029\u0085]/).find((e) => e.trim() !== "")?.trim() ?? "";
						}(e);
						if (ne === null) return t;
						let n = "";
						for (let { segment: e } of ne.segment(t)) if (n += e, !v.test(n.trimEnd())) break;
						return n.trim();
					}(e), n = _ === null ? [...t] : Array.from(_.segment(t), (e) => e.segment);
					if (n.length <= 160) return t;
					let r = n.slice(0, 159), i = -1;
					for (let e = r.length - 1; e >= g; --e) if (/^\s$/u.test(r[e])) {
						i = e;
						break;
					}
					return `${(i >= 0 ? r.slice(0, i) : r).join("").trimEnd()}…`;
				}(String(s("problem") ?? "")),
				client: String(s("client") ?? "").trim() === "" ? le[t] : String(s("client")),
				differs: function(e, t) {
					return e.split(" ").filter(Boolean).map((e) => ue[t][e] ?? e).join(ce[t]);
				}(String(s("differs") ?? ""), t),
				module: String(s("module") ?? ""),
				file: String(s("file") ?? ""),
				contract: String(s("contract") ?? ""),
				token: String(s("token") ?? ""),
				branch: String(s("branch") ?? ""),
				tokens: String(s("tokens") ?? "").split(" {").map((e, t) => t === 0 ? e : `{${e}`).join(ce[t]),
				topic: E[t][String(s("topic") ?? "")] ?? String(s("topic") ?? "")
			}, d = u.replace(/\{(\w+)\}/g, (e, t) => n[t] ?? `{${t}}`);
			return e.code.startsWith("SACM-") && e.code !== "SACM-SEC-004" ? {
				text: O(w(d, o), e),
				quoted: []
			} : {
				text: d,
				quoted: o
			};
		}
		return {
			text: O(oe[t], e),
			quoted: []
		};
	}(e, t);
	return w(n, r);
}
function O(e, t) {
	let n = t.arguments.filter((e) => !D.has(e.name)).filter((e) => e.value.type === "count" || e.value.value.length <= 80).map((e) => `${e.name}: ${String(e.value.value)}`);
	return n.length > 0 ? `${e} (${n.join(", ")})` : e;
}
// ui/src/viewer/build.ts
var k = "http://www.w3.org/2000/svg", tt = "http://www.w3.org/XML/1998/namespace", nt = /* @__PURE__ */ new Set([
	"svg",
	"g",
	"title",
	"desc",
	"rect",
	"circle",
	"ellipse",
	"line",
	"polyline",
	"polygon",
	"path",
	"text",
	"tspan"
]);
function rt(e) {
	let t = e.toLowerCase();
	return t.startsWith("on") || t === "style" || t === "href" || t === "xmlns" ? !1 : t.includes(":") ? t === "xml:lang" || t === "xml:space" : /^[a-z][a-z0-9-]*$/.test(t);
}
var it = /* @__PURE__ */ new Set(["aria-labelledby", "aria-describedby"]);
function at(e, t, n) {
	if (!function(e) {
		return nt.has(e);
	}(t.name)) return null;
	let r = e.createElementNS(k, t.name);
	for (let [e, i] of Object.entries(t.attributes)) rt(e) && (e === "id" ? r.setAttribute("id", n + i) : it.has(e) ? r.setAttribute(e, i.split(/\s+/).filter(Boolean).map((e) => n + e).join(" ")) : e.startsWith("xml:") ? r.setAttributeNS(tt, e, i) : r.setAttribute(e, i));
	for (let i of t.children) if (typeof i == "string") r.append(e.createTextNode(i));
	else {
		let t = at(e, i, n);
		t && r.append(t);
	}
	return r;
}
// ui/src/viewer/locations.ts
var ot = /* @__PURE__ */ new Set([
	"https:",
	"http:",
	"mailto:"
]);
function st(e, t) {
	let n = function(e) {
		if (e === "" || /[\u0000-\u0020\u007f-\u009f\u00a0\u1680\u2000-\u200f\u2028-\u202f\u205f-\u206f\u3000\ufeff\\]/.test(e)) return null;
		let t;
		try {
			t = new URL(e);
		} catch {
			return null;
		}
		return !ot.has(t.protocol) || !e.startsWith(t.protocol) ? null : t.protocol === "mailto:" ? t.pathname === "" ? null : t.href : !e.startsWith(`${t.protocol}//`) || t.hostname === "" || t.username !== "" || t.password !== "" ? null : t.href;
	}(t);
	if (n === null) {
		let n = e.createElement("span");
		return n.className = "afv-location afv-reader-text", n.textContent = t, n;
	}
	let r = e.createElement("a");
	return r.className = "afv-location afv-reader-text", r.href = n, r.rel = "noopener noreferrer", n.startsWith("mailto:") || (r.target = "_blank"), r.textContent = t, r;
}
// ui/src/canvas/outset.ts
var ct = {
	PADDING: 10,
	CONTEXT_RADIUS: 24,
	COMPARTMENT_PAD: 4,
	PUBLIC_INSET: 6,
	SYMBOL_WIDTH: 14,
	SYMBOL_HEIGHT: 8,
	TAB_WIDTH: 6,
	TAB_HEIGHT: 3,
	BAND_PAD: 4
}, lt = 1;
function ut(e, t) {
	let n = e.length, r = 0;
	for (let t = 0; t < n; t += 1) {
		let i = e[t], a = e[(t + 1) % n];
		r += i.x * a.y - a.x * i.y;
	}
	let i = r >= 0 ? 1 : -1, a = e.map((r, a) => {
		let o = e[(a + 1) % n], s = Math.hypot(o.x - r.x, o.y - r.y) || 1, c = {
			x: (o.y - r.y) / s * i,
			y: -(o.x - r.x) / s * i
		};
		return {
			a: {
				x: r.x + c.x * t,
				y: r.y + c.y * t
			},
			b: {
				x: o.x + c.x * t,
				y: o.y + c.y * t
			}
		};
	});
	return a.map((e, t) => {
		let r = a[(t + n - 1) % n], i = {
			x: r.b.x - r.a.x,
			y: r.b.y - r.a.y
		}, o = {
			x: e.b.x - e.a.x,
			y: e.b.y - e.a.y
		}, s = i.x * o.y - i.y * o.x;
		if (Math.abs(s) < 1e-9) return e.a;
		let c = ((e.a.x - r.a.x) * o.y - (e.a.y - r.a.y) * o.x) / s;
		return {
			x: r.a.x + i.x * c,
			y: r.a.y + i.y * c
		};
	});
}
var dt = {
	width: 1,
	gap: 1,
	label: 2
}, en = 8, A = (e) => String(Math.round(e * 1e3) / 1e3), tn = (e) => e.trim().split(/\s+/).map((e) => e.split(",").map(Number)).map(([e, t]) => ({
	x: e,
	y: t
})), j = (e) => e.map((e) => `${A(e.x)},${A(e.y)}`).join(" ");
function nn(e) {
	let t = (e.match(/-?\d+(?:\.\d+)?(?:e-?\d+)?/gi) ?? []).map(Number), n = [];
	for (let e = 0; e + 1 < t.length; e += 2) n.push({
		x: t[e],
		y: t[e + 1]
	});
	return n;
}
function M(e, t, n, r) {
	return e * n > en && t * n > en && function(e, t, n) {
		return e + lt <= n * t + 1e-9;
	}(Math.max(1, n) / 2 + 1 + 1, n, r);
}
var N = {
	away: !1,
	public: !1,
	connector: !1
};
function rn(e, t, n, r, i = null, a = N) {
	if (e !== "rect" && e !== "ellipse" && e !== "polygon" && e !== "path") return [];
	let o = e === "rect" && t("rx") !== null && Number(t("rx")) > 0 || e === "path" && ((t("d") ?? "").match(/A/gi) ?? []).length === 2, s = a.public && (e === "rect" || o), c = e === "polygon" && n.split(/\s+/).includes("af-choice") ? ct.PADDING : function(e) {
		let { PADDING: t, CONTEXT_RADIUS: n, COMPARTMENT_PAD: r, BAND_PAD: i } = ct, a = n - Math.hypot(n - (t + n / 2), n - t), o = e.rounded ? Math.min(t, a) : t;
		return e.away && (o = Math.min(o, r)), e.public && (o = Math.min(o, function(e) {
			let { PUBLIC_INSET: t, SYMBOL_WIDTH: n, SYMBOL_HEIGHT: r, TAB_WIDTH: i, TAB_HEIGHT: a } = ct, o = e > 0 ? Math.max(t, e * (1 - Math.SQRT1_2) + 1) : t, s = {
				left: o + n,
				right: o,
				top: o + a,
				bottom: o + a + r
			}, c = {
				left: o + n,
				right: o + n - i,
				top: o,
				bottom: o + a
			}, l = 1e400;
			for (let t of [s, c]) for (let n of [t.left, t.right]) for (let r of [t.top, t.bottom]) l = Math.min(l, n < e && r < e ? e - Math.hypot(e - n, e - r) : Math.min(n, r));
			return l;
		}(e.rounded ? n : 0))), e.connector && (o = Math.min(o, i)), o;
	}({
		...a,
		public: s,
		rounded: o
	}), l = (e) => Number(t(e) ?? "NaN"), u = e === "rect" ? [
		"x",
		"y",
		"width",
		"height",
		"rx",
		"ry"
	] : e === "ellipse" ? [
		"cx",
		"cy",
		"rx",
		"ry"
	] : e === "polygon" ? ["points"] : ["d"], d = {
		tag: e,
		attributes: {}
	};
	for (let e of u) {
		let n = t(e);
		n !== null && (d.attributes[e] = n);
	}
	let f = n.split(/\s+/), p = (Math.max(1, r) / 2 + 1 + .5) / r;
	if (e === "polygon") {
		let e = tn(t("points") ?? "");
		if (e.length < 3 || e.some((e) => !Number.isFinite(e.x) || !Number.isFinite(e.y))) return [d];
		if (f.includes("af-choice")) {
			let t = ut(e, (Math.max(1, r) / 2 + dt.gap + dt.width / 2) / r), n = i === null ? null : function(e, t) {
				let n = e.findIndex((e) => e.x > t);
				if (n < 0) return null;
				let r = e.length, i = [];
				for (let a = 0; a < r; a += 1) {
					let o = e[(n + a) % r], s = e[(n + a + 1) % r], [c, l] = [o.x <= t, s.x <= t];
					if (c && i.push(o), c !== l) {
						let e = (t - o.x) / (s.x - o.x);
						i.push({
							x: t,
							y: o.y + (s.y - o.y) * e
						});
					}
				}
				return i;
			}(t, i - (dt.label + dt.width / 2) / r);
			return n === null ? [d, {
				tag: "polygon",
				attributes: { points: j(t) },
				ring: !0
			}] : n.length < 2 ? [d] : [d, {
				tag: "path",
				attributes: { d: `M${j(n).replaceAll(" ", "L")}` },
				ring: !0
			}];
		}
		let n = e.map((e) => e.x), a = e.map((e) => e.y);
		return M(Math.max(...n) - Math.min(...n), Math.max(...a) - Math.min(...a), r, c) ? [d, {
			tag: "polygon",
			attributes: { points: j(ut(e, -p)) }
		}] : [{
			...d,
			heavy: !0
		}];
	}
	if (e === "rect") {
		let [e, t, n, i] = [
			"x",
			"y",
			"width",
			"height"
		].map(l), a = f.includes("af-neutral");
		if (![
			e,
			t,
			n,
			i
		].every(Number.isFinite)) return [];
		if (!M(n, i, r, c)) return [{
			...d,
			heavy: !0,
			...a ? { dashed: !0 } : {}
		}];
		let o = {
			tag: "rect",
			attributes: {
				x: A(e + p),
				y: A(t + p),
				width: A(n - 2 * p),
				height: A(i - 2 * p)
			}
		}, s = l("rx");
		if (Number.isFinite(s)) {
			let e = l("ry");
			o.attributes.rx = A(Math.max(0, s - p)), o.attributes.ry = A(Math.max(0, (Number.isFinite(e) ? e : s) - p));
		}
		return a ? [{
			...o,
			dashed: !0
		}] : [d, o];
	}
	if (e === "ellipse") {
		let [e, t, n, i] = [
			"cx",
			"cy",
			"rx",
			"ry"
		].map(l);
		return [
			e,
			t,
			n,
			i
		].every(Number.isFinite) ? M(2 * n, 2 * i, r, c) ? [d, {
			tag: "ellipse",
			attributes: {
				cx: A(e),
				cy: A(t),
				rx: A(n - p),
				ry: A(i - p)
			}
		}] : [{
			...d,
			heavy: !0
		}] : [];
	}
	let m = function(e, t, n, r) {
		let i = (e.match(/-?\d+(?:\.\d+)?(?:e-?\d+)?/gi) ?? []).map(Number), a = (e.match(/A/gi) ?? []).length;
		if (a === 2 && i.length === 22) {
			let [e, a, o, s, c] = [
				i[0],
				i[2],
				i[8],
				i[16],
				i[19]
			];
			if (!M(s - e, c - o, n, r)) return null;
			let [l, u, d, f] = [
				e + t,
				o + t,
				s - t,
				c - t
			], p = Math.max(0, a - t);
			return `M${A(l)},${A(u + p)}A${A(p)},${A(p)} 0 0 1 ${A(l + p)},${A(u)}L${A(d - p)},${A(u)}A${A(p)},${A(p)} 0 0 1 ${A(d)},${A(u + p)}L${A(d)},${A(f)}L${A(l)},${A(f)}Z`;
		}
		if (a === 1 && i.length === 13) {
			let [e, a, o, s, c] = [
				i[0],
				i[1],
				i[3],
				i[7],
				i[10]
			];
			if (!M(s - e, c - (a - o), n, r)) return null;
			let [l, u, d] = [
				e + t,
				s - t,
				c - t
			], f = Math.max(0, o - t);
			return `M${A(l)},${A(a)}A${A((u - l) / 2)},${A(f)} 0 0 1 ${A(u)},${A(a)}L${A(u)},${A(d)}L${A(l)},${A(d)}Z`;
		}
		return null;
	}(t("d") ?? "", p, r, c);
	return m ? [d, {
		tag: "path",
		attributes: { d: m }
	}] : [{
		...d,
		heavy: !0
	}];
}
// ui/src/viewer/tree.ts
function an(e, t) {
	return !e[t].reference && t + 1 < e.length && e[t + 1].level > e[t].level;
}
function on(e, t) {
	for (let n = t - 1; n >= 0; n--) if (e[n].level < e[t].level) return n;
	return null;
}
function sn(e, t) {
	let n = [], r = 1e400;
	return e.forEach((i, a) => {
		i.level > r || (r = 1e400, n.push(a), t.has(a) && an(e, a) && (r = i.level));
	}), n;
}
function cn(e, t, n) {
	let r = null;
	for (let i = on(e, n); i !== null; i = on(e, i)) t.has(i) && (r ??= new Set(t)).delete(i);
	return r ?? t;
}
function ln(e, t, n) {
	let r = e.findIndex((e) => e.node === n && !e.reference);
	return r < 0 ? null : {
		row: r,
		folded: cn(e, t, r)
	};
}
// ui/src/viewer/view.ts
var un = .05, dn = 1.25, er = .2;
function tr(e, t, n = 16) {
	let [r, i, a, o] = e, s = {
		width: Math.max(1, t.width - 2 * n),
		height: Math.max(1, t.height - 2 * n)
	}, c = Math.min(s.width / Math.max(1, a), s.height / Math.max(1, o), 1);
	return {
		x: r + a / 2 - t.width / 2 / c,
		y: i + o / 2 - t.height / 2 / c,
		scale: c
	};
}
function nr(e, t, n) {
	let r = Math.min(4, Math.max(Math.min(un, e.scale), e.scale * t)), i = e.x + n.x / e.scale, a = e.y + n.y / e.scale;
	return {
		x: i - n.x / r,
		y: a - n.y / r,
		scale: r
	};
}
function rr(e, t, n) {
	return {
		...e,
		x: e.x - t / e.scale,
		y: e.y - n / e.scale
	};
}
function ir(e, t, n, r = 24) {
	let [i, a, o, s] = t, c = r / e.scale, l = n.width / e.scale, u = n.height / e.scale, d = (e, t, n, r) => t + 2 * c > r ? e + t / 2 - r / 2 : e - c < n ? e - c : e + t + c > n + r ? e + t + c - r : n;
	return {
		...e,
		x: d(i, o, e.x, l),
		y: d(a, s, e.y, u)
	};
}
var ar = (e) => Math.round(e * 100) / 100, 
// ui/src/viewer/words.ts
P = {
	toolbar: "Diagram controls",
	zoomIn: "Zoom in",
	zoomOut: "Zoom out",
	fit: "Fit to view",
	panLeft: "Pan left",
	panRight: "Pan right",
	panUp: "Pan up",
	panDown: "Pan down",
	navigator: "Argument Navigator",
	drawing: "Diagram",
	details: "Details",
	close: "Close",
	dark: "Dark",
	identifier: "Identifier",
	kind: "Kind",
	name: "Name",
	statement: "Description",
	module: "Module",
	view: "Diagram",
	openModule: "Open module {module}",
	glossary: "Glossary",
	termText: "Text",
	noDefinition: "No definition",
	sacmClass: "SACM class",
	declaration: "Declaration",
	sacmId: "SACM ID",
	marks: "Marks",
	listSeparator: ", ",
	undeveloped: "Undeveloped",
	uninstantiated: "Uninstantiated",
	public: "Public",
	supportedByContract: "To be supported by contract",
	defeated: "Defeated",
	reference: "also here",
	goal: "Goal",
	strategy: "Strategy",
	solution: "Solution",
	context: "Context",
	assumption: "Assumption",
	justification: "Justification",
	moduleReference: "Module reference",
	contractReference: "Contract reference",
	choice: "Choice",
	contract: "Contract module",
	neutral: "GSN type unknown",
	away: "Away {kind}",
	location: "Location",
	problems: "Problems",
	error: "Error",
	warning: "Warning",
	findings: "Review findings",
	finding: "Finding {id}",
	stale: "Changed since it was filed",
	repair: "Suggested fix",
	zoomLevel: "Zoom {percent}%",
	hint: "Arrow keys move between elements; Enter shows the details.",
	panHint: "Arrow keys pan the diagram; + and − zoom.",
	noSuchNode: "This diagram has no element {name}.",
	refusedFormat: "This file does not hold a diagram this viewer can show.",
	refusedVersion: "This diagram is of format version {version}, which this viewer cannot show. Export it again, or open it with the viewer of that version.",
	refusedLoad: "The diagram could not be loaded.",
	legend: "Legend",
	legendGroupElements: "Elements",
	legendGroupRelationships: "Relationships",
	legendGroupDecorators: "Decorators",
	legendGroupModules: "Modules",
	legendGroupArchitecture: "Architecture view",
	legendGroupConfidence: "Confidence and challenge",
	legendGoal: "Goal",
	legendGoalMeaning: "A claim the argument shows to be true.",
	legendStrategy: "Strategy",
	legendStrategyMeaning: "How a goal is broken into the goals under it.",
	legendSolution: "Solution",
	legendSolutionMeaning: "Evidence that a goal is true.",
	legendContext: "Context",
	legendContextMeaning: "The scope or definitions a claim is read in.",
	legendAssumption: "Assumption",
	legendAssumptionMeaning: "Taken as true without support.",
	legendJustification: "Justification",
	legendJustificationMeaning: "Why a goal or strategy is fit to use.",
	legendNeutral: "Element not drawn as GSN",
	legendNeutralMeaning: "Its GSN type is unknown, or could not be drawn.",
	legendSupportedBy: "Supported by",
	legendSupportedByMeaning: "The element at the arrow supports the claim.",
	legendInContextOf: "In context of",
	legendInContextOfMeaning: "The claim is read in the context at the arrow.",
	legendNeutralRelationship: "Relationship not drawn as GSN",
	legendNeutralRelationshipMeaning: "A cited relationship, which GSN has no line for.",
	legendUndeveloped: "Undeveloped",
	legendUndevelopedMeaning: "Support still to be given.",
	legendUninstantiated: "Uninstantiated",
	legendUninstantiatedMeaning: "A pattern element still to be filled in.",
	legendMultiplicity: "Multiplicity",
	legendMultiplicityMeaning: "The relationship is repeated, one for each.",
	legendOptionality: "Optionality",
	legendOptionalityMeaning: "The relationship may be left out.",
	legendChoice: "Choice",
	legendChoiceMeaning: "Some of the lines below it are chosen.",
	legendAwayGoal: "Away goal",
	legendAwayGoalMeaning: "A goal of the module named below, cited here.",
	legendAwaySolution: "Away solution",
	legendAwaySolutionMeaning: "A solution of the module named below, cited here.",
	legendAwayContext: "Away context",
	legendAwayContextMeaning: "A context of the module named below, cited here.",
	legendAwayAssumption: "Away assumption",
	legendAwayAssumptionMeaning: "An assumption of the module named below, cited here.",
	legendAwayJustification: "Away justification",
	legendAwayJustificationMeaning: "A justification of the module named below, cited here.",
	legendModuleReference: "Module reference",
	legendModuleReferenceMeaning: "The whole argument of another module.",
	legendContractReference: "Contract reference",
	legendContractReferenceMeaning: "A contract module between modules.",
	legendPublic: "Public",
	legendPublicMeaning: "Other modules can cite it.",
	legendSupportedByContract: "To be supported by contract",
	legendSupportedByContractMeaning: "Support is to come from another module by a contract.",
	legendModule: "Module",
	legendModuleMeaning: "Holds an argument, or other modules.",
	legendContractModule: "Contract module",
	legendContractModuleMeaning: "How goals of one module are supported by goals of others.",
	legendInterfaceConnector: "Interface connector",
	legendInterfaceConnectorMeaning: "Where a line meets an interface of the module.",
	legendModuleSupportedBy: "Module supported by",
	legendModuleSupportedByMeaning: "The module at the arrow supports the other.",
	legendModuleInContextOf: "Module in context of",
	legendModuleInContextOfMeaning: "The module at the arrow gives context to the other.",
	legendModuleComposite: "Composite module relationship",
	legendModuleCompositeMeaning: "The module at the arrow supports the other and gives it context.",
	legendModuleBothWays: "Module relationships both ways",
	legendModuleBothWaysMeaning: "Each arrowhead is read by itself: support, context or both.",
	legendAssuranceClaimPoint: "Assurance claim point (ACP)",
	legendAssuranceClaimPointMeaning: "Where a confidence argument is attached.",
	legendChallenge: "Challenge",
	legendChallengeMeaning: "Counter-evidence or a counter goal against what it points at.",
	legendDefeated: "Defeated",
	legendDefeatedMeaning: "No longer valid: a challenge of it holds."
}, or = {
	toolbar: "ダイアグラムの操作",
	zoomIn: "拡大",
	zoomOut: "縮小",
	fit: "全体を表示",
	panLeft: "左へ移動",
	panRight: "右へ移動",
	panUp: "上へ移動",
	panDown: "下へ移動",
	navigator: "論証ナビゲーター",
	drawing: "ダイアグラム",
	details: "詳細",
	close: "閉じる",
	dark: "ダーク",
	identifier: "識別子",
	kind: "種別",
	name: "名前",
	statement: "説明",
	module: "モジュール",
	view: "ダイアグラム",
	openModule: "モジュール {module} を開く",
	glossary: "用語集",
	termText: "テキスト",
	noDefinition: "定義なし",
	sacmClass: "SACM クラス",
	declaration: "宣言",
	sacmId: "SACM ID",
	marks: "印",
	listSeparator: "、",
	undeveloped: "未展開",
	uninstantiated: "未具体化",
	public: "公開",
	supportedByContract: "契約による支持予定",
	defeated: "反駁済み",
	reference: "ここにも",
	goal: "ゴール",
	strategy: "戦略",
	solution: "ソリューション",
	context: "コンテキスト",
	assumption: "仮定",
	justification: "正当化",
	moduleReference: "モジュール参照",
	contractReference: "契約参照",
	choice: "選択",
	contract: "契約モジュール",
	neutral: "GSN 種別不明",
	away: "外部{kind}",
	location: "場所",
	problems: "問題",
	error: "エラー",
	warning: "警告",
	findings: "レビューの指摘",
	finding: "指摘 {id}",
	stale: "記録後の変更",
	repair: "修正案",
	zoomLevel: "{percent}% 表示",
	hint: "矢印キーで要素を移動し、Enter で詳細を表示します。",
	panHint: "矢印キーでダイアグラムを動かし、+ と − で拡大・縮小します。",
	noSuchNode: "このダイアグラムに要素 {name} はありません。",
	refusedFormat: "このファイルには、このビューアーで表示できるダイアグラムがありません。",
	refusedVersion: "このダイアグラムは形式バージョン {version} で、このビューアーでは表示できません。もう一度書き出すか、そのバージョンのビューアーで開いてください。",
	refusedLoad: "ダイアグラムを読み込めませんでした。",
	legend: "凡例",
	legendGroupElements: "要素",
	legendGroupRelationships: "関係",
	legendGroupDecorators: "装飾",
	legendGroupModules: "モジュール",
	legendGroupArchitecture: "アーキテクチャビュー",
	legendGroupConfidence: "確信と異議",
	legendGoal: "ゴール",
	legendGoalMeaning: "論証が真であると示す主張。",
	legendStrategy: "戦略",
	legendStrategyMeaning: "ゴールを下位のゴールに分ける論じ方。",
	legendSolution: "ソリューション",
	legendSolutionMeaning: "ゴールが真である証拠。",
	legendContext: "コンテキスト",
	legendContextMeaning: "主張を読む範囲や定義。",
	legendAssumption: "仮定",
	legendAssumptionMeaning: "裏付けなしに真とするもの。",
	legendJustification: "正当化",
	legendJustificationMeaning: "ゴールや戦略が妥当である理由。",
	legendNeutral: "GSN として描画しない要素",
	legendNeutralMeaning: "GSN の種別が不明、または描画できない要素。",
	legendSupportedBy: "サポート関係",
	legendSupportedByMeaning: "矢の先の要素が主張を支える。",
	legendInContextOf: "コンテキスト関係",
	legendInContextOfMeaning: "矢の先を文脈として主張を読む。",
	legendNeutralRelationship: "GSN として描画しない関係",
	legendNeutralRelationshipMeaning: "引用された関係。GSN にはこれを表す線がない。",
	legendUndeveloped: "未展開",
	legendUndevelopedMeaning: "支持がまだ与えられていない。",
	legendUninstantiated: "未具体化",
	legendUninstantiatedMeaning: "まだ埋められていないパターンの要素。",
	legendMultiplicity: "多重度",
	legendMultiplicityMeaning: "関係をそれぞれについて繰り返す。",
	legendOptionality: "任意",
	legendOptionalityMeaning: "関係を省いてもよい。",
	legendChoice: "選択",
	legendChoiceMeaning: "下の線のうちいくつかを選ぶ。",
	legendAwayGoal: "外部ゴール",
	legendAwayGoalMeaning: "下に名前のあるモジュールのゴールを、ここで引用したもの。",
	legendAwaySolution: "外部ソリューション",
	legendAwaySolutionMeaning: "下に名前のあるモジュールのソリューションを、ここで引用したもの。",
	legendAwayContext: "外部コンテキスト",
	legendAwayContextMeaning: "下に名前のあるモジュールのコンテキストを、ここで引用したもの。",
	legendAwayAssumption: "外部仮定",
	legendAwayAssumptionMeaning: "下に名前のあるモジュールの仮定を、ここで引用したもの。",
	legendAwayJustification: "外部正当化",
	legendAwayJustificationMeaning: "下に名前のあるモジュールの正当化を、ここで引用したもの。",
	legendModuleReference: "モジュール参照",
	legendModuleReferenceMeaning: "他のモジュールの論証全体。",
	legendContractReference: "契約参照",
	legendContractReferenceMeaning: "モジュール間の契約モジュール。",
	legendPublic: "公開",
	legendPublicMeaning: "他のモジュールから引用できる。",
	legendSupportedByContract: "契約による支持予定",
	legendSupportedByContractMeaning: "支持は契約により他のモジュールから与えられる。",
	legendModule: "モジュール",
	legendModuleMeaning: "論証または他のモジュールを含む。",
	legendContractModule: "契約モジュール",
	legendContractModuleMeaning: "モジュールのゴールが、他のモジュールのゴールにどう支えられるかを示す。",
	legendInterfaceConnector: "インターフェースコネクタ",
	legendInterfaceConnectorMeaning: "線がモジュールのインターフェースにつながる箇所。",
	legendModuleSupportedBy: "モジュールのサポート関係",
	legendModuleSupportedByMeaning: "矢の先のモジュールがもう一方を支える。",
	legendModuleInContextOf: "モジュールのコンテキスト関係",
	legendModuleInContextOfMeaning: "矢の先のモジュールがもう一方に文脈を与える。",
	legendModuleComposite: "モジュールの複合関係",
	legendModuleCompositeMeaning: "矢の先のモジュールがもう一方を支え、文脈も与える。",
	legendModuleBothWays: "モジュールの双方向の関係",
	legendModuleBothWaysMeaning: "矢じりごとに読む。支持、文脈、またはその両方。",
	legendAssuranceClaimPoint: "保証主張点（ACP）",
	legendAssuranceClaimPointMeaning: "確信論証を結びつける箇所。",
	legendChallenge: "異議",
	legendChallengeMeaning: "矢の先に対する反証や反論ゴール。",
	legendDefeated: "反駁済み",
	legendDefeatedMeaning: "それへの異議が成り立ち、もはや有効でない。"
};
function sr(e) {
	return cr(e) === "ja" ? or : P;
}
function cr(e) {
	return e.toLowerCase().split("-")[0] === "ja" ? "ja" : "en";
}
function lr(e, t) {
	return e.replace(/\{(\w+)\}/g, (e, n) => n in t ? String(t[n]) : e);
}
function ur(e, t) {
	let n = e[t.kind] ?? e.neutral;
	return t.away ? lr(e.away, { kind: e === or ? n : n.toLowerCase() }) : n;
}
function dr(e, t, n = null) {
	let r = [
		t.defeated ? e.defeated : null,
		t.undeveloped ? e.undeveloped : null,
		t.supportedByContract ? e.supportedByContract : null,
		t.uninstantiated ? e.uninstantiated : null,
		n === "error" ? e.error : n === "warning" ? e.warning : null
	].filter(Boolean), i = ur(e, t);
	return r.length > 0 ? `${i} (${r.join(e.listSeparator)})` : i;
}
// ui/src/viewer/viewer.ts
var F = "http://www.w3.org/2000/svg", ei = 4, ti = 300, ni = 300;
function I(e, t, n, r) {
	let i = e.createElement(t);
	return n && (i.className = n), r !== void 0 && (i.textContent = r), i;
}
function L(e, t, n, r) {
	let i = I(e, "button", `afv-button ${r}`, n);
	return i.type = "button", i.setAttribute("aria-label", t), i.title = t, i;
}
function ri(e, t, n, r, i) {
	return n.definition ? l(I(e, t, `${r}afv-reader-text`, n.definition), n.definitionLanguage) : I(e, t, `${r}afv-tip-none`, i.noDefinition);
}
function ii(e, t, n) {
	let r = sr(n);
	e.lang = cr(n);
	let i = t.refused === "version" ? lr(r.refusedVersion, { version: t.version }) : t.refused === "load" ? r.refusedLoad : r.refusedFormat;
	e.replaceChildren(I(e.ownerDocument, "p", "afv-refused", i));
}
function R(e, t) {
	return {
		window: e,
		document: t,
		root: t,
		theme: function(e, t) {
			let n = t.documentElement, r = e.matchMedia?.("(prefers-color-scheme: dark)"), i = /* @__PURE__ */ new Set(), a = () => n.dataset.theme ? n.dataset.theme === "dark" : r?.matches ?? !1;
			return {
				isDark: a,
				toggle: () => {
					n.dataset.theme = a() ? "light" : "dark";
					for (let e of i) e();
				},
				watch: (e) => (i.add(e), r?.addEventListener("change", e), () => {
					i.delete(e), r?.removeEventListener("change", e);
				})
			};
		}(e, t)
	};
}
function z(e, t) {
	if (t === null || t.trim() === "") return -1;
	let n = t.trim(), r = (e) => e.module !== void 0 && (e.module.identifier === n || e.module.id === n), i = e.findIndex((e) => r(e) && e.architecture !== !0);
	return i >= 0 ? i : e.findIndex(r);
}
function ai(e, t, n = !1) {
	return e.findIndex((e) => e.module?.id === t && e.architecture === !0 === n);
}
function B(e, t, n = R(window, document), i = {}) {
	let a = function(e) {
		let t = Array.isArray(e.modules) ? e.modules.filter(r) : [];
		return [{
			title: e.title,
			titleParts: e.titleParts,
			module: e.module,
			architecture: e.architecture,
			drawing: e.drawing,
			nodes: e.nodes,
			outline: e.outline,
			edges: e.edges
		}, ...t];
	}(t), o = i.elementId === void 0 ? e.id || "case" : i.elementId, s = {
		elementId: o,
		prefix: `${o ?? "case"}-`,
		language: null,
		view: null,
		show: null,
		highlight: [],
		selected: null,
		outline: "beside",
		narrowAt: null,
		headings: !0,
		wheelMoves: !0,
		onSelect: null,
		...i
	}, c = {
		navigatorHidden: null,
		glossaryHidden: !1,
		legendHidden: !0,
		view: null,
		fitted: !0,
		selected: null,
		folded: /* @__PURE__ */ new Set(),
		detailsClosed: !1,
		revealing: !1,
		row: null,
		treeFocused: !1,
		scrolled: 0,
		wheel: null
	}, l = {
		teardown: () => {},
		select: () => {},
		clear: () => {}
	}, u = 0, d = !1, f = null, m = (r, i) => {
		if (d) {
			f = [r, i];
			return;
		}
		l.teardown(), r !== u && (c.view = null, c.folded = /* @__PURE__ */ new Set()), i.keepView !== !0 && (c.selected = null, c.revealing = !1), u = r, d = !0;
		try {
			l = oi(e, t, a, r, i, c, n, m, s);
		} finally {
			d = !1;
		}
		let o = f;
		f = null, o && m(...o);
	}, h = z(a, s.view);
	return m(h >= 0 ? h : 0, {
		select: null,
		focus: null,
		follow: !0
	}), {
		update(e) {
			let t = s;
			s = {
				...s,
				...e
			};
			let n = (n) => n in e && !((e, t) => Array.isArray(e) && Array.isArray(t) ? e.join(" ") === t.join(" ") : e === t)(t[n], s[n]);
			if (n("outline") && (c.navigatorHidden = null), n("view")) {
				let t = z(a, s.view);
				m(t >= 0 ? t : 0, {
					select: null,
					focus: null,
					follow: !1
				}), "selected" in e && s.selected !== null && l.select(s.selected);
			} else if ([
				"language",
				"show",
				"highlight",
				"outline",
				"narrowAt",
				"headings",
				"wheelMoves",
				"elementId",
				"prefix"
			].some(n) && m(u, {
				select: c.selected,
				focus: null,
				follow: !1,
				keepView: !0
			}), "selected" in e) {
				if (s.selected === null) c.selected !== null && l.clear();
				else {
					let { nodes: e } = a[u], t = p(e, s.selected);
					t >= 0 && e[t].id !== c.selected && l.select(s.selected);
				}
			}
		},
		destroy: () => l.teardown()
	};
}
function oi(e, t, n, r, i, m, g, ne, _) {
	let { document: v } = g, y = sr(_.language ?? t.language), { elementId: re, prefix: x } = _, S = n[r], C = S.nodes, w = function(e, t) {
		if (t === null) return e.map(() => !0);
		let n = e.map(() => !1);
		for (let r of t) {
			let t = p(e, r);
			if (!(t < 0)) for (let r of h(e, t)) n[r] = !0;
		}
		let r = new Set(e.filter((e, t) => n[t] && e.copyUnder === void 0).map((e) => e.id)), i = e.map((e, t) => n[t] && (e.copyUnder === void 0 || r.has(e.copyUnder)));
		return e.forEach((t, r) => {
			if (!n[r] || t.copyUnder === void 0) return;
			let a = h(e, r);
			a.some((e) => i[e]) || (i[a[0]] = !0);
		}), i;
	}(C, _.show), T = te(S.outline, w, C), ae = Array.isArray(t.glossary) ? t.glossary.filter((e) => b(e) && typeof e.value == "string") : [], oe = (Array.isArray(t.legend) ? t.legend.filter((e) => b(e) && typeof e.symbol == "string" && typeof e.group == "string" && b(e.drawing)) : []).flatMap((e) => {
		let t = function(e, t, n) {
			let r = (e) => e.charAt(0).toUpperCase() + e.slice(1), i = e[`legend${r(t)}`], a = e[`legend${r(t)}Meaning`], o = e[`legendGroup${r(n)}`];
			return i && a && o ? {
				name: i,
				meaning: a,
				group: o
			} : null;
		}(y, e.symbol, e.group);
		return t ? [{
			...e,
			said: t
		}] : [];
	}), se = Array.isArray(t.problems) ? t.problems.map((e) => !b(e) || typeof e.code != "string" || e.severity !== "error" && e.severity !== "warning" || !Array.isArray(e.arguments) || !Array.isArray(e.elements) ? null : {
		code: e.code,
		severity: e.severity,
		...typeof e.requirement == "string" ? { requirement: e.requirement } : {},
		arguments: e.arguments.map(a).filter((e) => e !== null),
		elements: e.elements.map(o).filter((e) => e !== null)
	}) : [], ce = Array.isArray(t.findings) ? t.findings.map((e) => b(e) && typeof e.id == "string" && typeof e.problem == "string" && Array.isArray(e.guidelines) ? e : null) : [], le = C.map((e) => function(e, t, n) {
		let r = (e, t) => Array.isArray(e) ? e.map((e) => Number.isInteger(e) ? t[e] : null).filter((e) => e != null) : [], i = {
			problems: r(e.problems, t),
			findings: r(e.findings, n)
		}, a = i.problems.some((e) => e.severity === "error") ? "error" : i.problems.length > 0 || i.findings.length > 0 ? "warning" : null;
		return {
			...i,
			worst: a
		};
	}(e, se, ce)), ue = cr(_.language ?? t.language);
	e.lang = ue;
	let E = re === null ? null : function(e, t) {
		let n = t[0]?.nodes ?? [], r = t.length > 1 ? function(e) {
			let t = /* @__PURE__ */ new Set(), n = [];
			for (let r of e) for (let e of r.nodes) t.has(e.id) || (t.add(e.id), n.push(e));
			return n;
		}(t) : n, i = (t) => {
			let i = t.startsWith("#") ? t.slice(1) : t, a = `${e}.`;
			if (!i.startsWith(a)) return null;
			let o;
			try {
				o = decodeURIComponent(i.slice(a.length));
			} catch {
				return { missing: i.slice(a.length) };
			}
			let s = f(r, o);
			if (s >= 0) return r[s].id;
			let c = f(n, o);
			return c >= 0 ? n[c].id : r.find((e) => e.id === o)?.id ?? { missing: o };
		};
		return {
			read: i,
			write: (t) => {
				let n = r.find((e) => e.id === t);
				if (!n) return null;
				for (let r of [n.identifier.trim(), t]) {
					if (r === "") continue;
					let n = `#${e}.${encodeURIComponent(r)}`;
					if (i(n) === t) return n;
				}
				return null;
			}
		};
	}(re, n), D = (e, t, n) => I(v, _.headings ? `h${e}` : "p", t, n), de = (e, t = !1) => ai(n, e, t), O = [], k = (e, t, n, r) => {
		e.addEventListener(t, n, r), O.push(() => e.removeEventListener(t, n, r));
	}, tt = I(v, "header", "afv-bar");
	tt.setAttribute("part", "toolbar");
	let nt = D(1, "afv-title", "");
	nt.id = `${x}title`, nt.append(...u(S).map((e) => e.language === void 0 ? e.text : l(I(v, "span", "", e.text), e.language)));
	let rt = I(v, "div", "afv-tools");
	rt.setAttribute("role", "group"), rt.setAttribute("aria-label", y.toolbar);
	let it = L(v, y.navigator, y.navigator, "afv-navigator-toggle"), ot = L(v, y.zoomOut, "−", "afv-zoom-out"), ct = L(v, y.zoomIn, "+", "afv-zoom-in"), lt = L(v, y.fit, y.fit, "afv-fit"), ut = I(v, "output", "afv-zoom-level"), en = [
		[
			y.panLeft,
			"←",
			"afv-pan-left",
			1,
			0
		],
		[
			y.panUp,
			"↑",
			"afv-pan-up",
			0,
			1
		],
		[
			y.panDown,
			"↓",
			"afv-pan-down",
			0,
			-1
		],
		[
			y.panRight,
			"→",
			"afv-pan-right",
			-1,
			0
		]
	].map(([e, t, n, r, i]) => ({
		made: L(v, e, t, n),
		dx: r,
		dy: i
	})), A = L(v, y.dark, y.dark, "afv-dark"), j = ae.length > 0 ? L(v, y.glossary, y.glossary, "afv-glossary-toggle") : null, M = oe.length > 0 ? L(v, y.legend, y.legend, "afv-legend-toggle") : null;
	rt.append(it, ...j ? [j] : [], ...M ? [M] : [], ot, ct, lt, ut, ...en.map((e) => e.made), A);
	let N = null;
	if (n.length > 1) {
		let e = I(v, "label", "afv-view");
		N = I(v, "select", "afv-view-picker"), N.id = `${x}view`, e.htmlFor = N.id, e.append(I(v, "span", "afv-view-label", y.view), N), n.forEach((e, t) => {
			let n = I(v, "option", "", e.title), [i, ...a] = u(e);
			a.length === 0 && l(n, i.language), n.value = String(t), n.selected = t === r, N.append(n);
		}), tt.append(nt, e, rt);
	} else tt.append(nt, rt);
	let un = I(v, "div", "afv-body"), P = I(v, "nav", "afv-navigator");
	P.id = `${x}navigator`, P.setAttribute("part", "outline");
	let or = D(2, "afv-navigator-title", y.navigator);
	or.id = `${x}navigator-title`, P.setAttribute("aria-labelledby", or.id), it.setAttribute("aria-controls", P.id), it.setAttribute("aria-pressed", "true");
	let R = I(v, "ul", "afv-tree");
	R.setAttribute("role", "tree"), R.setAttribute("aria-labelledby", or.id), P.append(or, R);
	let z = I(v, "div", "afv-stage");
	z.setAttribute("part", "diagram"), z.tabIndex = 0, z.setAttribute("role", "region"), z.setAttribute("aria-label", y.drawing);
	let B = I(v, "aside", "afv-details");
	B.id = `${x}details`, B.setAttribute("part", "details"), B.setAttribute("aria-label", y.details), B.setAttribute("aria-live", "polite"), B.hidden = !0;
	let oi = I(v, "p", "afv-status");
	oi.setAttribute("role", "status");
	let si = I(v, "p", "afv-hidden-text", y.hint);
	si.id = `${x}hint`, R.setAttribute("aria-describedby", si.id);
	let ci = I(v, "p", "afv-hidden-text", y.panHint);
	ci.id = `${x}pan-hint`, z.setAttribute("aria-describedby", `${nt.id} ${ci.id}`);
	let V = ae.length > 0 ? I(v, "section", "afv-glossary") : null;
	V?.setAttribute("part", "glossary");
	let H = oe.length > 0 ? I(v, "section", "afv-legend") : null;
	H?.setAttribute("part", "legend");
	let U = I(v, "div", "afv-tip");
	U.id = `${x}tip`, U.setAttribute("aria-live", "polite"), U.hidden = !0, un.append(z, B, P, ...V ? [V] : [], ...H ? [H] : []), un.classList.toggle("afv-has-glossary", V !== null), un.classList.toggle("afv-has-legend", H !== null), e.replaceChildren(tt, un, oi, si, ci, U);
	let W = at(v, S.drawing, x);
	if (!W) return ii(e, { refused: "format" }, _.language ?? t.language), {
		teardown: () => {},
		select: () => {},
		clear: () => {}
	};
	let li = (S.drawing.attributes.viewBox ?? "0 0 1 1").split(/\s+/).map(Number);
	W.setAttribute("width", "100%"), W.setAttribute("height", "100%"), W.setAttribute("preserveAspectRatio", "xMinYMin meet"), z.append(W);
	let ui = v.createElementNS(F, "g");
	ui.setAttribute("class", "afv-marks"), ui.setAttribute("aria-hidden", "true");
	let di = new Set(_.highlight.flatMap((e) => {
		let t = p(C, e);
		return t < 0 ? [] : h(C, t).filter((e) => w[e]);
	}));
	for (let e of di) {
		let t = v.createElementNS(F, "rect");
		t.setAttribute("class", "afv-highlight");
		let [n, r, i, a] = C[e].bounds;
		t.setAttribute("x", String(n - 6)), t.setAttribute("y", String(r - 6)), t.setAttribute("width", String(i + 12)), t.setAttribute("height", String(a + 12)), ui.append(t);
	}
	let ea = v.createElementNS(F, "g");
	ea.setAttribute("class", "afv-problem-marks"), ea.setAttribute("aria-hidden", "true"), C.forEach((e, t) => {
		let { worst: n } = le[t];
		n && w[t] && Array.isArray(e.mark) && ea.append(function(e, t, n) {
			let [r, i] = t.map((e) => Number.isFinite(e) ? e : 0), a = e.createElementNS(F, "g");
			a.setAttribute("class", `afv-problem-mark afv-${n}`);
			let o = (t, n) => {
				let r = e.createElementNS(F, t);
				for (let [e, t] of Object.entries(n)) r.setAttribute(e, String(t));
				a.append(r);
			};
			return n === "error" ? (o("circle", {
				class: "afv-mark-ground",
				cx: r,
				cy: i,
				r: 8
			}), o("path", {
				class: "afv-mark-glyph",
				d: `M${r - 3.2} ${i - 3.2}L${r + 3.2} ${i + 3.2}M${r + 3.2} ${i - 3.2}L${r - 3.2} ${i + 3.2}`
			})) : (o("path", {
				class: "afv-mark-ground",
				d: `M${r} ${i - 8}L${r + 8.5} ${i + 7}L${r - 8.5} ${i + 7}Z`
			}), o("path", {
				class: "afv-mark-glyph",
				d: `M${r} ${i - 3}L${r} ${i + 1.5}M${r} ${i + 4.2}L${r} ${i + 4.3}`
			})), a;
		}(v, e.mark, n));
	}), W.append(ea);
	let ta = v.createElementNS(F, "g");
	ta.setAttribute("aria-hidden", "true"), ui.append(ta);
	let na = v.createElementNS(F, "g"), ra = v.createElementNS(F, "rect");
	ra.setAttribute("class", "afv-ring afv-hide"), ui.append(na, ra), W.append(ui);
	let ia = v.createElementNS(F, "g");
	ia.setAttribute("class", "afv-hits"), ia.setAttribute("aria-hidden", "true");
	let aa = (e, t, n) => {
		let r = v.createElementNS(F, "rect");
		r.setAttribute("class", `afv-hit ${t}`);
		let [i, a, o, s] = e;
		r.setAttribute("x", String(i)), r.setAttribute("y", String(a)), r.setAttribute("width", String(Math.max(0, o))), r.setAttribute("height", String(Math.max(0, s))), Object.assign(r.dataset, n), ia.append(r);
	};
	C.forEach((e, t) => {
		if (w[t]) {
			if (e.opens && de(e.opens.package, e.opens.architecture) >= 0) for (let n of e.opens.areas ?? []) aa(n, "afv-hit-open", { open: String(t) });
			(e.terms ?? []).forEach((e, n) => {
				ae[e.term] && aa(e.area, "afv-hit-term", {
					termOf: String(t),
					use: String(n)
				});
			});
		}
	}), W.append(ia);
	let oa = /* @__PURE__ */ new Set(), sa = (e) => {
		let t = g.window.requestAnimationFrame(() => {
			oa.delete(t), e();
		});
		return oa.add(t), t;
	};
	O.push(() => oa.forEach((e) => g.window.cancelAnimationFrame(e)));
	let ca = 0, G = {
		x: 0,
		y: 0,
		scale: 1
	}, K = {
		width: 1,
		height: 1
	}, la = !0, q = T.length > 0 ? 0 : -1, J = /* @__PURE__ */ new Set(), ua = !1, da = null, eo = C.map((e) => W.querySelector(`[id="${CSS.escape(x + e.element)}"]`));
	C.forEach((e, t) => {
		let n = eo[t];
		n && (n.dataset.node = String(t), w[t] || n.classList.add("afv-hide"));
	});
	let to = W.querySelector(".af-edges")?.children ?? null;
	if (to && !w.every(Boolean)) {
		let e = function(e, t, n, r) {
			if (!Array.isArray(e) || e.length !== t) return Array.from({ length: t }, () => !0);
			let i = /* @__PURE__ */ new Map(), a = /* @__PURE__ */ new Map();
			n.forEach((e, t) => {
				e.copyUnder === void 0 ? i.set(e.id, r[t]) : a.set(e.id, (a.get(e.id) ?? /* @__PURE__ */ new Map()).set(e.copyUnder, r[t]));
			});
			let o = e.map((e) => !e.toRelationship && i.get(e.from) === !0 && ((e, t) => a.get(e)?.get(t) ?? i.get(e))(e.to, e.from) === !0), s = /* @__PURE__ */ new Map();
			e.forEach((e, t) => {
				s.has(e.relationship) || s.set(e.relationship, t);
			});
			for (let t = !0; t;) t = !1, e.forEach((e, n) => {
				if (o[n] || !e.toRelationship) return;
				let r = s.get(e.to);
				i.get(e.from) === !0 && r !== void 0 && o[r] && (o[n] = !0, t = !0);
			});
			return o;
		}(S.edges, to.length, C, w);
		[...to].forEach((t, n) => {
			e[n] || t.classList.add("afv-hide");
		});
	}
	let Y = T.map((e, t) => {
		let n = C[e.node], r = I(v, "li", e.reference ? "afv-row afv-reference" : "afv-row");
		r.setAttribute("role", "treeitem"), r.tabIndex = -1, r.dataset.row = String(t), r.dataset.node = String(e.node);
		let i = function(e, t) {
			let n = on(e, t), r = e[t].level, i = 0, a = 0;
			for (let o = n === null ? 0 : n + 1; o < e.length && !(n !== null && e[o].level <= e[n].level); o++) e[o].level === r && (a += 1, o <= t && (i += 1));
			return {
				position: i,
				size: a
			};
		}(T, t);
		r.setAttribute("aria-level", String(e.level)), r.setAttribute("aria-posinset", String(i.position)), r.setAttribute("aria-setsize", String(i.size)), r.setAttribute("aria-selected", "false"), r.style.setProperty("--afv-level", String(e.level));
		let a = I(v, "span", "afv-row-toggle");
		a.setAttribute("aria-hidden", "true");
		let o = function(e) {
			if (e.label !== void 0) return e.label;
			let t = (e.name && e.name.trim() !== "" && e.name.trim() !== e.identifier.trim() ? e.name : null) || e.statement || "";
			return t.trim() === e.identifier.trim() ? "" : t;
		}(n), s = l(I(v, "span", "", o), n.labelLanguage), c = I(v, "span", "afv-row-label afv-case-text");
		if (o && (c.title = o), c.append(I(v, "span", "afv-hidden-text", `${dr(y, n, le[e.node].worst)} `)), e.reference) {
			let e = I(v, "span", "", "↪ ");
			e.setAttribute("aria-hidden", "true"), c.append(e, s, I(v, "span", "afv-hidden-text", ` (${y.reference})`));
		} else c.append(s);
		return r.append(a, c, I(v, "span", "afv-row-meta af-mono", ie(n))), r;
	});
	R.append(...Y);
	let no = (e) => !T[e].reference && an(T, e), ro = (e, t, n) => {
		if (!t) {
			e.classList.add("afv-hide");
			return;
		}
		let [r, i, a, o] = t;
		e.setAttribute("x", String(r - n)), e.setAttribute("y", String(i - n)), e.setAttribute("width", String(a + 2 * n)), e.setAttribute("height", String(o + 2 * n)), e.classList.remove("afv-hide");
	}, io = () => {
		W.setAttribute("viewBox", function(e, t) {
			return [
				e.x,
				e.y,
				t.width / e.scale,
				t.height / e.scale
			].map(ar).join(" ");
		}(G, K)), lo(), ut.textContent = lr(y.zoomLevel, { percent: Math.round(G.scale * 100) });
	}, X = (e, t = !1) => {
		G = e, la = t, m.view = G, m.fitted = la, io();
	}, ao = (e) => C[e].bounds, oo = null, so = (e) => {
		let t = eo[e]?.querySelector(".af-shape");
		if (!t) return [];
		let n = t.classList.contains("af-choice") ? Number(eo[e]?.querySelector("text.af-meta")?.getAttribute("x") ?? "NaN") : NaN, r = eo[e], i = {
			away: C[e].away !== void 0,
			public: r?.querySelector(".af-public") != null,
			connector: r?.querySelector(".af-connector") != null
		};
		return rn(t.tagName.toLowerCase(), (e) => t.getAttribute(e), t.getAttribute("class") ?? "", G.scale, Number.isFinite(n) ? n : null, i);
	}, co = (e, t) => {
		for (let n of so(t)) {
			let t = v.createElementNS(F, n.tag);
			for (let [e, r] of Object.entries(n.attributes)) t.setAttribute(e, r);
			let r = [n.heavy ? "afv-selection-heavy" : null, n.dashed ? "afv-selection-dashed" : null].filter(Boolean);
			t.setAttribute("class", ["afv-selection", ...r].join(" ")), e.append(t);
		}
	}, lo = () => {
		if (na.replaceChildren(), ta.replaceChildren(), oo !== null) {
			let e = oo;
			co(na, e), C.forEach((t, n) => {
				n !== e && t.id === C[e].id && w[n] && co(ta, n);
			});
		}
		es();
	}, uo = () => {
		let e = new Set(sn(T, J));
		Y.forEach((t, n) => {
			t.hidden = !e.has(n), an(T, n) && t.setAttribute("aria-expanded", String(!J.has(n))), t.tabIndex = n === q ? 0 : -1;
		}), es();
	};
	function es() {
		if (!ua || q < 0) {
			ro(ra, null, 0);
			return;
		}
		let e = T[q].node, t = C[e].id === (oo === null ? null : C[oo].id) ? so(e) : [];
		ro(ra, function(e, t, n) {
			let [r, i, a, o] = [
				e[0],
				e[1],
				e[0] + e[2],
				e[1] + e[3]
			], s = Math.max(1, n) / 2;
			for (let e of t) if (e.ring) {
				for (let t of e.tag === "polygon" ? tn(e.attributes.points) : nn(e.attributes.d)) r = Math.min(r, t.x), i = Math.min(i, t.y), a = Math.max(a, t.x), o = Math.max(o, t.y);
				s = Math.max(s, dt.width / 2);
			}
			let c = (s + 3 + 1) / n;
			return [
				r - c,
				i - c,
				a - r + 2 * c,
				o - i + 2 * c
			];
		}(ao(e), t, G.scale), 0);
	}
	let ts = (e) => {
		let t = Y[e];
		if (!t || P.hidden) return;
		let n = P.getBoundingClientRect(), r = t.getBoundingClientRect();
		r.top < n.top ? P.scrollTop -= n.top - r.top + 4 : r.bottom > n.bottom && (P.scrollTop += r.bottom - n.bottom + 4);
	}, ns = (e, t, n, r = "", i) => {
		e.append(I(v, "dt", "", t), l(I(v, "dd", r, n), i));
	}, rs = (e) => {
		let t = C[e], r = I(v, "div", "afv-details-head"), i = D(2, "afv-details-title", [ur(y, t), ie(t)].filter(Boolean).join(" ")), a = L(v, y.close, "×", "afv-close");
		a.addEventListener("click", () => is(!0)), r.append(i, a);
		let o = I(v, "dl", "afv-details-list");
		if (ns(o, y.kind, ur(y, t)), t.identifier && ns(o, y.identifier, t.identifier, "afv-case-text af-mono"), t.name && ns(o, y.name, t.name, "afv-case-text", t.nameLanguage), t.statement) {
			let e = l(I(v, "dd", "afv-case-text afv-description"), t.statementLanguage);
			for (let n of d(t.statement, t.terms)) {
				let t = typeof n == "string" ? void 0 : ae[n.use.term];
				if (typeof n == "string" || !t) {
					e.append(typeof n == "string" ? n : n.text);
					continue;
				}
				let r = I(v, "button", "afv-term", n.text);
				r.type = "button", r.setAttribute("aria-expanded", "false"), r.setAttribute("aria-controls", U.id), r.addEventListener("click", () => Z === r ? Q(!1) : cs(t, r, r)), r.addEventListener("keydown", (e) => {
					e.key === "Escape" && Z === r && (e.stopPropagation(), Q(!0));
				}), e.append(r);
			}
			o.append(I(v, "dt", "", y.statement), e);
		}
		t.away && ns(o, y.module, t.away.module, "afv-case-text"), t.sacm && (ns(o, y.sacmClass, t.sacm.class, "afv-literal"), t.sacm.declaration && ns(o, y.declaration, t.sacm.declaration, "afv-literal"), ns(o, y.sacmId, t.id, "afv-literal"));
		let s = [
			t.defeated === !0 && y.defeated,
			t.undeveloped && y.undeveloped,
			t.supportedByContract && y.supportedByContract,
			t.uninstantiated && y.uninstantiated,
			t.public && y.public
		].filter((e) => typeof e == "string");
		s.length > 0 && ns(o, y.marks, s.join(y.listSeparator));
		let c = Array.isArray(t.locationLanguages) ? t.locationLanguages : [], u = (Array.isArray(t.locations) ? t.locations : []).map((e, t) => ({
			text: e,
			language: c[t]
		})).filter(({ text: e }) => typeof e == "string");
		u.length > 0 && o.append(I(v, "dt", "", y.location));
		for (let { text: e, language: t } of u) {
			let n = I(v, "dd", "afv-location-value");
			n.append(l(st(v, e), t)), o.append(n);
		}
		let f = [r, o], p = le[e];
		p.problems.length > 0 && f.push(function(e, t, n, r, i) {
			let a = I(e, "section", "afv-problems"), o = I(e, "ul", "afv-issue-list");
			for (let t of i) {
				let i = I(e, "li", `afv-problem afv-${t.severity}`), a = et({
					code: t.code,
					arguments: t.arguments,
					elements: t.elements.map((e) => ({
						id: String(e.id),
						identifier: e.identifier ?? null,
						kind: e.kind ?? null
					}))
				}, r);
				i.append(I(e, "span", "afv-severity", t.severity === "error" ? n.error : n.warning), I(e, "span", "afv-issue-text afv-reader-text", a), I(e, "span", "afv-issue-meta afv-literal", [t.code, t.requirement].filter(Boolean).join(" · "))), o.append(i);
			}
			return a.append(t(3, "afv-section-title", n.problems), o), a;
		}(v, D, y, ue, p.problems)), p.findings.length > 0 && f.push(function(e, t, n, r) {
			let i = I(e, "section", "afv-findings"), a = I(e, "ul", "afv-issue-list");
			for (let t of r) {
				let r = I(e, "li", "afv-finding"), i = I(e, "p", "afv-finding-head", lr(n.finding, { id: t.id }));
				t.stale === !0 && i.append(" ", I(e, "span", "afv-finding-stale", `(${n.stale})`));
				let o = I(e, "ul", "afv-guidelines");
				for (let n of t.guidelines) {
					if (typeof n?.id != "string") continue;
					let t = I(e, "li", "");
					t.append(I(e, "span", "afv-literal", n.id)), typeof n.title == "string" && n.title !== "" && t.append(" ", I(e, "span", "afv-reader-text", n.title)), o.append(t);
				}
				if (r.append(i, o, I(e, "p", "afv-issue-text afv-reader-text", t.problem)), typeof t.repair == "string" && t.repair !== "") {
					let i = I(e, "dl", "afv-finding-repair");
					i.append(I(e, "dt", "", n.repair), I(e, "dd", "afv-reader-text", t.repair)), r.append(i);
				}
				a.append(r);
			}
			return i.append(t(3, "afv-section-title", n.findings), a), i;
		}(v, D, y, p.findings));
		let h = t.opens ? de(t.opens.package, t.opens.architecture) : -1;
		if (t.opens && h >= 0) {
			let e = L(v, lr(y.openModule, { module: n[h].module?.identifier ?? "" }), lr(y.openModule, { module: n[h].module?.identifier ?? "" }), "afv-open-module"), r = t.opens.select ?? null;
			e.addEventListener("click", () => ne(h, {
				select: r,
				focus: "tree",
				follow: !1
			})), f.push(e);
		}
		B.replaceChildren(...f), B.hidden = !1, m.detailsClosed = !1;
	}, is = (e) => {
		B.hidden || (Q(!1), B.hidden = !0, m.detailsClosed = !0, e && q >= 0 && Y[q].focus({ preventScroll: !0 }));
	}, Z = null, as = !1, os = 0, ss = () => {
		g.window.clearTimeout(os), os = 0;
	};
	O.push(ss);
	let cs = (e, t, n, r = !1) => {
		ss(), Z && Z !== n && Z instanceof HTMLElement && Z.setAttribute("aria-expanded", "false"), Z = n, as = r;
		let i = s(e), a = [l(I(v, "p", "afv-tip-term afv-reader-text", i), c(e))];
		i !== e.value && a.push(l(I(v, "p", "afv-tip-value afv-reader-text", e.value), "")), a.push(ri(v, "p", e, "afv-tip-definition ", y)), U.replaceChildren(...a), U.hidden = !1, n instanceof HTMLElement && n.setAttribute("aria-expanded", "true");
		let o = t.getBoundingClientRect(), u = U.offsetWidth, d = U.offsetHeight, f = g.window.innerWidth, p = Math.max(8, Math.min(o.left, f - u - 8)), m = function(e, t, n) {
			let r = e.bottom + 6;
			if (r + t <= n - 8) return r;
			let i = e.top - t - 6;
			return i >= 8 ? i : Math.max(8, Math.min(r, n - 8 - t));
		}(o, d, g.window.innerHeight);
		U.style.left = `${Math.round(p)}px`, U.style.top = `${Math.round(m)}px`;
	}, Q = (e) => {
		if (ss(), !Z) return;
		let t = Z;
		Z = null, as = !1, U.hidden = !0, U.replaceChildren(), t instanceof HTMLElement && (t.setAttribute("aria-expanded", "false"), e && t.focus());
	}, ls = (e) => {
		let t = Number(e.dataset.termOf), n = C[t]?.terms?.[Number(e.dataset.use)], r = n ? ae[n.term] : void 0;
		return r ? {
			term: r,
			node: t
		} : null;
	};
	k(ia, "pointerover", (e) => {
		let t = e.target.closest?.(".afv-hit-term");
		if (!t || e.pointerType === "touch") return;
		if (Z === t) {
			ss();
			return;
		}
		if (Z && !as) return;
		let n = ls(t);
		n && (ss(), os = g.window.setTimeout(() => cs(n.term, t, t, !0), ti));
	});
	let us = () => {
		as ? (ss(), os = g.window.setTimeout(() => Q(!1), ni)) : ss();
	};
	k(ia, "pointerout", (e) => {
		e.target.closest?.(".afv-hit-term") && us();
	}), k(U, "pointerenter", () => {
		as && ss();
	}), k(U, "pointerleave", us), k(g.document, "keydown", (e) => {
		e.key === "Escape" && Z && (e.stopPropagation(), Q(Z instanceof HTMLElement && g.root.activeElement === Z));
	}), k(g.document, "pointerdown", (e) => {
		if (!Z) return;
		let t = e.composedPath()[0] ?? e.target;
		U.contains(t) || t === Z || Z instanceof HTMLElement && Z.contains(t) || Q(!1);
	});
	let ds = (e, t = !1, n = !1, r = !1) => {
		if (!w[e]) return;
		m.selected = C[e].id;
		let i = ln(T, J, ee(C, e, w));
		if (i && (J = i.folded, t || (q = i.row)), Y.forEach((e, t) => e.setAttribute("aria-selected", String(t === i?.row))), uo(), i && ts(i.row), oo = e, lo(), rs(e), oi.textContent = "", E && !r) {
			let t = g.window.location, n = ((e) => E?.write(C[e].id) ?? null)(e) ?? "";
			t.hash !== n && g.window.history.replaceState(g.window.history.state, "", n || `${t.pathname}${t.search}`);
		}
		ec(e), n && _.onSelect?.({
			node: C[e],
			name: function(e, t) {
				let n = e[t], r = n.identifier.trim();
				return r !== "" && e[p(e, r)]?.id === n.id ? r : n.id;
			}(C, e),
			view: S
		});
	};
	function ec(e) {
		g.window.cancelAnimationFrame(ca), m.revealing = !0, ca = sa(() => {
			m.revealing = !1, cc(), X(ir(G, ao(e), K));
		});
	}
	let tc = (e) => {
		if (!w[e]) return;
		let t = ln(T, J, ee(C, e, w));
		Y.forEach((e, n) => e.setAttribute("aria-selected", String(n === t?.row))), oo = e, lo(), m.detailsClosed || rs(e), m.revealing ? ec(e) : sa(() => cc());
	}, nc = (e) => {
		q = e, uo(), Y[e].focus({ preventScroll: !0 }), ts(e), X(ir(G, ao(T[e].node), K));
	};
	k(R, "keydown", (e) => {
		if (!(q < 0)) {
			if (function(e) {
				return [
					"ArrowDown",
					"ArrowUp",
					"ArrowRight",
					"ArrowLeft",
					"Home",
					"End"
				].includes(e);
			}(e.key)) {
				e.preventDefault();
				let t = function(e, t, n, r) {
					let i = cn(e, t, n), a = sn(e, i), o = a.indexOf(n);
					switch (r) {
						case "ArrowDown": return {
							at: a[Math.min(o + 1, a.length - 1)] ?? n,
							folded: i
						};
						case "ArrowUp": return {
							at: a[Math.max(o - 1, 0)] ?? n,
							folded: i
						};
						case "Home": return {
							at: a[0] ?? n,
							folded: i
						};
						case "End": return {
							at: a[a.length - 1] ?? n,
							folded: i
						};
						case "ArrowRight":
							if (!an(e, n)) return {
								at: n,
								folded: i
							};
							if (i.has(n)) {
								let e = new Set(i);
								return e.delete(n), {
									at: n,
									folded: e
								};
							}
							return {
								at: n + 1,
								folded: i
							};
						case "ArrowLeft": return an(e, n) && !i.has(n) ? {
							at: n,
							folded: new Set(i).add(n)
						} : {
							at: on(e, n) ?? n,
							folded: i
						};
					}
				}(T, J, q, e.key);
				J = t.folded, nc(t.at);
			} else e.key === "Enter" || e.key === " " ? (e.preventDefault(), ds(T[q].node, !0, !0)) : e.key === "Escape" && (Z ? Q(!1) : is(!0));
		}
	}), k(R, "click", (e) => {
		let t = e.target.closest?.("[role=treeitem]");
		if (!t) return;
		let n = Number(t.dataset.row);
		if (e.target.closest(".afv-row-toggle") && an(T, n)) {
			let e = function(e, t, n, r) {
				if (!an(e, n)) return {
					at: r,
					folded: t
				};
				let i = new Set(t);
				return i.has(n) ? i.delete(n) : i.add(n), {
					at: r >= 0 && !sn(e, i).includes(r) ? n : r,
					folded: i
				};
			}(T, J, n, q);
			J = e.folded, q = e.at, uo();
		} else q = n, t.focus({ preventScroll: !0 }), ds(T[n].node, !0, !0);
	}), k(R, "focusin", (e) => {
		ua = !0;
		let t = e.target.closest?.("[role=treeitem]");
		t && (q = Number(t.dataset.row)), uo();
	}), k(R, "focusout", () => {
		ua = !1, ro(ra, null, 0);
	}), k(z, "keydown", (e) => {
		if (e.target !== z) return;
		let t = {
			ArrowLeft: [1, 0],
			ArrowRight: [-1, 0],
			ArrowUp: [0, 1],
			ArrowDown: [0, -1]
		}[e.key];
		t ? (e.preventDefault(), X(rr(G, t[0] * K.width * er, t[1] * K.height * er))) : e.key === "+" || e.key === "=" ? X(nr(G, dn, {
			x: K.width / 2,
			y: K.height / 2
		})) : e.key === "-" ? X(nr(G, 1 / dn, {
			x: K.width / 2,
			y: K.height / 2
		})) : e.key === "Escape" && (Z ? Q(!1) : is(!1));
	}), k(B, "keydown", (e) => {
		e.key === "Escape" && !Z && is(!0);
	});
	let $ = null;
	k(z, "pointerdown", (e) => {
		e.button === 0 && ($ = {
			id: e.pointerId,
			x: e.clientX,
			y: e.clientY,
			dragging: !1
		});
	}), k(z, "pointermove", (e) => {
		if (!$ || $.id !== e.pointerId) return;
		let t = e.clientX - $.x, n = e.clientY - $.y;
		!$.dragging && Math.hypot(t, n) < ei || ($.dragging || ($.dragging = !0, z.setPointerCapture?.(e.pointerId), z.classList.add("afv-dragging")), X(rr(G, t, n)), $.x = e.clientX, $.y = e.clientY);
	});
	let rc = (e) => {
		if (!$ || $.id !== e.pointerId) return;
		let t = $.dragging;
		if ($ = null, z.classList.remove("afv-dragging"), t || e.type === "pointercancel") return;
		let n = e.target, r = n.closest?.(".afv-hit-open");
		if (r) {
			let e = C[Number(r.dataset.open)]?.opens, t = e ? de(e.package, e.architecture) : -1;
			if (e && t >= 0) {
				ne(t, {
					select: e.select ?? null,
					focus: "tree",
					follow: !1
				});
				return;
			}
		}
		let i = n.closest?.(".afv-hit-term"), a = i ? ls(i) : null;
		if (i && a) {
			let e = Z === i && !as;
			ds(a.node, !1, !0), e ? Q(!1) : cs(a.term, i, i);
			return;
		}
		let o = n.closest?.("[data-node]");
		o && ds(Number(o.dataset.node), !1, !0);
	};
	k(z, "pointerup", rc), k(z, "pointercancel", rc), k(z, "wheel", (e) => {
		if (!(e.ctrlKey || e.metaKey) && (!_.wheelMoves || un.scrollHeight > un.clientHeight)) return;
		e.preventDefault();
		let t = z.getBoundingClientRect(), n = e.deltaMode === 1 ? 16 : e.deltaMode === 2 ? K.height : 1, r = function(e, t, n) {
			return t && n - t.at >= 0 && n - t.at < 200 ? t.device : e.deltaMode === 0 ? e.deltaX === 0 && Math.abs(e.deltaY) >= 40 ? "mouse" : "touchpad" : "mouse";
		}(e, m.wheel, e.timeStamp);
		m.wheel = function(e, t, n, r) {
			return e.ctrlKey || e.metaKey || e.shiftKey || e.deltaY === 0 ? r : {
				device: t,
				at: n
			};
		}(e, r, e.timeStamp, m.wheel);
		let i = function(e, t, n) {
			if (e.ctrlKey || e.metaKey || t === "mouse" && !e.shiftKey && e.deltaY !== 0) {
				let t = Math.max(-50, Math.min(50, e.deltaY * n));
				return {
					kind: "zoom",
					factor: Math.exp(-t * .01)
				};
			}
			let r = e.deltaX * n, i = e.deltaY * n;
			return e.shiftKey && r === 0 && ([r, i] = [i, 0]), {
				kind: "pan",
				dx: -r,
				dy: -i
			};
		}(e, r, n);
		X(i.kind === "zoom" ? nr(G, i.factor, {
			x: e.clientX - t.left,
			y: e.clientY - t.top
		}) : rr(G, i.dx, i.dy));
	}, { passive: !1 });
	let ic = () => ({
		x: K.width / 2,
		y: K.height / 2
	});
	k(ct, "click", () => X(nr(G, dn, ic()))), k(ot, "click", () => X(nr(G, 1 / dn, ic()))), k(lt, "click", () => X(tr(li, K), !0));
	for (let e of en) k(e.made, "click", () => X(rr(G, e.dx * K.width * er, e.dy * K.height * er)));
	if (k(it, "click", () => {
		P.hidden = !P.hidden, m.navigatorHidden = P.hidden, it.setAttribute("aria-pressed", String(!P.hidden)), sa(() => cc());
	}), P.hidden = m.navigatorHidden ?? _.outline === "none", it.setAttribute("aria-pressed", String(!P.hidden)), j && V && (V.id = `${x}glossary`, j.setAttribute("aria-controls", V.id), V.hidden = m.glossaryHidden, j.setAttribute("aria-pressed", String(!V.hidden)), k(j, "click", () => {
		V.hidden = !V.hidden, m.glossaryHidden = V.hidden, j.setAttribute("aria-pressed", String(!V.hidden)), sa(() => cc());
	})), M && H && (H.id = `${x}legend`, M.setAttribute("aria-controls", H.id), H.hidden = m.legendHidden, M.setAttribute("aria-pressed", String(!H.hidden)), k(M, "click", () => {
		H.hidden = !H.hidden, m.legendHidden = H.hidden, M.setAttribute("aria-pressed", String(!H.hidden)), sa(() => cc());
	})), N) {
		let e = N;
		k(e, "change", () => {
			let t = Number(e.value);
			t !== r && n[t] && ne(t, {
				select: null,
				focus: "picker",
				follow: !1
			});
		});
	}
	let ac = () => A.setAttribute("aria-pressed", String(g.theme.isDark()));
	if (k(A, "click", () => {
		g.theme.toggle(), ac();
	}), O.push(g.theme.watch(ac)), ac(), V) {
		let e = D(2, "afv-glossary-title", y.glossary);
		e.id = `${x}glossary-title`, V.setAttribute("aria-labelledby", e.id);
		let t = I(v, "dl", "afv-glossary-list");
		for (let e of ae) {
			let n = s(e), r = I(v, "dt", "afv-glossary-term afv-reader-text");
			r.append(l(I(v, "span", "", n), c(e))), n !== e.value && r.append(" ", l(I(v, "span", "afv-glossary-value", `(${e.value})`), "")), t.append(r, ri(v, "dd", e, "", y));
		}
		V.append(e, t);
	}
	if (H) {
		let e = D(2, "afv-legend-title", y.legend);
		e.id = `${x}legend-title`, H.setAttribute("aria-labelledby", e.id), H.tabIndex = 0, H.append(e);
		let t = null, n = "";
		for (let e of oe) {
			t && e.group === n || (n = e.group, t = I(v, "ul", "afv-legend-list"), H.append(D(3, "afv-legend-group", e.said.group), t));
			let r = I(v, "li", "afv-legend-entry");
			r.dataset.symbol = e.symbol;
			let i = I(v, "div", "afv-legend-picture"), a = at(v, e.drawing, `${x}legend-`);
			a && i.append(a);
			let o = I(v, "div", "afv-legend-words");
			o.append(I(v, "span", "afv-legend-name", e.said.name), I(v, "span", "afv-hidden-text", ": "), I(v, "span", "afv-legend-meaning", e.said.meaning)), r.append(i, o), t.append(r);
		}
	}
	let oc = () => {
		if (!E) return;
		let e = E.read(g.window.location.hash);
		if (e === null) return;
		if (typeof e != "string") {
			oi.textContent = lr(y.noSuchNode, { name: e.missing });
			return;
		}
		let t = C.findIndex((t) => t.id === e), i = t < 0 ? t : ee(C, t, w);
		if (i >= 0 && !w[i]) oi.textContent = lr(y.noSuchNode, { name: g.window.location.hash.slice(1) });
		else if (i < 0) {
			let t = function(e, t) {
				let n = e.map((e, t) => ({
					view: e,
					index: t
				})).filter(({ view: e }) => e.nodes.some((e) => e.id === t));
				return (n.find(({ view: e }) => e.module && e.nodes.some((e) => e.id === t && e.opens?.select !== t)) ?? n.find(({ view: e }) => e.module) ?? n[0])?.index ?? -1;
			}(n, e);
			t >= 0 && t !== r && ne(t, {
				select: e,
				focus: null,
				follow: !1
			});
		} else ds(i);
	};
	E && k(g.window, "hashchange", oc);
	let sc = () => e.classList.toggle("afv-below", _.outline === "below" || _.narrowAt !== null && e.clientWidth <= _.narrowAt), cc = () => {
		sc();
		let e = {
			width: Math.max(1, z.clientWidth),
			height: Math.max(1, z.clientHeight)
		};
		(e.width !== K.width || e.height !== K.height) && (K = e, la && (G = tr(li, K), m.view = G), da || io());
	}, lc = new ResizeObserver(() => cc());
	lc.observe(z), lc.observe(e), O.push(() => lc.disconnect()), k(g.window, "beforeprint", () => {
		da = G;
		let [e, t, n, r] = li;
		W.setAttribute("viewBox", `${e} ${t} ${n} ${r}`);
	}), k(g.window, "afterprint", () => {
		da && (G = da), da = null, io();
	}), sc(), K = {
		width: Math.max(1, z.clientWidth),
		height: Math.max(1, z.clientHeight)
	};
	let uc = i.keepView === !0 ? m.view : null;
	if (la = uc === null || m.fitted, G = la ? tr(li, K) : uc, m.view = G, m.fitted = la, io(), i.keepView === !0) {
		J = new Set(T.flatMap((e, t) => no(t) && m.folded.has(e.node) ? [t] : []));
		let e = T.findIndex((e) => e.node === m.row), t = new Set(sn(T, J));
		for (e >= 0 && (q = e); q > 0 && !t.has(q);) --q;
	}
	uo();
	let dc = (e) => {
		let t = p(C, e), n = t < 0 ? t : ee(C, t, w);
		n >= 0 && ds(n, !1, !1, !0);
	}, el = E ? g.window.location.hash : "";
	if (i.follow && E && E.read(el) !== null) oc();
	else if (i.select !== null) {
		let e = C.findIndex((e) => e.id === i.select), t = e < 0 ? e : ee(C, e, w);
		t >= 0 && (i.keepView === !0 ? tc(t) : ds(t));
	} else if (i.follow && _.selected !== null) dc(_.selected);
	else if (!i.follow) {
		oi.textContent = "";
		let e = g.window.location;
		E && e.hash.startsWith(`#${re}.`) && g.window.history.replaceState(g.window.history.state, "", `${e.pathname}${e.search}`);
	}
	return i.keepView === !0 && (P.scrollTop = m.scrolled, m.treeFocused && q >= 0 && Y[q].focus({ preventScroll: !0 })), i.focus === "picker" ? N?.focus() : i.focus === "tree" && q >= 0 && Y[q].focus({ preventScroll: !0 }), {
		teardown: () => {
			let t = new Set(T.flatMap((e, t) => no(t) ? [e.node] : []));
			m.folded = /* @__PURE__ */ new Set([...[...m.folded].filter((e) => !t.has(e)), ...[...J].map((e) => T[e].node)]), m.row = q >= 0 ? T[q].node : null, m.treeFocused = ua, m.scrolled = P.scrollTop;
			for (let e of O.splice(0)) e();
			e.replaceChildren();
		},
		select: dc,
		clear: () => {
			m.selected = null, g.window.cancelAnimationFrame(ca), m.revealing = !1, Y.forEach((e) => e.setAttribute("aria-selected", "false")), oo = null, lo(), is(!1);
		}
	};
}
// ui/src/viewer/element.ts
var si = "af-diagram", ci = [
	"src",
	"view",
	"show",
	"highlight",
	"selected",
	"outline",
	"theme",
	"lang"
], V = {
	view: "view",
	show: "show",
	highlight: "highlight",
	selected: "selected",
	outline: "outline",
	lang: "language",
	id: "elementId"
}, H = "af-diagram-1.css";
function U(e) {
	return typeof e == "string" && e.length < 300 && /\.woff2$/i.test(e) && !/[/\\]/.test(e) && !e.startsWith(".");
}
function W(e, t) {
	return Array.isArray(e.fonts) ? e.fonts.filter((e) => e && [
		"sans",
		"sansJp",
		"mono"
	].includes(e.family) && (e.weight === 400 || e.weight === 600) && U(e.file)).map((e) => ({
		...e,
		url: new URL(encodeURIComponent(e.file), t).href
	})) : [];
}
var li = [
	"'Hiragino Sans'",
	"'Yu Gothic UI'",
	"'Noto Sans CJK JP'",
	"'Noto Sans JP'"
];
function ui(e) {
	let t = (e) => `'${e}'`;
	return {
		sans: [
			t(e.sans),
			t(e.sansJp),
			"system-ui",
			...li,
			"sans-serif"
		].join(","),
		mono: [
			t(e.mono),
			t(e.sans),
			t(e.sansJp),
			"ui-monospace",
			"monospace"
		].join(",")
	};
}
function di(e) {
	let t = (e ?? "").trim().toLowerCase();
	return t === "below" || t === "none" ? t : "beside";
}
function ea(e) {
	return e === "light" || e === "dark" ? e : null;
}
var ta = null, na = /* @__PURE__ */ new Map(), ra = /* @__PURE__ */ new Map(), ia = 0, aa = 0;
function oa() {
	return ta ??= fetch(new URL(H, import.meta.url)).then((e) => {
		if (!e.ok) throw Error(String(e.status));
		return e.text();
	}).then((e) => {
		let t = new CSSStyleSheet();
		return t.replaceSync(e), t;
	}).catch((e) => {
		throw ta = null, e;
	});
}
function sa(e) {
	let t = na.get(e);
	return t || ((t = fetch(e, { credentials: "same-origin" }).then((e) => e.ok ? e.text() : Promise.reject(Error(String(e.status)))).then((e) => function(e) {
		let t;
		try {
			t = JSON.parse(e);
		} catch {
			return { refused: "format" };
		}
		return !b(t) || t.format !== "af-diagram" || typeof t.version != "number" ? { refused: "format" } : t.version === 1 ? !b(t.drawing) || !Array.isArray(t.nodes) || !Array.isArray(t.outline) ? { refused: "format" } : t : {
			refused: "version",
			version: t.version
		};
	}(e))).catch(() => na.delete(e)), na.set(e, t)), t;
}
function ca(e, t) {
	let n = W(t, import.meta.url), r = n.map((e) => `${e.family} ${e.weight} ${e.url}`).join("\n"), i = ra.get(r);
	if (!i) {
		aa += 1;
		let t = {
			sans: `af-diagram-${aa}-sans`,
			sansJp: `af-diagram-${aa}-sans-jp`,
			mono: `af-diagram-${aa}-mono`
		}, a = n.map((n) => {
			let r = new FontFace(t[n.family], `url("${n.url}") format("woff2")`, {
				weight: String(n.weight),
				style: "normal"
			});
			return e.fonts.add(r), r.load().catch(() => null);
		});
		i = Promise.all(a).then(() => {
			let { sans: e, mono: n } = ui(t), r = new CSSStyleSheet();
			return r.replaceSync(`:host{--afv-sans:${e};--afv-mono:${n}}`), r;
		}), ra.set(r, i);
	}
	return i;
}
var G = class extends HTMLElement {
	static observedAttributes = [...ci, "id"];
	#e;
	#t;
	#n;
	#r = null;
	#i = 0;
	#a = !1;
	#o = /* @__PURE__ */ new Set();
	#s = /* @__PURE__ */ new Set();
	#c = null;
	constructor() {
		super(), this.#e = this.attachShadow({ mode: "open" }), ia += 1, this.#n = `af-diagram-${ia}-`, this.#t = this.ownerDocument.createElement("div"), this.#t.className = "af-viewer", this.#e.append(this.#t);
	}
	get selected() {
		return this.getAttribute("selected");
	}
	set selected(e) {
		e === null ? this.removeAttribute("selected") : this.setAttribute("selected", e);
	}
	connectedCallback() {
		let e = this.ownerDocument.defaultView;
		e && !this.#c && (this.#c = e.matchMedia?.("(prefers-color-scheme: dark)") ?? null, this.#c?.addEventListener("change", this.#u)), this.#r || this.#m();
	}
	disconnectedCallback() {
		this.#i += 1, this.#r?.destroy(), this.#r = null, this.#c?.removeEventListener("change", this.#u), this.#c = null;
	}
	attributeChangedCallback(e, t, n) {
		t === n && e !== "selected" || !this.isConnected || (e === "src" ? this.#m() : e === "theme" ? this.#u() : e === "selected" ? this.#a || this.#l("selected") : e in V && this.#l(e));
	}
	#l(e) {
		this.#o.add(e), this.#o.size > 1 || queueMicrotask(() => {
			let e = this.#d(), t = Object.fromEntries([...this.#o].map((t) => [V[t], e[V[t]]]));
			this.#o.clear(), this.#r?.update(t);
		});
	}
	#u = () => {
		for (let e of this.#s) e();
	};
	#d() {
		return {
			elementId: this.id || "case",
			prefix: this.#n,
			language: this.getAttribute("lang"),
			view: this.getAttribute("view"),
			show: this.hasAttribute("show") ? m(this.getAttribute("show")) : null,
			highlight: m(this.getAttribute("highlight")),
			selected: this.getAttribute("selected"),
			outline: di(this.getAttribute("outline")),
			narrowAt: 760,
			headings: !1,
			wheelMoves: !1,
			onSelect: (e) => this.#f(e)
		};
	}
	#f({ node: e, name: t, view: n }) {
		this.#a = !0;
		try {
			this.setAttribute("selected", t);
		} finally {
			this.#a = !1;
		}
		let r = {
			id: e.id,
			identifier: e.identifier,
			name: e.name ?? null,
			kind: e.kind,
			selected: t,
			view: n.module?.id ?? null
		};
		e.sacm && (r.sacm = { ...e.sacm }), this.dispatchEvent(new CustomEvent("af-select", {
			detail: r,
			bubbles: !0,
			composed: !0
		}));
	}
	#p() {
		let e = this.ownerDocument, t = {
			isDark: () => {
				let e = ea(this.getAttribute("theme"));
				return e === null ? this.#c?.matches ?? !1 : e === "dark";
			},
			toggle: () => this.setAttribute("theme", t.isDark() ? "light" : "dark"),
			watch: (e) => (this.#s.add(e), () => this.#s.delete(e))
		};
		return {
			window: e.defaultView ?? window,
			document: e,
			root: this.#e,
			theme: t
		};
	}
	async #m() {
		let e = ++this.#i;
		this.#r?.destroy(), this.#r = null;
		let t = () => this.getAttribute("lang") ?? (this.ownerDocument.documentElement.lang || "en"), n = this.getAttribute("src");
		if (n === null || n.trim() === "") {
			this.#t.replaceChildren();
			return;
		}
		let r = this.ownerDocument;
		try {
			let i = new URL(n, r.baseURI).href, [a, o] = await Promise.all([oa(), sa(i)]);
			if (e !== this.#i) return;
			if (this.#e.adoptedStyleSheets = [a], K(o)) {
				ii(this.#t, o, t());
				return;
			}
			let s = await ca(r, o);
			if (e !== this.#i) return;
			this.#e.adoptedStyleSheets = [a, s], this.#r = B(this.#t, o, this.#p(), this.#d());
		} catch {
			if (e !== this.#i) return;
			ii(this.#t, { refused: "load" }, t());
		}
	}
};
function n(e = customElements) {
	return !e.get("af-diagram") && (e.define(si, G), !0);
}
n();
export { ci as ATTRIBUTES, G as AfDiagram, si as TAG, ea as chosenTheme, n as define, W as fontsOf, U as isFontFile, di as outlinePlace, ui as stacks };