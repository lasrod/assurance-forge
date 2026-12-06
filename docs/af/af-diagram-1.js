const Ht = "af-diagram";
function Ze(e) {
  return e.module ? `[${e.module}]${e.identifier}` : e.identifier;
}
const ae = (e) => typeof e == "object" && e !== null && !Array.isArray(e);
function zt(e) {
  let t;
  try {
    t = JSON.parse(e);
  } catch {
    return { refused: "format" };
  }
  return !ae(t) || t.format !== Ht ? { refused: "format" } : typeof t.version != "number" ? { refused: "format" } : t.version !== 1 ? { refused: "version", version: t.version } : !ae(t.drawing) || !Array.isArray(t.nodes) || !Array.isArray(t.outline) ? { refused: "format" } : t;
}
function Ut(e) {
  return "refused" in e;
}
function Xt(e) {
  return ae(e) && ae(e.drawing) && Array.isArray(e.nodes) && Array.isArray(e.outline) && typeof e.title == "string";
}
function Jt(e) {
  const t = Array.isArray(e.modules) ? e.modules.filter(Xt) : [];
  return [{ title: e.title, module: e.module, architecture: e.architecture, drawing: e.drawing, nodes: e.nodes, outline: e.outline, edges: e.edges }, ...t];
}
function Kt(e) {
  return Array.isArray(e.glossary) ? e.glossary.filter((t) => ae(t) && typeof t.value == "string") : [];
}
function _t(e) {
  return Array.isArray(e.problems) ? e.problems.map(
    (t) => ae(t) && typeof t.code == "string" && (t.severity === "error" || t.severity === "warning") && Array.isArray(t.arguments) && Array.isArray(t.elements) ? t : null
  ) : [];
}
function qt(e) {
  return Array.isArray(e.findings) ? e.findings.map(
    (t) => ae(t) && typeof t.id == "string" && typeof t.problem == "string" && Array.isArray(t.guidelines) ? t : null
  ) : [];
}
function Yt(e, t, i) {
  const r = (c, h) => Array.isArray(c) ? c.map((f) => Number.isInteger(f) ? h[f] : null).filter((f) => f != null) : [], a = { problems: r(e.problems, t), findings: r(e.findings, i) }, s = a.problems.some((c) => c.severity === "error") ? "error" : a.problems.length > 0 || a.findings.length > 0 ? "warning" : null;
  return { ...a, worst: s };
}
function Et(e) {
  return e.name?.trim() || e.value;
}
function Zt(e, t = []) {
  const i = t.filter((s) => Number.isInteger(s.start) && Number.isInteger(s.end) && s.start >= 0 && s.end > s.start && s.end <= e.length).sort((s, c) => s.start - c.start), r = [];
  let a = 0;
  for (const s of i)
    s.start < a || (s.start > a && r.push(e.slice(a, s.start)), r.push({ use: s, text: e.slice(s.start, s.end) }), a = s.end);
  return a < e.length && r.push(e.slice(a)), r;
}
function Qt(e) {
  const t = /* @__PURE__ */ new Set(), i = [];
  for (const r of e)
    for (const a of r.nodes)
      t.has(a.id) || (t.add(a.id), i.push(a));
  return i;
}
function Qe(e, t) {
  if (t === "") return -1;
  const i = e.map((a, s) => ({ node: a, index: s })).filter(({ node: a }) => a.identifier.trim() === t);
  if (i.length === 1) return i[0].index;
  const r = i.filter(({ node: a }) => !a.away);
  return r.length === 1 ? r[0].index : -1;
}
function en(e, t) {
  const i = t[0]?.nodes ?? [], r = t.length > 1 ? Qt(t) : i, a = (c) => {
    const h = c.startsWith("#") ? c.slice(1) : c, f = `${e}.`;
    if (!h.startsWith(f)) return null;
    let l;
    try {
      l = decodeURIComponent(h.slice(f.length));
    } catch {
      return { missing: h.slice(f.length) };
    }
    const u = Qe(r, l);
    if (u >= 0) return r[u].id;
    const G = Qe(i, l);
    return G >= 0 ? i[G].id : r.find((w) => w.id === l)?.id ?? { missing: l };
  };
  return { read: a, write: (c) => {
    const h = r.find((f) => f.id === c);
    if (!h) return null;
    for (const f of [h.identifier.trim(), c]) {
      if (f === "") continue;
      const l = `#${e}.${encodeURIComponent(f)}`;
      if (a(l) === c) return l;
    }
    return null;
  } };
}
function ve(e, t) {
  const i = t.trim();
  if (i === "") return -1;
  const r = Qe(e, i);
  if (r >= 0) return r;
  const a = e.findIndex((s) => s.module !== void 0 && Ze(s) === i);
  return a >= 0 ? a : e.findIndex((s) => s.id === i);
}
function tn(e, t) {
  const i = e[t], r = i.identifier.trim();
  return r !== "" && ve(e, r) === t ? r : i.id;
}
function Ft(e) {
  return (e ?? "").split(/[\s,]+/).filter(Boolean);
}
function nn(e, t) {
  if (t === null) return e.map(() => !0);
  const i = e.map(() => !1);
  for (const r of t) {
    const a = ve(e, r);
    a >= 0 && (i[a] = !0);
  }
  return i;
}
function an(e, t, i, r) {
  if (!Array.isArray(e) || e.length !== t) return Array.from({ length: t }, () => !0);
  const a = new Map(i.map((h, f) => [h.id, r[f]])), s = e.map((h) => !h.toRelationship && a.get(h.from) === !0 && a.get(h.to) === !0), c = /* @__PURE__ */ new Map();
  e.forEach((h, f) => {
    c.has(h.relationship) || c.set(h.relationship, f);
  });
  for (let h = !0; h; )
    h = !1, e.forEach((f, l) => {
      if (s[l] || !f.toRelationship) return;
      const u = c.get(f.to);
      a.get(f.from) === !0 && u !== void 0 && s[u] && (s[l] = !0, h = !0);
    });
  return s;
}
function rn(e, t) {
  if (t.every(Boolean)) return [...e];
  const i = [], r = [];
  for (const a of e)
    if (t[a.node]) {
      for (; r.length > 0 && r[r.length - 1] >= a.level; ) r.pop();
      i.push({ ...a, level: r.length + 1 }), r.push(a.level);
    }
  return i;
}
const on = {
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
}, sn = {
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
}, ln = {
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
}, Mt = { en: ", ", ja: "、" }, cn = {
  en: { identifier: "ID", name: "name", statement: "description" },
  ja: { identifier: "ID", name: "名前", statement: "説明" }
};
function dn(e, t) {
  return e.split(" ").filter(Boolean).map((i) => cn[t][i] ?? i).join(Mt[t]);
}
const un = /* @__PURE__ */ new Set(["error", "message", "reason", "detail", "label"]);
function Ke(e, t) {
  return e.identifier === null ? e.id : e.kind ? `${et[t][e.kind]} ${e.identifier}` : e.identifier;
}
function fn(e, t) {
  const i = t === "ja" ? sn : on, [r, a] = e.elements, s = (l) => e.arguments.find((u) => u.name === l)?.value.value, c = s("end"), h = hn(e, c !== void 0), f = i[h];
  if (f !== void 0) {
    const l = {
      a: r ? Ke(r, t) : "",
      b: a ? Ke(a, t) : "",
      kindA: et[t][r?.kind ?? "neutral"],
      kindB: et[t][a?.kind ?? "neutral"],
      all: e.elements.map((G) => Ke(G, t)).join(Mt[t]),
      identifier: r?.identifier ?? r?.id ?? "",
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
      differs: dn(String(s("differs") ?? ""), t),
      // The module that does not publish what an away element cites (AF-GSN-016).
      module: String(s("module") ?? ""),
      // The contract module whose top away goal cites a supported goal (AF-GSN-026).
      contract: String(s("contract") ?? "")
    }, u = f.replace(/\{(\w+)\}/g, (G, w) => l[w] ?? `{${w}}`);
    return e.code.startsWith("SACM-") ? kt(u, e) : u;
  }
  return kt(ln[t], e);
}
function hn(e, t) {
  const i = e.elements.length > 1;
  return (e.code === "AF-GSN-001" || e.code === "AF-GSN-025") && !i ? `${e.code}-self` : e.code === "AF-GSN-007" && i ? "AF-GSN-007-many" : e.code === "AF-VIEW-009" && t ? "AF-VIEW-009-end" : e.code === "AF-REG-003" && !e.arguments.some((r) => r.name === "name") ? "AF-REG-003-id" : (e.code === "AF-REVIEW-101" || e.code === "AF-REVIEW-102") && e.arguments.some((r) => r.name === "client") ? `${e.code}-agent` : e.code;
}
function kt(e, t) {
  const i = t.arguments.filter((r) => !un.has(r.name)).filter((r) => r.value.type === "count" || r.value.value.length <= 80).map((r) => `${r.name}: ${String(r.value.value)}`);
  return i.length > 0 ? `${e} (${i.join(", ")})` : e;
}
const pn = "http://www.w3.org/2000/svg", mn = "http://www.w3.org/XML/1998/namespace", gn = /* @__PURE__ */ new Set(["svg", "g", "title", "desc", "rect", "circle", "ellipse", "line", "polyline", "polygon", "path", "text", "tspan"]);
function An(e) {
  const t = e.toLowerCase();
  return t.startsWith("on") || t === "style" || t === "href" || t === "xmlns" ? !1 : t.includes(":") ? t === "xml:lang" || t === "xml:space" : /^[a-z][a-z0-9-]*$/.test(t);
}
function wn(e) {
  return gn.has(e);
}
const bn = /* @__PURE__ */ new Set(["aria-labelledby", "aria-describedby"]);
function $t(e, t, i) {
  if (!wn(t.name)) return null;
  const r = e.createElementNS(pn, t.name);
  for (const [a, s] of Object.entries(t.attributes))
    An(a) && (a === "id" ? r.setAttribute("id", i + s) : bn.has(a) ? r.setAttribute(a, s.split(/\s+/).filter(Boolean).map((c) => i + c).join(" ")) : a.startsWith("xml:") ? r.setAttributeNS(mn, a, s) : r.setAttribute(a, s));
  for (const a of t.children)
    if (typeof a == "string") r.append(e.createTextNode(a));
    else {
      const s = $t(e, a, i);
      s && r.append(s);
    }
  return r;
}
const yn = /* @__PURE__ */ new Set(["https:", "http:", "mailto:"]);
function vn(e) {
  if (e === "" || /[\u0000-\u0020\u007f-\u009f\u00a0\u1680\u2000-\u200f\u2028-\u202f\u205f-\u206f\u3000\ufeff\\]/.test(e)) return null;
  let t;
  try {
    t = new URL(e);
  } catch {
    return null;
  }
  return !yn.has(t.protocol) || !e.startsWith(t.protocol) ? null : t.protocol === "mailto:" ? t.pathname !== "" ? t.href : null : !e.startsWith(`${t.protocol}//`) || t.hostname === "" || t.username !== "" || t.password !== "" ? null : t.href;
}
function Sn(e, t) {
  const i = vn(t);
  if (i === null) {
    const a = e.createElement("span");
    return a.className = "afv-location afv-reader-text", a.textContent = t, a;
  }
  const r = e.createElement("a");
  return r.className = "afv-location afv-reader-text", r.href = i, r.rel = "noopener noreferrer", i.startsWith("mailto:") || (r.target = "_blank"), r.textContent = t, r;
}
function ue(e, t) {
  return !e[t].reference && t + 1 < e.length && e[t + 1].level > e[t].level;
}
function De(e, t) {
  for (let i = t - 1; i >= 0; i--) if (e[i].level < e[t].level) return i;
  return null;
}
function it(e, t) {
  const i = [];
  let r = 1 / 0;
  return e.forEach((a, s) => {
    a.level > r || (r = 1 / 0, i.push(s), t.has(s) && ue(e, s) && (r = a.level));
  }), i;
}
function Rt(e, t, i) {
  let r = null;
  for (let a = De(e, i); a !== null; a = De(e, a))
    t.has(a) && (r ??= new Set(t), r.delete(a));
  return r ?? t;
}
function En(e, t) {
  const i = De(e, t), r = e[t].level;
  let a = 0, s = 0;
  for (let c = i === null ? 0 : i + 1; c < e.length && !(i !== null && e[c].level <= e[i].level); c++)
    e[c].level === r && (s += 1, c <= t && (a += 1));
  return { position: a, size: s };
}
function Fn(e) {
  return ["ArrowDown", "ArrowUp", "ArrowRight", "ArrowLeft", "Home", "End"].includes(e);
}
function kn(e, t, i, r) {
  const a = Rt(e, t, i), s = it(e, a), c = s.indexOf(i);
  switch (r) {
    case "ArrowDown":
      return { at: s[Math.min(c + 1, s.length - 1)] ?? i, folded: a };
    case "ArrowUp":
      return { at: s[Math.max(c - 1, 0)] ?? i, folded: a };
    case "Home":
      return { at: s[0] ?? i, folded: a };
    case "End":
      return { at: s[s.length - 1] ?? i, folded: a };
    case "ArrowRight": {
      if (!ue(e, i)) return { at: i, folded: a };
      if (a.has(i)) {
        const h = new Set(a);
        return h.delete(i), { at: i, folded: h };
      }
      return { at: i + 1, folded: a };
    }
    case "ArrowLeft":
      return ue(e, i) && !a.has(i) ? { at: i, folded: new Set(a).add(i) } : { at: De(e, i) ?? i, folded: a };
  }
}
function xn(e, t, i) {
  const r = e.findIndex((a) => a.node === i && !a.reference);
  return r < 0 ? null : { row: r, folded: Rt(e, t, r) };
}
function Nn(e, t, i, r) {
  if (!ue(e, i)) return { at: r, folded: t };
  const a = new Set(t);
  return a.has(i) ? a.delete(i) : a.add(i), { at: r >= 0 && !it(e, a).includes(r) ? i : r, folded: a };
}
const In = 0.05, Gn = 4, Ve = 1.25, Le = 0.2;
function _e(e, t, i = 16) {
  const [r, a, s, c] = e, h = { width: Math.max(1, t.width - 2 * i), height: Math.max(1, t.height - 2 * i) }, f = Math.min(h.width / Math.max(1, s), h.height / Math.max(1, c), 1);
  return {
    x: r + s / 2 - t.width / 2 / f,
    y: a + c / 2 - t.height / 2 / f,
    scale: f
  };
}
function ye(e, t, i) {
  const r = Math.min(Gn, Math.max(Math.min(In, e.scale), e.scale * t)), a = e.x + i.x / e.scale, s = e.y + i.y / e.scale;
  return { x: a - i.x / r, y: s - i.y / r, scale: r };
}
function We(e, t, i) {
  return { ...e, x: e.x - t / e.scale, y: e.y - i / e.scale };
}
function xt(e, t, i, r = 24) {
  const [a, s, c, h] = t, f = r / e.scale, l = i.width / e.scale, u = i.height / e.scale, G = (w, C, y, v) => C + 2 * f > v ? w + C / 2 - v / 2 : w - f < y ? w - f : w + C + f > y + v ? w + C + f - v : y;
  return { ...e, x: G(a, c, e.x, l), y: G(s, h, e.y, u) };
}
const Cn = (e) => Math.round(e * 100) / 100;
function Mn(e, t) {
  return [e.x, e.y, t.width / e.scale, t.height / e.scale].map(Cn).join(" ");
}
const $n = {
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
  stale: "Element changed since",
  repair: "Suggested fix",
  zoomLevel: "Zoom {percent}%",
  hint: "Arrow keys move between elements; Enter shows the details.",
  panHint: "Arrow keys pan the diagram; + and − zoom.",
  noSuchNode: "This diagram has no element {name}.",
  refusedFormat: "This file does not hold a diagram this viewer can show.",
  refusedVersion: "This diagram is of format version {version}, which this viewer cannot show. Export it again, or open it with the viewer of that version.",
  refusedLoad: "The diagram could not be loaded."
}, Vt = {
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
  stale: "その後に要素が変更",
  repair: "修正案",
  zoomLevel: "{percent}% 表示",
  hint: "矢印キーで要素を移動し、Enter で詳細を表示します。",
  panHint: "矢印キーでダイアグラムを動かし、+ と − で拡大・縮小します。",
  noSuchNode: "このダイアグラムに要素 {name} はありません。",
  refusedFormat: "このファイルには、このビューアーで表示できるダイアグラムがありません。",
  refusedVersion: "このダイアグラムは形式バージョン {version} で、このビューアーでは表示できません。もう一度書き出すか、そのバージョンのビューアーで開いてください。",
  refusedLoad: "ダイアグラムを読み込めませんでした。"
};
function Lt(e) {
  return Wt(e) === "ja" ? Vt : $n;
}
function Wt(e) {
  return e.toLowerCase().split("-")[0] === "ja" ? "ja" : "en";
}
function _(e, t) {
  return e.replace(/\{(\w+)\}/g, (i, r) => r in t ? String(t[r]) : i);
}
function tt(e, t) {
  const i = e[t.kind] ?? e.neutral;
  return t.away ? _(e.away, { kind: e === Vt ? i : i.toLowerCase() }) : i;
}
function Rn(e, t, i = null) {
  const r = [
    t.undeveloped ? e.undeveloped : null,
    t.supportedByContract ? e.supportedByContract : null,
    t.uninstantiated ? e.uninstantiated : null,
    i === "error" ? e.error : i === "warning" ? e.warning : null
  ].filter(Boolean), a = tt(e, t);
  return r.length > 0 ? `${a} (${r.join(", ")})` : a;
}
function Vn(e) {
  if (e.label !== void 0) return e.label;
  const i = (e.name && e.name.trim() !== "" && e.name.trim() !== e.identifier.trim() ? e.name : null) || e.statement || "";
  return i.trim() === e.identifier.trim() ? "" : i;
}
const K = "http://www.w3.org/2000/svg", Ln = 4, Wn = 300, Tn = 300;
function p(e, t, i, r) {
  const a = e.createElement(t);
  return i && (a.className = i), r !== void 0 && (a.textContent = r), a;
}
function J(e, t, i, r) {
  const a = p(e, "button", `afv-button ${r}`, i);
  return a.type = "button", a.setAttribute("aria-label", t), a.title = t, a;
}
function nt(e, t, i) {
  const r = Lt(i), a = t.refused === "version" ? _(r.refusedVersion, { version: t.version }) : t.refused === "load" ? r.refusedLoad : r.refusedFormat;
  e.replaceChildren(p(e.ownerDocument, "p", "afv-refused", a));
}
function Dn(e, t) {
  const i = t.documentElement, r = e.matchMedia?.("(prefers-color-scheme: dark)"), a = /* @__PURE__ */ new Set(), s = () => i.dataset.theme ? i.dataset.theme === "dark" : r?.matches ?? !1;
  return {
    isDark: s,
    toggle: () => {
      i.dataset.theme = s() ? "light" : "dark";
      for (const c of a) c();
    },
    watch: (c) => (a.add(c), r?.addEventListener("change", c), () => {
      a.delete(c), r?.removeEventListener("change", c);
    })
  };
}
function On(e, t) {
  return { window: e, document: t, root: t, theme: Dn(e, t) };
}
function Nt(e, t) {
  if (t === null || t.trim() === "") return -1;
  const i = t.trim(), r = (s) => s.module !== void 0 && (s.module.identifier === i || s.module.id === i), a = e.findIndex((s) => r(s) && s.architecture !== !0);
  return a >= 0 ? a : e.findIndex(r);
}
function jn(e, t, i = !1) {
  return e.findIndex((r) => r.module?.id === t && r.architecture === !0 === i);
}
function Pn(e, t) {
  const i = e.map((a, s) => ({ view: a, index: s })).filter(({ view: a }) => a.nodes.some((s) => s.id === t));
  return (i.find(({ view: a }) => a.module && a.nodes.some((s) => s.id === t && s.opens?.select !== t)) ?? i.find(({ view: a }) => a.module) ?? i[0])?.index ?? -1;
}
function Bn(e, t, i) {
  const r = e.bottom + 6;
  if (r + t <= i - 8) return r;
  const a = e.top - t - 6;
  return a >= 8 ? a : Math.max(8, Math.min(r, i - 8 - t));
}
function Hn(e, t, i = On(window, document), r = {}) {
  const a = Jt(t), s = r.elementId === void 0 ? e.id || "case" : r.elementId;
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
    ...r
  };
  const h = { navigatorHidden: null, glossaryHidden: !1, view: null, fitted: !0, selected: null };
  let f = { teardown: () => {
  }, select: () => {
  }, clear: () => {
  } }, l = 0, u = !1, G = null;
  const w = (v, F) => {
    if (u) {
      G = [v, F];
      return;
    }
    f.teardown(), v !== l && (h.view = null, h.selected = null), l = v, u = !0;
    try {
      f = zn(e, t, a, v, F, h, i, w, c);
    } finally {
      u = !1;
    }
    const D = G;
    G = null, D && w(...D);
  }, C = Nt(a, c.view);
  w(C >= 0 ? C : 0, { select: null, focus: null, follow: !0 });
  const y = (v, F) => Array.isArray(v) && Array.isArray(F) ? v.join(" ") === F.join(" ") : v === F;
  return {
    update(v) {
      const F = c;
      c = { ...c, ...v };
      const D = (H) => H in v && !y(F[H], c[H]);
      if (D("view")) {
        const H = Nt(a, c.view);
        w(H >= 0 ? H : 0, { select: null, focus: null, follow: !1 });
        return;
      }
      if (D("outline") && (h.navigatorHidden = null), ["language", "show", "highlight", "outline", "narrowAt", "headings", "wheelPans", "elementId", "prefix"].some(D) && w(l, { select: h.selected, focus: null, follow: !1, keepView: !0 }), "selected" in v)
        if (c.selected === null)
          h.selected !== null && f.clear();
        else {
          const { nodes: H } = a[l], O = ve(H, c.selected);
          O >= 0 && H[O].id !== h.selected && f.select(c.selected);
        }
    },
    destroy: () => f.teardown()
  };
}
function zn(e, t, i, r, a, s, c, h, f) {
  const { document: l } = c, u = Lt(f.language ?? t.language), { elementId: G, prefix: w } = f, C = i[r], y = C.nodes, v = nn(y, f.show), F = rn(C.outline, v), D = Kt(t), Se = y.map((n) => Yt(n, _t(t), qt(t))), H = Wt(f.language ?? t.language), O = G === null ? null : en(G, i), Tt = (n) => O?.write(y[n].id) ?? null, at = (n, o, d) => p(l, f.headings ? n === 1 ? "h1" : "h2" : "p", o, d), Oe = (n, o = !1) => jn(i, n, o), fe = [], b = (n, o, d, m) => {
    n.addEventListener(o, d, m), fe.push(() => n.removeEventListener(o, d, m));
  }, Ee = p(l, "header", "afv-bar");
  Ee.setAttribute("part", "toolbar");
  const rt = at(1, "afv-title", C.title), he = p(l, "div", "afv-tools");
  he.setAttribute("role", "group"), he.setAttribute("aria-label", u.toolbar);
  const re = J(l, u.navigator, u.navigator, "afv-navigator-toggle"), ot = J(l, u.zoomOut, "−", "afv-zoom-out"), st = J(l, u.zoomIn, "+", "afv-zoom-in"), lt = J(l, u.fit, u.fit, "afv-fit"), ct = p(l, "output", "afv-zoom-level"), dt = [
    [u.panLeft, "←", "afv-pan-left", 1, 0],
    [u.panUp, "↑", "afv-pan-up", 0, 1],
    [u.panDown, "↓", "afv-pan-down", 0, -1],
    [u.panRight, "→", "afv-pan-right", -1, 0]
  ].map(([n, o, d, m, g]) => ({ made: J(l, n, o, d), dx: m, dy: g })), je = J(l, u.dark, u.dark, "afv-dark"), ne = D.length > 0 ? J(l, u.glossary, u.glossary, "afv-glossary-toggle") : null;
  he.append(re, ...ne ? [ne] : [], ot, st, lt, ct, ...dt.map((n) => n.made), je);
  let q = null;
  if (i.length > 1) {
    const n = p(l, "label", "afv-view");
    q = p(l, "select", "afv-view-picker"), q.id = `${w}view`, n.htmlFor = q.id, n.append(p(l, "span", "afv-view-label", u.view), q), i.forEach((o, d) => {
      const m = p(l, "option", "", o.title);
      m.value = String(d), m.selected = d === r, q.append(m);
    }), Ee.append(rt, n, he);
  } else Ee.append(rt, he);
  const pe = p(l, "div", "afv-body"), M = p(l, "nav", "afv-navigator");
  M.id = `${w}navigator`, M.setAttribute("part", "outline");
  const Fe = at(2, "afv-navigator-title", u.navigator);
  Fe.id = `${w}navigator-title`, M.setAttribute("aria-labelledby", Fe.id), re.setAttribute("aria-controls", M.id), re.setAttribute("aria-pressed", "true");
  const X = p(l, "ul", "afv-tree");
  X.setAttribute("role", "tree"), X.setAttribute("aria-labelledby", Fe.id), M.append(Fe, X);
  const S = p(l, "div", "afv-stage");
  S.setAttribute("part", "diagram"), S.tabIndex = 0, S.setAttribute("role", "region"), S.setAttribute("aria-label", _(u.drawing, { title: C.title }));
  const z = p(l, "aside", "afv-details");
  z.id = `${w}details`, z.setAttribute("part", "details"), z.setAttribute("aria-label", u.details), z.setAttribute("aria-live", "polite"), z.hidden = !0;
  const oe = p(l, "p", "afv-status");
  oe.setAttribute("role", "status");
  const Pe = p(l, "p", "afv-hidden-text", u.hint);
  Pe.id = `${w}hint`, X.setAttribute("aria-describedby", Pe.id);
  const Be = p(l, "p", "afv-hidden-text", u.panHint);
  Be.id = `${w}pan-hint`, S.setAttribute("aria-describedby", Be.id);
  const $ = D.length > 0 ? p(l, "section", "afv-glossary") : null;
  $?.setAttribute("part", "glossary");
  const R = p(l, "div", "afv-tip");
  R.id = `${w}tip`, R.setAttribute("aria-live", "polite"), R.hidden = !0, pe.append(S, z, M, ...$ ? [$] : []), pe.classList.toggle("afv-has-glossary", $ !== null), e.replaceChildren(Ee, pe, oe, Pe, Be, R);
  const j = $t(l, C.drawing, w);
  if (!j)
    return nt(e, { refused: "format" }, f.language ?? t.language), { teardown: () => {
    }, select: () => {
    }, clear: () => {
    } };
  const ke = (C.drawing.attributes.viewBox ?? "0 0 1 1").split(/\s+/).map(Number);
  j.setAttribute("width", "100%"), j.setAttribute("height", "100%"), j.setAttribute("preserveAspectRatio", "xMinYMin meet"), S.append(j);
  const me = l.createElementNS(K, "g");
  me.setAttribute("class", "afv-marks"), me.setAttribute("aria-hidden", "true");
  const Dt = new Set(f.highlight.map((n) => ve(y, n)).filter((n) => n >= 0 && v[n]));
  for (const n of Dt) {
    const o = l.createElementNS(K, "rect");
    o.setAttribute("class", "afv-highlight");
    const [d, m, g, A] = y[n].bounds;
    o.setAttribute("x", String(d - 6)), o.setAttribute("y", String(m - 6)), o.setAttribute("width", String(g + 12)), o.setAttribute("height", String(A + 12)), me.append(o);
  }
  const xe = l.createElementNS(K, "g");
  xe.setAttribute("class", "afv-problem-marks"), xe.setAttribute("aria-hidden", "true"), y.forEach((n, o) => {
    const { worst: d } = Se[o];
    !d || !v[o] || !Array.isArray(n.mark) || xe.append(Un(l, n.mark, d));
  }), j.append(xe);
  const Ne = l.createElementNS(K, "rect");
  Ne.setAttribute("class", "afv-selection afv-hide");
  const Ie = l.createElementNS(K, "rect");
  Ie.setAttribute("class", "afv-ring afv-hide"), me.append(Ne, Ie), j.append(me);
  const se = l.createElementNS(K, "g");
  se.setAttribute("class", "afv-hits"), se.setAttribute("aria-hidden", "true");
  const ut = (n, o, d) => {
    const m = l.createElementNS(K, "rect");
    m.setAttribute("class", `afv-hit ${o}`);
    const [g, A, E, I] = n;
    m.setAttribute("x", String(g)), m.setAttribute("y", String(A)), m.setAttribute("width", String(Math.max(0, E))), m.setAttribute("height", String(Math.max(0, I))), Object.assign(m.dataset, d), se.append(m);
  };
  y.forEach((n, o) => {
    if (v[o]) {
      if (n.opens && Oe(n.opens.package, n.opens.architecture) >= 0)
        for (const d of n.opens.areas ?? []) ut(d, "afv-hit-open", { open: String(o) });
      (n.terms ?? []).forEach((d, m) => {
        D[d.term] && ut(d.area, "afv-hit-term", { termOf: String(o), use: String(m) });
      });
    }
  }), j.append(se);
  let x = { x: 0, y: 0, scale: 1 }, N = { width: 1, height: 1 }, le = !0, V = F.length > 0 ? 0 : -1, Y = /* @__PURE__ */ new Set(), He = !1, ge = null;
  const Ot = y.map((n) => j.querySelector(`[id="${CSS.escape(w + n.element)}"]`));
  y.forEach((n, o) => {
    const d = Ot[o];
    d && (d.dataset.node = String(o), v[o] || d.classList.add("afv-hide"));
  });
  const ze = j.querySelector(".af-edges")?.children ?? null;
  if (ze && !v.every(Boolean)) {
    const n = an(C.edges, ze.length, y, v);
    [...ze].forEach((o, d) => {
      n[d] || o.classList.add("afv-hide");
    });
  }
  const Z = F.map((n, o) => {
    const d = y[n.node], m = p(l, "li", n.reference ? "afv-row afv-reference" : "afv-row");
    m.setAttribute("role", "treeitem"), m.tabIndex = -1, m.dataset.row = String(o), m.dataset.node = String(n.node);
    const g = En(F, o);
    m.setAttribute("aria-level", String(n.level)), m.setAttribute("aria-posinset", String(g.position)), m.setAttribute("aria-setsize", String(g.size)), m.setAttribute("aria-selected", "false"), m.style.setProperty("--afv-level", String(n.level));
    const A = p(l, "span", "afv-row-toggle");
    A.setAttribute("aria-hidden", "true");
    const E = Vn(d), I = p(l, "span", "afv-row-label afv-case-text");
    if (E && (I.title = E), I.append(p(l, "span", "afv-hidden-text", `${Rn(u, d, Se[n.node].worst)} `)), n.reference) {
      const B = p(l, "span", "", "↪ ");
      B.setAttribute("aria-hidden", "true"), I.append(B, E, p(l, "span", "afv-hidden-text", ` (${u.reference})`));
    } else I.append(E);
    return m.append(A, I, p(l, "span", "afv-row-meta af-mono", Ze(d))), m;
  });
  X.append(...Z);
  const Ge = (n, o, d) => {
    if (!o) {
      n.classList.add("afv-hide");
      return;
    }
    const [m, g, A, E] = o;
    n.setAttribute("x", String(m - d)), n.setAttribute("y", String(g - d)), n.setAttribute("width", String(A + 2 * d)), n.setAttribute("height", String(E + 2 * d)), n.classList.remove("afv-hide");
  }, Ce = () => {
    j.setAttribute("viewBox", Mn(x, N)), ct.textContent = _(u.zoomLevel, { percent: Math.round(x.scale * 100) });
  }, P = (n, o = !1) => {
    x = n, le = o, s.view = x, s.fitted = le, Ce();
  }, Me = (n) => y[n].bounds, Ae = () => {
    const n = new Set(it(F, Y));
    Z.forEach((o, d) => {
      o.hidden = !n.has(d), ue(F, d) && o.setAttribute("aria-expanded", String(!Y.has(d))), o.tabIndex = d === V ? 0 : -1;
    }), Ge(Ie, He && V >= 0 ? Me(F[V].node) : null, 5);
  }, ft = (n) => {
    const o = Z[n];
    if (!o || M.hidden) return;
    const d = M.getBoundingClientRect(), m = o.getBoundingClientRect();
    m.top < d.top ? M.scrollTop -= d.top - m.top + 4 : m.bottom > d.bottom && (M.scrollTop += m.bottom - d.bottom + 4);
  }, Q = (n, o, d, m = "") => {
    n.append(p(l, "dt", "", o), p(l, "dd", m, d));
  }, jt = (n) => {
    const o = y[n], d = p(l, "div", "afv-details-head"), m = p(l, "h2", "afv-details-title", [tt(u, o), Ze(o)].filter(Boolean).join(" ")), g = J(l, u.close, "×", "afv-close");
    g.addEventListener("click", () => we(!0)), d.append(m, g);
    const A = p(l, "dl", "afv-details-list");
    if (Q(A, u.kind, tt(u, o)), o.identifier && Q(A, u.identifier, o.identifier, "afv-case-text af-mono"), o.name && Q(A, u.name, o.name, "afv-case-text"), o.statement) {
      const W = p(l, "dd", "afv-case-text afv-description");
      for (const T of Zt(o.statement, o.terms)) {
        const vt = typeof T == "string" ? void 0 : D[T.use.term];
        if (typeof T == "string" || !vt) {
          W.append(typeof T == "string" ? T : T.text);
          continue;
        }
        const U = p(l, "button", "afv-term", T.text);
        U.type = "button", U.setAttribute("aria-expanded", "false"), U.setAttribute("aria-controls", R.id), U.addEventListener("click", () => k === U ? te(!1) : Ue(vt, U, U)), U.addEventListener("keydown", (St) => {
          St.key === "Escape" && k === U && (St.stopPropagation(), te(!0));
        }), W.append(U);
      }
      A.append(p(l, "dt", "", u.statement), W);
    }
    o.away && Q(A, u.module, o.away.module, "afv-case-text"), o.sacm && (Q(A, u.sacmClass, o.sacm.class, "afv-literal"), o.sacm.declaration && Q(A, u.declaration, o.sacm.declaration, "afv-literal"), Q(A, u.sacmId, o.id, "afv-literal"));
    const E = [
      o.undeveloped && u.undeveloped,
      o.supportedByContract && u.supportedByContract,
      o.uninstantiated && u.uninstantiated,
      o.public && u.public
    ].filter(
      (W) => typeof W == "string"
    );
    E.length > 0 && Q(A, u.marks, E.join(", "));
    const I = (Array.isArray(o.locations) ? o.locations : []).filter((W) => typeof W == "string");
    I.length > 0 && A.append(p(l, "dt", "", u.location));
    for (const W of I) {
      const T = p(l, "dd", "afv-location-value");
      T.append(Sn(l, W)), A.append(T);
    }
    const B = [d, A], ce = Se[n];
    ce.problems.length > 0 && B.push(Xn(l, u, H, ce.problems)), ce.findings.length > 0 && B.push(Jn(l, u, ce.findings));
    const de = o.opens ? Oe(o.opens.package, o.opens.architecture) : -1;
    if (o.opens && de >= 0) {
      const W = J(l, _(u.openModule, { module: i[de].module?.identifier ?? "" }), _(u.openModule, { module: i[de].module?.identifier ?? "" }), "afv-open-module"), T = o.opens.select ?? null;
      W.addEventListener("click", () => h(de, { select: T, focus: "tree", follow: !1 })), B.push(W);
    }
    z.replaceChildren(...B), z.hidden = !1;
  }, we = (n) => {
    z.hidden || (te(!1), z.hidden = !0, n && V >= 0 && Z[V].focus({ preventScroll: !0 }));
  };
  let k = null, be = !1, $e = 0;
  const ee = () => {
    c.window.clearTimeout($e), $e = 0;
  };
  fe.push(ee);
  const Ue = (n, o, d, m = !1) => {
    ee(), k && k !== d && k instanceof HTMLElement && k.setAttribute("aria-expanded", "false"), k = d, be = m;
    const g = Et(n), E = [p(l, "p", "afv-tip-term afv-reader-text", g)];
    g !== n.value && E.push(p(l, "p", "afv-tip-value afv-reader-text", n.value)), E.push(p(l, "p", n.definition ? "afv-tip-definition afv-reader-text" : "afv-tip-definition afv-tip-none", n.definition ?? u.noDefinition)), R.replaceChildren(...E), R.hidden = !1, d instanceof HTMLElement && d.setAttribute("aria-expanded", "true");
    const I = o.getBoundingClientRect(), B = R.offsetWidth, ce = R.offsetHeight, de = c.window.innerWidth, W = Math.max(8, Math.min(I.left, de - B - 8)), T = Bn(I, ce, c.window.innerHeight);
    R.style.left = `${Math.round(W)}px`, R.style.top = `${Math.round(T)}px`;
  }, te = (n) => {
    if (ee(), !k) return;
    const o = k;
    k = null, be = !1, R.hidden = !0, R.replaceChildren(), o instanceof HTMLElement && (o.setAttribute("aria-expanded", "false"), n && o.focus());
  }, ht = (n) => {
    const o = Number(n.dataset.termOf), d = y[o]?.terms?.[Number(n.dataset.use)], m = d ? D[d.term] : void 0;
    return m ? { term: m, node: o } : null;
  };
  b(se, "pointerover", (n) => {
    const o = n.target.closest?.(".afv-hit-term");
    if (!o || n.pointerType === "touch") return;
    if (k === o) {
      ee();
      return;
    }
    if (k && !be) return;
    const d = ht(o);
    d && (ee(), $e = c.window.setTimeout(() => Ue(d.term, o, o, !0), Wn));
  });
  const pt = () => {
    if (!be) {
      ee();
      return;
    }
    ee(), $e = c.window.setTimeout(() => te(!1), Tn);
  };
  b(se, "pointerout", (n) => {
    n.target.closest?.(".afv-hit-term") && pt();
  }), b(R, "pointerenter", () => {
    be && ee();
  }), b(R, "pointerleave", pt), b(c.document, "keydown", (n) => {
    n.key !== "Escape" || !k || (n.stopPropagation(), te(k instanceof HTMLElement && c.root.activeElement === k));
  }), b(c.document, "pointerdown", (n) => {
    if (!k) return;
    const o = n.composedPath()[0] ?? n.target;
    R.contains(o) || o === k || k instanceof HTMLElement && k.contains(o) || te(!1);
  });
  const ie = (n, o = !1, d = !1, m = !1) => {
    if (!v[n]) return;
    s.selected = y[n].id;
    const g = xn(F, Y, n);
    if (g && (Y = g.folded, o || (V = g.row)), Z.forEach((A, E) => A.setAttribute("aria-selected", String(E === g?.row))), Ae(), g && ft(g.row), Ge(Ne, Me(n), 3), jt(n), oe.textContent = "", O && !m) {
      const A = c.window.location, E = Tt(n) ?? "";
      A.hash !== E && c.window.history.replaceState(null, "", E || `${A.pathname}${A.search}`);
    }
    d && f.onSelect?.({ node: y[n], name: tn(y, n), view: C }), c.window.requestAnimationFrame(() => {
      Re(), P(xt(x, Me(n), N));
    });
  }, Pt = (n) => {
    V = n, Ae(), Z[n].focus({ preventScroll: !0 }), ft(n), P(xt(x, Me(F[n].node), N));
  };
  b(X, "keydown", (n) => {
    if (!(V < 0))
      if (Fn(n.key)) {
        n.preventDefault();
        const o = kn(F, Y, V, n.key);
        Y = o.folded, Pt(o.at);
      } else n.key === "Enter" || n.key === " " ? (n.preventDefault(), ie(F[V].node, !0, !0)) : n.key === "Escape" && (k ? te(!1) : we(!0));
  }), b(X, "click", (n) => {
    const o = n.target.closest?.("[role=treeitem]");
    if (!o) return;
    const d = Number(o.dataset.row);
    if (n.target.closest(".afv-row-toggle") && ue(F, d)) {
      const m = Nn(F, Y, d, V);
      Y = m.folded, V = m.at, Ae();
      return;
    }
    V = d, o.focus({ preventScroll: !0 }), ie(F[d].node, !0, !0);
  }), b(X, "focusin", (n) => {
    He = !0;
    const o = n.target.closest?.("[role=treeitem]");
    o && (V = Number(o.dataset.row)), Ae();
  }), b(X, "focusout", () => {
    He = !1, Ge(Ie, null, 0);
  }), b(S, "keydown", (n) => {
    if (n.target !== S) return;
    const d = { ArrowLeft: [1, 0], ArrowRight: [-1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }[n.key];
    d ? (n.preventDefault(), P(We(x, d[0] * N.width * Le, d[1] * N.height * Le))) : n.key === "+" || n.key === "=" ? P(ye(x, Ve, { x: N.width / 2, y: N.height / 2 })) : n.key === "-" ? P(ye(x, 1 / Ve, { x: N.width / 2, y: N.height / 2 })) : n.key === "Escape" && (k ? te(!1) : we(!1));
  }), b(z, "keydown", (n) => {
    n.key === "Escape" && !k && we(!0);
  });
  let L = null;
  b(S, "pointerdown", (n) => {
    n.button === 0 && (L = { id: n.pointerId, x: n.clientX, y: n.clientY, dragging: !1 });
  }), b(S, "pointermove", (n) => {
    if (!L || L.id !== n.pointerId) return;
    const o = n.clientX - L.x, d = n.clientY - L.y;
    !L.dragging && Math.hypot(o, d) < Ln || (L.dragging || (L.dragging = !0, S.setPointerCapture?.(n.pointerId), S.classList.add("afv-dragging")), P(We(x, o, d)), L.x = n.clientX, L.y = n.clientY);
  });
  const mt = (n) => {
    if (!L || L.id !== n.pointerId) return;
    const o = L.dragging;
    if (L = null, S.classList.remove("afv-dragging"), o || n.type === "pointercancel") return;
    const d = n.target, m = d.closest?.(".afv-hit-open");
    if (m) {
      const I = y[Number(m.dataset.open)]?.opens, B = I ? Oe(I.package, I.architecture) : -1;
      if (I && B >= 0) {
        h(B, { select: I.select ?? null, focus: "tree", follow: !1 });
        return;
      }
    }
    const g = d.closest?.(".afv-hit-term"), A = g ? ht(g) : null;
    if (g && A) {
      ie(A.node, !1, !0), Ue(A.term, g, g);
      return;
    }
    const E = d.closest?.("[data-node]");
    E && ie(Number(E.dataset.node), !1, !0);
  };
  b(S, "pointerup", mt), b(S, "pointercancel", mt), b(
    S,
    "wheel",
    (n) => {
      const o = n.ctrlKey || n.metaKey;
      if (!o && (!f.wheelPans || pe.scrollHeight > pe.clientHeight)) return;
      n.preventDefault();
      const d = S.getBoundingClientRect(), m = n.deltaMode === 1 ? 16 : n.deltaMode === 2 ? N.height : 1;
      P(o ? ye(x, Math.exp(-n.deltaY * m * 2e-3), { x: n.clientX - d.left, y: n.clientY - d.top }) : We(x, -n.deltaX * m, -n.deltaY * m));
    },
    { passive: !1 }
  );
  const gt = () => ({ x: N.width / 2, y: N.height / 2 });
  b(st, "click", () => P(ye(x, Ve, gt()))), b(ot, "click", () => P(ye(x, 1 / Ve, gt()))), b(lt, "click", () => P(_e(ke, N), !0));
  for (const n of dt)
    b(n.made, "click", () => P(We(x, n.dx * N.width * Le, n.dy * N.height * Le)));
  if (b(re, "click", () => {
    M.hidden = !M.hidden, s.navigatorHidden = M.hidden, re.setAttribute("aria-pressed", String(!M.hidden)), c.window.requestAnimationFrame(() => Re());
  }), M.hidden = s.navigatorHidden ?? f.outline === "none", re.setAttribute("aria-pressed", String(!M.hidden)), ne && $ && ($.id = `${w}glossary`, ne.setAttribute("aria-controls", $.id), $.hidden = s.glossaryHidden, ne.setAttribute("aria-pressed", String(!$.hidden)), b(ne, "click", () => {
    $.hidden = !$.hidden, s.glossaryHidden = $.hidden, ne.setAttribute("aria-pressed", String(!$.hidden)), c.window.requestAnimationFrame(() => Re());
  })), q) {
    const n = q;
    b(n, "change", () => {
      const o = Number(n.value);
      o === r || !i[o] || h(o, { select: null, focus: "picker", follow: !1 });
    });
  }
  const Xe = () => je.setAttribute("aria-pressed", String(c.theme.isDark()));
  if (b(je, "click", () => {
    c.theme.toggle(), Xe();
  }), fe.push(c.theme.watch(Xe)), Xe(), $) {
    const n = p(l, "h2", "afv-glossary-title", u.glossary);
    n.id = `${w}glossary-title`, $.setAttribute("aria-labelledby", n.id);
    const o = p(l, "dl", "afv-glossary-list");
    for (const d of D) {
      const m = Et(d), g = p(l, "dt", "afv-glossary-term afv-reader-text", m);
      m !== d.value && g.append(" ", p(l, "span", "afv-glossary-value", `(${d.value})`)), o.append(g, p(l, "dd", d.definition ? "afv-reader-text" : "afv-tip-none", d.definition ?? u.noDefinition));
    }
    $.append(n, o);
  }
  const At = () => {
    if (!O) return;
    const n = O.read(c.window.location.hash);
    if (n === null) return;
    if (typeof n != "string") {
      oe.textContent = _(u.noSuchNode, { name: n.missing });
      return;
    }
    const o = y.findIndex((d) => d.id === n);
    if (o >= 0 && !v[o]) {
      oe.textContent = _(u.noSuchNode, { name: c.window.location.hash.slice(1) });
      return;
    }
    if (o < 0) {
      const d = Pn(i, n);
      d >= 0 && d !== r && h(d, { select: n, focus: null, follow: !1 });
      return;
    }
    ie(o);
  };
  O && b(c.window, "hashchange", At);
  const wt = () => e.classList.toggle("afv-below", f.outline === "below" || f.narrowAt !== null && e.clientWidth <= f.narrowAt), Re = () => {
    wt();
    const n = { width: Math.max(1, S.clientWidth), height: Math.max(1, S.clientHeight) };
    n.width === N.width && n.height === N.height || (N = n, le && (x = _e(ke, N), s.view = x), ge || Ce());
  }, Je = new ResizeObserver(() => Re());
  Je.observe(S), Je.observe(e), fe.push(() => Je.disconnect()), b(c.window, "beforeprint", () => {
    ge = x;
    const [n, o, d, m] = ke;
    j.setAttribute("viewBox", `${n} ${o} ${d} ${m}`);
  }), b(c.window, "afterprint", () => {
    ge && (x = ge), ge = null, Ce();
  }), wt(), N = { width: Math.max(1, S.clientWidth), height: Math.max(1, S.clientHeight) };
  const bt = a.keepView === !0 ? s.view : null;
  le = bt === null || s.fitted, x = le ? _e(ke, N) : bt, s.view = x, s.fitted = le, Ce(), Ae();
  const yt = (n) => {
    const o = ve(y, n);
    o >= 0 && ie(o, !1, !1, !0);
  }, Bt = O ? c.window.location.hash : "";
  if (a.follow && O && O.read(Bt) !== null) At();
  else if (a.select !== null) {
    const n = y.findIndex((o) => o.id === a.select);
    n >= 0 && ie(n, !1, !1, a.keepView === !0);
  } else if (a.follow && f.selected !== null) yt(f.selected);
  else if (!a.follow) {
    oe.textContent = "";
    const n = c.window.location;
    O && n.hash.startsWith(`#${G}.`) && c.window.history.replaceState(null, "", `${n.pathname}${n.search}`);
  }
  return a.focus === "picker" ? q?.focus() : a.focus === "tree" && V >= 0 && Z[V].focus({ preventScroll: !0 }), {
    teardown: () => {
      for (const n of fe.splice(0)) n();
      e.replaceChildren();
    },
    select: yt,
    clear: () => {
      s.selected = null, Z.forEach((n) => n.setAttribute("aria-selected", "false")), Ge(Ne, null, 3), we(!1);
    }
  };
}
function Un(e, t, i) {
  const [r, a] = t.map((h) => Number.isFinite(h) ? h : 0), s = e.createElementNS(K, "g");
  s.setAttribute("class", `afv-problem-mark afv-${i}`);
  const c = (h, f) => {
    const l = e.createElementNS(K, h);
    for (const [u, G] of Object.entries(f)) l.setAttribute(u, String(G));
    s.append(l);
  };
  return i === "error" ? (c("circle", { class: "afv-mark-ground", cx: r, cy: a, r: 8 }), c("path", { class: "afv-mark-glyph", d: `M${r - 3.2} ${a - 3.2}L${r + 3.2} ${a + 3.2}M${r + 3.2} ${a - 3.2}L${r - 3.2} ${a + 3.2}` })) : (c("path", { class: "afv-mark-ground", d: `M${r} ${a - 8}L${r + 8.5} ${a + 7}L${r - 8.5} ${a + 7}Z` }), c("path", { class: "afv-mark-glyph", d: `M${r} ${a - 3}L${r} ${a + 1.5}M${r} ${a + 4.2}L${r} ${a + 4.3}` })), s;
}
function Xn(e, t, i, r) {
  const a = p(e, "section", "afv-problems"), s = p(e, "ul", "afv-issue-list");
  for (const c of r) {
    const h = p(e, "li", `afv-problem afv-${c.severity}`), f = fn(
      {
        code: c.code,
        arguments: c.arguments,
        elements: c.elements.map((l) => ({ id: String(l.id), identifier: l.identifier ?? null, kind: l.kind ?? null }))
      },
      i
    );
    h.append(
      p(e, "span", "afv-severity", c.severity === "error" ? t.error : t.warning),
      p(e, "span", "afv-issue-text afv-reader-text", f),
      p(e, "span", "afv-issue-meta afv-literal", [c.code, c.requirement].filter(Boolean).join(" · "))
    ), s.append(h);
  }
  return a.append(p(e, "h3", "afv-section-title", t.problems), s), a;
}
function Jn(e, t, i) {
  const r = p(e, "section", "afv-findings"), a = p(e, "ul", "afv-issue-list");
  for (const s of i) {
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
    a.append(c);
  }
  return r.append(p(e, "h3", "afv-section-title", t.findings), a), r;
}
const It = "af-diagram", Kn = ["src", "view", "show", "highlight", "selected", "outline", "theme", "lang"], _n = "af-diagram-1.css";
function qn(e) {
  return typeof e == "string" && e.length < 300 && /\.woff2$/i.test(e) && !/[/\\]/.test(e) && !e.startsWith(".");
}
function Yn(e, t) {
  return Array.isArray(e.fonts) ? e.fonts.filter((i) => i && ["sans", "sansJp", "mono"].includes(i.family) && (i.weight === 400 || i.weight === 600) && qn(i.file)).map((i) => ({ ...i, url: new URL(encodeURIComponent(i.file), t).href })) : [];
}
function Zn(e) {
  const t = (i) => `'${i}'`;
  return {
    sans: [t(e.sans), t(e.sansJp), "system-ui", "sans-serif"].join(","),
    mono: [t(e.mono), t(e.sans), t(e.sansJp), "ui-monospace", "monospace"].join(",")
  };
}
function Qn(e) {
  const t = (e ?? "").trim().toLowerCase();
  return t === "below" || t === "none" ? t : "beside";
}
function ei(e) {
  return e === "light" || e === "dark" ? e : null;
}
let qe = null;
const Ye = /* @__PURE__ */ new Map(), Gt = /* @__PURE__ */ new Map();
let Ct = 0, Te = 0;
function ti() {
  return qe ??= fetch(new URL(_n, import.meta.url)).then((e) => {
    if (!e.ok) throw new Error(String(e.status));
    return e.text();
  }).then((e) => {
    const t = new CSSStyleSheet();
    return t.replaceSync(e), t;
  }).catch((e) => {
    throw qe = null, e;
  }), qe;
}
function ni(e) {
  let t = Ye.get(e);
  return t || (t = fetch(e, { credentials: "same-origin" }).then((i) => i.ok ? i.text() : Promise.reject(new Error(String(i.status)))).then((i) => zt(i)), t.catch(() => Ye.delete(e)), Ye.set(e, t)), t;
}
function ii(e, t) {
  const i = Yn(t, import.meta.url), r = i.map((s) => `${s.family} ${s.weight} ${s.url}`).join(`
`);
  let a = Gt.get(r);
  if (!a) {
    Te += 1;
    const s = { sans: `af-diagram-${Te}-sans`, sansJp: `af-diagram-${Te}-sans-jp`, mono: `af-diagram-${Te}-mono` }, c = i.map((h) => {
      const f = new FontFace(s[h.family], `url("${h.url}") format("woff2")`, { weight: String(h.weight), style: "normal" });
      return e.fonts.add(f), f.load().catch(() => null);
    });
    a = Promise.all(c).then(() => {
      const { sans: h, mono: f } = Zn(s), l = new CSSStyleSheet();
      return l.replaceSync(`:host{--afv-sans:${h};--afv-mono:${f}}`), l;
    }), Gt.set(r, a);
  }
  return a;
}
class ai extends HTMLElement {
  // The id too, which names the element in links (DX21).
  static observedAttributes = [...Kn, "id"];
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
    super(), this.#i = this.attachShadow({ mode: "open" }), Ct += 1, this.#l = `af-diagram-${Ct}-`, this.#t = this.ownerDocument.createElement("div"), this.#t.className = "af-viewer", this.#i.append(this.#t);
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
  attributeChangedCallback(t, i, r) {
    i === r || !this.isConnected || (t === "src" ? this.#d() : t === "theme" ? this.#s() : t === "selected" ? this.#r || this.#e?.update({ selected: r }) : this.#e?.update(this.#c()));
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
      show: this.hasAttribute("show") ? Ft(this.getAttribute("show")) : null,
      highlight: Ft(this.getAttribute("highlight")),
      selected: this.getAttribute("selected"),
      outline: Qn(this.getAttribute("outline")),
      narrowAt: 760,
      headings: !1,
      wheelPans: !1,
      onSelect: (t) => this.#u(t)
    };
  }
  /** The reader chose a node: written to `selected`, and told to the page. */
  #u({ node: t, name: i, view: r }) {
    this.#r = !0;
    try {
      this.setAttribute("selected", i);
    } finally {
      this.#r = !1;
    }
    const a = { id: t.id, identifier: t.identifier, name: t.name ?? null, kind: t.kind, selected: i, view: r.module?.id ?? null };
    t.sacm && (a.sacm = { ...t.sacm }), this.dispatchEvent(new CustomEvent("af-select", { detail: a, bubbles: !0, composed: !0 }));
  }
  /** The page as the viewer holds it: the element's shadow root, and light and dark as its `theme` chooses. */
  #f() {
    const t = this.ownerDocument, i = {
      isDark: () => {
        const r = ei(this.getAttribute("theme"));
        return r === null ? this.#n?.matches ?? !1 : r === "dark";
      },
      toggle: () => this.setAttribute("theme", i.isDark() ? "light" : "dark"),
      watch: (r) => (this.#o.add(r), () => this.#o.delete(r))
    };
    return { window: t.defaultView ?? window, document: t, root: this.#i, theme: i };
  }
  async #d() {
    const t = ++this.#a;
    this.#e?.destroy(), this.#e = null;
    const i = () => this.getAttribute("lang") ?? (this.ownerDocument.documentElement.lang || "en"), r = this.getAttribute("src");
    if (r === null || r.trim() === "") {
      this.#t.replaceChildren();
      return;
    }
    const a = this.ownerDocument;
    try {
      const s = new URL(r, a.baseURI).href, [c, h] = await Promise.all([ti(), ni(s)]);
      if (t !== this.#a) return;
      if (this.#i.adoptedStyleSheets = [c], Ut(h)) {
        nt(this.#t, h, i());
        return;
      }
      const f = await ii(a, h);
      if (t !== this.#a) return;
      this.#i.adoptedStyleSheets = [c, f], this.#e = Hn(this.#t, h, this.#f(), this.#c());
    } catch {
      if (t !== this.#a) return;
      nt(this.#t, { refused: "load" }, i());
    }
  }
}
function ri(e = customElements) {
  return e.get(It) ? !1 : (e.define(It, ai), !0);
}
ri();
export {
  Kn as ATTRIBUTES,
  ai as AfDiagram,
  It as TAG,
  ei as chosenTheme,
  ri as define,
  Yn as fontsOf,
  qn as isFontFile,
  Qn as outlinePlace,
  Zn as stacks
};