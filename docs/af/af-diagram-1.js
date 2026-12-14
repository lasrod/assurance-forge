const cn = "af-diagram";
function ot(e) {
  return e.module ? `[${e.module}]${e.identifier}` : e.identifier;
}
const q = (e) => typeof e == "object" && e !== null && !Array.isArray(e);
function dn(e) {
  let t;
  try {
    t = JSON.parse(e);
  } catch {
    return { refused: "format" };
  }
  return !q(t) || t.format !== cn ? { refused: "format" } : typeof t.version != "number" ? { refused: "format" } : t.version !== 1 ? { refused: "version", version: t.version } : !q(t.drawing) || !Array.isArray(t.nodes) || !Array.isArray(t.outline) ? { refused: "format" } : t;
}
function un(e) {
  return "refused" in e;
}
function fn(e) {
  return q(e) && q(e.drawing) && Array.isArray(e.nodes) && Array.isArray(e.outline) && typeof e.title == "string";
}
function hn(e) {
  const t = Array.isArray(e.modules) ? e.modules.filter(fn) : [];
  return [{ title: e.title, titleParts: e.titleParts, module: e.module, architecture: e.architecture, drawing: e.drawing, nodes: e.nodes, outline: e.outline, edges: e.edges }, ...t];
}
function mn(e) {
  return Array.isArray(e.glossary) ? e.glossary.filter((t) => q(t) && typeof t.value == "string") : [];
}
const pn = /* @__PURE__ */ new Set(["goal", "strategy", "solution", "context", "assumption", "justification", "moduleReference", "contractReference", "choice", "neutral", "module", "contract"]);
function gn(e) {
  if (!q(e) || typeof e.name != "string" || !q(e.value)) return null;
  const { type: t, value: n } = e.value;
  return t === "text" && typeof n == "string" ? { name: e.name, value: { type: t, value: n } } : t === "count" && typeof n == "number" && Number.isFinite(n) ? { name: e.name, value: { type: t, value: n } } : null;
}
function An(e) {
  return !q(e) || typeof e.id != "string" ? null : {
    id: e.id,
    ...typeof e.identifier == "string" ? { identifier: e.identifier } : {},
    ...typeof e.kind == "string" && pn.has(e.kind) ? { kind: e.kind } : {}
  };
}
function wn(e) {
  return Array.isArray(e.problems) ? e.problems.map((t) => !q(t) || typeof t.code != "string" || t.severity !== "error" && t.severity !== "warning" || !Array.isArray(t.arguments) || !Array.isArray(t.elements) ? null : {
    code: t.code,
    severity: t.severity,
    ...typeof t.requirement == "string" ? { requirement: t.requirement } : {},
    arguments: t.arguments.map(gn).filter((n) => n !== null),
    elements: t.elements.map(An).filter((n) => n !== null)
  }) : [];
}
function Sn(e) {
  return Array.isArray(e.findings) ? e.findings.map(
    (t) => q(t) && typeof t.id == "string" && typeof t.problem == "string" && Array.isArray(t.guidelines) ? t : null
  ) : [];
}
function bn(e, t, n) {
  const a = (c, f) => Array.isArray(c) ? c.map((m) => Number.isInteger(m) ? f[m] : null).filter((m) => m != null) : [], r = { problems: a(e.problems, t), findings: a(e.findings, n) }, s = r.problems.some((c) => c.severity === "error") ? "error" : r.problems.length > 0 || r.findings.length > 0 ? "warning" : null;
  return { ...r, worst: s };
}
function Lt(e) {
  return e.name?.trim() || e.value;
}
function Wt(e) {
  return e.name?.trim() ? e.nameLanguage : null;
}
function U(e, t) {
  return (t === null || typeof t == "string") && e.setAttribute("lang", (t ?? "").replace(/_/g, "-")), e;
}
function Rt({ title: e, titleParts: t }) {
  return Array.isArray(t) && t.every((a) => q(a) && typeof a.text == "string") && t.map((a) => a.text).join("") === e ? t : [{ text: typeof e == "string" ? e : "" }];
}
function yn(e, t = []) {
  const n = t.filter((s) => Number.isInteger(s.start) && Number.isInteger(s.end) && s.start >= 0 && s.end > s.start && s.end <= e.length).sort((s, c) => s.start - c.start), a = [];
  let r = 0;
  for (const s of n)
    s.start < r || (s.start > r && a.push(e.slice(r, s.start)), a.push({ use: s, text: e.slice(s.start, s.end) }), r = s.end);
  return r < e.length && a.push(e.slice(r)), a;
}
function vn(e) {
  const t = /* @__PURE__ */ new Set(), n = [];
  for (const a of e)
    for (const r of a.nodes)
      t.has(r.id) || (t.add(r.id), n.push(r));
  return n;
}
function st(e, t) {
  if (t === "") return -1;
  const n = e.map((r, s) => ({ node: r, index: s })).filter(({ node: r, index: s }) => r.identifier.trim() === t && e.findIndex((c) => c.id === r.id) === s);
  if (n.length === 1) return n[0].index;
  const a = n.filter(({ node: r }) => !r.away);
  return a.length === 1 ? a[0].index : -1;
}
function Fn(e, t) {
  const n = t[0]?.nodes ?? [], a = t.length > 1 ? vn(t) : n, r = (c) => {
    const f = c.startsWith("#") ? c.slice(1) : c, m = `${e}.`;
    if (!f.startsWith(m)) return null;
    let l;
    try {
      l = decodeURIComponent(f.slice(m.length));
    } catch {
      return { missing: f.slice(m.length) };
    }
    const u = st(a, l);
    if (u >= 0) return a[u].id;
    const G = st(n, l);
    return G >= 0 ? n[G].id : a.find((S) => S.id === l)?.id ?? { missing: l };
  };
  return { read: r, write: (c) => {
    const f = a.find((m) => m.id === c);
    if (!f) return null;
    for (const m of [f.identifier.trim(), c]) {
      if (m === "") continue;
      const l = `#${e}.${encodeURIComponent(m)}`;
      if (r(l) === c) return l;
    }
    return null;
  } };
}
function xe(e, t) {
  const n = t.trim();
  if (n === "") return -1;
  const a = st(e, n);
  if (a >= 0) return a;
  const r = e.findIndex((s) => s.module !== void 0 && ot(s) === n);
  return r >= 0 ? r : e.findIndex((s) => s.id === n);
}
function En(e, t) {
  const n = e[t], a = n.identifier.trim();
  return a !== "" && e[xe(e, a)]?.id === n.id ? a : n.id;
}
function Tt(e) {
  return (e ?? "").split(/[\s,]+/).filter(Boolean);
}
function ze(e, t) {
  const n = e[t]?.id;
  return e.flatMap((a, r) => a.id === n ? [r] : []);
}
function Ge(e, t, n) {
  return ze(e, t).find((a) => n[a]) ?? t;
}
function Nn(e, t) {
  if (t === null) return e.map(() => !0);
  const n = e.map(() => !1);
  for (const s of t) {
    const c = xe(e, s);
    if (!(c < 0))
      for (const f of ze(e, c)) n[f] = !0;
  }
  const a = new Set(e.filter((s, c) => n[c] && s.copyUnder === void 0).map((s) => s.id)), r = e.map((s, c) => n[c] && (s.copyUnder === void 0 || a.has(s.copyUnder)));
  return e.forEach((s, c) => {
    if (!n[c] || s.copyUnder === void 0) return;
    const f = ze(e, c);
    f.some((m) => r[m]) || (r[f[0]] = !0);
  }), r;
}
function kn(e, t, n, a) {
  if (!Array.isArray(e) || e.length !== t) return Array.from({ length: t }, () => !0);
  const r = /* @__PURE__ */ new Map(), s = /* @__PURE__ */ new Map();
  n.forEach((l, u) => {
    l.copyUnder === void 0 ? r.set(l.id, a[u]) : s.set(l.id, (s.get(l.id) ?? /* @__PURE__ */ new Map()).set(l.copyUnder, a[u]));
  });
  const c = (l, u) => s.get(l)?.get(u) ?? r.get(l), f = e.map((l) => !l.toRelationship && r.get(l.from) === !0 && c(l.to, l.from) === !0), m = /* @__PURE__ */ new Map();
  e.forEach((l, u) => {
    m.has(l.relationship) || m.set(l.relationship, u);
  });
  for (let l = !0; l; )
    l = !1, e.forEach((u, G) => {
      if (f[G] || !u.toRelationship) return;
      const S = m.get(u.to);
      r.get(u.from) === !0 && S !== void 0 && f[S] && (f[G] = !0, l = !0);
    });
  return f;
}
function Gn(e, t, n = []) {
  if (t.every(Boolean)) return [...e];
  const a = [], r = [];
  for (const s of e) {
    const c = s.node < n.length ? Ge(n, s.node, t) : s.node;
    if (t[c]) {
      for (; r.length > 0 && r[r.length - 1] >= s.level; ) r.pop();
      a.push({ ...s, node: c, level: r.length + 1 }), r.push(s.level);
    }
  }
  return a;
}
function xn(e) {
  return e.join(", ");
}
const Dt = 160, In = 120, Ot = typeof Intl.Segmenter == "function" ? new Intl.Segmenter(void 0, { granularity: "sentence" }) : null, Pt = typeof Intl.Segmenter == "function" ? new Intl.Segmenter(void 0, { granularity: "grapheme" }) : null;
function Cn(e) {
  return e.split(/\r\n|[\r\n\u2028\u2029\u0085]/).find((t) => t.trim() !== "")?.trim() ?? "";
}
const Mn = /(?:(?:^|[\s(])(?:[Ee]\.[Gg]|[Ii]\.[Ee]|[Cc]f|[Vv]iz|[Vv]s|Mr|Mrs|Ms|Dr|Rev)|^(?:[0-9]+|[A-Za-z]))\.$/;
function $n(e) {
  const t = Cn(e);
  if (Ot === null) return t;
  let n = "";
  for (const { segment: a } of Ot.segment(t))
    if (n += a, !Mn.test(n.trimEnd())) break;
  return n.trim();
}
function Vn(e) {
  return Pt === null ? [...e] : Array.from(Pt.segment(e), (t) => t.segment);
}
function Ln(e) {
  const t = $n(e), n = Vn(t);
  if (n.length <= Dt) return t;
  const a = n.slice(0, Dt - 1);
  let r = -1;
  for (let s = a.length - 1; s >= In; s -= 1)
    if (/^\s$/u.test(a[s])) {
      r = s;
      break;
    }
  return `${(r >= 0 ? a.slice(0, r) : a).join("").trimEnd()}…`;
}
const Wn = 57344, qe = 57345, Rn = 57355, [Jt, Tn, Dn, Xt] = [Wn, qe, qe + 9, Rn].map((e) => String.fromCharCode(e)), On = new RegExp(`${Jt}([${Tn}-${Dn}]+)${Xt}`);
function Kt(e) {
  return Jt + String(e).replace(/\d/g, (t) => String.fromCharCode(qe + Number(t))) + Xt;
}
function Pn(e) {
  return e.split(On).map((t, n) => n % 2 === 0 ? t : Number([...t].map((a) => a.charCodeAt(0) - qe).join("")));
}
function Yt(e, t) {
  return Pn(e).map((n) => typeof n == "string" ? n : t[n]?.text ?? Kt(n)).join("");
}
const jn = {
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
  "check-evidence-citation-precision": "{a} cites a whole artifact with no section, table, figure, test identifier or fragment, or source, test or data file path: a candidate for EV.4.",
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
}, Bn = {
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
  "check-evidence-trace": "{a} の配下に証拠がなく、未展開の印も契約による支持予定の印もありません（EV.1 の候補）。",
  "check-evidence-citation-precision": "{a} は節・表・図・試験 ID・フラグメントも、ソース・試験・データファイルのパスも示さずに成果物全体を引用しています（EV.4 の候補）。",
  "check-evidence-control-attributes": "{a} は所有者・版・状態・日付・場所のいずれも示していません（EV.7 の候補）。",
  "check-evidence-state-fixed": "{a} は版を固定せずに、変わりうる内容を引用しています（EV.8 の候補）。",
  "check-evidence-state-fixed-branch": "{a} はブランチ「{branch}」上の場所を引用しており、その内容は固定されていません（EV.8 の候補）。タグかコミットに固定してください。",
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
}, Hn = {
  en: "libSACM reported a finding about the file.",
  ja: "libSACM がファイルについて指摘しました。"
}, lt = {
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
}, ct = { en: ", ", ja: "、" }, Un = { en: "with no name", ja: "（名前なし）" }, zn = {
  en: { identifier: "ID", name: "name", statement: "description" },
  ja: { identifier: "ID", name: "名前", statement: "説明" }
}, qn = {
  en: { identifier: "identifier", version: "version", intent: "intent", applicability: "applicability", consequences: "consequences" },
  ja: { identifier: "識別子", version: "バージョン", intent: "意図", applicability: "適用可能性", consequences: "結果" }
};
function _n(e, t) {
  return e.split(" ").filter(Boolean).map((n) => zn[t][n] ?? n).join(ct[t]);
}
const Jn = /* @__PURE__ */ new Set(["error", "message", "reason", "detail", "label"]);
function Pe(e, t) {
  return e.identifier === null ? e.id : e.kind ? `${lt[t][e.kind]} ${e.identifier}` : e.identifier;
}
function Xn(e, t) {
  const { text: n, quoted: a } = Kn(e, t);
  return Yt(n, a);
}
function Kn(e, t) {
  const n = t === "ja" ? Bn : jn, [a, r, s] = e.elements, c = [], f = (S) => e.arguments.find((v) => v.name === S)?.value.value, m = (S) => {
    const v = e.arguments.find((A) => A.name === S), g = String(v?.value.value ?? "");
    return v?.language === void 0 || g === "" ? g : (c.push({ text: g, language: v.language }), Kt(c.length - 1));
  }, l = f("end"), u = Yn(e, l !== void 0), G = n[u];
  if (G !== void 0) {
    const S = {
      a: a ? Pe(a, t) : "",
      b: r ? Pe(r, t) : "",
      // The lower end of a line part of its own confidence argument (AF-GSN-035).
      c: s ? Pe(s, t) : "",
      kindA: lt[t][a?.kind ?? "neutral"],
      kindB: lt[t][r?.kind ?? "neutral"],
      all: e.elements.map((g) => Pe(g, t)).join(ct[t]),
      identifier: a?.identifier ?? a?.id ?? "",
      end: l === void 0 ? "" : String(l),
      text: m("text"),
      name: m("name"),
      count: String(e.elements.length),
      // What libSACM's validation lists at most, in bytes, as MiB (SACM-SEC-004).
      limit: `${Math.round(Number(f("max") ?? 0) / 1048576)} MiB`,
      // A review finding (FI10): its id, and its problem's first line, which
      // the core gives, said as its summary, as the Review tab's row says it (#1031).
      finding: String(f("finding") ?? ""),
      problem: Ln(String(f("problem") ?? "")),
      // The agent that filed it, if one did (FI5).
      // One with no name, which the core stamps blank (#965), as one.
      client: String(f("client") ?? "").trim() === "" ? Un[t] : String(f("client")),
      // An away element's own texts that differ (AF-GSN-015).
      differs: _n(String(f("differs") ?? ""), t),
      // The module that does not publish what an away element cites (AF-GSN-016).
      module: String(f("module") ?? ""),
      // The contract module whose top away goal cites a supported goal (AF-GSN-026).
      contract: String(f("contract") ?? ""),
      // A pattern's token, and the tokens a concrete node uses (AF-GSN-027 to 029).
      token: String(f("token") ?? ""),
      // The branch a location of a piece of evidence is on (EV.8, #998).
      branch: String(f("branch") ?? ""),
      tokens: String(f("tokens") ?? "").split(" {").map((g, A) => A === 0 ? g : `{${g}`).join(ct[t]),
      // What the pattern lacks (AF-GSN-031, AF-GSN-032).
      topic: qn[t][String(f("topic") ?? "")] ?? String(f("topic") ?? "")
    }, v = G.replace(/\{(\w+)\}/g, (g, A) => S[A] ?? `{${A}}`);
    return e.code.startsWith("SACM-") && e.code !== "SACM-SEC-004" ? { text: jt(Yt(v, c), e), quoted: [] } : { text: v, quoted: c };
  }
  return { text: jt(Hn[t], e), quoted: [] };
}
function Yn(e, t) {
  const n = e.elements.length > 1;
  return (e.code === "AF-GSN-001" || e.code === "AF-GSN-025") && !n ? `${e.code}-self` : e.code === "AF-GSN-007" && n ? "AF-GSN-007-many" : e.code === "AF-GSN-027" && n ? "AF-GSN-027-many" : e.code === "AF-GSN-033" && e.arguments.some((a) => a.name === "tokens" && String(a.value.value).includes(" {")) ? "AF-GSN-033-many" : e.code === "AF-GSN-030" ? e.elements.length === 0 ? "AF-GSN-030-none" : n ? "AF-GSN-030-many" : e.code : e.code === "AF-GSN-034" && e.arguments.some((a) => a.name === "line") ? n ? "AF-GSN-034-line" : "AF-GSN-034-challenge" : e.code === "AF-VIEW-009" && t ? "AF-VIEW-009-end" : e.code === "AF-REG-003" && !e.arguments.some((a) => a.name === "name") ? "AF-REG-003-id" : e.code === "check-evidence-state-fixed" && e.arguments.some((a) => a.name === "branch") ? "check-evidence-state-fixed-branch" : (e.code === "AF-REVIEW-101" || e.code === "AF-REVIEW-102") && e.arguments.some((a) => a.name === "client") ? `${e.code}-agent` : e.code;
}
function jt(e, t) {
  const n = t.arguments.filter((a) => !Jn.has(a.name)).filter((a) => a.value.type === "count" || a.value.value.length <= 80).map((a) => `${a.name}: ${String(a.value.value)}`);
  return n.length > 0 ? `${e} (${xn(n)})` : e;
}
const Zn = "http://www.w3.org/2000/svg", Qn = "http://www.w3.org/XML/1998/namespace", ei = /* @__PURE__ */ new Set(["svg", "g", "title", "desc", "rect", "circle", "ellipse", "line", "polyline", "polygon", "path", "text", "tspan"]);
function ti(e) {
  const t = e.toLowerCase();
  return t.startsWith("on") || t === "style" || t === "href" || t === "xmlns" ? !1 : t.includes(":") ? t === "xml:lang" || t === "xml:space" : /^[a-z][a-z0-9-]*$/.test(t);
}
function ni(e) {
  return ei.has(e);
}
const ii = /* @__PURE__ */ new Set(["aria-labelledby", "aria-describedby"]);
function Zt(e, t, n) {
  if (!ni(t.name)) return null;
  const a = e.createElementNS(Zn, t.name);
  for (const [r, s] of Object.entries(t.attributes))
    ti(r) && (r === "id" ? a.setAttribute("id", n + s) : ii.has(r) ? a.setAttribute(r, s.split(/\s+/).filter(Boolean).map((c) => n + c).join(" ")) : r.startsWith("xml:") ? a.setAttributeNS(Qn, r, s) : a.setAttribute(r, s));
  for (const r of t.children)
    if (typeof r == "string") a.append(e.createTextNode(r));
    else {
      const s = Zt(e, r, n);
      s && a.append(s);
    }
  return a;
}
const ai = /* @__PURE__ */ new Set(["https:", "http:", "mailto:"]);
function ri(e) {
  if (e === "" || /[\u0000-\u0020\u007f-\u009f\u00a0\u1680\u2000-\u200f\u2028-\u202f\u205f-\u206f\u3000\ufeff\\]/.test(e)) return null;
  let t;
  try {
    t = new URL(e);
  } catch {
    return null;
  }
  return !ai.has(t.protocol) || !e.startsWith(t.protocol) ? null : t.protocol === "mailto:" ? t.pathname !== "" ? t.href : null : !e.startsWith(`${t.protocol}//`) || t.hostname === "" || t.username !== "" || t.password !== "" ? null : t.href;
}
function oi(e, t) {
  const n = ri(t);
  if (n === null) {
    const r = e.createElement("span");
    return r.className = "afv-location afv-reader-text", r.textContent = t, r;
  }
  const a = e.createElement("a");
  return a.className = "afv-location afv-reader-text", a.href = n, a.rel = "noopener noreferrer", n.startsWith("mailto:") || (a.target = "_blank"), a.textContent = t, a;
}
function pe(e, t) {
  return !e[t].reference && t + 1 < e.length && e[t + 1].level > e[t].level;
}
function _e(e, t) {
  for (let n = t - 1; n >= 0; n--) if (e[n].level < e[t].level) return n;
  return null;
}
function ft(e, t) {
  const n = [];
  let a = 1 / 0;
  return e.forEach((r, s) => {
    r.level > a || (a = 1 / 0, n.push(s), t.has(s) && pe(e, s) && (a = r.level));
  }), n;
}
function Qt(e, t, n) {
  let a = null;
  for (let r = _e(e, n); r !== null; r = _e(e, r))
    t.has(r) && (a ??= new Set(t), a.delete(r));
  return a ?? t;
}
function si(e, t) {
  const n = _e(e, t), a = e[t].level;
  let r = 0, s = 0;
  for (let c = n === null ? 0 : n + 1; c < e.length && !(n !== null && e[c].level <= e[n].level); c++)
    e[c].level === a && (s += 1, c <= t && (r += 1));
  return { position: r, size: s };
}
function li(e) {
  return ["ArrowDown", "ArrowUp", "ArrowRight", "ArrowLeft", "Home", "End"].includes(e);
}
function ci(e, t, n, a) {
  const r = Qt(e, t, n), s = ft(e, r), c = s.indexOf(n);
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
      if (!pe(e, n)) return { at: n, folded: r };
      if (r.has(n)) {
        const f = new Set(r);
        return f.delete(n), { at: n, folded: f };
      }
      return { at: n + 1, folded: r };
    }
    case "ArrowLeft":
      return pe(e, n) && !r.has(n) ? { at: n, folded: new Set(r).add(n) } : { at: _e(e, n) ?? n, folded: r };
  }
}
function di(e, t, n) {
  const a = e.findIndex((r) => r.node === n && !r.reference);
  return a < 0 ? null : { row: a, folded: Qt(e, t, a) };
}
function ui(e, t, n, a) {
  if (!pe(e, n)) return { at: a, folded: t };
  const r = new Set(t);
  return r.has(n) ? r.delete(n) : r.add(n), { at: a >= 0 && !ft(e, r).includes(a) ? n : a, folded: r };
}
const fi = 0.05, hi = 4, je = 1.25, Be = 0.2;
function it(e, t, n = 16) {
  const [a, r, s, c] = e, f = { width: Math.max(1, t.width - 2 * n), height: Math.max(1, t.height - 2 * n) }, m = Math.min(f.width / Math.max(1, s), f.height / Math.max(1, c), 1);
  return {
    x: a + s / 2 - t.width / 2 / m,
    y: r + c / 2 - t.height / 2 / m,
    scale: m
  };
}
function ke(e, t, n) {
  const a = Math.min(hi, Math.max(Math.min(fi, e.scale), e.scale * t)), r = e.x + n.x / e.scale, s = e.y + n.y / e.scale;
  return { x: r - n.x / a, y: s - n.y / a, scale: a };
}
function He(e, t, n) {
  return { ...e, x: e.x - t / e.scale, y: e.y - n / e.scale };
}
function Bt(e, t, n, a = 24) {
  const [r, s, c, f] = t, m = a / e.scale, l = n.width / e.scale, u = n.height / e.scale, G = (S, v, g, A) => v + 2 * m > A ? S + v / 2 - A / 2 : S - m < g ? S - m : S + v + m > g + A ? S + v + m - A : g;
  return { ...e, x: G(r, c, e.x, l), y: G(s, f, e.y, u) };
}
const mi = (e) => Math.round(e * 100) / 100;
function pi(e, t) {
  return [e.x, e.y, t.width / e.scale, t.height / e.scale].map(mi).join(" ");
}
const gi = {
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
  refusedLoad: "The diagram could not be loaded."
}, en = {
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
  refusedLoad: "ダイアグラムを読み込めませんでした。"
};
function tn(e) {
  return ht(e) === "ja" ? en : gi;
}
function ht(e) {
  return e.toLowerCase().split("-")[0] === "ja" ? "ja" : "en";
}
function ae(e, t) {
  return e.replace(/\{(\w+)\}/g, (n, a) => a in t ? String(t[a]) : n);
}
function dt(e, t) {
  const n = e[t.kind] ?? e.neutral;
  return t.away ? ae(e.away, { kind: e === en ? n : n.toLowerCase() }) : n;
}
function Ai(e, t, n = null) {
  const a = [
    t.defeated ? e.defeated : null,
    t.undeveloped ? e.undeveloped : null,
    t.supportedByContract ? e.supportedByContract : null,
    t.uninstantiated ? e.uninstantiated : null,
    n === "error" ? e.error : n === "warning" ? e.warning : null
  ].filter(Boolean), r = dt(e, t);
  return a.length > 0 ? `${r} (${a.join(e.listSeparator)})` : r;
}
function wi(e) {
  if (e.label !== void 0) return e.label;
  const n = (e.name && e.name.trim() !== "" && e.name.trim() !== e.identifier.trim() ? e.name : null) || e.statement || "";
  return n.trim() === e.identifier.trim() ? "" : n;
}
const z = "http://www.w3.org/2000/svg", Si = 4, bi = 300, yi = 300;
function p(e, t, n, a) {
  const r = e.createElement(t);
  return n && (r.className = n), a !== void 0 && (r.textContent = a), r;
}
function Y(e, t, n, a) {
  const r = p(e, "button", `afv-button ${a}`, n);
  return r.type = "button", r.setAttribute("aria-label", t), r.title = t, r;
}
function Ht(e, t, n, a, r) {
  return n.definition ? U(p(e, t, `${a}afv-reader-text`, n.definition), n.definitionLanguage) : p(e, t, `${a}afv-tip-none`, r.noDefinition);
}
function ut(e, t, n) {
  const a = tn(n);
  e.lang = ht(n);
  const r = t.refused === "version" ? ae(a.refusedVersion, { version: t.version }) : t.refused === "load" ? a.refusedLoad : a.refusedFormat;
  e.replaceChildren(p(e.ownerDocument, "p", "afv-refused", r));
}
function vi(e, t) {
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
function Fi(e, t) {
  return { window: e, document: t, root: t, theme: vi(e, t) };
}
function Ut(e, t) {
  if (t === null || t.trim() === "") return -1;
  const n = t.trim(), a = (s) => s.module !== void 0 && (s.module.identifier === n || s.module.id === n), r = e.findIndex((s) => a(s) && s.architecture !== !0);
  return r >= 0 ? r : e.findIndex(a);
}
function Ei(e, t, n = !1) {
  return e.findIndex((a) => a.module?.id === t && a.architecture === !0 === n);
}
function Ni(e, t) {
  const n = e.map((r, s) => ({ view: r, index: s })).filter(({ view: r }) => r.nodes.some((s) => s.id === t));
  return (n.find(({ view: r }) => r.module && r.nodes.some((s) => s.id === t && s.opens?.select !== t)) ?? n.find(({ view: r }) => r.module) ?? n[0])?.index ?? -1;
}
function ki(e, t, n) {
  const a = e.bottom + 6;
  if (a + t <= n - 8) return a;
  const r = e.top - t - 6;
  return r >= 8 ? r : Math.max(8, Math.min(a, n - 8 - t));
}
function Gi(e, t, n = Fi(window, document), a = {}) {
  const r = hn(t), s = a.elementId === void 0 ? e.id || "case" : a.elementId;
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
  const f = { navigatorHidden: null, glossaryHidden: !1, view: null, fitted: !0, selected: null };
  let m = { teardown: () => {
  }, select: () => {
  }, clear: () => {
  } }, l = 0, u = !1, G = null;
  const S = (A, E) => {
    if (u) {
      G = [A, E];
      return;
    }
    m.teardown(), A !== l && (f.view = null, f.selected = null), l = A, u = !0;
    try {
      m = xi(e, t, r, A, E, f, n, S, c);
    } finally {
      u = !1;
    }
    const T = G;
    G = null, T && S(...T);
  }, v = Ut(r, c.view);
  S(v >= 0 ? v : 0, { select: null, focus: null, follow: !0 });
  const g = (A, E) => Array.isArray(A) && Array.isArray(E) ? A.join(" ") === E.join(" ") : A === E;
  return {
    update(A) {
      const E = c;
      c = { ...c, ...A };
      const T = (B) => B in A && !g(E[B], c[B]);
      if (T("view")) {
        const B = Ut(r, c.view);
        S(B >= 0 ? B : 0, { select: null, focus: null, follow: !1 });
        return;
      }
      if (T("outline") && (f.navigatorHidden = null), ["language", "show", "highlight", "outline", "narrowAt", "headings", "wheelPans", "elementId", "prefix"].some(T) && S(l, { select: f.selected, focus: null, follow: !1, keepView: !0 }), "selected" in A)
        if (c.selected === null)
          f.selected !== null && m.clear();
        else {
          const { nodes: B } = r[l], se = xe(B, c.selected);
          se >= 0 && B[se].id !== f.selected && m.select(c.selected);
        }
    },
    destroy: () => m.teardown()
  };
}
function xi(e, t, n, a, r, s, c, f, m) {
  const { document: l } = c, u = tn(m.language ?? t.language), { elementId: G, prefix: S } = m, v = n[a], g = v.nodes, A = Nn(g, m.show), E = Gn(v.outline, A, g), T = mn(t), mt = wn(t), B = Sn(t), se = g.map((i) => bn(i, mt, B)), pt = ht(m.language ?? t.language);
  e.lang = pt;
  const J = G === null ? null : Fn(G, n), nn = (i) => J?.write(g[i].id) ?? null, gt = (i, o, d) => p(l, m.headings ? i === 1 ? "h1" : "h2" : "p", o, d), Je = (i, o = !1) => Ei(n, i, o), ge = [], y = (i, o, d, h) => {
    i.addEventListener(o, d, h), ge.push(() => i.removeEventListener(o, d, h));
  }, Ie = p(l, "header", "afv-bar");
  Ie.setAttribute("part", "toolbar");
  const Ae = gt(1, "afv-title", "");
  Ae.id = `${S}title`, Ae.append(...Rt(v).map((i) => i.language === void 0 ? i.text : U(p(l, "span", "", i.text), i.language)));
  const we = p(l, "div", "afv-tools");
  we.setAttribute("role", "group"), we.setAttribute("aria-label", u.toolbar);
  const le = Y(l, u.navigator, u.navigator, "afv-navigator-toggle"), At = Y(l, u.zoomOut, "−", "afv-zoom-out"), wt = Y(l, u.zoomIn, "+", "afv-zoom-in"), St = Y(l, u.fit, u.fit, "afv-fit"), bt = p(l, "output", "afv-zoom-level"), yt = [
    [u.panLeft, "←", "afv-pan-left", 1, 0],
    [u.panUp, "↑", "afv-pan-up", 0, 1],
    [u.panDown, "↓", "afv-pan-down", 0, -1],
    [u.panRight, "→", "afv-pan-right", -1, 0]
  ].map(([i, o, d, h, w]) => ({ made: Y(l, i, o, d), dx: h, dy: w })), Xe = Y(l, u.dark, u.dark, "afv-dark"), re = T.length > 0 ? Y(l, u.glossary, u.glossary, "afv-glossary-toggle") : null;
  we.append(le, ...re ? [re] : [], At, wt, St, bt, ...yt.map((i) => i.made), Xe);
  let Z = null;
  if (n.length > 1) {
    const i = p(l, "label", "afv-view");
    Z = p(l, "select", "afv-view-picker"), Z.id = `${S}view`, i.htmlFor = Z.id, i.append(p(l, "span", "afv-view-label", u.view), Z), n.forEach((o, d) => {
      const h = p(l, "option", "", o.title), [w, ...b] = Rt(o);
      b.length === 0 && U(h, w.language), h.value = String(d), h.selected = d === a, Z.append(h);
    }), Ie.append(Ae, i, we);
  } else Ie.append(Ae, we);
  const Se = p(l, "div", "afv-body"), C = p(l, "nav", "afv-navigator");
  C.id = `${S}navigator`, C.setAttribute("part", "outline");
  const Ce = gt(2, "afv-navigator-title", u.navigator);
  Ce.id = `${S}navigator-title`, C.setAttribute("aria-labelledby", Ce.id), le.setAttribute("aria-controls", C.id), le.setAttribute("aria-pressed", "true");
  const X = p(l, "ul", "afv-tree");
  X.setAttribute("role", "tree"), X.setAttribute("aria-labelledby", Ce.id), C.append(Ce, X);
  const F = p(l, "div", "afv-stage");
  F.setAttribute("part", "diagram"), F.tabIndex = 0, F.setAttribute("role", "region"), F.setAttribute("aria-label", u.drawing);
  const H = p(l, "aside", "afv-details");
  H.id = `${S}details`, H.setAttribute("part", "details"), H.setAttribute("aria-label", u.details), H.setAttribute("aria-live", "polite"), H.hidden = !0;
  const ce = p(l, "p", "afv-status");
  ce.setAttribute("role", "status");
  const Ke = p(l, "p", "afv-hidden-text", u.hint);
  Ke.id = `${S}hint`, X.setAttribute("aria-describedby", Ke.id);
  const Ye = p(l, "p", "afv-hidden-text", u.panHint);
  Ye.id = `${S}pan-hint`, F.setAttribute("aria-describedby", `${Ae.id} ${Ye.id}`);
  const M = T.length > 0 ? p(l, "section", "afv-glossary") : null;
  M?.setAttribute("part", "glossary");
  const $ = p(l, "div", "afv-tip");
  $.id = `${S}tip`, $.setAttribute("aria-live", "polite"), $.hidden = !0, Se.append(F, H, C, ...M ? [M] : []), Se.classList.toggle("afv-has-glossary", M !== null), e.replaceChildren(Ie, Se, ce, Ke, Ye, $);
  const P = Zt(l, v.drawing, S);
  if (!P)
    return ut(e, { refused: "format" }, m.language ?? t.language), { teardown: () => {
    }, select: () => {
    }, clear: () => {
    } };
  const Me = (v.drawing.attributes.viewBox ?? "0 0 1 1").split(/\s+/).map(Number);
  P.setAttribute("width", "100%"), P.setAttribute("height", "100%"), P.setAttribute("preserveAspectRatio", "xMinYMin meet"), F.append(P);
  const de = l.createElementNS(z, "g");
  de.setAttribute("class", "afv-marks"), de.setAttribute("aria-hidden", "true");
  const an = new Set(
    m.highlight.flatMap((i) => {
      const o = xe(g, i);
      return o < 0 ? [] : ze(g, o).filter((d) => A[d]);
    })
  );
  for (const i of an) {
    const o = l.createElementNS(z, "rect");
    o.setAttribute("class", "afv-highlight");
    const [d, h, w, b] = g[i].bounds;
    o.setAttribute("x", String(d - 6)), o.setAttribute("y", String(h - 6)), o.setAttribute("width", String(w + 12)), o.setAttribute("height", String(b + 12)), de.append(o);
  }
  const $e = l.createElementNS(z, "g");
  $e.setAttribute("class", "afv-problem-marks"), $e.setAttribute("aria-hidden", "true"), g.forEach((i, o) => {
    const { worst: d } = se[o];
    !d || !A[o] || !Array.isArray(i.mark) || $e.append(Ii(l, i.mark, d));
  }), P.append($e);
  const Ve = l.createElementNS(z, "g");
  Ve.setAttribute("aria-hidden", "true"), de.append(Ve);
  const Le = l.createElementNS(z, "rect");
  Le.setAttribute("class", "afv-selection afv-hide");
  const We = l.createElementNS(z, "rect");
  We.setAttribute("class", "afv-ring afv-hide"), de.append(Le, We), P.append(de);
  const ue = l.createElementNS(z, "g");
  ue.setAttribute("class", "afv-hits"), ue.setAttribute("aria-hidden", "true");
  const vt = (i, o, d) => {
    const h = l.createElementNS(z, "rect");
    h.setAttribute("class", `afv-hit ${o}`);
    const [w, b, k, W] = i;
    h.setAttribute("x", String(w)), h.setAttribute("y", String(b)), h.setAttribute("width", String(Math.max(0, k))), h.setAttribute("height", String(Math.max(0, W))), Object.assign(h.dataset, d), ue.append(h);
  };
  g.forEach((i, o) => {
    if (A[o]) {
      if (i.opens && Je(i.opens.package, i.opens.architecture) >= 0)
        for (const d of i.opens.areas ?? []) vt(d, "afv-hit-open", { open: String(o) });
      (i.terms ?? []).forEach((d, h) => {
        T[d.term] && vt(d.area, "afv-hit-term", { termOf: String(o), use: String(h) });
      });
    }
  }), P.append(ue);
  let x = { x: 0, y: 0, scale: 1 }, I = { width: 1, height: 1 }, fe = !0, V = E.length > 0 ? 0 : -1, Q = /* @__PURE__ */ new Set(), Ze = !1, be = null;
  const rn = g.map((i) => P.querySelector(`[id="${CSS.escape(S + i.element)}"]`));
  g.forEach((i, o) => {
    const d = rn[o];
    d && (d.dataset.node = String(o), A[o] || d.classList.add("afv-hide"));
  });
  const Qe = P.querySelector(".af-edges")?.children ?? null;
  if (Qe && !A.every(Boolean)) {
    const i = kn(v.edges, Qe.length, g, A);
    [...Qe].forEach((o, d) => {
      i[d] || o.classList.add("afv-hide");
    });
  }
  const ee = E.map((i, o) => {
    const d = g[i.node], h = p(l, "li", i.reference ? "afv-row afv-reference" : "afv-row");
    h.setAttribute("role", "treeitem"), h.tabIndex = -1, h.dataset.row = String(o), h.dataset.node = String(i.node);
    const w = si(E, o);
    h.setAttribute("aria-level", String(i.level)), h.setAttribute("aria-posinset", String(w.position)), h.setAttribute("aria-setsize", String(w.size)), h.setAttribute("aria-selected", "false"), h.style.setProperty("--afv-level", String(i.level));
    const b = p(l, "span", "afv-row-toggle");
    b.setAttribute("aria-hidden", "true");
    const k = wi(d), W = U(p(l, "span", "", k), d.labelLanguage), D = p(l, "span", "afv-row-label afv-case-text");
    if (k && (D.title = k), D.append(p(l, "span", "afv-hidden-text", `${Ai(u, d, se[i.node].worst)} `)), i.reference) {
      const K = p(l, "span", "", "↪ ");
      K.setAttribute("aria-hidden", "true"), D.append(K, W, p(l, "span", "afv-hidden-text", ` (${u.reference})`));
    } else D.append(W);
    return h.append(b, D, p(l, "span", "afv-row-meta af-mono", ot(d))), h;
  });
  X.append(...ee);
  const ye = (i, o, d) => {
    if (!o) {
      i.classList.add("afv-hide");
      return;
    }
    const [h, w, b, k] = o;
    i.setAttribute("x", String(h - d)), i.setAttribute("y", String(w - d)), i.setAttribute("width", String(b + 2 * d)), i.setAttribute("height", String(k + 2 * d)), i.classList.remove("afv-hide");
  }, Re = () => {
    P.setAttribute("viewBox", pi(x, I)), bt.textContent = ae(u.zoomLevel, { percent: Math.round(x.scale * 100) });
  }, j = (i, o = !1) => {
    x = i, fe = o, s.view = x, s.fitted = fe, Re();
  }, Te = (i) => g[i].bounds, Ft = (i) => {
    Ve.replaceChildren(), i !== null && g.forEach((o, d) => {
      if (d === i || o.id !== g[i].id || !A[d]) return;
      const h = l.createElementNS(z, "rect");
      h.setAttribute("class", "afv-selection"), ye(h, o.bounds, 3), Ve.append(h);
    });
  }, ve = () => {
    const i = new Set(ft(E, Q));
    ee.forEach((o, d) => {
      o.hidden = !i.has(d), pe(E, d) && o.setAttribute("aria-expanded", String(!Q.has(d))), o.tabIndex = d === V ? 0 : -1;
    }), ye(We, Ze && V >= 0 ? Te(E[V].node) : null, 5);
  }, Et = (i) => {
    const o = ee[i];
    if (!o || C.hidden) return;
    const d = C.getBoundingClientRect(), h = o.getBoundingClientRect();
    h.top < d.top ? C.scrollTop -= d.top - h.top + 4 : h.bottom > d.bottom && (C.scrollTop += h.bottom - d.bottom + 4);
  }, te = (i, o, d, h = "", w) => {
    i.append(p(l, "dt", "", o), U(p(l, "dd", h, d), w));
  }, on = (i) => {
    const o = g[i], d = p(l, "div", "afv-details-head"), h = p(l, "h2", "afv-details-title", [dt(u, o), ot(o)].filter(Boolean).join(" ")), w = Y(l, u.close, "×", "afv-close");
    w.addEventListener("click", () => Fe(!0)), d.append(h, w);
    const b = p(l, "dl", "afv-details-list");
    if (te(b, u.kind, dt(u, o)), o.identifier && te(b, u.identifier, o.identifier, "afv-case-text af-mono"), o.name && te(b, u.name, o.name, "afv-case-text", o.nameLanguage), o.statement) {
      const L = U(p(l, "dd", "afv-case-text afv-description"), o.statementLanguage);
      for (const O of yn(o.statement, o.terms)) {
        const Ne = typeof O == "string" ? void 0 : T[O.use.term];
        if (typeof O == "string" || !Ne) {
          L.append(typeof O == "string" ? O : O.text);
          continue;
        }
        const _ = p(l, "button", "afv-term", O.text);
        _.type = "button", _.setAttribute("aria-expanded", "false"), _.setAttribute("aria-controls", $.id), _.addEventListener("click", () => N === _ ? ie(!1) : et(Ne, _, _)), _.addEventListener("keydown", (Vt) => {
          Vt.key === "Escape" && N === _ && (Vt.stopPropagation(), ie(!0));
        }), L.append(_);
      }
      b.append(p(l, "dt", "", u.statement), L);
    }
    o.away && te(b, u.module, o.away.module, "afv-case-text"), o.sacm && (te(b, u.sacmClass, o.sacm.class, "afv-literal"), o.sacm.declaration && te(b, u.declaration, o.sacm.declaration, "afv-literal"), te(b, u.sacmId, o.id, "afv-literal"));
    const k = [
      o.defeated === !0 && u.defeated,
      o.undeveloped && u.undeveloped,
      o.supportedByContract && u.supportedByContract,
      o.uninstantiated && u.uninstantiated,
      o.public && u.public
    ].filter(
      (L) => typeof L == "string"
    );
    k.length > 0 && te(b, u.marks, k.join(u.listSeparator));
    const W = Array.isArray(o.locationLanguages) ? o.locationLanguages : [], D = (Array.isArray(o.locations) ? o.locations : []).map((L, O) => ({ text: L, language: W[O] })).filter(({ text: L }) => typeof L == "string");
    D.length > 0 && b.append(p(l, "dt", "", u.location));
    for (const { text: L, language: O } of D) {
      const Ne = p(l, "dd", "afv-location-value");
      Ne.append(U(oi(l, L), O)), b.append(Ne);
    }
    const K = [d, b], he = se[i];
    he.problems.length > 0 && K.push(Ci(l, u, pt, he.problems)), he.findings.length > 0 && K.push(Mi(l, u, he.findings));
    const me = o.opens ? Je(o.opens.package, o.opens.architecture) : -1;
    if (o.opens && me >= 0) {
      const L = Y(l, ae(u.openModule, { module: n[me].module?.identifier ?? "" }), ae(u.openModule, { module: n[me].module?.identifier ?? "" }), "afv-open-module"), O = o.opens.select ?? null;
      L.addEventListener("click", () => f(me, { select: O, focus: "tree", follow: !1 })), K.push(L);
    }
    H.replaceChildren(...K), H.hidden = !1;
  }, Fe = (i) => {
    H.hidden || (ie(!1), H.hidden = !0, i && V >= 0 && ee[V].focus({ preventScroll: !0 }));
  };
  let N = null, Ee = !1, De = 0;
  const ne = () => {
    c.window.clearTimeout(De), De = 0;
  };
  ge.push(ne);
  const et = (i, o, d, h = !1) => {
    ne(), N && N !== d && N instanceof HTMLElement && N.setAttribute("aria-expanded", "false"), N = d, Ee = h;
    const w = Lt(i), k = [U(p(l, "p", "afv-tip-term afv-reader-text", w), Wt(i))];
    w !== i.value && k.push(U(p(l, "p", "afv-tip-value afv-reader-text", i.value), null)), k.push(Ht(l, "p", i, "afv-tip-definition ", u)), $.replaceChildren(...k), $.hidden = !1, d instanceof HTMLElement && d.setAttribute("aria-expanded", "true");
    const W = o.getBoundingClientRect(), D = $.offsetWidth, K = $.offsetHeight, he = c.window.innerWidth, me = Math.max(8, Math.min(W.left, he - D - 8)), L = ki(W, K, c.window.innerHeight);
    $.style.left = `${Math.round(me)}px`, $.style.top = `${Math.round(L)}px`;
  }, ie = (i) => {
    if (ne(), !N) return;
    const o = N;
    N = null, Ee = !1, $.hidden = !0, $.replaceChildren(), o instanceof HTMLElement && (o.setAttribute("aria-expanded", "false"), i && o.focus());
  }, Nt = (i) => {
    const o = Number(i.dataset.termOf), d = g[o]?.terms?.[Number(i.dataset.use)], h = d ? T[d.term] : void 0;
    return h ? { term: h, node: o } : null;
  };
  y(ue, "pointerover", (i) => {
    const o = i.target.closest?.(".afv-hit-term");
    if (!o || i.pointerType === "touch") return;
    if (N === o) {
      ne();
      return;
    }
    if (N && !Ee) return;
    const d = Nt(o);
    d && (ne(), De = c.window.setTimeout(() => et(d.term, o, o, !0), bi));
  });
  const kt = () => {
    if (!Ee) {
      ne();
      return;
    }
    ne(), De = c.window.setTimeout(() => ie(!1), yi);
  };
  y(ue, "pointerout", (i) => {
    i.target.closest?.(".afv-hit-term") && kt();
  }), y($, "pointerenter", () => {
    Ee && ne();
  }), y($, "pointerleave", kt), y(c.document, "keydown", (i) => {
    i.key !== "Escape" || !N || (i.stopPropagation(), ie(N instanceof HTMLElement && c.root.activeElement === N));
  }), y(c.document, "pointerdown", (i) => {
    if (!N) return;
    const o = i.composedPath()[0] ?? i.target;
    $.contains(o) || o === N || N instanceof HTMLElement && N.contains(o) || ie(!1);
  });
  const oe = (i, o = !1, d = !1, h = !1) => {
    if (!A[i]) return;
    s.selected = g[i].id;
    const w = di(E, Q, Ge(g, i, A));
    if (w && (Q = w.folded, o || (V = w.row)), ee.forEach((b, k) => b.setAttribute("aria-selected", String(k === w?.row))), ve(), w && Et(w.row), ye(Le, Te(i), 3), Ft(i), on(i), ce.textContent = "", J && !h) {
      const b = c.window.location, k = nn(i) ?? "";
      b.hash !== k && c.window.history.replaceState(null, "", k || `${b.pathname}${b.search}`);
    }
    d && m.onSelect?.({ node: g[i], name: En(g, i), view: v }), c.window.requestAnimationFrame(() => {
      Oe(), j(Bt(x, Te(i), I));
    });
  }, sn = (i) => {
    V = i, ve(), ee[i].focus({ preventScroll: !0 }), Et(i), j(Bt(x, Te(E[i].node), I));
  };
  y(X, "keydown", (i) => {
    if (!(V < 0))
      if (li(i.key)) {
        i.preventDefault();
        const o = ci(E, Q, V, i.key);
        Q = o.folded, sn(o.at);
      } else i.key === "Enter" || i.key === " " ? (i.preventDefault(), oe(E[V].node, !0, !0)) : i.key === "Escape" && (N ? ie(!1) : Fe(!0));
  }), y(X, "click", (i) => {
    const o = i.target.closest?.("[role=treeitem]");
    if (!o) return;
    const d = Number(o.dataset.row);
    if (i.target.closest(".afv-row-toggle") && pe(E, d)) {
      const h = ui(E, Q, d, V);
      Q = h.folded, V = h.at, ve();
      return;
    }
    V = d, o.focus({ preventScroll: !0 }), oe(E[d].node, !0, !0);
  }), y(X, "focusin", (i) => {
    Ze = !0;
    const o = i.target.closest?.("[role=treeitem]");
    o && (V = Number(o.dataset.row)), ve();
  }), y(X, "focusout", () => {
    Ze = !1, ye(We, null, 0);
  }), y(F, "keydown", (i) => {
    if (i.target !== F) return;
    const d = { ArrowLeft: [1, 0], ArrowRight: [-1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }[i.key];
    d ? (i.preventDefault(), j(He(x, d[0] * I.width * Be, d[1] * I.height * Be))) : i.key === "+" || i.key === "=" ? j(ke(x, je, { x: I.width / 2, y: I.height / 2 })) : i.key === "-" ? j(ke(x, 1 / je, { x: I.width / 2, y: I.height / 2 })) : i.key === "Escape" && (N ? ie(!1) : Fe(!1));
  }), y(H, "keydown", (i) => {
    i.key === "Escape" && !N && Fe(!0);
  });
  let R = null;
  y(F, "pointerdown", (i) => {
    i.button === 0 && (R = { id: i.pointerId, x: i.clientX, y: i.clientY, dragging: !1 });
  }), y(F, "pointermove", (i) => {
    if (!R || R.id !== i.pointerId) return;
    const o = i.clientX - R.x, d = i.clientY - R.y;
    !R.dragging && Math.hypot(o, d) < Si || (R.dragging || (R.dragging = !0, F.setPointerCapture?.(i.pointerId), F.classList.add("afv-dragging")), j(He(x, o, d)), R.x = i.clientX, R.y = i.clientY);
  });
  const Gt = (i) => {
    if (!R || R.id !== i.pointerId) return;
    const o = R.dragging;
    if (R = null, F.classList.remove("afv-dragging"), o || i.type === "pointercancel") return;
    const d = i.target, h = d.closest?.(".afv-hit-open");
    if (h) {
      const W = g[Number(h.dataset.open)]?.opens, D = W ? Je(W.package, W.architecture) : -1;
      if (W && D >= 0) {
        f(D, { select: W.select ?? null, focus: "tree", follow: !1 });
        return;
      }
    }
    const w = d.closest?.(".afv-hit-term"), b = w ? Nt(w) : null;
    if (w && b) {
      oe(b.node, !1, !0), et(b.term, w, w);
      return;
    }
    const k = d.closest?.("[data-node]");
    k && oe(Number(k.dataset.node), !1, !0);
  };
  y(F, "pointerup", Gt), y(F, "pointercancel", Gt), y(
    F,
    "wheel",
    (i) => {
      const o = i.ctrlKey || i.metaKey;
      if (!o && (!m.wheelPans || Se.scrollHeight > Se.clientHeight)) return;
      i.preventDefault();
      const d = F.getBoundingClientRect(), h = i.deltaMode === 1 ? 16 : i.deltaMode === 2 ? I.height : 1;
      j(o ? ke(x, Math.exp(-i.deltaY * h * 2e-3), { x: i.clientX - d.left, y: i.clientY - d.top }) : He(x, -i.deltaX * h, -i.deltaY * h));
    },
    { passive: !1 }
  );
  const xt = () => ({ x: I.width / 2, y: I.height / 2 });
  y(wt, "click", () => j(ke(x, je, xt()))), y(At, "click", () => j(ke(x, 1 / je, xt()))), y(St, "click", () => j(it(Me, I), !0));
  for (const i of yt)
    y(i.made, "click", () => j(He(x, i.dx * I.width * Be, i.dy * I.height * Be)));
  if (y(le, "click", () => {
    C.hidden = !C.hidden, s.navigatorHidden = C.hidden, le.setAttribute("aria-pressed", String(!C.hidden)), c.window.requestAnimationFrame(() => Oe());
  }), C.hidden = s.navigatorHidden ?? m.outline === "none", le.setAttribute("aria-pressed", String(!C.hidden)), re && M && (M.id = `${S}glossary`, re.setAttribute("aria-controls", M.id), M.hidden = s.glossaryHidden, re.setAttribute("aria-pressed", String(!M.hidden)), y(re, "click", () => {
    M.hidden = !M.hidden, s.glossaryHidden = M.hidden, re.setAttribute("aria-pressed", String(!M.hidden)), c.window.requestAnimationFrame(() => Oe());
  })), Z) {
    const i = Z;
    y(i, "change", () => {
      const o = Number(i.value);
      o === a || !n[o] || f(o, { select: null, focus: "picker", follow: !1 });
    });
  }
  const tt = () => Xe.setAttribute("aria-pressed", String(c.theme.isDark()));
  if (y(Xe, "click", () => {
    c.theme.toggle(), tt();
  }), ge.push(c.theme.watch(tt)), tt(), M) {
    const i = p(l, "h2", "afv-glossary-title", u.glossary);
    i.id = `${S}glossary-title`, M.setAttribute("aria-labelledby", i.id);
    const o = p(l, "dl", "afv-glossary-list");
    for (const d of T) {
      const h = Lt(d), w = p(l, "dt", "afv-glossary-term afv-reader-text");
      w.append(U(p(l, "span", "", h), Wt(d))), h !== d.value && w.append(" ", U(p(l, "span", "afv-glossary-value", `(${d.value})`), null)), o.append(w, Ht(l, "dd", d, "", u));
    }
    M.append(i, o);
  }
  const It = () => {
    if (!J) return;
    const i = J.read(c.window.location.hash);
    if (i === null) return;
    if (typeof i != "string") {
      ce.textContent = ae(u.noSuchNode, { name: i.missing });
      return;
    }
    const o = g.findIndex((h) => h.id === i), d = o < 0 ? o : Ge(g, o, A);
    if (d >= 0 && !A[d]) {
      ce.textContent = ae(u.noSuchNode, { name: c.window.location.hash.slice(1) });
      return;
    }
    if (d < 0) {
      const h = Ni(n, i);
      h >= 0 && h !== a && f(h, { select: i, focus: null, follow: !1 });
      return;
    }
    oe(d);
  };
  J && y(c.window, "hashchange", It);
  const Ct = () => e.classList.toggle("afv-below", m.outline === "below" || m.narrowAt !== null && e.clientWidth <= m.narrowAt), Oe = () => {
    Ct();
    const i = { width: Math.max(1, F.clientWidth), height: Math.max(1, F.clientHeight) };
    i.width === I.width && i.height === I.height || (I = i, fe && (x = it(Me, I), s.view = x), be || Re());
  }, nt = new ResizeObserver(() => Oe());
  nt.observe(F), nt.observe(e), ge.push(() => nt.disconnect()), y(c.window, "beforeprint", () => {
    be = x;
    const [i, o, d, h] = Me;
    P.setAttribute("viewBox", `${i} ${o} ${d} ${h}`);
  }), y(c.window, "afterprint", () => {
    be && (x = be), be = null, Re();
  }), Ct(), I = { width: Math.max(1, F.clientWidth), height: Math.max(1, F.clientHeight) };
  const Mt = r.keepView === !0 ? s.view : null;
  fe = Mt === null || s.fitted, x = fe ? it(Me, I) : Mt, s.view = x, s.fitted = fe, Re(), ve();
  const $t = (i) => {
    const o = xe(g, i), d = o < 0 ? o : Ge(g, o, A);
    d >= 0 && oe(d, !1, !1, !0);
  }, ln = J ? c.window.location.hash : "";
  if (r.follow && J && J.read(ln) !== null) It();
  else if (r.select !== null) {
    const i = g.findIndex((d) => d.id === r.select), o = i < 0 ? i : Ge(g, i, A);
    o >= 0 && oe(o, !1, !1, r.keepView === !0);
  } else if (r.follow && m.selected !== null) $t(m.selected);
  else if (!r.follow) {
    ce.textContent = "";
    const i = c.window.location;
    J && i.hash.startsWith(`#${G}.`) && c.window.history.replaceState(null, "", `${i.pathname}${i.search}`);
  }
  return r.focus === "picker" ? Z?.focus() : r.focus === "tree" && V >= 0 && ee[V].focus({ preventScroll: !0 }), {
    teardown: () => {
      for (const i of ge.splice(0)) i();
      e.replaceChildren();
    },
    select: $t,
    clear: () => {
      s.selected = null, ee.forEach((i) => i.setAttribute("aria-selected", "false")), ye(Le, null, 3), Ft(null), Fe(!1);
    }
  };
}
function Ii(e, t, n) {
  const [a, r] = t.map((f) => Number.isFinite(f) ? f : 0), s = e.createElementNS(z, "g");
  s.setAttribute("class", `afv-problem-mark afv-${n}`);
  const c = (f, m) => {
    const l = e.createElementNS(z, f);
    for (const [u, G] of Object.entries(m)) l.setAttribute(u, String(G));
    s.append(l);
  };
  return n === "error" ? (c("circle", { class: "afv-mark-ground", cx: a, cy: r, r: 8 }), c("path", { class: "afv-mark-glyph", d: `M${a - 3.2} ${r - 3.2}L${a + 3.2} ${r + 3.2}M${a + 3.2} ${r - 3.2}L${a - 3.2} ${r + 3.2}` })) : (c("path", { class: "afv-mark-ground", d: `M${a} ${r - 8}L${a + 8.5} ${r + 7}L${a - 8.5} ${r + 7}Z` }), c("path", { class: "afv-mark-glyph", d: `M${a} ${r - 3}L${a} ${r + 1.5}M${a} ${r + 4.2}L${a} ${r + 4.3}` })), s;
}
function Ci(e, t, n, a) {
  const r = p(e, "section", "afv-problems"), s = p(e, "ul", "afv-issue-list");
  for (const c of a) {
    const f = p(e, "li", `afv-problem afv-${c.severity}`), m = Xn(
      {
        code: c.code,
        arguments: c.arguments,
        elements: c.elements.map((l) => ({ id: String(l.id), identifier: l.identifier ?? null, kind: l.kind ?? null }))
      },
      n
    );
    f.append(
      p(e, "span", "afv-severity", c.severity === "error" ? t.error : t.warning),
      p(e, "span", "afv-issue-text afv-reader-text", m),
      p(e, "span", "afv-issue-meta afv-literal", [c.code, c.requirement].filter(Boolean).join(" · "))
    ), s.append(f);
  }
  return r.append(p(e, "h3", "afv-section-title", t.problems), s), r;
}
function Mi(e, t, n) {
  const a = p(e, "section", "afv-findings"), r = p(e, "ul", "afv-issue-list");
  for (const s of n) {
    const c = p(e, "li", "afv-finding"), f = p(e, "p", "afv-finding-head", ae(t.finding, { id: s.id }));
    s.stale === !0 && f.append(" ", p(e, "span", "afv-finding-stale", `(${t.stale})`));
    const m = p(e, "ul", "afv-guidelines");
    for (const l of s.guidelines) {
      if (typeof l?.id != "string") continue;
      const u = p(e, "li", "");
      u.append(p(e, "span", "afv-literal", l.id)), typeof l.title == "string" && l.title !== "" && u.append(" ", p(e, "span", "afv-reader-text", l.title)), m.append(u);
    }
    if (c.append(f, m, p(e, "p", "afv-issue-text afv-reader-text", s.problem)), typeof s.repair == "string" && s.repair !== "") {
      const l = p(e, "dl", "afv-finding-repair");
      l.append(p(e, "dt", "", t.repair), p(e, "dd", "afv-reader-text", s.repair)), c.append(l);
    }
    r.append(c);
  }
  return a.append(p(e, "h3", "afv-section-title", t.findings), r), a;
}
const zt = "af-diagram", $i = ["src", "view", "show", "highlight", "selected", "outline", "theme", "lang"], Vi = "af-diagram-1.css";
function Li(e) {
  return typeof e == "string" && e.length < 300 && /\.woff2$/i.test(e) && !/[/\\]/.test(e) && !e.startsWith(".");
}
function Wi(e, t) {
  return Array.isArray(e.fonts) ? e.fonts.filter((n) => n && ["sans", "sansJp", "mono"].includes(n.family) && (n.weight === 400 || n.weight === 600) && Li(n.file)).map((n) => ({ ...n, url: new URL(encodeURIComponent(n.file), t).href })) : [];
}
const Ri = ["'Hiragino Sans'", "'Yu Gothic UI'", "'Noto Sans CJK JP'", "'Noto Sans JP'"];
function Ti(e) {
  const t = (n) => `'${n}'`;
  return {
    sans: [t(e.sans), t(e.sansJp), "system-ui", ...Ri, "sans-serif"].join(","),
    mono: [t(e.mono), t(e.sans), t(e.sansJp), "ui-monospace", "monospace"].join(",")
  };
}
function Di(e) {
  const t = (e ?? "").trim().toLowerCase();
  return t === "below" || t === "none" ? t : "beside";
}
function Oi(e) {
  return e === "light" || e === "dark" ? e : null;
}
let at = null;
const rt = /* @__PURE__ */ new Map(), qt = /* @__PURE__ */ new Map();
let _t = 0, Ue = 0;
function Pi() {
  return at ??= fetch(new URL(Vi, import.meta.url)).then((e) => {
    if (!e.ok) throw new Error(String(e.status));
    return e.text();
  }).then((e) => {
    const t = new CSSStyleSheet();
    return t.replaceSync(e), t;
  }).catch((e) => {
    throw at = null, e;
  }), at;
}
function ji(e) {
  let t = rt.get(e);
  return t || (t = fetch(e, { credentials: "same-origin" }).then((n) => n.ok ? n.text() : Promise.reject(new Error(String(n.status)))).then((n) => dn(n)), t.catch(() => rt.delete(e)), rt.set(e, t)), t;
}
function Bi(e, t) {
  const n = Wi(t, import.meta.url), a = n.map((s) => `${s.family} ${s.weight} ${s.url}`).join(`
`);
  let r = qt.get(a);
  if (!r) {
    Ue += 1;
    const s = { sans: `af-diagram-${Ue}-sans`, sansJp: `af-diagram-${Ue}-sans-jp`, mono: `af-diagram-${Ue}-mono` }, c = n.map((f) => {
      const m = new FontFace(s[f.family], `url("${f.url}") format("woff2")`, { weight: String(f.weight), style: "normal" });
      return e.fonts.add(m), m.load().catch(() => null);
    });
    r = Promise.all(c).then(() => {
      const { sans: f, mono: m } = Ti(s), l = new CSSStyleSheet();
      return l.replaceSync(`:host{--afv-sans:${f};--afv-mono:${m}}`), l;
    }), qt.set(a, r);
  }
  return r;
}
class Hi extends HTMLElement {
  // The id too, which names the element in links (DX21).
  static observedAttributes = [...$i, "id"];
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
    super(), this.#i = this.attachShadow({ mode: "open" }), _t += 1, this.#l = `af-diagram-${_t}-`, this.#t = this.ownerDocument.createElement("div"), this.#t.className = "af-viewer", this.#i.append(this.#t);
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
      show: this.hasAttribute("show") ? Tt(this.getAttribute("show")) : null,
      highlight: Tt(this.getAttribute("highlight")),
      selected: this.getAttribute("selected"),
      outline: Di(this.getAttribute("outline")),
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
        const a = Oi(this.getAttribute("theme"));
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
      const s = new URL(a, r.baseURI).href, [c, f] = await Promise.all([Pi(), ji(s)]);
      if (t !== this.#a) return;
      if (this.#i.adoptedStyleSheets = [c], un(f)) {
        ut(this.#t, f, n());
        return;
      }
      const m = await Bi(r, f);
      if (t !== this.#a) return;
      this.#i.adoptedStyleSheets = [c, m], this.#e = Gi(this.#t, f, this.#f(), this.#c());
    } catch {
      if (t !== this.#a) return;
      ut(this.#t, { refused: "load" }, n());
    }
  }
}
function Ui(e = customElements) {
  return e.get(zt) ? !1 : (e.define(zt, Hi), !0);
}
Ui();
export {
  $i as ATTRIBUTES,
  Hi as AfDiagram,
  zt as TAG,
  Oi as chosenTheme,
  Ui as define,
  Wi as fontsOf,
  Li as isFontFile,
  Di as outlinePlace,
  Ti as stacks
};