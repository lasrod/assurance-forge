const zt = "af-diagram";
function Ze(e) {
  return e.module ? `[${e.module}]${e.identifier}` : e.identifier;
}
const z = (e) => typeof e == "object" && e !== null && !Array.isArray(e);
function qt(e) {
  let t;
  try {
    t = JSON.parse(e);
  } catch {
    return { refused: "format" };
  }
  return !z(t) || t.format !== zt ? { refused: "format" } : typeof t.version != "number" ? { refused: "format" } : t.version !== 1 ? { refused: "version", version: t.version } : !z(t.drawing) || !Array.isArray(t.nodes) || !Array.isArray(t.outline) ? { refused: "format" } : t;
}
function Xt(e) {
  return "refused" in e;
}
function _t(e) {
  return z(e) && z(e.drawing) && Array.isArray(e.nodes) && Array.isArray(e.outline) && typeof e.title == "string";
}
function Kt(e) {
  const t = Array.isArray(e.modules) ? e.modules.filter(_t) : [];
  return [{ title: e.title, module: e.module, architecture: e.architecture, drawing: e.drawing, nodes: e.nodes, outline: e.outline, edges: e.edges }, ...t];
}
function Jt(e) {
  return Array.isArray(e.glossary) ? e.glossary.filter((t) => z(t) && typeof t.value == "string") : [];
}
const Yt = /* @__PURE__ */ new Set(["goal", "strategy", "solution", "context", "assumption", "justification", "moduleReference", "contractReference", "choice", "neutral", "module", "contract"]);
function Zt(e) {
  if (!z(e) || typeof e.name != "string" || !z(e.value)) return null;
  const { type: t, value: n } = e.value;
  return t === "text" && typeof n == "string" ? { name: e.name, value: { type: t, value: n } } : t === "count" && typeof n == "number" && Number.isFinite(n) ? { name: e.name, value: { type: t, value: n } } : null;
}
function Qt(e) {
  return !z(e) || typeof e.id != "string" ? null : {
    id: e.id,
    ...typeof e.identifier == "string" ? { identifier: e.identifier } : {},
    ...typeof e.kind == "string" && Yt.has(e.kind) ? { kind: e.kind } : {}
  };
}
function en(e) {
  return Array.isArray(e.problems) ? e.problems.map((t) => !z(t) || typeof t.code != "string" || t.severity !== "error" && t.severity !== "warning" || !Array.isArray(t.arguments) || !Array.isArray(t.elements) ? null : {
    code: t.code,
    severity: t.severity,
    ...typeof t.requirement == "string" ? { requirement: t.requirement } : {},
    arguments: t.arguments.map(Zt).filter((n) => n !== null),
    elements: t.elements.map(Qt).filter((n) => n !== null)
  }) : [];
}
function tn(e) {
  return Array.isArray(e.findings) ? e.findings.map(
    (t) => z(t) && typeof t.id == "string" && typeof t.problem == "string" && Array.isArray(t.guidelines) ? t : null
  ) : [];
}
function nn(e, t, n) {
  const a = (l, h) => Array.isArray(l) ? l.map((f) => Number.isInteger(f) ? h[f] : null).filter((f) => f != null) : [], r = { problems: a(e.problems, t), findings: a(e.findings, n) }, s = r.problems.some((l) => l.severity === "error") ? "error" : r.problems.length > 0 || r.findings.length > 0 ? "warning" : null;
  return { ...r, worst: s };
}
function Nt(e) {
  return e.name?.trim() || e.value;
}
function an(e, t = []) {
  const n = t.filter((s) => Number.isInteger(s.start) && Number.isInteger(s.end) && s.start >= 0 && s.end > s.start && s.end <= e.length).sort((s, l) => s.start - l.start), a = [];
  let r = 0;
  for (const s of n)
    s.start < r || (s.start > r && a.push(e.slice(r, s.start)), a.push({ use: s, text: e.slice(s.start, s.end) }), r = s.end);
  return r < e.length && a.push(e.slice(r)), a;
}
function rn(e) {
  const t = /* @__PURE__ */ new Set(), n = [];
  for (const a of e)
    for (const r of a.nodes)
      t.has(r.id) || (t.add(r.id), n.push(r));
  return n;
}
function Qe(e, t) {
  if (t === "") return -1;
  const n = e.map((r, s) => ({ node: r, index: s })).filter(({ node: r }) => r.identifier.trim() === t);
  if (n.length === 1) return n[0].index;
  const a = n.filter(({ node: r }) => !r.away);
  return a.length === 1 ? a[0].index : -1;
}
function on(e, t) {
  const n = t[0]?.nodes ?? [], a = t.length > 1 ? rn(t) : n, r = (l) => {
    const h = l.startsWith("#") ? l.slice(1) : l, f = `${e}.`;
    if (!h.startsWith(f)) return null;
    let c;
    try {
      c = decodeURIComponent(h.slice(f.length));
    } catch {
      return { missing: h.slice(f.length) };
    }
    const u = Qe(a, c);
    if (u >= 0) return a[u].id;
    const I = Qe(n, c);
    return I >= 0 ? n[I].id : a.find((w) => w.id === c)?.id ?? { missing: c };
  };
  return { read: r, write: (l) => {
    const h = a.find((f) => f.id === l);
    if (!h) return null;
    for (const f of [h.identifier.trim(), l]) {
      if (f === "") continue;
      const c = `#${e}.${encodeURIComponent(f)}`;
      if (r(c) === l) return c;
    }
    return null;
  } };
}
function ve(e, t) {
  const n = t.trim();
  if (n === "") return -1;
  const a = Qe(e, n);
  if (a >= 0) return a;
  const r = e.findIndex((s) => s.module !== void 0 && Ze(s) === n);
  return r >= 0 ? r : e.findIndex((s) => s.id === n);
}
function sn(e, t) {
  const n = e[t], a = n.identifier.trim();
  return a !== "" && ve(e, a) === t ? a : n.id;
}
function kt(e) {
  return (e ?? "").split(/[\s,]+/).filter(Boolean);
}
function ln(e, t) {
  if (t === null) return e.map(() => !0);
  const n = e.map(() => !1);
  for (const a of t) {
    const r = ve(e, a);
    r >= 0 && (n[r] = !0);
  }
  return n;
}
function cn(e, t, n, a) {
  if (!Array.isArray(e) || e.length !== t) return Array.from({ length: t }, () => !0);
  const r = new Map(n.map((h, f) => [h.id, a[f]])), s = e.map((h) => !h.toRelationship && r.get(h.from) === !0 && r.get(h.to) === !0), l = /* @__PURE__ */ new Map();
  e.forEach((h, f) => {
    l.has(h.relationship) || l.set(h.relationship, f);
  });
  for (let h = !0; h; )
    h = !1, e.forEach((f, c) => {
      if (s[c] || !f.toRelationship) return;
      const u = l.get(f.to);
      r.get(f.from) === !0 && u !== void 0 && s[u] && (s[c] = !0, h = !0);
    });
  return s;
}
function dn(e, t) {
  if (t.every(Boolean)) return [...e];
  const n = [], a = [];
  for (const r of e)
    if (t[r.node]) {
      for (; a.length > 0 && a[a.length - 1] >= r.level; ) a.pop();
      n.push({ ...r, level: a.length + 1 }), a.push(r.level);
    }
  return n;
}
const un = {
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
  "AF-REG-003": "The resource “{name}” is cited by nothing.",
  "AF-REG-003-id": "A resource ({a}) is cited by nothing.",
  "AF-REG-004": "{a} has no evidence and no argument under it, and is not marked undeveloped or to be supported by contract.",
  "AF-GLOS-001": "{count} terms have the text “{text}”, so where it is used it could mean any of them.",
  "AF-GLOS-002": "The term “{text}” has no definition.",
  "AF-GLOS-003": "{a} uses “{text}”, which the glossary does not define.",
  "check-explicit-strategy": "{a} is supported directly by a sub-claim, with no strategy saying how: a candidate for AR.2.",
  "check-evidence-trace": "{a} has no evidence below it and is not marked undeveloped or to be supported by contract: a candidate for EV.1.",
  "check-evidence-citation-precision": "{a} cites an artifact without a section, table, figure or test identifier: a candidate for EV.4.",
  "check-evidence-control-attributes": "{a} gives no owner, version, status, date or location: a candidate for EV.7.",
  "check-evidence-state-fixed": "{a} cites content that may change, with no fixed version: a candidate for EV.8.",
  "check-evidence-state-fixed-branch": "{a} cites a location on the branch “{branch}”, which moves: a candidate for EV.8. Pin it to a tag or a commit.",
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
}, fn = {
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
  "AF-REG-003": "リソース「{name}」はどこからも引用されていません。",
  "AF-REG-003-id": "リソース（{a}）はどこからも引用されていません。",
  "AF-REG-004": "{a} には証拠もその下の論証もなく、未展開の印も契約による支持予定の印もありません。",
  "AF-GLOS-001": "{count} 個の用語が「{text}」という語を持つため、使われた箇所でどれを指すか決まりません。",
  "AF-GLOS-002": "用語「{text}」に定義がありません。",
  "AF-GLOS-003": "{a} が使う「{text}」は用語集で定義されていません。",
  "check-explicit-strategy": "{a} は戦略を介さずに下位の主張で直接支持されています（AR.2 の候補）。",
  "check-evidence-trace": "{a} の下に証拠がなく、未展開の印も契約による支持予定の印もありません（EV.1 の候補）。",
  "check-evidence-citation-precision": "{a} は節・表・図・試験 ID を示さずに成果物を引用しています（EV.4 の候補）。",
  "check-evidence-control-attributes": "{a} には所有者・版・状態・日付・場所のいずれもありません（EV.7 の候補）。",
  "check-evidence-state-fixed": "{a} は変わりうる内容を、固定した版なしに引用しています（EV.8 の候補）。",
  "check-evidence-state-fixed-branch": "{a} はブランチ「{branch}」上の場所を引用しており、その内容は動きます（EV.8 の候補）。タグかコミットに固定してください。",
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
}, hn = {
  en: "libSACM reported a finding about the file.",
  ja: "libSACM がファイルについて指摘しました。"
}, et = {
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
}, tt = { en: ", ", ja: "、" }, mn = { en: "with no name", ja: "（名前なし）" }, pn = {
  en: { identifier: "ID", name: "name", statement: "description" },
  ja: { identifier: "ID", name: "名前", statement: "説明" }
}, gn = {
  en: { identifier: "identifier", version: "version", intent: "intent", applicability: "applicability", consequences: "consequences" },
  ja: { identifier: "識別子", version: "バージョン", intent: "意図", applicability: "適用可能性", consequences: "結果" }
};
function An(e, t) {
  return e.split(" ").filter(Boolean).map((n) => pn[t][n] ?? n).join(tt[t]);
}
const wn = /* @__PURE__ */ new Set(["error", "message", "reason", "detail", "label"]);
function Re(e, t) {
  return e.identifier === null ? e.id : e.kind ? `${et[t][e.kind]} ${e.identifier}` : e.identifier;
}
function bn(e, t) {
  const n = t === "ja" ? fn : un, [a, r, s] = e.elements, l = (u) => e.arguments.find((I) => I.name === u)?.value.value, h = l("end"), f = Sn(e, h !== void 0), c = n[f];
  if (c !== void 0) {
    const u = {
      a: a ? Re(a, t) : "",
      b: r ? Re(r, t) : "",
      // The lower end of a line part of its own confidence argument (AF-GSN-035).
      c: s ? Re(s, t) : "",
      kindA: et[t][a?.kind ?? "neutral"],
      kindB: et[t][r?.kind ?? "neutral"],
      all: e.elements.map((w) => Re(w, t)).join(tt[t]),
      identifier: a?.identifier ?? a?.id ?? "",
      end: h === void 0 ? "" : String(h),
      text: String(l("text") ?? ""),
      name: String(l("name") ?? ""),
      count: String(e.elements.length),
      // What libSACM's validation lists at most, in bytes, as MiB (SACM-SEC-004).
      limit: `${Math.round(Number(l("max") ?? 0) / 1048576)} MiB`,
      // A review finding (FI10): its id and its problem's first line.
      finding: String(l("finding") ?? ""),
      problem: String(l("problem") ?? ""),
      // The agent that filed it, if one did (FI5).
      // One with no name, which the core stamps blank (#965), as one.
      client: String(l("client") ?? "").trim() === "" ? mn[t] : String(l("client")),
      // An away element's own texts that differ (AF-GSN-015).
      differs: An(String(l("differs") ?? ""), t),
      // The module that does not publish what an away element cites (AF-GSN-016).
      module: String(l("module") ?? ""),
      // The contract module whose top away goal cites a supported goal (AF-GSN-026).
      contract: String(l("contract") ?? ""),
      // A pattern's token, and the tokens a concrete node uses (AF-GSN-027 to 029).
      token: String(l("token") ?? ""),
      // The branch a location of a piece of evidence is on (EV.8, #998).
      branch: String(l("branch") ?? ""),
      tokens: String(l("tokens") ?? "").split(" {").map((w, k) => k === 0 ? w : `{${w}`).join(tt[t]),
      // What the pattern lacks (AF-GSN-031, AF-GSN-032).
      topic: gn[t][String(l("topic") ?? "")] ?? String(l("topic") ?? "")
    }, I = c.replace(/\{(\w+)\}/g, (w, k) => u[k] ?? `{${k}}`);
    return e.code.startsWith("SACM-") && e.code !== "SACM-SEC-004" ? Gt(I, e) : I;
  }
  return Gt(hn[t], e);
}
function Sn(e, t) {
  const n = e.elements.length > 1;
  return (e.code === "AF-GSN-001" || e.code === "AF-GSN-025") && !n ? `${e.code}-self` : e.code === "AF-GSN-007" && n ? "AF-GSN-007-many" : e.code === "AF-GSN-027" && n ? "AF-GSN-027-many" : e.code === "AF-GSN-033" && e.arguments.some((a) => a.name === "tokens" && String(a.value.value).includes(" {")) ? "AF-GSN-033-many" : e.code === "AF-GSN-030" ? e.elements.length === 0 ? "AF-GSN-030-none" : n ? "AF-GSN-030-many" : e.code : e.code === "AF-GSN-034" && e.arguments.some((a) => a.name === "line") ? n ? "AF-GSN-034-line" : "AF-GSN-034-challenge" : e.code === "AF-VIEW-009" && t ? "AF-VIEW-009-end" : e.code === "AF-REG-003" && !e.arguments.some((a) => a.name === "name") ? "AF-REG-003-id" : e.code === "check-evidence-state-fixed" && e.arguments.some((a) => a.name === "branch") ? "check-evidence-state-fixed-branch" : (e.code === "AF-REVIEW-101" || e.code === "AF-REVIEW-102") && e.arguments.some((a) => a.name === "client") ? `${e.code}-agent` : e.code;
}
function Gt(e, t) {
  const n = t.arguments.filter((a) => !wn.has(a.name)).filter((a) => a.value.type === "count" || a.value.value.length <= 80).map((a) => `${a.name}: ${String(a.value.value)}`);
  return n.length > 0 ? `${e} (${n.join(", ")})` : e;
}
const yn = "http://www.w3.org/2000/svg", vn = "http://www.w3.org/XML/1998/namespace", Fn = /* @__PURE__ */ new Set(["svg", "g", "title", "desc", "rect", "circle", "ellipse", "line", "polyline", "polygon", "path", "text", "tspan"]);
function En(e) {
  const t = e.toLowerCase();
  return t.startsWith("on") || t === "style" || t === "href" || t === "xmlns" ? !1 : t.includes(":") ? t === "xml:lang" || t === "xml:space" : /^[a-z][a-z0-9-]*$/.test(t);
}
function Nn(e) {
  return Fn.has(e);
}
const kn = /* @__PURE__ */ new Set(["aria-labelledby", "aria-describedby"]);
function Vt(e, t, n) {
  if (!Nn(t.name)) return null;
  const a = e.createElementNS(yn, t.name);
  for (const [r, s] of Object.entries(t.attributes))
    En(r) && (r === "id" ? a.setAttribute("id", n + s) : kn.has(r) ? a.setAttribute(r, s.split(/\s+/).filter(Boolean).map((l) => n + l).join(" ")) : r.startsWith("xml:") ? a.setAttributeNS(vn, r, s) : a.setAttribute(r, s));
  for (const r of t.children)
    if (typeof r == "string") a.append(e.createTextNode(r));
    else {
      const s = Vt(e, r, n);
      s && a.append(s);
    }
  return a;
}
const Gn = /* @__PURE__ */ new Set(["https:", "http:", "mailto:"]);
function xn(e) {
  if (e === "" || /[\u0000-\u0020\u007f-\u009f\u00a0\u1680\u2000-\u200f\u2028-\u202f\u205f-\u206f\u3000\ufeff\\]/.test(e)) return null;
  let t;
  try {
    t = new URL(e);
  } catch {
    return null;
  }
  return !Gn.has(t.protocol) || !e.startsWith(t.protocol) ? null : t.protocol === "mailto:" ? t.pathname !== "" ? t.href : null : !e.startsWith(`${t.protocol}//`) || t.hostname === "" || t.username !== "" || t.password !== "" ? null : t.href;
}
function In(e, t) {
  const n = xn(t);
  if (n === null) {
    const r = e.createElement("span");
    return r.className = "afv-location afv-reader-text", r.textContent = t, r;
  }
  const a = e.createElement("a");
  return a.className = "afv-location afv-reader-text", a.href = n, a.rel = "noopener noreferrer", n.startsWith("mailto:") || (a.target = "_blank"), a.textContent = t, a;
}
function fe(e, t) {
  return !e[t].reference && t + 1 < e.length && e[t + 1].level > e[t].level;
}
function Oe(e, t) {
  for (let n = t - 1; n >= 0; n--) if (e[n].level < e[t].level) return n;
  return null;
}
function at(e, t) {
  const n = [];
  let a = 1 / 0;
  return e.forEach((r, s) => {
    r.level > a || (a = 1 / 0, n.push(s), t.has(s) && fe(e, s) && (a = r.level));
  }), n;
}
function Rt(e, t, n) {
  let a = null;
  for (let r = Oe(e, n); r !== null; r = Oe(e, r))
    t.has(r) && (a ??= new Set(t), a.delete(r));
  return a ?? t;
}
function Cn(e, t) {
  const n = Oe(e, t), a = e[t].level;
  let r = 0, s = 0;
  for (let l = n === null ? 0 : n + 1; l < e.length && !(n !== null && e[l].level <= e[n].level); l++)
    e[l].level === a && (s += 1, l <= t && (r += 1));
  return { position: r, size: s };
}
function Mn(e) {
  return ["ArrowDown", "ArrowUp", "ArrowRight", "ArrowLeft", "Home", "End"].includes(e);
}
function $n(e, t, n, a) {
  const r = Rt(e, t, n), s = at(e, r), l = s.indexOf(n);
  switch (a) {
    case "ArrowDown":
      return { at: s[Math.min(l + 1, s.length - 1)] ?? n, folded: r };
    case "ArrowUp":
      return { at: s[Math.max(l - 1, 0)] ?? n, folded: r };
    case "Home":
      return { at: s[0] ?? n, folded: r };
    case "End":
      return { at: s[s.length - 1] ?? n, folded: r };
    case "ArrowRight": {
      if (!fe(e, n)) return { at: n, folded: r };
      if (r.has(n)) {
        const h = new Set(r);
        return h.delete(n), { at: n, folded: h };
      }
      return { at: n + 1, folded: r };
    }
    case "ArrowLeft":
      return fe(e, n) && !r.has(n) ? { at: n, folded: new Set(r).add(n) } : { at: Oe(e, n) ?? n, folded: r };
  }
}
function Vn(e, t, n) {
  const a = e.findIndex((r) => r.node === n && !r.reference);
  return a < 0 ? null : { row: a, folded: Rt(e, t, a) };
}
function Rn(e, t, n, a) {
  if (!fe(e, n)) return { at: a, folded: t };
  const r = new Set(t);
  return r.has(n) ? r.delete(n) : r.add(n), { at: a >= 0 && !at(e, r).includes(a) ? n : a, folded: r };
}
const Wn = 0.05, Tn = 4, We = 1.25, Te = 0.2;
function Ke(e, t, n = 16) {
  const [a, r, s, l] = e, h = { width: Math.max(1, t.width - 2 * n), height: Math.max(1, t.height - 2 * n) }, f = Math.min(h.width / Math.max(1, s), h.height / Math.max(1, l), 1);
  return {
    x: a + s / 2 - t.width / 2 / f,
    y: r + l / 2 - t.height / 2 / f,
    scale: f
  };
}
function ye(e, t, n) {
  const a = Math.min(Tn, Math.max(Math.min(Wn, e.scale), e.scale * t)), r = e.x + n.x / e.scale, s = e.y + n.y / e.scale;
  return { x: r - n.x / a, y: s - n.y / a, scale: a };
}
function Le(e, t, n) {
  return { ...e, x: e.x - t / e.scale, y: e.y - n / e.scale };
}
function xt(e, t, n, a = 24) {
  const [r, s, l, h] = t, f = a / e.scale, c = n.width / e.scale, u = n.height / e.scale, I = (w, k, S, y) => k + 2 * f > y ? w + k / 2 - y / 2 : w - f < S ? w - f : w + k + f > S + y ? w + k + f - y : S;
  return { ...e, x: I(r, l, e.x, c), y: I(s, h, e.y, u) };
}
const Ln = (e) => Math.round(e * 100) / 100;
function Dn(e, t) {
  return [e.x, e.y, t.width / e.scale, t.height / e.scale].map(Ln).join(" ");
}
const On = {
  toolbar: "Diagram controls",
  zoomIn: "Zoom in",
  zoomOut: "Zoom out",
  fit: "Fit to view",
  panLeft: "Pan left",
  panRight: "Pan right",
  panUp: "Pan up",
  panDown: "Pan down",
  navigator: "Argument Navigator",
  drawing: "Diagram {title}",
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
  refusedLoad: "The diagram could not be loaded."
}, Wt = {
  toolbar: "ダイアグラムの操作",
  zoomIn: "拡大",
  zoomOut: "縮小",
  fit: "全体を表示",
  panLeft: "左へ移動",
  panRight: "右へ移動",
  panUp: "上へ移動",
  panDown: "下へ移動",
  navigator: "論証ナビゲーター",
  drawing: "ダイアグラム {title}",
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
  refusedLoad: "ダイアグラムを読み込めませんでした。"
};
function Tt(e) {
  return Lt(e) === "ja" ? Wt : On;
}
function Lt(e) {
  return e.toLowerCase().split("-")[0] === "ja" ? "ja" : "en";
}
function J(e, t) {
  return e.replace(/\{(\w+)\}/g, (n, a) => a in t ? String(t[a]) : n);
}
function nt(e, t) {
  const n = e[t.kind] ?? e.neutral;
  return t.away ? J(e.away, { kind: e === Wt ? n : n.toLowerCase() }) : n;
}
function jn(e, t, n = null) {
  const a = [
    t.defeated ? e.defeated : null,
    t.undeveloped ? e.undeveloped : null,
    t.supportedByContract ? e.supportedByContract : null,
    t.uninstantiated ? e.uninstantiated : null,
    n === "error" ? e.error : n === "warning" ? e.warning : null
  ].filter(Boolean), r = nt(e, t);
  return a.length > 0 ? `${r} (${a.join(", ")})` : r;
}
function Pn(e) {
  if (e.label !== void 0) return e.label;
  const n = (e.name && e.name.trim() !== "" && e.name.trim() !== e.identifier.trim() ? e.name : null) || e.statement || "";
  return n.trim() === e.identifier.trim() ? "" : n;
}
const K = "http://www.w3.org/2000/svg", Bn = 4, Hn = 300, Un = 300;
function m(e, t, n, a) {
  const r = e.createElement(t);
  return n && (r.className = n), a !== void 0 && (r.textContent = a), r;
}
function _(e, t, n, a) {
  const r = m(e, "button", `afv-button ${a}`, n);
  return r.type = "button", r.setAttribute("aria-label", t), r.title = t, r;
}
function it(e, t, n) {
  const a = Tt(n), r = t.refused === "version" ? J(a.refusedVersion, { version: t.version }) : t.refused === "load" ? a.refusedLoad : a.refusedFormat;
  e.replaceChildren(m(e.ownerDocument, "p", "afv-refused", r));
}
function zn(e, t) {
  const n = t.documentElement, a = e.matchMedia?.("(prefers-color-scheme: dark)"), r = /* @__PURE__ */ new Set(), s = () => n.dataset.theme ? n.dataset.theme === "dark" : a?.matches ?? !1;
  return {
    isDark: s,
    toggle: () => {
      n.dataset.theme = s() ? "light" : "dark";
      for (const l of r) l();
    },
    watch: (l) => (r.add(l), a?.addEventListener("change", l), () => {
      r.delete(l), a?.removeEventListener("change", l);
    })
  };
}
function qn(e, t) {
  return { window: e, document: t, root: t, theme: zn(e, t) };
}
function It(e, t) {
  if (t === null || t.trim() === "") return -1;
  const n = t.trim(), a = (s) => s.module !== void 0 && (s.module.identifier === n || s.module.id === n), r = e.findIndex((s) => a(s) && s.architecture !== !0);
  return r >= 0 ? r : e.findIndex(a);
}
function Xn(e, t, n = !1) {
  return e.findIndex((a) => a.module?.id === t && a.architecture === !0 === n);
}
function _n(e, t) {
  const n = e.map((r, s) => ({ view: r, index: s })).filter(({ view: r }) => r.nodes.some((s) => s.id === t));
  return (n.find(({ view: r }) => r.module && r.nodes.some((s) => s.id === t && s.opens?.select !== t)) ?? n.find(({ view: r }) => r.module) ?? n[0])?.index ?? -1;
}
function Kn(e, t, n) {
  const a = e.bottom + 6;
  if (a + t <= n - 8) return a;
  const r = e.top - t - 6;
  return r >= 8 ? r : Math.max(8, Math.min(a, n - 8 - t));
}
function Jn(e, t, n = qn(window, document), a = {}) {
  const r = Kt(t), s = a.elementId === void 0 ? e.id || "case" : a.elementId;
  let l = {
    elementId: s,
    prefix: `${s ?? "case"}-`,
    language: null,
    view: null,
    show: null,
    highlight: [],
    selected: null,
    outline: "beside",
    narrowAt: null,
    headings: !0,
    wheelPans: !0,
    onSelect: null,
    ...a
  };
  const h = { navigatorHidden: null, glossaryHidden: !1, view: null, fitted: !0, selected: null };
  let f = { teardown: () => {
  }, select: () => {
  }, clear: () => {
  } }, c = 0, u = !1, I = null;
  const w = (y, E) => {
    if (u) {
      I = [y, E];
      return;
    }
    f.teardown(), y !== c && (h.view = null, h.selected = null), c = y, u = !0;
    try {
      f = Yn(e, t, r, y, E, h, n, w, l);
    } finally {
      u = !1;
    }
    const D = I;
    I = null, D && w(...D);
  }, k = It(r, l.view);
  w(k >= 0 ? k : 0, { select: null, focus: null, follow: !0 });
  const S = (y, E) => Array.isArray(y) && Array.isArray(E) ? y.join(" ") === E.join(" ") : y === E;
  return {
    update(y) {
      const E = l;
      l = { ...l, ...y };
      const D = (B) => B in y && !S(E[B], l[B]);
      if (D("view")) {
        const B = It(r, l.view);
        w(B >= 0 ? B : 0, { select: null, focus: null, follow: !1 });
        return;
      }
      if (D("outline") && (h.navigatorHidden = null), ["language", "show", "highlight", "outline", "narrowAt", "headings", "wheelPans", "elementId", "prefix"].some(D) && w(c, { select: h.selected, focus: null, follow: !1, keepView: !0 }), "selected" in y)
        if (l.selected === null)
          h.selected !== null && f.clear();
        else {
          const { nodes: B } = r[c], re = ve(B, l.selected);
          re >= 0 && B[re].id !== h.selected && f.select(l.selected);
        }
    },
    destroy: () => f.teardown()
  };
}
function Yn(e, t, n, a, r, s, l, h, f) {
  const { document: c } = l, u = Tt(f.language ?? t.language), { elementId: I, prefix: w } = f, k = n[a], S = k.nodes, y = ln(S, f.show), E = dn(k.outline, y), D = Jt(t), rt = en(t), B = tn(t), re = S.map((i) => nn(i, rt, B)), Dt = Lt(f.language ?? t.language), q = I === null ? null : on(I, n), Ot = (i) => q?.write(S[i].id) ?? null, ot = (i, o, d) => m(c, f.headings ? i === 1 ? "h1" : "h2" : "p", o, d), je = (i, o = !1) => Xn(n, i, o), he = [], b = (i, o, d, p) => {
    i.addEventListener(o, d, p), he.push(() => i.removeEventListener(o, d, p));
  }, Fe = m(c, "header", "afv-bar");
  Fe.setAttribute("part", "toolbar");
  const st = ot(1, "afv-title", k.title), me = m(c, "div", "afv-tools");
  me.setAttribute("role", "group"), me.setAttribute("aria-label", u.toolbar);
  const oe = _(c, u.navigator, u.navigator, "afv-navigator-toggle"), lt = _(c, u.zoomOut, "−", "afv-zoom-out"), ct = _(c, u.zoomIn, "+", "afv-zoom-in"), dt = _(c, u.fit, u.fit, "afv-fit"), ut = m(c, "output", "afv-zoom-level"), ft = [
    [u.panLeft, "←", "afv-pan-left", 1, 0],
    [u.panUp, "↑", "afv-pan-up", 0, 1],
    [u.panDown, "↓", "afv-pan-down", 0, -1],
    [u.panRight, "→", "afv-pan-right", -1, 0]
  ].map(([i, o, d, p, g]) => ({ made: _(c, i, o, d), dx: p, dy: g })), Pe = _(c, u.dark, u.dark, "afv-dark"), ie = D.length > 0 ? _(c, u.glossary, u.glossary, "afv-glossary-toggle") : null;
  me.append(oe, ...ie ? [ie] : [], lt, ct, dt, ut, ...ft.map((i) => i.made), Pe);
  let Y = null;
  if (n.length > 1) {
    const i = m(c, "label", "afv-view");
    Y = m(c, "select", "afv-view-picker"), Y.id = `${w}view`, i.htmlFor = Y.id, i.append(m(c, "span", "afv-view-label", u.view), Y), n.forEach((o, d) => {
      const p = m(c, "option", "", o.title);
      p.value = String(d), p.selected = d === a, Y.append(p);
    }), Fe.append(st, i, me);
  } else Fe.append(st, me);
  const pe = m(c, "div", "afv-body"), M = m(c, "nav", "afv-navigator");
  M.id = `${w}navigator`, M.setAttribute("part", "outline");
  const Ee = ot(2, "afv-navigator-title", u.navigator);
  Ee.id = `${w}navigator-title`, M.setAttribute("aria-labelledby", Ee.id), oe.setAttribute("aria-controls", M.id), oe.setAttribute("aria-pressed", "true");
  const X = m(c, "ul", "afv-tree");
  X.setAttribute("role", "tree"), X.setAttribute("aria-labelledby", Ee.id), M.append(Ee, X);
  const v = m(c, "div", "afv-stage");
  v.setAttribute("part", "diagram"), v.tabIndex = 0, v.setAttribute("role", "region"), v.setAttribute("aria-label", J(u.drawing, { title: k.title }));
  const H = m(c, "aside", "afv-details");
  H.id = `${w}details`, H.setAttribute("part", "details"), H.setAttribute("aria-label", u.details), H.setAttribute("aria-live", "polite"), H.hidden = !0;
  const se = m(c, "p", "afv-status");
  se.setAttribute("role", "status");
  const Be = m(c, "p", "afv-hidden-text", u.hint);
  Be.id = `${w}hint`, X.setAttribute("aria-describedby", Be.id);
  const He = m(c, "p", "afv-hidden-text", u.panHint);
  He.id = `${w}pan-hint`, v.setAttribute("aria-describedby", He.id);
  const $ = D.length > 0 ? m(c, "section", "afv-glossary") : null;
  $?.setAttribute("part", "glossary");
  const V = m(c, "div", "afv-tip");
  V.id = `${w}tip`, V.setAttribute("aria-live", "polite"), V.hidden = !0, pe.append(v, H, M, ...$ ? [$] : []), pe.classList.toggle("afv-has-glossary", $ !== null), e.replaceChildren(Fe, pe, se, Be, He, V);
  const O = Vt(c, k.drawing, w);
  if (!O)
    return it(e, { refused: "format" }, f.language ?? t.language), { teardown: () => {
    }, select: () => {
    }, clear: () => {
    } };
  const Ne = (k.drawing.attributes.viewBox ?? "0 0 1 1").split(/\s+/).map(Number);
  O.setAttribute("width", "100%"), O.setAttribute("height", "100%"), O.setAttribute("preserveAspectRatio", "xMinYMin meet"), v.append(O);
  const ge = c.createElementNS(K, "g");
  ge.setAttribute("class", "afv-marks"), ge.setAttribute("aria-hidden", "true");
  const jt = new Set(f.highlight.map((i) => ve(S, i)).filter((i) => i >= 0 && y[i]));
  for (const i of jt) {
    const o = c.createElementNS(K, "rect");
    o.setAttribute("class", "afv-highlight");
    const [d, p, g, A] = S[i].bounds;
    o.setAttribute("x", String(d - 6)), o.setAttribute("y", String(p - 6)), o.setAttribute("width", String(g + 12)), o.setAttribute("height", String(A + 12)), ge.append(o);
  }
  const ke = c.createElementNS(K, "g");
  ke.setAttribute("class", "afv-problem-marks"), ke.setAttribute("aria-hidden", "true"), S.forEach((i, o) => {
    const { worst: d } = re[o];
    !d || !y[o] || !Array.isArray(i.mark) || ke.append(Zn(c, i.mark, d));
  }), O.append(ke);
  const Ge = c.createElementNS(K, "rect");
  Ge.setAttribute("class", "afv-selection afv-hide");
  const xe = c.createElementNS(K, "rect");
  xe.setAttribute("class", "afv-ring afv-hide"), ge.append(Ge, xe), O.append(ge);
  const le = c.createElementNS(K, "g");
  le.setAttribute("class", "afv-hits"), le.setAttribute("aria-hidden", "true");
  const ht = (i, o, d) => {
    const p = c.createElementNS(K, "rect");
    p.setAttribute("class", `afv-hit ${o}`);
    const [g, A, F, C] = i;
    p.setAttribute("x", String(g)), p.setAttribute("y", String(A)), p.setAttribute("width", String(Math.max(0, F))), p.setAttribute("height", String(Math.max(0, C))), Object.assign(p.dataset, d), le.append(p);
  };
  S.forEach((i, o) => {
    if (y[o]) {
      if (i.opens && je(i.opens.package, i.opens.architecture) >= 0)
        for (const d of i.opens.areas ?? []) ht(d, "afv-hit-open", { open: String(o) });
      (i.terms ?? []).forEach((d, p) => {
        D[d.term] && ht(d.area, "afv-hit-term", { termOf: String(o), use: String(p) });
      });
    }
  }), O.append(le);
  let G = { x: 0, y: 0, scale: 1 }, x = { width: 1, height: 1 }, ce = !0, R = E.length > 0 ? 0 : -1, Z = /* @__PURE__ */ new Set(), Ue = !1, Ae = null;
  const Pt = S.map((i) => O.querySelector(`[id="${CSS.escape(w + i.element)}"]`));
  S.forEach((i, o) => {
    const d = Pt[o];
    d && (d.dataset.node = String(o), y[o] || d.classList.add("afv-hide"));
  });
  const ze = O.querySelector(".af-edges")?.children ?? null;
  if (ze && !y.every(Boolean)) {
    const i = cn(k.edges, ze.length, S, y);
    [...ze].forEach((o, d) => {
      i[d] || o.classList.add("afv-hide");
    });
  }
  const Q = E.map((i, o) => {
    const d = S[i.node], p = m(c, "li", i.reference ? "afv-row afv-reference" : "afv-row");
    p.setAttribute("role", "treeitem"), p.tabIndex = -1, p.dataset.row = String(o), p.dataset.node = String(i.node);
    const g = Cn(E, o);
    p.setAttribute("aria-level", String(i.level)), p.setAttribute("aria-posinset", String(g.position)), p.setAttribute("aria-setsize", String(g.size)), p.setAttribute("aria-selected", "false"), p.style.setProperty("--afv-level", String(i.level));
    const A = m(c, "span", "afv-row-toggle");
    A.setAttribute("aria-hidden", "true");
    const F = Pn(d), C = m(c, "span", "afv-row-label afv-case-text");
    if (F && (C.title = F), C.append(m(c, "span", "afv-hidden-text", `${jn(u, d, re[i.node].worst)} `)), i.reference) {
      const P = m(c, "span", "", "↪ ");
      P.setAttribute("aria-hidden", "true"), C.append(P, F, m(c, "span", "afv-hidden-text", ` (${u.reference})`));
    } else C.append(F);
    return p.append(A, C, m(c, "span", "afv-row-meta af-mono", Ze(d))), p;
  });
  X.append(...Q);
  const Ie = (i, o, d) => {
    if (!o) {
      i.classList.add("afv-hide");
      return;
    }
    const [p, g, A, F] = o;
    i.setAttribute("x", String(p - d)), i.setAttribute("y", String(g - d)), i.setAttribute("width", String(A + 2 * d)), i.setAttribute("height", String(F + 2 * d)), i.classList.remove("afv-hide");
  }, Ce = () => {
    O.setAttribute("viewBox", Dn(G, x)), ut.textContent = J(u.zoomLevel, { percent: Math.round(G.scale * 100) });
  }, j = (i, o = !1) => {
    G = i, ce = o, s.view = G, s.fitted = ce, Ce();
  }, Me = (i) => S[i].bounds, we = () => {
    const i = new Set(at(E, Z));
    Q.forEach((o, d) => {
      o.hidden = !i.has(d), fe(E, d) && o.setAttribute("aria-expanded", String(!Z.has(d))), o.tabIndex = d === R ? 0 : -1;
    }), Ie(xe, Ue && R >= 0 ? Me(E[R].node) : null, 5);
  }, mt = (i) => {
    const o = Q[i];
    if (!o || M.hidden) return;
    const d = M.getBoundingClientRect(), p = o.getBoundingClientRect();
    p.top < d.top ? M.scrollTop -= d.top - p.top + 4 : p.bottom > d.bottom && (M.scrollTop += p.bottom - d.bottom + 4);
  }, ee = (i, o, d, p = "") => {
    i.append(m(c, "dt", "", o), m(c, "dd", p, d));
  }, Bt = (i) => {
    const o = S[i], d = m(c, "div", "afv-details-head"), p = m(c, "h2", "afv-details-title", [nt(u, o), Ze(o)].filter(Boolean).join(" ")), g = _(c, u.close, "×", "afv-close");
    g.addEventListener("click", () => be(!0)), d.append(p, g);
    const A = m(c, "dl", "afv-details-list");
    if (ee(A, u.kind, nt(u, o)), o.identifier && ee(A, u.identifier, o.identifier, "afv-case-text af-mono"), o.name && ee(A, u.name, o.name, "afv-case-text"), o.statement) {
      const T = m(c, "dd", "afv-case-text afv-description");
      for (const L of an(o.statement, o.terms)) {
        const Ft = typeof L == "string" ? void 0 : D[L.use.term];
        if (typeof L == "string" || !Ft) {
          T.append(typeof L == "string" ? L : L.text);
          continue;
        }
        const U = m(c, "button", "afv-term", L.text);
        U.type = "button", U.setAttribute("aria-expanded", "false"), U.setAttribute("aria-controls", V.id), U.addEventListener("click", () => N === U ? ne(!1) : qe(Ft, U, U)), U.addEventListener("keydown", (Et) => {
          Et.key === "Escape" && N === U && (Et.stopPropagation(), ne(!0));
        }), T.append(U);
      }
      A.append(m(c, "dt", "", u.statement), T);
    }
    o.away && ee(A, u.module, o.away.module, "afv-case-text"), o.sacm && (ee(A, u.sacmClass, o.sacm.class, "afv-literal"), o.sacm.declaration && ee(A, u.declaration, o.sacm.declaration, "afv-literal"), ee(A, u.sacmId, o.id, "afv-literal"));
    const F = [
      o.defeated === !0 && u.defeated,
      o.undeveloped && u.undeveloped,
      o.supportedByContract && u.supportedByContract,
      o.uninstantiated && u.uninstantiated,
      o.public && u.public
    ].filter(
      (T) => typeof T == "string"
    );
    F.length > 0 && ee(A, u.marks, F.join(", "));
    const C = (Array.isArray(o.locations) ? o.locations : []).filter((T) => typeof T == "string");
    C.length > 0 && A.append(m(c, "dt", "", u.location));
    for (const T of C) {
      const L = m(c, "dd", "afv-location-value");
      L.append(In(c, T)), A.append(L);
    }
    const P = [d, A], de = re[i];
    de.problems.length > 0 && P.push(Qn(c, u, Dt, de.problems)), de.findings.length > 0 && P.push(ei(c, u, de.findings));
    const ue = o.opens ? je(o.opens.package, o.opens.architecture) : -1;
    if (o.opens && ue >= 0) {
      const T = _(c, J(u.openModule, { module: n[ue].module?.identifier ?? "" }), J(u.openModule, { module: n[ue].module?.identifier ?? "" }), "afv-open-module"), L = o.opens.select ?? null;
      T.addEventListener("click", () => h(ue, { select: L, focus: "tree", follow: !1 })), P.push(T);
    }
    H.replaceChildren(...P), H.hidden = !1;
  }, be = (i) => {
    H.hidden || (ne(!1), H.hidden = !0, i && R >= 0 && Q[R].focus({ preventScroll: !0 }));
  };
  let N = null, Se = !1, $e = 0;
  const te = () => {
    l.window.clearTimeout($e), $e = 0;
  };
  he.push(te);
  const qe = (i, o, d, p = !1) => {
    te(), N && N !== d && N instanceof HTMLElement && N.setAttribute("aria-expanded", "false"), N = d, Se = p;
    const g = Nt(i), F = [m(c, "p", "afv-tip-term afv-reader-text", g)];
    g !== i.value && F.push(m(c, "p", "afv-tip-value afv-reader-text", i.value)), F.push(m(c, "p", i.definition ? "afv-tip-definition afv-reader-text" : "afv-tip-definition afv-tip-none", i.definition ?? u.noDefinition)), V.replaceChildren(...F), V.hidden = !1, d instanceof HTMLElement && d.setAttribute("aria-expanded", "true");
    const C = o.getBoundingClientRect(), P = V.offsetWidth, de = V.offsetHeight, ue = l.window.innerWidth, T = Math.max(8, Math.min(C.left, ue - P - 8)), L = Kn(C, de, l.window.innerHeight);
    V.style.left = `${Math.round(T)}px`, V.style.top = `${Math.round(L)}px`;
  }, ne = (i) => {
    if (te(), !N) return;
    const o = N;
    N = null, Se = !1, V.hidden = !0, V.replaceChildren(), o instanceof HTMLElement && (o.setAttribute("aria-expanded", "false"), i && o.focus());
  }, pt = (i) => {
    const o = Number(i.dataset.termOf), d = S[o]?.terms?.[Number(i.dataset.use)], p = d ? D[d.term] : void 0;
    return p ? { term: p, node: o } : null;
  };
  b(le, "pointerover", (i) => {
    const o = i.target.closest?.(".afv-hit-term");
    if (!o || i.pointerType === "touch") return;
    if (N === o) {
      te();
      return;
    }
    if (N && !Se) return;
    const d = pt(o);
    d && (te(), $e = l.window.setTimeout(() => qe(d.term, o, o, !0), Hn));
  });
  const gt = () => {
    if (!Se) {
      te();
      return;
    }
    te(), $e = l.window.setTimeout(() => ne(!1), Un);
  };
  b(le, "pointerout", (i) => {
    i.target.closest?.(".afv-hit-term") && gt();
  }), b(V, "pointerenter", () => {
    Se && te();
  }), b(V, "pointerleave", gt), b(l.document, "keydown", (i) => {
    i.key !== "Escape" || !N || (i.stopPropagation(), ne(N instanceof HTMLElement && l.root.activeElement === N));
  }), b(l.document, "pointerdown", (i) => {
    if (!N) return;
    const o = i.composedPath()[0] ?? i.target;
    V.contains(o) || o === N || N instanceof HTMLElement && N.contains(o) || ne(!1);
  });
  const ae = (i, o = !1, d = !1, p = !1) => {
    if (!y[i]) return;
    s.selected = S[i].id;
    const g = Vn(E, Z, i);
    if (g && (Z = g.folded, o || (R = g.row)), Q.forEach((A, F) => A.setAttribute("aria-selected", String(F === g?.row))), we(), g && mt(g.row), Ie(Ge, Me(i), 3), Bt(i), se.textContent = "", q && !p) {
      const A = l.window.location, F = Ot(i) ?? "";
      A.hash !== F && l.window.history.replaceState(null, "", F || `${A.pathname}${A.search}`);
    }
    d && f.onSelect?.({ node: S[i], name: sn(S, i), view: k }), l.window.requestAnimationFrame(() => {
      Ve(), j(xt(G, Me(i), x));
    });
  }, Ht = (i) => {
    R = i, we(), Q[i].focus({ preventScroll: !0 }), mt(i), j(xt(G, Me(E[i].node), x));
  };
  b(X, "keydown", (i) => {
    if (!(R < 0))
      if (Mn(i.key)) {
        i.preventDefault();
        const o = $n(E, Z, R, i.key);
        Z = o.folded, Ht(o.at);
      } else i.key === "Enter" || i.key === " " ? (i.preventDefault(), ae(E[R].node, !0, !0)) : i.key === "Escape" && (N ? ne(!1) : be(!0));
  }), b(X, "click", (i) => {
    const o = i.target.closest?.("[role=treeitem]");
    if (!o) return;
    const d = Number(o.dataset.row);
    if (i.target.closest(".afv-row-toggle") && fe(E, d)) {
      const p = Rn(E, Z, d, R);
      Z = p.folded, R = p.at, we();
      return;
    }
    R = d, o.focus({ preventScroll: !0 }), ae(E[d].node, !0, !0);
  }), b(X, "focusin", (i) => {
    Ue = !0;
    const o = i.target.closest?.("[role=treeitem]");
    o && (R = Number(o.dataset.row)), we();
  }), b(X, "focusout", () => {
    Ue = !1, Ie(xe, null, 0);
  }), b(v, "keydown", (i) => {
    if (i.target !== v) return;
    const d = { ArrowLeft: [1, 0], ArrowRight: [-1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }[i.key];
    d ? (i.preventDefault(), j(Le(G, d[0] * x.width * Te, d[1] * x.height * Te))) : i.key === "+" || i.key === "=" ? j(ye(G, We, { x: x.width / 2, y: x.height / 2 })) : i.key === "-" ? j(ye(G, 1 / We, { x: x.width / 2, y: x.height / 2 })) : i.key === "Escape" && (N ? ne(!1) : be(!1));
  }), b(H, "keydown", (i) => {
    i.key === "Escape" && !N && be(!0);
  });
  let W = null;
  b(v, "pointerdown", (i) => {
    i.button === 0 && (W = { id: i.pointerId, x: i.clientX, y: i.clientY, dragging: !1 });
  }), b(v, "pointermove", (i) => {
    if (!W || W.id !== i.pointerId) return;
    const o = i.clientX - W.x, d = i.clientY - W.y;
    !W.dragging && Math.hypot(o, d) < Bn || (W.dragging || (W.dragging = !0, v.setPointerCapture?.(i.pointerId), v.classList.add("afv-dragging")), j(Le(G, o, d)), W.x = i.clientX, W.y = i.clientY);
  });
  const At = (i) => {
    if (!W || W.id !== i.pointerId) return;
    const o = W.dragging;
    if (W = null, v.classList.remove("afv-dragging"), o || i.type === "pointercancel") return;
    const d = i.target, p = d.closest?.(".afv-hit-open");
    if (p) {
      const C = S[Number(p.dataset.open)]?.opens, P = C ? je(C.package, C.architecture) : -1;
      if (C && P >= 0) {
        h(P, { select: C.select ?? null, focus: "tree", follow: !1 });
        return;
      }
    }
    const g = d.closest?.(".afv-hit-term"), A = g ? pt(g) : null;
    if (g && A) {
      ae(A.node, !1, !0), qe(A.term, g, g);
      return;
    }
    const F = d.closest?.("[data-node]");
    F && ae(Number(F.dataset.node), !1, !0);
  };
  b(v, "pointerup", At), b(v, "pointercancel", At), b(
    v,
    "wheel",
    (i) => {
      const o = i.ctrlKey || i.metaKey;
      if (!o && (!f.wheelPans || pe.scrollHeight > pe.clientHeight)) return;
      i.preventDefault();
      const d = v.getBoundingClientRect(), p = i.deltaMode === 1 ? 16 : i.deltaMode === 2 ? x.height : 1;
      j(o ? ye(G, Math.exp(-i.deltaY * p * 2e-3), { x: i.clientX - d.left, y: i.clientY - d.top }) : Le(G, -i.deltaX * p, -i.deltaY * p));
    },
    { passive: !1 }
  );
  const wt = () => ({ x: x.width / 2, y: x.height / 2 });
  b(ct, "click", () => j(ye(G, We, wt()))), b(lt, "click", () => j(ye(G, 1 / We, wt()))), b(dt, "click", () => j(Ke(Ne, x), !0));
  for (const i of ft)
    b(i.made, "click", () => j(Le(G, i.dx * x.width * Te, i.dy * x.height * Te)));
  if (b(oe, "click", () => {
    M.hidden = !M.hidden, s.navigatorHidden = M.hidden, oe.setAttribute("aria-pressed", String(!M.hidden)), l.window.requestAnimationFrame(() => Ve());
  }), M.hidden = s.navigatorHidden ?? f.outline === "none", oe.setAttribute("aria-pressed", String(!M.hidden)), ie && $ && ($.id = `${w}glossary`, ie.setAttribute("aria-controls", $.id), $.hidden = s.glossaryHidden, ie.setAttribute("aria-pressed", String(!$.hidden)), b(ie, "click", () => {
    $.hidden = !$.hidden, s.glossaryHidden = $.hidden, ie.setAttribute("aria-pressed", String(!$.hidden)), l.window.requestAnimationFrame(() => Ve());
  })), Y) {
    const i = Y;
    b(i, "change", () => {
      const o = Number(i.value);
      o === a || !n[o] || h(o, { select: null, focus: "picker", follow: !1 });
    });
  }
  const Xe = () => Pe.setAttribute("aria-pressed", String(l.theme.isDark()));
  if (b(Pe, "click", () => {
    l.theme.toggle(), Xe();
  }), he.push(l.theme.watch(Xe)), Xe(), $) {
    const i = m(c, "h2", "afv-glossary-title", u.glossary);
    i.id = `${w}glossary-title`, $.setAttribute("aria-labelledby", i.id);
    const o = m(c, "dl", "afv-glossary-list");
    for (const d of D) {
      const p = Nt(d), g = m(c, "dt", "afv-glossary-term afv-reader-text", p);
      p !== d.value && g.append(" ", m(c, "span", "afv-glossary-value", `(${d.value})`)), o.append(g, m(c, "dd", d.definition ? "afv-reader-text" : "afv-tip-none", d.definition ?? u.noDefinition));
    }
    $.append(i, o);
  }
  const bt = () => {
    if (!q) return;
    const i = q.read(l.window.location.hash);
    if (i === null) return;
    if (typeof i != "string") {
      se.textContent = J(u.noSuchNode, { name: i.missing });
      return;
    }
    const o = S.findIndex((d) => d.id === i);
    if (o >= 0 && !y[o]) {
      se.textContent = J(u.noSuchNode, { name: l.window.location.hash.slice(1) });
      return;
    }
    if (o < 0) {
      const d = _n(n, i);
      d >= 0 && d !== a && h(d, { select: i, focus: null, follow: !1 });
      return;
    }
    ae(o);
  };
  q && b(l.window, "hashchange", bt);
  const St = () => e.classList.toggle("afv-below", f.outline === "below" || f.narrowAt !== null && e.clientWidth <= f.narrowAt), Ve = () => {
    St();
    const i = { width: Math.max(1, v.clientWidth), height: Math.max(1, v.clientHeight) };
    i.width === x.width && i.height === x.height || (x = i, ce && (G = Ke(Ne, x), s.view = G), Ae || Ce());
  }, _e = new ResizeObserver(() => Ve());
  _e.observe(v), _e.observe(e), he.push(() => _e.disconnect()), b(l.window, "beforeprint", () => {
    Ae = G;
    const [i, o, d, p] = Ne;
    O.setAttribute("viewBox", `${i} ${o} ${d} ${p}`);
  }), b(l.window, "afterprint", () => {
    Ae && (G = Ae), Ae = null, Ce();
  }), St(), x = { width: Math.max(1, v.clientWidth), height: Math.max(1, v.clientHeight) };
  const yt = r.keepView === !0 ? s.view : null;
  ce = yt === null || s.fitted, G = ce ? Ke(Ne, x) : yt, s.view = G, s.fitted = ce, Ce(), we();
  const vt = (i) => {
    const o = ve(S, i);
    o >= 0 && ae(o, !1, !1, !0);
  }, Ut = q ? l.window.location.hash : "";
  if (r.follow && q && q.read(Ut) !== null) bt();
  else if (r.select !== null) {
    const i = S.findIndex((o) => o.id === r.select);
    i >= 0 && ae(i, !1, !1, r.keepView === !0);
  } else if (r.follow && f.selected !== null) vt(f.selected);
  else if (!r.follow) {
    se.textContent = "";
    const i = l.window.location;
    q && i.hash.startsWith(`#${I}.`) && l.window.history.replaceState(null, "", `${i.pathname}${i.search}`);
  }
  return r.focus === "picker" ? Y?.focus() : r.focus === "tree" && R >= 0 && Q[R].focus({ preventScroll: !0 }), {
    teardown: () => {
      for (const i of he.splice(0)) i();
      e.replaceChildren();
    },
    select: vt,
    clear: () => {
      s.selected = null, Q.forEach((i) => i.setAttribute("aria-selected", "false")), Ie(Ge, null, 3), be(!1);
    }
  };
}
function Zn(e, t, n) {
  const [a, r] = t.map((h) => Number.isFinite(h) ? h : 0), s = e.createElementNS(K, "g");
  s.setAttribute("class", `afv-problem-mark afv-${n}`);
  const l = (h, f) => {
    const c = e.createElementNS(K, h);
    for (const [u, I] of Object.entries(f)) c.setAttribute(u, String(I));
    s.append(c);
  };
  return n === "error" ? (l("circle", { class: "afv-mark-ground", cx: a, cy: r, r: 8 }), l("path", { class: "afv-mark-glyph", d: `M${a - 3.2} ${r - 3.2}L${a + 3.2} ${r + 3.2}M${a + 3.2} ${r - 3.2}L${a - 3.2} ${r + 3.2}` })) : (l("path", { class: "afv-mark-ground", d: `M${a} ${r - 8}L${a + 8.5} ${r + 7}L${a - 8.5} ${r + 7}Z` }), l("path", { class: "afv-mark-glyph", d: `M${a} ${r - 3}L${a} ${r + 1.5}M${a} ${r + 4.2}L${a} ${r + 4.3}` })), s;
}
function Qn(e, t, n, a) {
  const r = m(e, "section", "afv-problems"), s = m(e, "ul", "afv-issue-list");
  for (const l of a) {
    const h = m(e, "li", `afv-problem afv-${l.severity}`), f = bn(
      {
        code: l.code,
        arguments: l.arguments,
        elements: l.elements.map((c) => ({ id: String(c.id), identifier: c.identifier ?? null, kind: c.kind ?? null }))
      },
      n
    );
    h.append(
      m(e, "span", "afv-severity", l.severity === "error" ? t.error : t.warning),
      m(e, "span", "afv-issue-text afv-reader-text", f),
      m(e, "span", "afv-issue-meta afv-literal", [l.code, l.requirement].filter(Boolean).join(" · "))
    ), s.append(h);
  }
  return r.append(m(e, "h3", "afv-section-title", t.problems), s), r;
}
function ei(e, t, n) {
  const a = m(e, "section", "afv-findings"), r = m(e, "ul", "afv-issue-list");
  for (const s of n) {
    const l = m(e, "li", "afv-finding"), h = m(e, "p", "afv-finding-head", J(t.finding, { id: s.id }));
    s.stale === !0 && h.append(" ", m(e, "span", "afv-finding-stale", `(${t.stale})`));
    const f = m(e, "ul", "afv-guidelines");
    for (const c of s.guidelines) {
      if (typeof c?.id != "string") continue;
      const u = m(e, "li", "");
      u.append(m(e, "span", "afv-literal", c.id)), typeof c.title == "string" && c.title !== "" && u.append(" ", m(e, "span", "afv-reader-text", c.title)), f.append(u);
    }
    if (l.append(h, f, m(e, "p", "afv-issue-text afv-reader-text", s.problem)), typeof s.repair == "string" && s.repair !== "") {
      const c = m(e, "dl", "afv-finding-repair");
      c.append(m(e, "dt", "", t.repair), m(e, "dd", "afv-reader-text", s.repair)), l.append(c);
    }
    r.append(l);
  }
  return a.append(m(e, "h3", "afv-section-title", t.findings), r), a;
}
const Ct = "af-diagram", ti = ["src", "view", "show", "highlight", "selected", "outline", "theme", "lang"], ni = "af-diagram-1.css";
function ii(e) {
  return typeof e == "string" && e.length < 300 && /\.woff2$/i.test(e) && !/[/\\]/.test(e) && !e.startsWith(".");
}
function ai(e, t) {
  return Array.isArray(e.fonts) ? e.fonts.filter((n) => n && ["sans", "sansJp", "mono"].includes(n.family) && (n.weight === 400 || n.weight === 600) && ii(n.file)).map((n) => ({ ...n, url: new URL(encodeURIComponent(n.file), t).href })) : [];
}
function ri(e) {
  const t = (n) => `'${n}'`;
  return {
    sans: [t(e.sans), t(e.sansJp), "system-ui", "sans-serif"].join(","),
    mono: [t(e.mono), t(e.sans), t(e.sansJp), "ui-monospace", "monospace"].join(",")
  };
}
function oi(e) {
  const t = (e ?? "").trim().toLowerCase();
  return t === "below" || t === "none" ? t : "beside";
}
function si(e) {
  return e === "light" || e === "dark" ? e : null;
}
let Je = null;
const Ye = /* @__PURE__ */ new Map(), Mt = /* @__PURE__ */ new Map();
let $t = 0, De = 0;
function li() {
  return Je ??= fetch(new URL(ni, import.meta.url)).then((e) => {
    if (!e.ok) throw new Error(String(e.status));
    return e.text();
  }).then((e) => {
    const t = new CSSStyleSheet();
    return t.replaceSync(e), t;
  }).catch((e) => {
    throw Je = null, e;
  }), Je;
}
function ci(e) {
  let t = Ye.get(e);
  return t || (t = fetch(e, { credentials: "same-origin" }).then((n) => n.ok ? n.text() : Promise.reject(new Error(String(n.status)))).then((n) => qt(n)), t.catch(() => Ye.delete(e)), Ye.set(e, t)), t;
}
function di(e, t) {
  const n = ai(t, import.meta.url), a = n.map((s) => `${s.family} ${s.weight} ${s.url}`).join(`
`);
  let r = Mt.get(a);
  if (!r) {
    De += 1;
    const s = { sans: `af-diagram-${De}-sans`, sansJp: `af-diagram-${De}-sans-jp`, mono: `af-diagram-${De}-mono` }, l = n.map((h) => {
      const f = new FontFace(s[h.family], `url("${h.url}") format("woff2")`, { weight: String(h.weight), style: "normal" });
      return e.fonts.add(f), f.load().catch(() => null);
    });
    r = Promise.all(l).then(() => {
      const { sans: h, mono: f } = ri(s), c = new CSSStyleSheet();
      return c.replaceSync(`:host{--afv-sans:${h};--afv-mono:${f}}`), c;
    }), Mt.set(a, r);
  }
  return r;
}
class ui extends HTMLElement {
  // The id too, which names the element in links (DX21).
  static observedAttributes = [...ti, "id"];
  #i;
  #t;
  #l;
  #e = null;
  /** Which load is the latest: one that ends after another began is dropped. */
  #a = 0;
  /** Set while the element writes `selected` itself, which is the reader's choice, not the page's. */
  #r = !1;
  #o = /* @__PURE__ */ new Set();
  #n = null;
  constructor() {
    super(), this.#i = this.attachShadow({ mode: "open" }), $t += 1, this.#l = `af-diagram-${$t}-`, this.#t = this.ownerDocument.createElement("div"), this.#t.className = "af-viewer", this.#i.append(this.#t);
  }
  /** The node selected, by identifier or SACM id. */
  get selected() {
    return this.getAttribute("selected");
  }
  set selected(t) {
    t === null ? this.removeAttribute("selected") : this.setAttribute("selected", t);
  }
  connectedCallback() {
    const t = this.ownerDocument.defaultView;
    t && !this.#n && (this.#n = t.matchMedia?.("(prefers-color-scheme: dark)") ?? null, this.#n?.addEventListener("change", this.#s)), this.#e || this.#d();
  }
  disconnectedCallback() {
    this.#a += 1, this.#e?.destroy(), this.#e = null, this.#n?.removeEventListener("change", this.#s), this.#n = null;
  }
  attributeChangedCallback(t, n, a) {
    n === a || !this.isConnected || (t === "src" ? this.#d() : t === "theme" ? this.#s() : t === "selected" ? this.#r || this.#e?.update({ selected: a }) : this.#e?.update(this.#c()));
  }
  #s = () => {
    for (const t of this.#o) t();
  };
  /** What the attributes choose. */
  #c() {
    return {
      // Links name the element by its id, `case` when it has none (DX21).
      elementId: this.id || "case",
      prefix: this.#l,
      language: this.getAttribute("lang"),
      view: this.getAttribute("view"),
      show: this.hasAttribute("show") ? kt(this.getAttribute("show")) : null,
      highlight: kt(this.getAttribute("highlight")),
      selected: this.getAttribute("selected"),
      outline: oi(this.getAttribute("outline")),
      narrowAt: 760,
      headings: !1,
      wheelPans: !1,
      onSelect: (t) => this.#u(t)
    };
  }
  /** The reader chose a node: written to `selected`, and told to the page. */
  #u({ node: t, name: n, view: a }) {
    this.#r = !0;
    try {
      this.setAttribute("selected", n);
    } finally {
      this.#r = !1;
    }
    const r = { id: t.id, identifier: t.identifier, name: t.name ?? null, kind: t.kind, selected: n, view: a.module?.id ?? null };
    t.sacm && (r.sacm = { ...t.sacm }), this.dispatchEvent(new CustomEvent("af-select", { detail: r, bubbles: !0, composed: !0 }));
  }
  /** The page as the viewer holds it: the element's shadow root, and light and dark as its `theme` chooses. */
  #f() {
    const t = this.ownerDocument, n = {
      isDark: () => {
        const a = si(this.getAttribute("theme"));
        return a === null ? this.#n?.matches ?? !1 : a === "dark";
      },
      toggle: () => this.setAttribute("theme", n.isDark() ? "light" : "dark"),
      watch: (a) => (this.#o.add(a), () => this.#o.delete(a))
    };
    return { window: t.defaultView ?? window, document: t, root: this.#i, theme: n };
  }
  async #d() {
    const t = ++this.#a;
    this.#e?.destroy(), this.#e = null;
    const n = () => this.getAttribute("lang") ?? (this.ownerDocument.documentElement.lang || "en"), a = this.getAttribute("src");
    if (a === null || a.trim() === "") {
      this.#t.replaceChildren();
      return;
    }
    const r = this.ownerDocument;
    try {
      const s = new URL(a, r.baseURI).href, [l, h] = await Promise.all([li(), ci(s)]);
      if (t !== this.#a) return;
      if (this.#i.adoptedStyleSheets = [l], Xt(h)) {
        it(this.#t, h, n());
        return;
      }
      const f = await di(r, h);
      if (t !== this.#a) return;
      this.#i.adoptedStyleSheets = [l, f], this.#e = Jn(this.#t, h, this.#f(), this.#c());
    } catch {
      if (t !== this.#a) return;
      it(this.#t, { refused: "load" }, n());
    }
  }
}
function fi(e = customElements) {
  return e.get(Ct) ? !1 : (e.define(Ct, ui), !0);
}
fi();
export {
  ti as ATTRIBUTES,
  ui as AfDiagram,
  Ct as TAG,
  si as chosenTheme,
  fi as define,
  ai as fontsOf,
  ii as isFontFile,
  oi as outlinePlace,
  ri as stacks
};