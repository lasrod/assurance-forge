const Zt = "af-diagram";
function tt(e) {
  return e.module ? `[${e.module}]${e.identifier}` : e.identifier;
}
const q = (e) => typeof e == "object" && e !== null && !Array.isArray(e);
function Qt(e) {
  let t;
  try {
    t = JSON.parse(e);
  } catch {
    return { refused: "format" };
  }
  return !q(t) || t.format !== Zt ? { refused: "format" } : typeof t.version != "number" ? { refused: "format" } : t.version !== 1 ? { refused: "version", version: t.version } : !q(t.drawing) || !Array.isArray(t.nodes) || !Array.isArray(t.outline) ? { refused: "format" } : t;
}
function en(e) {
  return "refused" in e;
}
function tn(e) {
  return q(e) && q(e.drawing) && Array.isArray(e.nodes) && Array.isArray(e.outline) && typeof e.title == "string";
}
function nn(e) {
  const t = Array.isArray(e.modules) ? e.modules.filter(tn) : [];
  return [{ title: e.title, module: e.module, architecture: e.architecture, drawing: e.drawing, nodes: e.nodes, outline: e.outline, edges: e.edges }, ...t];
}
function an(e) {
  return Array.isArray(e.glossary) ? e.glossary.filter((t) => q(t) && typeof t.value == "string") : [];
}
const rn = /* @__PURE__ */ new Set(["goal", "strategy", "solution", "context", "assumption", "justification", "moduleReference", "contractReference", "choice", "neutral", "module", "contract"]);
function on(e) {
  if (!q(e) || typeof e.name != "string" || !q(e.value)) return null;
  const { type: t, value: n } = e.value;
  return t === "text" && typeof n == "string" ? { name: e.name, value: { type: t, value: n } } : t === "count" && typeof n == "number" && Number.isFinite(n) ? { name: e.name, value: { type: t, value: n } } : null;
}
function sn(e) {
  return !q(e) || typeof e.id != "string" ? null : {
    id: e.id,
    ...typeof e.identifier == "string" ? { identifier: e.identifier } : {},
    ...typeof e.kind == "string" && rn.has(e.kind) ? { kind: e.kind } : {}
  };
}
function ln(e) {
  return Array.isArray(e.problems) ? e.problems.map((t) => !q(t) || typeof t.code != "string" || t.severity !== "error" && t.severity !== "warning" || !Array.isArray(t.arguments) || !Array.isArray(t.elements) ? null : {
    code: t.code,
    severity: t.severity,
    ...typeof t.requirement == "string" ? { requirement: t.requirement } : {},
    arguments: t.arguments.map(on).filter((n) => n !== null),
    elements: t.elements.map(sn).filter((n) => n !== null)
  }) : [];
}
function cn(e) {
  return Array.isArray(e.findings) ? e.findings.map(
    (t) => q(t) && typeof t.id == "string" && typeof t.problem == "string" && Array.isArray(t.guidelines) ? t : null
  ) : [];
}
function dn(e, t, n) {
  const r = (l, p) => Array.isArray(l) ? l.map((h) => Number.isInteger(h) ? p[h] : null).filter((h) => h != null) : [], a = { problems: r(e.problems, t), findings: r(e.findings, n) }, o = a.problems.some((l) => l.severity === "error") ? "error" : a.problems.length > 0 || a.findings.length > 0 ? "warning" : null;
  return { ...a, worst: o };
}
function It(e) {
  return e.name?.trim() || e.value;
}
function un(e, t = []) {
  const n = t.filter((o) => Number.isInteger(o.start) && Number.isInteger(o.end) && o.start >= 0 && o.end > o.start && o.end <= e.length).sort((o, l) => o.start - l.start), r = [];
  let a = 0;
  for (const o of n)
    o.start < a || (o.start > a && r.push(e.slice(a, o.start)), r.push({ use: o, text: e.slice(o.start, o.end) }), a = o.end);
  return a < e.length && r.push(e.slice(a)), r;
}
function fn(e) {
  const t = /* @__PURE__ */ new Set(), n = [];
  for (const r of e)
    for (const a of r.nodes)
      t.has(a.id) || (t.add(a.id), n.push(a));
  return n;
}
function nt(e, t) {
  if (t === "") return -1;
  const n = e.map((a, o) => ({ node: a, index: o })).filter(({ node: a, index: o }) => a.identifier.trim() === t && e.findIndex((l) => l.id === a.id) === o);
  if (n.length === 1) return n[0].index;
  const r = n.filter(({ node: a }) => !a.away);
  return r.length === 1 ? r[0].index : -1;
}
function hn(e, t) {
  const n = t[0]?.nodes ?? [], r = t.length > 1 ? fn(t) : n, a = (l) => {
    const p = l.startsWith("#") ? l.slice(1) : l, h = `${e}.`;
    if (!p.startsWith(h)) return null;
    let c;
    try {
      c = decodeURIComponent(p.slice(h.length));
    } catch {
      return { missing: p.slice(h.length) };
    }
    const u = nt(r, c);
    if (u >= 0) return r[u].id;
    const v = nt(n, c);
    return v >= 0 ? n[v].id : r.find((A) => A.id === c)?.id ?? { missing: c };
  };
  return { read: a, write: (l) => {
    const p = r.find((h) => h.id === l);
    if (!p) return null;
    for (const h of [p.identifier.trim(), l]) {
      if (h === "") continue;
      const c = `#${e}.${encodeURIComponent(h)}`;
      if (a(c) === l) return c;
    }
    return null;
  } };
}
function Ee(e, t) {
  const n = t.trim();
  if (n === "") return -1;
  const r = nt(e, n);
  if (r >= 0) return r;
  const a = e.findIndex((o) => o.module !== void 0 && tt(o) === n);
  return a >= 0 ? a : e.findIndex((o) => o.id === n);
}
function mn(e, t) {
  const n = e[t], r = n.identifier.trim();
  return r !== "" && e[Ee(e, r)]?.id === n.id ? r : n.id;
}
function Mt(e) {
  return (e ?? "").split(/[\s,]+/).filter(Boolean);
}
function Pe(e, t) {
  const n = e[t]?.id;
  return e.flatMap((r, a) => r.id === n ? [a] : []);
}
function Fe(e, t, n) {
  return Pe(e, t).find((r) => n[r]) ?? t;
}
function pn(e, t) {
  if (t === null) return e.map(() => !0);
  const n = e.map(() => !1);
  for (const o of t) {
    const l = Ee(e, o);
    if (!(l < 0))
      for (const p of Pe(e, l)) n[p] = !0;
  }
  const r = new Set(e.filter((o, l) => n[l] && o.copyUnder === void 0).map((o) => o.id)), a = e.map((o, l) => n[l] && (o.copyUnder === void 0 || r.has(o.copyUnder)));
  return e.forEach((o, l) => {
    if (!n[l] || o.copyUnder === void 0) return;
    const p = Pe(e, l);
    p.some((h) => a[h]) || (a[p[0]] = !0);
  }), a;
}
function gn(e, t, n, r) {
  if (!Array.isArray(e) || e.length !== t) return Array.from({ length: t }, () => !0);
  const a = /* @__PURE__ */ new Map(), o = /* @__PURE__ */ new Map();
  n.forEach((c, u) => {
    c.copyUnder === void 0 ? a.set(c.id, r[u]) : o.set(c.id, (o.get(c.id) ?? /* @__PURE__ */ new Map()).set(c.copyUnder, r[u]));
  });
  const l = (c, u) => o.get(c)?.get(u) ?? a.get(c), p = e.map((c) => !c.toRelationship && a.get(c.from) === !0 && l(c.to, c.from) === !0), h = /* @__PURE__ */ new Map();
  e.forEach((c, u) => {
    h.has(c.relationship) || h.set(c.relationship, u);
  });
  for (let c = !0; c; )
    c = !1, e.forEach((u, v) => {
      if (p[v] || !u.toRelationship) return;
      const A = h.get(u.to);
      a.get(u.from) === !0 && A !== void 0 && p[A] && (p[v] = !0, c = !0);
    });
  return p;
}
function An(e, t, n = []) {
  if (t.every(Boolean)) return [...e];
  const r = [], a = [];
  for (const o of e) {
    const l = o.node < n.length ? Fe(n, o.node, t) : o.node;
    if (t[l]) {
      for (; a.length > 0 && a[a.length - 1] >= o.level; ) a.pop();
      r.push({ ...o, node: l, level: a.length + 1 }), a.push(o.level);
    }
  }
  return r;
}
const Ct = 160, wn = 120, $t = typeof Intl.Segmenter == "function" ? new Intl.Segmenter(void 0, { granularity: "sentence" }) : null, Vt = typeof Intl.Segmenter == "function" ? new Intl.Segmenter(void 0, { granularity: "grapheme" }) : null;
function Sn(e) {
  return e.split(/\r\n|[\r\n\u2028\u2029\u0085]/).find((t) => t.trim() !== "")?.trim() ?? "";
}
const bn = /(?:(?:^|[\s(])(?:e\.g|i\.e|cf|viz|vs|incl|approx|fig|figs|sec|para|ref|refs|rev|ver|vol|eq|dr|mr|mrs|ms)|^(?:[0-9]+|[a-z]))\.$/i;
function yn(e) {
  const t = Sn(e);
  if ($t === null) return t;
  let n = "";
  for (const { segment: r } of $t.segment(t))
    if (n += r, !bn.test(n.trimEnd())) break;
  return n.trim();
}
function vn(e) {
  return Vt === null ? [...e] : Array.from(Vt.segment(e), (t) => t.segment);
}
function Fn(e) {
  const t = yn(e), n = vn(t);
  if (n.length <= Ct) return t;
  const r = n.slice(0, Ct - 1);
  let a = -1;
  for (let o = r.length - 1; o >= wn; o -= 1)
    if (/^\s$/u.test(r[o])) {
      a = o;
      break;
    }
  return `${(a >= 0 ? r.slice(0, a) : r).join("").trimEnd()}…`;
}
const En = {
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
  "check-evidence-citation-precision": "{a} cites a whole artifact: no section, table, figure, test identifier, fragment, or source, test or data file path: a candidate for EV.4.",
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
  "AF-VIEW-028": "{a} is a GSN Context, which SACM 2.3 has no class for: it is drawn neutral, with its text.",
  "AF-VIEW-029": "{a} is a GSN Metamodel choice, which SACM 2.3 has no class for: it is drawn neutral, with its text.",
  "AF-VIEW-030": "{a} is a GSN away context, whose SACM 2.3 class is not settled: it is drawn neutral, with its text.",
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
}, Nn = {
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
  "check-evidence-citation-precision": "{a} は節・表・図・試験 ID・フラグメントも、ソース・試験・データファイルのパスも示さずに成果物全体を引用しています（EV.4 の候補）。",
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
  "AF-VIEW-028": "{a} は GSN のコンテキストで、SACM 2.3 に対応するクラスがないため、テキストとともに中立の形で描いています。",
  "AF-VIEW-029": "{a} は GSN メタモデルの選択で、SACM 2.3 に対応するクラスがないため、テキストとともに中立の形で描いています。",
  "AF-VIEW-030": "{a} は GSN のアウェイコンテキストで、SACM 2.3 のクラスが定まっていないため、テキストとともに中立の形で描いています。",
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
}, kn = {
  en: "libSACM reported a finding about the file.",
  ja: "libSACM がファイルについて指摘しました。"
}, it = {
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
}, at = { en: ", ", ja: "、" }, Gn = { en: "with no name", ja: "（名前なし）" }, xn = {
  en: { identifier: "ID", name: "name", statement: "description" },
  ja: { identifier: "ID", name: "名前", statement: "説明" }
}, In = {
  en: { identifier: "identifier", version: "version", intent: "intent", applicability: "applicability", consequences: "consequences" },
  ja: { identifier: "識別子", version: "バージョン", intent: "意図", applicability: "適用可能性", consequences: "結果" }
};
function Mn(e, t) {
  return e.split(" ").filter(Boolean).map((n) => xn[t][n] ?? n).join(at[t]);
}
const Cn = /* @__PURE__ */ new Set(["error", "message", "reason", "detail", "label"]);
function Te(e, t) {
  return e.identifier === null ? e.id : e.kind ? `${it[t][e.kind]} ${e.identifier}` : e.identifier;
}
function $n(e, t) {
  const n = t === "ja" ? Nn : En, [r, a, o] = e.elements, l = (u) => e.arguments.find((v) => v.name === u)?.value.value, p = l("end"), h = Vn(e, p !== void 0), c = n[h];
  if (c !== void 0) {
    const u = {
      a: r ? Te(r, t) : "",
      b: a ? Te(a, t) : "",
      // The lower end of a line part of its own confidence argument (AF-GSN-035).
      c: o ? Te(o, t) : "",
      kindA: it[t][r?.kind ?? "neutral"],
      kindB: it[t][a?.kind ?? "neutral"],
      all: e.elements.map((A) => Te(A, t)).join(at[t]),
      identifier: r?.identifier ?? r?.id ?? "",
      end: p === void 0 ? "" : String(p),
      text: String(l("text") ?? ""),
      name: String(l("name") ?? ""),
      count: String(e.elements.length),
      // What libSACM's validation lists at most, in bytes, as MiB (SACM-SEC-004).
      limit: `${Math.round(Number(l("max") ?? 0) / 1048576)} MiB`,
      // A review finding (FI10): its id, and its problem's first line, which
      // the core gives, said as its summary, as the Review tab's row says it (#1031).
      finding: String(l("finding") ?? ""),
      problem: Fn(String(l("problem") ?? "")),
      // The agent that filed it, if one did (FI5).
      // One with no name, which the core stamps blank (#965), as one.
      client: String(l("client") ?? "").trim() === "" ? Gn[t] : String(l("client")),
      // An away element's own texts that differ (AF-GSN-015).
      differs: Mn(String(l("differs") ?? ""), t),
      // The module that does not publish what an away element cites (AF-GSN-016).
      module: String(l("module") ?? ""),
      // The contract module whose top away goal cites a supported goal (AF-GSN-026).
      contract: String(l("contract") ?? ""),
      // A pattern's token, and the tokens a concrete node uses (AF-GSN-027 to 029).
      token: String(l("token") ?? ""),
      // The branch a location of a piece of evidence is on (EV.8, #998).
      branch: String(l("branch") ?? ""),
      tokens: String(l("tokens") ?? "").split(" {").map((A, G) => G === 0 ? A : `{${A}`).join(at[t]),
      // What the pattern lacks (AF-GSN-031, AF-GSN-032).
      topic: In[t][String(l("topic") ?? "")] ?? String(l("topic") ?? "")
    }, v = c.replace(/\{(\w+)\}/g, (A, G) => u[G] ?? `{${G}}`);
    return e.code.startsWith("SACM-") && e.code !== "SACM-SEC-004" ? Wt(v, e) : v;
  }
  return Wt(kn[t], e);
}
function Vn(e, t) {
  const n = e.elements.length > 1;
  return (e.code === "AF-GSN-001" || e.code === "AF-GSN-025") && !n ? `${e.code}-self` : e.code === "AF-GSN-007" && n ? "AF-GSN-007-many" : e.code === "AF-GSN-027" && n ? "AF-GSN-027-many" : e.code === "AF-GSN-033" && e.arguments.some((r) => r.name === "tokens" && String(r.value.value).includes(" {")) ? "AF-GSN-033-many" : e.code === "AF-GSN-030" ? e.elements.length === 0 ? "AF-GSN-030-none" : n ? "AF-GSN-030-many" : e.code : e.code === "AF-GSN-034" && e.arguments.some((r) => r.name === "line") ? n ? "AF-GSN-034-line" : "AF-GSN-034-challenge" : e.code === "AF-VIEW-009" && t ? "AF-VIEW-009-end" : e.code === "AF-REG-003" && !e.arguments.some((r) => r.name === "name") ? "AF-REG-003-id" : e.code === "check-evidence-state-fixed" && e.arguments.some((r) => r.name === "branch") ? "check-evidence-state-fixed-branch" : (e.code === "AF-REVIEW-101" || e.code === "AF-REVIEW-102") && e.arguments.some((r) => r.name === "client") ? `${e.code}-agent` : e.code;
}
function Wt(e, t) {
  const n = t.arguments.filter((r) => !Cn.has(r.name)).filter((r) => r.value.type === "count" || r.value.value.length <= 80).map((r) => `${r.name}: ${String(r.value.value)}`);
  return n.length > 0 ? `${e} (${n.join(", ")})` : e;
}
const Wn = "http://www.w3.org/2000/svg", Rn = "http://www.w3.org/XML/1998/namespace", Tn = /* @__PURE__ */ new Set(["svg", "g", "title", "desc", "rect", "circle", "ellipse", "line", "polyline", "polygon", "path", "text", "tspan"]);
function Ln(e) {
  const t = e.toLowerCase();
  return t.startsWith("on") || t === "style" || t === "href" || t === "xmlns" ? !1 : t.includes(":") ? t === "xml:lang" || t === "xml:space" : /^[a-z][a-z0-9-]*$/.test(t);
}
function Dn(e) {
  return Tn.has(e);
}
const On = /* @__PURE__ */ new Set(["aria-labelledby", "aria-describedby"]);
function jt(e, t, n) {
  if (!Dn(t.name)) return null;
  const r = e.createElementNS(Wn, t.name);
  for (const [a, o] of Object.entries(t.attributes))
    Ln(a) && (a === "id" ? r.setAttribute("id", n + o) : On.has(a) ? r.setAttribute(a, o.split(/\s+/).filter(Boolean).map((l) => n + l).join(" ")) : a.startsWith("xml:") ? r.setAttributeNS(Rn, a, o) : r.setAttribute(a, o));
  for (const a of t.children)
    if (typeof a == "string") r.append(e.createTextNode(a));
    else {
      const o = jt(e, a, n);
      o && r.append(o);
    }
  return r;
}
const jn = /* @__PURE__ */ new Set(["https:", "http:", "mailto:"]);
function Pn(e) {
  if (e === "" || /[\u0000-\u0020\u007f-\u009f\u00a0\u1680\u2000-\u200f\u2028-\u202f\u205f-\u206f\u3000\ufeff\\]/.test(e)) return null;
  let t;
  try {
    t = new URL(e);
  } catch {
    return null;
  }
  return !jn.has(t.protocol) || !e.startsWith(t.protocol) ? null : t.protocol === "mailto:" ? t.pathname !== "" ? t.href : null : !e.startsWith(`${t.protocol}//`) || t.hostname === "" || t.username !== "" || t.password !== "" ? null : t.href;
}
function Bn(e, t) {
  const n = Pn(t);
  if (n === null) {
    const a = e.createElement("span");
    return a.className = "afv-location afv-reader-text", a.textContent = t, a;
  }
  const r = e.createElement("a");
  return r.className = "afv-location afv-reader-text", r.href = n, r.rel = "noopener noreferrer", n.startsWith("mailto:") || (r.target = "_blank"), r.textContent = t, r;
}
function he(e, t) {
  return !e[t].reference && t + 1 < e.length && e[t + 1].level > e[t].level;
}
function Be(e, t) {
  for (let n = t - 1; n >= 0; n--) if (e[n].level < e[t].level) return n;
  return null;
}
function st(e, t) {
  const n = [];
  let r = 1 / 0;
  return e.forEach((a, o) => {
    a.level > r || (r = 1 / 0, n.push(o), t.has(o) && he(e, o) && (r = a.level));
  }), n;
}
function Pt(e, t, n) {
  let r = null;
  for (let a = Be(e, n); a !== null; a = Be(e, a))
    t.has(a) && (r ??= new Set(t), r.delete(a));
  return r ?? t;
}
function Hn(e, t) {
  const n = Be(e, t), r = e[t].level;
  let a = 0, o = 0;
  for (let l = n === null ? 0 : n + 1; l < e.length && !(n !== null && e[l].level <= e[n].level); l++)
    e[l].level === r && (o += 1, l <= t && (a += 1));
  return { position: a, size: o };
}
function Un(e) {
  return ["ArrowDown", "ArrowUp", "ArrowRight", "ArrowLeft", "Home", "End"].includes(e);
}
function zn(e, t, n, r) {
  const a = Pt(e, t, n), o = st(e, a), l = o.indexOf(n);
  switch (r) {
    case "ArrowDown":
      return { at: o[Math.min(l + 1, o.length - 1)] ?? n, folded: a };
    case "ArrowUp":
      return { at: o[Math.max(l - 1, 0)] ?? n, folded: a };
    case "Home":
      return { at: o[0] ?? n, folded: a };
    case "End":
      return { at: o[o.length - 1] ?? n, folded: a };
    case "ArrowRight": {
      if (!he(e, n)) return { at: n, folded: a };
      if (a.has(n)) {
        const p = new Set(a);
        return p.delete(n), { at: n, folded: p };
      }
      return { at: n + 1, folded: a };
    }
    case "ArrowLeft":
      return he(e, n) && !a.has(n) ? { at: n, folded: new Set(a).add(n) } : { at: Be(e, n) ?? n, folded: a };
  }
}
function qn(e, t, n) {
  const r = e.findIndex((a) => a.node === n && !a.reference);
  return r < 0 ? null : { row: r, folded: Pt(e, t, r) };
}
function _n(e, t, n, r) {
  if (!he(e, n)) return { at: r, folded: t };
  const a = new Set(t);
  return a.has(n) ? a.delete(n) : a.add(n), { at: r >= 0 && !st(e, a).includes(r) ? n : r, folded: a };
}
const Xn = 0.05, Kn = 4, Le = 1.25, De = 0.2;
function Ze(e, t, n = 16) {
  const [r, a, o, l] = e, p = { width: Math.max(1, t.width - 2 * n), height: Math.max(1, t.height - 2 * n) }, h = Math.min(p.width / Math.max(1, o), p.height / Math.max(1, l), 1);
  return {
    x: r + o / 2 - t.width / 2 / h,
    y: a + l / 2 - t.height / 2 / h,
    scale: h
  };
}
function ve(e, t, n) {
  const r = Math.min(Kn, Math.max(Math.min(Xn, e.scale), e.scale * t)), a = e.x + n.x / e.scale, o = e.y + n.y / e.scale;
  return { x: a - n.x / r, y: o - n.y / r, scale: r };
}
function Oe(e, t, n) {
  return { ...e, x: e.x - t / e.scale, y: e.y - n / e.scale };
}
function Rt(e, t, n, r = 24) {
  const [a, o, l, p] = t, h = r / e.scale, c = n.width / e.scale, u = n.height / e.scale, v = (A, G, g, w) => G + 2 * h > w ? A + G / 2 - w / 2 : A - h < g ? A - h : A + G + h > g + w ? A + G + h - w : g;
  return { ...e, x: v(a, l, e.x, c), y: v(o, p, e.y, u) };
}
const Jn = (e) => Math.round(e * 100) / 100;
function Yn(e, t) {
  return [e.x, e.y, t.width / e.scale, t.height / e.scale].map(Jn).join(" ");
}
const Zn = {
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
}, Bt = {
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
function Ht(e) {
  return Ut(e) === "ja" ? Bt : Zn;
}
function Ut(e) {
  return e.toLowerCase().split("-")[0] === "ja" ? "ja" : "en";
}
function J(e, t) {
  return e.replace(/\{(\w+)\}/g, (n, r) => r in t ? String(t[r]) : n);
}
function rt(e, t) {
  const n = e[t.kind] ?? e.neutral;
  return t.away ? J(e.away, { kind: e === Bt ? n : n.toLowerCase() }) : n;
}
function Qn(e, t, n = null) {
  const r = [
    t.defeated ? e.defeated : null,
    t.undeveloped ? e.undeveloped : null,
    t.supportedByContract ? e.supportedByContract : null,
    t.uninstantiated ? e.uninstantiated : null,
    n === "error" ? e.error : n === "warning" ? e.warning : null
  ].filter(Boolean), a = rt(e, t);
  return r.length > 0 ? `${a} (${r.join(", ")})` : a;
}
function ei(e) {
  if (e.label !== void 0) return e.label;
  const n = (e.name && e.name.trim() !== "" && e.name.trim() !== e.identifier.trim() ? e.name : null) || e.statement || "";
  return n.trim() === e.identifier.trim() ? "" : n;
}
const U = "http://www.w3.org/2000/svg", ti = 4, ni = 300, ii = 300;
function m(e, t, n, r) {
  const a = e.createElement(t);
  return n && (a.className = n), r !== void 0 && (a.textContent = r), a;
}
function K(e, t, n, r) {
  const a = m(e, "button", `afv-button ${r}`, n);
  return a.type = "button", a.setAttribute("aria-label", t), a.title = t, a;
}
function ot(e, t, n) {
  const r = Ht(n), a = t.refused === "version" ? J(r.refusedVersion, { version: t.version }) : t.refused === "load" ? r.refusedLoad : r.refusedFormat;
  e.replaceChildren(m(e.ownerDocument, "p", "afv-refused", a));
}
function ai(e, t) {
  const n = t.documentElement, r = e.matchMedia?.("(prefers-color-scheme: dark)"), a = /* @__PURE__ */ new Set(), o = () => n.dataset.theme ? n.dataset.theme === "dark" : r?.matches ?? !1;
  return {
    isDark: o,
    toggle: () => {
      n.dataset.theme = o() ? "light" : "dark";
      for (const l of a) l();
    },
    watch: (l) => (a.add(l), r?.addEventListener("change", l), () => {
      a.delete(l), r?.removeEventListener("change", l);
    })
  };
}
function ri(e, t) {
  return { window: e, document: t, root: t, theme: ai(e, t) };
}
function Tt(e, t) {
  if (t === null || t.trim() === "") return -1;
  const n = t.trim(), r = (o) => o.module !== void 0 && (o.module.identifier === n || o.module.id === n), a = e.findIndex((o) => r(o) && o.architecture !== !0);
  return a >= 0 ? a : e.findIndex(r);
}
function oi(e, t, n = !1) {
  return e.findIndex((r) => r.module?.id === t && r.architecture === !0 === n);
}
function si(e, t) {
  const n = e.map((a, o) => ({ view: a, index: o })).filter(({ view: a }) => a.nodes.some((o) => o.id === t));
  return (n.find(({ view: a }) => a.module && a.nodes.some((o) => o.id === t && o.opens?.select !== t)) ?? n.find(({ view: a }) => a.module) ?? n[0])?.index ?? -1;
}
function li(e, t, n) {
  const r = e.bottom + 6;
  if (r + t <= n - 8) return r;
  const a = e.top - t - 6;
  return a >= 8 ? a : Math.max(8, Math.min(r, n - 8 - t));
}
function ci(e, t, n = ri(window, document), r = {}) {
  const a = nn(t), o = r.elementId === void 0 ? e.id || "case" : r.elementId;
  let l = {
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
    wheelPans: !0,
    onSelect: null,
    ...r
  };
  const p = { navigatorHidden: null, glossaryHidden: !1, view: null, fitted: !0, selected: null };
  let h = { teardown: () => {
  }, select: () => {
  }, clear: () => {
  } }, c = 0, u = !1, v = null;
  const A = (w, N) => {
    if (u) {
      v = [w, N];
      return;
    }
    h.teardown(), w !== c && (p.view = null, p.selected = null), c = w, u = !0;
    try {
      h = di(e, t, a, w, N, p, n, A, l);
    } finally {
      u = !1;
    }
    const D = v;
    v = null, D && A(...D);
  }, G = Tt(a, l.view);
  A(G >= 0 ? G : 0, { select: null, focus: null, follow: !0 });
  const g = (w, N) => Array.isArray(w) && Array.isArray(N) ? w.join(" ") === N.join(" ") : w === N;
  return {
    update(w) {
      const N = l;
      l = { ...l, ...w };
      const D = (B) => B in w && !g(N[B], l[B]);
      if (D("view")) {
        const B = Tt(a, l.view);
        A(B >= 0 ? B : 0, { select: null, focus: null, follow: !1 });
        return;
      }
      if (D("outline") && (p.navigatorHidden = null), ["language", "show", "highlight", "outline", "narrowAt", "headings", "wheelPans", "elementId", "prefix"].some(D) && A(c, { select: p.selected, focus: null, follow: !1, keepView: !0 }), "selected" in w)
        if (l.selected === null)
          p.selected !== null && h.clear();
        else {
          const { nodes: B } = a[c], re = Ee(B, l.selected);
          re >= 0 && B[re].id !== p.selected && h.select(l.selected);
        }
    },
    destroy: () => h.teardown()
  };
}
function di(e, t, n, r, a, o, l, p, h) {
  const { document: c } = l, u = Ht(h.language ?? t.language), { elementId: v, prefix: A } = h, G = n[r], g = G.nodes, w = pn(g, h.show), N = An(G.outline, w, g), D = an(t), lt = ln(t), B = cn(t), re = g.map((i) => dn(i, lt, B)), zt = Ut(h.language ?? t.language), _ = v === null ? null : hn(v, n), qt = (i) => _?.write(g[i].id) ?? null, ct = (i, s, d) => m(c, h.headings ? i === 1 ? "h1" : "h2" : "p", s, d), He = (i, s = !1) => oi(n, i, s), me = [], y = (i, s, d, f) => {
    i.addEventListener(s, d, f), me.push(() => i.removeEventListener(s, d, f));
  }, Ne = m(c, "header", "afv-bar");
  Ne.setAttribute("part", "toolbar");
  const dt = ct(1, "afv-title", G.title), pe = m(c, "div", "afv-tools");
  pe.setAttribute("role", "group"), pe.setAttribute("aria-label", u.toolbar);
  const oe = K(c, u.navigator, u.navigator, "afv-navigator-toggle"), ut = K(c, u.zoomOut, "−", "afv-zoom-out"), ft = K(c, u.zoomIn, "+", "afv-zoom-in"), ht = K(c, u.fit, u.fit, "afv-fit"), mt = m(c, "output", "afv-zoom-level"), pt = [
    [u.panLeft, "←", "afv-pan-left", 1, 0],
    [u.panUp, "↑", "afv-pan-up", 0, 1],
    [u.panDown, "↓", "afv-pan-down", 0, -1],
    [u.panRight, "→", "afv-pan-right", -1, 0]
  ].map(([i, s, d, f, S]) => ({ made: K(c, i, s, d), dx: f, dy: S })), Ue = K(c, u.dark, u.dark, "afv-dark"), ie = D.length > 0 ? K(c, u.glossary, u.glossary, "afv-glossary-toggle") : null;
  pe.append(oe, ...ie ? [ie] : [], ut, ft, ht, mt, ...pt.map((i) => i.made), Ue);
  let Y = null;
  if (n.length > 1) {
    const i = m(c, "label", "afv-view");
    Y = m(c, "select", "afv-view-picker"), Y.id = `${A}view`, i.htmlFor = Y.id, i.append(m(c, "span", "afv-view-label", u.view), Y), n.forEach((s, d) => {
      const f = m(c, "option", "", s.title);
      f.value = String(d), f.selected = d === r, Y.append(f);
    }), Ne.append(dt, i, pe);
  } else Ne.append(dt, pe);
  const ge = m(c, "div", "afv-body"), C = m(c, "nav", "afv-navigator");
  C.id = `${A}navigator`, C.setAttribute("part", "outline");
  const ke = ct(2, "afv-navigator-title", u.navigator);
  ke.id = `${A}navigator-title`, C.setAttribute("aria-labelledby", ke.id), oe.setAttribute("aria-controls", C.id), oe.setAttribute("aria-pressed", "true");
  const X = m(c, "ul", "afv-tree");
  X.setAttribute("role", "tree"), X.setAttribute("aria-labelledby", ke.id), C.append(ke, X);
  const F = m(c, "div", "afv-stage");
  F.setAttribute("part", "diagram"), F.tabIndex = 0, F.setAttribute("role", "region"), F.setAttribute("aria-label", J(u.drawing, { title: G.title }));
  const H = m(c, "aside", "afv-details");
  H.id = `${A}details`, H.setAttribute("part", "details"), H.setAttribute("aria-label", u.details), H.setAttribute("aria-live", "polite"), H.hidden = !0;
  const se = m(c, "p", "afv-status");
  se.setAttribute("role", "status");
  const ze = m(c, "p", "afv-hidden-text", u.hint);
  ze.id = `${A}hint`, X.setAttribute("aria-describedby", ze.id);
  const qe = m(c, "p", "afv-hidden-text", u.panHint);
  qe.id = `${A}pan-hint`, F.setAttribute("aria-describedby", qe.id);
  const $ = D.length > 0 ? m(c, "section", "afv-glossary") : null;
  $?.setAttribute("part", "glossary");
  const V = m(c, "div", "afv-tip");
  V.id = `${A}tip`, V.setAttribute("aria-live", "polite"), V.hidden = !0, ge.append(F, H, C, ...$ ? [$] : []), ge.classList.toggle("afv-has-glossary", $ !== null), e.replaceChildren(Ne, ge, se, ze, qe, V);
  const O = jt(c, G.drawing, A);
  if (!O)
    return ot(e, { refused: "format" }, h.language ?? t.language), { teardown: () => {
    }, select: () => {
    }, clear: () => {
    } };
  const Ge = (G.drawing.attributes.viewBox ?? "0 0 1 1").split(/\s+/).map(Number);
  O.setAttribute("width", "100%"), O.setAttribute("height", "100%"), O.setAttribute("preserveAspectRatio", "xMinYMin meet"), F.append(O);
  const le = c.createElementNS(U, "g");
  le.setAttribute("class", "afv-marks"), le.setAttribute("aria-hidden", "true");
  const _t = new Set(
    h.highlight.flatMap((i) => {
      const s = Ee(g, i);
      return s < 0 ? [] : Pe(g, s).filter((d) => w[d]);
    })
  );
  for (const i of _t) {
    const s = c.createElementNS(U, "rect");
    s.setAttribute("class", "afv-highlight");
    const [d, f, S, b] = g[i].bounds;
    s.setAttribute("x", String(d - 6)), s.setAttribute("y", String(f - 6)), s.setAttribute("width", String(S + 12)), s.setAttribute("height", String(b + 12)), le.append(s);
  }
  const xe = c.createElementNS(U, "g");
  xe.setAttribute("class", "afv-problem-marks"), xe.setAttribute("aria-hidden", "true"), g.forEach((i, s) => {
    const { worst: d } = re[s];
    !d || !w[s] || !Array.isArray(i.mark) || xe.append(ui(c, i.mark, d));
  }), O.append(xe);
  const Ie = c.createElementNS(U, "g");
  Ie.setAttribute("aria-hidden", "true"), le.append(Ie);
  const Me = c.createElementNS(U, "rect");
  Me.setAttribute("class", "afv-selection afv-hide");
  const Ce = c.createElementNS(U, "rect");
  Ce.setAttribute("class", "afv-ring afv-hide"), le.append(Me, Ce), O.append(le);
  const ce = c.createElementNS(U, "g");
  ce.setAttribute("class", "afv-hits"), ce.setAttribute("aria-hidden", "true");
  const gt = (i, s, d) => {
    const f = c.createElementNS(U, "rect");
    f.setAttribute("class", `afv-hit ${s}`);
    const [S, b, E, M] = i;
    f.setAttribute("x", String(S)), f.setAttribute("y", String(b)), f.setAttribute("width", String(Math.max(0, E))), f.setAttribute("height", String(Math.max(0, M))), Object.assign(f.dataset, d), ce.append(f);
  };
  g.forEach((i, s) => {
    if (w[s]) {
      if (i.opens && He(i.opens.package, i.opens.architecture) >= 0)
        for (const d of i.opens.areas ?? []) gt(d, "afv-hit-open", { open: String(s) });
      (i.terms ?? []).forEach((d, f) => {
        D[d.term] && gt(d.area, "afv-hit-term", { termOf: String(s), use: String(f) });
      });
    }
  }), O.append(ce);
  let x = { x: 0, y: 0, scale: 1 }, I = { width: 1, height: 1 }, de = !0, W = N.length > 0 ? 0 : -1, Z = /* @__PURE__ */ new Set(), _e = !1, Ae = null;
  const Xt = g.map((i) => O.querySelector(`[id="${CSS.escape(A + i.element)}"]`));
  g.forEach((i, s) => {
    const d = Xt[s];
    d && (d.dataset.node = String(s), w[s] || d.classList.add("afv-hide"));
  });
  const Xe = O.querySelector(".af-edges")?.children ?? null;
  if (Xe && !w.every(Boolean)) {
    const i = gn(G.edges, Xe.length, g, w);
    [...Xe].forEach((s, d) => {
      i[d] || s.classList.add("afv-hide");
    });
  }
  const Q = N.map((i, s) => {
    const d = g[i.node], f = m(c, "li", i.reference ? "afv-row afv-reference" : "afv-row");
    f.setAttribute("role", "treeitem"), f.tabIndex = -1, f.dataset.row = String(s), f.dataset.node = String(i.node);
    const S = Hn(N, s);
    f.setAttribute("aria-level", String(i.level)), f.setAttribute("aria-posinset", String(S.position)), f.setAttribute("aria-setsize", String(S.size)), f.setAttribute("aria-selected", "false"), f.style.setProperty("--afv-level", String(i.level));
    const b = m(c, "span", "afv-row-toggle");
    b.setAttribute("aria-hidden", "true");
    const E = ei(d), M = m(c, "span", "afv-row-label afv-case-text");
    if (E && (M.title = E), M.append(m(c, "span", "afv-hidden-text", `${Qn(u, d, re[i.node].worst)} `)), i.reference) {
      const P = m(c, "span", "", "↪ ");
      P.setAttribute("aria-hidden", "true"), M.append(P, E, m(c, "span", "afv-hidden-text", ` (${u.reference})`));
    } else M.append(E);
    return f.append(b, M, m(c, "span", "afv-row-meta af-mono", tt(d))), f;
  });
  X.append(...Q);
  const we = (i, s, d) => {
    if (!s) {
      i.classList.add("afv-hide");
      return;
    }
    const [f, S, b, E] = s;
    i.setAttribute("x", String(f - d)), i.setAttribute("y", String(S - d)), i.setAttribute("width", String(b + 2 * d)), i.setAttribute("height", String(E + 2 * d)), i.classList.remove("afv-hide");
  }, $e = () => {
    O.setAttribute("viewBox", Yn(x, I)), mt.textContent = J(u.zoomLevel, { percent: Math.round(x.scale * 100) });
  }, j = (i, s = !1) => {
    x = i, de = s, o.view = x, o.fitted = de, $e();
  }, Ve = (i) => g[i].bounds, At = (i) => {
    Ie.replaceChildren(), i !== null && g.forEach((s, d) => {
      if (d === i || s.id !== g[i].id || !w[d]) return;
      const f = c.createElementNS(U, "rect");
      f.setAttribute("class", "afv-selection"), we(f, s.bounds, 3), Ie.append(f);
    });
  }, Se = () => {
    const i = new Set(st(N, Z));
    Q.forEach((s, d) => {
      s.hidden = !i.has(d), he(N, d) && s.setAttribute("aria-expanded", String(!Z.has(d))), s.tabIndex = d === W ? 0 : -1;
    }), we(Ce, _e && W >= 0 ? Ve(N[W].node) : null, 5);
  }, wt = (i) => {
    const s = Q[i];
    if (!s || C.hidden) return;
    const d = C.getBoundingClientRect(), f = s.getBoundingClientRect();
    f.top < d.top ? C.scrollTop -= d.top - f.top + 4 : f.bottom > d.bottom && (C.scrollTop += f.bottom - d.bottom + 4);
  }, ee = (i, s, d, f = "") => {
    i.append(m(c, "dt", "", s), m(c, "dd", f, d));
  }, Kt = (i) => {
    const s = g[i], d = m(c, "div", "afv-details-head"), f = m(c, "h2", "afv-details-title", [rt(u, s), tt(s)].filter(Boolean).join(" ")), S = K(c, u.close, "×", "afv-close");
    S.addEventListener("click", () => be(!0)), d.append(f, S);
    const b = m(c, "dl", "afv-details-list");
    if (ee(b, u.kind, rt(u, s)), s.identifier && ee(b, u.identifier, s.identifier, "afv-case-text af-mono"), s.name && ee(b, u.name, s.name, "afv-case-text"), s.statement) {
      const T = m(c, "dd", "afv-case-text afv-description");
      for (const L of un(s.statement, s.terms)) {
        const Gt = typeof L == "string" ? void 0 : D[L.use.term];
        if (typeof L == "string" || !Gt) {
          T.append(typeof L == "string" ? L : L.text);
          continue;
        }
        const z = m(c, "button", "afv-term", L.text);
        z.type = "button", z.setAttribute("aria-expanded", "false"), z.setAttribute("aria-controls", V.id), z.addEventListener("click", () => k === z ? ne(!1) : Ke(Gt, z, z)), z.addEventListener("keydown", (xt) => {
          xt.key === "Escape" && k === z && (xt.stopPropagation(), ne(!0));
        }), T.append(z);
      }
      b.append(m(c, "dt", "", u.statement), T);
    }
    s.away && ee(b, u.module, s.away.module, "afv-case-text"), s.sacm && (ee(b, u.sacmClass, s.sacm.class, "afv-literal"), s.sacm.declaration && ee(b, u.declaration, s.sacm.declaration, "afv-literal"), ee(b, u.sacmId, s.id, "afv-literal"));
    const E = [
      s.defeated === !0 && u.defeated,
      s.undeveloped && u.undeveloped,
      s.supportedByContract && u.supportedByContract,
      s.uninstantiated && u.uninstantiated,
      s.public && u.public
    ].filter(
      (T) => typeof T == "string"
    );
    E.length > 0 && ee(b, u.marks, E.join(", "));
    const M = (Array.isArray(s.locations) ? s.locations : []).filter((T) => typeof T == "string");
    M.length > 0 && b.append(m(c, "dt", "", u.location));
    for (const T of M) {
      const L = m(c, "dd", "afv-location-value");
      L.append(Bn(c, T)), b.append(L);
    }
    const P = [d, b], ue = re[i];
    ue.problems.length > 0 && P.push(fi(c, u, zt, ue.problems)), ue.findings.length > 0 && P.push(hi(c, u, ue.findings));
    const fe = s.opens ? He(s.opens.package, s.opens.architecture) : -1;
    if (s.opens && fe >= 0) {
      const T = K(c, J(u.openModule, { module: n[fe].module?.identifier ?? "" }), J(u.openModule, { module: n[fe].module?.identifier ?? "" }), "afv-open-module"), L = s.opens.select ?? null;
      T.addEventListener("click", () => p(fe, { select: L, focus: "tree", follow: !1 })), P.push(T);
    }
    H.replaceChildren(...P), H.hidden = !1;
  }, be = (i) => {
    H.hidden || (ne(!1), H.hidden = !0, i && W >= 0 && Q[W].focus({ preventScroll: !0 }));
  };
  let k = null, ye = !1, We = 0;
  const te = () => {
    l.window.clearTimeout(We), We = 0;
  };
  me.push(te);
  const Ke = (i, s, d, f = !1) => {
    te(), k && k !== d && k instanceof HTMLElement && k.setAttribute("aria-expanded", "false"), k = d, ye = f;
    const S = It(i), E = [m(c, "p", "afv-tip-term afv-reader-text", S)];
    S !== i.value && E.push(m(c, "p", "afv-tip-value afv-reader-text", i.value)), E.push(m(c, "p", i.definition ? "afv-tip-definition afv-reader-text" : "afv-tip-definition afv-tip-none", i.definition ?? u.noDefinition)), V.replaceChildren(...E), V.hidden = !1, d instanceof HTMLElement && d.setAttribute("aria-expanded", "true");
    const M = s.getBoundingClientRect(), P = V.offsetWidth, ue = V.offsetHeight, fe = l.window.innerWidth, T = Math.max(8, Math.min(M.left, fe - P - 8)), L = li(M, ue, l.window.innerHeight);
    V.style.left = `${Math.round(T)}px`, V.style.top = `${Math.round(L)}px`;
  }, ne = (i) => {
    if (te(), !k) return;
    const s = k;
    k = null, ye = !1, V.hidden = !0, V.replaceChildren(), s instanceof HTMLElement && (s.setAttribute("aria-expanded", "false"), i && s.focus());
  }, St = (i) => {
    const s = Number(i.dataset.termOf), d = g[s]?.terms?.[Number(i.dataset.use)], f = d ? D[d.term] : void 0;
    return f ? { term: f, node: s } : null;
  };
  y(ce, "pointerover", (i) => {
    const s = i.target.closest?.(".afv-hit-term");
    if (!s || i.pointerType === "touch") return;
    if (k === s) {
      te();
      return;
    }
    if (k && !ye) return;
    const d = St(s);
    d && (te(), We = l.window.setTimeout(() => Ke(d.term, s, s, !0), ni));
  });
  const bt = () => {
    if (!ye) {
      te();
      return;
    }
    te(), We = l.window.setTimeout(() => ne(!1), ii);
  };
  y(ce, "pointerout", (i) => {
    i.target.closest?.(".afv-hit-term") && bt();
  }), y(V, "pointerenter", () => {
    ye && te();
  }), y(V, "pointerleave", bt), y(l.document, "keydown", (i) => {
    i.key !== "Escape" || !k || (i.stopPropagation(), ne(k instanceof HTMLElement && l.root.activeElement === k));
  }), y(l.document, "pointerdown", (i) => {
    if (!k) return;
    const s = i.composedPath()[0] ?? i.target;
    V.contains(s) || s === k || k instanceof HTMLElement && k.contains(s) || ne(!1);
  });
  const ae = (i, s = !1, d = !1, f = !1) => {
    if (!w[i]) return;
    o.selected = g[i].id;
    const S = qn(N, Z, Fe(g, i, w));
    if (S && (Z = S.folded, s || (W = S.row)), Q.forEach((b, E) => b.setAttribute("aria-selected", String(E === S?.row))), Se(), S && wt(S.row), we(Me, Ve(i), 3), At(i), Kt(i), se.textContent = "", _ && !f) {
      const b = l.window.location, E = qt(i) ?? "";
      b.hash !== E && l.window.history.replaceState(null, "", E || `${b.pathname}${b.search}`);
    }
    d && h.onSelect?.({ node: g[i], name: mn(g, i), view: G }), l.window.requestAnimationFrame(() => {
      Re(), j(Rt(x, Ve(i), I));
    });
  }, Jt = (i) => {
    W = i, Se(), Q[i].focus({ preventScroll: !0 }), wt(i), j(Rt(x, Ve(N[i].node), I));
  };
  y(X, "keydown", (i) => {
    if (!(W < 0))
      if (Un(i.key)) {
        i.preventDefault();
        const s = zn(N, Z, W, i.key);
        Z = s.folded, Jt(s.at);
      } else i.key === "Enter" || i.key === " " ? (i.preventDefault(), ae(N[W].node, !0, !0)) : i.key === "Escape" && (k ? ne(!1) : be(!0));
  }), y(X, "click", (i) => {
    const s = i.target.closest?.("[role=treeitem]");
    if (!s) return;
    const d = Number(s.dataset.row);
    if (i.target.closest(".afv-row-toggle") && he(N, d)) {
      const f = _n(N, Z, d, W);
      Z = f.folded, W = f.at, Se();
      return;
    }
    W = d, s.focus({ preventScroll: !0 }), ae(N[d].node, !0, !0);
  }), y(X, "focusin", (i) => {
    _e = !0;
    const s = i.target.closest?.("[role=treeitem]");
    s && (W = Number(s.dataset.row)), Se();
  }), y(X, "focusout", () => {
    _e = !1, we(Ce, null, 0);
  }), y(F, "keydown", (i) => {
    if (i.target !== F) return;
    const d = { ArrowLeft: [1, 0], ArrowRight: [-1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }[i.key];
    d ? (i.preventDefault(), j(Oe(x, d[0] * I.width * De, d[1] * I.height * De))) : i.key === "+" || i.key === "=" ? j(ve(x, Le, { x: I.width / 2, y: I.height / 2 })) : i.key === "-" ? j(ve(x, 1 / Le, { x: I.width / 2, y: I.height / 2 })) : i.key === "Escape" && (k ? ne(!1) : be(!1));
  }), y(H, "keydown", (i) => {
    i.key === "Escape" && !k && be(!0);
  });
  let R = null;
  y(F, "pointerdown", (i) => {
    i.button === 0 && (R = { id: i.pointerId, x: i.clientX, y: i.clientY, dragging: !1 });
  }), y(F, "pointermove", (i) => {
    if (!R || R.id !== i.pointerId) return;
    const s = i.clientX - R.x, d = i.clientY - R.y;
    !R.dragging && Math.hypot(s, d) < ti || (R.dragging || (R.dragging = !0, F.setPointerCapture?.(i.pointerId), F.classList.add("afv-dragging")), j(Oe(x, s, d)), R.x = i.clientX, R.y = i.clientY);
  });
  const yt = (i) => {
    if (!R || R.id !== i.pointerId) return;
    const s = R.dragging;
    if (R = null, F.classList.remove("afv-dragging"), s || i.type === "pointercancel") return;
    const d = i.target, f = d.closest?.(".afv-hit-open");
    if (f) {
      const M = g[Number(f.dataset.open)]?.opens, P = M ? He(M.package, M.architecture) : -1;
      if (M && P >= 0) {
        p(P, { select: M.select ?? null, focus: "tree", follow: !1 });
        return;
      }
    }
    const S = d.closest?.(".afv-hit-term"), b = S ? St(S) : null;
    if (S && b) {
      ae(b.node, !1, !0), Ke(b.term, S, S);
      return;
    }
    const E = d.closest?.("[data-node]");
    E && ae(Number(E.dataset.node), !1, !0);
  };
  y(F, "pointerup", yt), y(F, "pointercancel", yt), y(
    F,
    "wheel",
    (i) => {
      const s = i.ctrlKey || i.metaKey;
      if (!s && (!h.wheelPans || ge.scrollHeight > ge.clientHeight)) return;
      i.preventDefault();
      const d = F.getBoundingClientRect(), f = i.deltaMode === 1 ? 16 : i.deltaMode === 2 ? I.height : 1;
      j(s ? ve(x, Math.exp(-i.deltaY * f * 2e-3), { x: i.clientX - d.left, y: i.clientY - d.top }) : Oe(x, -i.deltaX * f, -i.deltaY * f));
    },
    { passive: !1 }
  );
  const vt = () => ({ x: I.width / 2, y: I.height / 2 });
  y(ft, "click", () => j(ve(x, Le, vt()))), y(ut, "click", () => j(ve(x, 1 / Le, vt()))), y(ht, "click", () => j(Ze(Ge, I), !0));
  for (const i of pt)
    y(i.made, "click", () => j(Oe(x, i.dx * I.width * De, i.dy * I.height * De)));
  if (y(oe, "click", () => {
    C.hidden = !C.hidden, o.navigatorHidden = C.hidden, oe.setAttribute("aria-pressed", String(!C.hidden)), l.window.requestAnimationFrame(() => Re());
  }), C.hidden = o.navigatorHidden ?? h.outline === "none", oe.setAttribute("aria-pressed", String(!C.hidden)), ie && $ && ($.id = `${A}glossary`, ie.setAttribute("aria-controls", $.id), $.hidden = o.glossaryHidden, ie.setAttribute("aria-pressed", String(!$.hidden)), y(ie, "click", () => {
    $.hidden = !$.hidden, o.glossaryHidden = $.hidden, ie.setAttribute("aria-pressed", String(!$.hidden)), l.window.requestAnimationFrame(() => Re());
  })), Y) {
    const i = Y;
    y(i, "change", () => {
      const s = Number(i.value);
      s === r || !n[s] || p(s, { select: null, focus: "picker", follow: !1 });
    });
  }
  const Je = () => Ue.setAttribute("aria-pressed", String(l.theme.isDark()));
  if (y(Ue, "click", () => {
    l.theme.toggle(), Je();
  }), me.push(l.theme.watch(Je)), Je(), $) {
    const i = m(c, "h2", "afv-glossary-title", u.glossary);
    i.id = `${A}glossary-title`, $.setAttribute("aria-labelledby", i.id);
    const s = m(c, "dl", "afv-glossary-list");
    for (const d of D) {
      const f = It(d), S = m(c, "dt", "afv-glossary-term afv-reader-text", f);
      f !== d.value && S.append(" ", m(c, "span", "afv-glossary-value", `(${d.value})`)), s.append(S, m(c, "dd", d.definition ? "afv-reader-text" : "afv-tip-none", d.definition ?? u.noDefinition));
    }
    $.append(i, s);
  }
  const Ft = () => {
    if (!_) return;
    const i = _.read(l.window.location.hash);
    if (i === null) return;
    if (typeof i != "string") {
      se.textContent = J(u.noSuchNode, { name: i.missing });
      return;
    }
    const s = g.findIndex((f) => f.id === i), d = s < 0 ? s : Fe(g, s, w);
    if (d >= 0 && !w[d]) {
      se.textContent = J(u.noSuchNode, { name: l.window.location.hash.slice(1) });
      return;
    }
    if (d < 0) {
      const f = si(n, i);
      f >= 0 && f !== r && p(f, { select: i, focus: null, follow: !1 });
      return;
    }
    ae(d);
  };
  _ && y(l.window, "hashchange", Ft);
  const Et = () => e.classList.toggle("afv-below", h.outline === "below" || h.narrowAt !== null && e.clientWidth <= h.narrowAt), Re = () => {
    Et();
    const i = { width: Math.max(1, F.clientWidth), height: Math.max(1, F.clientHeight) };
    i.width === I.width && i.height === I.height || (I = i, de && (x = Ze(Ge, I), o.view = x), Ae || $e());
  }, Ye = new ResizeObserver(() => Re());
  Ye.observe(F), Ye.observe(e), me.push(() => Ye.disconnect()), y(l.window, "beforeprint", () => {
    Ae = x;
    const [i, s, d, f] = Ge;
    O.setAttribute("viewBox", `${i} ${s} ${d} ${f}`);
  }), y(l.window, "afterprint", () => {
    Ae && (x = Ae), Ae = null, $e();
  }), Et(), I = { width: Math.max(1, F.clientWidth), height: Math.max(1, F.clientHeight) };
  const Nt = a.keepView === !0 ? o.view : null;
  de = Nt === null || o.fitted, x = de ? Ze(Ge, I) : Nt, o.view = x, o.fitted = de, $e(), Se();
  const kt = (i) => {
    const s = Ee(g, i), d = s < 0 ? s : Fe(g, s, w);
    d >= 0 && ae(d, !1, !1, !0);
  }, Yt = _ ? l.window.location.hash : "";
  if (a.follow && _ && _.read(Yt) !== null) Ft();
  else if (a.select !== null) {
    const i = g.findIndex((d) => d.id === a.select), s = i < 0 ? i : Fe(g, i, w);
    s >= 0 && ae(s, !1, !1, a.keepView === !0);
  } else if (a.follow && h.selected !== null) kt(h.selected);
  else if (!a.follow) {
    se.textContent = "";
    const i = l.window.location;
    _ && i.hash.startsWith(`#${v}.`) && l.window.history.replaceState(null, "", `${i.pathname}${i.search}`);
  }
  return a.focus === "picker" ? Y?.focus() : a.focus === "tree" && W >= 0 && Q[W].focus({ preventScroll: !0 }), {
    teardown: () => {
      for (const i of me.splice(0)) i();
      e.replaceChildren();
    },
    select: kt,
    clear: () => {
      o.selected = null, Q.forEach((i) => i.setAttribute("aria-selected", "false")), we(Me, null, 3), At(null), be(!1);
    }
  };
}
function ui(e, t, n) {
  const [r, a] = t.map((p) => Number.isFinite(p) ? p : 0), o = e.createElementNS(U, "g");
  o.setAttribute("class", `afv-problem-mark afv-${n}`);
  const l = (p, h) => {
    const c = e.createElementNS(U, p);
    for (const [u, v] of Object.entries(h)) c.setAttribute(u, String(v));
    o.append(c);
  };
  return n === "error" ? (l("circle", { class: "afv-mark-ground", cx: r, cy: a, r: 8 }), l("path", { class: "afv-mark-glyph", d: `M${r - 3.2} ${a - 3.2}L${r + 3.2} ${a + 3.2}M${r + 3.2} ${a - 3.2}L${r - 3.2} ${a + 3.2}` })) : (l("path", { class: "afv-mark-ground", d: `M${r} ${a - 8}L${r + 8.5} ${a + 7}L${r - 8.5} ${a + 7}Z` }), l("path", { class: "afv-mark-glyph", d: `M${r} ${a - 3}L${r} ${a + 1.5}M${r} ${a + 4.2}L${r} ${a + 4.3}` })), o;
}
function fi(e, t, n, r) {
  const a = m(e, "section", "afv-problems"), o = m(e, "ul", "afv-issue-list");
  for (const l of r) {
    const p = m(e, "li", `afv-problem afv-${l.severity}`), h = $n(
      {
        code: l.code,
        arguments: l.arguments,
        elements: l.elements.map((c) => ({ id: String(c.id), identifier: c.identifier ?? null, kind: c.kind ?? null }))
      },
      n
    );
    p.append(
      m(e, "span", "afv-severity", l.severity === "error" ? t.error : t.warning),
      m(e, "span", "afv-issue-text afv-reader-text", h),
      m(e, "span", "afv-issue-meta afv-literal", [l.code, l.requirement].filter(Boolean).join(" · "))
    ), o.append(p);
  }
  return a.append(m(e, "h3", "afv-section-title", t.problems), o), a;
}
function hi(e, t, n) {
  const r = m(e, "section", "afv-findings"), a = m(e, "ul", "afv-issue-list");
  for (const o of n) {
    const l = m(e, "li", "afv-finding"), p = m(e, "p", "afv-finding-head", J(t.finding, { id: o.id }));
    o.stale === !0 && p.append(" ", m(e, "span", "afv-finding-stale", `(${t.stale})`));
    const h = m(e, "ul", "afv-guidelines");
    for (const c of o.guidelines) {
      if (typeof c?.id != "string") continue;
      const u = m(e, "li", "");
      u.append(m(e, "span", "afv-literal", c.id)), typeof c.title == "string" && c.title !== "" && u.append(" ", m(e, "span", "afv-reader-text", c.title)), h.append(u);
    }
    if (l.append(p, h, m(e, "p", "afv-issue-text afv-reader-text", o.problem)), typeof o.repair == "string" && o.repair !== "") {
      const c = m(e, "dl", "afv-finding-repair");
      c.append(m(e, "dt", "", t.repair), m(e, "dd", "afv-reader-text", o.repair)), l.append(c);
    }
    a.append(l);
  }
  return r.append(m(e, "h3", "afv-section-title", t.findings), a), r;
}
const Lt = "af-diagram", mi = ["src", "view", "show", "highlight", "selected", "outline", "theme", "lang"], pi = "af-diagram-1.css";
function gi(e) {
  return typeof e == "string" && e.length < 300 && /\.woff2$/i.test(e) && !/[/\\]/.test(e) && !e.startsWith(".");
}
function Ai(e, t) {
  return Array.isArray(e.fonts) ? e.fonts.filter((n) => n && ["sans", "sansJp", "mono"].includes(n.family) && (n.weight === 400 || n.weight === 600) && gi(n.file)).map((n) => ({ ...n, url: new URL(encodeURIComponent(n.file), t).href })) : [];
}
function wi(e) {
  const t = (n) => `'${n}'`;
  return {
    sans: [t(e.sans), t(e.sansJp), "system-ui", "sans-serif"].join(","),
    mono: [t(e.mono), t(e.sans), t(e.sansJp), "ui-monospace", "monospace"].join(",")
  };
}
function Si(e) {
  const t = (e ?? "").trim().toLowerCase();
  return t === "below" || t === "none" ? t : "beside";
}
function bi(e) {
  return e === "light" || e === "dark" ? e : null;
}
let Qe = null;
const et = /* @__PURE__ */ new Map(), Dt = /* @__PURE__ */ new Map();
let Ot = 0, je = 0;
function yi() {
  return Qe ??= fetch(new URL(pi, import.meta.url)).then((e) => {
    if (!e.ok) throw new Error(String(e.status));
    return e.text();
  }).then((e) => {
    const t = new CSSStyleSheet();
    return t.replaceSync(e), t;
  }).catch((e) => {
    throw Qe = null, e;
  }), Qe;
}
function vi(e) {
  let t = et.get(e);
  return t || (t = fetch(e, { credentials: "same-origin" }).then((n) => n.ok ? n.text() : Promise.reject(new Error(String(n.status)))).then((n) => Qt(n)), t.catch(() => et.delete(e)), et.set(e, t)), t;
}
function Fi(e, t) {
  const n = Ai(t, import.meta.url), r = n.map((o) => `${o.family} ${o.weight} ${o.url}`).join(`
`);
  let a = Dt.get(r);
  if (!a) {
    je += 1;
    const o = { sans: `af-diagram-${je}-sans`, sansJp: `af-diagram-${je}-sans-jp`, mono: `af-diagram-${je}-mono` }, l = n.map((p) => {
      const h = new FontFace(o[p.family], `url("${p.url}") format("woff2")`, { weight: String(p.weight), style: "normal" });
      return e.fonts.add(h), h.load().catch(() => null);
    });
    a = Promise.all(l).then(() => {
      const { sans: p, mono: h } = wi(o), c = new CSSStyleSheet();
      return c.replaceSync(`:host{--afv-sans:${p};--afv-mono:${h}}`), c;
    }), Dt.set(r, a);
  }
  return a;
}
class Ei extends HTMLElement {
  // The id too, which names the element in links (DX21).
  static observedAttributes = [...mi, "id"];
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
    super(), this.#i = this.attachShadow({ mode: "open" }), Ot += 1, this.#l = `af-diagram-${Ot}-`, this.#t = this.ownerDocument.createElement("div"), this.#t.className = "af-viewer", this.#i.append(this.#t);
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
  attributeChangedCallback(t, n, r) {
    n === r || !this.isConnected || (t === "src" ? this.#d() : t === "theme" ? this.#s() : t === "selected" ? this.#r || this.#e?.update({ selected: r }) : this.#e?.update(this.#c()));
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
      show: this.hasAttribute("show") ? Mt(this.getAttribute("show")) : null,
      highlight: Mt(this.getAttribute("highlight")),
      selected: this.getAttribute("selected"),
      outline: Si(this.getAttribute("outline")),
      narrowAt: 760,
      headings: !1,
      wheelPans: !1,
      onSelect: (t) => this.#u(t)
    };
  }
  /** The reader chose a node: written to `selected`, and told to the page. */
  #u({ node: t, name: n, view: r }) {
    this.#r = !0;
    try {
      this.setAttribute("selected", n);
    } finally {
      this.#r = !1;
    }
    const a = { id: t.id, identifier: t.identifier, name: t.name ?? null, kind: t.kind, selected: n, view: r.module?.id ?? null };
    t.sacm && (a.sacm = { ...t.sacm }), this.dispatchEvent(new CustomEvent("af-select", { detail: a, bubbles: !0, composed: !0 }));
  }
  /** The page as the viewer holds it: the element's shadow root, and light and dark as its `theme` chooses. */
  #f() {
    const t = this.ownerDocument, n = {
      isDark: () => {
        const r = bi(this.getAttribute("theme"));
        return r === null ? this.#n?.matches ?? !1 : r === "dark";
      },
      toggle: () => this.setAttribute("theme", n.isDark() ? "light" : "dark"),
      watch: (r) => (this.#o.add(r), () => this.#o.delete(r))
    };
    return { window: t.defaultView ?? window, document: t, root: this.#i, theme: n };
  }
  async #d() {
    const t = ++this.#a;
    this.#e?.destroy(), this.#e = null;
    const n = () => this.getAttribute("lang") ?? (this.ownerDocument.documentElement.lang || "en"), r = this.getAttribute("src");
    if (r === null || r.trim() === "") {
      this.#t.replaceChildren();
      return;
    }
    const a = this.ownerDocument;
    try {
      const o = new URL(r, a.baseURI).href, [l, p] = await Promise.all([yi(), vi(o)]);
      if (t !== this.#a) return;
      if (this.#i.adoptedStyleSheets = [l], en(p)) {
        ot(this.#t, p, n());
        return;
      }
      const h = await Fi(a, p);
      if (t !== this.#a) return;
      this.#i.adoptedStyleSheets = [l, h], this.#e = ci(this.#t, p, this.#f(), this.#c());
    } catch {
      if (t !== this.#a) return;
      ot(this.#t, { refused: "load" }, n());
    }
  }
}
function Ni(e = customElements) {
  return e.get(Lt) ? !1 : (e.define(Lt, Ei), !0);
}
Ni();
export {
  mi as ATTRIBUTES,
  Ei as AfDiagram,
  Lt as TAG,
  bi as chosenTheme,
  Ni as define,
  Ai as fontsOf,
  gi as isFontFile,
  Si as outlinePlace,
  wi as stacks
};