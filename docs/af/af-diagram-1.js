const Nn = "af-diagram";
function yt(e) {
  return e.module ? `[${e.module}]${e.identifier}` : e.identifier;
}
const _ = (e) => typeof e == "object" && e !== null && !Array.isArray(e);
function En(e) {
  let t;
  try {
    t = JSON.parse(e);
  } catch {
    return { refused: "format" };
  }
  return !_(t) || t.format !== Nn ? { refused: "format" } : typeof t.version != "number" ? { refused: "format" } : t.version !== 1 ? { refused: "version", version: t.version } : !_(t.drawing) || !Array.isArray(t.nodes) || !Array.isArray(t.outline) ? { refused: "format" } : t;
}
function Fn(e) {
  return "refused" in e;
}
function Gn(e) {
  return _(e) && _(e.drawing) && Array.isArray(e.nodes) && Array.isArray(e.outline) && typeof e.title == "string";
}
function Cn(e) {
  const t = Array.isArray(e.modules) ? e.modules.filter(Gn) : [];
  return [{ title: e.title, titleParts: e.titleParts, module: e.module, architecture: e.architecture, drawing: e.drawing, nodes: e.nodes, outline: e.outline, edges: e.edges }, ...t];
}
function kn(e) {
  return Array.isArray(e.legend) ? e.legend.filter((t) => _(t) && typeof t.symbol == "string" && typeof t.group == "string" && _(t.drawing)) : [];
}
function In(e) {
  return Array.isArray(e.glossary) ? e.glossary.filter((t) => _(t) && typeof t.value == "string") : [];
}
const $n = /* @__PURE__ */ new Set(["goal", "strategy", "solution", "context", "assumption", "justification", "moduleReference", "contractReference", "choice", "neutral", "module", "contract"]);
function Tn(e) {
  if (!_(e) || typeof e.name != "string" || !_(e.value)) return null;
  const { type: t, value: n } = e.value;
  return t === "text" && typeof n == "string" ? { name: e.name, value: { type: t, value: n } } : t === "count" && typeof n == "number" && Number.isFinite(n) ? { name: e.name, value: { type: t, value: n } } : null;
}
function Rn(e) {
  return !_(e) || typeof e.id != "string" ? null : {
    id: e.id,
    ...typeof e.identifier == "string" ? { identifier: e.identifier } : {},
    ...typeof e.kind == "string" && $n.has(e.kind) ? { kind: e.kind } : {}
  };
}
function Ln(e) {
  return Array.isArray(e.problems) ? e.problems.map((t) => !_(t) || typeof t.code != "string" || t.severity !== "error" && t.severity !== "warning" || !Array.isArray(t.arguments) || !Array.isArray(t.elements) ? null : {
    code: t.code,
    severity: t.severity,
    ...typeof t.requirement == "string" ? { requirement: t.requirement } : {},
    arguments: t.arguments.map(Tn).filter((n) => n !== null),
    elements: t.elements.map(Rn).filter((n) => n !== null)
  }) : [];
}
function Wn(e) {
  return Array.isArray(e.findings) ? e.findings.map(
    (t) => _(t) && typeof t.id == "string" && typeof t.problem == "string" && Array.isArray(t.guidelines) ? t : null
  ) : [];
}
function Vn(e, t, n) {
  const i = (s, h) => Array.isArray(s) ? s.map((f) => Number.isInteger(f) ? h[f] : null).filter((f) => f != null) : [], a = { problems: i(e.problems, t), findings: i(e.findings, n) }, r = a.problems.some((s) => s.severity === "error") ? "error" : a.problems.length > 0 || a.findings.length > 0 ? "warning" : null;
  return { ...a, worst: r };
}
function Kt(e) {
  return e.name?.trim() || e.value;
}
function Xt(e) {
  return e.name?.trim() ? e.nameLanguage : wt;
}
const wt = "";
function K(e, t) {
  return t === null ? e.setAttribute("lang", Dn) : typeof t == "string" && e.setAttribute("lang", t.replace(/_/g, "-")), e;
}
const Dn = "en";
function Yt({ title: e, titleParts: t }) {
  return Array.isArray(t) && t.every((i) => _(i) && typeof i.text == "string") && t.map((i) => i.text).join("") === e ? t : [{ text: typeof e == "string" ? e : "" }];
}
function On(e, t = []) {
  const n = t.filter((r) => Number.isInteger(r.start) && Number.isInteger(r.end) && r.start >= 0 && r.end > r.start && r.end <= e.length).sort((r, s) => r.start - s.start), i = [];
  let a = 0;
  for (const r of n)
    r.start < a || (r.start > a && i.push(e.slice(a, r.start)), i.push({ use: r, text: e.slice(r.start, r.end) }), a = r.end);
  return a < e.length && i.push(e.slice(a)), i;
}
function Pn(e) {
  const t = /* @__PURE__ */ new Set(), n = [];
  for (const i of e)
    for (const a of i.nodes)
      t.has(a.id) || (t.add(a.id), n.push(a));
  return n;
}
function St(e, t) {
  if (t === "") return -1;
  const n = e.map((a, r) => ({ node: a, index: r })).filter(({ node: a, index: r }) => a.identifier.trim() === t && e.findIndex((s) => s.id === a.id) === r);
  if (n.length === 1) return n[0].index;
  const i = n.filter(({ node: a }) => !a.away);
  return i.length === 1 ? i[0].index : -1;
}
function Bn(e, t) {
  const n = t[0]?.nodes ?? [], i = t.length > 1 ? Pn(t) : n, a = (s) => {
    const h = s.startsWith("#") ? s.slice(1) : s, f = `${e}.`;
    if (!h.startsWith(f)) return null;
    let l;
    try {
      l = decodeURIComponent(h.slice(f.length));
    } catch {
      return { missing: h.slice(f.length) };
    }
    const u = St(i, l);
    if (u >= 0) return i[u].id;
    const w = St(n, l);
    return w >= 0 ? n[w].id : i.find((A) => A.id === l)?.id ?? { missing: l };
  };
  return { read: a, write: (s) => {
    const h = i.find((f) => f.id === s);
    if (!h) return null;
    for (const f of [h.identifier.trim(), s]) {
      if (f === "") continue;
      const l = `#${e}.${encodeURIComponent(f)}`;
      if (a(l) === s) return l;
    }
    return null;
  } };
}
function De(e, t) {
  const n = t.trim();
  if (n === "") return -1;
  const i = St(e, n);
  if (i >= 0) return i;
  const a = e.findIndex((r) => r.module !== void 0 && yt(r) === n);
  return a >= 0 ? a : e.findIndex((r) => r.id === n);
}
function jn(e, t) {
  const n = e[t], i = n.identifier.trim();
  return i !== "" && e[De(e, i)]?.id === n.id ? i : n.id;
}
function Zt(e) {
  return (e ?? "").split(/[\s,]+/).filter(Boolean);
}
function Ze(e, t) {
  const n = e[t]?.id;
  return e.flatMap((i, a) => i.id === n ? [a] : []);
}
function Le(e, t, n) {
  return Ze(e, t).find((i) => n[i]) ?? t;
}
function Hn(e, t) {
  if (t === null) return e.map(() => !0);
  const n = e.map(() => !1);
  for (const r of t) {
    const s = De(e, r);
    if (!(s < 0))
      for (const h of Ze(e, s)) n[h] = !0;
  }
  const i = new Set(e.filter((r, s) => n[s] && r.copyUnder === void 0).map((r) => r.id)), a = e.map((r, s) => n[s] && (r.copyUnder === void 0 || i.has(r.copyUnder)));
  return e.forEach((r, s) => {
    if (!n[s] || r.copyUnder === void 0) return;
    const h = Ze(e, s);
    h.some((f) => a[f]) || (a[h[0]] = !0);
  }), a;
}
function Un(e, t, n, i) {
  if (!Array.isArray(e) || e.length !== t) return Array.from({ length: t }, () => !0);
  const a = /* @__PURE__ */ new Map(), r = /* @__PURE__ */ new Map();
  n.forEach((l, u) => {
    l.copyUnder === void 0 ? a.set(l.id, i[u]) : r.set(l.id, (r.get(l.id) ?? /* @__PURE__ */ new Map()).set(l.copyUnder, i[u]));
  });
  const s = (l, u) => r.get(l)?.get(u) ?? a.get(l), h = e.map((l) => !l.toRelationship && a.get(l.from) === !0 && s(l.to, l.from) === !0), f = /* @__PURE__ */ new Map();
  e.forEach((l, u) => {
    f.has(l.relationship) || f.set(l.relationship, u);
  });
  for (let l = !0; l; )
    l = !1, e.forEach((u, w) => {
      if (h[w] || !u.toRelationship) return;
      const A = f.get(u.to);
      a.get(u.from) === !0 && A !== void 0 && h[A] && (h[w] = !0, l = !0);
    });
  return h;
}
function _n(e, t, n = []) {
  if (t.every(Boolean)) return [...e];
  const i = [], a = [];
  for (const r of e) {
    const s = r.node < n.length ? Le(n, r.node, t) : r.node;
    if (t[s]) {
      for (; a.length > 0 && a[a.length - 1] >= r.level; ) a.pop();
      i.push({ ...r, node: s, level: a.length + 1 }), a.push(r.level);
    }
  }
  return i;
}
const qn = 40, zn = 200;
function Jn(e, t, n) {
  return t && n - t.at >= 0 && n - t.at < zn ? t.device : e.deltaMode !== 0 || e.deltaX === 0 && Math.abs(e.deltaY) >= qn ? "mouse" : "touchpad";
}
function Kn(e, t, n, i) {
  return e.ctrlKey || e.metaKey || e.shiftKey || e.deltaY === 0 ? i : { device: t, at: n };
}
function Xn(e, t, n) {
  if (e.ctrlKey || e.metaKey || t === "mouse" && !e.shiftKey && e.deltaY !== 0) {
    const r = Math.max(-50, Math.min(50, e.deltaY * n));
    return { kind: "zoom", factor: Math.exp(-r * 0.01) };
  }
  let i = e.deltaX * n, a = e.deltaY * n;
  return e.shiftKey && i === 0 && ([i, a] = [a, 0]), { kind: "pan", dx: -i, dy: -a };
}
function Yn(e) {
  return e.join(", ");
}
const Qt = 160, Zn = 120, en = typeof Intl.Segmenter == "function" ? new Intl.Segmenter(void 0, { granularity: "sentence" }) : null, tn = typeof Intl.Segmenter == "function" ? new Intl.Segmenter(void 0, { granularity: "grapheme" }) : null;
function Qn(e) {
  return e.split(/\r\n|[\r\n\u2028\u2029\u0085]/).find((t) => t.trim() !== "")?.trim() ?? "";
}
const ei = /(?:(?:^|[\s(])(?:[Ee]\.[Gg]|[Ii]\.[Ee]|[Cc]f|[Vv]iz|[Vv]s|Mr|Mrs|Ms|Dr|Rev)|^(?:[0-9]+|[A-Za-z]))\.$/;
function ti(e) {
  const t = Qn(e);
  if (en === null) return t;
  let n = "";
  for (const { segment: i } of en.segment(t))
    if (n += i, !ei.test(n.trimEnd())) break;
  return n.trim();
}
function ni(e) {
  return tn === null ? [...e] : Array.from(tn.segment(e), (t) => t.segment);
}
function ii(e) {
  const t = ti(e), n = ni(t);
  if (n.length <= Qt) return t;
  const i = n.slice(0, Qt - 1);
  let a = -1;
  for (let r = i.length - 1; r >= Zn; r -= 1)
    if (/^\s$/u.test(i[r])) {
      a = r;
      break;
    }
  return `${(a >= 0 ? i.slice(0, a) : i).join("").trimEnd()}…`;
}
const ai = 57344, Qe = 57345, oi = 57355, [fn, ri, si, hn] = [ai, Qe, Qe + 9, oi].map((e) => String.fromCharCode(e)), li = new RegExp(`${fn}([${ri}-${si}]+)${hn}`);
function gn(e) {
  return fn + String(e).replace(/\d/g, (t) => String.fromCharCode(Qe + Number(t))) + hn;
}
function ci(e) {
  return e.split(li).map((t, n) => n % 2 === 0 ? t : Number([...t].map((i) => i.charCodeAt(0) - Qe).join("")));
}
function pn(e, t) {
  return ci(e).map((n) => typeof n == "string" ? n : t[n]?.text ?? gn(n)).join("");
}
const di = {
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
}, ui = {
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
}, fi = {
  en: "libSACM reported a finding about the file.",
  ja: "libSACM がファイルについて指摘しました。"
}, bt = {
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
}, vt = { en: ", ", ja: "、" }, hi = { en: "with no name", ja: "（名前なし）" }, gi = {
  en: { identifier: "ID", name: "name", statement: "description" },
  ja: { identifier: "ID", name: "名前", statement: "説明" }
}, pi = {
  en: { identifier: "identifier", version: "version", intent: "intent", applicability: "applicability", consequences: "consequences" },
  ja: { identifier: "識別子", version: "バージョン", intent: "意図", applicability: "適用可能性", consequences: "結果" }
};
function mi(e, t) {
  return e.split(" ").filter(Boolean).map((n) => gi[t][n] ?? n).join(vt[t]);
}
const Ai = /* @__PURE__ */ new Set(["error", "message", "reason", "detail", "label"]);
function ze(e, t) {
  return e.identifier === null ? e.id : e.kind ? `${bt[t][e.kind]} ${e.identifier}` : e.identifier;
}
function yi(e, t) {
  const { text: n, quoted: i } = wi(e, t);
  return pn(n, i);
}
function wi(e, t) {
  const n = t === "ja" ? ui : di, [i, a, r] = e.elements, s = [], h = (A) => e.arguments.find((v) => v.name === A)?.value.value, f = (A) => {
    const v = e.arguments.find((m) => m.name === A), y = String(v?.value.value ?? "");
    return v?.language === void 0 || y === "" ? y : (s.push({ text: y, language: v.language }), gn(s.length - 1));
  }, l = h("end"), u = Si(e, l !== void 0), w = n[u];
  if (w !== void 0) {
    const A = {
      a: i ? ze(i, t) : "",
      b: a ? ze(a, t) : "",
      // The lower end of a line part of its own confidence argument (AF-GSN-035).
      c: r ? ze(r, t) : "",
      kindA: bt[t][i?.kind ?? "neutral"],
      kindB: bt[t][a?.kind ?? "neutral"],
      all: e.elements.map((y) => ze(y, t)).join(vt[t]),
      identifier: i?.identifier ?? i?.id ?? "",
      end: l === void 0 ? "" : String(l),
      text: f("text"),
      name: f("name"),
      count: String(e.elements.length),
      // What libSACM's validation lists at most, in bytes, as MiB (SACM-SEC-004).
      limit: `${Math.round(Number(h("max") ?? 0) / 1048576)} MiB`,
      // A review finding (FI10): its id, and its problem's first line, which
      // the core gives, said as its summary, as the Review tab's row says it (#1031).
      finding: String(h("finding") ?? ""),
      problem: ii(String(h("problem") ?? "")),
      // The agent that filed it, if one did (FI5).
      // One with no name, which the core stamps blank (#965), as one.
      client: String(h("client") ?? "").trim() === "" ? hi[t] : String(h("client")),
      // An away element's own texts that differ (AF-GSN-015).
      differs: mi(String(h("differs") ?? ""), t),
      // The module that does not publish what an away element cites (AF-GSN-016).
      module: String(h("module") ?? ""),
      // The contract module whose top away goal cites a supported goal (AF-GSN-026).
      contract: String(h("contract") ?? ""),
      // A pattern's token, and the tokens a concrete node uses (AF-GSN-027 to 029).
      token: String(h("token") ?? ""),
      // The branch a location of a piece of evidence is on (EV.8, #998).
      branch: String(h("branch") ?? ""),
      tokens: String(h("tokens") ?? "").split(" {").map((y, m) => m === 0 ? y : `{${y}`).join(vt[t]),
      // What the pattern lacks (AF-GSN-031, AF-GSN-032).
      topic: pi[t][String(h("topic") ?? "")] ?? String(h("topic") ?? "")
    }, v = w.replace(/\{(\w+)\}/g, (y, m) => A[m] ?? `{${m}}`);
    return e.code.startsWith("SACM-") && e.code !== "SACM-SEC-004" ? { text: nn(pn(v, s), e), quoted: [] } : { text: v, quoted: s };
  }
  return { text: nn(fi[t], e), quoted: [] };
}
function Si(e, t) {
  const n = e.elements.length > 1;
  return (e.code === "AF-GSN-001" || e.code === "AF-GSN-025") && !n ? `${e.code}-self` : e.code === "AF-GSN-007" && n ? "AF-GSN-007-many" : e.code === "AF-GSN-027" && n ? "AF-GSN-027-many" : e.code === "AF-GSN-033" && e.arguments.some((i) => i.name === "tokens" && String(i.value.value).includes(" {")) ? "AF-GSN-033-many" : e.code === "AF-GSN-030" ? e.elements.length === 0 ? "AF-GSN-030-none" : n ? "AF-GSN-030-many" : e.code : e.code === "AF-GSN-034" && e.arguments.some((i) => i.name === "line") ? n ? "AF-GSN-034-line" : "AF-GSN-034-challenge" : e.code === "AF-VIEW-009" && t ? "AF-VIEW-009-end" : (e.code === "AF-REG-003" || e.code === "AF-REG-005") && !e.arguments.some((i) => i.name === "name") ? `${e.code}-id` : e.code === "check-evidence-state-fixed" && e.arguments.some((i) => i.name === "branch") ? "check-evidence-state-fixed-branch" : (e.code === "AF-REVIEW-101" || e.code === "AF-REVIEW-102") && e.arguments.some((i) => i.name === "client") ? `${e.code}-agent` : e.code;
}
function nn(e, t) {
  const n = t.arguments.filter((i) => !Ai.has(i.name)).filter((i) => i.value.type === "count" || i.value.value.length <= 80).map((i) => `${i.name}: ${String(i.value.value)}`);
  return n.length > 0 ? `${e} (${Yn(n)})` : e;
}
const bi = "http://www.w3.org/2000/svg", vi = "http://www.w3.org/XML/1998/namespace", Mi = /* @__PURE__ */ new Set(["svg", "g", "title", "desc", "rect", "circle", "ellipse", "line", "polyline", "polygon", "path", "text", "tspan"]);
function xi(e) {
  const t = e.toLowerCase();
  return t.startsWith("on") || t === "style" || t === "href" || t === "xmlns" ? !1 : t.includes(":") ? t === "xml:lang" || t === "xml:space" : /^[a-z][a-z0-9-]*$/.test(t);
}
function Ni(e) {
  return Mi.has(e);
}
const Ei = /* @__PURE__ */ new Set(["aria-labelledby", "aria-describedby"]);
function Mt(e, t, n) {
  if (!Ni(t.name)) return null;
  const i = e.createElementNS(bi, t.name);
  for (const [a, r] of Object.entries(t.attributes))
    xi(a) && (a === "id" ? i.setAttribute("id", n + r) : Ei.has(a) ? i.setAttribute(a, r.split(/\s+/).filter(Boolean).map((s) => n + s).join(" ")) : a.startsWith("xml:") ? i.setAttributeNS(vi, a, r) : i.setAttribute(a, r));
  for (const a of t.children)
    if (typeof a == "string") i.append(e.createTextNode(a));
    else {
      const r = Mt(e, a, n);
      r && i.append(r);
    }
  return i;
}
const Fi = /* @__PURE__ */ new Set(["https:", "http:", "mailto:"]);
function Gi(e) {
  if (e === "" || /[\u0000-\u0020\u007f-\u009f\u00a0\u1680\u2000-\u200f\u2028-\u202f\u205f-\u206f\u3000\ufeff\\]/.test(e)) return null;
  let t;
  try {
    t = new URL(e);
  } catch {
    return null;
  }
  return !Fi.has(t.protocol) || !e.startsWith(t.protocol) ? null : t.protocol === "mailto:" ? t.pathname !== "" ? t.href : null : !e.startsWith(`${t.protocol}//`) || t.hostname === "" || t.username !== "" || t.password !== "" ? null : t.href;
}
function Ci(e, t) {
  const n = Gi(t);
  if (n === null) {
    const a = e.createElement("span");
    return a.className = "afv-location afv-reader-text", a.textContent = t, a;
  }
  const i = e.createElement("a");
  return i.className = "afv-location afv-reader-text", i.href = n, i.rel = "noopener noreferrer", n.startsWith("mailto:") || (i.target = "_blank"), i.textContent = t, i;
}
const Et = {
  /** Between the outline and the text. */
  PADDING: 10,
  /** A Context's corner radius, which narrows its text by as much. */
  CONTEXT_RADIUS: 24,
  /** Above and below an away element's compartment's module label and symbol. */
  COMPARTMENT_PAD: 4,
  /** A public node's decorator, in from its top right (a Goal's, a neutral node's). */
  PUBLIC_INSET: 6,
  /** The public decorator's body and tab. */
  SYMBOL_WIDTH: 14,
  SYMBOL_HEIGHT: 8,
  TAB_WIDTH: 6,
  TAB_HEIGHT: 3,
  /** Above and below an interface connector's label, inside a module symbol. */
  BAND_PAD: 4
};
function ki(e) {
  const { PUBLIC_INSET: t, SYMBOL_WIDTH: n, SYMBOL_HEIGHT: i, TAB_WIDTH: a, TAB_HEIGHT: r } = Et, s = e > 0 ? Math.max(t, e * (1 - Math.SQRT1_2) + 1) : t, h = { left: s + n, right: s, top: s + r, bottom: s + r + i }, f = { left: s + n, right: s + n - a, top: s, bottom: s + r };
  let l = 1 / 0;
  for (const u of [h, f])
    for (const w of [u.left, u.right])
      for (const A of [u.top, u.bottom])
        l = Math.min(l, w < e && A < e ? e - Math.hypot(e - w, e - A) : Math.min(w, A));
  return l;
}
function Ii(e) {
  const { PADDING: t, CONTEXT_RADIUS: n, COMPARTMENT_PAD: i, BAND_PAD: a } = Et, r = n - Math.hypot(n - (t + n / 2), n - t);
  let s = e.rounded ? Math.min(t, r) : t;
  return e.away && (s = Math.min(s, i)), e.public && (s = Math.min(s, ki(e.rounded ? n : 0))), e.connector && (s = Math.min(s, a)), s;
}
const $i = 1;
function Ti(e, t, n) {
  return e + $i <= n * t + 1e-9;
}
function an(e, t) {
  const n = e.length;
  let i = 0;
  for (let s = 0; s < n; s += 1) {
    const h = e[s], f = e[(s + 1) % n];
    i += h.x * f.y - f.x * h.y;
  }
  const a = i >= 0 ? 1 : -1, r = e.map((s, h) => {
    const f = e[(h + 1) % n], l = Math.hypot(f.x - s.x, f.y - s.y) || 1, u = { x: (f.y - s.y) / l * a, y: -(f.x - s.x) / l * a };
    return { a: { x: s.x + u.x * t, y: s.y + u.y * t }, b: { x: f.x + u.x * t, y: f.y + u.y * t } };
  });
  return r.map((s, h) => {
    const f = r[(h + n - 1) % n], l = { x: f.b.x - f.a.x, y: f.b.y - f.a.y }, u = { x: s.b.x - s.a.x, y: s.b.y - s.a.y }, w = l.x * u.y - l.y * u.x;
    if (Math.abs(w) < 1e-9) return s.a;
    const A = ((s.a.x - f.a.x) * u.y - (s.a.y - f.a.y) * u.x) / w;
    return { x: f.a.x + l.x * A, y: f.a.y + l.y * A };
  });
}
function Ri(e) {
  return (Math.max(1, e) / 2 + 1 + 0.5) / e;
}
const We = { width: 1, gap: 1, label: 2 }, on = 8, M = (e) => String(Math.round(e * 1e3) / 1e3), mn = (e) => e.trim().split(/\s+/).map((t) => t.split(",").map(Number)).map(([t, n]) => ({ x: t, y: n })), gt = (e) => e.map((t) => `${M(t.x)},${M(t.y)}`).join(" ");
function Li(e) {
  const t = (e.match(/-?\d+(?:\.\d+)?(?:e-?\d+)?/gi) ?? []).map(Number), n = [];
  for (let i = 0; i + 1 < t.length; i += 2) n.push({ x: t[i], y: t[i + 1] });
  return n;
}
function Wi(e, t) {
  const n = e.findIndex((r) => r.x > t);
  if (n < 0) return null;
  const i = e.length, a = [];
  for (let r = 0; r < i; r += 1) {
    const s = e[(n + r) % i], h = e[(n + r + 1) % i], [f, l] = [s.x <= t, h.x <= t];
    if (f && a.push(s), f !== l) {
      const u = (t - s.x) / (h.x - s.x);
      a.push({ x: t, y: s.y + (h.y - s.y) * u });
    }
  }
  return a;
}
function Ve(e, t, n, i) {
  return e * n > on && t * n > on && Ti(Math.max(1, n) / 2 + 1 + 1, n, i);
}
const Vi = { away: !1, public: !1, connector: !1 };
function Di(e, t, n) {
  let [i, a, r, s] = [e[0], e[1], e[0] + e[2], e[1] + e[3]], h = Math.max(1, n) / 2;
  for (const l of t)
    if (l.ring) {
      for (const u of l.tag === "polygon" ? mn(l.attributes.points) : Li(l.attributes.d))
        i = Math.min(i, u.x), a = Math.min(a, u.y), r = Math.max(r, u.x), s = Math.max(s, u.y);
      h = Math.max(h, We.width / 2);
    }
  const f = (h + 3 + 1) / n;
  return [i - f, a - f, r - i + 2 * f, s - a + 2 * f];
}
function Oi(e, t, n, i, a = null, r = Vi) {
  if (e !== "rect" && e !== "ellipse" && e !== "polygon" && e !== "path") return [];
  const s = e === "rect" && t("rx") !== null && Number(t("rx")) > 0 || e === "path" && ((t("d") ?? "").match(/A/gi) ?? []).length === 2, h = r.public && (e === "rect" || s), f = e === "polygon" && n.split(/\s+/).includes("af-choice") ? Et.PADDING : Ii({ ...r, public: h, rounded: s }), l = (m) => Number(t(m) ?? "NaN"), u = e === "rect" ? ["x", "y", "width", "height", "rx", "ry"] : e === "ellipse" ? ["cx", "cy", "rx", "ry"] : e === "polygon" ? ["points"] : ["d"], w = { tag: e, attributes: {} };
  for (const m of u) {
    const x = t(m);
    x !== null && (w.attributes[m] = x);
  }
  const A = n.split(/\s+/), v = Ri(i);
  if (e === "polygon") {
    const m = mn(t("points") ?? "");
    if (m.length < 3 || m.some((I) => !Number.isFinite(I.x) || !Number.isFinite(I.y))) return [w];
    if (A.includes("af-choice")) {
      const I = (Math.max(1, i) / 2 + We.gap + We.width / 2) / i, L = an(m, I), j = a === null ? null : Wi(L, a - (We.label + We.width / 2) / i);
      return j === null ? [w, { tag: "polygon", attributes: { points: gt(L) }, ring: !0 }] : j.length < 2 ? [w] : [w, { tag: "path", attributes: { d: `M${gt(j).replaceAll(" ", "L")}` }, ring: !0 }];
    }
    const x = m.map((I) => I.x), F = m.map((I) => I.y);
    return Ve(Math.max(...x) - Math.min(...x), Math.max(...F) - Math.min(...F), i, f) ? [w, { tag: "polygon", attributes: { points: gt(an(m, -v)) } }] : [{ ...w, heavy: !0 }];
  }
  if (e === "rect") {
    const [m, x, F, I] = ["x", "y", "width", "height"].map(l), L = A.includes("af-neutral");
    if (![m, x, F, I].every(Number.isFinite)) return [];
    if (!Ve(F, I, i, f)) return [{ ...w, heavy: !0, ...L ? { dashed: !0 } : {} }];
    const j = { tag: "rect", attributes: { x: M(m + v), y: M(x + v), width: M(F - 2 * v), height: M(I - 2 * v) } }, ce = l("rx");
    if (Number.isFinite(ce)) {
      const Me = l("ry");
      j.attributes.rx = M(Math.max(0, ce - v)), j.attributes.ry = M(Math.max(0, (Number.isFinite(Me) ? Me : ce) - v));
    }
    return L ? [{ ...j, dashed: !0 }] : [w, j];
  }
  if (e === "ellipse") {
    const [m, x, F, I] = ["cx", "cy", "rx", "ry"].map(l);
    return [m, x, F, I].every(Number.isFinite) ? Ve(2 * F, 2 * I, i, f) ? [w, { tag: "ellipse", attributes: { cx: M(m), cy: M(x), rx: M(F - v), ry: M(I - v) } }] : [{ ...w, heavy: !0 }] : [];
  }
  const y = Pi(t("d") ?? "", v, i, f);
  return y ? [w, { tag: "path", attributes: { d: y } }] : [{ ...w, heavy: !0 }];
}
function Pi(e, t, n, i) {
  const a = (e.match(/-?\d+(?:\.\d+)?(?:e-?\d+)?/gi) ?? []).map(Number), r = (e.match(/A/gi) ?? []).length;
  if (r === 2 && a.length === 22) {
    const [s, h, f, l, u] = [a[0], a[2], a[8], a[16], a[19]];
    if (!Ve(l - s, u - f, n, i)) return null;
    const [w, A, v, y] = [s + t, f + t, l - t, u - t], m = Math.max(0, h - t);
    return `M${M(w)},${M(A + m)}A${M(m)},${M(m)} 0 0 1 ${M(w + m)},${M(A)}L${M(v - m)},${M(A)}A${M(m)},${M(m)} 0 0 1 ${M(v)},${M(A + m)}L${M(v)},${M(y)}L${M(w)},${M(y)}Z`;
  }
  if (r === 1 && a.length === 13) {
    const [s, h, f, l, u] = [a[0], a[1], a[3], a[7], a[10]];
    if (!Ve(l - s, u - (h - f), n, i)) return null;
    const [w, A, v] = [s + t, l - t, u - t], y = Math.max(0, f - t);
    return `M${M(w)},${M(h)}A${M((A - w) / 2)},${M(y)} 0 0 1 ${M(A)},${M(h)}L${M(A)},${M(v)}L${M(w)},${M(v)}Z`;
  }
  return null;
}
function ve(e, t) {
  return !e[t].reference && t + 1 < e.length && e[t + 1].level > e[t].level;
}
function et(e, t) {
  for (let n = t - 1; n >= 0; n--) if (e[n].level < e[t].level) return n;
  return null;
}
function Ft(e, t) {
  const n = [];
  let i = 1 / 0;
  return e.forEach((a, r) => {
    a.level > i || (i = 1 / 0, n.push(r), t.has(r) && ve(e, r) && (i = a.level));
  }), n;
}
function An(e, t, n) {
  let i = null;
  for (let a = et(e, n); a !== null; a = et(e, a))
    t.has(a) && (i ??= new Set(t), i.delete(a));
  return i ?? t;
}
function Bi(e, t) {
  const n = et(e, t), i = e[t].level;
  let a = 0, r = 0;
  for (let s = n === null ? 0 : n + 1; s < e.length && !(n !== null && e[s].level <= e[n].level); s++)
    e[s].level === i && (r += 1, s <= t && (a += 1));
  return { position: a, size: r };
}
function ji(e) {
  return ["ArrowDown", "ArrowUp", "ArrowRight", "ArrowLeft", "Home", "End"].includes(e);
}
function Hi(e, t, n, i) {
  const a = An(e, t, n), r = Ft(e, a), s = r.indexOf(n);
  switch (i) {
    case "ArrowDown":
      return { at: r[Math.min(s + 1, r.length - 1)] ?? n, folded: a };
    case "ArrowUp":
      return { at: r[Math.max(s - 1, 0)] ?? n, folded: a };
    case "Home":
      return { at: r[0] ?? n, folded: a };
    case "End":
      return { at: r[r.length - 1] ?? n, folded: a };
    case "ArrowRight": {
      if (!ve(e, n)) return { at: n, folded: a };
      if (a.has(n)) {
        const h = new Set(a);
        return h.delete(n), { at: n, folded: h };
      }
      return { at: n + 1, folded: a };
    }
    case "ArrowLeft":
      return ve(e, n) && !a.has(n) ? { at: n, folded: new Set(a).add(n) } : { at: et(e, n) ?? n, folded: a };
  }
}
function Ui(e, t, n) {
  const i = e.findIndex((a) => a.node === n && !a.reference);
  return i < 0 ? null : { row: i, folded: An(e, t, i) };
}
function _i(e, t, n, i) {
  if (!ve(e, n)) return { at: i, folded: t };
  const a = new Set(t);
  return a.has(n) ? a.delete(n) : a.add(n), { at: i >= 0 && !Ft(e, a).includes(i) ? n : i, folded: a };
}
const qi = 0.05, zi = 4, Je = 1.25, Ke = 0.2;
function pt(e, t, n = 16) {
  const [i, a, r, s] = e, h = { width: Math.max(1, t.width - 2 * n), height: Math.max(1, t.height - 2 * n) }, f = Math.min(h.width / Math.max(1, r), h.height / Math.max(1, s), 1);
  return {
    x: i + r / 2 - t.width / 2 / f,
    y: a + s / 2 - t.height / 2 / f,
    scale: f
  };
}
function Re(e, t, n) {
  const i = Math.min(zi, Math.max(Math.min(qi, e.scale), e.scale * t)), a = e.x + n.x / e.scale, r = e.y + n.y / e.scale;
  return { x: a - n.x / i, y: r - n.y / i, scale: i };
}
function Xe(e, t, n) {
  return { ...e, x: e.x - t / e.scale, y: e.y - n / e.scale };
}
function rn(e, t, n, i = 24) {
  const [a, r, s, h] = t, f = i / e.scale, l = n.width / e.scale, u = n.height / e.scale, w = (A, v, y, m) => v + 2 * f > m ? A + v / 2 - m / 2 : A - f < y ? A - f : A + v + f > y + m ? A + v + f - m : y;
  return { ...e, x: w(a, s, e.x, l), y: w(r, h, e.y, u) };
}
const Ji = (e) => Math.round(e * 100) / 100;
function Ki(e, t) {
  return [e.x, e.y, t.width / e.scale, t.height / e.scale].map(Ji).join(" ");
}
const Xi = {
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
  legendModuleMeaning: "A part of the case that holds an argument, or other modules.",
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
}, yn = {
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
  legendModuleMeaning: "論証または他のモジュールを含む、ケースの一部。",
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
function wn(e) {
  return Gt(e) === "ja" ? yn : Xi;
}
function Gt(e) {
  return e.toLowerCase().split("-")[0] === "ja" ? "ja" : "en";
}
function le(e, t) {
  return e.replace(/\{(\w+)\}/g, (n, i) => i in t ? String(t[i]) : n);
}
function xt(e, t) {
  const n = e[t.kind] ?? e.neutral;
  return t.away ? le(e.away, { kind: e === yn ? n : n.toLowerCase() }) : n;
}
function Yi(e, t, n = null) {
  const i = [
    t.defeated ? e.defeated : null,
    t.undeveloped ? e.undeveloped : null,
    t.supportedByContract ? e.supportedByContract : null,
    t.uninstantiated ? e.uninstantiated : null,
    n === "error" ? e.error : n === "warning" ? e.warning : null
  ].filter(Boolean), a = xt(e, t);
  return i.length > 0 ? `${a} (${i.join(e.listSeparator)})` : a;
}
function Zi(e) {
  if (e.label !== void 0) return e.label;
  const n = (e.name && e.name.trim() !== "" && e.name.trim() !== e.identifier.trim() ? e.name : null) || e.statement || "";
  return n.trim() === e.identifier.trim() ? "" : n;
}
function Qi(e, t, n) {
  const i = (f) => f.charAt(0).toUpperCase() + f.slice(1), a = e, r = a[`legend${i(t)}`], s = a[`legend${i(t)}Meaning`], h = a[`legendGroup${i(n)}`];
  return r && s && h ? { name: r, meaning: s, group: h } : null;
}
const X = "http://www.w3.org/2000/svg", ea = 4, ta = 300, na = 300;
function p(e, t, n, i) {
  const a = e.createElement(t);
  return n && (a.className = n), i !== void 0 && (a.textContent = i), a;
}
function Z(e, t, n, i) {
  const a = p(e, "button", `afv-button ${i}`, n);
  return a.type = "button", a.setAttribute("aria-label", t), a.title = t, a;
}
function sn(e, t, n, i, a) {
  return n.definition ? K(p(e, t, `${i}afv-reader-text`, n.definition), n.definitionLanguage) : p(e, t, `${i}afv-tip-none`, a.noDefinition);
}
function Nt(e, t, n) {
  const i = wn(n);
  e.lang = Gt(n);
  const a = t.refused === "version" ? le(i.refusedVersion, { version: t.version }) : t.refused === "load" ? i.refusedLoad : i.refusedFormat;
  e.replaceChildren(p(e.ownerDocument, "p", "afv-refused", a));
}
function ia(e, t) {
  const n = t.documentElement, i = e.matchMedia?.("(prefers-color-scheme: dark)"), a = /* @__PURE__ */ new Set(), r = () => n.dataset.theme ? n.dataset.theme === "dark" : i?.matches ?? !1;
  return {
    isDark: r,
    toggle: () => {
      n.dataset.theme = r() ? "light" : "dark";
      for (const s of a) s();
    },
    watch: (s) => (a.add(s), i?.addEventListener("change", s), () => {
      a.delete(s), i?.removeEventListener("change", s);
    })
  };
}
function aa(e, t) {
  return { window: e, document: t, root: t, theme: ia(e, t) };
}
function ln(e, t) {
  if (t === null || t.trim() === "") return -1;
  const n = t.trim(), i = (r) => r.module !== void 0 && (r.module.identifier === n || r.module.id === n), a = e.findIndex((r) => i(r) && r.architecture !== !0);
  return a >= 0 ? a : e.findIndex(i);
}
function oa(e, t, n = !1) {
  return e.findIndex((i) => i.module?.id === t && i.architecture === !0 === n);
}
function ra(e, t) {
  const n = e.map((a, r) => ({ view: a, index: r })).filter(({ view: a }) => a.nodes.some((r) => r.id === t));
  return (n.find(({ view: a }) => a.module && a.nodes.some((r) => r.id === t && r.opens?.select !== t)) ?? n.find(({ view: a }) => a.module) ?? n[0])?.index ?? -1;
}
function sa(e, t, n) {
  const i = e.bottom + 6;
  if (i + t <= n - 8) return i;
  const a = e.top - t - 6;
  return a >= 8 ? a : Math.max(8, Math.min(i, n - 8 - t));
}
function la(e, t, n = aa(window, document), i = {}) {
  const a = Cn(t), r = i.elementId === void 0 ? e.id || "case" : i.elementId;
  let s = {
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
  const h = { navigatorHidden: null, glossaryHidden: !1, legendHidden: !0, view: null, fitted: !0, selected: null, wheel: null };
  let f = { teardown: () => {
  }, select: () => {
  }, clear: () => {
  } }, l = 0, u = !1, w = null;
  const A = (m, x) => {
    if (u) {
      w = [m, x];
      return;
    }
    f.teardown(), m !== l && (h.view = null, h.selected = null), l = m, u = !0;
    try {
      f = ca(e, t, a, m, x, h, n, A, s);
    } finally {
      u = !1;
    }
    const F = w;
    w = null, F && A(...F);
  }, v = ln(a, s.view);
  A(v >= 0 ? v : 0, { select: null, focus: null, follow: !0 });
  const y = (m, x) => Array.isArray(m) && Array.isArray(x) ? m.join(" ") === x.join(" ") : m === x;
  return {
    update(m) {
      const x = s;
      s = { ...s, ...m };
      const F = (L) => L in m && !y(x[L], s[L]);
      if (F("view")) {
        const L = ln(a, s.view);
        A(L >= 0 ? L : 0, { select: null, focus: null, follow: !1 });
        return;
      }
      if (F("outline") && (h.navigatorHidden = null), ["language", "show", "highlight", "outline", "narrowAt", "headings", "wheelMoves", "elementId", "prefix"].some(F) && A(l, { select: h.selected, focus: null, follow: !1, keepView: !0 }), "selected" in m)
        if (s.selected === null)
          h.selected !== null && f.clear();
        else {
          const { nodes: L } = a[l], j = De(L, s.selected);
          j >= 0 && L[j].id !== h.selected && f.select(s.selected);
        }
    },
    destroy: () => f.teardown()
  };
}
function ca(e, t, n, i, a, r, s, h, f) {
  const { document: l } = s, u = wn(f.language ?? t.language), { elementId: w, prefix: A } = f, v = n[i], y = v.nodes, m = Hn(y, f.show), x = _n(v.outline, m, y), F = In(t), I = kn(t).flatMap((o) => {
    const c = Qi(u, o.symbol, o.group);
    return c ? [{ ...o, said: c }] : [];
  }), L = Ln(t), j = Wn(t), ce = y.map((o) => Vn(o, L, j)), Me = Gt(f.language ?? t.language);
  e.lang = Me;
  const Q = w === null ? null : Bn(w, n), Sn = (o) => Q?.write(y[o].id) ?? null, Ct = (o, c, d) => p(l, f.headings ? o === 1 ? "h1" : "h2" : "p", c, d), tt = (o, c = !1) => oa(n, o, c), xe = [], N = (o, c, d, g) => {
    o.addEventListener(c, d, g), xe.push(() => o.removeEventListener(c, d, g));
  }, Oe = p(l, "header", "afv-bar");
  Oe.setAttribute("part", "toolbar");
  const Ne = Ct(1, "afv-title", "");
  Ne.id = `${A}title`, Ne.append(...Yt(v).map((o) => o.language === void 0 ? o.text : K(p(l, "span", "", o.text), o.language)));
  const Ee = p(l, "div", "afv-tools");
  Ee.setAttribute("role", "group"), Ee.setAttribute("aria-label", u.toolbar);
  const he = Z(l, u.navigator, u.navigator, "afv-navigator-toggle"), kt = Z(l, u.zoomOut, "−", "afv-zoom-out"), It = Z(l, u.zoomIn, "+", "afv-zoom-in"), $t = Z(l, u.fit, u.fit, "afv-fit"), Tt = p(l, "output", "afv-zoom-level"), Rt = [
    [u.panLeft, "←", "afv-pan-left", 1, 0],
    [u.panUp, "↑", "afv-pan-up", 0, 1],
    [u.panDown, "↓", "afv-pan-down", 0, -1],
    [u.panRight, "→", "afv-pan-right", -1, 0]
  ].map(([o, c, d, g, S]) => ({ made: Z(l, o, c, d), dx: g, dy: S })), nt = Z(l, u.dark, u.dark, "afv-dark"), de = F.length > 0 ? Z(l, u.glossary, u.glossary, "afv-glossary-toggle") : null, ue = I.length > 0 ? Z(l, u.legend, u.legend, "afv-legend-toggle") : null;
  Ee.append(he, ...de ? [de] : [], ...ue ? [ue] : [], kt, It, $t, Tt, ...Rt.map((o) => o.made), nt);
  let ne = null;
  if (n.length > 1) {
    const o = p(l, "label", "afv-view");
    ne = p(l, "select", "afv-view-picker"), ne.id = `${A}view`, o.htmlFor = ne.id, o.append(p(l, "span", "afv-view-label", u.view), ne), n.forEach((c, d) => {
      const g = p(l, "option", "", c.title), [S, ...b] = Yt(c);
      b.length === 0 && K(g, S.language), g.value = String(d), g.selected = d === i, ne.append(g);
    }), Oe.append(Ne, o, Ee);
  } else Oe.append(Ne, Ee);
  const ge = p(l, "div", "afv-body"), W = p(l, "nav", "afv-navigator");
  W.id = `${A}navigator`, W.setAttribute("part", "outline");
  const Pe = Ct(2, "afv-navigator-title", u.navigator);
  Pe.id = `${A}navigator-title`, W.setAttribute("aria-labelledby", Pe.id), he.setAttribute("aria-controls", W.id), he.setAttribute("aria-pressed", "true");
  const ee = p(l, "ul", "afv-tree");
  ee.setAttribute("role", "tree"), ee.setAttribute("aria-labelledby", Pe.id), W.append(Pe, ee);
  const G = p(l, "div", "afv-stage");
  G.setAttribute("part", "diagram"), G.tabIndex = 0, G.setAttribute("role", "region"), G.setAttribute("aria-label", u.drawing);
  const z = p(l, "aside", "afv-details");
  z.id = `${A}details`, z.setAttribute("part", "details"), z.setAttribute("aria-label", u.details), z.setAttribute("aria-live", "polite"), z.hidden = !0;
  const pe = p(l, "p", "afv-status");
  pe.setAttribute("role", "status");
  const it = p(l, "p", "afv-hidden-text", u.hint);
  it.id = `${A}hint`, ee.setAttribute("aria-describedby", it.id);
  const at = p(l, "p", "afv-hidden-text", u.panHint);
  at.id = `${A}pan-hint`, G.setAttribute("aria-describedby", `${Ne.id} ${at.id}`);
  const V = F.length > 0 ? p(l, "section", "afv-glossary") : null;
  V?.setAttribute("part", "glossary");
  const T = I.length > 0 ? p(l, "section", "afv-legend") : null;
  T?.setAttribute("part", "legend");
  const D = p(l, "div", "afv-tip");
  D.id = `${A}tip`, D.setAttribute("aria-live", "polite"), D.hidden = !0, ge.append(G, z, W, ...V ? [V] : [], ...T ? [T] : []), ge.classList.toggle("afv-has-glossary", V !== null), ge.classList.toggle("afv-has-legend", T !== null), e.replaceChildren(Oe, ge, pe, it, at, D);
  const q = Mt(l, v.drawing, A);
  if (!q)
    return Nt(e, { refused: "format" }, f.language ?? t.language), { teardown: () => {
    }, select: () => {
    }, clear: () => {
    } };
  const Be = (v.drawing.attributes.viewBox ?? "0 0 1 1").split(/\s+/).map(Number);
  q.setAttribute("width", "100%"), q.setAttribute("height", "100%"), q.setAttribute("preserveAspectRatio", "xMinYMin meet"), G.append(q);
  const me = l.createElementNS(X, "g");
  me.setAttribute("class", "afv-marks"), me.setAttribute("aria-hidden", "true");
  const bn = new Set(
    f.highlight.flatMap((o) => {
      const c = De(y, o);
      return c < 0 ? [] : Ze(y, c).filter((d) => m[d]);
    })
  );
  for (const o of bn) {
    const c = l.createElementNS(X, "rect");
    c.setAttribute("class", "afv-highlight");
    const [d, g, S, b] = y[o].bounds;
    c.setAttribute("x", String(d - 6)), c.setAttribute("y", String(g - 6)), c.setAttribute("width", String(S + 12)), c.setAttribute("height", String(b + 12)), me.append(c);
  }
  const je = l.createElementNS(X, "g");
  je.setAttribute("class", "afv-problem-marks"), je.setAttribute("aria-hidden", "true"), y.forEach((o, c) => {
    const { worst: d } = ce[c];
    !d || !m[c] || !Array.isArray(o.mark) || je.append(da(l, o.mark, d));
  }), q.append(je);
  const He = l.createElementNS(X, "g");
  He.setAttribute("aria-hidden", "true"), me.append(He);
  const ot = l.createElementNS(X, "g"), Fe = l.createElementNS(X, "rect");
  Fe.setAttribute("class", "afv-ring afv-hide"), me.append(ot, Fe), q.append(me);
  const Ae = l.createElementNS(X, "g");
  Ae.setAttribute("class", "afv-hits"), Ae.setAttribute("aria-hidden", "true");
  const Lt = (o, c, d) => {
    const g = l.createElementNS(X, "rect");
    g.setAttribute("class", `afv-hit ${c}`);
    const [S, b, E, R] = o;
    g.setAttribute("x", String(S)), g.setAttribute("y", String(b)), g.setAttribute("width", String(Math.max(0, E))), g.setAttribute("height", String(Math.max(0, R))), Object.assign(g.dataset, d), Ae.append(g);
  };
  y.forEach((o, c) => {
    if (m[c]) {
      if (o.opens && tt(o.opens.package, o.opens.architecture) >= 0)
        for (const d of o.opens.areas ?? []) Lt(d, "afv-hit-open", { open: String(c) });
      (o.terms ?? []).forEach((d, g) => {
        F[d.term] && Lt(d.area, "afv-hit-term", { termOf: String(c), use: String(g) });
      });
    }
  }), q.append(Ae);
  let C = { x: 0, y: 0, scale: 1 }, $ = { width: 1, height: 1 }, ye = !0, O = x.length > 0 ? 0 : -1, ie = /* @__PURE__ */ new Set(), rt = !1, Ge = null;
  const Ue = y.map((o) => q.querySelector(`[id="${CSS.escape(A + o.element)}"]`));
  y.forEach((o, c) => {
    const d = Ue[c];
    d && (d.dataset.node = String(c), m[c] || d.classList.add("afv-hide"));
  });
  const st = q.querySelector(".af-edges")?.children ?? null;
  if (st && !m.every(Boolean)) {
    const o = Un(v.edges, st.length, y, m);
    [...st].forEach((c, d) => {
      o[d] || c.classList.add("afv-hide");
    });
  }
  const ae = x.map((o, c) => {
    const d = y[o.node], g = p(l, "li", o.reference ? "afv-row afv-reference" : "afv-row");
    g.setAttribute("role", "treeitem"), g.tabIndex = -1, g.dataset.row = String(c), g.dataset.node = String(o.node);
    const S = Bi(x, c);
    g.setAttribute("aria-level", String(o.level)), g.setAttribute("aria-posinset", String(S.position)), g.setAttribute("aria-setsize", String(S.size)), g.setAttribute("aria-selected", "false"), g.style.setProperty("--afv-level", String(o.level));
    const b = p(l, "span", "afv-row-toggle");
    b.setAttribute("aria-hidden", "true");
    const E = Zi(d), R = K(p(l, "span", "", E), d.labelLanguage), H = p(l, "span", "afv-row-label afv-case-text");
    if (E && (H.title = E), H.append(p(l, "span", "afv-hidden-text", `${Yi(u, d, ce[o.node].worst)} `)), o.reference) {
      const te = p(l, "span", "", "↪ ");
      te.setAttribute("aria-hidden", "true"), H.append(te, R, p(l, "span", "afv-hidden-text", ` (${u.reference})`));
    } else H.append(R);
    return g.append(b, H, p(l, "span", "afv-row-meta af-mono", yt(d))), g;
  });
  ee.append(...ae);
  const lt = (o, c, d) => {
    if (!c) {
      o.classList.add("afv-hide");
      return;
    }
    const [g, S, b, E] = c;
    o.setAttribute("x", String(g - d)), o.setAttribute("y", String(S - d)), o.setAttribute("width", String(b + 2 * d)), o.setAttribute("height", String(E + 2 * d)), o.classList.remove("afv-hide");
  }, _e = () => {
    q.setAttribute("viewBox", Ki(C, $)), dt(), Tt.textContent = le(u.zoomLevel, { percent: Math.round(C.scale * 100) });
  }, J = (o, c = !1) => {
    C = o, ye = c, r.view = C, r.fitted = ye, _e();
  }, ct = (o) => y[o].bounds;
  let we = null;
  const Wt = (o) => {
    const c = Ue[o]?.querySelector(".af-shape");
    if (!c) return [];
    const d = c.classList.contains("af-choice") ? Number(Ue[o]?.querySelector("text.af-meta")?.getAttribute("x") ?? "NaN") : NaN, g = Ue[o], S = { away: y[o].away !== void 0, public: g?.querySelector(".af-public") != null, connector: g?.querySelector(".af-connector") != null };
    return Oi(c.tagName.toLowerCase(), (b) => c.getAttribute(b), c.getAttribute("class") ?? "", C.scale, Number.isFinite(d) ? d : null, S);
  }, Vt = (o, c) => {
    for (const d of Wt(c)) {
      const g = l.createElementNS(X, d.tag);
      for (const [b, E] of Object.entries(d.attributes)) g.setAttribute(b, E);
      const S = [d.heavy ? "afv-selection-heavy" : null, d.dashed ? "afv-selection-dashed" : null].filter(Boolean);
      g.setAttribute("class", ["afv-selection", ...S].join(" ")), o.append(g);
    }
  }, dt = () => {
    if (ot.replaceChildren(), He.replaceChildren(), we !== null) {
      const o = we;
      Vt(ot, o), y.forEach((c, d) => {
        d !== o && c.id === y[o].id && m[d] && Vt(He, d);
      });
    }
    Dt();
  }, Ce = () => {
    const o = new Set(Ft(x, ie));
    ae.forEach((c, d) => {
      c.hidden = !o.has(d), ve(x, d) && c.setAttribute("aria-expanded", String(!ie.has(d))), c.tabIndex = d === O ? 0 : -1;
    }), Dt();
  };
  function Dt() {
    if (!rt || O < 0) {
      lt(Fe, null, 0);
      return;
    }
    const o = x[O].node, c = y[o].id === (we === null ? null : y[we].id) ? Wt(o) : [];
    lt(Fe, Di(ct(o), c, C.scale), 0);
  }
  const Ot = (o) => {
    const c = ae[o];
    if (!c || W.hidden) return;
    const d = W.getBoundingClientRect(), g = c.getBoundingClientRect();
    g.top < d.top ? W.scrollTop -= d.top - g.top + 4 : g.bottom > d.bottom && (W.scrollTop += g.bottom - d.bottom + 4);
  }, oe = (o, c, d, g = "", S) => {
    o.append(p(l, "dt", "", c), K(p(l, "dd", g, d), S));
  }, vn = (o) => {
    const c = y[o], d = p(l, "div", "afv-details-head"), g = p(l, "h2", "afv-details-title", [xt(u, c), yt(c)].filter(Boolean).join(" ")), S = Z(l, u.close, "×", "afv-close");
    S.addEventListener("click", () => ke(!0)), d.append(g, S);
    const b = p(l, "dl", "afv-details-list");
    if (oe(b, u.kind, xt(u, c)), c.identifier && oe(b, u.identifier, c.identifier, "afv-case-text af-mono"), c.name && oe(b, u.name, c.name, "afv-case-text", c.nameLanguage), c.statement) {
      const P = K(p(l, "dd", "afv-case-text afv-description"), c.statementLanguage);
      for (const U of On(c.statement, c.terms)) {
        const Te = typeof U == "string" ? void 0 : F[U.use.term];
        if (typeof U == "string" || !Te) {
          P.append(typeof U == "string" ? U : U.text);
          continue;
        }
        const Y = p(l, "button", "afv-term", U.text);
        Y.type = "button", Y.setAttribute("aria-expanded", "false"), Y.setAttribute("aria-controls", D.id), Y.addEventListener("click", () => k === Y ? se(!1) : ut(Te, Y, Y)), Y.addEventListener("keydown", (Jt) => {
          Jt.key === "Escape" && k === Y && (Jt.stopPropagation(), se(!0));
        }), P.append(Y);
      }
      b.append(p(l, "dt", "", u.statement), P);
    }
    c.away && oe(b, u.module, c.away.module, "afv-case-text"), c.sacm && (oe(b, u.sacmClass, c.sacm.class, "afv-literal"), c.sacm.declaration && oe(b, u.declaration, c.sacm.declaration, "afv-literal"), oe(b, u.sacmId, c.id, "afv-literal"));
    const E = [
      c.defeated === !0 && u.defeated,
      c.undeveloped && u.undeveloped,
      c.supportedByContract && u.supportedByContract,
      c.uninstantiated && u.uninstantiated,
      c.public && u.public
    ].filter(
      (P) => typeof P == "string"
    );
    E.length > 0 && oe(b, u.marks, E.join(u.listSeparator));
    const R = Array.isArray(c.locationLanguages) ? c.locationLanguages : [], H = (Array.isArray(c.locations) ? c.locations : []).map((P, U) => ({ text: P, language: R[U] })).filter(({ text: P }) => typeof P == "string");
    H.length > 0 && b.append(p(l, "dt", "", u.location));
    for (const { text: P, language: U } of H) {
      const Te = p(l, "dd", "afv-location-value");
      Te.append(K(Ci(l, P), U)), b.append(Te);
    }
    const te = [d, b], Se = ce[o];
    Se.problems.length > 0 && te.push(ua(l, u, Me, Se.problems)), Se.findings.length > 0 && te.push(fa(l, u, Se.findings));
    const be = c.opens ? tt(c.opens.package, c.opens.architecture) : -1;
    if (c.opens && be >= 0) {
      const P = Z(l, le(u.openModule, { module: n[be].module?.identifier ?? "" }), le(u.openModule, { module: n[be].module?.identifier ?? "" }), "afv-open-module"), U = c.opens.select ?? null;
      P.addEventListener("click", () => h(be, { select: U, focus: "tree", follow: !1 })), te.push(P);
    }
    z.replaceChildren(...te), z.hidden = !1;
  }, ke = (o) => {
    z.hidden || (se(!1), z.hidden = !0, o && O >= 0 && ae[O].focus({ preventScroll: !0 }));
  };
  let k = null, Ie = !1, qe = 0;
  const re = () => {
    s.window.clearTimeout(qe), qe = 0;
  };
  xe.push(re);
  const ut = (o, c, d, g = !1) => {
    re(), k && k !== d && k instanceof HTMLElement && k.setAttribute("aria-expanded", "false"), k = d, Ie = g;
    const S = Kt(o), E = [K(p(l, "p", "afv-tip-term afv-reader-text", S), Xt(o))];
    S !== o.value && E.push(K(p(l, "p", "afv-tip-value afv-reader-text", o.value), wt)), E.push(sn(l, "p", o, "afv-tip-definition ", u)), D.replaceChildren(...E), D.hidden = !1, d instanceof HTMLElement && d.setAttribute("aria-expanded", "true");
    const R = c.getBoundingClientRect(), H = D.offsetWidth, te = D.offsetHeight, Se = s.window.innerWidth, be = Math.max(8, Math.min(R.left, Se - H - 8)), P = sa(R, te, s.window.innerHeight);
    D.style.left = `${Math.round(be)}px`, D.style.top = `${Math.round(P)}px`;
  }, se = (o) => {
    if (re(), !k) return;
    const c = k;
    k = null, Ie = !1, D.hidden = !0, D.replaceChildren(), c instanceof HTMLElement && (c.setAttribute("aria-expanded", "false"), o && c.focus());
  }, Pt = (o) => {
    const c = Number(o.dataset.termOf), d = y[c]?.terms?.[Number(o.dataset.use)], g = d ? F[d.term] : void 0;
    return g ? { term: g, node: c } : null;
  };
  N(Ae, "pointerover", (o) => {
    const c = o.target.closest?.(".afv-hit-term");
    if (!c || o.pointerType === "touch") return;
    if (k === c) {
      re();
      return;
    }
    if (k && !Ie) return;
    const d = Pt(c);
    d && (re(), qe = s.window.setTimeout(() => ut(d.term, c, c, !0), ta));
  });
  const Bt = () => {
    if (!Ie) {
      re();
      return;
    }
    re(), qe = s.window.setTimeout(() => se(!1), na);
  };
  N(Ae, "pointerout", (o) => {
    o.target.closest?.(".afv-hit-term") && Bt();
  }), N(D, "pointerenter", () => {
    Ie && re();
  }), N(D, "pointerleave", Bt), N(s.document, "keydown", (o) => {
    o.key !== "Escape" || !k || (o.stopPropagation(), se(k instanceof HTMLElement && s.root.activeElement === k));
  }), N(s.document, "pointerdown", (o) => {
    if (!k) return;
    const c = o.composedPath()[0] ?? o.target;
    D.contains(c) || c === k || k instanceof HTMLElement && k.contains(c) || se(!1);
  });
  const fe = (o, c = !1, d = !1, g = !1) => {
    if (!m[o]) return;
    r.selected = y[o].id;
    const S = Ui(x, ie, Le(y, o, m));
    if (S && (ie = S.folded, c || (O = S.row)), ae.forEach((b, E) => b.setAttribute("aria-selected", String(E === S?.row))), Ce(), S && Ot(S.row), we = o, dt(), vn(o), pe.textContent = "", Q && !g) {
      const b = s.window.location, E = Sn(o) ?? "";
      b.hash !== E && s.window.history.replaceState(null, "", E || `${b.pathname}${b.search}`);
    }
    d && f.onSelect?.({ node: y[o], name: jn(y, o), view: v }), s.window.requestAnimationFrame(() => {
      $e(), J(rn(C, ct(o), $));
    });
  }, Mn = (o) => {
    O = o, Ce(), ae[o].focus({ preventScroll: !0 }), Ot(o), J(rn(C, ct(x[o].node), $));
  };
  N(ee, "keydown", (o) => {
    if (!(O < 0))
      if (ji(o.key)) {
        o.preventDefault();
        const c = Hi(x, ie, O, o.key);
        ie = c.folded, Mn(c.at);
      } else o.key === "Enter" || o.key === " " ? (o.preventDefault(), fe(x[O].node, !0, !0)) : o.key === "Escape" && (k ? se(!1) : ke(!0));
  }), N(ee, "click", (o) => {
    const c = o.target.closest?.("[role=treeitem]");
    if (!c) return;
    const d = Number(c.dataset.row);
    if (o.target.closest(".afv-row-toggle") && ve(x, d)) {
      const g = _i(x, ie, d, O);
      ie = g.folded, O = g.at, Ce();
      return;
    }
    O = d, c.focus({ preventScroll: !0 }), fe(x[d].node, !0, !0);
  }), N(ee, "focusin", (o) => {
    rt = !0;
    const c = o.target.closest?.("[role=treeitem]");
    c && (O = Number(c.dataset.row)), Ce();
  }), N(ee, "focusout", () => {
    rt = !1, lt(Fe, null, 0);
  }), N(G, "keydown", (o) => {
    if (o.target !== G) return;
    const d = { ArrowLeft: [1, 0], ArrowRight: [-1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }[o.key];
    d ? (o.preventDefault(), J(Xe(C, d[0] * $.width * Ke, d[1] * $.height * Ke))) : o.key === "+" || o.key === "=" ? J(Re(C, Je, { x: $.width / 2, y: $.height / 2 })) : o.key === "-" ? J(Re(C, 1 / Je, { x: $.width / 2, y: $.height / 2 })) : o.key === "Escape" && (k ? se(!1) : ke(!1));
  }), N(z, "keydown", (o) => {
    o.key === "Escape" && !k && ke(!0);
  });
  let B = null;
  N(G, "pointerdown", (o) => {
    o.button === 0 && (B = { id: o.pointerId, x: o.clientX, y: o.clientY, dragging: !1 });
  }), N(G, "pointermove", (o) => {
    if (!B || B.id !== o.pointerId) return;
    const c = o.clientX - B.x, d = o.clientY - B.y;
    !B.dragging && Math.hypot(c, d) < ea || (B.dragging || (B.dragging = !0, G.setPointerCapture?.(o.pointerId), G.classList.add("afv-dragging")), J(Xe(C, c, d)), B.x = o.clientX, B.y = o.clientY);
  });
  const jt = (o) => {
    if (!B || B.id !== o.pointerId) return;
    const c = B.dragging;
    if (B = null, G.classList.remove("afv-dragging"), c || o.type === "pointercancel") return;
    const d = o.target, g = d.closest?.(".afv-hit-open");
    if (g) {
      const R = y[Number(g.dataset.open)]?.opens, H = R ? tt(R.package, R.architecture) : -1;
      if (R && H >= 0) {
        h(H, { select: R.select ?? null, focus: "tree", follow: !1 });
        return;
      }
    }
    const S = d.closest?.(".afv-hit-term"), b = S ? Pt(S) : null;
    if (S && b) {
      fe(b.node, !1, !0), ut(b.term, S, S);
      return;
    }
    const E = d.closest?.("[data-node]");
    E && fe(Number(E.dataset.node), !1, !0);
  };
  N(G, "pointerup", jt), N(G, "pointercancel", jt), N(
    G,
    "wheel",
    (o) => {
      if (!(o.ctrlKey || o.metaKey) && (!f.wheelMoves || ge.scrollHeight > ge.clientHeight)) return;
      o.preventDefault();
      const d = G.getBoundingClientRect(), g = o.deltaMode === 1 ? 16 : o.deltaMode === 2 ? $.height : 1, S = Jn(o, r.wheel, o.timeStamp);
      r.wheel = Kn(o, S, o.timeStamp, r.wheel);
      const b = Xn(o, S, g);
      J(
        b.kind === "zoom" ? Re(C, b.factor, { x: o.clientX - d.left, y: o.clientY - d.top }) : Xe(C, b.dx, b.dy)
      );
    },
    { passive: !1 }
  );
  const Ht = () => ({ x: $.width / 2, y: $.height / 2 });
  N(It, "click", () => J(Re(C, Je, Ht()))), N(kt, "click", () => J(Re(C, 1 / Je, Ht()))), N($t, "click", () => J(pt(Be, $), !0));
  for (const o of Rt)
    N(o.made, "click", () => J(Xe(C, o.dx * $.width * Ke, o.dy * $.height * Ke)));
  if (N(he, "click", () => {
    W.hidden = !W.hidden, r.navigatorHidden = W.hidden, he.setAttribute("aria-pressed", String(!W.hidden)), s.window.requestAnimationFrame(() => $e());
  }), W.hidden = r.navigatorHidden ?? f.outline === "none", he.setAttribute("aria-pressed", String(!W.hidden)), de && V && (V.id = `${A}glossary`, de.setAttribute("aria-controls", V.id), V.hidden = r.glossaryHidden, de.setAttribute("aria-pressed", String(!V.hidden)), N(de, "click", () => {
    V.hidden = !V.hidden, r.glossaryHidden = V.hidden, de.setAttribute("aria-pressed", String(!V.hidden)), s.window.requestAnimationFrame(() => $e());
  })), ue && T && (T.id = `${A}legend`, ue.setAttribute("aria-controls", T.id), T.hidden = r.legendHidden, ue.setAttribute("aria-pressed", String(!T.hidden)), N(ue, "click", () => {
    T.hidden = !T.hidden, r.legendHidden = T.hidden, ue.setAttribute("aria-pressed", String(!T.hidden)), s.window.requestAnimationFrame(() => $e());
  })), ne) {
    const o = ne;
    N(o, "change", () => {
      const c = Number(o.value);
      c === i || !n[c] || h(c, { select: null, focus: "picker", follow: !1 });
    });
  }
  const ft = () => nt.setAttribute("aria-pressed", String(s.theme.isDark()));
  if (N(nt, "click", () => {
    s.theme.toggle(), ft();
  }), xe.push(s.theme.watch(ft)), ft(), V) {
    const o = p(l, "h2", "afv-glossary-title", u.glossary);
    o.id = `${A}glossary-title`, V.setAttribute("aria-labelledby", o.id);
    const c = p(l, "dl", "afv-glossary-list");
    for (const d of F) {
      const g = Kt(d), S = p(l, "dt", "afv-glossary-term afv-reader-text");
      S.append(K(p(l, "span", "", g), Xt(d))), g !== d.value && S.append(" ", K(p(l, "span", "afv-glossary-value", `(${d.value})`), wt)), c.append(S, sn(l, "dd", d, "", u));
    }
    V.append(o, c);
  }
  if (T) {
    const o = p(l, "h2", "afv-legend-title", u.legend);
    o.id = `${A}legend-title`, T.setAttribute("aria-labelledby", o.id), T.tabIndex = 0, T.append(o);
    let c = null, d = "";
    for (const g of I) {
      (!c || g.group !== d) && (d = g.group, c = p(l, "ul", "afv-legend-list"), T.append(p(l, "h3", "afv-legend-group", g.said.group), c));
      const S = p(l, "li", "afv-legend-entry");
      S.dataset.symbol = g.symbol;
      const b = p(l, "div", "afv-legend-picture"), E = Mt(l, g.drawing, `${A}legend-`);
      E && b.append(E);
      const R = p(l, "div", "afv-legend-words");
      R.append(p(l, "span", "afv-legend-name", g.said.name), p(l, "span", "afv-hidden-text", ": "), p(l, "span", "afv-legend-meaning", g.said.meaning)), S.append(b, R), c.append(S);
    }
  }
  const Ut = () => {
    if (!Q) return;
    const o = Q.read(s.window.location.hash);
    if (o === null) return;
    if (typeof o != "string") {
      pe.textContent = le(u.noSuchNode, { name: o.missing });
      return;
    }
    const c = y.findIndex((g) => g.id === o), d = c < 0 ? c : Le(y, c, m);
    if (d >= 0 && !m[d]) {
      pe.textContent = le(u.noSuchNode, { name: s.window.location.hash.slice(1) });
      return;
    }
    if (d < 0) {
      const g = ra(n, o);
      g >= 0 && g !== i && h(g, { select: o, focus: null, follow: !1 });
      return;
    }
    fe(d);
  };
  Q && N(s.window, "hashchange", Ut);
  const _t = () => e.classList.toggle("afv-below", f.outline === "below" || f.narrowAt !== null && e.clientWidth <= f.narrowAt), $e = () => {
    _t();
    const o = { width: Math.max(1, G.clientWidth), height: Math.max(1, G.clientHeight) };
    o.width === $.width && o.height === $.height || ($ = o, ye && (C = pt(Be, $), r.view = C), Ge || _e());
  }, ht = new ResizeObserver(() => $e());
  ht.observe(G), ht.observe(e), xe.push(() => ht.disconnect()), N(s.window, "beforeprint", () => {
    Ge = C;
    const [o, c, d, g] = Be;
    q.setAttribute("viewBox", `${o} ${c} ${d} ${g}`);
  }), N(s.window, "afterprint", () => {
    Ge && (C = Ge), Ge = null, _e();
  }), _t(), $ = { width: Math.max(1, G.clientWidth), height: Math.max(1, G.clientHeight) };
  const qt = a.keepView === !0 ? r.view : null;
  ye = qt === null || r.fitted, C = ye ? pt(Be, $) : qt, r.view = C, r.fitted = ye, _e(), Ce();
  const zt = (o) => {
    const c = De(y, o), d = c < 0 ? c : Le(y, c, m);
    d >= 0 && fe(d, !1, !1, !0);
  }, xn = Q ? s.window.location.hash : "";
  if (a.follow && Q && Q.read(xn) !== null) Ut();
  else if (a.select !== null) {
    const o = y.findIndex((d) => d.id === a.select), c = o < 0 ? o : Le(y, o, m);
    c >= 0 && fe(c, !1, !1, a.keepView === !0);
  } else if (a.follow && f.selected !== null) zt(f.selected);
  else if (!a.follow) {
    pe.textContent = "";
    const o = s.window.location;
    Q && o.hash.startsWith(`#${w}.`) && s.window.history.replaceState(null, "", `${o.pathname}${o.search}`);
  }
  return a.focus === "picker" ? ne?.focus() : a.focus === "tree" && O >= 0 && ae[O].focus({ preventScroll: !0 }), {
    teardown: () => {
      for (const o of xe.splice(0)) o();
      e.replaceChildren();
    },
    select: zt,
    clear: () => {
      r.selected = null, ae.forEach((o) => o.setAttribute("aria-selected", "false")), we = null, dt(), ke(!1);
    }
  };
}
function da(e, t, n) {
  const [i, a] = t.map((h) => Number.isFinite(h) ? h : 0), r = e.createElementNS(X, "g");
  r.setAttribute("class", `afv-problem-mark afv-${n}`);
  const s = (h, f) => {
    const l = e.createElementNS(X, h);
    for (const [u, w] of Object.entries(f)) l.setAttribute(u, String(w));
    r.append(l);
  };
  return n === "error" ? (s("circle", { class: "afv-mark-ground", cx: i, cy: a, r: 8 }), s("path", { class: "afv-mark-glyph", d: `M${i - 3.2} ${a - 3.2}L${i + 3.2} ${a + 3.2}M${i + 3.2} ${a - 3.2}L${i - 3.2} ${a + 3.2}` })) : (s("path", { class: "afv-mark-ground", d: `M${i} ${a - 8}L${i + 8.5} ${a + 7}L${i - 8.5} ${a + 7}Z` }), s("path", { class: "afv-mark-glyph", d: `M${i} ${a - 3}L${i} ${a + 1.5}M${i} ${a + 4.2}L${i} ${a + 4.3}` })), r;
}
function ua(e, t, n, i) {
  const a = p(e, "section", "afv-problems"), r = p(e, "ul", "afv-issue-list");
  for (const s of i) {
    const h = p(e, "li", `afv-problem afv-${s.severity}`), f = yi(
      {
        code: s.code,
        arguments: s.arguments,
        elements: s.elements.map((l) => ({ id: String(l.id), identifier: l.identifier ?? null, kind: l.kind ?? null }))
      },
      n
    );
    h.append(
      p(e, "span", "afv-severity", s.severity === "error" ? t.error : t.warning),
      p(e, "span", "afv-issue-text afv-reader-text", f),
      p(e, "span", "afv-issue-meta afv-literal", [s.code, s.requirement].filter(Boolean).join(" · "))
    ), r.append(h);
  }
  return a.append(p(e, "h3", "afv-section-title", t.problems), r), a;
}
function fa(e, t, n) {
  const i = p(e, "section", "afv-findings"), a = p(e, "ul", "afv-issue-list");
  for (const r of n) {
    const s = p(e, "li", "afv-finding"), h = p(e, "p", "afv-finding-head", le(t.finding, { id: r.id }));
    r.stale === !0 && h.append(" ", p(e, "span", "afv-finding-stale", `(${t.stale})`));
    const f = p(e, "ul", "afv-guidelines");
    for (const l of r.guidelines) {
      if (typeof l?.id != "string") continue;
      const u = p(e, "li", "");
      u.append(p(e, "span", "afv-literal", l.id)), typeof l.title == "string" && l.title !== "" && u.append(" ", p(e, "span", "afv-reader-text", l.title)), f.append(u);
    }
    if (s.append(h, f, p(e, "p", "afv-issue-text afv-reader-text", r.problem)), typeof r.repair == "string" && r.repair !== "") {
      const l = p(e, "dl", "afv-finding-repair");
      l.append(p(e, "dt", "", t.repair), p(e, "dd", "afv-reader-text", r.repair)), s.append(l);
    }
    a.append(s);
  }
  return i.append(p(e, "h3", "afv-section-title", t.findings), a), i;
}
const cn = "af-diagram", ha = ["src", "view", "show", "highlight", "selected", "outline", "theme", "lang"], ga = "af-diagram-1.css";
function pa(e) {
  return typeof e == "string" && e.length < 300 && /\.woff2$/i.test(e) && !/[/\\]/.test(e) && !e.startsWith(".");
}
function ma(e, t) {
  return Array.isArray(e.fonts) ? e.fonts.filter((n) => n && ["sans", "sansJp", "mono"].includes(n.family) && (n.weight === 400 || n.weight === 600) && pa(n.file)).map((n) => ({ ...n, url: new URL(encodeURIComponent(n.file), t).href })) : [];
}
const Aa = ["'Hiragino Sans'", "'Yu Gothic UI'", "'Noto Sans CJK JP'", "'Noto Sans JP'"];
function ya(e) {
  const t = (n) => `'${n}'`;
  return {
    sans: [t(e.sans), t(e.sansJp), "system-ui", ...Aa, "sans-serif"].join(","),
    mono: [t(e.mono), t(e.sans), t(e.sansJp), "ui-monospace", "monospace"].join(",")
  };
}
function wa(e) {
  const t = (e ?? "").trim().toLowerCase();
  return t === "below" || t === "none" ? t : "beside";
}
function Sa(e) {
  return e === "light" || e === "dark" ? e : null;
}
let mt = null;
const At = /* @__PURE__ */ new Map(), dn = /* @__PURE__ */ new Map();
let un = 0, Ye = 0;
function ba() {
  return mt ??= fetch(new URL(ga, import.meta.url)).then((e) => {
    if (!e.ok) throw new Error(String(e.status));
    return e.text();
  }).then((e) => {
    const t = new CSSStyleSheet();
    return t.replaceSync(e), t;
  }).catch((e) => {
    throw mt = null, e;
  }), mt;
}
function va(e) {
  let t = At.get(e);
  return t || (t = fetch(e, { credentials: "same-origin" }).then((n) => n.ok ? n.text() : Promise.reject(new Error(String(n.status)))).then((n) => En(n)), t.catch(() => At.delete(e)), At.set(e, t)), t;
}
function Ma(e, t) {
  const n = ma(t, import.meta.url), i = n.map((r) => `${r.family} ${r.weight} ${r.url}`).join(`
`);
  let a = dn.get(i);
  if (!a) {
    Ye += 1;
    const r = { sans: `af-diagram-${Ye}-sans`, sansJp: `af-diagram-${Ye}-sans-jp`, mono: `af-diagram-${Ye}-mono` }, s = n.map((h) => {
      const f = new FontFace(r[h.family], `url("${h.url}") format("woff2")`, { weight: String(h.weight), style: "normal" });
      return e.fonts.add(f), f.load().catch(() => null);
    });
    a = Promise.all(s).then(() => {
      const { sans: h, mono: f } = ya(r), l = new CSSStyleSheet();
      return l.replaceSync(`:host{--afv-sans:${h};--afv-mono:${f}}`), l;
    }), dn.set(i, a);
  }
  return a;
}
class xa extends HTMLElement {
  // The id too, which names the element in links (DX21).
  static observedAttributes = [...ha, "id"];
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
    super(), this.#i = this.attachShadow({ mode: "open" }), un += 1, this.#l = `af-diagram-${un}-`, this.#t = this.ownerDocument.createElement("div"), this.#t.className = "af-viewer", this.#i.append(this.#t);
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
      show: this.hasAttribute("show") ? Zt(this.getAttribute("show")) : null,
      highlight: Zt(this.getAttribute("highlight")),
      selected: this.getAttribute("selected"),
      outline: wa(this.getAttribute("outline")),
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
    const a = { id: t.id, identifier: t.identifier, name: t.name ?? null, kind: t.kind, selected: n, view: i.module?.id ?? null };
    t.sacm && (a.sacm = { ...t.sacm }), this.dispatchEvent(new CustomEvent("af-select", { detail: a, bubbles: !0, composed: !0 }));
  }
  /** The page as the viewer holds it: the element's shadow root, and light and dark as its `theme` chooses. */
  #f() {
    const t = this.ownerDocument, n = {
      isDark: () => {
        const i = Sa(this.getAttribute("theme"));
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
    const a = this.ownerDocument;
    try {
      const r = new URL(i, a.baseURI).href, [s, h] = await Promise.all([ba(), va(r)]);
      if (t !== this.#a) return;
      if (this.#i.adoptedStyleSheets = [s], Fn(h)) {
        Nt(this.#t, h, n());
        return;
      }
      const f = await Ma(a, h);
      if (t !== this.#a) return;
      this.#i.adoptedStyleSheets = [s, f], this.#e = la(this.#t, h, this.#f(), this.#c());
    } catch {
      if (t !== this.#a) return;
      Nt(this.#t, { refused: "load" }, n());
    }
  }
}
function Na(e = customElements) {
  return e.get(cn) ? !1 : (e.define(cn, xa), !0);
}
Na();
export {
  ha as ATTRIBUTES,
  xa as AfDiagram,
  cn as TAG,
  Sa as chosenTheme,
  Na as define,
  ma as fontsOf,
  pa as isFontFile,
  wa as outlinePlace,
  ya as stacks
};