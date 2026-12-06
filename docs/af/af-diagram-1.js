const Ut = "af-diagram";
function Ze(e) {
  return e.module ? `[${e.module}]${e.identifier}` : e.identifier;
}
const U = (e) => typeof e == "object" && e !== null && !Array.isArray(e);
function Xt(e) {
  let t;
  try {
    t = JSON.parse(e);
  } catch {
    return { refused: "format" };
  }
  return !U(t) || t.format !== Ut ? { refused: "format" } : typeof t.version != "number" ? { refused: "format" } : t.version !== 1 ? { refused: "version", version: t.version } : !U(t.drawing) || !Array.isArray(t.nodes) || !Array.isArray(t.outline) ? { refused: "format" } : t;
}
function qt(e) {
  return "refused" in e;
}
function Kt(e) {
  return U(e) && U(e.drawing) && Array.isArray(e.nodes) && Array.isArray(e.outline) && typeof e.title == "string";
}
function Jt(e) {
  const t = Array.isArray(e.modules) ? e.modules.filter(Kt) : [];
  return [{ title: e.title, module: e.module, architecture: e.architecture, drawing: e.drawing, nodes: e.nodes, outline: e.outline, edges: e.edges }, ...t];
}
function _t(e) {
  return Array.isArray(e.glossary) ? e.glossary.filter((t) => U(t) && typeof t.value == "string") : [];
}
const Yt = /* @__PURE__ */ new Set(["goal", "strategy", "solution", "context", "assumption", "justification", "moduleReference", "contractReference", "neutral", "module", "contract"]);
function Zt(e) {
  if (!U(e) || typeof e.name != "string" || !U(e.value)) return null;
  const { type: t, value: n } = e.value;
  return t === "text" && typeof n == "string" ? { name: e.name, value: { type: t, value: n } } : t === "count" && typeof n == "number" && Number.isFinite(n) ? { name: e.name, value: { type: t, value: n } } : null;
}
function Qt(e) {
  return !U(e) || typeof e.id != "string" ? null : {
    id: e.id,
    ...typeof e.identifier == "string" ? { identifier: e.identifier } : {},
    ...typeof e.kind == "string" && Yt.has(e.kind) ? { kind: e.kind } : {}
  };
}
function en(e) {
  return Array.isArray(e.problems) ? e.problems.map((t) => !U(t) || typeof t.code != "string" || t.severity !== "error" && t.severity !== "warning" || !Array.isArray(t.arguments) || !Array.isArray(t.elements) ? null : {
    code: t.code,
    severity: t.severity,
    ...typeof t.requirement == "string" ? { requirement: t.requirement } : {},
    arguments: t.arguments.map(Zt).filter((n) => n !== null),
    elements: t.elements.map(Qt).filter((n) => n !== null)
  }) : [];
}
function tn(e) {
  return Array.isArray(e.findings) ? e.findings.map(
    (t) => U(t) && typeof t.id == "string" && typeof t.problem == "string" && Array.isArray(t.guidelines) ? t : null
  ) : [];
}
function nn(e, t, n) {
  const a = (c, h) => Array.isArray(c) ? c.map((f) => Number.isInteger(f) ? h[f] : null).filter((f) => f != null) : [], r = { problems: a(e.problems, t), findings: a(e.findings, n) }, s = r.problems.some((c) => c.severity === "error") ? "error" : r.problems.length > 0 || r.findings.length > 0 ? "warning" : null;
  return { ...r, worst: s };
}
function Ft(e) {
  return e.name?.trim() || e.value;
}
function rn(e, t = []) {
  const n = t.filter((s) => Number.isInteger(s.start) && Number.isInteger(s.end) && s.start >= 0 && s.end > s.start && s.end <= e.length).sort((s, c) => s.start - c.start), a = [];
  let r = 0;
  for (const s of n)
    s.start < r || (s.start > r && a.push(e.slice(r, s.start)), a.push({ use: s, text: e.slice(s.start, s.end) }), r = s.end);
  return r < e.length && a.push(e.slice(r)), a;
}
function an(e) {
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
  const n = t[0]?.nodes ?? [], a = t.length > 1 ? an(t) : n, r = (c) => {
    const h = c.startsWith("#") ? c.slice(1) : c, f = `${e}.`;
    if (!h.startsWith(f)) return null;
    let l;
    try {
      l = decodeURIComponent(h.slice(f.length));
    } catch {
      return { missing: h.slice(f.length) };
    }
    const u = Qe(a, l);
    if (u >= 0) return a[u].id;
    const C = Qe(n, l);
    return C >= 0 ? n[C].id : a.find((w) => w.id === l)?.id ?? { missing: l };
  };
  return { read: r, write: (c) => {
    const h = a.find((f) => f.id === c);
    if (!h) return null;
    for (const f of [h.identifier.trim(), c]) {
      if (f === "") continue;
      const l = `#${e}.${encodeURIComponent(f)}`;
      if (r(l) === c) return l;
    }
    return null;
  } };
}
function Se(e, t) {
  const n = t.trim();
  if (n === "") return -1;
  const a = Qe(e, n);
  if (a >= 0) return a;
  const r = e.findIndex((s) => s.module !== void 0 && Ze(s) === n);
  return r >= 0 ? r : e.findIndex((s) => s.id === n);
}
function sn(e, t) {
  const n = e[t], a = n.identifier.trim();
  return a !== "" && Se(e, a) === t ? a : n.id;
}
function kt(e) {
  return (e ?? "").split(/[\s,]+/).filter(Boolean);
}
function ln(e, t) {
  if (t === null) return e.map(() => !0);
  const n = e.map(() => !1);
  for (const a of t) {
    const r = Se(e, a);
    r >= 0 && (n[r] = !0);
  }
  return n;
}
function cn(e, t, n, a) {
  if (!Array.isArray(e) || e.length !== t) return Array.from({ length: t }, () => !0);
  const r = new Map(n.map((h, f) => [h.id, a[f]])), s = e.map((h) => !h.toRelationship && r.get(h.from) === !0 && r.get(h.to) === !0), c = /* @__PURE__ */ new Map();
  e.forEach((h, f) => {
    c.has(h.relationship) || c.set(h.relationship, f);
  });
  for (let h = !0; h; )
    h = !1, e.forEach((f, l) => {
      if (s[l] || !f.toRelationship) return;
      const u = c.get(f.to);
      r.get(f.from) === !0 && u !== void 0 && s[u] && (s[l] = !0, h = !0);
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
  "AF-GSN-007": "{all} is a premise or conclusion of a relationship, but in GSN a Strategy is the reasoning between a Goal and its sub-goals.",
  "AF-GSN-007-many": "{all} are premises or conclusions of a relationship, but in GSN a Strategy is the reasoning between a Goal and its sub-goals.",
  "AF-GSN-008": "{a} supports nothing: a Strategy needs a Goal under it.",
  "AF-GSN-009": "{all} share the ID {identifier}: in GSN each element of a module has its own.",
  "AF-GSN-010": "{a} is marked undeveloped but is supported: the mark or the support is out of date.",
  "AF-GSN-011": "{a} is pattern notation: it is uninstantiated, or has a multiplicity ball. A delivered argument instantiates or removes it.",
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
  "AF-REVIEW-101": "Finding {finding} on {a}: {problem}",
  "AF-REVIEW-101-agent": "Finding {finding} on {a}, by the agent {client}: {problem}",
  "AF-REVIEW-102": "Finding {finding} on {a}, which has changed since it was filed: {problem}",
  "AF-REVIEW-102-agent": "Finding {finding} on {a}, by the agent {client}, which has changed since it was filed: {problem}",
  "AF-VIEW-001": "{a}: the GSN type the file records for it does not agree with what it is, so it is not used.",
  "AF-VIEW-002": "{a} is declared defeated, or as cited without being a citation, which the diagram does not draw yet: it is drawn neutral.",
  "AF-VIEW-003": "{a} is neither plainly evidence nor plainly context: it is drawn neutral.",
  "AF-VIEW-004": "{a} is a citation that is not an away element: it cites within its own package, or is a cited relationship. It is drawn neutral.",
  "AF-VIEW-005": "{a} is an abstract (uninstantiated) relationship, which the diagram does not mark on its line.",
  "AF-VIEW-006": "{a} is of a kind the diagram does not draw.",
  "AF-VIEW-008": "The declaration of the relationship {a} is not drawn.",
  "AF-VIEW-009": "An end of the relationship {a} cannot be placed in the diagram.",
  "AF-VIEW-009-end": "The end {end} of the relationship {a} cannot be placed in the diagram.",
  "AF-VIEW-010": "The relationship {a} is between artifacts, which the diagram does not draw.",
  "AF-VIEW-011": "The relationship {a} is defeated: it is drawn neutral.",
  "AF-VIEW-012": "The meta-claims of {a} are not drawn.",
  "AF-VIEW-013": "The structure of the Strategy {a} is not drawn.",
  "AF-VIEW-016": "The multiplicity of {a} is not drawn: its value is neither many nor optional, or no line of support or context reaches it.",
  "AF-VIEW-017": "The multiplicity of {a} is not drawn: several lines reach it, and the file does not say which one it is on.",
  "AF-VIEW-018": "The multiplicity label of {a} is not drawn: it has no solid ball, or the label names none of its implementation constraints with text.",
  "AF-VIEW-019": "{a} is a citation but not an away element, so it is drawn neutral: its citation is not one an away element makes.",
  "AF-VIEW-020": "{a} cites an element of another file, which is not opened: it is drawn neutral.",
  "AF-VIEW-021": "{a} cites an element of another module but is declared neither as cited nor as the kind of that element: it is drawn neutral.",
  "AF-VIEW-022": "{a} is a contract reference whose contract module is in an interface or an assurance case package’s binding, not drawn, so it does not open.",
  "AF-VIEW-023": "{a}’s to-be-supported-by-contract tag is not drawn: {a} is not a goal declared as needing support, is a counter goal, or the tag is not true.",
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
  "SACM-XMI-004": "An element has no id: it is given one, which a save writes."
}, fn = {
  "AF-GSN-001": "循環した支持：{all} が互いを支持しているため、どれも立証されません。",
  "AF-GSN-001-self": "循環した支持：{a} が自分自身を支持しているため、何も立証しません。",
  "AF-GSN-002": "{a} は {b} に支持されていますが、GSN では{kindA}は末端です。下には何も置けません。",
  "AF-GSN-003": "{a} にはコンテキスト {b} がありますが、GSN では{kindA}は末端です。何も結び付けられません。",
  "AF-GSN-004": "{a} は {b} に支持されていますが、{kindB}はコンテキストを与えるものです。GSN では SupportedBy ではなく InContextOf で結びます。",
  "AF-GSN-005": "{a} のコンテキストが {b} ですが、GSN でコンテキストになるのはコンテキスト、前提、正当化だけです。",
  "AF-GSN-006": "{a} は {b} に支持されていますが、GSN では戦略を支えられるのはゴールだけです。",
  "AF-GSN-007": "{all} が関係の前提または結論になっていますが、GSN では戦略はゴールとサブゴールの間の推論です。",
  "AF-GSN-007-many": "{all} が関係の前提または結論になっていますが、GSN では戦略はゴールとサブゴールの間の推論です。",
  "AF-GSN-008": "{a} は何も支持していません。戦略の下にはゴールが必要です。",
  "AF-GSN-009": "{all} が ID {identifier} を共有しています。GSN ではモジュール内の要素ごとに固有の ID を持ちます。",
  "AF-GSN-010": "{a} は未展開の印が付いていますが、支持されています。印か支持のどちらかが古くなっています。",
  "AF-GSN-011": "{a} はパターンの記法です（未具体化、または多重度の丸が付いています）。提出する論証では具体化するか削除します。",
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
  "AF-REVIEW-101": "{a} への指摘 {finding}：{problem}",
  "AF-REVIEW-101-agent": "{a} への指摘 {finding}（エージェント {client}）：{problem}",
  "AF-REVIEW-102": "{a} への指摘 {finding}（記録後に {a} が変更されました）：{problem}",
  "AF-REVIEW-102-agent": "{a} への指摘 {finding}（エージェント {client}、記録後に {a} が変更されました）：{problem}",
  "AF-VIEW-001": "{a}：ファイルに記録された GSN の種類が要素と一致しないため、使っていません。",
  "AF-VIEW-002": "{a} は反駁済みとして、または引用ではないのに引用として宣言されており、図ではまだ描けないため中立の形で描いています。",
  "AF-VIEW-003": "{a} は証拠ともコンテキストとも明確でないため、中立の形で描いています。",
  "AF-VIEW-004": "{a} は外部要素ではない引用です。同じパッケージの要素を引用しているか、引用された関係です。中立の形で描いています。",
  "AF-VIEW-005": "{a} は抽象（未具体化）の関係ですが、図ではその線に印を付けていません。",
  "AF-VIEW-006": "{a} は図で描かない種類の要素です。",
  "AF-VIEW-008": "関係 {a} の宣言は描いていません。",
  "AF-VIEW-009": "関係 {a} の端を図に置けません。",
  "AF-VIEW-009-end": "関係 {a} の端 {end} を図に置けません。",
  "AF-VIEW-010": "関係 {a} は成果物どうしの関係で、図では描きません。",
  "AF-VIEW-011": "関係 {a} は反駁済みのため、中立の形で描いています。",
  "AF-VIEW-012": "{a} のメタ主張は描いていません。",
  "AF-VIEW-013": "戦略 {a} の構造は描いていません。",
  "AF-VIEW-016": "{a} の多重度は描いていません。値が many でも optional でもないか、支持またはコンテキストの線が届いていません。",
  "AF-VIEW-017": "{a} の多重度は描いていません。複数の線が届いており、ファイルはどの線のものかを示していません。",
  "AF-VIEW-018": "{a} の多重度のラベルは描いていません。黒丸がないか、ラベルが文のある実装制約のどれも指していません。",
  "AF-VIEW-019": "{a} は引用ですが外部要素ではないため、中立の形で描いています。その引用は外部要素の引用の形ではありません。",
  "AF-VIEW-020": "{a} は別のファイルの要素を引用しています。そのファイルは開かないため、中立の形で描いています。",
  "AF-VIEW-021": "{a} は別のモジュールの要素を引用していますが、引用としても、その要素の種類としても宣言されていないため、中立の形で描いています。",
  "AF-VIEW-022": "{a} は契約参照ですが、その契約モジュールは描かないインターフェースか保証ケースパッケージのバインディングの中にあるため、開きません。",
  "AF-VIEW-023": "{a} の契約による支持予定のタグは描いていません。{a} が支持を要すると宣言されたゴールでないか、反論ゴールであるか、タグの値が true ではありません。",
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
    neutral: "要素",
    module: "モジュール",
    contract: "契約モジュール"
  }
}, $t = { en: ", ", ja: "、" }, pn = {
  en: { identifier: "ID", name: "name", statement: "description" },
  ja: { identifier: "ID", name: "名前", statement: "説明" }
};
function mn(e, t) {
  return e.split(" ").filter(Boolean).map((n) => pn[t][n] ?? n).join($t[t]);
}
const gn = /* @__PURE__ */ new Set(["error", "message", "reason", "detail", "label"]);
function Ke(e, t) {
  return e.identifier === null ? e.id : e.kind ? `${et[t][e.kind]} ${e.identifier}` : e.identifier;
}
function An(e, t) {
  const n = t === "ja" ? fn : un, [a, r] = e.elements, s = (l) => e.arguments.find((u) => u.name === l)?.value.value, c = s("end"), h = wn(e, c !== void 0), f = n[h];
  if (f !== void 0) {
    const l = {
      a: a ? Ke(a, t) : "",
      b: r ? Ke(r, t) : "",
      kindA: et[t][a?.kind ?? "neutral"],
      kindB: et[t][r?.kind ?? "neutral"],
      all: e.elements.map((C) => Ke(C, t)).join($t[t]),
      identifier: a?.identifier ?? a?.id ?? "",
      end: c === void 0 ? "" : String(c),
      text: String(s("text") ?? ""),
      name: String(s("name") ?? ""),
      count: String(e.elements.length),
      // A review finding (FI10): its id and its problem's first line.
      finding: String(s("finding") ?? ""),
      problem: String(s("problem") ?? ""),
      // The agent that filed it, if one did (FI5).
      client: String(s("client") ?? ""),
      // An away element's own texts that differ (AF-GSN-015).
      differs: mn(String(s("differs") ?? ""), t),
      // The module that does not publish what an away element cites (AF-GSN-016).
      module: String(s("module") ?? ""),
      // The contract module whose top away goal cites a supported goal (AF-GSN-026).
      contract: String(s("contract") ?? "")
    }, u = f.replace(/\{(\w+)\}/g, (C, w) => l[w] ?? `{${w}}`);
    return e.code.startsWith("SACM-") ? xt(u, e) : u;
  }
  return xt(hn[t], e);
}
function wn(e, t) {
  const n = e.elements.length > 1;
  return (e.code === "AF-GSN-001" || e.code === "AF-GSN-025") && !n ? `${e.code}-self` : e.code === "AF-GSN-007" && n ? "AF-GSN-007-many" : e.code === "AF-VIEW-009" && t ? "AF-VIEW-009-end" : e.code === "AF-REG-003" && !e.arguments.some((a) => a.name === "name") ? "AF-REG-003-id" : (e.code === "AF-REVIEW-101" || e.code === "AF-REVIEW-102") && e.arguments.some((a) => a.name === "client") ? `${e.code}-agent` : e.code;
}
function xt(e, t) {
  const n = t.arguments.filter((a) => !gn.has(a.name)).filter((a) => a.value.type === "count" || a.value.value.length <= 80).map((a) => `${a.name}: ${String(a.value.value)}`);
  return n.length > 0 ? `${e} (${n.join(", ")})` : e;
}
const bn = "http://www.w3.org/2000/svg", yn = "http://www.w3.org/XML/1998/namespace", vn = /* @__PURE__ */ new Set(["svg", "g", "title", "desc", "rect", "circle", "ellipse", "line", "polyline", "polygon", "path", "text", "tspan"]);
function Sn(e) {
  const t = e.toLowerCase();
  return t.startsWith("on") || t === "style" || t === "href" || t === "xmlns" ? !1 : t.includes(":") ? t === "xml:lang" || t === "xml:space" : /^[a-z][a-z0-9-]*$/.test(t);
}
function En(e) {
  return vn.has(e);
}
const Fn = /* @__PURE__ */ new Set(["aria-labelledby", "aria-describedby"]);
function Rt(e, t, n) {
  if (!En(t.name)) return null;
  const a = e.createElementNS(bn, t.name);
  for (const [r, s] of Object.entries(t.attributes))
    Sn(r) && (r === "id" ? a.setAttribute("id", n + s) : Fn.has(r) ? a.setAttribute(r, s.split(/\s+/).filter(Boolean).map((c) => n + c).join(" ")) : r.startsWith("xml:") ? a.setAttributeNS(yn, r, s) : a.setAttribute(r, s));
  for (const r of t.children)
    if (typeof r == "string") a.append(e.createTextNode(r));
    else {
      const s = Rt(e, r, n);
      s && a.append(s);
    }
  return a;
}
const kn = /* @__PURE__ */ new Set(["https:", "http:", "mailto:"]);
function xn(e) {
  if (e === "" || /[\u0000-\u0020\u007f-\u009f\u00a0\u1680\u2000-\u200f\u2028-\u202f\u205f-\u206f\u3000\ufeff\\]/.test(e)) return null;
  let t;
  try {
    t = new URL(e);
  } catch {
    return null;
  }
  return !kn.has(t.protocol) || !e.startsWith(t.protocol) ? null : t.protocol === "mailto:" ? t.pathname !== "" ? t.href : null : !e.startsWith(`${t.protocol}//`) || t.hostname === "" || t.username !== "" || t.password !== "" ? null : t.href;
}
function Nn(e, t) {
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
function De(e, t) {
  for (let n = t - 1; n >= 0; n--) if (e[n].level < e[t].level) return n;
  return null;
}
function it(e, t) {
  const n = [];
  let a = 1 / 0;
  return e.forEach((r, s) => {
    r.level > a || (a = 1 / 0, n.push(s), t.has(s) && fe(e, s) && (a = r.level));
  }), n;
}
function Vt(e, t, n) {
  let a = null;
  for (let r = De(e, n); r !== null; r = De(e, r))
    t.has(r) && (a ??= new Set(t), a.delete(r));
  return a ?? t;
}
function In(e, t) {
  const n = De(e, t), a = e[t].level;
  let r = 0, s = 0;
  for (let c = n === null ? 0 : n + 1; c < e.length && !(n !== null && e[c].level <= e[n].level); c++)
    e[c].level === a && (s += 1, c <= t && (r += 1));
  return { position: r, size: s };
}
function Cn(e) {
  return ["ArrowDown", "ArrowUp", "ArrowRight", "ArrowLeft", "Home", "End"].includes(e);
}
function Gn(e, t, n, a) {
  const r = Vt(e, t, n), s = it(e, r), c = s.indexOf(n);
  switch (a) {
    case "ArrowDown":
      return { at: s[Math.min(c + 1, s.length - 1)] ?? n, folded: r };
    case "ArrowUp":
      return { at: s[Math.max(c - 1, 0)] ?? n, folded: r };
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
      return fe(e, n) && !r.has(n) ? { at: n, folded: new Set(r).add(n) } : { at: De(e, n) ?? n, folded: r };
  }
}
function Mn(e, t, n) {
  const a = e.findIndex((r) => r.node === n && !r.reference);
  return a < 0 ? null : { row: a, folded: Vt(e, t, a) };
}
function $n(e, t, n, a) {
  if (!fe(e, n)) return { at: a, folded: t };
  const r = new Set(t);
  return r.has(n) ? r.delete(n) : r.add(n), { at: a >= 0 && !it(e, r).includes(a) ? n : a, folded: r };
}
const Rn = 0.05, Vn = 4, Ve = 1.25, Le = 0.2;
function Je(e, t, n = 16) {
  const [a, r, s, c] = e, h = { width: Math.max(1, t.width - 2 * n), height: Math.max(1, t.height - 2 * n) }, f = Math.min(h.width / Math.max(1, s), h.height / Math.max(1, c), 1);
  return {
    x: a + s / 2 - t.width / 2 / f,
    y: r + c / 2 - t.height / 2 / f,
    scale: f
  };
}
function ve(e, t, n) {
  const a = Math.min(Vn, Math.max(Math.min(Rn, e.scale), e.scale * t)), r = e.x + n.x / e.scale, s = e.y + n.y / e.scale;
  return { x: r - n.x / a, y: s - n.y / a, scale: a };
}
function We(e, t, n) {
  return { ...e, x: e.x - t / e.scale, y: e.y - n / e.scale };
}
function Nt(e, t, n, a = 24) {
  const [r, s, c, h] = t, f = a / e.scale, l = n.width / e.scale, u = n.height / e.scale, C = (w, G, y, v) => G + 2 * f > v ? w + G / 2 - v / 2 : w - f < y ? w - f : w + G + f > y + v ? w + G + f - v : y;
  return { ...e, x: C(r, c, e.x, l), y: C(s, h, e.y, u) };
}
const Ln = (e) => Math.round(e * 100) / 100;
function Wn(e, t) {
  return [e.x, e.y, t.width / e.scale, t.height / e.scale].map(Ln).join(" ");
}
const Tn = {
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
  reference: "also here",
  goal: "Goal",
  strategy: "Strategy",
  solution: "Solution",
  context: "Context",
  assumption: "Assumption",
  justification: "Justification",
  moduleReference: "Module reference",
  contractReference: "Contract reference",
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
}, Lt = {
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
  reference: "ここにも",
  goal: "ゴール",
  strategy: "戦略",
  solution: "ソリューション",
  context: "コンテキスト",
  assumption: "仮定",
  justification: "正当化",
  moduleReference: "モジュール参照",
  contractReference: "契約参照",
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
function Wt(e) {
  return Tt(e) === "ja" ? Lt : Tn;
}
function Tt(e) {
  return e.toLowerCase().split("-")[0] === "ja" ? "ja" : "en";
}
function _(e, t) {
  return e.replace(/\{(\w+)\}/g, (n, a) => a in t ? String(t[a]) : n);
}
function tt(e, t) {
  const n = e[t.kind] ?? e.neutral;
  return t.away ? _(e.away, { kind: e === Lt ? n : n.toLowerCase() }) : n;
}
function Dn(e, t, n = null) {
  const a = [
    t.undeveloped ? e.undeveloped : null,
    t.supportedByContract ? e.supportedByContract : null,
    t.uninstantiated ? e.uninstantiated : null,
    n === "error" ? e.error : n === "warning" ? e.warning : null
  ].filter(Boolean), r = tt(e, t);
  return a.length > 0 ? `${r} (${a.join(", ")})` : r;
}
function On(e) {
  if (e.label !== void 0) return e.label;
  const n = (e.name && e.name.trim() !== "" && e.name.trim() !== e.identifier.trim() ? e.name : null) || e.statement || "";
  return n.trim() === e.identifier.trim() ? "" : n;
}
const J = "http://www.w3.org/2000/svg", jn = 4, Pn = 300, Bn = 300;
function p(e, t, n, a) {
  const r = e.createElement(t);
  return n && (r.className = n), a !== void 0 && (r.textContent = a), r;
}
function K(e, t, n, a) {
  const r = p(e, "button", `afv-button ${a}`, n);
  return r.type = "button", r.setAttribute("aria-label", t), r.title = t, r;
}
function nt(e, t, n) {
  const a = Wt(n), r = t.refused === "version" ? _(a.refusedVersion, { version: t.version }) : t.refused === "load" ? a.refusedLoad : a.refusedFormat;
  e.replaceChildren(p(e.ownerDocument, "p", "afv-refused", r));
}
function Hn(e, t) {
  const n = t.documentElement, a = e.matchMedia?.("(prefers-color-scheme: dark)"), r = /* @__PURE__ */ new Set(), s = () => n.dataset.theme ? n.dataset.theme === "dark" : a?.matches ?? !1;
  return {
    isDark: s,
    toggle: () => {
      n.dataset.theme = s() ? "light" : "dark";
      for (const c of r) c();
    },
    watch: (c) => (r.add(c), a?.addEventListener("change", c), () => {
      r.delete(c), a?.removeEventListener("change", c);
    })
  };
}
function zn(e, t) {
  return { window: e, document: t, root: t, theme: Hn(e, t) };
}
function It(e, t) {
  if (t === null || t.trim() === "") return -1;
  const n = t.trim(), a = (s) => s.module !== void 0 && (s.module.identifier === n || s.module.id === n), r = e.findIndex((s) => a(s) && s.architecture !== !0);
  return r >= 0 ? r : e.findIndex(a);
}
function Un(e, t, n = !1) {
  return e.findIndex((a) => a.module?.id === t && a.architecture === !0 === n);
}
function Xn(e, t) {
  const n = e.map((r, s) => ({ view: r, index: s })).filter(({ view: r }) => r.nodes.some((s) => s.id === t));
  return (n.find(({ view: r }) => r.module && r.nodes.some((s) => s.id === t && s.opens?.select !== t)) ?? n.find(({ view: r }) => r.module) ?? n[0])?.index ?? -1;
}
function qn(e, t, n) {
  const a = e.bottom + 6;
  if (a + t <= n - 8) return a;
  const r = e.top - t - 6;
  return r >= 8 ? r : Math.max(8, Math.min(a, n - 8 - t));
}
function Kn(e, t, n = zn(window, document), a = {}) {
  const r = Jt(t), s = a.elementId === void 0 ? e.id || "case" : a.elementId;
  let c = {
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
  } }, l = 0, u = !1, C = null;
  const w = (v, F) => {
    if (u) {
      C = [v, F];
      return;
    }
    f.teardown(), v !== l && (h.view = null, h.selected = null), l = v, u = !0;
    try {
      f = Jn(e, t, r, v, F, h, n, w, c);
    } finally {
      u = !1;
    }
    const D = C;
    C = null, D && w(...D);
  }, G = It(r, c.view);
  w(G >= 0 ? G : 0, { select: null, focus: null, follow: !0 });
  const y = (v, F) => Array.isArray(v) && Array.isArray(F) ? v.join(" ") === F.join(" ") : v === F;
  return {
    update(v) {
      const F = c;
      c = { ...c, ...v };
      const D = (B) => B in v && !y(F[B], c[B]);
      if (D("view")) {
        const B = It(r, c.view);
        w(B >= 0 ? B : 0, { select: null, focus: null, follow: !1 });
        return;
      }
      if (D("outline") && (h.navigatorHidden = null), ["language", "show", "highlight", "outline", "narrowAt", "headings", "wheelPans", "elementId", "prefix"].some(D) && w(l, { select: h.selected, focus: null, follow: !1, keepView: !0 }), "selected" in v)
        if (c.selected === null)
          h.selected !== null && f.clear();
        else {
          const { nodes: B } = r[l], ae = Se(B, c.selected);
          ae >= 0 && B[ae].id !== h.selected && f.select(c.selected);
        }
    },
    destroy: () => f.teardown()
  };
}
function Jn(e, t, n, a, r, s, c, h, f) {
  const { document: l } = c, u = Wt(f.language ?? t.language), { elementId: C, prefix: w } = f, G = n[a], y = G.nodes, v = ln(y, f.show), F = dn(G.outline, v), D = _t(t), rt = en(t), B = tn(t), ae = y.map((i) => nn(i, rt, B)), Dt = Tt(f.language ?? t.language), X = C === null ? null : on(C, n), Ot = (i) => X?.write(y[i].id) ?? null, at = (i, o, d) => p(l, f.headings ? i === 1 ? "h1" : "h2" : "p", o, d), Oe = (i, o = !1) => Un(n, i, o), he = [], b = (i, o, d, m) => {
    i.addEventListener(o, d, m), he.push(() => i.removeEventListener(o, d, m));
  }, Ee = p(l, "header", "afv-bar");
  Ee.setAttribute("part", "toolbar");
  const ot = at(1, "afv-title", G.title), pe = p(l, "div", "afv-tools");
  pe.setAttribute("role", "group"), pe.setAttribute("aria-label", u.toolbar);
  const oe = K(l, u.navigator, u.navigator, "afv-navigator-toggle"), st = K(l, u.zoomOut, "−", "afv-zoom-out"), lt = K(l, u.zoomIn, "+", "afv-zoom-in"), ct = K(l, u.fit, u.fit, "afv-fit"), dt = p(l, "output", "afv-zoom-level"), ut = [
    [u.panLeft, "←", "afv-pan-left", 1, 0],
    [u.panUp, "↑", "afv-pan-up", 0, 1],
    [u.panDown, "↓", "afv-pan-down", 0, -1],
    [u.panRight, "→", "afv-pan-right", -1, 0]
  ].map(([i, o, d, m, g]) => ({ made: K(l, i, o, d), dx: m, dy: g })), je = K(l, u.dark, u.dark, "afv-dark"), ie = D.length > 0 ? K(l, u.glossary, u.glossary, "afv-glossary-toggle") : null;
  pe.append(oe, ...ie ? [ie] : [], st, lt, ct, dt, ...ut.map((i) => i.made), je);
  let Y = null;
  if (n.length > 1) {
    const i = p(l, "label", "afv-view");
    Y = p(l, "select", "afv-view-picker"), Y.id = `${w}view`, i.htmlFor = Y.id, i.append(p(l, "span", "afv-view-label", u.view), Y), n.forEach((o, d) => {
      const m = p(l, "option", "", o.title);
      m.value = String(d), m.selected = d === a, Y.append(m);
    }), Ee.append(ot, i, pe);
  } else Ee.append(ot, pe);
  const me = p(l, "div", "afv-body"), M = p(l, "nav", "afv-navigator");
  M.id = `${w}navigator`, M.setAttribute("part", "outline");
  const Fe = at(2, "afv-navigator-title", u.navigator);
  Fe.id = `${w}navigator-title`, M.setAttribute("aria-labelledby", Fe.id), oe.setAttribute("aria-controls", M.id), oe.setAttribute("aria-pressed", "true");
  const q = p(l, "ul", "afv-tree");
  q.setAttribute("role", "tree"), q.setAttribute("aria-labelledby", Fe.id), M.append(Fe, q);
  const S = p(l, "div", "afv-stage");
  S.setAttribute("part", "diagram"), S.tabIndex = 0, S.setAttribute("role", "region"), S.setAttribute("aria-label", _(u.drawing, { title: G.title }));
  const H = p(l, "aside", "afv-details");
  H.id = `${w}details`, H.setAttribute("part", "details"), H.setAttribute("aria-label", u.details), H.setAttribute("aria-live", "polite"), H.hidden = !0;
  const se = p(l, "p", "afv-status");
  se.setAttribute("role", "status");
  const Pe = p(l, "p", "afv-hidden-text", u.hint);
  Pe.id = `${w}hint`, q.setAttribute("aria-describedby", Pe.id);
  const Be = p(l, "p", "afv-hidden-text", u.panHint);
  Be.id = `${w}pan-hint`, S.setAttribute("aria-describedby", Be.id);
  const $ = D.length > 0 ? p(l, "section", "afv-glossary") : null;
  $?.setAttribute("part", "glossary");
  const R = p(l, "div", "afv-tip");
  R.id = `${w}tip`, R.setAttribute("aria-live", "polite"), R.hidden = !0, me.append(S, H, M, ...$ ? [$] : []), me.classList.toggle("afv-has-glossary", $ !== null), e.replaceChildren(Ee, me, se, Pe, Be, R);
  const O = Rt(l, G.drawing, w);
  if (!O)
    return nt(e, { refused: "format" }, f.language ?? t.language), { teardown: () => {
    }, select: () => {
    }, clear: () => {
    } };
  const ke = (G.drawing.attributes.viewBox ?? "0 0 1 1").split(/\s+/).map(Number);
  O.setAttribute("width", "100%"), O.setAttribute("height", "100%"), O.setAttribute("preserveAspectRatio", "xMinYMin meet"), S.append(O);
  const ge = l.createElementNS(J, "g");
  ge.setAttribute("class", "afv-marks"), ge.setAttribute("aria-hidden", "true");
  const jt = new Set(f.highlight.map((i) => Se(y, i)).filter((i) => i >= 0 && v[i]));
  for (const i of jt) {
    const o = l.createElementNS(J, "rect");
    o.setAttribute("class", "afv-highlight");
    const [d, m, g, A] = y[i].bounds;
    o.setAttribute("x", String(d - 6)), o.setAttribute("y", String(m - 6)), o.setAttribute("width", String(g + 12)), o.setAttribute("height", String(A + 12)), ge.append(o);
  }
  const xe = l.createElementNS(J, "g");
  xe.setAttribute("class", "afv-problem-marks"), xe.setAttribute("aria-hidden", "true"), y.forEach((i, o) => {
    const { worst: d } = ae[o];
    !d || !v[o] || !Array.isArray(i.mark) || xe.append(_n(l, i.mark, d));
  }), O.append(xe);
  const Ne = l.createElementNS(J, "rect");
  Ne.setAttribute("class", "afv-selection afv-hide");
  const Ie = l.createElementNS(J, "rect");
  Ie.setAttribute("class", "afv-ring afv-hide"), ge.append(Ne, Ie), O.append(ge);
  const le = l.createElementNS(J, "g");
  le.setAttribute("class", "afv-hits"), le.setAttribute("aria-hidden", "true");
  const ft = (i, o, d) => {
    const m = l.createElementNS(J, "rect");
    m.setAttribute("class", `afv-hit ${o}`);
    const [g, A, E, I] = i;
    m.setAttribute("x", String(g)), m.setAttribute("y", String(A)), m.setAttribute("width", String(Math.max(0, E))), m.setAttribute("height", String(Math.max(0, I))), Object.assign(m.dataset, d), le.append(m);
  };
  y.forEach((i, o) => {
    if (v[o]) {
      if (i.opens && Oe(i.opens.package, i.opens.architecture) >= 0)
        for (const d of i.opens.areas ?? []) ft(d, "afv-hit-open", { open: String(o) });
      (i.terms ?? []).forEach((d, m) => {
        D[d.term] && ft(d.area, "afv-hit-term", { termOf: String(o), use: String(m) });
      });
    }
  }), O.append(le);
  let x = { x: 0, y: 0, scale: 1 }, N = { width: 1, height: 1 }, ce = !0, V = F.length > 0 ? 0 : -1, Z = /* @__PURE__ */ new Set(), He = !1, Ae = null;
  const Pt = y.map((i) => O.querySelector(`[id="${CSS.escape(w + i.element)}"]`));
  y.forEach((i, o) => {
    const d = Pt[o];
    d && (d.dataset.node = String(o), v[o] || d.classList.add("afv-hide"));
  });
  const ze = O.querySelector(".af-edges")?.children ?? null;
  if (ze && !v.every(Boolean)) {
    const i = cn(G.edges, ze.length, y, v);
    [...ze].forEach((o, d) => {
      i[d] || o.classList.add("afv-hide");
    });
  }
  const Q = F.map((i, o) => {
    const d = y[i.node], m = p(l, "li", i.reference ? "afv-row afv-reference" : "afv-row");
    m.setAttribute("role", "treeitem"), m.tabIndex = -1, m.dataset.row = String(o), m.dataset.node = String(i.node);
    const g = In(F, o);
    m.setAttribute("aria-level", String(i.level)), m.setAttribute("aria-posinset", String(g.position)), m.setAttribute("aria-setsize", String(g.size)), m.setAttribute("aria-selected", "false"), m.style.setProperty("--afv-level", String(i.level));
    const A = p(l, "span", "afv-row-toggle");
    A.setAttribute("aria-hidden", "true");
    const E = On(d), I = p(l, "span", "afv-row-label afv-case-text");
    if (E && (I.title = E), I.append(p(l, "span", "afv-hidden-text", `${Dn(u, d, ae[i.node].worst)} `)), i.reference) {
      const P = p(l, "span", "", "↪ ");
      P.setAttribute("aria-hidden", "true"), I.append(P, E, p(l, "span", "afv-hidden-text", ` (${u.reference})`));
    } else I.append(E);
    return m.append(A, I, p(l, "span", "afv-row-meta af-mono", Ze(d))), m;
  });
  q.append(...Q);
  const Ce = (i, o, d) => {
    if (!o) {
      i.classList.add("afv-hide");
      return;
    }
    const [m, g, A, E] = o;
    i.setAttribute("x", String(m - d)), i.setAttribute("y", String(g - d)), i.setAttribute("width", String(A + 2 * d)), i.setAttribute("height", String(E + 2 * d)), i.classList.remove("afv-hide");
  }, Ge = () => {
    O.setAttribute("viewBox", Wn(x, N)), dt.textContent = _(u.zoomLevel, { percent: Math.round(x.scale * 100) });
  }, j = (i, o = !1) => {
    x = i, ce = o, s.view = x, s.fitted = ce, Ge();
  }, Me = (i) => y[i].bounds, we = () => {
    const i = new Set(it(F, Z));
    Q.forEach((o, d) => {
      o.hidden = !i.has(d), fe(F, d) && o.setAttribute("aria-expanded", String(!Z.has(d))), o.tabIndex = d === V ? 0 : -1;
    }), Ce(Ie, He && V >= 0 ? Me(F[V].node) : null, 5);
  }, ht = (i) => {
    const o = Q[i];
    if (!o || M.hidden) return;
    const d = M.getBoundingClientRect(), m = o.getBoundingClientRect();
    m.top < d.top ? M.scrollTop -= d.top - m.top + 4 : m.bottom > d.bottom && (M.scrollTop += m.bottom - d.bottom + 4);
  }, ee = (i, o, d, m = "") => {
    i.append(p(l, "dt", "", o), p(l, "dd", m, d));
  }, Bt = (i) => {
    const o = y[i], d = p(l, "div", "afv-details-head"), m = p(l, "h2", "afv-details-title", [tt(u, o), Ze(o)].filter(Boolean).join(" ")), g = K(l, u.close, "×", "afv-close");
    g.addEventListener("click", () => be(!0)), d.append(m, g);
    const A = p(l, "dl", "afv-details-list");
    if (ee(A, u.kind, tt(u, o)), o.identifier && ee(A, u.identifier, o.identifier, "afv-case-text af-mono"), o.name && ee(A, u.name, o.name, "afv-case-text"), o.statement) {
      const W = p(l, "dd", "afv-case-text afv-description");
      for (const T of rn(o.statement, o.terms)) {
        const St = typeof T == "string" ? void 0 : D[T.use.term];
        if (typeof T == "string" || !St) {
          W.append(typeof T == "string" ? T : T.text);
          continue;
        }
        const z = p(l, "button", "afv-term", T.text);
        z.type = "button", z.setAttribute("aria-expanded", "false"), z.setAttribute("aria-controls", R.id), z.addEventListener("click", () => k === z ? ne(!1) : Ue(St, z, z)), z.addEventListener("keydown", (Et) => {
          Et.key === "Escape" && k === z && (Et.stopPropagation(), ne(!0));
        }), W.append(z);
      }
      A.append(p(l, "dt", "", u.statement), W);
    }
    o.away && ee(A, u.module, o.away.module, "afv-case-text"), o.sacm && (ee(A, u.sacmClass, o.sacm.class, "afv-literal"), o.sacm.declaration && ee(A, u.declaration, o.sacm.declaration, "afv-literal"), ee(A, u.sacmId, o.id, "afv-literal"));
    const E = [
      o.undeveloped && u.undeveloped,
      o.supportedByContract && u.supportedByContract,
      o.uninstantiated && u.uninstantiated,
      o.public && u.public
    ].filter(
      (W) => typeof W == "string"
    );
    E.length > 0 && ee(A, u.marks, E.join(", "));
    const I = (Array.isArray(o.locations) ? o.locations : []).filter((W) => typeof W == "string");
    I.length > 0 && A.append(p(l, "dt", "", u.location));
    for (const W of I) {
      const T = p(l, "dd", "afv-location-value");
      T.append(Nn(l, W)), A.append(T);
    }
    const P = [d, A], de = ae[i];
    de.problems.length > 0 && P.push(Yn(l, u, Dt, de.problems)), de.findings.length > 0 && P.push(Zn(l, u, de.findings));
    const ue = o.opens ? Oe(o.opens.package, o.opens.architecture) : -1;
    if (o.opens && ue >= 0) {
      const W = K(l, _(u.openModule, { module: n[ue].module?.identifier ?? "" }), _(u.openModule, { module: n[ue].module?.identifier ?? "" }), "afv-open-module"), T = o.opens.select ?? null;
      W.addEventListener("click", () => h(ue, { select: T, focus: "tree", follow: !1 })), P.push(W);
    }
    H.replaceChildren(...P), H.hidden = !1;
  }, be = (i) => {
    H.hidden || (ne(!1), H.hidden = !0, i && V >= 0 && Q[V].focus({ preventScroll: !0 }));
  };
  let k = null, ye = !1, $e = 0;
  const te = () => {
    c.window.clearTimeout($e), $e = 0;
  };
  he.push(te);
  const Ue = (i, o, d, m = !1) => {
    te(), k && k !== d && k instanceof HTMLElement && k.setAttribute("aria-expanded", "false"), k = d, ye = m;
    const g = Ft(i), E = [p(l, "p", "afv-tip-term afv-reader-text", g)];
    g !== i.value && E.push(p(l, "p", "afv-tip-value afv-reader-text", i.value)), E.push(p(l, "p", i.definition ? "afv-tip-definition afv-reader-text" : "afv-tip-definition afv-tip-none", i.definition ?? u.noDefinition)), R.replaceChildren(...E), R.hidden = !1, d instanceof HTMLElement && d.setAttribute("aria-expanded", "true");
    const I = o.getBoundingClientRect(), P = R.offsetWidth, de = R.offsetHeight, ue = c.window.innerWidth, W = Math.max(8, Math.min(I.left, ue - P - 8)), T = qn(I, de, c.window.innerHeight);
    R.style.left = `${Math.round(W)}px`, R.style.top = `${Math.round(T)}px`;
  }, ne = (i) => {
    if (te(), !k) return;
    const o = k;
    k = null, ye = !1, R.hidden = !0, R.replaceChildren(), o instanceof HTMLElement && (o.setAttribute("aria-expanded", "false"), i && o.focus());
  }, pt = (i) => {
    const o = Number(i.dataset.termOf), d = y[o]?.terms?.[Number(i.dataset.use)], m = d ? D[d.term] : void 0;
    return m ? { term: m, node: o } : null;
  };
  b(le, "pointerover", (i) => {
    const o = i.target.closest?.(".afv-hit-term");
    if (!o || i.pointerType === "touch") return;
    if (k === o) {
      te();
      return;
    }
    if (k && !ye) return;
    const d = pt(o);
    d && (te(), $e = c.window.setTimeout(() => Ue(d.term, o, o, !0), Pn));
  });
  const mt = () => {
    if (!ye) {
      te();
      return;
    }
    te(), $e = c.window.setTimeout(() => ne(!1), Bn);
  };
  b(le, "pointerout", (i) => {
    i.target.closest?.(".afv-hit-term") && mt();
  }), b(R, "pointerenter", () => {
    ye && te();
  }), b(R, "pointerleave", mt), b(c.document, "keydown", (i) => {
    i.key !== "Escape" || !k || (i.stopPropagation(), ne(k instanceof HTMLElement && c.root.activeElement === k));
  }), b(c.document, "pointerdown", (i) => {
    if (!k) return;
    const o = i.composedPath()[0] ?? i.target;
    R.contains(o) || o === k || k instanceof HTMLElement && k.contains(o) || ne(!1);
  });
  const re = (i, o = !1, d = !1, m = !1) => {
    if (!v[i]) return;
    s.selected = y[i].id;
    const g = Mn(F, Z, i);
    if (g && (Z = g.folded, o || (V = g.row)), Q.forEach((A, E) => A.setAttribute("aria-selected", String(E === g?.row))), we(), g && ht(g.row), Ce(Ne, Me(i), 3), Bt(i), se.textContent = "", X && !m) {
      const A = c.window.location, E = Ot(i) ?? "";
      A.hash !== E && c.window.history.replaceState(null, "", E || `${A.pathname}${A.search}`);
    }
    d && f.onSelect?.({ node: y[i], name: sn(y, i), view: G }), c.window.requestAnimationFrame(() => {
      Re(), j(Nt(x, Me(i), N));
    });
  }, Ht = (i) => {
    V = i, we(), Q[i].focus({ preventScroll: !0 }), ht(i), j(Nt(x, Me(F[i].node), N));
  };
  b(q, "keydown", (i) => {
    if (!(V < 0))
      if (Cn(i.key)) {
        i.preventDefault();
        const o = Gn(F, Z, V, i.key);
        Z = o.folded, Ht(o.at);
      } else i.key === "Enter" || i.key === " " ? (i.preventDefault(), re(F[V].node, !0, !0)) : i.key === "Escape" && (k ? ne(!1) : be(!0));
  }), b(q, "click", (i) => {
    const o = i.target.closest?.("[role=treeitem]");
    if (!o) return;
    const d = Number(o.dataset.row);
    if (i.target.closest(".afv-row-toggle") && fe(F, d)) {
      const m = $n(F, Z, d, V);
      Z = m.folded, V = m.at, we();
      return;
    }
    V = d, o.focus({ preventScroll: !0 }), re(F[d].node, !0, !0);
  }), b(q, "focusin", (i) => {
    He = !0;
    const o = i.target.closest?.("[role=treeitem]");
    o && (V = Number(o.dataset.row)), we();
  }), b(q, "focusout", () => {
    He = !1, Ce(Ie, null, 0);
  }), b(S, "keydown", (i) => {
    if (i.target !== S) return;
    const d = { ArrowLeft: [1, 0], ArrowRight: [-1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }[i.key];
    d ? (i.preventDefault(), j(We(x, d[0] * N.width * Le, d[1] * N.height * Le))) : i.key === "+" || i.key === "=" ? j(ve(x, Ve, { x: N.width / 2, y: N.height / 2 })) : i.key === "-" ? j(ve(x, 1 / Ve, { x: N.width / 2, y: N.height / 2 })) : i.key === "Escape" && (k ? ne(!1) : be(!1));
  }), b(H, "keydown", (i) => {
    i.key === "Escape" && !k && be(!0);
  });
  let L = null;
  b(S, "pointerdown", (i) => {
    i.button === 0 && (L = { id: i.pointerId, x: i.clientX, y: i.clientY, dragging: !1 });
  }), b(S, "pointermove", (i) => {
    if (!L || L.id !== i.pointerId) return;
    const o = i.clientX - L.x, d = i.clientY - L.y;
    !L.dragging && Math.hypot(o, d) < jn || (L.dragging || (L.dragging = !0, S.setPointerCapture?.(i.pointerId), S.classList.add("afv-dragging")), j(We(x, o, d)), L.x = i.clientX, L.y = i.clientY);
  });
  const gt = (i) => {
    if (!L || L.id !== i.pointerId) return;
    const o = L.dragging;
    if (L = null, S.classList.remove("afv-dragging"), o || i.type === "pointercancel") return;
    const d = i.target, m = d.closest?.(".afv-hit-open");
    if (m) {
      const I = y[Number(m.dataset.open)]?.opens, P = I ? Oe(I.package, I.architecture) : -1;
      if (I && P >= 0) {
        h(P, { select: I.select ?? null, focus: "tree", follow: !1 });
        return;
      }
    }
    const g = d.closest?.(".afv-hit-term"), A = g ? pt(g) : null;
    if (g && A) {
      re(A.node, !1, !0), Ue(A.term, g, g);
      return;
    }
    const E = d.closest?.("[data-node]");
    E && re(Number(E.dataset.node), !1, !0);
  };
  b(S, "pointerup", gt), b(S, "pointercancel", gt), b(
    S,
    "wheel",
    (i) => {
      const o = i.ctrlKey || i.metaKey;
      if (!o && (!f.wheelPans || me.scrollHeight > me.clientHeight)) return;
      i.preventDefault();
      const d = S.getBoundingClientRect(), m = i.deltaMode === 1 ? 16 : i.deltaMode === 2 ? N.height : 1;
      j(o ? ve(x, Math.exp(-i.deltaY * m * 2e-3), { x: i.clientX - d.left, y: i.clientY - d.top }) : We(x, -i.deltaX * m, -i.deltaY * m));
    },
    { passive: !1 }
  );
  const At = () => ({ x: N.width / 2, y: N.height / 2 });
  b(lt, "click", () => j(ve(x, Ve, At()))), b(st, "click", () => j(ve(x, 1 / Ve, At()))), b(ct, "click", () => j(Je(ke, N), !0));
  for (const i of ut)
    b(i.made, "click", () => j(We(x, i.dx * N.width * Le, i.dy * N.height * Le)));
  if (b(oe, "click", () => {
    M.hidden = !M.hidden, s.navigatorHidden = M.hidden, oe.setAttribute("aria-pressed", String(!M.hidden)), c.window.requestAnimationFrame(() => Re());
  }), M.hidden = s.navigatorHidden ?? f.outline === "none", oe.setAttribute("aria-pressed", String(!M.hidden)), ie && $ && ($.id = `${w}glossary`, ie.setAttribute("aria-controls", $.id), $.hidden = s.glossaryHidden, ie.setAttribute("aria-pressed", String(!$.hidden)), b(ie, "click", () => {
    $.hidden = !$.hidden, s.glossaryHidden = $.hidden, ie.setAttribute("aria-pressed", String(!$.hidden)), c.window.requestAnimationFrame(() => Re());
  })), Y) {
    const i = Y;
    b(i, "change", () => {
      const o = Number(i.value);
      o === a || !n[o] || h(o, { select: null, focus: "picker", follow: !1 });
    });
  }
  const Xe = () => je.setAttribute("aria-pressed", String(c.theme.isDark()));
  if (b(je, "click", () => {
    c.theme.toggle(), Xe();
  }), he.push(c.theme.watch(Xe)), Xe(), $) {
    const i = p(l, "h2", "afv-glossary-title", u.glossary);
    i.id = `${w}glossary-title`, $.setAttribute("aria-labelledby", i.id);
    const o = p(l, "dl", "afv-glossary-list");
    for (const d of D) {
      const m = Ft(d), g = p(l, "dt", "afv-glossary-term afv-reader-text", m);
      m !== d.value && g.append(" ", p(l, "span", "afv-glossary-value", `(${d.value})`)), o.append(g, p(l, "dd", d.definition ? "afv-reader-text" : "afv-tip-none", d.definition ?? u.noDefinition));
    }
    $.append(i, o);
  }
  const wt = () => {
    if (!X) return;
    const i = X.read(c.window.location.hash);
    if (i === null) return;
    if (typeof i != "string") {
      se.textContent = _(u.noSuchNode, { name: i.missing });
      return;
    }
    const o = y.findIndex((d) => d.id === i);
    if (o >= 0 && !v[o]) {
      se.textContent = _(u.noSuchNode, { name: c.window.location.hash.slice(1) });
      return;
    }
    if (o < 0) {
      const d = Xn(n, i);
      d >= 0 && d !== a && h(d, { select: i, focus: null, follow: !1 });
      return;
    }
    re(o);
  };
  X && b(c.window, "hashchange", wt);
  const bt = () => e.classList.toggle("afv-below", f.outline === "below" || f.narrowAt !== null && e.clientWidth <= f.narrowAt), Re = () => {
    bt();
    const i = { width: Math.max(1, S.clientWidth), height: Math.max(1, S.clientHeight) };
    i.width === N.width && i.height === N.height || (N = i, ce && (x = Je(ke, N), s.view = x), Ae || Ge());
  }, qe = new ResizeObserver(() => Re());
  qe.observe(S), qe.observe(e), he.push(() => qe.disconnect()), b(c.window, "beforeprint", () => {
    Ae = x;
    const [i, o, d, m] = ke;
    O.setAttribute("viewBox", `${i} ${o} ${d} ${m}`);
  }), b(c.window, "afterprint", () => {
    Ae && (x = Ae), Ae = null, Ge();
  }), bt(), N = { width: Math.max(1, S.clientWidth), height: Math.max(1, S.clientHeight) };
  const yt = r.keepView === !0 ? s.view : null;
  ce = yt === null || s.fitted, x = ce ? Je(ke, N) : yt, s.view = x, s.fitted = ce, Ge(), we();
  const vt = (i) => {
    const o = Se(y, i);
    o >= 0 && re(o, !1, !1, !0);
  }, zt = X ? c.window.location.hash : "";
  if (r.follow && X && X.read(zt) !== null) wt();
  else if (r.select !== null) {
    const i = y.findIndex((o) => o.id === r.select);
    i >= 0 && re(i, !1, !1, r.keepView === !0);
  } else if (r.follow && f.selected !== null) vt(f.selected);
  else if (!r.follow) {
    se.textContent = "";
    const i = c.window.location;
    X && i.hash.startsWith(`#${C}.`) && c.window.history.replaceState(null, "", `${i.pathname}${i.search}`);
  }
  return r.focus === "picker" ? Y?.focus() : r.focus === "tree" && V >= 0 && Q[V].focus({ preventScroll: !0 }), {
    teardown: () => {
      for (const i of he.splice(0)) i();
      e.replaceChildren();
    },
    select: vt,
    clear: () => {
      s.selected = null, Q.forEach((i) => i.setAttribute("aria-selected", "false")), Ce(Ne, null, 3), be(!1);
    }
  };
}
function _n(e, t, n) {
  const [a, r] = t.map((h) => Number.isFinite(h) ? h : 0), s = e.createElementNS(J, "g");
  s.setAttribute("class", `afv-problem-mark afv-${n}`);
  const c = (h, f) => {
    const l = e.createElementNS(J, h);
    for (const [u, C] of Object.entries(f)) l.setAttribute(u, String(C));
    s.append(l);
  };
  return n === "error" ? (c("circle", { class: "afv-mark-ground", cx: a, cy: r, r: 8 }), c("path", { class: "afv-mark-glyph", d: `M${a - 3.2} ${r - 3.2}L${a + 3.2} ${r + 3.2}M${a + 3.2} ${r - 3.2}L${a - 3.2} ${r + 3.2}` })) : (c("path", { class: "afv-mark-ground", d: `M${a} ${r - 8}L${a + 8.5} ${r + 7}L${a - 8.5} ${r + 7}Z` }), c("path", { class: "afv-mark-glyph", d: `M${a} ${r - 3}L${a} ${r + 1.5}M${a} ${r + 4.2}L${a} ${r + 4.3}` })), s;
}
function Yn(e, t, n, a) {
  const r = p(e, "section", "afv-problems"), s = p(e, "ul", "afv-issue-list");
  for (const c of a) {
    const h = p(e, "li", `afv-problem afv-${c.severity}`), f = An(
      {
        code: c.code,
        arguments: c.arguments,
        elements: c.elements.map((l) => ({ id: String(l.id), identifier: l.identifier ?? null, kind: l.kind ?? null }))
      },
      n
    );
    h.append(
      p(e, "span", "afv-severity", c.severity === "error" ? t.error : t.warning),
      p(e, "span", "afv-issue-text afv-reader-text", f),
      p(e, "span", "afv-issue-meta afv-literal", [c.code, c.requirement].filter(Boolean).join(" · "))
    ), s.append(h);
  }
  return r.append(p(e, "h3", "afv-section-title", t.problems), s), r;
}
function Zn(e, t, n) {
  const a = p(e, "section", "afv-findings"), r = p(e, "ul", "afv-issue-list");
  for (const s of n) {
    const c = p(e, "li", "afv-finding"), h = p(e, "p", "afv-finding-head", _(t.finding, { id: s.id }));
    s.stale === !0 && h.append(" ", p(e, "span", "afv-finding-stale", `(${t.stale})`));
    const f = p(e, "ul", "afv-guidelines");
    for (const l of s.guidelines) {
      if (typeof l?.id != "string") continue;
      const u = p(e, "li", "");
      u.append(p(e, "span", "afv-literal", l.id)), typeof l.title == "string" && l.title !== "" && u.append(" ", p(e, "span", "afv-reader-text", l.title)), f.append(u);
    }
    if (c.append(h, f, p(e, "p", "afv-issue-text afv-reader-text", s.problem)), typeof s.repair == "string" && s.repair !== "") {
      const l = p(e, "dl", "afv-finding-repair");
      l.append(p(e, "dt", "", t.repair), p(e, "dd", "afv-reader-text", s.repair)), c.append(l);
    }
    r.append(c);
  }
  return a.append(p(e, "h3", "afv-section-title", t.findings), r), a;
}
const Ct = "af-diagram", Qn = ["src", "view", "show", "highlight", "selected", "outline", "theme", "lang"], ei = "af-diagram-1.css";
function ti(e) {
  return typeof e == "string" && e.length < 300 && /\.woff2$/i.test(e) && !/[/\\]/.test(e) && !e.startsWith(".");
}
function ni(e, t) {
  return Array.isArray(e.fonts) ? e.fonts.filter((n) => n && ["sans", "sansJp", "mono"].includes(n.family) && (n.weight === 400 || n.weight === 600) && ti(n.file)).map((n) => ({ ...n, url: new URL(encodeURIComponent(n.file), t).href })) : [];
}
function ii(e) {
  const t = (n) => `'${n}'`;
  return {
    sans: [t(e.sans), t(e.sansJp), "system-ui", "sans-serif"].join(","),
    mono: [t(e.mono), t(e.sans), t(e.sansJp), "ui-monospace", "monospace"].join(",")
  };
}
function ri(e) {
  const t = (e ?? "").trim().toLowerCase();
  return t === "below" || t === "none" ? t : "beside";
}
function ai(e) {
  return e === "light" || e === "dark" ? e : null;
}
let _e = null;
const Ye = /* @__PURE__ */ new Map(), Gt = /* @__PURE__ */ new Map();
let Mt = 0, Te = 0;
function oi() {
  return _e ??= fetch(new URL(ei, import.meta.url)).then((e) => {
    if (!e.ok) throw new Error(String(e.status));
    return e.text();
  }).then((e) => {
    const t = new CSSStyleSheet();
    return t.replaceSync(e), t;
  }).catch((e) => {
    throw _e = null, e;
  }), _e;
}
function si(e) {
  let t = Ye.get(e);
  return t || (t = fetch(e, { credentials: "same-origin" }).then((n) => n.ok ? n.text() : Promise.reject(new Error(String(n.status)))).then((n) => Xt(n)), t.catch(() => Ye.delete(e)), Ye.set(e, t)), t;
}
function li(e, t) {
  const n = ni(t, import.meta.url), a = n.map((s) => `${s.family} ${s.weight} ${s.url}`).join(`
`);
  let r = Gt.get(a);
  if (!r) {
    Te += 1;
    const s = { sans: `af-diagram-${Te}-sans`, sansJp: `af-diagram-${Te}-sans-jp`, mono: `af-diagram-${Te}-mono` }, c = n.map((h) => {
      const f = new FontFace(s[h.family], `url("${h.url}") format("woff2")`, { weight: String(h.weight), style: "normal" });
      return e.fonts.add(f), f.load().catch(() => null);
    });
    r = Promise.all(c).then(() => {
      const { sans: h, mono: f } = ii(s), l = new CSSStyleSheet();
      return l.replaceSync(`:host{--afv-sans:${h};--afv-mono:${f}}`), l;
    }), Gt.set(a, r);
  }
  return r;
}
class ci extends HTMLElement {
  // The id too, which names the element in links (DX21).
  static observedAttributes = [...Qn, "id"];
  #i;
  #t;
  #l;
  #e = null;
  /** Which load is the latest: one that ends after another began is dropped. */
  #r = 0;
  /** Set while the element writes `selected` itself, which is the reader's choice, not the page's. */
  #a = !1;
  #o = /* @__PURE__ */ new Set();
  #n = null;
  constructor() {
    super(), this.#i = this.attachShadow({ mode: "open" }), Mt += 1, this.#l = `af-diagram-${Mt}-`, this.#t = this.ownerDocument.createElement("div"), this.#t.className = "af-viewer", this.#i.append(this.#t);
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
    this.#r += 1, this.#e?.destroy(), this.#e = null, this.#n?.removeEventListener("change", this.#s), this.#n = null;
  }
  attributeChangedCallback(t, n, a) {
    n === a || !this.isConnected || (t === "src" ? this.#d() : t === "theme" ? this.#s() : t === "selected" ? this.#a || this.#e?.update({ selected: a }) : this.#e?.update(this.#c()));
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
      outline: ri(this.getAttribute("outline")),
      narrowAt: 760,
      headings: !1,
      wheelPans: !1,
      onSelect: (t) => this.#u(t)
    };
  }
  /** The reader chose a node: written to `selected`, and told to the page. */
  #u({ node: t, name: n, view: a }) {
    this.#a = !0;
    try {
      this.setAttribute("selected", n);
    } finally {
      this.#a = !1;
    }
    const r = { id: t.id, identifier: t.identifier, name: t.name ?? null, kind: t.kind, selected: n, view: a.module?.id ?? null };
    t.sacm && (r.sacm = { ...t.sacm }), this.dispatchEvent(new CustomEvent("af-select", { detail: r, bubbles: !0, composed: !0 }));
  }
  /** The page as the viewer holds it: the element's shadow root, and light and dark as its `theme` chooses. */
  #f() {
    const t = this.ownerDocument, n = {
      isDark: () => {
        const a = ai(this.getAttribute("theme"));
        return a === null ? this.#n?.matches ?? !1 : a === "dark";
      },
      toggle: () => this.setAttribute("theme", n.isDark() ? "light" : "dark"),
      watch: (a) => (this.#o.add(a), () => this.#o.delete(a))
    };
    return { window: t.defaultView ?? window, document: t, root: this.#i, theme: n };
  }
  async #d() {
    const t = ++this.#r;
    this.#e?.destroy(), this.#e = null;
    const n = () => this.getAttribute("lang") ?? (this.ownerDocument.documentElement.lang || "en"), a = this.getAttribute("src");
    if (a === null || a.trim() === "") {
      this.#t.replaceChildren();
      return;
    }
    const r = this.ownerDocument;
    try {
      const s = new URL(a, r.baseURI).href, [c, h] = await Promise.all([oi(), si(s)]);
      if (t !== this.#r) return;
      if (this.#i.adoptedStyleSheets = [c], qt(h)) {
        nt(this.#t, h, n());
        return;
      }
      const f = await li(r, h);
      if (t !== this.#r) return;
      this.#i.adoptedStyleSheets = [c, f], this.#e = Kn(this.#t, h, this.#f(), this.#c());
    } catch {
      if (t !== this.#r) return;
      nt(this.#t, { refused: "load" }, n());
    }
  }
}
function di(e = customElements) {
  return e.get(Ct) ? !1 : (e.define(Ct, ci), !0);
}
di();
export {
  Qn as ATTRIBUTES,
  ci as AfDiagram,
  Ct as TAG,
  ai as chosenTheme,
  di as define,
  ni as fontsOf,
  ti as isFontFile,
  ri as outlinePlace,
  ii as stacks
};