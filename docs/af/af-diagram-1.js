const Mn = "af-diagram";
function At(e) {
  return e.module ? `[${e.module}]${e.identifier}` : e.identifier;
}
const B = (e) => typeof e == "object" && e !== null && !Array.isArray(e);
function Nn(e) {
  let t;
  try {
    t = JSON.parse(e);
  } catch {
    return { refused: "format" };
  }
  return !B(t) || t.format !== Mn ? { refused: "format" } : typeof t.version != "number" ? { refused: "format" } : t.version !== 1 ? { refused: "version", version: t.version } : !B(t.drawing) || !Array.isArray(t.nodes) || !Array.isArray(t.outline) ? { refused: "format" } : t;
}
function Fn(e) {
  return "refused" in e;
}
function En(e) {
  return B(e) && B(e.drawing) && Array.isArray(e.nodes) && Array.isArray(e.outline) && typeof e.title == "string";
}
function kn(e) {
  const t = Array.isArray(e.modules) ? e.modules.filter(En) : [];
  return [{ title: e.title, titleParts: e.titleParts, module: e.module, architecture: e.architecture, drawing: e.drawing, nodes: e.nodes, outline: e.outline, edges: e.edges }, ...t];
}
function Gn(e) {
  return Array.isArray(e.legend) ? e.legend.filter((t) => B(t) && typeof t.symbol == "string" && typeof t.group == "string" && B(t.drawing)) : [];
}
function Cn(e) {
  return Array.isArray(e.glossary) ? e.glossary.filter((t) => B(t) && typeof t.value == "string") : [];
}
const In = /* @__PURE__ */ new Set(["goal", "strategy", "solution", "context", "assumption", "justification", "moduleReference", "contractReference", "choice", "neutral", "module", "contract"]);
function $n(e) {
  if (!B(e) || typeof e.name != "string" || !B(e.value)) return null;
  const { type: t, value: n } = e.value;
  return t === "text" && typeof n == "string" ? { name: e.name, value: { type: t, value: n } } : t === "count" && typeof n == "number" && Number.isFinite(n) ? { name: e.name, value: { type: t, value: n } } : null;
}
function Ln(e) {
  return !B(e) || typeof e.id != "string" ? null : {
    id: e.id,
    ...typeof e.identifier == "string" ? { identifier: e.identifier } : {},
    ...typeof e.kind == "string" && In.has(e.kind) ? { kind: e.kind } : {}
  };
}
function Rn(e) {
  return Array.isArray(e.problems) ? e.problems.map((t) => !B(t) || typeof t.code != "string" || t.severity !== "error" && t.severity !== "warning" || !Array.isArray(t.arguments) || !Array.isArray(t.elements) ? null : {
    code: t.code,
    severity: t.severity,
    ...typeof t.requirement == "string" ? { requirement: t.requirement } : {},
    arguments: t.arguments.map($n).filter((n) => n !== null),
    elements: t.elements.map(Ln).filter((n) => n !== null)
  }) : [];
}
function Tn(e) {
  return Array.isArray(e.findings) ? e.findings.map(
    (t) => B(t) && typeof t.id == "string" && typeof t.problem == "string" && Array.isArray(t.guidelines) ? t : null
  ) : [];
}
function Vn(e, t, n) {
  const i = (c, f) => Array.isArray(c) ? c.map((h) => Number.isInteger(h) ? f[h] : null).filter((h) => h != null) : [], o = { problems: i(e.problems, t), findings: i(e.findings, n) }, r = o.problems.some((c) => c.severity === "error") ? "error" : o.problems.length > 0 || o.findings.length > 0 ? "warning" : null;
  return { ...o, worst: r };
}
function _t(e) {
  return e.name?.trim() || e.value;
}
function Kt(e) {
  return e.name?.trim() ? e.nameLanguage : yt;
}
const yt = "";
function J(e, t) {
  return t === null ? e.setAttribute("lang", Wn) : typeof t == "string" && e.setAttribute("lang", t.replace(/_/g, "-")), e;
}
const Wn = "en";
function Xt({ title: e, titleParts: t }) {
  return Array.isArray(t) && t.every((i) => B(i) && typeof i.text == "string") && t.map((i) => i.text).join("") === e ? t : [{ text: typeof e == "string" ? e : "" }];
}
function Dn(e, t = []) {
  const n = t.filter((r) => Number.isInteger(r.start) && Number.isInteger(r.end) && r.start >= 0 && r.end > r.start && r.end <= e.length).sort((r, c) => r.start - c.start), i = [];
  let o = 0;
  for (const r of n)
    r.start < o || (r.start > o && i.push(e.slice(o, r.start)), i.push({ use: r, text: e.slice(r.start, r.end) }), o = r.end);
  return o < e.length && i.push(e.slice(o)), i;
}
function On(e) {
  const t = /* @__PURE__ */ new Set(), n = [];
  for (const i of e)
    for (const o of i.nodes)
      t.has(o.id) || (t.add(o.id), n.push(o));
  return n;
}
function wt(e, t) {
  if (t === "") return -1;
  const n = e.map((o, r) => ({ node: o, index: r })).filter(({ node: o, index: r }) => o.identifier.trim() === t && e.findIndex((c) => c.id === o.id) === r);
  if (n.length === 1) return n[0].index;
  const i = n.filter(({ node: o }) => !o.away);
  return i.length === 1 ? i[0].index : -1;
}
function Pn(e, t) {
  const n = t[0]?.nodes ?? [], i = t.length > 1 ? On(t) : n, o = (c) => {
    const f = c.startsWith("#") ? c.slice(1) : c, h = `${e}.`;
    if (!f.startsWith(h)) return null;
    let s;
    try {
      s = decodeURIComponent(f.slice(h.length));
    } catch {
      return { missing: f.slice(h.length) };
    }
    const u = wt(i, s);
    if (u >= 0) return i[u].id;
    const y = wt(n, s);
    return y >= 0 ? n[y].id : i.find((A) => A.id === s)?.id ?? { missing: s };
  };
  return { read: o, write: (c) => {
    const f = i.find((h) => h.id === c);
    if (!f) return null;
    for (const h of [f.identifier.trim(), c]) {
      if (h === "") continue;
      const s = `#${e}.${encodeURIComponent(h)}`;
      if (o(s) === c) return s;
    }
    return null;
  } };
}
function Te(e, t) {
  const n = t.trim();
  if (n === "") return -1;
  const i = wt(e, n);
  if (i >= 0) return i;
  const o = e.findIndex((r) => r.module !== void 0 && At(r) === n);
  return o >= 0 ? o : e.findIndex((r) => r.id === n);
}
function jn(e, t) {
  const n = e[t], i = n.identifier.trim();
  return i !== "" && e[Te(e, i)]?.id === n.id ? i : n.id;
}
function Yt(e) {
  return (e ?? "").split(/[\s,]+/).filter(Boolean);
}
function Ke(e, t) {
  const n = e[t]?.id;
  return e.flatMap((i, o) => i.id === n ? [o] : []);
}
function $e(e, t, n) {
  return Ke(e, t).find((i) => n[i]) ?? t;
}
function Bn(e, t) {
  if (t === null) return e.map(() => !0);
  const n = e.map(() => !1);
  for (const r of t) {
    const c = Te(e, r);
    if (!(c < 0))
      for (const f of Ke(e, c)) n[f] = !0;
  }
  const i = new Set(e.filter((r, c) => n[c] && r.copyUnder === void 0).map((r) => r.id)), o = e.map((r, c) => n[c] && (r.copyUnder === void 0 || i.has(r.copyUnder)));
  return e.forEach((r, c) => {
    if (!n[c] || r.copyUnder === void 0) return;
    const f = Ke(e, c);
    f.some((h) => o[h]) || (o[f[0]] = !0);
  }), o;
}
function Un(e, t, n, i) {
  if (!Array.isArray(e) || e.length !== t) return Array.from({ length: t }, () => !0);
  const o = /* @__PURE__ */ new Map(), r = /* @__PURE__ */ new Map();
  n.forEach((s, u) => {
    s.copyUnder === void 0 ? o.set(s.id, i[u]) : r.set(s.id, (r.get(s.id) ?? /* @__PURE__ */ new Map()).set(s.copyUnder, i[u]));
  });
  const c = (s, u) => r.get(s)?.get(u) ?? o.get(s), f = e.map((s) => !s.toRelationship && o.get(s.from) === !0 && c(s.to, s.from) === !0), h = /* @__PURE__ */ new Map();
  e.forEach((s, u) => {
    h.has(s.relationship) || h.set(s.relationship, u);
  });
  for (let s = !0; s; )
    s = !1, e.forEach((u, y) => {
      if (f[y] || !u.toRelationship) return;
      const A = h.get(u.to);
      o.get(u.from) === !0 && A !== void 0 && f[A] && (f[y] = !0, s = !0);
    });
  return f;
}
function Hn(e, t, n = []) {
  if (t.every(Boolean)) return [...e];
  const i = [], o = [];
  for (const r of e) {
    const c = r.node < n.length ? $e(n, r.node, t) : r.node;
    if (t[c]) {
      for (; o.length > 0 && o[o.length - 1] >= r.level; ) o.pop();
      i.push({ ...r, node: c, level: o.length + 1 }), o.push(r.level);
    }
  }
  return i;
}
const zn = 40, qn = 200;
function Jn(e, t, n) {
  return t && n - t.at >= 0 && n - t.at < qn ? t.device : e.deltaMode !== 0 || e.deltaX === 0 && Math.abs(e.deltaY) >= zn ? "mouse" : "touchpad";
}
function _n(e, t, n, i) {
  return e.ctrlKey || e.metaKey || e.shiftKey || e.deltaY === 0 ? i : { device: t, at: n };
}
function Kn(e, t, n) {
  if (e.ctrlKey || e.metaKey || t === "mouse" && !e.shiftKey && e.deltaY !== 0) {
    const r = Math.max(-50, Math.min(50, e.deltaY * n));
    return { kind: "zoom", factor: Math.exp(-r * 0.01) };
  }
  let i = e.deltaX * n, o = e.deltaY * n;
  return e.shiftKey && i === 0 && ([i, o] = [o, 0]), { kind: "pan", dx: -i, dy: -o };
}
function Xn(e) {
  return e.join(", ");
}
const Zt = 160, Yn = 120, Qt = typeof Intl.Segmenter == "function" ? new Intl.Segmenter(void 0, { granularity: "sentence" }) : null, en = typeof Intl.Segmenter == "function" ? new Intl.Segmenter(void 0, { granularity: "grapheme" }) : null;
function Zn(e) {
  return e.split(/\r\n|[\r\n\u2028\u2029\u0085]/).find((t) => t.trim() !== "")?.trim() ?? "";
}
const Qn = /(?:(?:^|[\s(])(?:[Ee]\.[Gg]|[Ii]\.[Ee]|[Cc]f|[Vv]iz|[Vv]s|Mr|Mrs|Ms|Dr|Rev)|^(?:[0-9]+|[A-Za-z]))\.$/;
function ei(e) {
  const t = Zn(e);
  if (Qt === null) return t;
  let n = "";
  for (const { segment: i } of Qt.segment(t))
    if (n += i, !Qn.test(n.trimEnd())) break;
  return n.trim();
}
function ti(e) {
  return en === null ? [...e] : Array.from(en.segment(e), (t) => t.segment);
}
function ni(e) {
  const t = ei(e), n = ti(t);
  if (n.length <= Zt) return t;
  const i = n.slice(0, Zt - 1);
  let o = -1;
  for (let r = i.length - 1; r >= Yn; r -= 1)
    if (/^\s$/u.test(i[r])) {
      o = r;
      break;
    }
  return `${(o >= 0 ? i.slice(0, o) : i).join("").trimEnd()}…`;
}
const ii = 57344, Xe = 57345, ai = 57355, [un, oi, ri, fn] = [ii, Xe, Xe + 9, ai].map((e) => String.fromCharCode(e)), si = new RegExp(`${un}([${oi}-${ri}]+)${fn}`);
function hn(e) {
  return un + String(e).replace(/\d/g, (t) => String.fromCharCode(Xe + Number(t))) + fn;
}
function li(e) {
  return e.split(si).map((t, n) => n % 2 === 0 ? t : Number([...t].map((i) => i.charCodeAt(0) - Xe).join("")));
}
function gn(e, t) {
  return li(e).map((n) => typeof n == "string" ? n : t[n]?.text ?? hn(n)).join("");
}
const ci = {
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
  "AF-REG-003": "The resource “{name}” is cited by nothing.",
  "AF-LANG-001": "The case has texts with no language, so they are treated as English.",
  "AF-REG-003-id": "A resource ({a}) is cited by nothing.",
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
}, di = {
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
  "AF-REG-003": "リソース「{name}」はどこからも引用されていません。",
  "AF-LANG-001": "ケースに言語のないテキストがあるため、英語として扱っています。",
  "AF-REG-003-id": "リソース（{a}）はどこからも引用されていません。",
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
}, ui = {
  en: "libSACM reported a finding about the file.",
  ja: "libSACM がファイルについて指摘しました。"
}, St = {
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
}, bt = { en: ", ", ja: "、" }, fi = { en: "with no name", ja: "（名前なし）" }, hi = {
  en: { identifier: "ID", name: "name", statement: "description" },
  ja: { identifier: "ID", name: "名前", statement: "説明" }
}, gi = {
  en: { identifier: "identifier", version: "version", intent: "intent", applicability: "applicability", consequences: "consequences" },
  ja: { identifier: "識別子", version: "バージョン", intent: "意図", applicability: "適用可能性", consequences: "結果" }
};
function pi(e, t) {
  return e.split(" ").filter(Boolean).map((n) => hi[t][n] ?? n).join(bt[t]);
}
const mi = /* @__PURE__ */ new Set(["error", "message", "reason", "detail", "label"]);
function He(e, t) {
  return e.identifier === null ? e.id : e.kind ? `${St[t][e.kind]} ${e.identifier}` : e.identifier;
}
function Ai(e, t) {
  const { text: n, quoted: i } = yi(e, t);
  return gn(n, i);
}
function yi(e, t) {
  const n = t === "ja" ? di : ci, [i, o, r] = e.elements, c = [], f = (A) => e.arguments.find((v) => v.name === A)?.value.value, h = (A) => {
    const v = e.arguments.find((S) => S.name === A), m = String(v?.value.value ?? "");
    return v?.language === void 0 || m === "" ? m : (c.push({ text: m, language: v.language }), hn(c.length - 1));
  }, s = f("end"), u = wi(e, s !== void 0), y = n[u];
  if (y !== void 0) {
    const A = {
      a: i ? He(i, t) : "",
      b: o ? He(o, t) : "",
      // The lower end of a line part of its own confidence argument (AF-GSN-035).
      c: r ? He(r, t) : "",
      kindA: St[t][i?.kind ?? "neutral"],
      kindB: St[t][o?.kind ?? "neutral"],
      all: e.elements.map((m) => He(m, t)).join(bt[t]),
      identifier: i?.identifier ?? i?.id ?? "",
      end: s === void 0 ? "" : String(s),
      text: h("text"),
      name: h("name"),
      count: String(e.elements.length),
      // What libSACM's validation lists at most, in bytes, as MiB (SACM-SEC-004).
      limit: `${Math.round(Number(f("max") ?? 0) / 1048576)} MiB`,
      // A review finding (FI10): its id, and its problem's first line, which
      // the core gives, said as its summary, as the Review tab's row says it (#1031).
      finding: String(f("finding") ?? ""),
      problem: ni(String(f("problem") ?? "")),
      // The agent that filed it, if one did (FI5).
      // One with no name, which the core stamps blank (#965), as one.
      client: String(f("client") ?? "").trim() === "" ? fi[t] : String(f("client")),
      // An away element's own texts that differ (AF-GSN-015).
      differs: pi(String(f("differs") ?? ""), t),
      // The module that does not publish what an away element cites (AF-GSN-016).
      module: String(f("module") ?? ""),
      // The contract module whose top away goal cites a supported goal (AF-GSN-026).
      contract: String(f("contract") ?? ""),
      // A pattern's token, and the tokens a concrete node uses (AF-GSN-027 to 029).
      token: String(f("token") ?? ""),
      // The branch a location of a piece of evidence is on (EV.8, #998).
      branch: String(f("branch") ?? ""),
      tokens: String(f("tokens") ?? "").split(" {").map((m, S) => S === 0 ? m : `{${m}`).join(bt[t]),
      // What the pattern lacks (AF-GSN-031, AF-GSN-032).
      topic: gi[t][String(f("topic") ?? "")] ?? String(f("topic") ?? "")
    }, v = y.replace(/\{(\w+)\}/g, (m, S) => A[S] ?? `{${S}}`);
    return e.code.startsWith("SACM-") && e.code !== "SACM-SEC-004" ? { text: tn(gn(v, c), e), quoted: [] } : { text: v, quoted: c };
  }
  return { text: tn(ui[t], e), quoted: [] };
}
function wi(e, t) {
  const n = e.elements.length > 1;
  return (e.code === "AF-GSN-001" || e.code === "AF-GSN-025") && !n ? `${e.code}-self` : e.code === "AF-GSN-007" && n ? "AF-GSN-007-many" : e.code === "AF-GSN-027" && n ? "AF-GSN-027-many" : e.code === "AF-GSN-033" && e.arguments.some((i) => i.name === "tokens" && String(i.value.value).includes(" {")) ? "AF-GSN-033-many" : e.code === "AF-GSN-030" ? e.elements.length === 0 ? "AF-GSN-030-none" : n ? "AF-GSN-030-many" : e.code : e.code === "AF-GSN-034" && e.arguments.some((i) => i.name === "line") ? n ? "AF-GSN-034-line" : "AF-GSN-034-challenge" : e.code === "AF-VIEW-009" && t ? "AF-VIEW-009-end" : e.code === "AF-REG-003" && !e.arguments.some((i) => i.name === "name") ? "AF-REG-003-id" : e.code === "check-evidence-state-fixed" && e.arguments.some((i) => i.name === "branch") ? "check-evidence-state-fixed-branch" : (e.code === "AF-REVIEW-101" || e.code === "AF-REVIEW-102") && e.arguments.some((i) => i.name === "client") ? `${e.code}-agent` : e.code;
}
function tn(e, t) {
  const n = t.arguments.filter((i) => !mi.has(i.name)).filter((i) => i.value.type === "count" || i.value.value.length <= 80).map((i) => `${i.name}: ${String(i.value.value)}`);
  return n.length > 0 ? `${e} (${Xn(n)})` : e;
}
const Si = "http://www.w3.org/2000/svg", bi = "http://www.w3.org/XML/1998/namespace", vi = /* @__PURE__ */ new Set(["svg", "g", "title", "desc", "rect", "circle", "ellipse", "line", "polyline", "polygon", "path", "text", "tspan"]);
function xi(e) {
  const t = e.toLowerCase();
  return t.startsWith("on") || t === "style" || t === "href" || t === "xmlns" ? !1 : t.includes(":") ? t === "xml:lang" || t === "xml:space" : /^[a-z][a-z0-9-]*$/.test(t);
}
function Mi(e) {
  return vi.has(e);
}
const Ni = /* @__PURE__ */ new Set(["aria-labelledby", "aria-describedby"]);
function vt(e, t, n) {
  if (!Mi(t.name)) return null;
  const i = e.createElementNS(Si, t.name);
  for (const [o, r] of Object.entries(t.attributes))
    xi(o) && (o === "id" ? i.setAttribute("id", n + r) : Ni.has(o) ? i.setAttribute(o, r.split(/\s+/).filter(Boolean).map((c) => n + c).join(" ")) : o.startsWith("xml:") ? i.setAttributeNS(bi, o, r) : i.setAttribute(o, r));
  for (const o of t.children)
    if (typeof o == "string") i.append(e.createTextNode(o));
    else {
      const r = vt(e, o, n);
      r && i.append(r);
    }
  return i;
}
const Fi = /* @__PURE__ */ new Set(["https:", "http:", "mailto:"]);
function Ei(e) {
  if (e === "" || /[\u0000-\u0020\u007f-\u009f\u00a0\u1680\u2000-\u200f\u2028-\u202f\u205f-\u206f\u3000\ufeff\\]/.test(e)) return null;
  let t;
  try {
    t = new URL(e);
  } catch {
    return null;
  }
  return !Fi.has(t.protocol) || !e.startsWith(t.protocol) ? null : t.protocol === "mailto:" ? t.pathname !== "" ? t.href : null : !e.startsWith(`${t.protocol}//`) || t.hostname === "" || t.username !== "" || t.password !== "" ? null : t.href;
}
function ki(e, t) {
  const n = Ei(t);
  if (n === null) {
    const o = e.createElement("span");
    return o.className = "afv-location afv-reader-text", o.textContent = t, o;
  }
  const i = e.createElement("a");
  return i.className = "afv-location afv-reader-text", i.href = n, i.rel = "noopener noreferrer", n.startsWith("mailto:") || (i.target = "_blank"), i.textContent = t, i;
}
const Gi = 10, Ci = 1;
function Ii(e, t) {
  return e + Ci <= Gi * t + 1e-9;
}
function nn(e, t) {
  const n = e.length;
  let i = 0;
  for (let c = 0; c < n; c += 1) {
    const f = e[c], h = e[(c + 1) % n];
    i += f.x * h.y - h.x * f.y;
  }
  const o = i >= 0 ? 1 : -1, r = e.map((c, f) => {
    const h = e[(f + 1) % n], s = Math.hypot(h.x - c.x, h.y - c.y) || 1, u = { x: (h.y - c.y) / s * o, y: -(h.x - c.x) / s * o };
    return { a: { x: c.x + u.x * t, y: c.y + u.y * t }, b: { x: h.x + u.x * t, y: h.y + u.y * t } };
  });
  return r.map((c, f) => {
    const h = r[(f + n - 1) % n], s = { x: h.b.x - h.a.x, y: h.b.y - h.a.y }, u = { x: c.b.x - c.a.x, y: c.b.y - c.a.y }, y = s.x * u.y - s.y * u.x;
    if (Math.abs(y) < 1e-9) return c.a;
    const A = ((c.a.x - h.a.x) * u.y - (c.a.y - h.a.y) * u.x) / y;
    return { x: h.a.x + s.x * A, y: h.a.y + s.y * A };
  });
}
function $i(e) {
  return (Math.max(1, e) / 2 + 1 + 0.5) / e;
}
const Le = { width: 2, gap: 2 }, an = 8, x = (e) => String(Math.round(e * 1e3) / 1e3), pn = (e) => e.trim().split(/\s+/).map((t) => t.split(",").map(Number)).map(([t, n]) => ({ x: t, y: n })), ht = (e) => e.map((t) => `${x(t.x)},${x(t.y)}`).join(" ");
function Li(e) {
  const t = (e.match(/-?\d+(?:\.\d+)?(?:e-?\d+)?/gi) ?? []).map(Number), n = [];
  for (let i = 0; i + 1 < t.length; i += 2) n.push({ x: t[i], y: t[i + 1] });
  return n;
}
function Ri(e, t) {
  const n = e.findIndex((r) => r.x > t);
  if (n < 0) return null;
  const i = e.length, o = [];
  for (let r = 0; r < i; r += 1) {
    const c = e[(n + r) % i], f = e[(n + r + 1) % i], [h, s] = [c.x <= t, f.x <= t];
    if (h && o.push(c), h !== s) {
      const u = (t - c.x) / (f.x - c.x);
      o.push({ x: t, y: c.y + (f.y - c.y) * u });
    }
  }
  return o;
}
function Re(e, t, n) {
  return e * n > an && t * n > an && Ii(Math.max(1, n) / 2 + 1 + 1, n);
}
function Ti(e, t, n) {
  let [i, o, r, c] = [e[0], e[1], e[0] + e[2], e[1] + e[3]], f = Math.max(1, n) / 2;
  for (const s of t)
    if (s.ring) {
      for (const u of s.tag === "polygon" ? pn(s.attributes.points) : Li(s.attributes.d))
        i = Math.min(i, u.x), o = Math.min(o, u.y), r = Math.max(r, u.x), c = Math.max(c, u.y);
      f = Math.max(f, Le.width / 2);
    }
  const h = (f + 3 + 1) / n;
  return [i - h, o - h, r - i + 2 * h, c - o + 2 * h];
}
function Vi(e, t, n, i, o = null) {
  if (e !== "rect" && e !== "ellipse" && e !== "polygon" && e !== "path") return [];
  const r = (y) => Number(t(y) ?? "NaN"), c = e === "rect" ? ["x", "y", "width", "height", "rx", "ry"] : e === "ellipse" ? ["cx", "cy", "rx", "ry"] : e === "polygon" ? ["points"] : ["d"], f = { tag: e, attributes: {} };
  for (const y of c) {
    const A = t(y);
    A !== null && (f.attributes[y] = A);
  }
  const h = n.split(/\s+/), s = $i(i);
  if (e === "polygon") {
    const y = pn(t("points") ?? "");
    if (y.length < 3 || y.some((m) => !Number.isFinite(m.x) || !Number.isFinite(m.y))) return [f];
    if (h.includes("af-choice")) {
      const m = (Math.max(1, i) / 2 + Le.gap + Le.width / 2) / i, S = nn(y, m), M = o === null ? null : Ri(S, o - (Le.gap + Le.width / 2) / i);
      return M === null ? [{ tag: "polygon", attributes: { points: ht(S) }, ring: !0 }] : M.length < 2 ? [] : [{ tag: "path", attributes: { d: `M${ht(M).replaceAll(" ", "L")}` }, ring: !0 }];
    }
    const A = y.map((m) => m.x), v = y.map((m) => m.y);
    return Re(Math.max(...A) - Math.min(...A), Math.max(...v) - Math.min(...v), i) ? [f, { tag: "polygon", attributes: { points: ht(nn(y, -s)) } }] : [{ ...f, heavy: !0 }];
  }
  if (e === "rect") {
    const [y, A, v, m] = ["x", "y", "width", "height"].map(r), S = h.includes("af-neutral");
    if (![y, A, v, m].every(Number.isFinite)) return [];
    if (!Re(v, m, i)) return [{ ...f, heavy: !0, ...S ? { dashed: !0 } : {} }];
    const M = { tag: "rect", attributes: { x: x(y + s), y: x(A + s), width: x(v - 2 * s), height: x(m - 2 * s) } }, L = r("rx");
    if (Number.isFinite(L)) {
      const se = r("ry");
      M.attributes.rx = x(Math.max(0, L - s)), M.attributes.ry = x(Math.max(0, (Number.isFinite(se) ? se : L) - s));
    }
    return S ? [{ ...M, dashed: !0 }] : [f, M];
  }
  if (e === "ellipse") {
    const [y, A, v, m] = ["cx", "cy", "rx", "ry"].map(r);
    return [y, A, v, m].every(Number.isFinite) ? Re(2 * v, 2 * m, i) ? [f, { tag: "ellipse", attributes: { cx: x(y), cy: x(A), rx: x(v - s), ry: x(m - s) } }] : [{ ...f, heavy: !0 }] : [];
  }
  const u = Wi(t("d") ?? "", s, i);
  return u ? [f, { tag: "path", attributes: { d: u } }] : [{ ...f, heavy: !0 }];
}
function Wi(e, t, n) {
  const i = (e.match(/-?\d+(?:\.\d+)?(?:e-?\d+)?/gi) ?? []).map(Number), o = (e.match(/A/gi) ?? []).length;
  if (o === 2 && i.length === 22) {
    const [r, c, f, h, s] = [i[0], i[2], i[8], i[16], i[19]];
    if (!Re(h - r, s - f, n)) return null;
    const [u, y, A, v] = [r + t, f + t, h - t, s - t], m = Math.max(0, c - t);
    return `M${x(u)},${x(y + m)}A${x(m)},${x(m)} 0 0 1 ${x(u + m)},${x(y)}L${x(A - m)},${x(y)}A${x(m)},${x(m)} 0 0 1 ${x(A)},${x(y + m)}L${x(A)},${x(v)}L${x(u)},${x(v)}Z`;
  }
  if (o === 1 && i.length === 13) {
    const [r, c, f, h, s] = [i[0], i[1], i[3], i[7], i[10]];
    if (!Re(h - r, s - (c - f), n)) return null;
    const [u, y, A] = [r + t, h - t, s - t], v = Math.max(0, f - t);
    return `M${x(u)},${x(c)}A${x((y - u) / 2)},${x(v)} 0 0 1 ${x(y)},${x(c)}L${x(y)},${x(A)}L${x(u)},${x(A)}Z`;
  }
  return null;
}
function Se(e, t) {
  return !e[t].reference && t + 1 < e.length && e[t + 1].level > e[t].level;
}
function Ye(e, t) {
  for (let n = t - 1; n >= 0; n--) if (e[n].level < e[t].level) return n;
  return null;
}
function Nt(e, t) {
  const n = [];
  let i = 1 / 0;
  return e.forEach((o, r) => {
    o.level > i || (i = 1 / 0, n.push(r), t.has(r) && Se(e, r) && (i = o.level));
  }), n;
}
function mn(e, t, n) {
  let i = null;
  for (let o = Ye(e, n); o !== null; o = Ye(e, o))
    t.has(o) && (i ??= new Set(t), i.delete(o));
  return i ?? t;
}
function Di(e, t) {
  const n = Ye(e, t), i = e[t].level;
  let o = 0, r = 0;
  for (let c = n === null ? 0 : n + 1; c < e.length && !(n !== null && e[c].level <= e[n].level); c++)
    e[c].level === i && (r += 1, c <= t && (o += 1));
  return { position: o, size: r };
}
function Oi(e) {
  return ["ArrowDown", "ArrowUp", "ArrowRight", "ArrowLeft", "Home", "End"].includes(e);
}
function Pi(e, t, n, i) {
  const o = mn(e, t, n), r = Nt(e, o), c = r.indexOf(n);
  switch (i) {
    case "ArrowDown":
      return { at: r[Math.min(c + 1, r.length - 1)] ?? n, folded: o };
    case "ArrowUp":
      return { at: r[Math.max(c - 1, 0)] ?? n, folded: o };
    case "Home":
      return { at: r[0] ?? n, folded: o };
    case "End":
      return { at: r[r.length - 1] ?? n, folded: o };
    case "ArrowRight": {
      if (!Se(e, n)) return { at: n, folded: o };
      if (o.has(n)) {
        const f = new Set(o);
        return f.delete(n), { at: n, folded: f };
      }
      return { at: n + 1, folded: o };
    }
    case "ArrowLeft":
      return Se(e, n) && !o.has(n) ? { at: n, folded: new Set(o).add(n) } : { at: Ye(e, n) ?? n, folded: o };
  }
}
function ji(e, t, n) {
  const i = e.findIndex((o) => o.node === n && !o.reference);
  return i < 0 ? null : { row: i, folded: mn(e, t, i) };
}
function Bi(e, t, n, i) {
  if (!Se(e, n)) return { at: i, folded: t };
  const o = new Set(t);
  return o.has(n) ? o.delete(n) : o.add(n), { at: i >= 0 && !Nt(e, o).includes(i) ? n : i, folded: o };
}
const Ui = 0.05, Hi = 4, ze = 1.25, qe = 0.2;
function gt(e, t, n = 16) {
  const [i, o, r, c] = e, f = { width: Math.max(1, t.width - 2 * n), height: Math.max(1, t.height - 2 * n) }, h = Math.min(f.width / Math.max(1, r), f.height / Math.max(1, c), 1);
  return {
    x: i + r / 2 - t.width / 2 / h,
    y: o + c / 2 - t.height / 2 / h,
    scale: h
  };
}
function Ie(e, t, n) {
  const i = Math.min(Hi, Math.max(Math.min(Ui, e.scale), e.scale * t)), o = e.x + n.x / e.scale, r = e.y + n.y / e.scale;
  return { x: o - n.x / i, y: r - n.y / i, scale: i };
}
function Je(e, t, n) {
  return { ...e, x: e.x - t / e.scale, y: e.y - n / e.scale };
}
function on(e, t, n, i = 24) {
  const [o, r, c, f] = t, h = i / e.scale, s = n.width / e.scale, u = n.height / e.scale, y = (A, v, m, S) => v + 2 * h > S ? A + v / 2 - S / 2 : A - h < m ? A - h : A + v + h > m + S ? A + v + h - S : m;
  return { ...e, x: y(o, c, e.x, s), y: y(r, f, e.y, u) };
}
const zi = (e) => Math.round(e * 100) / 100;
function qi(e, t) {
  return [e.x, e.y, t.width / e.scale, t.height / e.scale].map(zi).join(" ");
}
const Ji = {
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
  // The Legend (#1320): the app's words for each symbol (src/i18n/messages.ts), by its code.
  legend: "Legend",
  legendGroupElements: "Elements",
  legendGroupRelationships: "Relationships",
  legendGroupDecorators: "Decorators",
  legendGroupModules: "Modules",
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
  legendSupportedBy: "Supported by",
  legendSupportedByMeaning: "The element at the arrow supports the claim.",
  legendInContextOf: "In context of",
  legendInContextOfMeaning: "The claim is read in the context at the arrow.",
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
  legendAssuranceClaimPoint: "Assurance claim point (ACP)",
  legendAssuranceClaimPointMeaning: "Where a confidence argument is attached.",
  legendChallenge: "Challenge",
  legendChallengeMeaning: "Counter-evidence or a counter goal against what it points at.",
  legendDefeated: "Defeated",
  legendDefeatedMeaning: "No longer valid: a challenge of it holds."
}, An = {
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
  legendSupportedBy: "サポート関係",
  legendSupportedByMeaning: "矢の先の要素が主張を支える。",
  legendInContextOf: "コンテキスト関係",
  legendInContextOfMeaning: "矢の先を文脈として主張を読む。",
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
  legendAssuranceClaimPoint: "保証主張点（ACP）",
  legendAssuranceClaimPointMeaning: "確信論証を結びつける箇所。",
  legendChallenge: "異議",
  legendChallengeMeaning: "矢の先に対する反証や反論ゴール。",
  legendDefeated: "反駁済み",
  legendDefeatedMeaning: "それへの異議が成り立ち、もはや有効でない。"
};
function yn(e) {
  return Ft(e) === "ja" ? An : Ji;
}
function Ft(e) {
  return e.toLowerCase().split("-")[0] === "ja" ? "ja" : "en";
}
function re(e, t) {
  return e.replace(/\{(\w+)\}/g, (n, i) => i in t ? String(t[i]) : n);
}
function xt(e, t) {
  const n = e[t.kind] ?? e.neutral;
  return t.away ? re(e.away, { kind: e === An ? n : n.toLowerCase() }) : n;
}
function _i(e, t, n = null) {
  const i = [
    t.defeated ? e.defeated : null,
    t.undeveloped ? e.undeveloped : null,
    t.supportedByContract ? e.supportedByContract : null,
    t.uninstantiated ? e.uninstantiated : null,
    n === "error" ? e.error : n === "warning" ? e.warning : null
  ].filter(Boolean), o = xt(e, t);
  return i.length > 0 ? `${o} (${i.join(e.listSeparator)})` : o;
}
function Ki(e) {
  if (e.label !== void 0) return e.label;
  const n = (e.name && e.name.trim() !== "" && e.name.trim() !== e.identifier.trim() ? e.name : null) || e.statement || "";
  return n.trim() === e.identifier.trim() ? "" : n;
}
function Xi(e, t, n) {
  const i = (h) => h.charAt(0).toUpperCase() + h.slice(1), o = e, r = o[`legend${i(t)}`], c = o[`legend${i(t)}Meaning`], f = o[`legendGroup${i(n)}`];
  return r && c && f ? { name: r, meaning: c, group: f } : null;
}
const _ = "http://www.w3.org/2000/svg", Yi = 4, Zi = 300, Qi = 300;
function p(e, t, n, i) {
  const o = e.createElement(t);
  return n && (o.className = n), i !== void 0 && (o.textContent = i), o;
}
function X(e, t, n, i) {
  const o = p(e, "button", `afv-button ${i}`, n);
  return o.type = "button", o.setAttribute("aria-label", t), o.title = t, o;
}
function rn(e, t, n, i, o) {
  return n.definition ? J(p(e, t, `${i}afv-reader-text`, n.definition), n.definitionLanguage) : p(e, t, `${i}afv-tip-none`, o.noDefinition);
}
function Mt(e, t, n) {
  const i = yn(n);
  e.lang = Ft(n);
  const o = t.refused === "version" ? re(i.refusedVersion, { version: t.version }) : t.refused === "load" ? i.refusedLoad : i.refusedFormat;
  e.replaceChildren(p(e.ownerDocument, "p", "afv-refused", o));
}
function ea(e, t) {
  const n = t.documentElement, i = e.matchMedia?.("(prefers-color-scheme: dark)"), o = /* @__PURE__ */ new Set(), r = () => n.dataset.theme ? n.dataset.theme === "dark" : i?.matches ?? !1;
  return {
    isDark: r,
    toggle: () => {
      n.dataset.theme = r() ? "light" : "dark";
      for (const c of o) c();
    },
    watch: (c) => (o.add(c), i?.addEventListener("change", c), () => {
      o.delete(c), i?.removeEventListener("change", c);
    })
  };
}
function ta(e, t) {
  return { window: e, document: t, root: t, theme: ea(e, t) };
}
function sn(e, t) {
  if (t === null || t.trim() === "") return -1;
  const n = t.trim(), i = (r) => r.module !== void 0 && (r.module.identifier === n || r.module.id === n), o = e.findIndex((r) => i(r) && r.architecture !== !0);
  return o >= 0 ? o : e.findIndex(i);
}
function na(e, t, n = !1) {
  return e.findIndex((i) => i.module?.id === t && i.architecture === !0 === n);
}
function ia(e, t) {
  const n = e.map((o, r) => ({ view: o, index: r })).filter(({ view: o }) => o.nodes.some((r) => r.id === t));
  return (n.find(({ view: o }) => o.module && o.nodes.some((r) => r.id === t && r.opens?.select !== t)) ?? n.find(({ view: o }) => o.module) ?? n[0])?.index ?? -1;
}
function aa(e, t, n) {
  const i = e.bottom + 6;
  if (i + t <= n - 8) return i;
  const o = e.top - t - 6;
  return o >= 8 ? o : Math.max(8, Math.min(i, n - 8 - t));
}
function oa(e, t, n = ta(window, document), i = {}) {
  const o = kn(t), r = i.elementId === void 0 ? e.id || "case" : i.elementId;
  let c = {
    elementId: r,
    prefix: `${r ?? "case"}-`,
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
  };
  const f = { navigatorHidden: null, glossaryHidden: !1, legendHidden: !0, view: null, fitted: !0, selected: null, wheel: null };
  let h = { teardown: () => {
  }, select: () => {
  }, clear: () => {
  } }, s = 0, u = !1, y = null;
  const A = (S, M) => {
    if (u) {
      y = [S, M];
      return;
    }
    h.teardown(), S !== s && (f.view = null, f.selected = null), s = S, u = !0;
    try {
      h = ra(e, t, o, S, M, f, n, A, c);
    } finally {
      u = !1;
    }
    const L = y;
    y = null, L && A(...L);
  }, v = sn(o, c.view);
  A(v >= 0 ? v : 0, { select: null, focus: null, follow: !0 });
  const m = (S, M) => Array.isArray(S) && Array.isArray(M) ? S.join(" ") === M.join(" ") : S === M;
  return {
    update(S) {
      const M = c;
      c = { ...c, ...S };
      const L = (H) => H in S && !m(M[H], c[H]);
      if (L("view")) {
        const H = sn(o, c.view);
        A(H >= 0 ? H : 0, { select: null, focus: null, follow: !1 });
        return;
      }
      if (L("outline") && (f.navigatorHidden = null), ["language", "show", "highlight", "outline", "narrowAt", "headings", "wheelMoves", "elementId", "prefix"].some(L) && A(s, { select: f.selected, focus: null, follow: !1, keepView: !0 }), "selected" in S)
        if (c.selected === null)
          f.selected !== null && h.clear();
        else {
          const { nodes: H } = o[s], Ve = Te(H, c.selected);
          Ve >= 0 && H[Ve].id !== f.selected && h.select(c.selected);
        }
    },
    destroy: () => h.teardown()
  };
}
function ra(e, t, n, i, o, r, c, f, h) {
  const { document: s } = c, u = yn(h.language ?? t.language), { elementId: y, prefix: A } = h, v = n[i], m = v.nodes, S = Bn(m, h.show), M = Hn(v.outline, S, m), L = Cn(t), se = Gn(t).flatMap((a) => {
    const l = Xi(u, a.symbol, a.group);
    return l ? [{ ...a, said: l }] : [];
  }), H = Rn(t), Ve = Tn(t), Ze = m.map((a) => Vn(a, H, Ve)), Et = Ft(h.language ?? t.language);
  e.lang = Et;
  const Y = y === null ? null : Pn(y, n), wn = (a) => Y?.write(m[a].id) ?? null, kt = (a, l, d) => p(s, h.headings ? a === 1 ? "h1" : "h2" : "p", l, d), Qe = (a, l = !1) => na(n, a, l), be = [], N = (a, l, d, g) => {
    a.addEventListener(l, d, g), be.push(() => a.removeEventListener(l, d, g));
  }, We = p(s, "header", "afv-bar");
  We.setAttribute("part", "toolbar");
  const ve = kt(1, "afv-title", "");
  ve.id = `${A}title`, ve.append(...Xt(v).map((a) => a.language === void 0 ? a.text : J(p(s, "span", "", a.text), a.language)));
  const xe = p(s, "div", "afv-tools");
  xe.setAttribute("role", "group"), xe.setAttribute("aria-label", u.toolbar);
  const ue = X(s, u.navigator, u.navigator, "afv-navigator-toggle"), Gt = X(s, u.zoomOut, "−", "afv-zoom-out"), Ct = X(s, u.zoomIn, "+", "afv-zoom-in"), It = X(s, u.fit, u.fit, "afv-fit"), $t = p(s, "output", "afv-zoom-level"), Lt = [
    [u.panLeft, "←", "afv-pan-left", 1, 0],
    [u.panUp, "↑", "afv-pan-up", 0, 1],
    [u.panDown, "↓", "afv-pan-down", 0, -1],
    [u.panRight, "→", "afv-pan-right", -1, 0]
  ].map(([a, l, d, g, w]) => ({ made: X(s, a, l, d), dx: g, dy: w })), et = X(s, u.dark, u.dark, "afv-dark"), le = L.length > 0 ? X(s, u.glossary, u.glossary, "afv-glossary-toggle") : null, ce = se.length > 0 ? X(s, u.legend, u.legend, "afv-legend-toggle") : null;
  xe.append(ue, ...le ? [le] : [], ...ce ? [ce] : [], Gt, Ct, It, $t, ...Lt.map((a) => a.made), et);
  let ee = null;
  if (n.length > 1) {
    const a = p(s, "label", "afv-view");
    ee = p(s, "select", "afv-view-picker"), ee.id = `${A}view`, a.htmlFor = ee.id, a.append(p(s, "span", "afv-view-label", u.view), ee), n.forEach((l, d) => {
      const g = p(s, "option", "", l.title), [w, ...b] = Xt(l);
      b.length === 0 && J(g, w.language), g.value = String(d), g.selected = d === i, ee.append(g);
    }), We.append(ve, a, xe);
  } else We.append(ve, xe);
  const fe = p(s, "div", "afv-body"), R = p(s, "nav", "afv-navigator");
  R.id = `${A}navigator`, R.setAttribute("part", "outline");
  const De = kt(2, "afv-navigator-title", u.navigator);
  De.id = `${A}navigator-title`, R.setAttribute("aria-labelledby", De.id), ue.setAttribute("aria-controls", R.id), ue.setAttribute("aria-pressed", "true");
  const Z = p(s, "ul", "afv-tree");
  Z.setAttribute("role", "tree"), Z.setAttribute("aria-labelledby", De.id), R.append(De, Z);
  const E = p(s, "div", "afv-stage");
  E.setAttribute("part", "diagram"), E.tabIndex = 0, E.setAttribute("role", "region"), E.setAttribute("aria-label", u.drawing);
  const z = p(s, "aside", "afv-details");
  z.id = `${A}details`, z.setAttribute("part", "details"), z.setAttribute("aria-label", u.details), z.setAttribute("aria-live", "polite"), z.hidden = !0;
  const he = p(s, "p", "afv-status");
  he.setAttribute("role", "status");
  const tt = p(s, "p", "afv-hidden-text", u.hint);
  tt.id = `${A}hint`, Z.setAttribute("aria-describedby", tt.id);
  const nt = p(s, "p", "afv-hidden-text", u.panHint);
  nt.id = `${A}pan-hint`, E.setAttribute("aria-describedby", `${ve.id} ${nt.id}`);
  const T = L.length > 0 ? p(s, "section", "afv-glossary") : null;
  T?.setAttribute("part", "glossary");
  const I = se.length > 0 ? p(s, "section", "afv-legend") : null;
  I?.setAttribute("part", "legend");
  const V = p(s, "div", "afv-tip");
  V.id = `${A}tip`, V.setAttribute("aria-live", "polite"), V.hidden = !0, fe.append(E, z, R, ...T ? [T] : [], ...I ? [I] : []), fe.classList.toggle("afv-has-glossary", T !== null), fe.classList.toggle("afv-has-legend", I !== null), e.replaceChildren(We, fe, he, tt, nt, V);
  const U = vt(s, v.drawing, A);
  if (!U)
    return Mt(e, { refused: "format" }, h.language ?? t.language), { teardown: () => {
    }, select: () => {
    }, clear: () => {
    } };
  const Oe = (v.drawing.attributes.viewBox ?? "0 0 1 1").split(/\s+/).map(Number);
  U.setAttribute("width", "100%"), U.setAttribute("height", "100%"), U.setAttribute("preserveAspectRatio", "xMinYMin meet"), E.append(U);
  const ge = s.createElementNS(_, "g");
  ge.setAttribute("class", "afv-marks"), ge.setAttribute("aria-hidden", "true");
  const Sn = new Set(
    h.highlight.flatMap((a) => {
      const l = Te(m, a);
      return l < 0 ? [] : Ke(m, l).filter((d) => S[d]);
    })
  );
  for (const a of Sn) {
    const l = s.createElementNS(_, "rect");
    l.setAttribute("class", "afv-highlight");
    const [d, g, w, b] = m[a].bounds;
    l.setAttribute("x", String(d - 6)), l.setAttribute("y", String(g - 6)), l.setAttribute("width", String(w + 12)), l.setAttribute("height", String(b + 12)), ge.append(l);
  }
  const Pe = s.createElementNS(_, "g");
  Pe.setAttribute("class", "afv-problem-marks"), Pe.setAttribute("aria-hidden", "true"), m.forEach((a, l) => {
    const { worst: d } = Ze[l];
    !d || !S[l] || !Array.isArray(a.mark) || Pe.append(sa(s, a.mark, d));
  }), U.append(Pe);
  const je = s.createElementNS(_, "g");
  je.setAttribute("aria-hidden", "true"), ge.append(je);
  const it = s.createElementNS(_, "g"), Me = s.createElementNS(_, "rect");
  Me.setAttribute("class", "afv-ring afv-hide"), ge.append(it, Me), U.append(ge);
  const pe = s.createElementNS(_, "g");
  pe.setAttribute("class", "afv-hits"), pe.setAttribute("aria-hidden", "true");
  const Rt = (a, l, d) => {
    const g = s.createElementNS(_, "rect");
    g.setAttribute("class", `afv-hit ${l}`);
    const [w, b, F, $] = a;
    g.setAttribute("x", String(w)), g.setAttribute("y", String(b)), g.setAttribute("width", String(Math.max(0, F))), g.setAttribute("height", String(Math.max(0, $))), Object.assign(g.dataset, d), pe.append(g);
  };
  m.forEach((a, l) => {
    if (S[l]) {
      if (a.opens && Qe(a.opens.package, a.opens.architecture) >= 0)
        for (const d of a.opens.areas ?? []) Rt(d, "afv-hit-open", { open: String(l) });
      (a.terms ?? []).forEach((d, g) => {
        L[d.term] && Rt(d.area, "afv-hit-term", { termOf: String(l), use: String(g) });
      });
    }
  }), U.append(pe);
  let k = { x: 0, y: 0, scale: 1 }, C = { width: 1, height: 1 }, me = !0, W = M.length > 0 ? 0 : -1, te = /* @__PURE__ */ new Set(), at = !1, Ne = null;
  const ot = m.map((a) => U.querySelector(`[id="${CSS.escape(A + a.element)}"]`));
  m.forEach((a, l) => {
    const d = ot[l];
    d && (d.dataset.node = String(l), S[l] || d.classList.add("afv-hide"));
  });
  const rt = U.querySelector(".af-edges")?.children ?? null;
  if (rt && !S.every(Boolean)) {
    const a = Un(v.edges, rt.length, m, S);
    [...rt].forEach((l, d) => {
      a[d] || l.classList.add("afv-hide");
    });
  }
  const ne = M.map((a, l) => {
    const d = m[a.node], g = p(s, "li", a.reference ? "afv-row afv-reference" : "afv-row");
    g.setAttribute("role", "treeitem"), g.tabIndex = -1, g.dataset.row = String(l), g.dataset.node = String(a.node);
    const w = Di(M, l);
    g.setAttribute("aria-level", String(a.level)), g.setAttribute("aria-posinset", String(w.position)), g.setAttribute("aria-setsize", String(w.size)), g.setAttribute("aria-selected", "false"), g.style.setProperty("--afv-level", String(a.level));
    const b = p(s, "span", "afv-row-toggle");
    b.setAttribute("aria-hidden", "true");
    const F = Ki(d), $ = J(p(s, "span", "", F), d.labelLanguage), P = p(s, "span", "afv-row-label afv-case-text");
    if (F && (P.title = F), P.append(p(s, "span", "afv-hidden-text", `${_i(u, d, Ze[a.node].worst)} `)), a.reference) {
      const Q = p(s, "span", "", "↪ ");
      Q.setAttribute("aria-hidden", "true"), P.append(Q, $, p(s, "span", "afv-hidden-text", ` (${u.reference})`));
    } else P.append($);
    return g.append(b, P, p(s, "span", "afv-row-meta af-mono", At(d))), g;
  });
  Z.append(...ne);
  const st = (a, l, d) => {
    if (!l) {
      a.classList.add("afv-hide");
      return;
    }
    const [g, w, b, F] = l;
    a.setAttribute("x", String(g - d)), a.setAttribute("y", String(w - d)), a.setAttribute("width", String(b + 2 * d)), a.setAttribute("height", String(F + 2 * d)), a.classList.remove("afv-hide");
  }, Be = () => {
    U.setAttribute("viewBox", qi(k, C)), ct(), $t.textContent = re(u.zoomLevel, { percent: Math.round(k.scale * 100) });
  }, q = (a, l = !1) => {
    k = a, me = l, r.view = k, r.fitted = me, Be();
  }, lt = (a) => m[a].bounds;
  let Ae = null;
  const Tt = (a) => {
    const l = ot[a]?.querySelector(".af-shape");
    if (!l) return [];
    const d = l.classList.contains("af-choice") ? Number(ot[a]?.querySelector("text.af-meta")?.getAttribute("x") ?? "NaN") : NaN;
    return Vi(l.tagName.toLowerCase(), (g) => l.getAttribute(g), l.getAttribute("class") ?? "", k.scale, Number.isFinite(d) ? d : null);
  }, Vt = (a, l) => {
    for (const d of Tt(l)) {
      const g = s.createElementNS(_, d.tag);
      for (const [b, F] of Object.entries(d.attributes)) g.setAttribute(b, F);
      const w = [d.ring || d.heavy ? "afv-selection-heavy" : null, d.dashed ? "afv-selection-dashed" : null].filter(Boolean);
      g.setAttribute("class", ["afv-selection", ...w].join(" ")), a.append(g);
    }
  }, ct = () => {
    if (it.replaceChildren(), je.replaceChildren(), Ae !== null) {
      const a = Ae;
      Vt(it, a), m.forEach((l, d) => {
        d !== a && l.id === m[a].id && S[d] && Vt(je, d);
      });
    }
    Wt();
  }, Fe = () => {
    const a = new Set(Nt(M, te));
    ne.forEach((l, d) => {
      l.hidden = !a.has(d), Se(M, d) && l.setAttribute("aria-expanded", String(!te.has(d))), l.tabIndex = d === W ? 0 : -1;
    }), Wt();
  };
  function Wt() {
    if (!at || W < 0) {
      st(Me, null, 0);
      return;
    }
    const a = M[W].node, l = m[a].id === (Ae === null ? null : m[Ae].id) ? Tt(a) : [];
    st(Me, Ti(lt(a), l, k.scale), 0);
  }
  const Dt = (a) => {
    const l = ne[a];
    if (!l || R.hidden) return;
    const d = R.getBoundingClientRect(), g = l.getBoundingClientRect();
    g.top < d.top ? R.scrollTop -= d.top - g.top + 4 : g.bottom > d.bottom && (R.scrollTop += g.bottom - d.bottom + 4);
  }, ie = (a, l, d, g = "", w) => {
    a.append(p(s, "dt", "", l), J(p(s, "dd", g, d), w));
  }, bn = (a) => {
    const l = m[a], d = p(s, "div", "afv-details-head"), g = p(s, "h2", "afv-details-title", [xt(u, l), At(l)].filter(Boolean).join(" ")), w = X(s, u.close, "×", "afv-close");
    w.addEventListener("click", () => Ee(!0)), d.append(g, w);
    const b = p(s, "dl", "afv-details-list");
    if (ie(b, u.kind, xt(u, l)), l.identifier && ie(b, u.identifier, l.identifier, "afv-case-text af-mono"), l.name && ie(b, u.name, l.name, "afv-case-text", l.nameLanguage), l.statement) {
      const D = J(p(s, "dd", "afv-case-text afv-description"), l.statementLanguage);
      for (const j of Dn(l.statement, l.terms)) {
        const Ce = typeof j == "string" ? void 0 : L[j.use.term];
        if (typeof j == "string" || !Ce) {
          D.append(typeof j == "string" ? j : j.text);
          continue;
        }
        const K = p(s, "button", "afv-term", j.text);
        K.type = "button", K.setAttribute("aria-expanded", "false"), K.setAttribute("aria-controls", V.id), K.addEventListener("click", () => G === K ? oe(!1) : dt(Ce, K, K)), K.addEventListener("keydown", (Jt) => {
          Jt.key === "Escape" && G === K && (Jt.stopPropagation(), oe(!0));
        }), D.append(K);
      }
      b.append(p(s, "dt", "", u.statement), D);
    }
    l.away && ie(b, u.module, l.away.module, "afv-case-text"), l.sacm && (ie(b, u.sacmClass, l.sacm.class, "afv-literal"), l.sacm.declaration && ie(b, u.declaration, l.sacm.declaration, "afv-literal"), ie(b, u.sacmId, l.id, "afv-literal"));
    const F = [
      l.defeated === !0 && u.defeated,
      l.undeveloped && u.undeveloped,
      l.supportedByContract && u.supportedByContract,
      l.uninstantiated && u.uninstantiated,
      l.public && u.public
    ].filter(
      (D) => typeof D == "string"
    );
    F.length > 0 && ie(b, u.marks, F.join(u.listSeparator));
    const $ = Array.isArray(l.locationLanguages) ? l.locationLanguages : [], P = (Array.isArray(l.locations) ? l.locations : []).map((D, j) => ({ text: D, language: $[j] })).filter(({ text: D }) => typeof D == "string");
    P.length > 0 && b.append(p(s, "dt", "", u.location));
    for (const { text: D, language: j } of P) {
      const Ce = p(s, "dd", "afv-location-value");
      Ce.append(J(ki(s, D), j)), b.append(Ce);
    }
    const Q = [d, b], ye = Ze[a];
    ye.problems.length > 0 && Q.push(la(s, u, Et, ye.problems)), ye.findings.length > 0 && Q.push(ca(s, u, ye.findings));
    const we = l.opens ? Qe(l.opens.package, l.opens.architecture) : -1;
    if (l.opens && we >= 0) {
      const D = X(s, re(u.openModule, { module: n[we].module?.identifier ?? "" }), re(u.openModule, { module: n[we].module?.identifier ?? "" }), "afv-open-module"), j = l.opens.select ?? null;
      D.addEventListener("click", () => f(we, { select: j, focus: "tree", follow: !1 })), Q.push(D);
    }
    z.replaceChildren(...Q), z.hidden = !1;
  }, Ee = (a) => {
    z.hidden || (oe(!1), z.hidden = !0, a && W >= 0 && ne[W].focus({ preventScroll: !0 }));
  };
  let G = null, ke = !1, Ue = 0;
  const ae = () => {
    c.window.clearTimeout(Ue), Ue = 0;
  };
  be.push(ae);
  const dt = (a, l, d, g = !1) => {
    ae(), G && G !== d && G instanceof HTMLElement && G.setAttribute("aria-expanded", "false"), G = d, ke = g;
    const w = _t(a), F = [J(p(s, "p", "afv-tip-term afv-reader-text", w), Kt(a))];
    w !== a.value && F.push(J(p(s, "p", "afv-tip-value afv-reader-text", a.value), yt)), F.push(rn(s, "p", a, "afv-tip-definition ", u)), V.replaceChildren(...F), V.hidden = !1, d instanceof HTMLElement && d.setAttribute("aria-expanded", "true");
    const $ = l.getBoundingClientRect(), P = V.offsetWidth, Q = V.offsetHeight, ye = c.window.innerWidth, we = Math.max(8, Math.min($.left, ye - P - 8)), D = aa($, Q, c.window.innerHeight);
    V.style.left = `${Math.round(we)}px`, V.style.top = `${Math.round(D)}px`;
  }, oe = (a) => {
    if (ae(), !G) return;
    const l = G;
    G = null, ke = !1, V.hidden = !0, V.replaceChildren(), l instanceof HTMLElement && (l.setAttribute("aria-expanded", "false"), a && l.focus());
  }, Ot = (a) => {
    const l = Number(a.dataset.termOf), d = m[l]?.terms?.[Number(a.dataset.use)], g = d ? L[d.term] : void 0;
    return g ? { term: g, node: l } : null;
  };
  N(pe, "pointerover", (a) => {
    const l = a.target.closest?.(".afv-hit-term");
    if (!l || a.pointerType === "touch") return;
    if (G === l) {
      ae();
      return;
    }
    if (G && !ke) return;
    const d = Ot(l);
    d && (ae(), Ue = c.window.setTimeout(() => dt(d.term, l, l, !0), Zi));
  });
  const Pt = () => {
    if (!ke) {
      ae();
      return;
    }
    ae(), Ue = c.window.setTimeout(() => oe(!1), Qi);
  };
  N(pe, "pointerout", (a) => {
    a.target.closest?.(".afv-hit-term") && Pt();
  }), N(V, "pointerenter", () => {
    ke && ae();
  }), N(V, "pointerleave", Pt), N(c.document, "keydown", (a) => {
    a.key !== "Escape" || !G || (a.stopPropagation(), oe(G instanceof HTMLElement && c.root.activeElement === G));
  }), N(c.document, "pointerdown", (a) => {
    if (!G) return;
    const l = a.composedPath()[0] ?? a.target;
    V.contains(l) || l === G || G instanceof HTMLElement && G.contains(l) || oe(!1);
  });
  const de = (a, l = !1, d = !1, g = !1) => {
    if (!S[a]) return;
    r.selected = m[a].id;
    const w = ji(M, te, $e(m, a, S));
    if (w && (te = w.folded, l || (W = w.row)), ne.forEach((b, F) => b.setAttribute("aria-selected", String(F === w?.row))), Fe(), w && Dt(w.row), Ae = a, ct(), bn(a), he.textContent = "", Y && !g) {
      const b = c.window.location, F = wn(a) ?? "";
      b.hash !== F && c.window.history.replaceState(null, "", F || `${b.pathname}${b.search}`);
    }
    d && h.onSelect?.({ node: m[a], name: jn(m, a), view: v }), c.window.requestAnimationFrame(() => {
      Ge(), q(on(k, lt(a), C));
    });
  }, vn = (a) => {
    W = a, Fe(), ne[a].focus({ preventScroll: !0 }), Dt(a), q(on(k, lt(M[a].node), C));
  };
  N(Z, "keydown", (a) => {
    if (!(W < 0))
      if (Oi(a.key)) {
        a.preventDefault();
        const l = Pi(M, te, W, a.key);
        te = l.folded, vn(l.at);
      } else a.key === "Enter" || a.key === " " ? (a.preventDefault(), de(M[W].node, !0, !0)) : a.key === "Escape" && (G ? oe(!1) : Ee(!0));
  }), N(Z, "click", (a) => {
    const l = a.target.closest?.("[role=treeitem]");
    if (!l) return;
    const d = Number(l.dataset.row);
    if (a.target.closest(".afv-row-toggle") && Se(M, d)) {
      const g = Bi(M, te, d, W);
      te = g.folded, W = g.at, Fe();
      return;
    }
    W = d, l.focus({ preventScroll: !0 }), de(M[d].node, !0, !0);
  }), N(Z, "focusin", (a) => {
    at = !0;
    const l = a.target.closest?.("[role=treeitem]");
    l && (W = Number(l.dataset.row)), Fe();
  }), N(Z, "focusout", () => {
    at = !1, st(Me, null, 0);
  }), N(E, "keydown", (a) => {
    if (a.target !== E) return;
    const d = { ArrowLeft: [1, 0], ArrowRight: [-1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }[a.key];
    d ? (a.preventDefault(), q(Je(k, d[0] * C.width * qe, d[1] * C.height * qe))) : a.key === "+" || a.key === "=" ? q(Ie(k, ze, { x: C.width / 2, y: C.height / 2 })) : a.key === "-" ? q(Ie(k, 1 / ze, { x: C.width / 2, y: C.height / 2 })) : a.key === "Escape" && (G ? oe(!1) : Ee(!1));
  }), N(z, "keydown", (a) => {
    a.key === "Escape" && !G && Ee(!0);
  });
  let O = null;
  N(E, "pointerdown", (a) => {
    a.button === 0 && (O = { id: a.pointerId, x: a.clientX, y: a.clientY, dragging: !1 });
  }), N(E, "pointermove", (a) => {
    if (!O || O.id !== a.pointerId) return;
    const l = a.clientX - O.x, d = a.clientY - O.y;
    !O.dragging && Math.hypot(l, d) < Yi || (O.dragging || (O.dragging = !0, E.setPointerCapture?.(a.pointerId), E.classList.add("afv-dragging")), q(Je(k, l, d)), O.x = a.clientX, O.y = a.clientY);
  });
  const jt = (a) => {
    if (!O || O.id !== a.pointerId) return;
    const l = O.dragging;
    if (O = null, E.classList.remove("afv-dragging"), l || a.type === "pointercancel") return;
    const d = a.target, g = d.closest?.(".afv-hit-open");
    if (g) {
      const $ = m[Number(g.dataset.open)]?.opens, P = $ ? Qe($.package, $.architecture) : -1;
      if ($ && P >= 0) {
        f(P, { select: $.select ?? null, focus: "tree", follow: !1 });
        return;
      }
    }
    const w = d.closest?.(".afv-hit-term"), b = w ? Ot(w) : null;
    if (w && b) {
      de(b.node, !1, !0), dt(b.term, w, w);
      return;
    }
    const F = d.closest?.("[data-node]");
    F && de(Number(F.dataset.node), !1, !0);
  };
  N(E, "pointerup", jt), N(E, "pointercancel", jt), N(
    E,
    "wheel",
    (a) => {
      if (!(a.ctrlKey || a.metaKey) && (!h.wheelMoves || fe.scrollHeight > fe.clientHeight)) return;
      a.preventDefault();
      const d = E.getBoundingClientRect(), g = a.deltaMode === 1 ? 16 : a.deltaMode === 2 ? C.height : 1, w = Jn(a, r.wheel, a.timeStamp);
      r.wheel = _n(a, w, a.timeStamp, r.wheel);
      const b = Kn(a, w, g);
      q(
        b.kind === "zoom" ? Ie(k, b.factor, { x: a.clientX - d.left, y: a.clientY - d.top }) : Je(k, b.dx, b.dy)
      );
    },
    { passive: !1 }
  );
  const Bt = () => ({ x: C.width / 2, y: C.height / 2 });
  N(Ct, "click", () => q(Ie(k, ze, Bt()))), N(Gt, "click", () => q(Ie(k, 1 / ze, Bt()))), N(It, "click", () => q(gt(Oe, C), !0));
  for (const a of Lt)
    N(a.made, "click", () => q(Je(k, a.dx * C.width * qe, a.dy * C.height * qe)));
  if (N(ue, "click", () => {
    R.hidden = !R.hidden, r.navigatorHidden = R.hidden, ue.setAttribute("aria-pressed", String(!R.hidden)), c.window.requestAnimationFrame(() => Ge());
  }), R.hidden = r.navigatorHidden ?? h.outline === "none", ue.setAttribute("aria-pressed", String(!R.hidden)), le && T && (T.id = `${A}glossary`, le.setAttribute("aria-controls", T.id), T.hidden = r.glossaryHidden, le.setAttribute("aria-pressed", String(!T.hidden)), N(le, "click", () => {
    T.hidden = !T.hidden, r.glossaryHidden = T.hidden, le.setAttribute("aria-pressed", String(!T.hidden)), c.window.requestAnimationFrame(() => Ge());
  })), ce && I && (I.id = `${A}legend`, ce.setAttribute("aria-controls", I.id), I.hidden = r.legendHidden, ce.setAttribute("aria-pressed", String(!I.hidden)), N(ce, "click", () => {
    I.hidden = !I.hidden, r.legendHidden = I.hidden, ce.setAttribute("aria-pressed", String(!I.hidden)), c.window.requestAnimationFrame(() => Ge());
  })), ee) {
    const a = ee;
    N(a, "change", () => {
      const l = Number(a.value);
      l === i || !n[l] || f(l, { select: null, focus: "picker", follow: !1 });
    });
  }
  const ut = () => et.setAttribute("aria-pressed", String(c.theme.isDark()));
  if (N(et, "click", () => {
    c.theme.toggle(), ut();
  }), be.push(c.theme.watch(ut)), ut(), T) {
    const a = p(s, "h2", "afv-glossary-title", u.glossary);
    a.id = `${A}glossary-title`, T.setAttribute("aria-labelledby", a.id);
    const l = p(s, "dl", "afv-glossary-list");
    for (const d of L) {
      const g = _t(d), w = p(s, "dt", "afv-glossary-term afv-reader-text");
      w.append(J(p(s, "span", "", g), Kt(d))), g !== d.value && w.append(" ", J(p(s, "span", "afv-glossary-value", `(${d.value})`), yt)), l.append(w, rn(s, "dd", d, "", u));
    }
    T.append(a, l);
  }
  if (I) {
    const a = p(s, "h2", "afv-legend-title", u.legend);
    a.id = `${A}legend-title`, I.setAttribute("aria-labelledby", a.id), I.tabIndex = 0, I.append(a);
    let l = null, d = "";
    for (const g of se) {
      (!l || g.group !== d) && (d = g.group, l = p(s, "ul", "afv-legend-list"), I.append(p(s, "h3", "afv-legend-group", g.said.group), l));
      const w = p(s, "li", "afv-legend-entry");
      w.dataset.symbol = g.symbol;
      const b = p(s, "div", "afv-legend-picture"), F = vt(s, g.drawing, `${A}legend-`);
      F && b.append(F);
      const $ = p(s, "div", "afv-legend-words");
      $.append(p(s, "span", "afv-legend-name", g.said.name), p(s, "span", "afv-hidden-text", ": "), p(s, "span", "afv-legend-meaning", g.said.meaning)), w.append(b, $), l.append(w);
    }
  }
  const Ut = () => {
    if (!Y) return;
    const a = Y.read(c.window.location.hash);
    if (a === null) return;
    if (typeof a != "string") {
      he.textContent = re(u.noSuchNode, { name: a.missing });
      return;
    }
    const l = m.findIndex((g) => g.id === a), d = l < 0 ? l : $e(m, l, S);
    if (d >= 0 && !S[d]) {
      he.textContent = re(u.noSuchNode, { name: c.window.location.hash.slice(1) });
      return;
    }
    if (d < 0) {
      const g = ia(n, a);
      g >= 0 && g !== i && f(g, { select: a, focus: null, follow: !1 });
      return;
    }
    de(d);
  };
  Y && N(c.window, "hashchange", Ut);
  const Ht = () => e.classList.toggle("afv-below", h.outline === "below" || h.narrowAt !== null && e.clientWidth <= h.narrowAt), Ge = () => {
    Ht();
    const a = { width: Math.max(1, E.clientWidth), height: Math.max(1, E.clientHeight) };
    a.width === C.width && a.height === C.height || (C = a, me && (k = gt(Oe, C), r.view = k), Ne || Be());
  }, ft = new ResizeObserver(() => Ge());
  ft.observe(E), ft.observe(e), be.push(() => ft.disconnect()), N(c.window, "beforeprint", () => {
    Ne = k;
    const [a, l, d, g] = Oe;
    U.setAttribute("viewBox", `${a} ${l} ${d} ${g}`);
  }), N(c.window, "afterprint", () => {
    Ne && (k = Ne), Ne = null, Be();
  }), Ht(), C = { width: Math.max(1, E.clientWidth), height: Math.max(1, E.clientHeight) };
  const zt = o.keepView === !0 ? r.view : null;
  me = zt === null || r.fitted, k = me ? gt(Oe, C) : zt, r.view = k, r.fitted = me, Be(), Fe();
  const qt = (a) => {
    const l = Te(m, a), d = l < 0 ? l : $e(m, l, S);
    d >= 0 && de(d, !1, !1, !0);
  }, xn = Y ? c.window.location.hash : "";
  if (o.follow && Y && Y.read(xn) !== null) Ut();
  else if (o.select !== null) {
    const a = m.findIndex((d) => d.id === o.select), l = a < 0 ? a : $e(m, a, S);
    l >= 0 && de(l, !1, !1, o.keepView === !0);
  } else if (o.follow && h.selected !== null) qt(h.selected);
  else if (!o.follow) {
    he.textContent = "";
    const a = c.window.location;
    Y && a.hash.startsWith(`#${y}.`) && c.window.history.replaceState(null, "", `${a.pathname}${a.search}`);
  }
  return o.focus === "picker" ? ee?.focus() : o.focus === "tree" && W >= 0 && ne[W].focus({ preventScroll: !0 }), {
    teardown: () => {
      for (const a of be.splice(0)) a();
      e.replaceChildren();
    },
    select: qt,
    clear: () => {
      r.selected = null, ne.forEach((a) => a.setAttribute("aria-selected", "false")), Ae = null, ct(), Ee(!1);
    }
  };
}
function sa(e, t, n) {
  const [i, o] = t.map((f) => Number.isFinite(f) ? f : 0), r = e.createElementNS(_, "g");
  r.setAttribute("class", `afv-problem-mark afv-${n}`);
  const c = (f, h) => {
    const s = e.createElementNS(_, f);
    for (const [u, y] of Object.entries(h)) s.setAttribute(u, String(y));
    r.append(s);
  };
  return n === "error" ? (c("circle", { class: "afv-mark-ground", cx: i, cy: o, r: 8 }), c("path", { class: "afv-mark-glyph", d: `M${i - 3.2} ${o - 3.2}L${i + 3.2} ${o + 3.2}M${i + 3.2} ${o - 3.2}L${i - 3.2} ${o + 3.2}` })) : (c("path", { class: "afv-mark-ground", d: `M${i} ${o - 8}L${i + 8.5} ${o + 7}L${i - 8.5} ${o + 7}Z` }), c("path", { class: "afv-mark-glyph", d: `M${i} ${o - 3}L${i} ${o + 1.5}M${i} ${o + 4.2}L${i} ${o + 4.3}` })), r;
}
function la(e, t, n, i) {
  const o = p(e, "section", "afv-problems"), r = p(e, "ul", "afv-issue-list");
  for (const c of i) {
    const f = p(e, "li", `afv-problem afv-${c.severity}`), h = Ai(
      {
        code: c.code,
        arguments: c.arguments,
        elements: c.elements.map((s) => ({ id: String(s.id), identifier: s.identifier ?? null, kind: s.kind ?? null }))
      },
      n
    );
    f.append(
      p(e, "span", "afv-severity", c.severity === "error" ? t.error : t.warning),
      p(e, "span", "afv-issue-text afv-reader-text", h),
      p(e, "span", "afv-issue-meta afv-literal", [c.code, c.requirement].filter(Boolean).join(" · "))
    ), r.append(f);
  }
  return o.append(p(e, "h3", "afv-section-title", t.problems), r), o;
}
function ca(e, t, n) {
  const i = p(e, "section", "afv-findings"), o = p(e, "ul", "afv-issue-list");
  for (const r of n) {
    const c = p(e, "li", "afv-finding"), f = p(e, "p", "afv-finding-head", re(t.finding, { id: r.id }));
    r.stale === !0 && f.append(" ", p(e, "span", "afv-finding-stale", `(${t.stale})`));
    const h = p(e, "ul", "afv-guidelines");
    for (const s of r.guidelines) {
      if (typeof s?.id != "string") continue;
      const u = p(e, "li", "");
      u.append(p(e, "span", "afv-literal", s.id)), typeof s.title == "string" && s.title !== "" && u.append(" ", p(e, "span", "afv-reader-text", s.title)), h.append(u);
    }
    if (c.append(f, h, p(e, "p", "afv-issue-text afv-reader-text", r.problem)), typeof r.repair == "string" && r.repair !== "") {
      const s = p(e, "dl", "afv-finding-repair");
      s.append(p(e, "dt", "", t.repair), p(e, "dd", "afv-reader-text", r.repair)), c.append(s);
    }
    o.append(c);
  }
  return i.append(p(e, "h3", "afv-section-title", t.findings), o), i;
}
const ln = "af-diagram", da = ["src", "view", "show", "highlight", "selected", "outline", "theme", "lang"], ua = "af-diagram-1.css";
function fa(e) {
  return typeof e == "string" && e.length < 300 && /\.woff2$/i.test(e) && !/[/\\]/.test(e) && !e.startsWith(".");
}
function ha(e, t) {
  return Array.isArray(e.fonts) ? e.fonts.filter((n) => n && ["sans", "sansJp", "mono"].includes(n.family) && (n.weight === 400 || n.weight === 600) && fa(n.file)).map((n) => ({ ...n, url: new URL(encodeURIComponent(n.file), t).href })) : [];
}
const ga = ["'Hiragino Sans'", "'Yu Gothic UI'", "'Noto Sans CJK JP'", "'Noto Sans JP'"];
function pa(e) {
  const t = (n) => `'${n}'`;
  return {
    sans: [t(e.sans), t(e.sansJp), "system-ui", ...ga, "sans-serif"].join(","),
    mono: [t(e.mono), t(e.sans), t(e.sansJp), "ui-monospace", "monospace"].join(",")
  };
}
function ma(e) {
  const t = (e ?? "").trim().toLowerCase();
  return t === "below" || t === "none" ? t : "beside";
}
function Aa(e) {
  return e === "light" || e === "dark" ? e : null;
}
let pt = null;
const mt = /* @__PURE__ */ new Map(), cn = /* @__PURE__ */ new Map();
let dn = 0, _e = 0;
function ya() {
  return pt ??= fetch(new URL(ua, import.meta.url)).then((e) => {
    if (!e.ok) throw new Error(String(e.status));
    return e.text();
  }).then((e) => {
    const t = new CSSStyleSheet();
    return t.replaceSync(e), t;
  }).catch((e) => {
    throw pt = null, e;
  }), pt;
}
function wa(e) {
  let t = mt.get(e);
  return t || (t = fetch(e, { credentials: "same-origin" }).then((n) => n.ok ? n.text() : Promise.reject(new Error(String(n.status)))).then((n) => Nn(n)), t.catch(() => mt.delete(e)), mt.set(e, t)), t;
}
function Sa(e, t) {
  const n = ha(t, import.meta.url), i = n.map((r) => `${r.family} ${r.weight} ${r.url}`).join(`
`);
  let o = cn.get(i);
  if (!o) {
    _e += 1;
    const r = { sans: `af-diagram-${_e}-sans`, sansJp: `af-diagram-${_e}-sans-jp`, mono: `af-diagram-${_e}-mono` }, c = n.map((f) => {
      const h = new FontFace(r[f.family], `url("${f.url}") format("woff2")`, { weight: String(f.weight), style: "normal" });
      return e.fonts.add(h), h.load().catch(() => null);
    });
    o = Promise.all(c).then(() => {
      const { sans: f, mono: h } = pa(r), s = new CSSStyleSheet();
      return s.replaceSync(`:host{--afv-sans:${f};--afv-mono:${h}}`), s;
    }), cn.set(i, o);
  }
  return o;
}
class ba extends HTMLElement {
  // The id too, which names the element in links (DX21).
  static observedAttributes = [...da, "id"];
  #i;
  #t;
  #l;
  #e = null;
  /** Which load is the latest: one that ends after another began is dropped. */
  #a = 0;
  /** Set while the element writes `selected` itself, which is the reader's choice, not the page's. */
  #o = !1;
  #r = /* @__PURE__ */ new Set();
  #n = null;
  constructor() {
    super(), this.#i = this.attachShadow({ mode: "open" }), dn += 1, this.#l = `af-diagram-${dn}-`, this.#t = this.ownerDocument.createElement("div"), this.#t.className = "af-viewer", this.#i.append(this.#t);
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
  attributeChangedCallback(t, n, i) {
    n === i || !this.isConnected || (t === "src" ? this.#d() : t === "theme" ? this.#s() : t === "selected" ? this.#o || this.#e?.update({ selected: i }) : this.#e?.update(this.#c()));
  }
  #s = () => {
    for (const t of this.#r) t();
  };
  /** What the attributes choose. */
  #c() {
    return {
      // Links name the element by its id, `case` when it has none (DX21).
      elementId: this.id || "case",
      prefix: this.#l,
      language: this.getAttribute("lang"),
      view: this.getAttribute("view"),
      show: this.hasAttribute("show") ? Yt(this.getAttribute("show")) : null,
      highlight: Yt(this.getAttribute("highlight")),
      selected: this.getAttribute("selected"),
      outline: ma(this.getAttribute("outline")),
      narrowAt: 760,
      headings: !1,
      wheelMoves: !1,
      onSelect: (t) => this.#u(t)
    };
  }
  /** The reader chose a node: written to `selected`, and told to the page. */
  #u({ node: t, name: n, view: i }) {
    this.#o = !0;
    try {
      this.setAttribute("selected", n);
    } finally {
      this.#o = !1;
    }
    const o = { id: t.id, identifier: t.identifier, name: t.name ?? null, kind: t.kind, selected: n, view: i.module?.id ?? null };
    t.sacm && (o.sacm = { ...t.sacm }), this.dispatchEvent(new CustomEvent("af-select", { detail: o, bubbles: !0, composed: !0 }));
  }
  /** The page as the viewer holds it: the element's shadow root, and light and dark as its `theme` chooses. */
  #f() {
    const t = this.ownerDocument, n = {
      isDark: () => {
        const i = Aa(this.getAttribute("theme"));
        return i === null ? this.#n?.matches ?? !1 : i === "dark";
      },
      toggle: () => this.setAttribute("theme", n.isDark() ? "light" : "dark"),
      watch: (i) => (this.#r.add(i), () => this.#r.delete(i))
    };
    return { window: t.defaultView ?? window, document: t, root: this.#i, theme: n };
  }
  async #d() {
    const t = ++this.#a;
    this.#e?.destroy(), this.#e = null;
    const n = () => this.getAttribute("lang") ?? (this.ownerDocument.documentElement.lang || "en"), i = this.getAttribute("src");
    if (i === null || i.trim() === "") {
      this.#t.replaceChildren();
      return;
    }
    const o = this.ownerDocument;
    try {
      const r = new URL(i, o.baseURI).href, [c, f] = await Promise.all([ya(), wa(r)]);
      if (t !== this.#a) return;
      if (this.#i.adoptedStyleSheets = [c], Fn(f)) {
        Mt(this.#t, f, n());
        return;
      }
      const h = await Sa(o, f);
      if (t !== this.#a) return;
      this.#i.adoptedStyleSheets = [c, h], this.#e = oa(this.#t, f, this.#f(), this.#c());
    } catch {
      if (t !== this.#a) return;
      Mt(this.#t, { refused: "load" }, n());
    }
  }
}
function va(e = customElements) {
  return e.get(ln) ? !1 : (e.define(ln, ba), !0);
}
va();
export {
  da as ATTRIBUTES,
  ba as AfDiagram,
  ln as TAG,
  Aa as chosenTheme,
  va as define,
  ha as fontsOf,
  fa as isFontFile,
  ma as outlinePlace,
  pa as stacks
};