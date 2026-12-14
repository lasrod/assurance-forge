const an = "af-diagram";
function nt(e) {
  return e.module ? `[${e.module}]${e.identifier}` : e.identifier;
}
const q = (e) => typeof e == "object" && e !== null && !Array.isArray(e);
function rn(e) {
  let t;
  try {
    t = JSON.parse(e);
  } catch {
    return { refused: "format" };
  }
  return !q(t) || t.format !== an ? { refused: "format" } : typeof t.version != "number" ? { refused: "format" } : t.version !== 1 ? { refused: "version", version: t.version } : !q(t.drawing) || !Array.isArray(t.nodes) || !Array.isArray(t.outline) ? { refused: "format" } : t;
}
function on(e) {
  return "refused" in e;
}
function sn(e) {
  return q(e) && q(e.drawing) && Array.isArray(e.nodes) && Array.isArray(e.outline) && typeof e.title == "string";
}
function ln(e) {
  const t = Array.isArray(e.modules) ? e.modules.filter(sn) : [];
  return [{ title: e.title, module: e.module, architecture: e.architecture, drawing: e.drawing, nodes: e.nodes, outline: e.outline, edges: e.edges }, ...t];
}
function cn(e) {
  return Array.isArray(e.glossary) ? e.glossary.filter((t) => q(t) && typeof t.value == "string") : [];
}
const dn = /* @__PURE__ */ new Set(["goal", "strategy", "solution", "context", "assumption", "justification", "moduleReference", "contractReference", "choice", "neutral", "module", "contract"]);
function un(e) {
  if (!q(e) || typeof e.name != "string" || !q(e.value)) return null;
  const { type: t, value: n } = e.value;
  return t === "text" && typeof n == "string" ? { name: e.name, value: { type: t, value: n } } : t === "count" && typeof n == "number" && Number.isFinite(n) ? { name: e.name, value: { type: t, value: n } } : null;
}
function fn(e) {
  return !q(e) || typeof e.id != "string" ? null : {
    id: e.id,
    ...typeof e.identifier == "string" ? { identifier: e.identifier } : {},
    ...typeof e.kind == "string" && dn.has(e.kind) ? { kind: e.kind } : {}
  };
}
function hn(e) {
  return Array.isArray(e.problems) ? e.problems.map((t) => !q(t) || typeof t.code != "string" || t.severity !== "error" && t.severity !== "warning" || !Array.isArray(t.arguments) || !Array.isArray(t.elements) ? null : {
    code: t.code,
    severity: t.severity,
    ...typeof t.requirement == "string" ? { requirement: t.requirement } : {},
    arguments: t.arguments.map(un).filter((n) => n !== null),
    elements: t.elements.map(fn).filter((n) => n !== null)
  }) : [];
}
function mn(e) {
  return Array.isArray(e.findings) ? e.findings.map(
    (t) => q(t) && typeof t.id == "string" && typeof t.problem == "string" && Array.isArray(t.guidelines) ? t : null
  ) : [];
}
function pn(e, t, n) {
  const a = (c, f) => Array.isArray(c) ? c.map((m) => Number.isInteger(m) ? f[m] : null).filter((m) => m != null) : [], r = { problems: a(e.problems, t), findings: a(e.findings, n) }, o = r.problems.some((c) => c.severity === "error") ? "error" : r.problems.length > 0 || r.findings.length > 0 ? "warning" : null;
  return { ...r, worst: o };
}
function Ct(e) {
  return e.name?.trim() || e.value;
}
function gn(e, t = []) {
  const n = t.filter((o) => Number.isInteger(o.start) && Number.isInteger(o.end) && o.start >= 0 && o.end > o.start && o.end <= e.length).sort((o, c) => o.start - c.start), a = [];
  let r = 0;
  for (const o of n)
    o.start < r || (o.start > r && a.push(e.slice(r, o.start)), a.push({ use: o, text: e.slice(o.start, o.end) }), r = o.end);
  return r < e.length && a.push(e.slice(r)), a;
}
function An(e) {
  const t = /* @__PURE__ */ new Set(), n = [];
  for (const a of e)
    for (const r of a.nodes)
      t.has(r.id) || (t.add(r.id), n.push(r));
  return n;
}
function it(e, t) {
  if (t === "") return -1;
  const n = e.map((r, o) => ({ node: r, index: o })).filter(({ node: r, index: o }) => r.identifier.trim() === t && e.findIndex((c) => c.id === r.id) === o);
  if (n.length === 1) return n[0].index;
  const a = n.filter(({ node: r }) => !r.away);
  return a.length === 1 ? a[0].index : -1;
}
function wn(e, t) {
  const n = t[0]?.nodes ?? [], a = t.length > 1 ? An(t) : n, r = (c) => {
    const f = c.startsWith("#") ? c.slice(1) : c, m = `${e}.`;
    if (!f.startsWith(m)) return null;
    let l;
    try {
      l = decodeURIComponent(f.slice(m.length));
    } catch {
      return { missing: f.slice(m.length) };
    }
    const u = it(a, l);
    if (u >= 0) return a[u].id;
    const G = it(n, l);
    return G >= 0 ? n[G].id : a.find((w) => w.id === l)?.id ?? { missing: l };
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
function Ee(e, t) {
  const n = t.trim();
  if (n === "") return -1;
  const a = it(e, n);
  if (a >= 0) return a;
  const r = e.findIndex((o) => o.module !== void 0 && nt(o) === n);
  return r >= 0 ? r : e.findIndex((o) => o.id === n);
}
function Sn(e, t) {
  const n = e[t], a = n.identifier.trim();
  return a !== "" && e[Ee(e, a)]?.id === n.id ? a : n.id;
}
function Mt(e) {
  return (e ?? "").split(/[\s,]+/).filter(Boolean);
}
function Pe(e, t) {
  const n = e[t]?.id;
  return e.flatMap((a, r) => a.id === n ? [r] : []);
}
function Fe(e, t, n) {
  return Pe(e, t).find((a) => n[a]) ?? t;
}
function bn(e, t) {
  if (t === null) return e.map(() => !0);
  const n = e.map(() => !1);
  for (const o of t) {
    const c = Ee(e, o);
    if (!(c < 0))
      for (const f of Pe(e, c)) n[f] = !0;
  }
  const a = new Set(e.filter((o, c) => n[c] && o.copyUnder === void 0).map((o) => o.id)), r = e.map((o, c) => n[c] && (o.copyUnder === void 0 || a.has(o.copyUnder)));
  return e.forEach((o, c) => {
    if (!n[c] || o.copyUnder === void 0) return;
    const f = Pe(e, c);
    f.some((m) => r[m]) || (r[f[0]] = !0);
  }), r;
}
function yn(e, t, n, a) {
  if (!Array.isArray(e) || e.length !== t) return Array.from({ length: t }, () => !0);
  const r = /* @__PURE__ */ new Map(), o = /* @__PURE__ */ new Map();
  n.forEach((l, u) => {
    l.copyUnder === void 0 ? r.set(l.id, a[u]) : o.set(l.id, (o.get(l.id) ?? /* @__PURE__ */ new Map()).set(l.copyUnder, a[u]));
  });
  const c = (l, u) => o.get(l)?.get(u) ?? r.get(l), f = e.map((l) => !l.toRelationship && r.get(l.from) === !0 && c(l.to, l.from) === !0), m = /* @__PURE__ */ new Map();
  e.forEach((l, u) => {
    m.has(l.relationship) || m.set(l.relationship, u);
  });
  for (let l = !0; l; )
    l = !1, e.forEach((u, G) => {
      if (f[G] || !u.toRelationship) return;
      const w = m.get(u.to);
      r.get(u.from) === !0 && w !== void 0 && f[w] && (f[G] = !0, l = !0);
    });
  return f;
}
function vn(e, t, n = []) {
  if (t.every(Boolean)) return [...e];
  const a = [], r = [];
  for (const o of e) {
    const c = o.node < n.length ? Fe(n, o.node, t) : o.node;
    if (t[c]) {
      for (; r.length > 0 && r[r.length - 1] >= o.level; ) r.pop();
      a.push({ ...o, node: c, level: r.length + 1 }), r.push(o.level);
    }
  }
  return a;
}
const $t = 160, Fn = 120, Vt = typeof Intl.Segmenter == "function" ? new Intl.Segmenter(void 0, { granularity: "sentence" }) : null, Wt = typeof Intl.Segmenter == "function" ? new Intl.Segmenter(void 0, { granularity: "grapheme" }) : null;
function En(e) {
  return e.split(/\r\n|[\r\n\u2028\u2029\u0085]/).find((t) => t.trim() !== "")?.trim() ?? "";
}
const Nn = /(?:(?:^|[\s(])(?:[Ee]\.[Gg]|[Ii]\.[Ee]|[Cc]f|[Vv]iz|[Vv]s|Mr|Mrs|Ms|Dr|Rev)|^(?:[0-9]+|[A-Za-z]))\.$/;
function kn(e) {
  const t = En(e);
  if (Vt === null) return t;
  let n = "";
  for (const { segment: a } of Vt.segment(t))
    if (n += a, !Nn.test(n.trimEnd())) break;
  return n.trim();
}
function Gn(e) {
  return Wt === null ? [...e] : Array.from(Wt.segment(e), (t) => t.segment);
}
function xn(e) {
  const t = kn(e), n = Gn(t);
  if (n.length <= $t) return t;
  const a = n.slice(0, $t - 1);
  let r = -1;
  for (let o = a.length - 1; o >= Fn; o -= 1)
    if (/^\s$/u.test(a[o])) {
      r = o;
      break;
    }
  return `${(r >= 0 ? a.slice(0, r) : a).join("").trimEnd()}…`;
}
const In = 57344, Be = 57345, Cn = 57355, [Pt, Mn, $n, Bt] = [In, Be, Be + 9, Cn].map((e) => String.fromCharCode(e)), Vn = new RegExp(`${Pt}([${Mn}-${$n}]+)${Bt}`);
function Ht(e) {
  return Pt + String(e).replace(/\d/g, (t) => String.fromCharCode(Be + Number(t))) + Bt;
}
function Wn(e) {
  return e.split(Vn).map((t, n) => n % 2 === 0 ? t : Number([...t].map((a) => a.charCodeAt(0) - Be).join("")));
}
function Ut(e, t) {
  return Wn(e).map((n) => typeof n == "string" ? n : t[n]?.text ?? Ht(n)).join("");
}
const Rn = {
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
}, Tn = {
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
}, Ln = {
  en: "libSACM reported a finding about the file.",
  ja: "libSACM がファイルについて指摘しました。"
}, at = {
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
}, rt = { en: ", ", ja: "、" }, Dn = { en: "with no name", ja: "（名前なし）" }, On = {
  en: { identifier: "ID", name: "name", statement: "description" },
  ja: { identifier: "ID", name: "名前", statement: "説明" }
}, jn = {
  en: { identifier: "identifier", version: "version", intent: "intent", applicability: "applicability", consequences: "consequences" },
  ja: { identifier: "識別子", version: "バージョン", intent: "意図", applicability: "適用可能性", consequences: "結果" }
};
function Pn(e, t) {
  return e.split(" ").filter(Boolean).map((n) => On[t][n] ?? n).join(rt[t]);
}
const Bn = /* @__PURE__ */ new Set(["error", "message", "reason", "detail", "label"]);
function Te(e, t) {
  return e.identifier === null ? e.id : e.kind ? `${at[t][e.kind]} ${e.identifier}` : e.identifier;
}
function Hn(e, t) {
  const { text: n, quoted: a } = Un(e, t);
  return Ut(n, a);
}
function Un(e, t) {
  const n = t === "ja" ? Tn : Rn, [a, r, o] = e.elements, c = [], f = (w) => e.arguments.find((v) => v.name === w)?.value.value, m = (w) => {
    const v = e.arguments.find((A) => A.name === w), g = String(v?.value.value ?? "");
    return v?.language === void 0 || g === "" ? g : (c.push({ text: g, language: v.language }), Ht(c.length - 1));
  }, l = f("end"), u = zn(e, l !== void 0), G = n[u];
  if (G !== void 0) {
    const w = {
      a: a ? Te(a, t) : "",
      b: r ? Te(r, t) : "",
      // The lower end of a line part of its own confidence argument (AF-GSN-035).
      c: o ? Te(o, t) : "",
      kindA: at[t][a?.kind ?? "neutral"],
      kindB: at[t][r?.kind ?? "neutral"],
      all: e.elements.map((g) => Te(g, t)).join(rt[t]),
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
      problem: xn(String(f("problem") ?? "")),
      // The agent that filed it, if one did (FI5).
      // One with no name, which the core stamps blank (#965), as one.
      client: String(f("client") ?? "").trim() === "" ? Dn[t] : String(f("client")),
      // An away element's own texts that differ (AF-GSN-015).
      differs: Pn(String(f("differs") ?? ""), t),
      // The module that does not publish what an away element cites (AF-GSN-016).
      module: String(f("module") ?? ""),
      // The contract module whose top away goal cites a supported goal (AF-GSN-026).
      contract: String(f("contract") ?? ""),
      // A pattern's token, and the tokens a concrete node uses (AF-GSN-027 to 029).
      token: String(f("token") ?? ""),
      // The branch a location of a piece of evidence is on (EV.8, #998).
      branch: String(f("branch") ?? ""),
      tokens: String(f("tokens") ?? "").split(" {").map((g, A) => A === 0 ? g : `{${g}`).join(rt[t]),
      // What the pattern lacks (AF-GSN-031, AF-GSN-032).
      topic: jn[t][String(f("topic") ?? "")] ?? String(f("topic") ?? "")
    }, v = G.replace(/\{(\w+)\}/g, (g, A) => w[A] ?? `{${A}}`);
    return e.code.startsWith("SACM-") && e.code !== "SACM-SEC-004" ? { text: Rt(Ut(v, c), e), quoted: [] } : { text: v, quoted: c };
  }
  return { text: Rt(Ln[t], e), quoted: [] };
}
function zn(e, t) {
  const n = e.elements.length > 1;
  return (e.code === "AF-GSN-001" || e.code === "AF-GSN-025") && !n ? `${e.code}-self` : e.code === "AF-GSN-007" && n ? "AF-GSN-007-many" : e.code === "AF-GSN-027" && n ? "AF-GSN-027-many" : e.code === "AF-GSN-033" && e.arguments.some((a) => a.name === "tokens" && String(a.value.value).includes(" {")) ? "AF-GSN-033-many" : e.code === "AF-GSN-030" ? e.elements.length === 0 ? "AF-GSN-030-none" : n ? "AF-GSN-030-many" : e.code : e.code === "AF-GSN-034" && e.arguments.some((a) => a.name === "line") ? n ? "AF-GSN-034-line" : "AF-GSN-034-challenge" : e.code === "AF-VIEW-009" && t ? "AF-VIEW-009-end" : e.code === "AF-REG-003" && !e.arguments.some((a) => a.name === "name") ? "AF-REG-003-id" : e.code === "check-evidence-state-fixed" && e.arguments.some((a) => a.name === "branch") ? "check-evidence-state-fixed-branch" : (e.code === "AF-REVIEW-101" || e.code === "AF-REVIEW-102") && e.arguments.some((a) => a.name === "client") ? `${e.code}-agent` : e.code;
}
function Rt(e, t) {
  const n = t.arguments.filter((a) => !Bn.has(a.name)).filter((a) => a.value.type === "count" || a.value.value.length <= 80).map((a) => `${a.name}: ${String(a.value.value)}`);
  return n.length > 0 ? `${e} (${n.join(", ")})` : e;
}
const qn = "http://www.w3.org/2000/svg", _n = "http://www.w3.org/XML/1998/namespace", Xn = /* @__PURE__ */ new Set(["svg", "g", "title", "desc", "rect", "circle", "ellipse", "line", "polyline", "polygon", "path", "text", "tspan"]);
function Kn(e) {
  const t = e.toLowerCase();
  return t.startsWith("on") || t === "style" || t === "href" || t === "xmlns" ? !1 : t.includes(":") ? t === "xml:lang" || t === "xml:space" : /^[a-z][a-z0-9-]*$/.test(t);
}
function Jn(e) {
  return Xn.has(e);
}
const Yn = /* @__PURE__ */ new Set(["aria-labelledby", "aria-describedby"]);
function zt(e, t, n) {
  if (!Jn(t.name)) return null;
  const a = e.createElementNS(qn, t.name);
  for (const [r, o] of Object.entries(t.attributes))
    Kn(r) && (r === "id" ? a.setAttribute("id", n + o) : Yn.has(r) ? a.setAttribute(r, o.split(/\s+/).filter(Boolean).map((c) => n + c).join(" ")) : r.startsWith("xml:") ? a.setAttributeNS(_n, r, o) : a.setAttribute(r, o));
  for (const r of t.children)
    if (typeof r == "string") a.append(e.createTextNode(r));
    else {
      const o = zt(e, r, n);
      o && a.append(o);
    }
  return a;
}
const Zn = /* @__PURE__ */ new Set(["https:", "http:", "mailto:"]);
function Qn(e) {
  if (e === "" || /[\u0000-\u0020\u007f-\u009f\u00a0\u1680\u2000-\u200f\u2028-\u202f\u205f-\u206f\u3000\ufeff\\]/.test(e)) return null;
  let t;
  try {
    t = new URL(e);
  } catch {
    return null;
  }
  return !Zn.has(t.protocol) || !e.startsWith(t.protocol) ? null : t.protocol === "mailto:" ? t.pathname !== "" ? t.href : null : !e.startsWith(`${t.protocol}//`) || t.hostname === "" || t.username !== "" || t.password !== "" ? null : t.href;
}
function ei(e, t) {
  const n = Qn(t);
  if (n === null) {
    const r = e.createElement("span");
    return r.className = "afv-location afv-reader-text", r.textContent = t, r;
  }
  const a = e.createElement("a");
  return a.className = "afv-location afv-reader-text", a.href = n, a.rel = "noopener noreferrer", n.startsWith("mailto:") || (a.target = "_blank"), a.textContent = t, a;
}
function he(e, t) {
  return !e[t].reference && t + 1 < e.length && e[t + 1].level > e[t].level;
}
function He(e, t) {
  for (let n = t - 1; n >= 0; n--) if (e[n].level < e[t].level) return n;
  return null;
}
function lt(e, t) {
  const n = [];
  let a = 1 / 0;
  return e.forEach((r, o) => {
    r.level > a || (a = 1 / 0, n.push(o), t.has(o) && he(e, o) && (a = r.level));
  }), n;
}
function qt(e, t, n) {
  let a = null;
  for (let r = He(e, n); r !== null; r = He(e, r))
    t.has(r) && (a ??= new Set(t), a.delete(r));
  return a ?? t;
}
function ti(e, t) {
  const n = He(e, t), a = e[t].level;
  let r = 0, o = 0;
  for (let c = n === null ? 0 : n + 1; c < e.length && !(n !== null && e[c].level <= e[n].level); c++)
    e[c].level === a && (o += 1, c <= t && (r += 1));
  return { position: r, size: o };
}
function ni(e) {
  return ["ArrowDown", "ArrowUp", "ArrowRight", "ArrowLeft", "Home", "End"].includes(e);
}
function ii(e, t, n, a) {
  const r = qt(e, t, n), o = lt(e, r), c = o.indexOf(n);
  switch (a) {
    case "ArrowDown":
      return { at: o[Math.min(c + 1, o.length - 1)] ?? n, folded: r };
    case "ArrowUp":
      return { at: o[Math.max(c - 1, 0)] ?? n, folded: r };
    case "Home":
      return { at: o[0] ?? n, folded: r };
    case "End":
      return { at: o[o.length - 1] ?? n, folded: r };
    case "ArrowRight": {
      if (!he(e, n)) return { at: n, folded: r };
      if (r.has(n)) {
        const f = new Set(r);
        return f.delete(n), { at: n, folded: f };
      }
      return { at: n + 1, folded: r };
    }
    case "ArrowLeft":
      return he(e, n) && !r.has(n) ? { at: n, folded: new Set(r).add(n) } : { at: He(e, n) ?? n, folded: r };
  }
}
function ai(e, t, n) {
  const a = e.findIndex((r) => r.node === n && !r.reference);
  return a < 0 ? null : { row: a, folded: qt(e, t, a) };
}
function ri(e, t, n, a) {
  if (!he(e, n)) return { at: a, folded: t };
  const r = new Set(t);
  return r.has(n) ? r.delete(n) : r.add(n), { at: a >= 0 && !lt(e, r).includes(a) ? n : a, folded: r };
}
const oi = 0.05, si = 4, Le = 1.25, De = 0.2;
function Qe(e, t, n = 16) {
  const [a, r, o, c] = e, f = { width: Math.max(1, t.width - 2 * n), height: Math.max(1, t.height - 2 * n) }, m = Math.min(f.width / Math.max(1, o), f.height / Math.max(1, c), 1);
  return {
    x: a + o / 2 - t.width / 2 / m,
    y: r + c / 2 - t.height / 2 / m,
    scale: m
  };
}
function ve(e, t, n) {
  const a = Math.min(si, Math.max(Math.min(oi, e.scale), e.scale * t)), r = e.x + n.x / e.scale, o = e.y + n.y / e.scale;
  return { x: r - n.x / a, y: o - n.y / a, scale: a };
}
function Oe(e, t, n) {
  return { ...e, x: e.x - t / e.scale, y: e.y - n / e.scale };
}
function Tt(e, t, n, a = 24) {
  const [r, o, c, f] = t, m = a / e.scale, l = n.width / e.scale, u = n.height / e.scale, G = (w, v, g, A) => v + 2 * m > A ? w + v / 2 - A / 2 : w - m < g ? w - m : w + v + m > g + A ? w + v + m - A : g;
  return { ...e, x: G(r, c, e.x, l), y: G(o, f, e.y, u) };
}
const li = (e) => Math.round(e * 100) / 100;
function ci(e, t) {
  return [e.x, e.y, t.width / e.scale, t.height / e.scale].map(li).join(" ");
}
const di = {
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
}, _t = {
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
function Xt(e) {
  return Kt(e) === "ja" ? _t : di;
}
function Kt(e) {
  return e.toLowerCase().split("-")[0] === "ja" ? "ja" : "en";
}
function J(e, t) {
  return e.replace(/\{(\w+)\}/g, (n, a) => a in t ? String(t[a]) : n);
}
function ot(e, t) {
  const n = e[t.kind] ?? e.neutral;
  return t.away ? J(e.away, { kind: e === _t ? n : n.toLowerCase() }) : n;
}
function ui(e, t, n = null) {
  const a = [
    t.defeated ? e.defeated : null,
    t.undeveloped ? e.undeveloped : null,
    t.supportedByContract ? e.supportedByContract : null,
    t.uninstantiated ? e.uninstantiated : null,
    n === "error" ? e.error : n === "warning" ? e.warning : null
  ].filter(Boolean), r = ot(e, t);
  return a.length > 0 ? `${r} (${a.join(", ")})` : r;
}
function fi(e) {
  if (e.label !== void 0) return e.label;
  const n = (e.name && e.name.trim() !== "" && e.name.trim() !== e.identifier.trim() ? e.name : null) || e.statement || "";
  return n.trim() === e.identifier.trim() ? "" : n;
}
const U = "http://www.w3.org/2000/svg", hi = 4, mi = 300, pi = 300;
function p(e, t, n, a) {
  const r = e.createElement(t);
  return n && (r.className = n), a !== void 0 && (r.textContent = a), r;
}
function K(e, t, n, a) {
  const r = p(e, "button", `afv-button ${a}`, n);
  return r.type = "button", r.setAttribute("aria-label", t), r.title = t, r;
}
function st(e, t, n) {
  const a = Xt(n), r = t.refused === "version" ? J(a.refusedVersion, { version: t.version }) : t.refused === "load" ? a.refusedLoad : a.refusedFormat;
  e.replaceChildren(p(e.ownerDocument, "p", "afv-refused", r));
}
function gi(e, t) {
  const n = t.documentElement, a = e.matchMedia?.("(prefers-color-scheme: dark)"), r = /* @__PURE__ */ new Set(), o = () => n.dataset.theme ? n.dataset.theme === "dark" : a?.matches ?? !1;
  return {
    isDark: o,
    toggle: () => {
      n.dataset.theme = o() ? "light" : "dark";
      for (const c of r) c();
    },
    watch: (c) => (r.add(c), a?.addEventListener("change", c), () => {
      r.delete(c), a?.removeEventListener("change", c);
    })
  };
}
function Ai(e, t) {
  return { window: e, document: t, root: t, theme: gi(e, t) };
}
function Lt(e, t) {
  if (t === null || t.trim() === "") return -1;
  const n = t.trim(), a = (o) => o.module !== void 0 && (o.module.identifier === n || o.module.id === n), r = e.findIndex((o) => a(o) && o.architecture !== !0);
  return r >= 0 ? r : e.findIndex(a);
}
function wi(e, t, n = !1) {
  return e.findIndex((a) => a.module?.id === t && a.architecture === !0 === n);
}
function Si(e, t) {
  const n = e.map((r, o) => ({ view: r, index: o })).filter(({ view: r }) => r.nodes.some((o) => o.id === t));
  return (n.find(({ view: r }) => r.module && r.nodes.some((o) => o.id === t && o.opens?.select !== t)) ?? n.find(({ view: r }) => r.module) ?? n[0])?.index ?? -1;
}
function bi(e, t, n) {
  const a = e.bottom + 6;
  if (a + t <= n - 8) return a;
  const r = e.top - t - 6;
  return r >= 8 ? r : Math.max(8, Math.min(a, n - 8 - t));
}
function yi(e, t, n = Ai(window, document), a = {}) {
  const r = ln(t), o = a.elementId === void 0 ? e.id || "case" : a.elementId;
  let c = {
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
    ...a
  };
  const f = { navigatorHidden: null, glossaryHidden: !1, view: null, fitted: !0, selected: null };
  let m = { teardown: () => {
  }, select: () => {
  }, clear: () => {
  } }, l = 0, u = !1, G = null;
  const w = (A, N) => {
    if (u) {
      G = [A, N];
      return;
    }
    m.teardown(), A !== l && (f.view = null, f.selected = null), l = A, u = !0;
    try {
      m = vi(e, t, r, A, N, f, n, w, c);
    } finally {
      u = !1;
    }
    const D = G;
    G = null, D && w(...D);
  }, v = Lt(r, c.view);
  w(v >= 0 ? v : 0, { select: null, focus: null, follow: !0 });
  const g = (A, N) => Array.isArray(A) && Array.isArray(N) ? A.join(" ") === N.join(" ") : A === N;
  return {
    update(A) {
      const N = c;
      c = { ...c, ...A };
      const D = (B) => B in A && !g(N[B], c[B]);
      if (D("view")) {
        const B = Lt(r, c.view);
        w(B >= 0 ? B : 0, { select: null, focus: null, follow: !1 });
        return;
      }
      if (D("outline") && (f.navigatorHidden = null), ["language", "show", "highlight", "outline", "narrowAt", "headings", "wheelPans", "elementId", "prefix"].some(D) && w(l, { select: f.selected, focus: null, follow: !1, keepView: !0 }), "selected" in A)
        if (c.selected === null)
          f.selected !== null && m.clear();
        else {
          const { nodes: B } = r[l], re = Ee(B, c.selected);
          re >= 0 && B[re].id !== f.selected && m.select(c.selected);
        }
    },
    destroy: () => m.teardown()
  };
}
function vi(e, t, n, a, r, o, c, f, m) {
  const { document: l } = c, u = Xt(m.language ?? t.language), { elementId: G, prefix: w } = m, v = n[a], g = v.nodes, A = bn(g, m.show), N = vn(v.outline, A, g), D = cn(t), ct = hn(t), B = mn(t), re = g.map((i) => pn(i, ct, B)), Jt = Kt(m.language ?? t.language), _ = G === null ? null : wn(G, n), Yt = (i) => _?.write(g[i].id) ?? null, dt = (i, s, d) => p(l, m.headings ? i === 1 ? "h1" : "h2" : "p", s, d), Ue = (i, s = !1) => wi(n, i, s), me = [], y = (i, s, d, h) => {
    i.addEventListener(s, d, h), me.push(() => i.removeEventListener(s, d, h));
  }, Ne = p(l, "header", "afv-bar");
  Ne.setAttribute("part", "toolbar");
  const ut = dt(1, "afv-title", v.title), pe = p(l, "div", "afv-tools");
  pe.setAttribute("role", "group"), pe.setAttribute("aria-label", u.toolbar);
  const oe = K(l, u.navigator, u.navigator, "afv-navigator-toggle"), ft = K(l, u.zoomOut, "−", "afv-zoom-out"), ht = K(l, u.zoomIn, "+", "afv-zoom-in"), mt = K(l, u.fit, u.fit, "afv-fit"), pt = p(l, "output", "afv-zoom-level"), gt = [
    [u.panLeft, "←", "afv-pan-left", 1, 0],
    [u.panUp, "↑", "afv-pan-up", 0, 1],
    [u.panDown, "↓", "afv-pan-down", 0, -1],
    [u.panRight, "→", "afv-pan-right", -1, 0]
  ].map(([i, s, d, h, S]) => ({ made: K(l, i, s, d), dx: h, dy: S })), ze = K(l, u.dark, u.dark, "afv-dark"), ie = D.length > 0 ? K(l, u.glossary, u.glossary, "afv-glossary-toggle") : null;
  pe.append(oe, ...ie ? [ie] : [], ft, ht, mt, pt, ...gt.map((i) => i.made), ze);
  let Y = null;
  if (n.length > 1) {
    const i = p(l, "label", "afv-view");
    Y = p(l, "select", "afv-view-picker"), Y.id = `${w}view`, i.htmlFor = Y.id, i.append(p(l, "span", "afv-view-label", u.view), Y), n.forEach((s, d) => {
      const h = p(l, "option", "", s.title);
      h.value = String(d), h.selected = d === a, Y.append(h);
    }), Ne.append(ut, i, pe);
  } else Ne.append(ut, pe);
  const ge = p(l, "div", "afv-body"), M = p(l, "nav", "afv-navigator");
  M.id = `${w}navigator`, M.setAttribute("part", "outline");
  const ke = dt(2, "afv-navigator-title", u.navigator);
  ke.id = `${w}navigator-title`, M.setAttribute("aria-labelledby", ke.id), oe.setAttribute("aria-controls", M.id), oe.setAttribute("aria-pressed", "true");
  const X = p(l, "ul", "afv-tree");
  X.setAttribute("role", "tree"), X.setAttribute("aria-labelledby", ke.id), M.append(ke, X);
  const F = p(l, "div", "afv-stage");
  F.setAttribute("part", "diagram"), F.tabIndex = 0, F.setAttribute("role", "region"), F.setAttribute("aria-label", J(u.drawing, { title: v.title }));
  const H = p(l, "aside", "afv-details");
  H.id = `${w}details`, H.setAttribute("part", "details"), H.setAttribute("aria-label", u.details), H.setAttribute("aria-live", "polite"), H.hidden = !0;
  const se = p(l, "p", "afv-status");
  se.setAttribute("role", "status");
  const qe = p(l, "p", "afv-hidden-text", u.hint);
  qe.id = `${w}hint`, X.setAttribute("aria-describedby", qe.id);
  const _e = p(l, "p", "afv-hidden-text", u.panHint);
  _e.id = `${w}pan-hint`, F.setAttribute("aria-describedby", _e.id);
  const $ = D.length > 0 ? p(l, "section", "afv-glossary") : null;
  $?.setAttribute("part", "glossary");
  const V = p(l, "div", "afv-tip");
  V.id = `${w}tip`, V.setAttribute("aria-live", "polite"), V.hidden = !0, ge.append(F, H, M, ...$ ? [$] : []), ge.classList.toggle("afv-has-glossary", $ !== null), e.replaceChildren(Ne, ge, se, qe, _e, V);
  const O = zt(l, v.drawing, w);
  if (!O)
    return st(e, { refused: "format" }, m.language ?? t.language), { teardown: () => {
    }, select: () => {
    }, clear: () => {
    } };
  const Ge = (v.drawing.attributes.viewBox ?? "0 0 1 1").split(/\s+/).map(Number);
  O.setAttribute("width", "100%"), O.setAttribute("height", "100%"), O.setAttribute("preserveAspectRatio", "xMinYMin meet"), F.append(O);
  const le = l.createElementNS(U, "g");
  le.setAttribute("class", "afv-marks"), le.setAttribute("aria-hidden", "true");
  const Zt = new Set(
    m.highlight.flatMap((i) => {
      const s = Ee(g, i);
      return s < 0 ? [] : Pe(g, s).filter((d) => A[d]);
    })
  );
  for (const i of Zt) {
    const s = l.createElementNS(U, "rect");
    s.setAttribute("class", "afv-highlight");
    const [d, h, S, b] = g[i].bounds;
    s.setAttribute("x", String(d - 6)), s.setAttribute("y", String(h - 6)), s.setAttribute("width", String(S + 12)), s.setAttribute("height", String(b + 12)), le.append(s);
  }
  const xe = l.createElementNS(U, "g");
  xe.setAttribute("class", "afv-problem-marks"), xe.setAttribute("aria-hidden", "true"), g.forEach((i, s) => {
    const { worst: d } = re[s];
    !d || !A[s] || !Array.isArray(i.mark) || xe.append(Fi(l, i.mark, d));
  }), O.append(xe);
  const Ie = l.createElementNS(U, "g");
  Ie.setAttribute("aria-hidden", "true"), le.append(Ie);
  const Ce = l.createElementNS(U, "rect");
  Ce.setAttribute("class", "afv-selection afv-hide");
  const Me = l.createElementNS(U, "rect");
  Me.setAttribute("class", "afv-ring afv-hide"), le.append(Ce, Me), O.append(le);
  const ce = l.createElementNS(U, "g");
  ce.setAttribute("class", "afv-hits"), ce.setAttribute("aria-hidden", "true");
  const At = (i, s, d) => {
    const h = l.createElementNS(U, "rect");
    h.setAttribute("class", `afv-hit ${s}`);
    const [S, b, E, C] = i;
    h.setAttribute("x", String(S)), h.setAttribute("y", String(b)), h.setAttribute("width", String(Math.max(0, E))), h.setAttribute("height", String(Math.max(0, C))), Object.assign(h.dataset, d), ce.append(h);
  };
  g.forEach((i, s) => {
    if (A[s]) {
      if (i.opens && Ue(i.opens.package, i.opens.architecture) >= 0)
        for (const d of i.opens.areas ?? []) At(d, "afv-hit-open", { open: String(s) });
      (i.terms ?? []).forEach((d, h) => {
        D[d.term] && At(d.area, "afv-hit-term", { termOf: String(s), use: String(h) });
      });
    }
  }), O.append(ce);
  let x = { x: 0, y: 0, scale: 1 }, I = { width: 1, height: 1 }, de = !0, W = N.length > 0 ? 0 : -1, Z = /* @__PURE__ */ new Set(), Xe = !1, Ae = null;
  const Qt = g.map((i) => O.querySelector(`[id="${CSS.escape(w + i.element)}"]`));
  g.forEach((i, s) => {
    const d = Qt[s];
    d && (d.dataset.node = String(s), A[s] || d.classList.add("afv-hide"));
  });
  const Ke = O.querySelector(".af-edges")?.children ?? null;
  if (Ke && !A.every(Boolean)) {
    const i = yn(v.edges, Ke.length, g, A);
    [...Ke].forEach((s, d) => {
      i[d] || s.classList.add("afv-hide");
    });
  }
  const Q = N.map((i, s) => {
    const d = g[i.node], h = p(l, "li", i.reference ? "afv-row afv-reference" : "afv-row");
    h.setAttribute("role", "treeitem"), h.tabIndex = -1, h.dataset.row = String(s), h.dataset.node = String(i.node);
    const S = ti(N, s);
    h.setAttribute("aria-level", String(i.level)), h.setAttribute("aria-posinset", String(S.position)), h.setAttribute("aria-setsize", String(S.size)), h.setAttribute("aria-selected", "false"), h.style.setProperty("--afv-level", String(i.level));
    const b = p(l, "span", "afv-row-toggle");
    b.setAttribute("aria-hidden", "true");
    const E = fi(d), C = p(l, "span", "afv-row-label afv-case-text");
    if (E && (C.title = E), C.append(p(l, "span", "afv-hidden-text", `${ui(u, d, re[i.node].worst)} `)), i.reference) {
      const P = p(l, "span", "", "↪ ");
      P.setAttribute("aria-hidden", "true"), C.append(P, E, p(l, "span", "afv-hidden-text", ` (${u.reference})`));
    } else C.append(E);
    return h.append(b, C, p(l, "span", "afv-row-meta af-mono", nt(d))), h;
  });
  X.append(...Q);
  const we = (i, s, d) => {
    if (!s) {
      i.classList.add("afv-hide");
      return;
    }
    const [h, S, b, E] = s;
    i.setAttribute("x", String(h - d)), i.setAttribute("y", String(S - d)), i.setAttribute("width", String(b + 2 * d)), i.setAttribute("height", String(E + 2 * d)), i.classList.remove("afv-hide");
  }, $e = () => {
    O.setAttribute("viewBox", ci(x, I)), pt.textContent = J(u.zoomLevel, { percent: Math.round(x.scale * 100) });
  }, j = (i, s = !1) => {
    x = i, de = s, o.view = x, o.fitted = de, $e();
  }, Ve = (i) => g[i].bounds, wt = (i) => {
    Ie.replaceChildren(), i !== null && g.forEach((s, d) => {
      if (d === i || s.id !== g[i].id || !A[d]) return;
      const h = l.createElementNS(U, "rect");
      h.setAttribute("class", "afv-selection"), we(h, s.bounds, 3), Ie.append(h);
    });
  }, Se = () => {
    const i = new Set(lt(N, Z));
    Q.forEach((s, d) => {
      s.hidden = !i.has(d), he(N, d) && s.setAttribute("aria-expanded", String(!Z.has(d))), s.tabIndex = d === W ? 0 : -1;
    }), we(Me, Xe && W >= 0 ? Ve(N[W].node) : null, 5);
  }, St = (i) => {
    const s = Q[i];
    if (!s || M.hidden) return;
    const d = M.getBoundingClientRect(), h = s.getBoundingClientRect();
    h.top < d.top ? M.scrollTop -= d.top - h.top + 4 : h.bottom > d.bottom && (M.scrollTop += h.bottom - d.bottom + 4);
  }, ee = (i, s, d, h = "") => {
    i.append(p(l, "dt", "", s), p(l, "dd", h, d));
  }, en = (i) => {
    const s = g[i], d = p(l, "div", "afv-details-head"), h = p(l, "h2", "afv-details-title", [ot(u, s), nt(s)].filter(Boolean).join(" ")), S = K(l, u.close, "×", "afv-close");
    S.addEventListener("click", () => be(!0)), d.append(h, S);
    const b = p(l, "dl", "afv-details-list");
    if (ee(b, u.kind, ot(u, s)), s.identifier && ee(b, u.identifier, s.identifier, "afv-case-text af-mono"), s.name && ee(b, u.name, s.name, "afv-case-text"), s.statement) {
      const T = p(l, "dd", "afv-case-text afv-description");
      for (const L of gn(s.statement, s.terms)) {
        const xt = typeof L == "string" ? void 0 : D[L.use.term];
        if (typeof L == "string" || !xt) {
          T.append(typeof L == "string" ? L : L.text);
          continue;
        }
        const z = p(l, "button", "afv-term", L.text);
        z.type = "button", z.setAttribute("aria-expanded", "false"), z.setAttribute("aria-controls", V.id), z.addEventListener("click", () => k === z ? ne(!1) : Je(xt, z, z)), z.addEventListener("keydown", (It) => {
          It.key === "Escape" && k === z && (It.stopPropagation(), ne(!0));
        }), T.append(z);
      }
      b.append(p(l, "dt", "", u.statement), T);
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
    const C = (Array.isArray(s.locations) ? s.locations : []).filter((T) => typeof T == "string");
    C.length > 0 && b.append(p(l, "dt", "", u.location));
    for (const T of C) {
      const L = p(l, "dd", "afv-location-value");
      L.append(ei(l, T)), b.append(L);
    }
    const P = [d, b], ue = re[i];
    ue.problems.length > 0 && P.push(Ei(l, u, Jt, ue.problems)), ue.findings.length > 0 && P.push(Ni(l, u, ue.findings));
    const fe = s.opens ? Ue(s.opens.package, s.opens.architecture) : -1;
    if (s.opens && fe >= 0) {
      const T = K(l, J(u.openModule, { module: n[fe].module?.identifier ?? "" }), J(u.openModule, { module: n[fe].module?.identifier ?? "" }), "afv-open-module"), L = s.opens.select ?? null;
      T.addEventListener("click", () => f(fe, { select: L, focus: "tree", follow: !1 })), P.push(T);
    }
    H.replaceChildren(...P), H.hidden = !1;
  }, be = (i) => {
    H.hidden || (ne(!1), H.hidden = !0, i && W >= 0 && Q[W].focus({ preventScroll: !0 }));
  };
  let k = null, ye = !1, We = 0;
  const te = () => {
    c.window.clearTimeout(We), We = 0;
  };
  me.push(te);
  const Je = (i, s, d, h = !1) => {
    te(), k && k !== d && k instanceof HTMLElement && k.setAttribute("aria-expanded", "false"), k = d, ye = h;
    const S = Ct(i), E = [p(l, "p", "afv-tip-term afv-reader-text", S)];
    S !== i.value && E.push(p(l, "p", "afv-tip-value afv-reader-text", i.value)), E.push(p(l, "p", i.definition ? "afv-tip-definition afv-reader-text" : "afv-tip-definition afv-tip-none", i.definition ?? u.noDefinition)), V.replaceChildren(...E), V.hidden = !1, d instanceof HTMLElement && d.setAttribute("aria-expanded", "true");
    const C = s.getBoundingClientRect(), P = V.offsetWidth, ue = V.offsetHeight, fe = c.window.innerWidth, T = Math.max(8, Math.min(C.left, fe - P - 8)), L = bi(C, ue, c.window.innerHeight);
    V.style.left = `${Math.round(T)}px`, V.style.top = `${Math.round(L)}px`;
  }, ne = (i) => {
    if (te(), !k) return;
    const s = k;
    k = null, ye = !1, V.hidden = !0, V.replaceChildren(), s instanceof HTMLElement && (s.setAttribute("aria-expanded", "false"), i && s.focus());
  }, bt = (i) => {
    const s = Number(i.dataset.termOf), d = g[s]?.terms?.[Number(i.dataset.use)], h = d ? D[d.term] : void 0;
    return h ? { term: h, node: s } : null;
  };
  y(ce, "pointerover", (i) => {
    const s = i.target.closest?.(".afv-hit-term");
    if (!s || i.pointerType === "touch") return;
    if (k === s) {
      te();
      return;
    }
    if (k && !ye) return;
    const d = bt(s);
    d && (te(), We = c.window.setTimeout(() => Je(d.term, s, s, !0), mi));
  });
  const yt = () => {
    if (!ye) {
      te();
      return;
    }
    te(), We = c.window.setTimeout(() => ne(!1), pi);
  };
  y(ce, "pointerout", (i) => {
    i.target.closest?.(".afv-hit-term") && yt();
  }), y(V, "pointerenter", () => {
    ye && te();
  }), y(V, "pointerleave", yt), y(c.document, "keydown", (i) => {
    i.key !== "Escape" || !k || (i.stopPropagation(), ne(k instanceof HTMLElement && c.root.activeElement === k));
  }), y(c.document, "pointerdown", (i) => {
    if (!k) return;
    const s = i.composedPath()[0] ?? i.target;
    V.contains(s) || s === k || k instanceof HTMLElement && k.contains(s) || ne(!1);
  });
  const ae = (i, s = !1, d = !1, h = !1) => {
    if (!A[i]) return;
    o.selected = g[i].id;
    const S = ai(N, Z, Fe(g, i, A));
    if (S && (Z = S.folded, s || (W = S.row)), Q.forEach((b, E) => b.setAttribute("aria-selected", String(E === S?.row))), Se(), S && St(S.row), we(Ce, Ve(i), 3), wt(i), en(i), se.textContent = "", _ && !h) {
      const b = c.window.location, E = Yt(i) ?? "";
      b.hash !== E && c.window.history.replaceState(null, "", E || `${b.pathname}${b.search}`);
    }
    d && m.onSelect?.({ node: g[i], name: Sn(g, i), view: v }), c.window.requestAnimationFrame(() => {
      Re(), j(Tt(x, Ve(i), I));
    });
  }, tn = (i) => {
    W = i, Se(), Q[i].focus({ preventScroll: !0 }), St(i), j(Tt(x, Ve(N[i].node), I));
  };
  y(X, "keydown", (i) => {
    if (!(W < 0))
      if (ni(i.key)) {
        i.preventDefault();
        const s = ii(N, Z, W, i.key);
        Z = s.folded, tn(s.at);
      } else i.key === "Enter" || i.key === " " ? (i.preventDefault(), ae(N[W].node, !0, !0)) : i.key === "Escape" && (k ? ne(!1) : be(!0));
  }), y(X, "click", (i) => {
    const s = i.target.closest?.("[role=treeitem]");
    if (!s) return;
    const d = Number(s.dataset.row);
    if (i.target.closest(".afv-row-toggle") && he(N, d)) {
      const h = ri(N, Z, d, W);
      Z = h.folded, W = h.at, Se();
      return;
    }
    W = d, s.focus({ preventScroll: !0 }), ae(N[d].node, !0, !0);
  }), y(X, "focusin", (i) => {
    Xe = !0;
    const s = i.target.closest?.("[role=treeitem]");
    s && (W = Number(s.dataset.row)), Se();
  }), y(X, "focusout", () => {
    Xe = !1, we(Me, null, 0);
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
    !R.dragging && Math.hypot(s, d) < hi || (R.dragging || (R.dragging = !0, F.setPointerCapture?.(i.pointerId), F.classList.add("afv-dragging")), j(Oe(x, s, d)), R.x = i.clientX, R.y = i.clientY);
  });
  const vt = (i) => {
    if (!R || R.id !== i.pointerId) return;
    const s = R.dragging;
    if (R = null, F.classList.remove("afv-dragging"), s || i.type === "pointercancel") return;
    const d = i.target, h = d.closest?.(".afv-hit-open");
    if (h) {
      const C = g[Number(h.dataset.open)]?.opens, P = C ? Ue(C.package, C.architecture) : -1;
      if (C && P >= 0) {
        f(P, { select: C.select ?? null, focus: "tree", follow: !1 });
        return;
      }
    }
    const S = d.closest?.(".afv-hit-term"), b = S ? bt(S) : null;
    if (S && b) {
      ae(b.node, !1, !0), Je(b.term, S, S);
      return;
    }
    const E = d.closest?.("[data-node]");
    E && ae(Number(E.dataset.node), !1, !0);
  };
  y(F, "pointerup", vt), y(F, "pointercancel", vt), y(
    F,
    "wheel",
    (i) => {
      const s = i.ctrlKey || i.metaKey;
      if (!s && (!m.wheelPans || ge.scrollHeight > ge.clientHeight)) return;
      i.preventDefault();
      const d = F.getBoundingClientRect(), h = i.deltaMode === 1 ? 16 : i.deltaMode === 2 ? I.height : 1;
      j(s ? ve(x, Math.exp(-i.deltaY * h * 2e-3), { x: i.clientX - d.left, y: i.clientY - d.top }) : Oe(x, -i.deltaX * h, -i.deltaY * h));
    },
    { passive: !1 }
  );
  const Ft = () => ({ x: I.width / 2, y: I.height / 2 });
  y(ht, "click", () => j(ve(x, Le, Ft()))), y(ft, "click", () => j(ve(x, 1 / Le, Ft()))), y(mt, "click", () => j(Qe(Ge, I), !0));
  for (const i of gt)
    y(i.made, "click", () => j(Oe(x, i.dx * I.width * De, i.dy * I.height * De)));
  if (y(oe, "click", () => {
    M.hidden = !M.hidden, o.navigatorHidden = M.hidden, oe.setAttribute("aria-pressed", String(!M.hidden)), c.window.requestAnimationFrame(() => Re());
  }), M.hidden = o.navigatorHidden ?? m.outline === "none", oe.setAttribute("aria-pressed", String(!M.hidden)), ie && $ && ($.id = `${w}glossary`, ie.setAttribute("aria-controls", $.id), $.hidden = o.glossaryHidden, ie.setAttribute("aria-pressed", String(!$.hidden)), y(ie, "click", () => {
    $.hidden = !$.hidden, o.glossaryHidden = $.hidden, ie.setAttribute("aria-pressed", String(!$.hidden)), c.window.requestAnimationFrame(() => Re());
  })), Y) {
    const i = Y;
    y(i, "change", () => {
      const s = Number(i.value);
      s === a || !n[s] || f(s, { select: null, focus: "picker", follow: !1 });
    });
  }
  const Ye = () => ze.setAttribute("aria-pressed", String(c.theme.isDark()));
  if (y(ze, "click", () => {
    c.theme.toggle(), Ye();
  }), me.push(c.theme.watch(Ye)), Ye(), $) {
    const i = p(l, "h2", "afv-glossary-title", u.glossary);
    i.id = `${w}glossary-title`, $.setAttribute("aria-labelledby", i.id);
    const s = p(l, "dl", "afv-glossary-list");
    for (const d of D) {
      const h = Ct(d), S = p(l, "dt", "afv-glossary-term afv-reader-text", h);
      h !== d.value && S.append(" ", p(l, "span", "afv-glossary-value", `(${d.value})`)), s.append(S, p(l, "dd", d.definition ? "afv-reader-text" : "afv-tip-none", d.definition ?? u.noDefinition));
    }
    $.append(i, s);
  }
  const Et = () => {
    if (!_) return;
    const i = _.read(c.window.location.hash);
    if (i === null) return;
    if (typeof i != "string") {
      se.textContent = J(u.noSuchNode, { name: i.missing });
      return;
    }
    const s = g.findIndex((h) => h.id === i), d = s < 0 ? s : Fe(g, s, A);
    if (d >= 0 && !A[d]) {
      se.textContent = J(u.noSuchNode, { name: c.window.location.hash.slice(1) });
      return;
    }
    if (d < 0) {
      const h = Si(n, i);
      h >= 0 && h !== a && f(h, { select: i, focus: null, follow: !1 });
      return;
    }
    ae(d);
  };
  _ && y(c.window, "hashchange", Et);
  const Nt = () => e.classList.toggle("afv-below", m.outline === "below" || m.narrowAt !== null && e.clientWidth <= m.narrowAt), Re = () => {
    Nt();
    const i = { width: Math.max(1, F.clientWidth), height: Math.max(1, F.clientHeight) };
    i.width === I.width && i.height === I.height || (I = i, de && (x = Qe(Ge, I), o.view = x), Ae || $e());
  }, Ze = new ResizeObserver(() => Re());
  Ze.observe(F), Ze.observe(e), me.push(() => Ze.disconnect()), y(c.window, "beforeprint", () => {
    Ae = x;
    const [i, s, d, h] = Ge;
    O.setAttribute("viewBox", `${i} ${s} ${d} ${h}`);
  }), y(c.window, "afterprint", () => {
    Ae && (x = Ae), Ae = null, $e();
  }), Nt(), I = { width: Math.max(1, F.clientWidth), height: Math.max(1, F.clientHeight) };
  const kt = r.keepView === !0 ? o.view : null;
  de = kt === null || o.fitted, x = de ? Qe(Ge, I) : kt, o.view = x, o.fitted = de, $e(), Se();
  const Gt = (i) => {
    const s = Ee(g, i), d = s < 0 ? s : Fe(g, s, A);
    d >= 0 && ae(d, !1, !1, !0);
  }, nn = _ ? c.window.location.hash : "";
  if (r.follow && _ && _.read(nn) !== null) Et();
  else if (r.select !== null) {
    const i = g.findIndex((d) => d.id === r.select), s = i < 0 ? i : Fe(g, i, A);
    s >= 0 && ae(s, !1, !1, r.keepView === !0);
  } else if (r.follow && m.selected !== null) Gt(m.selected);
  else if (!r.follow) {
    se.textContent = "";
    const i = c.window.location;
    _ && i.hash.startsWith(`#${G}.`) && c.window.history.replaceState(null, "", `${i.pathname}${i.search}`);
  }
  return r.focus === "picker" ? Y?.focus() : r.focus === "tree" && W >= 0 && Q[W].focus({ preventScroll: !0 }), {
    teardown: () => {
      for (const i of me.splice(0)) i();
      e.replaceChildren();
    },
    select: Gt,
    clear: () => {
      o.selected = null, Q.forEach((i) => i.setAttribute("aria-selected", "false")), we(Ce, null, 3), wt(null), be(!1);
    }
  };
}
function Fi(e, t, n) {
  const [a, r] = t.map((f) => Number.isFinite(f) ? f : 0), o = e.createElementNS(U, "g");
  o.setAttribute("class", `afv-problem-mark afv-${n}`);
  const c = (f, m) => {
    const l = e.createElementNS(U, f);
    for (const [u, G] of Object.entries(m)) l.setAttribute(u, String(G));
    o.append(l);
  };
  return n === "error" ? (c("circle", { class: "afv-mark-ground", cx: a, cy: r, r: 8 }), c("path", { class: "afv-mark-glyph", d: `M${a - 3.2} ${r - 3.2}L${a + 3.2} ${r + 3.2}M${a + 3.2} ${r - 3.2}L${a - 3.2} ${r + 3.2}` })) : (c("path", { class: "afv-mark-ground", d: `M${a} ${r - 8}L${a + 8.5} ${r + 7}L${a - 8.5} ${r + 7}Z` }), c("path", { class: "afv-mark-glyph", d: `M${a} ${r - 3}L${a} ${r + 1.5}M${a} ${r + 4.2}L${a} ${r + 4.3}` })), o;
}
function Ei(e, t, n, a) {
  const r = p(e, "section", "afv-problems"), o = p(e, "ul", "afv-issue-list");
  for (const c of a) {
    const f = p(e, "li", `afv-problem afv-${c.severity}`), m = Hn(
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
    ), o.append(f);
  }
  return r.append(p(e, "h3", "afv-section-title", t.problems), o), r;
}
function Ni(e, t, n) {
  const a = p(e, "section", "afv-findings"), r = p(e, "ul", "afv-issue-list");
  for (const o of n) {
    const c = p(e, "li", "afv-finding"), f = p(e, "p", "afv-finding-head", J(t.finding, { id: o.id }));
    o.stale === !0 && f.append(" ", p(e, "span", "afv-finding-stale", `(${t.stale})`));
    const m = p(e, "ul", "afv-guidelines");
    for (const l of o.guidelines) {
      if (typeof l?.id != "string") continue;
      const u = p(e, "li", "");
      u.append(p(e, "span", "afv-literal", l.id)), typeof l.title == "string" && l.title !== "" && u.append(" ", p(e, "span", "afv-reader-text", l.title)), m.append(u);
    }
    if (c.append(f, m, p(e, "p", "afv-issue-text afv-reader-text", o.problem)), typeof o.repair == "string" && o.repair !== "") {
      const l = p(e, "dl", "afv-finding-repair");
      l.append(p(e, "dt", "", t.repair), p(e, "dd", "afv-reader-text", o.repair)), c.append(l);
    }
    r.append(c);
  }
  return a.append(p(e, "h3", "afv-section-title", t.findings), r), a;
}
const Dt = "af-diagram", ki = ["src", "view", "show", "highlight", "selected", "outline", "theme", "lang"], Gi = "af-diagram-1.css";
function xi(e) {
  return typeof e == "string" && e.length < 300 && /\.woff2$/i.test(e) && !/[/\\]/.test(e) && !e.startsWith(".");
}
function Ii(e, t) {
  return Array.isArray(e.fonts) ? e.fonts.filter((n) => n && ["sans", "sansJp", "mono"].includes(n.family) && (n.weight === 400 || n.weight === 600) && xi(n.file)).map((n) => ({ ...n, url: new URL(encodeURIComponent(n.file), t).href })) : [];
}
function Ci(e) {
  const t = (n) => `'${n}'`;
  return {
    sans: [t(e.sans), t(e.sansJp), "system-ui", "sans-serif"].join(","),
    mono: [t(e.mono), t(e.sans), t(e.sansJp), "ui-monospace", "monospace"].join(",")
  };
}
function Mi(e) {
  const t = (e ?? "").trim().toLowerCase();
  return t === "below" || t === "none" ? t : "beside";
}
function $i(e) {
  return e === "light" || e === "dark" ? e : null;
}
let et = null;
const tt = /* @__PURE__ */ new Map(), Ot = /* @__PURE__ */ new Map();
let jt = 0, je = 0;
function Vi() {
  return et ??= fetch(new URL(Gi, import.meta.url)).then((e) => {
    if (!e.ok) throw new Error(String(e.status));
    return e.text();
  }).then((e) => {
    const t = new CSSStyleSheet();
    return t.replaceSync(e), t;
  }).catch((e) => {
    throw et = null, e;
  }), et;
}
function Wi(e) {
  let t = tt.get(e);
  return t || (t = fetch(e, { credentials: "same-origin" }).then((n) => n.ok ? n.text() : Promise.reject(new Error(String(n.status)))).then((n) => rn(n)), t.catch(() => tt.delete(e)), tt.set(e, t)), t;
}
function Ri(e, t) {
  const n = Ii(t, import.meta.url), a = n.map((o) => `${o.family} ${o.weight} ${o.url}`).join(`
`);
  let r = Ot.get(a);
  if (!r) {
    je += 1;
    const o = { sans: `af-diagram-${je}-sans`, sansJp: `af-diagram-${je}-sans-jp`, mono: `af-diagram-${je}-mono` }, c = n.map((f) => {
      const m = new FontFace(o[f.family], `url("${f.url}") format("woff2")`, { weight: String(f.weight), style: "normal" });
      return e.fonts.add(m), m.load().catch(() => null);
    });
    r = Promise.all(c).then(() => {
      const { sans: f, mono: m } = Ci(o), l = new CSSStyleSheet();
      return l.replaceSync(`:host{--afv-sans:${f};--afv-mono:${m}}`), l;
    }), Ot.set(a, r);
  }
  return r;
}
class Ti extends HTMLElement {
  // The id too, which names the element in links (DX21).
  static observedAttributes = [...ki, "id"];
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
    super(), this.#i = this.attachShadow({ mode: "open" }), jt += 1, this.#l = `af-diagram-${jt}-`, this.#t = this.ownerDocument.createElement("div"), this.#t.className = "af-viewer", this.#i.append(this.#t);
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
      show: this.hasAttribute("show") ? Mt(this.getAttribute("show")) : null,
      highlight: Mt(this.getAttribute("highlight")),
      selected: this.getAttribute("selected"),
      outline: Mi(this.getAttribute("outline")),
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
        const a = $i(this.getAttribute("theme"));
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
      const o = new URL(a, r.baseURI).href, [c, f] = await Promise.all([Vi(), Wi(o)]);
      if (t !== this.#a) return;
      if (this.#i.adoptedStyleSheets = [c], on(f)) {
        st(this.#t, f, n());
        return;
      }
      const m = await Ri(r, f);
      if (t !== this.#a) return;
      this.#i.adoptedStyleSheets = [c, m], this.#e = yi(this.#t, f, this.#f(), this.#c());
    } catch {
      if (t !== this.#a) return;
      st(this.#t, { refused: "load" }, n());
    }
  }
}
function Li(e = customElements) {
  return e.get(Dt) ? !1 : (e.define(Dt, Ti), !0);
}
Li();
export {
  ki as ATTRIBUTES,
  Ti as AfDiagram,
  Dt as TAG,
  $i as chosenTheme,
  Li as define,
  Ii as fontsOf,
  xi as isFontFile,
  Mi as outlinePlace,
  Ci as stacks
};