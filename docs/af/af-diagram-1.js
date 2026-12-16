const gn = "af-diagram";
function ut(e) {
  return e.module ? `[${e.module}]${e.identifier}` : e.identifier;
}
const j = (e) => typeof e == "object" && e !== null && !Array.isArray(e);
function pn(e) {
  let t;
  try {
    t = JSON.parse(e);
  } catch {
    return { refused: "format" };
  }
  return !j(t) || t.format !== gn ? { refused: "format" } : typeof t.version != "number" ? { refused: "format" } : t.version !== 1 ? { refused: "version", version: t.version } : !j(t.drawing) || !Array.isArray(t.nodes) || !Array.isArray(t.outline) ? { refused: "format" } : t;
}
function mn(e) {
  return "refused" in e;
}
function An(e) {
  return j(e) && j(e.drawing) && Array.isArray(e.nodes) && Array.isArray(e.outline) && typeof e.title == "string";
}
function wn(e) {
  const t = Array.isArray(e.modules) ? e.modules.filter(An) : [];
  return [{ title: e.title, titleParts: e.titleParts, module: e.module, architecture: e.architecture, drawing: e.drawing, nodes: e.nodes, outline: e.outline, edges: e.edges }, ...t];
}
function Sn(e) {
  return Array.isArray(e.legend) ? e.legend.filter((t) => j(t) && typeof t.symbol == "string" && typeof t.group == "string" && j(t.drawing)) : [];
}
function yn(e) {
  return Array.isArray(e.glossary) ? e.glossary.filter((t) => j(t) && typeof t.value == "string") : [];
}
const bn = /* @__PURE__ */ new Set(["goal", "strategy", "solution", "context", "assumption", "justification", "moduleReference", "contractReference", "choice", "neutral", "module", "contract"]);
function vn(e) {
  if (!j(e) || typeof e.name != "string" || !j(e.value)) return null;
  const { type: t, value: n } = e.value;
  return t === "text" && typeof n == "string" ? { name: e.name, value: { type: t, value: n } } : t === "count" && typeof n == "number" && Number.isFinite(n) ? { name: e.name, value: { type: t, value: n } } : null;
}
function En(e) {
  return !j(e) || typeof e.id != "string" ? null : {
    id: e.id,
    ...typeof e.identifier == "string" ? { identifier: e.identifier } : {},
    ...typeof e.kind == "string" && bn.has(e.kind) ? { kind: e.kind } : {}
  };
}
function Fn(e) {
  return Array.isArray(e.problems) ? e.problems.map((t) => !j(t) || typeof t.code != "string" || t.severity !== "error" && t.severity !== "warning" || !Array.isArray(t.arguments) || !Array.isArray(t.elements) ? null : {
    code: t.code,
    severity: t.severity,
    ...typeof t.requirement == "string" ? { requirement: t.requirement } : {},
    arguments: t.arguments.map(vn).filter((n) => n !== null),
    elements: t.elements.map(En).filter((n) => n !== null)
  }) : [];
}
function Mn(e) {
  return Array.isArray(e.findings) ? e.findings.map(
    (t) => j(t) && typeof t.id == "string" && typeof t.problem == "string" && Array.isArray(t.guidelines) ? t : null
  ) : [];
}
function Nn(e, t, n) {
  const a = (c, h) => Array.isArray(c) ? c.map((p) => Number.isInteger(p) ? h[p] : null).filter((p) => p != null) : [], o = { problems: a(e.problems, t), findings: a(e.findings, n) }, s = o.problems.some((c) => c.severity === "error") ? "error" : o.problems.length > 0 || o.findings.length > 0 ? "warning" : null;
  return { ...o, worst: s };
}
function Pt(e) {
  return e.name?.trim() || e.value;
}
function jt(e) {
  return e.name?.trim() ? e.nameLanguage : ft;
}
const ft = "";
function J(e, t) {
  return t === null ? e.setAttribute("lang", Gn) : typeof t == "string" && e.setAttribute("lang", t.replace(/_/g, "-")), e;
}
const Gn = "en";
function Bt({ title: e, titleParts: t }) {
  return Array.isArray(t) && t.every((a) => j(a) && typeof a.text == "string") && t.map((a) => a.text).join("") === e ? t : [{ text: typeof e == "string" ? e : "" }];
}
function kn(e, t = []) {
  const n = t.filter((s) => Number.isInteger(s.start) && Number.isInteger(s.end) && s.start >= 0 && s.end > s.start && s.end <= e.length).sort((s, c) => s.start - c.start), a = [];
  let o = 0;
  for (const s of n)
    s.start < o || (s.start > o && a.push(e.slice(o, s.start)), a.push({ use: s, text: e.slice(s.start, s.end) }), o = s.end);
  return o < e.length && a.push(e.slice(o)), a;
}
function xn(e) {
  const t = /* @__PURE__ */ new Set(), n = [];
  for (const a of e)
    for (const o of a.nodes)
      t.has(o.id) || (t.add(o.id), n.push(o));
  return n;
}
function ht(e, t) {
  if (t === "") return -1;
  const n = e.map((o, s) => ({ node: o, index: s })).filter(({ node: o, index: s }) => o.identifier.trim() === t && e.findIndex((c) => c.id === o.id) === s);
  if (n.length === 1) return n[0].index;
  const a = n.filter(({ node: o }) => !o.away);
  return a.length === 1 ? a[0].index : -1;
}
function Cn(e, t) {
  const n = t[0]?.nodes ?? [], a = t.length > 1 ? xn(t) : n, o = (c) => {
    const h = c.startsWith("#") ? c.slice(1) : c, p = `${e}.`;
    if (!h.startsWith(p)) return null;
    let l;
    try {
      l = decodeURIComponent(h.slice(p.length));
    } catch {
      return { missing: h.slice(p.length) };
    }
    const u = ht(a, l);
    if (u >= 0) return a[u].id;
    const G = ht(n, l);
    return G >= 0 ? n[G].id : a.find((y) => y.id === l)?.id ?? { missing: l };
  };
  return { read: o, write: (c) => {
    const h = a.find((p) => p.id === c);
    if (!h) return null;
    for (const p of [h.identifier.trim(), c]) {
      if (p === "") continue;
      const l = `#${e}.${encodeURIComponent(p)}`;
      if (o(l) === c) return l;
    }
    return null;
  } };
}
function Ce(e, t) {
  const n = t.trim();
  if (n === "") return -1;
  const a = ht(e, n);
  if (a >= 0) return a;
  const o = e.findIndex((s) => s.module !== void 0 && ut(s) === n);
  return o >= 0 ? o : e.findIndex((s) => s.id === n);
}
function In(e, t) {
  const n = e[t], a = n.identifier.trim();
  return a !== "" && e[Ce(e, a)]?.id === n.id ? a : n.id;
}
function Ut(e) {
  return (e ?? "").split(/[\s,]+/).filter(Boolean);
}
function _e(e, t) {
  const n = e[t]?.id;
  return e.flatMap((a, o) => a.id === n ? [o] : []);
}
function xe(e, t, n) {
  return _e(e, t).find((a) => n[a]) ?? t;
}
function $n(e, t) {
  if (t === null) return e.map(() => !0);
  const n = e.map(() => !1);
  for (const s of t) {
    const c = Ce(e, s);
    if (!(c < 0))
      for (const h of _e(e, c)) n[h] = !0;
  }
  const a = new Set(e.filter((s, c) => n[c] && s.copyUnder === void 0).map((s) => s.id)), o = e.map((s, c) => n[c] && (s.copyUnder === void 0 || a.has(s.copyUnder)));
  return e.forEach((s, c) => {
    if (!n[c] || s.copyUnder === void 0) return;
    const h = _e(e, c);
    h.some((p) => o[p]) || (o[h[0]] = !0);
  }), o;
}
function Rn(e, t, n, a) {
  if (!Array.isArray(e) || e.length !== t) return Array.from({ length: t }, () => !0);
  const o = /* @__PURE__ */ new Map(), s = /* @__PURE__ */ new Map();
  n.forEach((l, u) => {
    l.copyUnder === void 0 ? o.set(l.id, a[u]) : s.set(l.id, (s.get(l.id) ?? /* @__PURE__ */ new Map()).set(l.copyUnder, a[u]));
  });
  const c = (l, u) => s.get(l)?.get(u) ?? o.get(l), h = e.map((l) => !l.toRelationship && o.get(l.from) === !0 && c(l.to, l.from) === !0), p = /* @__PURE__ */ new Map();
  e.forEach((l, u) => {
    p.has(l.relationship) || p.set(l.relationship, u);
  });
  for (let l = !0; l; )
    l = !1, e.forEach((u, G) => {
      if (h[G] || !u.toRelationship) return;
      const y = p.get(u.to);
      o.get(u.from) === !0 && y !== void 0 && h[y] && (h[G] = !0, l = !0);
    });
  return h;
}
function Ln(e, t, n = []) {
  if (t.every(Boolean)) return [...e];
  const a = [], o = [];
  for (const s of e) {
    const c = s.node < n.length ? xe(n, s.node, t) : s.node;
    if (t[c]) {
      for (; o.length > 0 && o[o.length - 1] >= s.level; ) o.pop();
      a.push({ ...s, node: c, level: o.length + 1 }), o.push(s.level);
    }
  }
  return a;
}
const Vn = 40, Wn = 200;
function Tn(e, t, n) {
  return t && n - t.at >= 0 && n - t.at < Wn ? t.device : e.deltaMode !== 0 || e.deltaX === 0 && Math.abs(e.deltaY) >= Vn ? "mouse" : "touchpad";
}
function Dn(e, t, n, a) {
  return e.ctrlKey || e.metaKey || e.shiftKey || e.deltaY === 0 ? a : { device: t, at: n };
}
function On(e, t, n) {
  if (e.ctrlKey || e.metaKey || t === "mouse" && !e.shiftKey && e.deltaY !== 0) {
    const s = Math.max(-50, Math.min(50, e.deltaY * n));
    return { kind: "zoom", factor: Math.exp(-s * 0.01) };
  }
  let a = e.deltaX * n, o = e.deltaY * n;
  return e.shiftKey && a === 0 && ([a, o] = [o, 0]), { kind: "pan", dx: -a, dy: -o };
}
function Pn(e) {
  return e.join(", ");
}
const Ht = 160, jn = 120, zt = typeof Intl.Segmenter == "function" ? new Intl.Segmenter(void 0, { granularity: "sentence" }) : null, Jt = typeof Intl.Segmenter == "function" ? new Intl.Segmenter(void 0, { granularity: "grapheme" }) : null;
function Bn(e) {
  return e.split(/\r\n|[\r\n\u2028\u2029\u0085]/).find((t) => t.trim() !== "")?.trim() ?? "";
}
const Un = /(?:(?:^|[\s(])(?:[Ee]\.[Gg]|[Ii]\.[Ee]|[Cc]f|[Vv]iz|[Vv]s|Mr|Mrs|Ms|Dr|Rev)|^(?:[0-9]+|[A-Za-z]))\.$/;
function Hn(e) {
  const t = Bn(e);
  if (zt === null) return t;
  let n = "";
  for (const { segment: a } of zt.segment(t))
    if (n += a, !Un.test(n.trimEnd())) break;
  return n.trim();
}
function zn(e) {
  return Jt === null ? [...e] : Array.from(Jt.segment(e), (t) => t.segment);
}
function Jn(e) {
  const t = Hn(e), n = zn(t);
  if (n.length <= Ht) return t;
  const a = n.slice(0, Ht - 1);
  let o = -1;
  for (let s = a.length - 1; s >= jn; s -= 1)
    if (/^\s$/u.test(a[s])) {
      o = s;
      break;
    }
  return `${(o >= 0 ? a.slice(0, o) : a).join("").trimEnd()}…`;
}
const qn = 57344, Ke = 57345, _n = 57355, [en, Kn, Xn, tn] = [qn, Ke, Ke + 9, _n].map((e) => String.fromCharCode(e)), Yn = new RegExp(`${en}([${Kn}-${Xn}]+)${tn}`);
function nn(e) {
  return en + String(e).replace(/\d/g, (t) => String.fromCharCode(Ke + Number(t))) + tn;
}
function Zn(e) {
  return e.split(Yn).map((t, n) => n % 2 === 0 ? t : Number([...t].map((a) => a.charCodeAt(0) - Ke).join("")));
}
function an(e, t) {
  return Zn(e).map((n) => typeof n == "string" ? n : t[n]?.text ?? nn(n)).join("");
}
const Qn = {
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
  "AF-LANG-001": "The case has texts with no language, so they are treated as English.",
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
}, ei = {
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
  "AF-LANG-001": "ケースに言語のないテキストがあるため、英語として扱っています。",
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
}, ti = {
  en: "libSACM reported a finding about the file.",
  ja: "libSACM がファイルについて指摘しました。"
}, gt = {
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
}, pt = { en: ", ", ja: "、" }, ni = { en: "with no name", ja: "（名前なし）" }, ii = {
  en: { identifier: "ID", name: "name", statement: "description" },
  ja: { identifier: "ID", name: "名前", statement: "説明" }
}, ai = {
  en: { identifier: "identifier", version: "version", intent: "intent", applicability: "applicability", consequences: "consequences" },
  ja: { identifier: "識別子", version: "バージョン", intent: "意図", applicability: "適用可能性", consequences: "結果" }
};
function oi(e, t) {
  return e.split(" ").filter(Boolean).map((n) => ii[t][n] ?? n).join(pt[t]);
}
const ri = /* @__PURE__ */ new Set(["error", "message", "reason", "detail", "label"]);
function Ue(e, t) {
  return e.identifier === null ? e.id : e.kind ? `${gt[t][e.kind]} ${e.identifier}` : e.identifier;
}
function si(e, t) {
  const { text: n, quoted: a } = li(e, t);
  return an(n, a);
}
function li(e, t) {
  const n = t === "ja" ? ei : Qn, [a, o, s] = e.elements, c = [], h = (y) => e.arguments.find((E) => E.name === y)?.value.value, p = (y) => {
    const E = e.arguments.find((S) => S.name === y), m = String(E?.value.value ?? "");
    return E?.language === void 0 || m === "" ? m : (c.push({ text: m, language: E.language }), nn(c.length - 1));
  }, l = h("end"), u = ci(e, l !== void 0), G = n[u];
  if (G !== void 0) {
    const y = {
      a: a ? Ue(a, t) : "",
      b: o ? Ue(o, t) : "",
      // The lower end of a line part of its own confidence argument (AF-GSN-035).
      c: s ? Ue(s, t) : "",
      kindA: gt[t][a?.kind ?? "neutral"],
      kindB: gt[t][o?.kind ?? "neutral"],
      all: e.elements.map((m) => Ue(m, t)).join(pt[t]),
      identifier: a?.identifier ?? a?.id ?? "",
      end: l === void 0 ? "" : String(l),
      text: p("text"),
      name: p("name"),
      count: String(e.elements.length),
      // What libSACM's validation lists at most, in bytes, as MiB (SACM-SEC-004).
      limit: `${Math.round(Number(h("max") ?? 0) / 1048576)} MiB`,
      // A review finding (FI10): its id, and its problem's first line, which
      // the core gives, said as its summary, as the Review tab's row says it (#1031).
      finding: String(h("finding") ?? ""),
      problem: Jn(String(h("problem") ?? "")),
      // The agent that filed it, if one did (FI5).
      // One with no name, which the core stamps blank (#965), as one.
      client: String(h("client") ?? "").trim() === "" ? ni[t] : String(h("client")),
      // An away element's own texts that differ (AF-GSN-015).
      differs: oi(String(h("differs") ?? ""), t),
      // The module that does not publish what an away element cites (AF-GSN-016).
      module: String(h("module") ?? ""),
      // The contract module whose top away goal cites a supported goal (AF-GSN-026).
      contract: String(h("contract") ?? ""),
      // A pattern's token, and the tokens a concrete node uses (AF-GSN-027 to 029).
      token: String(h("token") ?? ""),
      // The branch a location of a piece of evidence is on (EV.8, #998).
      branch: String(h("branch") ?? ""),
      tokens: String(h("tokens") ?? "").split(" {").map((m, S) => S === 0 ? m : `{${m}`).join(pt[t]),
      // What the pattern lacks (AF-GSN-031, AF-GSN-032).
      topic: ai[t][String(h("topic") ?? "")] ?? String(h("topic") ?? "")
    }, E = G.replace(/\{(\w+)\}/g, (m, S) => y[S] ?? `{${S}}`);
    return e.code.startsWith("SACM-") && e.code !== "SACM-SEC-004" ? { text: qt(an(E, c), e), quoted: [] } : { text: E, quoted: c };
  }
  return { text: qt(ti[t], e), quoted: [] };
}
function ci(e, t) {
  const n = e.elements.length > 1;
  return (e.code === "AF-GSN-001" || e.code === "AF-GSN-025") && !n ? `${e.code}-self` : e.code === "AF-GSN-007" && n ? "AF-GSN-007-many" : e.code === "AF-GSN-027" && n ? "AF-GSN-027-many" : e.code === "AF-GSN-033" && e.arguments.some((a) => a.name === "tokens" && String(a.value.value).includes(" {")) ? "AF-GSN-033-many" : e.code === "AF-GSN-030" ? e.elements.length === 0 ? "AF-GSN-030-none" : n ? "AF-GSN-030-many" : e.code : e.code === "AF-GSN-034" && e.arguments.some((a) => a.name === "line") ? n ? "AF-GSN-034-line" : "AF-GSN-034-challenge" : e.code === "AF-VIEW-009" && t ? "AF-VIEW-009-end" : e.code === "AF-REG-003" && !e.arguments.some((a) => a.name === "name") ? "AF-REG-003-id" : e.code === "check-evidence-state-fixed" && e.arguments.some((a) => a.name === "branch") ? "check-evidence-state-fixed-branch" : (e.code === "AF-REVIEW-101" || e.code === "AF-REVIEW-102") && e.arguments.some((a) => a.name === "client") ? `${e.code}-agent` : e.code;
}
function qt(e, t) {
  const n = t.arguments.filter((a) => !ri.has(a.name)).filter((a) => a.value.type === "count" || a.value.value.length <= 80).map((a) => `${a.name}: ${String(a.value.value)}`);
  return n.length > 0 ? `${e} (${Pn(n)})` : e;
}
const di = "http://www.w3.org/2000/svg", ui = "http://www.w3.org/XML/1998/namespace", fi = /* @__PURE__ */ new Set(["svg", "g", "title", "desc", "rect", "circle", "ellipse", "line", "polyline", "polygon", "path", "text", "tspan"]);
function hi(e) {
  const t = e.toLowerCase();
  return t.startsWith("on") || t === "style" || t === "href" || t === "xmlns" ? !1 : t.includes(":") ? t === "xml:lang" || t === "xml:space" : /^[a-z][a-z0-9-]*$/.test(t);
}
function gi(e) {
  return fi.has(e);
}
const pi = /* @__PURE__ */ new Set(["aria-labelledby", "aria-describedby"]);
function mt(e, t, n) {
  if (!gi(t.name)) return null;
  const a = e.createElementNS(di, t.name);
  for (const [o, s] of Object.entries(t.attributes))
    hi(o) && (o === "id" ? a.setAttribute("id", n + s) : pi.has(o) ? a.setAttribute(o, s.split(/\s+/).filter(Boolean).map((c) => n + c).join(" ")) : o.startsWith("xml:") ? a.setAttributeNS(ui, o, s) : a.setAttribute(o, s));
  for (const o of t.children)
    if (typeof o == "string") a.append(e.createTextNode(o));
    else {
      const s = mt(e, o, n);
      s && a.append(s);
    }
  return a;
}
const mi = /* @__PURE__ */ new Set(["https:", "http:", "mailto:"]);
function Ai(e) {
  if (e === "" || /[\u0000-\u0020\u007f-\u009f\u00a0\u1680\u2000-\u200f\u2028-\u202f\u205f-\u206f\u3000\ufeff\\]/.test(e)) return null;
  let t;
  try {
    t = new URL(e);
  } catch {
    return null;
  }
  return !mi.has(t.protocol) || !e.startsWith(t.protocol) ? null : t.protocol === "mailto:" ? t.pathname !== "" ? t.href : null : !e.startsWith(`${t.protocol}//`) || t.hostname === "" || t.username !== "" || t.password !== "" ? null : t.href;
}
function wi(e, t) {
  const n = Ai(t);
  if (n === null) {
    const o = e.createElement("span");
    return o.className = "afv-location afv-reader-text", o.textContent = t, o;
  }
  const a = e.createElement("a");
  return a.className = "afv-location afv-reader-text", a.href = n, a.rel = "noopener noreferrer", n.startsWith("mailto:") || (a.target = "_blank"), a.textContent = t, a;
}
function Ae(e, t) {
  return !e[t].reference && t + 1 < e.length && e[t + 1].level > e[t].level;
}
function Xe(e, t) {
  for (let n = t - 1; n >= 0; n--) if (e[n].level < e[t].level) return n;
  return null;
}
function St(e, t) {
  const n = [];
  let a = 1 / 0;
  return e.forEach((o, s) => {
    o.level > a || (a = 1 / 0, n.push(s), t.has(s) && Ae(e, s) && (a = o.level));
  }), n;
}
function on(e, t, n) {
  let a = null;
  for (let o = Xe(e, n); o !== null; o = Xe(e, o))
    t.has(o) && (a ??= new Set(t), a.delete(o));
  return a ?? t;
}
function Si(e, t) {
  const n = Xe(e, t), a = e[t].level;
  let o = 0, s = 0;
  for (let c = n === null ? 0 : n + 1; c < e.length && !(n !== null && e[c].level <= e[n].level); c++)
    e[c].level === a && (s += 1, c <= t && (o += 1));
  return { position: o, size: s };
}
function yi(e) {
  return ["ArrowDown", "ArrowUp", "ArrowRight", "ArrowLeft", "Home", "End"].includes(e);
}
function bi(e, t, n, a) {
  const o = on(e, t, n), s = St(e, o), c = s.indexOf(n);
  switch (a) {
    case "ArrowDown":
      return { at: s[Math.min(c + 1, s.length - 1)] ?? n, folded: o };
    case "ArrowUp":
      return { at: s[Math.max(c - 1, 0)] ?? n, folded: o };
    case "Home":
      return { at: s[0] ?? n, folded: o };
    case "End":
      return { at: s[s.length - 1] ?? n, folded: o };
    case "ArrowRight": {
      if (!Ae(e, n)) return { at: n, folded: o };
      if (o.has(n)) {
        const h = new Set(o);
        return h.delete(n), { at: n, folded: h };
      }
      return { at: n + 1, folded: o };
    }
    case "ArrowLeft":
      return Ae(e, n) && !o.has(n) ? { at: n, folded: new Set(o).add(n) } : { at: Xe(e, n) ?? n, folded: o };
  }
}
function vi(e, t, n) {
  const a = e.findIndex((o) => o.node === n && !o.reference);
  return a < 0 ? null : { row: a, folded: on(e, t, a) };
}
function Ei(e, t, n, a) {
  if (!Ae(e, n)) return { at: a, folded: t };
  const o = new Set(t);
  return o.has(n) ? o.delete(n) : o.add(n), { at: a >= 0 && !St(e, o).includes(a) ? n : a, folded: o };
}
const Fi = 0.05, Mi = 4, He = 1.25, ze = 0.2;
function lt(e, t, n = 16) {
  const [a, o, s, c] = e, h = { width: Math.max(1, t.width - 2 * n), height: Math.max(1, t.height - 2 * n) }, p = Math.min(h.width / Math.max(1, s), h.height / Math.max(1, c), 1);
  return {
    x: a + s / 2 - t.width / 2 / p,
    y: o + c / 2 - t.height / 2 / p,
    scale: p
  };
}
function ke(e, t, n) {
  const a = Math.min(Mi, Math.max(Math.min(Fi, e.scale), e.scale * t)), o = e.x + n.x / e.scale, s = e.y + n.y / e.scale;
  return { x: o - n.x / a, y: s - n.y / a, scale: a };
}
function Je(e, t, n) {
  return { ...e, x: e.x - t / e.scale, y: e.y - n / e.scale };
}
function _t(e, t, n, a = 24) {
  const [o, s, c, h] = t, p = a / e.scale, l = n.width / e.scale, u = n.height / e.scale, G = (y, E, m, S) => E + 2 * p > S ? y + E / 2 - S / 2 : y - p < m ? y - p : y + E + p > m + S ? y + E + p - S : m;
  return { ...e, x: G(o, c, e.x, l), y: G(s, h, e.y, u) };
}
const Ni = (e) => Math.round(e * 100) / 100;
function Gi(e, t) {
  return [e.x, e.y, t.width / e.scale, t.height / e.scale].map(Ni).join(" ");
}
const ki = {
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
}, rn = {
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
function sn(e) {
  return yt(e) === "ja" ? rn : ki;
}
function yt(e) {
  return e.toLowerCase().split("-")[0] === "ja" ? "ja" : "en";
}
function oe(e, t) {
  return e.replace(/\{(\w+)\}/g, (n, a) => a in t ? String(t[a]) : n);
}
function At(e, t) {
  const n = e[t.kind] ?? e.neutral;
  return t.away ? oe(e.away, { kind: e === rn ? n : n.toLowerCase() }) : n;
}
function xi(e, t, n = null) {
  const a = [
    t.defeated ? e.defeated : null,
    t.undeveloped ? e.undeveloped : null,
    t.supportedByContract ? e.supportedByContract : null,
    t.uninstantiated ? e.uninstantiated : null,
    n === "error" ? e.error : n === "warning" ? e.warning : null
  ].filter(Boolean), o = At(e, t);
  return a.length > 0 ? `${o} (${a.join(e.listSeparator)})` : o;
}
function Ci(e) {
  if (e.label !== void 0) return e.label;
  const n = (e.name && e.name.trim() !== "" && e.name.trim() !== e.identifier.trim() ? e.name : null) || e.statement || "";
  return n.trim() === e.identifier.trim() ? "" : n;
}
function Ii(e, t, n) {
  const a = (p) => p.charAt(0).toUpperCase() + p.slice(1), o = e, s = o[`legend${a(t)}`], c = o[`legend${a(t)}Meaning`], h = o[`legendGroup${a(n)}`];
  return s && c && h ? { name: s, meaning: c, group: h } : null;
}
const q = "http://www.w3.org/2000/svg", $i = 4, Ri = 300, Li = 300;
function g(e, t, n, a) {
  const o = e.createElement(t);
  return n && (o.className = n), a !== void 0 && (o.textContent = a), o;
}
function K(e, t, n, a) {
  const o = g(e, "button", `afv-button ${a}`, n);
  return o.type = "button", o.setAttribute("aria-label", t), o.title = t, o;
}
function Kt(e, t, n, a, o) {
  return n.definition ? J(g(e, t, `${a}afv-reader-text`, n.definition), n.definitionLanguage) : g(e, t, `${a}afv-tip-none`, o.noDefinition);
}
function wt(e, t, n) {
  const a = sn(n);
  e.lang = yt(n);
  const o = t.refused === "version" ? oe(a.refusedVersion, { version: t.version }) : t.refused === "load" ? a.refusedLoad : a.refusedFormat;
  e.replaceChildren(g(e.ownerDocument, "p", "afv-refused", o));
}
function Vi(e, t) {
  const n = t.documentElement, a = e.matchMedia?.("(prefers-color-scheme: dark)"), o = /* @__PURE__ */ new Set(), s = () => n.dataset.theme ? n.dataset.theme === "dark" : a?.matches ?? !1;
  return {
    isDark: s,
    toggle: () => {
      n.dataset.theme = s() ? "light" : "dark";
      for (const c of o) c();
    },
    watch: (c) => (o.add(c), a?.addEventListener("change", c), () => {
      o.delete(c), a?.removeEventListener("change", c);
    })
  };
}
function Wi(e, t) {
  return { window: e, document: t, root: t, theme: Vi(e, t) };
}
function Xt(e, t) {
  if (t === null || t.trim() === "") return -1;
  const n = t.trim(), a = (s) => s.module !== void 0 && (s.module.identifier === n || s.module.id === n), o = e.findIndex((s) => a(s) && s.architecture !== !0);
  return o >= 0 ? o : e.findIndex(a);
}
function Ti(e, t, n = !1) {
  return e.findIndex((a) => a.module?.id === t && a.architecture === !0 === n);
}
function Di(e, t) {
  const n = e.map((o, s) => ({ view: o, index: s })).filter(({ view: o }) => o.nodes.some((s) => s.id === t));
  return (n.find(({ view: o }) => o.module && o.nodes.some((s) => s.id === t && s.opens?.select !== t)) ?? n.find(({ view: o }) => o.module) ?? n[0])?.index ?? -1;
}
function Oi(e, t, n) {
  const a = e.bottom + 6;
  if (a + t <= n - 8) return a;
  const o = e.top - t - 6;
  return o >= 8 ? o : Math.max(8, Math.min(a, n - 8 - t));
}
function Pi(e, t, n = Wi(window, document), a = {}) {
  const o = wn(t), s = a.elementId === void 0 ? e.id || "case" : a.elementId;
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
    wheelMoves: !0,
    onSelect: null,
    ...a
  };
  const h = { navigatorHidden: null, glossaryHidden: !1, legendHidden: !0, view: null, fitted: !0, selected: null };
  let p = { teardown: () => {
  }, select: () => {
  }, clear: () => {
  } }, l = 0, u = !1, G = null;
  const y = (S, M) => {
    if (u) {
      G = [S, M];
      return;
    }
    p.teardown(), S !== l && (h.view = null, h.selected = null), l = S, u = !0;
    try {
      p = ji(e, t, o, S, M, h, n, y, c);
    } finally {
      u = !1;
    }
    const D = G;
    G = null, D && y(...D);
  }, E = Xt(o, c.view);
  y(E >= 0 ? E : 0, { select: null, focus: null, follow: !0 });
  const m = (S, M) => Array.isArray(S) && Array.isArray(M) ? S.join(" ") === M.join(" ") : S === M;
  return {
    update(S) {
      const M = c;
      c = { ...c, ...S };
      const D = (U) => U in S && !m(M[U], c[U]);
      if (D("view")) {
        const U = Xt(o, c.view);
        y(U >= 0 ? U : 0, { select: null, focus: null, follow: !1 });
        return;
      }
      if (D("outline") && (h.navigatorHidden = null), ["language", "show", "highlight", "outline", "narrowAt", "headings", "wheelMoves", "elementId", "prefix"].some(D) && y(l, { select: h.selected, focus: null, follow: !1, keepView: !0 }), "selected" in S)
        if (c.selected === null)
          h.selected !== null && p.clear();
        else {
          const { nodes: U } = o[l], $e = Ce(U, c.selected);
          $e >= 0 && U[$e].id !== h.selected && p.select(c.selected);
        }
    },
    destroy: () => p.teardown()
  };
}
function ji(e, t, n, a, o, s, c, h, p) {
  const { document: l } = c, u = sn(p.language ?? t.language), { elementId: G, prefix: y } = p, E = n[a], m = E.nodes, S = $n(m, p.show), M = Ln(E.outline, S, m), D = yn(t), Ie = Sn(t).flatMap((i) => {
    const r = Ii(u, i.symbol, i.group);
    return r ? [{ ...i, said: r }] : [];
  }), U = Fn(t), $e = Mn(t), Ye = m.map((i) => Nn(i, U, $e)), bt = yt(p.language ?? t.language);
  e.lang = bt;
  const X = G === null ? null : Cn(G, n), ln = (i) => X?.write(m[i].id) ?? null, vt = (i, r, d) => g(l, p.headings ? i === 1 ? "h1" : "h2" : "p", r, d), Ze = (i, r = !1) => Ti(n, i, r), we = [], b = (i, r, d, f) => {
    i.addEventListener(r, d, f), we.push(() => i.removeEventListener(r, d, f));
  }, Re = g(l, "header", "afv-bar");
  Re.setAttribute("part", "toolbar");
  const Se = vt(1, "afv-title", "");
  Se.id = `${y}title`, Se.append(...Bt(E).map((i) => i.language === void 0 ? i.text : J(g(l, "span", "", i.text), i.language)));
  const ye = g(l, "div", "afv-tools");
  ye.setAttribute("role", "group"), ye.setAttribute("aria-label", u.toolbar);
  const ce = K(l, u.navigator, u.navigator, "afv-navigator-toggle"), Et = K(l, u.zoomOut, "−", "afv-zoom-out"), Ft = K(l, u.zoomIn, "+", "afv-zoom-in"), Mt = K(l, u.fit, u.fit, "afv-fit"), Nt = g(l, "output", "afv-zoom-level"), Gt = [
    [u.panLeft, "←", "afv-pan-left", 1, 0],
    [u.panUp, "↑", "afv-pan-up", 0, 1],
    [u.panDown, "↓", "afv-pan-down", 0, -1],
    [u.panRight, "→", "afv-pan-right", -1, 0]
  ].map(([i, r, d, f, A]) => ({ made: K(l, i, r, d), dx: f, dy: A })), Qe = K(l, u.dark, u.dark, "afv-dark"), re = D.length > 0 ? K(l, u.glossary, u.glossary, "afv-glossary-toggle") : null, se = Ie.length > 0 ? K(l, u.legend, u.legend, "afv-legend-toggle") : null;
  ye.append(ce, ...re ? [re] : [], ...se ? [se] : [], Et, Ft, Mt, Nt, ...Gt.map((i) => i.made), Qe);
  let Q = null;
  if (n.length > 1) {
    const i = g(l, "label", "afv-view");
    Q = g(l, "select", "afv-view-picker"), Q.id = `${y}view`, i.htmlFor = Q.id, i.append(g(l, "span", "afv-view-label", u.view), Q), n.forEach((r, d) => {
      const f = g(l, "option", "", r.title), [A, ...w] = Bt(r);
      w.length === 0 && J(f, A.language), f.value = String(d), f.selected = d === a, Q.append(f);
    }), Re.append(Se, i, ye);
  } else Re.append(Se, ye);
  const de = g(l, "div", "afv-body"), $ = g(l, "nav", "afv-navigator");
  $.id = `${y}navigator`, $.setAttribute("part", "outline");
  const Le = vt(2, "afv-navigator-title", u.navigator);
  Le.id = `${y}navigator-title`, $.setAttribute("aria-labelledby", Le.id), ce.setAttribute("aria-controls", $.id), ce.setAttribute("aria-pressed", "true");
  const Y = g(l, "ul", "afv-tree");
  Y.setAttribute("role", "tree"), Y.setAttribute("aria-labelledby", Le.id), $.append(Le, Y);
  const F = g(l, "div", "afv-stage");
  F.setAttribute("part", "diagram"), F.tabIndex = 0, F.setAttribute("role", "region"), F.setAttribute("aria-label", u.drawing);
  const H = g(l, "aside", "afv-details");
  H.id = `${y}details`, H.setAttribute("part", "details"), H.setAttribute("aria-label", u.details), H.setAttribute("aria-live", "polite"), H.hidden = !0;
  const ue = g(l, "p", "afv-status");
  ue.setAttribute("role", "status");
  const et = g(l, "p", "afv-hidden-text", u.hint);
  et.id = `${y}hint`, Y.setAttribute("aria-describedby", et.id);
  const tt = g(l, "p", "afv-hidden-text", u.panHint);
  tt.id = `${y}pan-hint`, F.setAttribute("aria-describedby", `${Se.id} ${tt.id}`);
  const R = D.length > 0 ? g(l, "section", "afv-glossary") : null;
  R?.setAttribute("part", "glossary");
  const C = Ie.length > 0 ? g(l, "section", "afv-legend") : null;
  C?.setAttribute("part", "legend");
  const L = g(l, "div", "afv-tip");
  L.id = `${y}tip`, L.setAttribute("aria-live", "polite"), L.hidden = !0, de.append(F, H, $, ...R ? [R] : [], ...C ? [C] : []), de.classList.toggle("afv-has-glossary", R !== null), de.classList.toggle("afv-has-legend", C !== null), e.replaceChildren(Re, de, ue, et, tt, L);
  const B = mt(l, E.drawing, y);
  if (!B)
    return wt(e, { refused: "format" }, p.language ?? t.language), { teardown: () => {
    }, select: () => {
    }, clear: () => {
    } };
  const Ve = (E.drawing.attributes.viewBox ?? "0 0 1 1").split(/\s+/).map(Number);
  B.setAttribute("width", "100%"), B.setAttribute("height", "100%"), B.setAttribute("preserveAspectRatio", "xMinYMin meet"), F.append(B);
  const fe = l.createElementNS(q, "g");
  fe.setAttribute("class", "afv-marks"), fe.setAttribute("aria-hidden", "true");
  const cn = new Set(
    p.highlight.flatMap((i) => {
      const r = Ce(m, i);
      return r < 0 ? [] : _e(m, r).filter((d) => S[d]);
    })
  );
  for (const i of cn) {
    const r = l.createElementNS(q, "rect");
    r.setAttribute("class", "afv-highlight");
    const [d, f, A, w] = m[i].bounds;
    r.setAttribute("x", String(d - 6)), r.setAttribute("y", String(f - 6)), r.setAttribute("width", String(A + 12)), r.setAttribute("height", String(w + 12)), fe.append(r);
  }
  const We = l.createElementNS(q, "g");
  We.setAttribute("class", "afv-problem-marks"), We.setAttribute("aria-hidden", "true"), m.forEach((i, r) => {
    const { worst: d } = Ye[r];
    !d || !S[r] || !Array.isArray(i.mark) || We.append(Bi(l, i.mark, d));
  }), B.append(We);
  const Te = l.createElementNS(q, "g");
  Te.setAttribute("aria-hidden", "true"), fe.append(Te);
  const De = l.createElementNS(q, "rect");
  De.setAttribute("class", "afv-selection afv-hide");
  const Oe = l.createElementNS(q, "rect");
  Oe.setAttribute("class", "afv-ring afv-hide"), fe.append(De, Oe), B.append(fe);
  const he = l.createElementNS(q, "g");
  he.setAttribute("class", "afv-hits"), he.setAttribute("aria-hidden", "true");
  const kt = (i, r, d) => {
    const f = l.createElementNS(q, "rect");
    f.setAttribute("class", `afv-hit ${r}`);
    const [A, w, v, I] = i;
    f.setAttribute("x", String(A)), f.setAttribute("y", String(w)), f.setAttribute("width", String(Math.max(0, v))), f.setAttribute("height", String(Math.max(0, I))), Object.assign(f.dataset, d), he.append(f);
  };
  m.forEach((i, r) => {
    if (S[r]) {
      if (i.opens && Ze(i.opens.package, i.opens.architecture) >= 0)
        for (const d of i.opens.areas ?? []) kt(d, "afv-hit-open", { open: String(r) });
      (i.terms ?? []).forEach((d, f) => {
        D[d.term] && kt(d.area, "afv-hit-term", { termOf: String(r), use: String(f) });
      });
    }
  }), B.append(he);
  let k = { x: 0, y: 0, scale: 1 }, x = { width: 1, height: 1 }, ge = !0, V = M.length > 0 ? 0 : -1, ee = /* @__PURE__ */ new Set(), nt = !1, be = null;
  const dn = m.map((i) => B.querySelector(`[id="${CSS.escape(y + i.element)}"]`));
  m.forEach((i, r) => {
    const d = dn[r];
    d && (d.dataset.node = String(r), S[r] || d.classList.add("afv-hide"));
  });
  const it = B.querySelector(".af-edges")?.children ?? null;
  if (it && !S.every(Boolean)) {
    const i = Rn(E.edges, it.length, m, S);
    [...it].forEach((r, d) => {
      i[d] || r.classList.add("afv-hide");
    });
  }
  const te = M.map((i, r) => {
    const d = m[i.node], f = g(l, "li", i.reference ? "afv-row afv-reference" : "afv-row");
    f.setAttribute("role", "treeitem"), f.tabIndex = -1, f.dataset.row = String(r), f.dataset.node = String(i.node);
    const A = Si(M, r);
    f.setAttribute("aria-level", String(i.level)), f.setAttribute("aria-posinset", String(A.position)), f.setAttribute("aria-setsize", String(A.size)), f.setAttribute("aria-selected", "false"), f.style.setProperty("--afv-level", String(i.level));
    const w = g(l, "span", "afv-row-toggle");
    w.setAttribute("aria-hidden", "true");
    const v = Ci(d), I = J(g(l, "span", "", v), d.labelLanguage), O = g(l, "span", "afv-row-label afv-case-text");
    if (v && (O.title = v), O.append(g(l, "span", "afv-hidden-text", `${xi(u, d, Ye[i.node].worst)} `)), i.reference) {
      const Z = g(l, "span", "", "↪ ");
      Z.setAttribute("aria-hidden", "true"), O.append(Z, I, g(l, "span", "afv-hidden-text", ` (${u.reference})`));
    } else O.append(I);
    return f.append(w, O, g(l, "span", "afv-row-meta af-mono", ut(d))), f;
  });
  Y.append(...te);
  const ve = (i, r, d) => {
    if (!r) {
      i.classList.add("afv-hide");
      return;
    }
    const [f, A, w, v] = r;
    i.setAttribute("x", String(f - d)), i.setAttribute("y", String(A - d)), i.setAttribute("width", String(w + 2 * d)), i.setAttribute("height", String(v + 2 * d)), i.classList.remove("afv-hide");
  }, Pe = () => {
    B.setAttribute("viewBox", Gi(k, x)), Nt.textContent = oe(u.zoomLevel, { percent: Math.round(k.scale * 100) });
  }, z = (i, r = !1) => {
    k = i, ge = r, s.view = k, s.fitted = ge, Pe();
  }, je = (i) => m[i].bounds, xt = (i) => {
    Te.replaceChildren(), i !== null && m.forEach((r, d) => {
      if (d === i || r.id !== m[i].id || !S[d]) return;
      const f = l.createElementNS(q, "rect");
      f.setAttribute("class", "afv-selection"), ve(f, r.bounds, 3), Te.append(f);
    });
  }, Ee = () => {
    const i = new Set(St(M, ee));
    te.forEach((r, d) => {
      r.hidden = !i.has(d), Ae(M, d) && r.setAttribute("aria-expanded", String(!ee.has(d))), r.tabIndex = d === V ? 0 : -1;
    }), ve(Oe, nt && V >= 0 ? je(M[V].node) : null, 5);
  }, Ct = (i) => {
    const r = te[i];
    if (!r || $.hidden) return;
    const d = $.getBoundingClientRect(), f = r.getBoundingClientRect();
    f.top < d.top ? $.scrollTop -= d.top - f.top + 4 : f.bottom > d.bottom && ($.scrollTop += f.bottom - d.bottom + 4);
  }, ne = (i, r, d, f = "", A) => {
    i.append(g(l, "dt", "", r), J(g(l, "dd", f, d), A));
  }, un = (i) => {
    const r = m[i], d = g(l, "div", "afv-details-head"), f = g(l, "h2", "afv-details-title", [At(u, r), ut(r)].filter(Boolean).join(" ")), A = K(l, u.close, "×", "afv-close");
    A.addEventListener("click", () => Fe(!0)), d.append(f, A);
    const w = g(l, "dl", "afv-details-list");
    if (ne(w, u.kind, At(u, r)), r.identifier && ne(w, u.identifier, r.identifier, "afv-case-text af-mono"), r.name && ne(w, u.name, r.name, "afv-case-text", r.nameLanguage), r.statement) {
      const W = J(g(l, "dd", "afv-case-text afv-description"), r.statementLanguage);
      for (const P of kn(r.statement, r.terms)) {
        const Ge = typeof P == "string" ? void 0 : D[P.use.term];
        if (typeof P == "string" || !Ge) {
          W.append(typeof P == "string" ? P : P.text);
          continue;
        }
        const _ = g(l, "button", "afv-term", P.text);
        _.type = "button", _.setAttribute("aria-expanded", "false"), _.setAttribute("aria-controls", L.id), _.addEventListener("click", () => N === _ ? ae(!1) : at(Ge, _, _)), _.addEventListener("keydown", (Ot) => {
          Ot.key === "Escape" && N === _ && (Ot.stopPropagation(), ae(!0));
        }), W.append(_);
      }
      w.append(g(l, "dt", "", u.statement), W);
    }
    r.away && ne(w, u.module, r.away.module, "afv-case-text"), r.sacm && (ne(w, u.sacmClass, r.sacm.class, "afv-literal"), r.sacm.declaration && ne(w, u.declaration, r.sacm.declaration, "afv-literal"), ne(w, u.sacmId, r.id, "afv-literal"));
    const v = [
      r.defeated === !0 && u.defeated,
      r.undeveloped && u.undeveloped,
      r.supportedByContract && u.supportedByContract,
      r.uninstantiated && u.uninstantiated,
      r.public && u.public
    ].filter(
      (W) => typeof W == "string"
    );
    v.length > 0 && ne(w, u.marks, v.join(u.listSeparator));
    const I = Array.isArray(r.locationLanguages) ? r.locationLanguages : [], O = (Array.isArray(r.locations) ? r.locations : []).map((W, P) => ({ text: W, language: I[P] })).filter(({ text: W }) => typeof W == "string");
    O.length > 0 && w.append(g(l, "dt", "", u.location));
    for (const { text: W, language: P } of O) {
      const Ge = g(l, "dd", "afv-location-value");
      Ge.append(J(wi(l, W), P)), w.append(Ge);
    }
    const Z = [d, w], pe = Ye[i];
    pe.problems.length > 0 && Z.push(Ui(l, u, bt, pe.problems)), pe.findings.length > 0 && Z.push(Hi(l, u, pe.findings));
    const me = r.opens ? Ze(r.opens.package, r.opens.architecture) : -1;
    if (r.opens && me >= 0) {
      const W = K(l, oe(u.openModule, { module: n[me].module?.identifier ?? "" }), oe(u.openModule, { module: n[me].module?.identifier ?? "" }), "afv-open-module"), P = r.opens.select ?? null;
      W.addEventListener("click", () => h(me, { select: P, focus: "tree", follow: !1 })), Z.push(W);
    }
    H.replaceChildren(...Z), H.hidden = !1;
  }, Fe = (i) => {
    H.hidden || (ae(!1), H.hidden = !0, i && V >= 0 && te[V].focus({ preventScroll: !0 }));
  };
  let N = null, Me = !1, Be = 0;
  const ie = () => {
    c.window.clearTimeout(Be), Be = 0;
  };
  we.push(ie);
  const at = (i, r, d, f = !1) => {
    ie(), N && N !== d && N instanceof HTMLElement && N.setAttribute("aria-expanded", "false"), N = d, Me = f;
    const A = Pt(i), v = [J(g(l, "p", "afv-tip-term afv-reader-text", A), jt(i))];
    A !== i.value && v.push(J(g(l, "p", "afv-tip-value afv-reader-text", i.value), ft)), v.push(Kt(l, "p", i, "afv-tip-definition ", u)), L.replaceChildren(...v), L.hidden = !1, d instanceof HTMLElement && d.setAttribute("aria-expanded", "true");
    const I = r.getBoundingClientRect(), O = L.offsetWidth, Z = L.offsetHeight, pe = c.window.innerWidth, me = Math.max(8, Math.min(I.left, pe - O - 8)), W = Oi(I, Z, c.window.innerHeight);
    L.style.left = `${Math.round(me)}px`, L.style.top = `${Math.round(W)}px`;
  }, ae = (i) => {
    if (ie(), !N) return;
    const r = N;
    N = null, Me = !1, L.hidden = !0, L.replaceChildren(), r instanceof HTMLElement && (r.setAttribute("aria-expanded", "false"), i && r.focus());
  }, It = (i) => {
    const r = Number(i.dataset.termOf), d = m[r]?.terms?.[Number(i.dataset.use)], f = d ? D[d.term] : void 0;
    return f ? { term: f, node: r } : null;
  };
  b(he, "pointerover", (i) => {
    const r = i.target.closest?.(".afv-hit-term");
    if (!r || i.pointerType === "touch") return;
    if (N === r) {
      ie();
      return;
    }
    if (N && !Me) return;
    const d = It(r);
    d && (ie(), Be = c.window.setTimeout(() => at(d.term, r, r, !0), Ri));
  });
  const $t = () => {
    if (!Me) {
      ie();
      return;
    }
    ie(), Be = c.window.setTimeout(() => ae(!1), Li);
  };
  b(he, "pointerout", (i) => {
    i.target.closest?.(".afv-hit-term") && $t();
  }), b(L, "pointerenter", () => {
    Me && ie();
  }), b(L, "pointerleave", $t), b(c.document, "keydown", (i) => {
    i.key !== "Escape" || !N || (i.stopPropagation(), ae(N instanceof HTMLElement && c.root.activeElement === N));
  }), b(c.document, "pointerdown", (i) => {
    if (!N) return;
    const r = i.composedPath()[0] ?? i.target;
    L.contains(r) || r === N || N instanceof HTMLElement && N.contains(r) || ae(!1);
  });
  const le = (i, r = !1, d = !1, f = !1) => {
    if (!S[i]) return;
    s.selected = m[i].id;
    const A = vi(M, ee, xe(m, i, S));
    if (A && (ee = A.folded, r || (V = A.row)), te.forEach((w, v) => w.setAttribute("aria-selected", String(v === A?.row))), Ee(), A && Ct(A.row), ve(De, je(i), 3), xt(i), un(i), ue.textContent = "", X && !f) {
      const w = c.window.location, v = ln(i) ?? "";
      w.hash !== v && c.window.history.replaceState(null, "", v || `${w.pathname}${w.search}`);
    }
    d && p.onSelect?.({ node: m[i], name: In(m, i), view: E }), c.window.requestAnimationFrame(() => {
      Ne(), z(_t(k, je(i), x));
    });
  }, fn = (i) => {
    V = i, Ee(), te[i].focus({ preventScroll: !0 }), Ct(i), z(_t(k, je(M[i].node), x));
  };
  b(Y, "keydown", (i) => {
    if (!(V < 0))
      if (yi(i.key)) {
        i.preventDefault();
        const r = bi(M, ee, V, i.key);
        ee = r.folded, fn(r.at);
      } else i.key === "Enter" || i.key === " " ? (i.preventDefault(), le(M[V].node, !0, !0)) : i.key === "Escape" && (N ? ae(!1) : Fe(!0));
  }), b(Y, "click", (i) => {
    const r = i.target.closest?.("[role=treeitem]");
    if (!r) return;
    const d = Number(r.dataset.row);
    if (i.target.closest(".afv-row-toggle") && Ae(M, d)) {
      const f = Ei(M, ee, d, V);
      ee = f.folded, V = f.at, Ee();
      return;
    }
    V = d, r.focus({ preventScroll: !0 }), le(M[d].node, !0, !0);
  }), b(Y, "focusin", (i) => {
    nt = !0;
    const r = i.target.closest?.("[role=treeitem]");
    r && (V = Number(r.dataset.row)), Ee();
  }), b(Y, "focusout", () => {
    nt = !1, ve(Oe, null, 0);
  }), b(F, "keydown", (i) => {
    if (i.target !== F) return;
    const d = { ArrowLeft: [1, 0], ArrowRight: [-1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }[i.key];
    d ? (i.preventDefault(), z(Je(k, d[0] * x.width * ze, d[1] * x.height * ze))) : i.key === "+" || i.key === "=" ? z(ke(k, He, { x: x.width / 2, y: x.height / 2 })) : i.key === "-" ? z(ke(k, 1 / He, { x: x.width / 2, y: x.height / 2 })) : i.key === "Escape" && (N ? ae(!1) : Fe(!1));
  }), b(H, "keydown", (i) => {
    i.key === "Escape" && !N && Fe(!0);
  });
  let T = null;
  b(F, "pointerdown", (i) => {
    i.button === 0 && (T = { id: i.pointerId, x: i.clientX, y: i.clientY, dragging: !1 });
  }), b(F, "pointermove", (i) => {
    if (!T || T.id !== i.pointerId) return;
    const r = i.clientX - T.x, d = i.clientY - T.y;
    !T.dragging && Math.hypot(r, d) < $i || (T.dragging || (T.dragging = !0, F.setPointerCapture?.(i.pointerId), F.classList.add("afv-dragging")), z(Je(k, r, d)), T.x = i.clientX, T.y = i.clientY);
  });
  const Rt = (i) => {
    if (!T || T.id !== i.pointerId) return;
    const r = T.dragging;
    if (T = null, F.classList.remove("afv-dragging"), r || i.type === "pointercancel") return;
    const d = i.target, f = d.closest?.(".afv-hit-open");
    if (f) {
      const I = m[Number(f.dataset.open)]?.opens, O = I ? Ze(I.package, I.architecture) : -1;
      if (I && O >= 0) {
        h(O, { select: I.select ?? null, focus: "tree", follow: !1 });
        return;
      }
    }
    const A = d.closest?.(".afv-hit-term"), w = A ? It(A) : null;
    if (A && w) {
      le(w.node, !1, !0), at(w.term, A, A);
      return;
    }
    const v = d.closest?.("[data-node]");
    v && le(Number(v.dataset.node), !1, !0);
  };
  b(F, "pointerup", Rt), b(F, "pointercancel", Rt);
  let ot = null;
  b(
    F,
    "wheel",
    (i) => {
      if (!(i.ctrlKey || i.metaKey) && (!p.wheelMoves || de.scrollHeight > de.clientHeight)) return;
      i.preventDefault();
      const d = F.getBoundingClientRect(), f = i.deltaMode === 1 ? 16 : i.deltaMode === 2 ? x.height : 1, A = Tn(i, ot, i.timeStamp);
      ot = Dn(i, A, i.timeStamp, ot);
      const w = On(i, A, f);
      z(
        w.kind === "zoom" ? ke(k, w.factor, { x: i.clientX - d.left, y: i.clientY - d.top }) : Je(k, w.dx, w.dy)
      );
    },
    { passive: !1 }
  );
  const Lt = () => ({ x: x.width / 2, y: x.height / 2 });
  b(Ft, "click", () => z(ke(k, He, Lt()))), b(Et, "click", () => z(ke(k, 1 / He, Lt()))), b(Mt, "click", () => z(lt(Ve, x), !0));
  for (const i of Gt)
    b(i.made, "click", () => z(Je(k, i.dx * x.width * ze, i.dy * x.height * ze)));
  if (b(ce, "click", () => {
    $.hidden = !$.hidden, s.navigatorHidden = $.hidden, ce.setAttribute("aria-pressed", String(!$.hidden)), c.window.requestAnimationFrame(() => Ne());
  }), $.hidden = s.navigatorHidden ?? p.outline === "none", ce.setAttribute("aria-pressed", String(!$.hidden)), re && R && (R.id = `${y}glossary`, re.setAttribute("aria-controls", R.id), R.hidden = s.glossaryHidden, re.setAttribute("aria-pressed", String(!R.hidden)), b(re, "click", () => {
    R.hidden = !R.hidden, s.glossaryHidden = R.hidden, re.setAttribute("aria-pressed", String(!R.hidden)), c.window.requestAnimationFrame(() => Ne());
  })), se && C && (C.id = `${y}legend`, se.setAttribute("aria-controls", C.id), C.hidden = s.legendHidden, se.setAttribute("aria-pressed", String(!C.hidden)), b(se, "click", () => {
    C.hidden = !C.hidden, s.legendHidden = C.hidden, se.setAttribute("aria-pressed", String(!C.hidden)), c.window.requestAnimationFrame(() => Ne());
  })), Q) {
    const i = Q;
    b(i, "change", () => {
      const r = Number(i.value);
      r === a || !n[r] || h(r, { select: null, focus: "picker", follow: !1 });
    });
  }
  const rt = () => Qe.setAttribute("aria-pressed", String(c.theme.isDark()));
  if (b(Qe, "click", () => {
    c.theme.toggle(), rt();
  }), we.push(c.theme.watch(rt)), rt(), R) {
    const i = g(l, "h2", "afv-glossary-title", u.glossary);
    i.id = `${y}glossary-title`, R.setAttribute("aria-labelledby", i.id);
    const r = g(l, "dl", "afv-glossary-list");
    for (const d of D) {
      const f = Pt(d), A = g(l, "dt", "afv-glossary-term afv-reader-text");
      A.append(J(g(l, "span", "", f), jt(d))), f !== d.value && A.append(" ", J(g(l, "span", "afv-glossary-value", `(${d.value})`), ft)), r.append(A, Kt(l, "dd", d, "", u));
    }
    R.append(i, r);
  }
  if (C) {
    const i = g(l, "h2", "afv-legend-title", u.legend);
    i.id = `${y}legend-title`, C.setAttribute("aria-labelledby", i.id), C.tabIndex = 0, C.append(i);
    let r = null, d = "";
    for (const f of Ie) {
      (!r || f.group !== d) && (d = f.group, r = g(l, "ul", "afv-legend-list"), C.append(g(l, "h3", "afv-legend-group", f.said.group), r));
      const A = g(l, "li", "afv-legend-entry");
      A.dataset.symbol = f.symbol;
      const w = g(l, "div", "afv-legend-picture"), v = mt(l, f.drawing, `${y}legend-`);
      v && w.append(v);
      const I = g(l, "div", "afv-legend-words");
      I.append(g(l, "span", "afv-legend-name", f.said.name), g(l, "span", "afv-hidden-text", ": "), g(l, "span", "afv-legend-meaning", f.said.meaning)), A.append(w, I), r.append(A);
    }
  }
  const Vt = () => {
    if (!X) return;
    const i = X.read(c.window.location.hash);
    if (i === null) return;
    if (typeof i != "string") {
      ue.textContent = oe(u.noSuchNode, { name: i.missing });
      return;
    }
    const r = m.findIndex((f) => f.id === i), d = r < 0 ? r : xe(m, r, S);
    if (d >= 0 && !S[d]) {
      ue.textContent = oe(u.noSuchNode, { name: c.window.location.hash.slice(1) });
      return;
    }
    if (d < 0) {
      const f = Di(n, i);
      f >= 0 && f !== a && h(f, { select: i, focus: null, follow: !1 });
      return;
    }
    le(d);
  };
  X && b(c.window, "hashchange", Vt);
  const Wt = () => e.classList.toggle("afv-below", p.outline === "below" || p.narrowAt !== null && e.clientWidth <= p.narrowAt), Ne = () => {
    Wt();
    const i = { width: Math.max(1, F.clientWidth), height: Math.max(1, F.clientHeight) };
    i.width === x.width && i.height === x.height || (x = i, ge && (k = lt(Ve, x), s.view = k), be || Pe());
  }, st = new ResizeObserver(() => Ne());
  st.observe(F), st.observe(e), we.push(() => st.disconnect()), b(c.window, "beforeprint", () => {
    be = k;
    const [i, r, d, f] = Ve;
    B.setAttribute("viewBox", `${i} ${r} ${d} ${f}`);
  }), b(c.window, "afterprint", () => {
    be && (k = be), be = null, Pe();
  }), Wt(), x = { width: Math.max(1, F.clientWidth), height: Math.max(1, F.clientHeight) };
  const Tt = o.keepView === !0 ? s.view : null;
  ge = Tt === null || s.fitted, k = ge ? lt(Ve, x) : Tt, s.view = k, s.fitted = ge, Pe(), Ee();
  const Dt = (i) => {
    const r = Ce(m, i), d = r < 0 ? r : xe(m, r, S);
    d >= 0 && le(d, !1, !1, !0);
  }, hn = X ? c.window.location.hash : "";
  if (o.follow && X && X.read(hn) !== null) Vt();
  else if (o.select !== null) {
    const i = m.findIndex((d) => d.id === o.select), r = i < 0 ? i : xe(m, i, S);
    r >= 0 && le(r, !1, !1, o.keepView === !0);
  } else if (o.follow && p.selected !== null) Dt(p.selected);
  else if (!o.follow) {
    ue.textContent = "";
    const i = c.window.location;
    X && i.hash.startsWith(`#${G}.`) && c.window.history.replaceState(null, "", `${i.pathname}${i.search}`);
  }
  return o.focus === "picker" ? Q?.focus() : o.focus === "tree" && V >= 0 && te[V].focus({ preventScroll: !0 }), {
    teardown: () => {
      for (const i of we.splice(0)) i();
      e.replaceChildren();
    },
    select: Dt,
    clear: () => {
      s.selected = null, te.forEach((i) => i.setAttribute("aria-selected", "false")), ve(De, null, 3), xt(null), Fe(!1);
    }
  };
}
function Bi(e, t, n) {
  const [a, o] = t.map((h) => Number.isFinite(h) ? h : 0), s = e.createElementNS(q, "g");
  s.setAttribute("class", `afv-problem-mark afv-${n}`);
  const c = (h, p) => {
    const l = e.createElementNS(q, h);
    for (const [u, G] of Object.entries(p)) l.setAttribute(u, String(G));
    s.append(l);
  };
  return n === "error" ? (c("circle", { class: "afv-mark-ground", cx: a, cy: o, r: 8 }), c("path", { class: "afv-mark-glyph", d: `M${a - 3.2} ${o - 3.2}L${a + 3.2} ${o + 3.2}M${a + 3.2} ${o - 3.2}L${a - 3.2} ${o + 3.2}` })) : (c("path", { class: "afv-mark-ground", d: `M${a} ${o - 8}L${a + 8.5} ${o + 7}L${a - 8.5} ${o + 7}Z` }), c("path", { class: "afv-mark-glyph", d: `M${a} ${o - 3}L${a} ${o + 1.5}M${a} ${o + 4.2}L${a} ${o + 4.3}` })), s;
}
function Ui(e, t, n, a) {
  const o = g(e, "section", "afv-problems"), s = g(e, "ul", "afv-issue-list");
  for (const c of a) {
    const h = g(e, "li", `afv-problem afv-${c.severity}`), p = si(
      {
        code: c.code,
        arguments: c.arguments,
        elements: c.elements.map((l) => ({ id: String(l.id), identifier: l.identifier ?? null, kind: l.kind ?? null }))
      },
      n
    );
    h.append(
      g(e, "span", "afv-severity", c.severity === "error" ? t.error : t.warning),
      g(e, "span", "afv-issue-text afv-reader-text", p),
      g(e, "span", "afv-issue-meta afv-literal", [c.code, c.requirement].filter(Boolean).join(" · "))
    ), s.append(h);
  }
  return o.append(g(e, "h3", "afv-section-title", t.problems), s), o;
}
function Hi(e, t, n) {
  const a = g(e, "section", "afv-findings"), o = g(e, "ul", "afv-issue-list");
  for (const s of n) {
    const c = g(e, "li", "afv-finding"), h = g(e, "p", "afv-finding-head", oe(t.finding, { id: s.id }));
    s.stale === !0 && h.append(" ", g(e, "span", "afv-finding-stale", `(${t.stale})`));
    const p = g(e, "ul", "afv-guidelines");
    for (const l of s.guidelines) {
      if (typeof l?.id != "string") continue;
      const u = g(e, "li", "");
      u.append(g(e, "span", "afv-literal", l.id)), typeof l.title == "string" && l.title !== "" && u.append(" ", g(e, "span", "afv-reader-text", l.title)), p.append(u);
    }
    if (c.append(h, p, g(e, "p", "afv-issue-text afv-reader-text", s.problem)), typeof s.repair == "string" && s.repair !== "") {
      const l = g(e, "dl", "afv-finding-repair");
      l.append(g(e, "dt", "", t.repair), g(e, "dd", "afv-reader-text", s.repair)), c.append(l);
    }
    o.append(c);
  }
  return a.append(g(e, "h3", "afv-section-title", t.findings), o), a;
}
const Yt = "af-diagram", zi = ["src", "view", "show", "highlight", "selected", "outline", "theme", "lang"], Ji = "af-diagram-1.css";
function qi(e) {
  return typeof e == "string" && e.length < 300 && /\.woff2$/i.test(e) && !/[/\\]/.test(e) && !e.startsWith(".");
}
function _i(e, t) {
  return Array.isArray(e.fonts) ? e.fonts.filter((n) => n && ["sans", "sansJp", "mono"].includes(n.family) && (n.weight === 400 || n.weight === 600) && qi(n.file)).map((n) => ({ ...n, url: new URL(encodeURIComponent(n.file), t).href })) : [];
}
const Ki = ["'Hiragino Sans'", "'Yu Gothic UI'", "'Noto Sans CJK JP'", "'Noto Sans JP'"];
function Xi(e) {
  const t = (n) => `'${n}'`;
  return {
    sans: [t(e.sans), t(e.sansJp), "system-ui", ...Ki, "sans-serif"].join(","),
    mono: [t(e.mono), t(e.sans), t(e.sansJp), "ui-monospace", "monospace"].join(",")
  };
}
function Yi(e) {
  const t = (e ?? "").trim().toLowerCase();
  return t === "below" || t === "none" ? t : "beside";
}
function Zi(e) {
  return e === "light" || e === "dark" ? e : null;
}
let ct = null;
const dt = /* @__PURE__ */ new Map(), Zt = /* @__PURE__ */ new Map();
let Qt = 0, qe = 0;
function Qi() {
  return ct ??= fetch(new URL(Ji, import.meta.url)).then((e) => {
    if (!e.ok) throw new Error(String(e.status));
    return e.text();
  }).then((e) => {
    const t = new CSSStyleSheet();
    return t.replaceSync(e), t;
  }).catch((e) => {
    throw ct = null, e;
  }), ct;
}
function ea(e) {
  let t = dt.get(e);
  return t || (t = fetch(e, { credentials: "same-origin" }).then((n) => n.ok ? n.text() : Promise.reject(new Error(String(n.status)))).then((n) => pn(n)), t.catch(() => dt.delete(e)), dt.set(e, t)), t;
}
function ta(e, t) {
  const n = _i(t, import.meta.url), a = n.map((s) => `${s.family} ${s.weight} ${s.url}`).join(`
`);
  let o = Zt.get(a);
  if (!o) {
    qe += 1;
    const s = { sans: `af-diagram-${qe}-sans`, sansJp: `af-diagram-${qe}-sans-jp`, mono: `af-diagram-${qe}-mono` }, c = n.map((h) => {
      const p = new FontFace(s[h.family], `url("${h.url}") format("woff2")`, { weight: String(h.weight), style: "normal" });
      return e.fonts.add(p), p.load().catch(() => null);
    });
    o = Promise.all(c).then(() => {
      const { sans: h, mono: p } = Xi(s), l = new CSSStyleSheet();
      return l.replaceSync(`:host{--afv-sans:${h};--afv-mono:${p}}`), l;
    }), Zt.set(a, o);
  }
  return o;
}
class na extends HTMLElement {
  // The id too, which names the element in links (DX21).
  static observedAttributes = [...zi, "id"];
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
    super(), this.#i = this.attachShadow({ mode: "open" }), Qt += 1, this.#l = `af-diagram-${Qt}-`, this.#t = this.ownerDocument.createElement("div"), this.#t.className = "af-viewer", this.#i.append(this.#t);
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
    n === a || !this.isConnected || (t === "src" ? this.#d() : t === "theme" ? this.#s() : t === "selected" ? this.#o || this.#e?.update({ selected: a }) : this.#e?.update(this.#c()));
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
      show: this.hasAttribute("show") ? Ut(this.getAttribute("show")) : null,
      highlight: Ut(this.getAttribute("highlight")),
      selected: this.getAttribute("selected"),
      outline: Yi(this.getAttribute("outline")),
      narrowAt: 760,
      headings: !1,
      wheelMoves: !1,
      onSelect: (t) => this.#u(t)
    };
  }
  /** The reader chose a node: written to `selected`, and told to the page. */
  #u({ node: t, name: n, view: a }) {
    this.#o = !0;
    try {
      this.setAttribute("selected", n);
    } finally {
      this.#o = !1;
    }
    const o = { id: t.id, identifier: t.identifier, name: t.name ?? null, kind: t.kind, selected: n, view: a.module?.id ?? null };
    t.sacm && (o.sacm = { ...t.sacm }), this.dispatchEvent(new CustomEvent("af-select", { detail: o, bubbles: !0, composed: !0 }));
  }
  /** The page as the viewer holds it: the element's shadow root, and light and dark as its `theme` chooses. */
  #f() {
    const t = this.ownerDocument, n = {
      isDark: () => {
        const a = Zi(this.getAttribute("theme"));
        return a === null ? this.#n?.matches ?? !1 : a === "dark";
      },
      toggle: () => this.setAttribute("theme", n.isDark() ? "light" : "dark"),
      watch: (a) => (this.#r.add(a), () => this.#r.delete(a))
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
    const o = this.ownerDocument;
    try {
      const s = new URL(a, o.baseURI).href, [c, h] = await Promise.all([Qi(), ea(s)]);
      if (t !== this.#a) return;
      if (this.#i.adoptedStyleSheets = [c], mn(h)) {
        wt(this.#t, h, n());
        return;
      }
      const p = await ta(o, h);
      if (t !== this.#a) return;
      this.#i.adoptedStyleSheets = [c, p], this.#e = Pi(this.#t, h, this.#f(), this.#c());
    } catch {
      if (t !== this.#a) return;
      wt(this.#t, { refused: "load" }, n());
    }
  }
}
function ia(e = customElements) {
  return e.get(Yt) ? !1 : (e.define(Yt, na), !0);
}
ia();
export {
  zi as ATTRIBUTES,
  na as AfDiagram,
  Yt as TAG,
  Zi as chosenTheme,
  ia as define,
  _i as fontsOf,
  qi as isFontFile,
  Yi as outlinePlace,
  Xi as stacks
};