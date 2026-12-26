const In = "af-diagram";
function xt(e) {
  return e.module ? `[${e.module}]${e.identifier}` : e.identifier;
}
const _ = (e) => typeof e == "object" && e !== null && !Array.isArray(e);
function $n(e) {
  let t;
  try {
    t = JSON.parse(e);
  } catch {
    return { refused: "format" };
  }
  return !_(t) || t.format !== In ? { refused: "format" } : typeof t.version != "number" ? { refused: "format" } : t.version !== 1 ? { refused: "version", version: t.version } : !_(t.drawing) || !Array.isArray(t.nodes) || !Array.isArray(t.outline) ? { refused: "format" } : t;
}
function Tn(e) {
  return "refused" in e;
}
function Rn(e) {
  return _(e) && _(e.drawing) && Array.isArray(e.nodes) && Array.isArray(e.outline) && typeof e.title == "string";
}
function Ln(e) {
  const t = Array.isArray(e.modules) ? e.modules.filter(Rn) : [];
  return [{ title: e.title, titleParts: e.titleParts, module: e.module, architecture: e.architecture, drawing: e.drawing, nodes: e.nodes, outline: e.outline, edges: e.edges }, ...t];
}
function Wn(e) {
  return Array.isArray(e.legend) ? e.legend.filter((t) => _(t) && typeof t.symbol == "string" && typeof t.group == "string" && _(t.drawing)) : [];
}
function Vn(e) {
  return Array.isArray(e.glossary) ? e.glossary.filter((t) => _(t) && typeof t.value == "string") : [];
}
const Dn = /* @__PURE__ */ new Set(["goal", "strategy", "solution", "context", "assumption", "justification", "moduleReference", "contractReference", "choice", "neutral", "module", "contract"]);
function On(e) {
  if (!_(e) || typeof e.name != "string" || !_(e.value)) return null;
  const { type: t, value: n } = e.value;
  return t === "text" && typeof n == "string" ? { name: e.name, value: { type: t, value: n } } : t === "count" && typeof n == "number" && Number.isFinite(n) ? { name: e.name, value: { type: t, value: n } } : null;
}
function Pn(e) {
  return !_(e) || typeof e.id != "string" ? null : {
    id: e.id,
    ...typeof e.identifier == "string" ? { identifier: e.identifier } : {},
    ...typeof e.kind == "string" && Dn.has(e.kind) ? { kind: e.kind } : {}
  };
}
function Bn(e) {
  return Array.isArray(e.problems) ? e.problems.map((t) => !_(t) || typeof t.code != "string" || t.severity !== "error" && t.severity !== "warning" || !Array.isArray(t.arguments) || !Array.isArray(t.elements) ? null : {
    code: t.code,
    severity: t.severity,
    ...typeof t.requirement == "string" ? { requirement: t.requirement } : {},
    arguments: t.arguments.map(On).filter((n) => n !== null),
    elements: t.elements.map(Pn).filter((n) => n !== null)
  }) : [];
}
function Hn(e) {
  return Array.isArray(e.findings) ? e.findings.map(
    (t) => _(t) && typeof t.id == "string" && typeof t.problem == "string" && Array.isArray(t.guidelines) ? t : null
  ) : [];
}
function jn(e, t, n) {
  const i = (r, h) => Array.isArray(r) ? r.map((f) => Number.isInteger(f) ? h[f] : null).filter((f) => f != null) : [], o = { problems: i(e.problems, t), findings: i(e.findings, n) }, s = o.problems.some((r) => r.severity === "error") ? "error" : o.problems.length > 0 || o.findings.length > 0 ? "warning" : null;
  return { ...o, worst: s };
}
function en(e) {
  return e.name?.trim() || e.value;
}
function tn(e) {
  return e.name?.trim() ? e.nameLanguage : Nt;
}
const Nt = "";
function X(e, t) {
  return t === null ? e.setAttribute("lang", Un) : typeof t == "string" && e.setAttribute("lang", t.replace(/_/g, "-")), e;
}
const Un = "en";
function nn({ title: e, titleParts: t }) {
  return Array.isArray(t) && t.every((i) => _(i) && typeof i.text == "string") && t.map((i) => i.text).join("") === e ? t : [{ text: typeof e == "string" ? e : "" }];
}
function _n(e, t = []) {
  const n = t.filter((s) => Number.isInteger(s.start) && Number.isInteger(s.end) && s.start >= 0 && s.end > s.start && s.end <= e.length).sort((s, r) => s.start - r.start), i = [];
  let o = 0;
  for (const s of n)
    s.start < o || (s.start > o && i.push(e.slice(o, s.start)), i.push({ use: s, text: e.slice(s.start, s.end) }), o = s.end);
  return o < e.length && i.push(e.slice(o)), i;
}
function zn(e) {
  const t = /* @__PURE__ */ new Set(), n = [];
  for (const i of e)
    for (const o of i.nodes)
      t.has(o.id) || (t.add(o.id), n.push(o));
  return n;
}
function Et(e, t) {
  if (t === "") return -1;
  const n = e.map((o, s) => ({ node: o, index: s })).filter(({ node: o, index: s }) => o.identifier.trim() === t && e.findIndex((r) => r.id === o.id) === s);
  if (n.length === 1) return n[0].index;
  const i = n.filter(({ node: o }) => !o.away);
  return i.length === 1 ? i[0].index : -1;
}
function qn(e, t) {
  const n = t[0]?.nodes ?? [], i = t.length > 1 ? zn(t) : n, o = (r) => {
    const h = r.startsWith("#") ? r.slice(1) : r, f = `${e}.`;
    if (!h.startsWith(f)) return null;
    let c;
    try {
      c = decodeURIComponent(h.slice(f.length));
    } catch {
      return { missing: h.slice(f.length) };
    }
    const d = Et(i, c);
    if (d >= 0) return i[d].id;
    const w = Et(n, c);
    return w >= 0 ? n[w].id : i.find((A) => A.id === c)?.id ?? { missing: c };
  };
  return { read: o, write: (r) => {
    const h = i.find((f) => f.id === r);
    if (!h) return null;
    for (const f of [h.identifier.trim(), r]) {
      if (f === "") continue;
      const c = `#${e}.${encodeURIComponent(f)}`;
      if (o(c) === r) return c;
    }
    return null;
  } };
}
function Pe(e, t) {
  const n = t.trim();
  if (n === "") return -1;
  const i = Et(e, n);
  if (i >= 0) return i;
  const o = e.findIndex((s) => s.module !== void 0 && xt(s) === n);
  return o >= 0 ? o : e.findIndex((s) => s.id === n);
}
function Jn(e, t) {
  const n = e[t], i = n.identifier.trim();
  return i !== "" && e[Pe(e, i)]?.id === n.id ? i : n.id;
}
function an(e) {
  return (e ?? "").split(/[\s,]+/).filter(Boolean);
}
function tt(e, t) {
  const n = e[t]?.id;
  return e.flatMap((i, o) => i.id === n ? [o] : []);
}
function Ce(e, t, n) {
  return tt(e, t).find((i) => n[i]) ?? t;
}
function Kn(e, t) {
  if (t === null) return e.map(() => !0);
  const n = e.map(() => !1);
  for (const s of t) {
    const r = Pe(e, s);
    if (!(r < 0))
      for (const h of tt(e, r)) n[h] = !0;
  }
  const i = new Set(e.filter((s, r) => n[r] && s.copyUnder === void 0).map((s) => s.id)), o = e.map((s, r) => n[r] && (s.copyUnder === void 0 || i.has(s.copyUnder)));
  return e.forEach((s, r) => {
    if (!n[r] || s.copyUnder === void 0) return;
    const h = tt(e, r);
    h.some((f) => o[f]) || (o[h[0]] = !0);
  }), o;
}
function Xn(e, t, n, i) {
  if (!Array.isArray(e) || e.length !== t) return Array.from({ length: t }, () => !0);
  const o = /* @__PURE__ */ new Map(), s = /* @__PURE__ */ new Map();
  n.forEach((c, d) => {
    c.copyUnder === void 0 ? o.set(c.id, i[d]) : s.set(c.id, (s.get(c.id) ?? /* @__PURE__ */ new Map()).set(c.copyUnder, i[d]));
  });
  const r = (c, d) => s.get(c)?.get(d) ?? o.get(c), h = e.map((c) => !c.toRelationship && o.get(c.from) === !0 && r(c.to, c.from) === !0), f = /* @__PURE__ */ new Map();
  e.forEach((c, d) => {
    f.has(c.relationship) || f.set(c.relationship, d);
  });
  for (let c = !0; c; )
    c = !1, e.forEach((d, w) => {
      if (h[w] || !d.toRelationship) return;
      const A = f.get(d.to);
      o.get(d.from) === !0 && A !== void 0 && h[A] && (h[w] = !0, c = !0);
    });
  return h;
}
function Yn(e, t, n = []) {
  if (t.every(Boolean)) return [...e];
  const i = [], o = [];
  for (const s of e) {
    const r = s.node < n.length ? Ce(n, s.node, t) : s.node;
    if (t[r]) {
      for (; o.length > 0 && o[o.length - 1] >= s.level; ) o.pop();
      i.push({ ...s, node: r, level: o.length + 1 }), o.push(s.level);
    }
  }
  return i;
}
const Zn = 40, Qn = 200;
function ei(e, t, n) {
  return t && n - t.at >= 0 && n - t.at < Qn ? t.device : e.deltaMode !== 0 || e.deltaX === 0 && Math.abs(e.deltaY) >= Zn ? "mouse" : "touchpad";
}
function ti(e, t, n, i) {
  return e.ctrlKey || e.metaKey || e.shiftKey || e.deltaY === 0 ? i : { device: t, at: n };
}
function ni(e, t, n) {
  if (e.ctrlKey || e.metaKey || t === "mouse" && !e.shiftKey && e.deltaY !== 0) {
    const s = Math.max(-50, Math.min(50, e.deltaY * n));
    return { kind: "zoom", factor: Math.exp(-s * 0.01) };
  }
  let i = e.deltaX * n, o = e.deltaY * n;
  return e.shiftKey && i === 0 && ([i, o] = [o, 0]), { kind: "pan", dx: -i, dy: -o };
}
function ii(e) {
  return e.join(", ");
}
const on = 160, ai = 120, rn = typeof Intl.Segmenter == "function" ? new Intl.Segmenter(void 0, { granularity: "sentence" }) : null, sn = typeof Intl.Segmenter == "function" ? new Intl.Segmenter(void 0, { granularity: "grapheme" }) : null;
function oi(e) {
  return e.split(/\r\n|[\r\n\u2028\u2029\u0085]/).find((t) => t.trim() !== "")?.trim() ?? "";
}
const ri = /(?:(?:^|[\s(])(?:[Ee]\.[Gg]|[Ii]\.[Ee]|[Cc]f|[Vv]iz|[Vv]s|Mr|Mrs|Ms|Dr|Rev)|^(?:[0-9]+|[A-Za-z]))\.$/;
function si(e) {
  const t = oi(e);
  if (rn === null) return t;
  let n = "";
  for (const { segment: i } of rn.segment(t))
    if (n += i, !ri.test(n.trimEnd())) break;
  return n.trim();
}
function li(e) {
  return sn === null ? [...e] : Array.from(sn.segment(e), (t) => t.segment);
}
function ci(e) {
  const t = si(e), n = li(t);
  if (n.length <= on) return t;
  const i = n.slice(0, on - 1);
  let o = -1;
  for (let s = i.length - 1; s >= ai; s -= 1)
    if (/^\s$/u.test(i[s])) {
      o = s;
      break;
    }
  return `${(o >= 0 ? i.slice(0, o) : i).join("").trimEnd()}…`;
}
const di = 57344, nt = 57345, ui = 57355, [yn, fi, hi, wn] = [di, nt, nt + 9, ui].map((e) => String.fromCharCode(e)), gi = new RegExp(`${yn}([${fi}-${hi}]+)${wn}`);
function Sn(e) {
  return yn + String(e).replace(/\d/g, (t) => String.fromCharCode(nt + Number(t))) + wn;
}
function pi(e) {
  return e.split(gi).map((t, n) => n % 2 === 0 ? t : Number([...t].map((i) => i.charCodeAt(0) - nt).join("")));
}
function bn(e, t) {
  return pi(e).map((n) => typeof n == "string" ? n : t[n]?.text ?? Sn(n)).join("");
}
const mi = {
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
}, Ai = {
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
}, yi = {
  en: "libSACM reported a finding about the file.",
  ja: "libSACM がファイルについて指摘しました。"
}, Ft = {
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
}, Ct = { en: ", ", ja: "、" }, wi = { en: "with no name", ja: "（名前なし）" }, Si = {
  en: { identifier: "ID", name: "name", statement: "description" },
  ja: { identifier: "ID", name: "名前", statement: "説明" }
}, bi = {
  en: { identifier: "identifier", version: "version", intent: "intent", applicability: "applicability", consequences: "consequences" },
  ja: { identifier: "識別子", version: "バージョン", intent: "意図", applicability: "適用可能性", consequences: "結果" }
};
function vi(e, t) {
  return e.split(" ").filter(Boolean).map((n) => Si[t][n] ?? n).join(Ct[t]);
}
const Mi = /* @__PURE__ */ new Set(["error", "message", "reason", "detail", "label"]);
function Xe(e, t) {
  return e.identifier === null ? e.id : e.kind ? `${Ft[t][e.kind]} ${e.identifier}` : e.identifier;
}
function xi(e, t) {
  const { text: n, quoted: i } = Ni(e, t);
  return bn(n, i);
}
function Ni(e, t) {
  const n = t === "ja" ? Ai : mi, [i, o, s] = e.elements, r = [], h = (A) => e.arguments.find((v) => v.name === A)?.value.value, f = (A) => {
    const v = e.arguments.find((m) => m.name === A), y = String(v?.value.value ?? "");
    return v?.language === void 0 || y === "" ? y : (r.push({ text: y, language: v.language }), Sn(r.length - 1));
  }, c = h("end"), d = Ei(e, c !== void 0), w = n[d];
  if (w !== void 0) {
    const A = {
      a: i ? Xe(i, t) : "",
      b: o ? Xe(o, t) : "",
      // The lower end of a line part of its own confidence argument (AF-GSN-035).
      c: s ? Xe(s, t) : "",
      kindA: Ft[t][i?.kind ?? "neutral"],
      kindB: Ft[t][o?.kind ?? "neutral"],
      all: e.elements.map((y) => Xe(y, t)).join(Ct[t]),
      identifier: i?.identifier ?? i?.id ?? "",
      end: c === void 0 ? "" : String(c),
      text: f("text"),
      name: f("name"),
      count: String(e.elements.length),
      // What libSACM's validation lists at most, in bytes, as MiB (SACM-SEC-004).
      limit: `${Math.round(Number(h("max") ?? 0) / 1048576)} MiB`,
      // A review finding (FI10): its id, and its problem's first line, which
      // the core gives, said as its summary, as the Review tab's row says it (#1031).
      finding: String(h("finding") ?? ""),
      problem: ci(String(h("problem") ?? "")),
      // The agent that filed it, if one did (FI5).
      // One with no name, which the core stamps blank (#965), as one.
      client: String(h("client") ?? "").trim() === "" ? wi[t] : String(h("client")),
      // An away element's own texts that differ (AF-GSN-015).
      differs: vi(String(h("differs") ?? ""), t),
      // The module that does not publish what an away element cites (AF-GSN-016).
      module: String(h("module") ?? ""),
      // The contract module whose top away goal cites a supported goal (AF-GSN-026).
      contract: String(h("contract") ?? ""),
      // A pattern's token, and the tokens a concrete node uses (AF-GSN-027 to 029).
      token: String(h("token") ?? ""),
      // The branch a location of a piece of evidence is on (EV.8, #998).
      branch: String(h("branch") ?? ""),
      tokens: String(h("tokens") ?? "").split(" {").map((y, m) => m === 0 ? y : `{${y}`).join(Ct[t]),
      // What the pattern lacks (AF-GSN-031, AF-GSN-032).
      topic: bi[t][String(h("topic") ?? "")] ?? String(h("topic") ?? "")
    }, v = w.replace(/\{(\w+)\}/g, (y, m) => A[m] ?? `{${m}}`);
    return e.code.startsWith("SACM-") && e.code !== "SACM-SEC-004" ? { text: ln(bn(v, r), e), quoted: [] } : { text: v, quoted: r };
  }
  return { text: ln(yi[t], e), quoted: [] };
}
function Ei(e, t) {
  const n = e.elements.length > 1;
  return (e.code === "AF-GSN-001" || e.code === "AF-GSN-025") && !n ? `${e.code}-self` : e.code === "AF-GSN-007" && n ? "AF-GSN-007-many" : e.code === "AF-GSN-027" && n ? "AF-GSN-027-many" : e.code === "AF-GSN-033" && e.arguments.some((i) => i.name === "tokens" && String(i.value.value).includes(" {")) ? "AF-GSN-033-many" : e.code === "AF-GSN-030" ? e.elements.length === 0 ? "AF-GSN-030-none" : n ? "AF-GSN-030-many" : e.code : e.code === "AF-GSN-034" && e.arguments.some((i) => i.name === "line") ? n ? "AF-GSN-034-line" : "AF-GSN-034-challenge" : e.code === "AF-VIEW-009" && t ? "AF-VIEW-009-end" : (e.code === "AF-REG-003" || e.code === "AF-REG-005") && !e.arguments.some((i) => i.name === "name") ? `${e.code}-id` : e.code === "check-evidence-state-fixed" && e.arguments.some((i) => i.name === "branch") ? "check-evidence-state-fixed-branch" : (e.code === "AF-REVIEW-101" || e.code === "AF-REVIEW-102") && e.arguments.some((i) => i.name === "client") ? `${e.code}-agent` : e.code;
}
function ln(e, t) {
  const n = t.arguments.filter((i) => !Mi.has(i.name)).filter((i) => i.value.type === "count" || i.value.value.length <= 80).map((i) => `${i.name}: ${String(i.value.value)}`);
  return n.length > 0 ? `${e} (${ii(n)})` : e;
}
const Fi = "http://www.w3.org/2000/svg", Ci = "http://www.w3.org/XML/1998/namespace", Gi = /* @__PURE__ */ new Set(["svg", "g", "title", "desc", "rect", "circle", "ellipse", "line", "polyline", "polygon", "path", "text", "tspan"]);
function ki(e) {
  const t = e.toLowerCase();
  return t.startsWith("on") || t === "style" || t === "href" || t === "xmlns" ? !1 : t.includes(":") ? t === "xml:lang" || t === "xml:space" : /^[a-z][a-z0-9-]*$/.test(t);
}
function Ii(e) {
  return Gi.has(e);
}
const $i = /* @__PURE__ */ new Set(["aria-labelledby", "aria-describedby"]);
function Gt(e, t, n) {
  if (!Ii(t.name)) return null;
  const i = e.createElementNS(Fi, t.name);
  for (const [o, s] of Object.entries(t.attributes))
    ki(o) && (o === "id" ? i.setAttribute("id", n + s) : $i.has(o) ? i.setAttribute(o, s.split(/\s+/).filter(Boolean).map((r) => n + r).join(" ")) : o.startsWith("xml:") ? i.setAttributeNS(Ci, o, s) : i.setAttribute(o, s));
  for (const o of t.children)
    if (typeof o == "string") i.append(e.createTextNode(o));
    else {
      const s = Gt(e, o, n);
      s && i.append(s);
    }
  return i;
}
const Ti = /* @__PURE__ */ new Set(["https:", "http:", "mailto:"]);
function Ri(e) {
  if (e === "" || /[\u0000-\u0020\u007f-\u009f\u00a0\u1680\u2000-\u200f\u2028-\u202f\u205f-\u206f\u3000\ufeff\\]/.test(e)) return null;
  let t;
  try {
    t = new URL(e);
  } catch {
    return null;
  }
  return !Ti.has(t.protocol) || !e.startsWith(t.protocol) ? null : t.protocol === "mailto:" ? t.pathname !== "" ? t.href : null : !e.startsWith(`${t.protocol}//`) || t.hostname === "" || t.username !== "" || t.password !== "" ? null : t.href;
}
function Li(e, t) {
  const n = Ri(t);
  if (n === null) {
    const o = e.createElement("span");
    return o.className = "afv-location afv-reader-text", o.textContent = t, o;
  }
  const i = e.createElement("a");
  return i.className = "afv-location afv-reader-text", i.href = n, i.rel = "noopener noreferrer", n.startsWith("mailto:") || (i.target = "_blank"), i.textContent = t, i;
}
const $t = {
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
function Wi(e) {
  const { PUBLIC_INSET: t, SYMBOL_WIDTH: n, SYMBOL_HEIGHT: i, TAB_WIDTH: o, TAB_HEIGHT: s } = $t, r = e > 0 ? Math.max(t, e * (1 - Math.SQRT1_2) + 1) : t, h = { left: r + n, right: r, top: r + s, bottom: r + s + i }, f = { left: r + n, right: r + n - o, top: r, bottom: r + s };
  let c = 1 / 0;
  for (const d of [h, f])
    for (const w of [d.left, d.right])
      for (const A of [d.top, d.bottom])
        c = Math.min(c, w < e && A < e ? e - Math.hypot(e - w, e - A) : Math.min(w, A));
  return c;
}
function Vi(e) {
  const { PADDING: t, CONTEXT_RADIUS: n, COMPARTMENT_PAD: i, BAND_PAD: o } = $t, s = n - Math.hypot(n - (t + n / 2), n - t);
  let r = e.rounded ? Math.min(t, s) : t;
  return e.away && (r = Math.min(r, i)), e.public && (r = Math.min(r, Wi(e.rounded ? n : 0))), e.connector && (r = Math.min(r, o)), r;
}
const Di = 1;
function Oi(e, t, n) {
  return e + Di <= n * t + 1e-9;
}
function cn(e, t) {
  const n = e.length;
  let i = 0;
  for (let r = 0; r < n; r += 1) {
    const h = e[r], f = e[(r + 1) % n];
    i += h.x * f.y - f.x * h.y;
  }
  const o = i >= 0 ? 1 : -1, s = e.map((r, h) => {
    const f = e[(h + 1) % n], c = Math.hypot(f.x - r.x, f.y - r.y) || 1, d = { x: (f.y - r.y) / c * o, y: -(f.x - r.x) / c * o };
    return { a: { x: r.x + d.x * t, y: r.y + d.y * t }, b: { x: f.x + d.x * t, y: f.y + d.y * t } };
  });
  return s.map((r, h) => {
    const f = s[(h + n - 1) % n], c = { x: f.b.x - f.a.x, y: f.b.y - f.a.y }, d = { x: r.b.x - r.a.x, y: r.b.y - r.a.y }, w = c.x * d.y - c.y * d.x;
    if (Math.abs(w) < 1e-9) return r.a;
    const A = ((r.a.x - f.a.x) * d.y - (r.a.y - f.a.y) * d.x) / w;
    return { x: f.a.x + c.x * A, y: f.a.y + c.y * A };
  });
}
function Pi(e) {
  return (Math.max(1, e) / 2 + 1 + 0.5) / e;
}
const De = { width: 1, gap: 1, label: 2 }, dn = 8, x = (e) => String(Math.round(e * 1e3) / 1e3), vn = (e) => e.trim().split(/\s+/).map((t) => t.split(",").map(Number)).map(([t, n]) => ({ x: t, y: n })), wt = (e) => e.map((t) => `${x(t.x)},${x(t.y)}`).join(" ");
function Bi(e) {
  const t = (e.match(/-?\d+(?:\.\d+)?(?:e-?\d+)?/gi) ?? []).map(Number), n = [];
  for (let i = 0; i + 1 < t.length; i += 2) n.push({ x: t[i], y: t[i + 1] });
  return n;
}
function Hi(e, t) {
  const n = e.findIndex((s) => s.x > t);
  if (n < 0) return null;
  const i = e.length, o = [];
  for (let s = 0; s < i; s += 1) {
    const r = e[(n + s) % i], h = e[(n + s + 1) % i], [f, c] = [r.x <= t, h.x <= t];
    if (f && o.push(r), f !== c) {
      const d = (t - r.x) / (h.x - r.x);
      o.push({ x: t, y: r.y + (h.y - r.y) * d });
    }
  }
  return o;
}
function Oe(e, t, n, i) {
  return e * n > dn && t * n > dn && Oi(Math.max(1, n) / 2 + 1 + 1, n, i);
}
const ji = { away: !1, public: !1, connector: !1 };
function Ui(e, t, n) {
  let [i, o, s, r] = [e[0], e[1], e[0] + e[2], e[1] + e[3]], h = Math.max(1, n) / 2;
  for (const c of t)
    if (c.ring) {
      for (const d of c.tag === "polygon" ? vn(c.attributes.points) : Bi(c.attributes.d))
        i = Math.min(i, d.x), o = Math.min(o, d.y), s = Math.max(s, d.x), r = Math.max(r, d.y);
      h = Math.max(h, De.width / 2);
    }
  const f = (h + 3 + 1) / n;
  return [i - f, o - f, s - i + 2 * f, r - o + 2 * f];
}
function _i(e, t, n, i, o = null, s = ji) {
  if (e !== "rect" && e !== "ellipse" && e !== "polygon" && e !== "path") return [];
  const r = e === "rect" && t("rx") !== null && Number(t("rx")) > 0 || e === "path" && ((t("d") ?? "").match(/A/gi) ?? []).length === 2, h = s.public && (e === "rect" || r), f = e === "polygon" && n.split(/\s+/).includes("af-choice") ? $t.PADDING : Vi({ ...s, public: h, rounded: r }), c = (m) => Number(t(m) ?? "NaN"), d = e === "rect" ? ["x", "y", "width", "height", "rx", "ry"] : e === "ellipse" ? ["cx", "cy", "rx", "ry"] : e === "polygon" ? ["points"] : ["d"], w = { tag: e, attributes: {} };
  for (const m of d) {
    const M = t(m);
    M !== null && (w.attributes[m] = M);
  }
  const A = n.split(/\s+/), v = Pi(i);
  if (e === "polygon") {
    const m = vn(t("points") ?? "");
    if (m.length < 3 || m.some((I) => !Number.isFinite(I.x) || !Number.isFinite(I.y))) return [w];
    if (A.includes("af-choice")) {
      const I = (Math.max(1, i) / 2 + De.gap + De.width / 2) / i, W = cn(m, I), H = o === null ? null : Hi(W, o - (De.label + De.width / 2) / i);
      return H === null ? [w, { tag: "polygon", attributes: { points: wt(W) }, ring: !0 }] : H.length < 2 ? [w] : [w, { tag: "path", attributes: { d: `M${wt(H).replaceAll(" ", "L")}` }, ring: !0 }];
    }
    const M = m.map((I) => I.x), F = m.map((I) => I.y);
    return Oe(Math.max(...M) - Math.min(...M), Math.max(...F) - Math.min(...F), i, f) ? [w, { tag: "polygon", attributes: { points: wt(cn(m, -v)) } }] : [{ ...w, heavy: !0 }];
  }
  if (e === "rect") {
    const [m, M, F, I] = ["x", "y", "width", "height"].map(c), W = A.includes("af-neutral");
    if (![m, M, F, I].every(Number.isFinite)) return [];
    if (!Oe(F, I, i, f)) return [{ ...w, heavy: !0, ...W ? { dashed: !0 } : {} }];
    const H = { tag: "rect", attributes: { x: x(m + v), y: x(M + v), width: x(F - 2 * v), height: x(I - 2 * v) } }, de = c("rx");
    if (Number.isFinite(de)) {
      const Ge = c("ry");
      H.attributes.rx = x(Math.max(0, de - v)), H.attributes.ry = x(Math.max(0, (Number.isFinite(Ge) ? Ge : de) - v));
    }
    return W ? [{ ...H, dashed: !0 }] : [w, H];
  }
  if (e === "ellipse") {
    const [m, M, F, I] = ["cx", "cy", "rx", "ry"].map(c);
    return [m, M, F, I].every(Number.isFinite) ? Oe(2 * F, 2 * I, i, f) ? [w, { tag: "ellipse", attributes: { cx: x(m), cy: x(M), rx: x(F - v), ry: x(I - v) } }] : [{ ...w, heavy: !0 }] : [];
  }
  const y = zi(t("d") ?? "", v, i, f);
  return y ? [w, { tag: "path", attributes: { d: y } }] : [{ ...w, heavy: !0 }];
}
function zi(e, t, n, i) {
  const o = (e.match(/-?\d+(?:\.\d+)?(?:e-?\d+)?/gi) ?? []).map(Number), s = (e.match(/A/gi) ?? []).length;
  if (s === 2 && o.length === 22) {
    const [r, h, f, c, d] = [o[0], o[2], o[8], o[16], o[19]];
    if (!Oe(c - r, d - f, n, i)) return null;
    const [w, A, v, y] = [r + t, f + t, c - t, d - t], m = Math.max(0, h - t);
    return `M${x(w)},${x(A + m)}A${x(m)},${x(m)} 0 0 1 ${x(w + m)},${x(A)}L${x(v - m)},${x(A)}A${x(m)},${x(m)} 0 0 1 ${x(v)},${x(A + m)}L${x(v)},${x(y)}L${x(w)},${x(y)}Z`;
  }
  if (s === 1 && o.length === 13) {
    const [r, h, f, c, d] = [o[0], o[1], o[3], o[7], o[10]];
    if (!Oe(c - r, d - (h - f), n, i)) return null;
    const [w, A, v] = [r + t, c - t, d - t], y = Math.max(0, f - t);
    return `M${x(w)},${x(h)}A${x((A - w) / 2)},${x(y)} 0 0 1 ${x(A)},${x(h)}L${x(A)},${x(v)}L${x(w)},${x(v)}Z`;
  }
  return null;
}
function pe(e, t) {
  return !e[t].reference && t + 1 < e.length && e[t + 1].level > e[t].level;
}
function it(e, t) {
  for (let n = t - 1; n >= 0; n--) if (e[n].level < e[t].level) return n;
  return null;
}
function at(e, t) {
  const n = [];
  let i = 1 / 0;
  return e.forEach((o, s) => {
    o.level > i || (i = 1 / 0, n.push(s), t.has(s) && pe(e, s) && (i = o.level));
  }), n;
}
function Mn(e, t, n) {
  let i = null;
  for (let o = it(e, n); o !== null; o = it(e, o))
    t.has(o) && (i ??= new Set(t), i.delete(o));
  return i ?? t;
}
function qi(e, t) {
  const n = it(e, t), i = e[t].level;
  let o = 0, s = 0;
  for (let r = n === null ? 0 : n + 1; r < e.length && !(n !== null && e[r].level <= e[n].level); r++)
    e[r].level === i && (s += 1, r <= t && (o += 1));
  return { position: o, size: s };
}
function Ji(e) {
  return ["ArrowDown", "ArrowUp", "ArrowRight", "ArrowLeft", "Home", "End"].includes(e);
}
function Ki(e, t, n, i) {
  const o = Mn(e, t, n), s = at(e, o), r = s.indexOf(n);
  switch (i) {
    case "ArrowDown":
      return { at: s[Math.min(r + 1, s.length - 1)] ?? n, folded: o };
    case "ArrowUp":
      return { at: s[Math.max(r - 1, 0)] ?? n, folded: o };
    case "Home":
      return { at: s[0] ?? n, folded: o };
    case "End":
      return { at: s[s.length - 1] ?? n, folded: o };
    case "ArrowRight": {
      if (!pe(e, n)) return { at: n, folded: o };
      if (o.has(n)) {
        const h = new Set(o);
        return h.delete(n), { at: n, folded: h };
      }
      return { at: n + 1, folded: o };
    }
    case "ArrowLeft":
      return pe(e, n) && !o.has(n) ? { at: n, folded: new Set(o).add(n) } : { at: it(e, n) ?? n, folded: o };
  }
}
function un(e, t, n) {
  const i = e.findIndex((o) => o.node === n && !o.reference);
  return i < 0 ? null : { row: i, folded: Mn(e, t, i) };
}
function Xi(e, t, n, i) {
  if (!pe(e, n)) return { at: i, folded: t };
  const o = new Set(t);
  return o.has(n) ? o.delete(n) : o.add(n), { at: i >= 0 && !at(e, o).includes(i) ? n : i, folded: o };
}
const Yi = 0.05, Zi = 4, Ye = 1.25, Ze = 0.2;
function St(e, t, n = 16) {
  const [i, o, s, r] = e, h = { width: Math.max(1, t.width - 2 * n), height: Math.max(1, t.height - 2 * n) }, f = Math.min(h.width / Math.max(1, s), h.height / Math.max(1, r), 1);
  return {
    x: i + s / 2 - t.width / 2 / f,
    y: o + r / 2 - t.height / 2 / f,
    scale: f
  };
}
function Ve(e, t, n) {
  const i = Math.min(Zi, Math.max(Math.min(Yi, e.scale), e.scale * t)), o = e.x + n.x / e.scale, s = e.y + n.y / e.scale;
  return { x: o - n.x / i, y: s - n.y / i, scale: i };
}
function Qe(e, t, n) {
  return { ...e, x: e.x - t / e.scale, y: e.y - n / e.scale };
}
function fn(e, t, n, i = 24) {
  const [o, s, r, h] = t, f = i / e.scale, c = n.width / e.scale, d = n.height / e.scale, w = (A, v, y, m) => v + 2 * f > m ? A + v / 2 - m / 2 : A - f < y ? A - f : A + v + f > y + m ? A + v + f - m : y;
  return { ...e, x: w(o, r, e.x, c), y: w(s, h, e.y, d) };
}
const Qi = (e) => Math.round(e * 100) / 100;
function ea(e, t) {
  return [e.x, e.y, t.width / e.scale, t.height / e.scale].map(Qi).join(" ");
}
const ta = {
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
}, xn = {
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
function Nn(e) {
  return Tt(e) === "ja" ? xn : ta;
}
function Tt(e) {
  return e.toLowerCase().split("-")[0] === "ja" ? "ja" : "en";
}
function ce(e, t) {
  return e.replace(/\{(\w+)\}/g, (n, i) => i in t ? String(t[i]) : n);
}
function kt(e, t) {
  const n = e[t.kind] ?? e.neutral;
  return t.away ? ce(e.away, { kind: e === xn ? n : n.toLowerCase() }) : n;
}
function na(e, t, n = null) {
  const i = [
    t.defeated ? e.defeated : null,
    t.undeveloped ? e.undeveloped : null,
    t.supportedByContract ? e.supportedByContract : null,
    t.uninstantiated ? e.uninstantiated : null,
    n === "error" ? e.error : n === "warning" ? e.warning : null
  ].filter(Boolean), o = kt(e, t);
  return i.length > 0 ? `${o} (${i.join(e.listSeparator)})` : o;
}
function ia(e) {
  if (e.label !== void 0) return e.label;
  const n = (e.name && e.name.trim() !== "" && e.name.trim() !== e.identifier.trim() ? e.name : null) || e.statement || "";
  return n.trim() === e.identifier.trim() ? "" : n;
}
function aa(e, t, n) {
  const i = (f) => f.charAt(0).toUpperCase() + f.slice(1), o = e, s = o[`legend${i(t)}`], r = o[`legend${i(t)}Meaning`], h = o[`legendGroup${i(n)}`];
  return s && r && h ? { name: s, meaning: r, group: h } : null;
}
const Y = "http://www.w3.org/2000/svg", oa = 4, ra = 300, sa = 300;
function p(e, t, n, i) {
  const o = e.createElement(t);
  return n && (o.className = n), i !== void 0 && (o.textContent = i), o;
}
function Q(e, t, n, i) {
  const o = p(e, "button", `afv-button ${i}`, n);
  return o.type = "button", o.setAttribute("aria-label", t), o.title = t, o;
}
function hn(e, t, n, i, o) {
  return n.definition ? X(p(e, t, `${i}afv-reader-text`, n.definition), n.definitionLanguage) : p(e, t, `${i}afv-tip-none`, o.noDefinition);
}
function It(e, t, n) {
  const i = Nn(n);
  e.lang = Tt(n);
  const o = t.refused === "version" ? ce(i.refusedVersion, { version: t.version }) : t.refused === "load" ? i.refusedLoad : i.refusedFormat;
  e.replaceChildren(p(e.ownerDocument, "p", "afv-refused", o));
}
function la(e, t) {
  const n = t.documentElement, i = e.matchMedia?.("(prefers-color-scheme: dark)"), o = /* @__PURE__ */ new Set(), s = () => n.dataset.theme ? n.dataset.theme === "dark" : i?.matches ?? !1;
  return {
    isDark: s,
    toggle: () => {
      n.dataset.theme = s() ? "light" : "dark";
      for (const r of o) r();
    },
    watch: (r) => (o.add(r), i?.addEventListener("change", r), () => {
      o.delete(r), i?.removeEventListener("change", r);
    })
  };
}
function ca(e, t) {
  return { window: e, document: t, root: t, theme: la(e, t) };
}
function gn(e, t) {
  if (t === null || t.trim() === "") return -1;
  const n = t.trim(), i = (s) => s.module !== void 0 && (s.module.identifier === n || s.module.id === n), o = e.findIndex((s) => i(s) && s.architecture !== !0);
  return o >= 0 ? o : e.findIndex(i);
}
function da(e, t, n = !1) {
  return e.findIndex((i) => i.module?.id === t && i.architecture === !0 === n);
}
function ua(e, t) {
  const n = e.map((o, s) => ({ view: o, index: s })).filter(({ view: o }) => o.nodes.some((s) => s.id === t));
  return (n.find(({ view: o }) => o.module && o.nodes.some((s) => s.id === t && s.opens?.select !== t)) ?? n.find(({ view: o }) => o.module) ?? n[0])?.index ?? -1;
}
function fa(e, t, n) {
  const i = e.bottom + 6;
  if (i + t <= n - 8) return i;
  const o = e.top - t - 6;
  return o >= 8 ? o : Math.max(8, Math.min(i, n - 8 - t));
}
function ha(e, t, n = ca(window, document), i = {}) {
  const o = Ln(t), s = i.elementId === void 0 ? e.id || "case" : i.elementId;
  let r = {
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
    ...i
  };
  const h = { navigatorHidden: null, glossaryHidden: !1, legendHidden: !0, view: null, fitted: !0, selected: null, folded: /* @__PURE__ */ new Set(), detailsHidden: !0, wheel: null };
  let f = { teardown: () => {
  }, select: () => {
  }, clear: () => {
  } }, c = 0, d = !1, w = null;
  const A = (m, M) => {
    if (d) {
      w = [m, M];
      return;
    }
    f.teardown(), m !== c && (h.view = null, h.selected = null, h.folded = /* @__PURE__ */ new Set()), c = m, d = !0;
    try {
      f = ga(e, t, o, m, M, h, n, A, r);
    } finally {
      d = !1;
    }
    const F = w;
    w = null, F && A(...F);
  }, v = gn(o, r.view);
  A(v >= 0 ? v : 0, { select: null, focus: null, follow: !0 });
  const y = (m, M) => Array.isArray(m) && Array.isArray(M) ? m.join(" ") === M.join(" ") : m === M;
  return {
    update(m) {
      const M = r;
      r = { ...r, ...m };
      const F = (W) => W in m && !y(M[W], r[W]);
      if (F("outline") && (h.navigatorHidden = null), F("view")) {
        const W = gn(o, r.view);
        A(W >= 0 ? W : 0, { select: null, focus: null, follow: !1 }), "selected" in m && r.selected !== null && f.select(r.selected);
        return;
      }
      if (["language", "show", "highlight", "outline", "narrowAt", "headings", "wheelMoves", "elementId", "prefix"].some(F) && A(c, { select: h.selected, focus: null, follow: !1, keepView: !0 }), "selected" in m)
        if (r.selected === null)
          h.selected !== null && f.clear();
        else {
          const { nodes: W } = o[c], H = Pe(W, r.selected);
          H >= 0 && W[H].id !== h.selected && f.select(r.selected);
        }
    },
    destroy: () => f.teardown()
  };
}
function ga(e, t, n, i, o, s, r, h, f) {
  const { document: c } = r, d = Nn(f.language ?? t.language), { elementId: w, prefix: A } = f, v = n[i], y = v.nodes, m = Kn(y, f.show), M = Yn(v.outline, m, y), F = Vn(t), I = Wn(t).flatMap((a) => {
    const l = aa(d, a.symbol, a.group);
    return l ? [{ ...a, said: l }] : [];
  }), W = Bn(t), H = Hn(t), de = y.map((a) => jn(a, W, H)), Ge = Tt(f.language ?? t.language);
  e.lang = Ge;
  const ee = w === null ? null : qn(w, n), En = (a) => ee?.write(y[a].id) ?? null, oe = (a, l, u) => p(c, f.headings ? `h${a}` : "p", l, u), ot = (a, l = !1) => da(n, a, l), me = [], N = (a, l, u, g) => {
    a.addEventListener(l, u, g), me.push(() => a.removeEventListener(l, u, g));
  }, Be = p(c, "header", "afv-bar");
  Be.setAttribute("part", "toolbar");
  const ke = oe(1, "afv-title", "");
  ke.id = `${A}title`, ke.append(...nn(v).map((a) => a.language === void 0 ? a.text : X(p(c, "span", "", a.text), a.language)));
  const Ie = p(c, "div", "afv-tools");
  Ie.setAttribute("role", "group"), Ie.setAttribute("aria-label", d.toolbar);
  const Ae = Q(c, d.navigator, d.navigator, "afv-navigator-toggle"), Rt = Q(c, d.zoomOut, "−", "afv-zoom-out"), Lt = Q(c, d.zoomIn, "+", "afv-zoom-in"), Wt = Q(c, d.fit, d.fit, "afv-fit"), Vt = p(c, "output", "afv-zoom-level"), Dt = [
    [d.panLeft, "←", "afv-pan-left", 1, 0],
    [d.panUp, "↑", "afv-pan-up", 0, 1],
    [d.panDown, "↓", "afv-pan-down", 0, -1],
    [d.panRight, "→", "afv-pan-right", -1, 0]
  ].map(([a, l, u, g, S]) => ({ made: Q(c, a, l, u), dx: g, dy: S })), rt = Q(c, d.dark, d.dark, "afv-dark"), ue = F.length > 0 ? Q(c, d.glossary, d.glossary, "afv-glossary-toggle") : null, fe = I.length > 0 ? Q(c, d.legend, d.legend, "afv-legend-toggle") : null;
  Ie.append(Ae, ...ue ? [ue] : [], ...fe ? [fe] : [], Rt, Lt, Wt, Vt, ...Dt.map((a) => a.made), rt);
  let re = null;
  if (n.length > 1) {
    const a = p(c, "label", "afv-view");
    re = p(c, "select", "afv-view-picker"), re.id = `${A}view`, a.htmlFor = re.id, a.append(p(c, "span", "afv-view-label", d.view), re), n.forEach((l, u) => {
      const g = p(c, "option", "", l.title), [S, ...b] = nn(l);
      b.length === 0 && X(g, S.language), g.value = String(u), g.selected = u === i, re.append(g);
    }), Be.append(ke, a, Ie);
  } else Be.append(ke, Ie);
  const ye = p(c, "div", "afv-body"), V = p(c, "nav", "afv-navigator");
  V.id = `${A}navigator`, V.setAttribute("part", "outline");
  const He = oe(2, "afv-navigator-title", d.navigator);
  He.id = `${A}navigator-title`, V.setAttribute("aria-labelledby", He.id), Ae.setAttribute("aria-controls", V.id), Ae.setAttribute("aria-pressed", "true");
  const te = p(c, "ul", "afv-tree");
  te.setAttribute("role", "tree"), te.setAttribute("aria-labelledby", He.id), V.append(He, te);
  const C = p(c, "div", "afv-stage");
  C.setAttribute("part", "diagram"), C.tabIndex = 0, C.setAttribute("role", "region"), C.setAttribute("aria-label", d.drawing);
  const z = p(c, "aside", "afv-details");
  z.id = `${A}details`, z.setAttribute("part", "details"), z.setAttribute("aria-label", d.details), z.setAttribute("aria-live", "polite"), z.hidden = !0;
  const we = p(c, "p", "afv-status");
  we.setAttribute("role", "status");
  const st = p(c, "p", "afv-hidden-text", d.hint);
  st.id = `${A}hint`, te.setAttribute("aria-describedby", st.id);
  const lt = p(c, "p", "afv-hidden-text", d.panHint);
  lt.id = `${A}pan-hint`, C.setAttribute("aria-describedby", `${ke.id} ${lt.id}`);
  const D = F.length > 0 ? p(c, "section", "afv-glossary") : null;
  D?.setAttribute("part", "glossary");
  const L = I.length > 0 ? p(c, "section", "afv-legend") : null;
  L?.setAttribute("part", "legend");
  const O = p(c, "div", "afv-tip");
  O.id = `${A}tip`, O.setAttribute("aria-live", "polite"), O.hidden = !0, ye.append(C, z, V, ...D ? [D] : [], ...L ? [L] : []), ye.classList.toggle("afv-has-glossary", D !== null), ye.classList.toggle("afv-has-legend", L !== null), e.replaceChildren(Be, ye, we, st, lt, O);
  const q = Gt(c, v.drawing, A);
  if (!q)
    return It(e, { refused: "format" }, f.language ?? t.language), { teardown: () => {
    }, select: () => {
    }, clear: () => {
    } };
  const je = (v.drawing.attributes.viewBox ?? "0 0 1 1").split(/\s+/).map(Number);
  q.setAttribute("width", "100%"), q.setAttribute("height", "100%"), q.setAttribute("preserveAspectRatio", "xMinYMin meet"), C.append(q);
  const Se = c.createElementNS(Y, "g");
  Se.setAttribute("class", "afv-marks"), Se.setAttribute("aria-hidden", "true");
  const Fn = new Set(
    f.highlight.flatMap((a) => {
      const l = Pe(y, a);
      return l < 0 ? [] : tt(y, l).filter((u) => m[u]);
    })
  );
  for (const a of Fn) {
    const l = c.createElementNS(Y, "rect");
    l.setAttribute("class", "afv-highlight");
    const [u, g, S, b] = y[a].bounds;
    l.setAttribute("x", String(u - 6)), l.setAttribute("y", String(g - 6)), l.setAttribute("width", String(S + 12)), l.setAttribute("height", String(b + 12)), Se.append(l);
  }
  const Ue = c.createElementNS(Y, "g");
  Ue.setAttribute("class", "afv-problem-marks"), Ue.setAttribute("aria-hidden", "true"), y.forEach((a, l) => {
    const { worst: u } = de[l];
    !u || !m[l] || !Array.isArray(a.mark) || Ue.append(pa(c, a.mark, u));
  }), q.append(Ue);
  const _e = c.createElementNS(Y, "g");
  _e.setAttribute("aria-hidden", "true"), Se.append(_e);
  const ct = c.createElementNS(Y, "g"), $e = c.createElementNS(Y, "rect");
  $e.setAttribute("class", "afv-ring afv-hide"), Se.append(ct, $e), q.append(Se);
  const be = c.createElementNS(Y, "g");
  be.setAttribute("class", "afv-hits"), be.setAttribute("aria-hidden", "true");
  const Ot = (a, l, u) => {
    const g = c.createElementNS(Y, "rect");
    g.setAttribute("class", `afv-hit ${l}`);
    const [S, b, E, R] = a;
    g.setAttribute("x", String(S)), g.setAttribute("y", String(b)), g.setAttribute("width", String(Math.max(0, E))), g.setAttribute("height", String(Math.max(0, R))), Object.assign(g.dataset, u), be.append(g);
  };
  y.forEach((a, l) => {
    if (m[l]) {
      if (a.opens && ot(a.opens.package, a.opens.architecture) >= 0)
        for (const u of a.opens.areas ?? []) Ot(u, "afv-hit-open", { open: String(l) });
      (a.terms ?? []).forEach((u, g) => {
        F[u.term] && Ot(u.area, "afv-hit-term", { termOf: String(l), use: String(g) });
      });
    }
  }), q.append(be);
  const dt = /* @__PURE__ */ new Set(), Te = (a) => {
    const l = r.window.requestAnimationFrame(() => {
      dt.delete(l), a();
    });
    return dt.add(l), l;
  };
  me.push(() => dt.forEach((a) => r.window.cancelAnimationFrame(a)));
  let ut = 0, G = { x: 0, y: 0, scale: 1 }, $ = { width: 1, height: 1 }, ve = !0, T = M.length > 0 ? 0 : -1, J = /* @__PURE__ */ new Set(), ft = !1, Re = null;
  const ze = y.map((a) => q.querySelector(`[id="${CSS.escape(A + a.element)}"]`));
  y.forEach((a, l) => {
    const u = ze[l];
    u && (u.dataset.node = String(l), m[l] || u.classList.add("afv-hide"));
  });
  const ht = q.querySelector(".af-edges")?.children ?? null;
  if (ht && !m.every(Boolean)) {
    const a = Xn(v.edges, ht.length, y, m);
    [...ht].forEach((l, u) => {
      a[u] || l.classList.add("afv-hide");
    });
  }
  const ne = M.map((a, l) => {
    const u = y[a.node], g = p(c, "li", a.reference ? "afv-row afv-reference" : "afv-row");
    g.setAttribute("role", "treeitem"), g.tabIndex = -1, g.dataset.row = String(l), g.dataset.node = String(a.node);
    const S = qi(M, l);
    g.setAttribute("aria-level", String(a.level)), g.setAttribute("aria-posinset", String(S.position)), g.setAttribute("aria-setsize", String(S.size)), g.setAttribute("aria-selected", "false"), g.style.setProperty("--afv-level", String(a.level));
    const b = p(c, "span", "afv-row-toggle");
    b.setAttribute("aria-hidden", "true");
    const E = ia(u), R = X(p(c, "span", "", E), u.labelLanguage), j = p(c, "span", "afv-row-label afv-case-text");
    if (E && (j.title = E), j.append(p(c, "span", "afv-hidden-text", `${na(d, u, de[a.node].worst)} `)), a.reference) {
      const ae = p(c, "span", "", "↪ ");
      ae.setAttribute("aria-hidden", "true"), j.append(ae, R, p(c, "span", "afv-hidden-text", ` (${d.reference})`));
    } else j.append(R);
    return g.append(b, j, p(c, "span", "afv-row-meta af-mono", xt(u))), g;
  });
  te.append(...ne);
  const gt = (a, l, u) => {
    if (!l) {
      a.classList.add("afv-hide");
      return;
    }
    const [g, S, b, E] = l;
    a.setAttribute("x", String(g - u)), a.setAttribute("y", String(S - u)), a.setAttribute("width", String(b + 2 * u)), a.setAttribute("height", String(E + 2 * u)), a.classList.remove("afv-hide");
  }, qe = () => {
    q.setAttribute("viewBox", ea(G, $)), Je(), Vt.textContent = ce(d.zoomLevel, { percent: Math.round(G.scale * 100) });
  }, K = (a, l = !1) => {
    G = a, ve = l, s.view = G, s.fitted = ve, qe();
  }, pt = (a) => y[a].bounds;
  let he = null;
  const Pt = (a) => {
    const l = ze[a]?.querySelector(".af-shape");
    if (!l) return [];
    const u = l.classList.contains("af-choice") ? Number(ze[a]?.querySelector("text.af-meta")?.getAttribute("x") ?? "NaN") : NaN, g = ze[a], S = { away: y[a].away !== void 0, public: g?.querySelector(".af-public") != null, connector: g?.querySelector(".af-connector") != null };
    return _i(l.tagName.toLowerCase(), (b) => l.getAttribute(b), l.getAttribute("class") ?? "", G.scale, Number.isFinite(u) ? u : null, S);
  }, Bt = (a, l) => {
    for (const u of Pt(l)) {
      const g = c.createElementNS(Y, u.tag);
      for (const [b, E] of Object.entries(u.attributes)) g.setAttribute(b, E);
      const S = [u.heavy ? "afv-selection-heavy" : null, u.dashed ? "afv-selection-dashed" : null].filter(Boolean);
      g.setAttribute("class", ["afv-selection", ...S].join(" ")), a.append(g);
    }
  }, Je = () => {
    if (ct.replaceChildren(), _e.replaceChildren(), he !== null) {
      const a = he;
      Bt(ct, a), y.forEach((l, u) => {
        u !== a && l.id === y[a].id && m[u] && Bt(_e, u);
      });
    }
    Ht();
  }, Me = () => {
    const a = new Set(at(M, J));
    ne.forEach((l, u) => {
      l.hidden = !a.has(u), pe(M, u) && l.setAttribute("aria-expanded", String(!J.has(u))), l.tabIndex = u === T ? 0 : -1;
    }), Ht();
  };
  function Ht() {
    if (!ft || T < 0) {
      gt($e, null, 0);
      return;
    }
    const a = M[T].node, l = y[a].id === (he === null ? null : y[he].id) ? Pt(a) : [];
    gt($e, Ui(pt(a), l, G.scale), 0);
  }
  const jt = (a) => {
    const l = ne[a];
    if (!l || V.hidden) return;
    const u = V.getBoundingClientRect(), g = l.getBoundingClientRect();
    g.top < u.top ? V.scrollTop -= u.top - g.top + 4 : g.bottom > u.bottom && (V.scrollTop += g.bottom - u.bottom + 4);
  }, se = (a, l, u, g = "", S) => {
    a.append(p(c, "dt", "", l), X(p(c, "dd", g, u), S));
  }, Ut = (a) => {
    const l = y[a], u = p(c, "div", "afv-details-head"), g = oe(2, "afv-details-title", [kt(d, l), xt(l)].filter(Boolean).join(" ")), S = Q(c, d.close, "×", "afv-close");
    S.addEventListener("click", () => Le(!0)), u.append(g, S);
    const b = p(c, "dl", "afv-details-list");
    if (se(b, d.kind, kt(d, l)), l.identifier && se(b, d.identifier, l.identifier, "afv-case-text af-mono"), l.name && se(b, d.name, l.name, "afv-case-text", l.nameLanguage), l.statement) {
      const P = X(p(c, "dd", "afv-case-text afv-description"), l.statementLanguage);
      for (const U of _n(l.statement, l.terms)) {
        const We = typeof U == "string" ? void 0 : F[U.use.term];
        if (typeof U == "string" || !We) {
          P.append(typeof U == "string" ? U : U.text);
          continue;
        }
        const Z = p(c, "button", "afv-term", U.text);
        Z.type = "button", Z.setAttribute("aria-expanded", "false"), Z.setAttribute("aria-controls", O.id), Z.addEventListener("click", () => k === Z ? ie(!1) : mt(We, Z, Z)), Z.addEventListener("keydown", (Qt) => {
          Qt.key === "Escape" && k === Z && (Qt.stopPropagation(), ie(!0));
        }), P.append(Z);
      }
      b.append(p(c, "dt", "", d.statement), P);
    }
    l.away && se(b, d.module, l.away.module, "afv-case-text"), l.sacm && (se(b, d.sacmClass, l.sacm.class, "afv-literal"), l.sacm.declaration && se(b, d.declaration, l.sacm.declaration, "afv-literal"), se(b, d.sacmId, l.id, "afv-literal"));
    const E = [
      l.defeated === !0 && d.defeated,
      l.undeveloped && d.undeveloped,
      l.supportedByContract && d.supportedByContract,
      l.uninstantiated && d.uninstantiated,
      l.public && d.public
    ].filter(
      (P) => typeof P == "string"
    );
    E.length > 0 && se(b, d.marks, E.join(d.listSeparator));
    const R = Array.isArray(l.locationLanguages) ? l.locationLanguages : [], j = (Array.isArray(l.locations) ? l.locations : []).map((P, U) => ({ text: P, language: R[U] })).filter(({ text: P }) => typeof P == "string");
    j.length > 0 && b.append(p(c, "dt", "", d.location));
    for (const { text: P, language: U } of j) {
      const We = p(c, "dd", "afv-location-value");
      We.append(X(Li(c, P), U)), b.append(We);
    }
    const ae = [u, b], Ee = de[a];
    Ee.problems.length > 0 && ae.push(ma(c, oe, d, Ge, Ee.problems)), Ee.findings.length > 0 && ae.push(Aa(c, oe, d, Ee.findings));
    const Fe = l.opens ? ot(l.opens.package, l.opens.architecture) : -1;
    if (l.opens && Fe >= 0) {
      const P = Q(c, ce(d.openModule, { module: n[Fe].module?.identifier ?? "" }), ce(d.openModule, { module: n[Fe].module?.identifier ?? "" }), "afv-open-module"), U = l.opens.select ?? null;
      P.addEventListener("click", () => h(Fe, { select: U, focus: "tree", follow: !1 })), ae.push(P);
    }
    z.replaceChildren(...ae), z.hidden = !1;
  }, Le = (a) => {
    z.hidden || (ie(!1), z.hidden = !0, a && T >= 0 && ne[T].focus({ preventScroll: !0 }));
  };
  let k = null, xe = !1, Ke = 0;
  const le = () => {
    r.window.clearTimeout(Ke), Ke = 0;
  };
  me.push(le);
  const mt = (a, l, u, g = !1) => {
    le(), k && k !== u && k instanceof HTMLElement && k.setAttribute("aria-expanded", "false"), k = u, xe = g;
    const S = en(a), E = [X(p(c, "p", "afv-tip-term afv-reader-text", S), tn(a))];
    S !== a.value && E.push(X(p(c, "p", "afv-tip-value afv-reader-text", a.value), Nt)), E.push(hn(c, "p", a, "afv-tip-definition ", d)), O.replaceChildren(...E), O.hidden = !1, u instanceof HTMLElement && u.setAttribute("aria-expanded", "true");
    const R = l.getBoundingClientRect(), j = O.offsetWidth, ae = O.offsetHeight, Ee = r.window.innerWidth, Fe = Math.max(8, Math.min(R.left, Ee - j - 8)), P = fa(R, ae, r.window.innerHeight);
    O.style.left = `${Math.round(Fe)}px`, O.style.top = `${Math.round(P)}px`;
  }, ie = (a) => {
    if (le(), !k) return;
    const l = k;
    k = null, xe = !1, O.hidden = !0, O.replaceChildren(), l instanceof HTMLElement && (l.setAttribute("aria-expanded", "false"), a && l.focus());
  }, _t = (a) => {
    const l = Number(a.dataset.termOf), u = y[l]?.terms?.[Number(a.dataset.use)], g = u ? F[u.term] : void 0;
    return g ? { term: g, node: l } : null;
  };
  N(be, "pointerover", (a) => {
    const l = a.target.closest?.(".afv-hit-term");
    if (!l || a.pointerType === "touch") return;
    if (k === l) {
      le();
      return;
    }
    if (k && !xe) return;
    const u = _t(l);
    u && (le(), Ke = r.window.setTimeout(() => mt(u.term, l, l, !0), ra));
  });
  const zt = () => {
    if (!xe) {
      le();
      return;
    }
    le(), Ke = r.window.setTimeout(() => ie(!1), sa);
  };
  N(be, "pointerout", (a) => {
    a.target.closest?.(".afv-hit-term") && zt();
  }), N(O, "pointerenter", () => {
    xe && le();
  }), N(O, "pointerleave", zt), N(r.document, "keydown", (a) => {
    a.key !== "Escape" || !k || (a.stopPropagation(), ie(k instanceof HTMLElement && r.root.activeElement === k));
  }), N(r.document, "pointerdown", (a) => {
    if (!k) return;
    const l = a.composedPath()[0] ?? a.target;
    O.contains(l) || l === k || k instanceof HTMLElement && k.contains(l) || ie(!1);
  });
  const ge = (a, l = !1, u = !1, g = !1) => {
    if (!m[a]) return;
    s.selected = y[a].id;
    const S = un(M, J, Ce(y, a, m));
    if (S && (J = S.folded, l || (T = S.row)), ne.forEach((b, E) => b.setAttribute("aria-selected", String(E === S?.row))), Me(), S && jt(S.row), he = a, Je(), Ut(a), we.textContent = "", ee && !g) {
      const b = r.window.location, E = En(a) ?? "";
      b.hash !== E && r.window.history.replaceState(r.window.history.state, "", E || `${b.pathname}${b.search}`);
    }
    u && f.onSelect?.({ node: y[a], name: Jn(y, a), view: v }), r.window.cancelAnimationFrame(ut), ut = Te(() => {
      Ne(), K(fn(G, pt(a), $));
    });
  }, Cn = (a) => {
    if (!m[a]) return;
    const l = un(M, J, Ce(y, a, m));
    if (l) {
      const u = new Set(at(M, J));
      for (T = l.row; T > 0 && !u.has(T); ) T -= 1;
    }
    ne.forEach((u, g) => u.setAttribute("aria-selected", String(g === l?.row))), Me(), he = a, Je(), s.detailsHidden || Ut(a), Te(() => Ne());
  }, Gn = (a) => {
    T = a, Me(), ne[a].focus({ preventScroll: !0 }), jt(a), K(fn(G, pt(M[a].node), $));
  };
  N(te, "keydown", (a) => {
    if (!(T < 0))
      if (Ji(a.key)) {
        a.preventDefault();
        const l = Ki(M, J, T, a.key);
        J = l.folded, Gn(l.at);
      } else a.key === "Enter" || a.key === " " ? (a.preventDefault(), ge(M[T].node, !0, !0)) : a.key === "Escape" && (k ? ie(!1) : Le(!0));
  }), N(te, "click", (a) => {
    const l = a.target.closest?.("[role=treeitem]");
    if (!l) return;
    const u = Number(l.dataset.row);
    if (a.target.closest(".afv-row-toggle") && pe(M, u)) {
      const g = Xi(M, J, u, T);
      J = g.folded, T = g.at, Me();
      return;
    }
    T = u, l.focus({ preventScroll: !0 }), ge(M[u].node, !0, !0);
  }), N(te, "focusin", (a) => {
    ft = !0;
    const l = a.target.closest?.("[role=treeitem]");
    l && (T = Number(l.dataset.row)), Me();
  }), N(te, "focusout", () => {
    ft = !1, gt($e, null, 0);
  }), N(C, "keydown", (a) => {
    if (a.target !== C) return;
    const u = { ArrowLeft: [1, 0], ArrowRight: [-1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }[a.key];
    u ? (a.preventDefault(), K(Qe(G, u[0] * $.width * Ze, u[1] * $.height * Ze))) : a.key === "+" || a.key === "=" ? K(Ve(G, Ye, { x: $.width / 2, y: $.height / 2 })) : a.key === "-" ? K(Ve(G, 1 / Ye, { x: $.width / 2, y: $.height / 2 })) : a.key === "Escape" && (k ? ie(!1) : Le(!1));
  }), N(z, "keydown", (a) => {
    a.key === "Escape" && !k && Le(!0);
  });
  let B = null;
  N(C, "pointerdown", (a) => {
    a.button === 0 && (B = { id: a.pointerId, x: a.clientX, y: a.clientY, dragging: !1 });
  }), N(C, "pointermove", (a) => {
    if (!B || B.id !== a.pointerId) return;
    const l = a.clientX - B.x, u = a.clientY - B.y;
    !B.dragging && Math.hypot(l, u) < oa || (B.dragging || (B.dragging = !0, C.setPointerCapture?.(a.pointerId), C.classList.add("afv-dragging")), K(Qe(G, l, u)), B.x = a.clientX, B.y = a.clientY);
  });
  const qt = (a) => {
    if (!B || B.id !== a.pointerId) return;
    const l = B.dragging;
    if (B = null, C.classList.remove("afv-dragging"), l || a.type === "pointercancel") return;
    const u = a.target, g = u.closest?.(".afv-hit-open");
    if (g) {
      const R = y[Number(g.dataset.open)]?.opens, j = R ? ot(R.package, R.architecture) : -1;
      if (R && j >= 0) {
        h(j, { select: R.select ?? null, focus: "tree", follow: !1 });
        return;
      }
    }
    const S = u.closest?.(".afv-hit-term"), b = S ? _t(S) : null;
    if (S && b) {
      const R = k === S && !xe;
      ge(b.node, !1, !0), R ? ie(!1) : mt(b.term, S, S);
      return;
    }
    const E = u.closest?.("[data-node]");
    E && ge(Number(E.dataset.node), !1, !0);
  };
  N(C, "pointerup", qt), N(C, "pointercancel", qt), N(
    C,
    "wheel",
    (a) => {
      if (!(a.ctrlKey || a.metaKey) && (!f.wheelMoves || ye.scrollHeight > ye.clientHeight)) return;
      a.preventDefault();
      const u = C.getBoundingClientRect(), g = a.deltaMode === 1 ? 16 : a.deltaMode === 2 ? $.height : 1, S = ei(a, s.wheel, a.timeStamp);
      s.wheel = ti(a, S, a.timeStamp, s.wheel);
      const b = ni(a, S, g);
      K(
        b.kind === "zoom" ? Ve(G, b.factor, { x: a.clientX - u.left, y: a.clientY - u.top }) : Qe(G, b.dx, b.dy)
      );
    },
    { passive: !1 }
  );
  const Jt = () => ({ x: $.width / 2, y: $.height / 2 });
  N(Lt, "click", () => K(Ve(G, Ye, Jt()))), N(Rt, "click", () => K(Ve(G, 1 / Ye, Jt()))), N(Wt, "click", () => K(St(je, $), !0));
  for (const a of Dt)
    N(a.made, "click", () => K(Qe(G, a.dx * $.width * Ze, a.dy * $.height * Ze)));
  if (N(Ae, "click", () => {
    V.hidden = !V.hidden, s.navigatorHidden = V.hidden, Ae.setAttribute("aria-pressed", String(!V.hidden)), Te(() => Ne());
  }), V.hidden = s.navigatorHidden ?? f.outline === "none", Ae.setAttribute("aria-pressed", String(!V.hidden)), ue && D && (D.id = `${A}glossary`, ue.setAttribute("aria-controls", D.id), D.hidden = s.glossaryHidden, ue.setAttribute("aria-pressed", String(!D.hidden)), N(ue, "click", () => {
    D.hidden = !D.hidden, s.glossaryHidden = D.hidden, ue.setAttribute("aria-pressed", String(!D.hidden)), Te(() => Ne());
  })), fe && L && (L.id = `${A}legend`, fe.setAttribute("aria-controls", L.id), L.hidden = s.legendHidden, fe.setAttribute("aria-pressed", String(!L.hidden)), N(fe, "click", () => {
    L.hidden = !L.hidden, s.legendHidden = L.hidden, fe.setAttribute("aria-pressed", String(!L.hidden)), Te(() => Ne());
  })), re) {
    const a = re;
    N(a, "change", () => {
      const l = Number(a.value);
      l === i || !n[l] || h(l, { select: null, focus: "picker", follow: !1 });
    });
  }
  const At = () => rt.setAttribute("aria-pressed", String(r.theme.isDark()));
  if (N(rt, "click", () => {
    r.theme.toggle(), At();
  }), me.push(r.theme.watch(At)), At(), D) {
    const a = oe(2, "afv-glossary-title", d.glossary);
    a.id = `${A}glossary-title`, D.setAttribute("aria-labelledby", a.id);
    const l = p(c, "dl", "afv-glossary-list");
    for (const u of F) {
      const g = en(u), S = p(c, "dt", "afv-glossary-term afv-reader-text");
      S.append(X(p(c, "span", "", g), tn(u))), g !== u.value && S.append(" ", X(p(c, "span", "afv-glossary-value", `(${u.value})`), Nt)), l.append(S, hn(c, "dd", u, "", d));
    }
    D.append(a, l);
  }
  if (L) {
    const a = oe(2, "afv-legend-title", d.legend);
    a.id = `${A}legend-title`, L.setAttribute("aria-labelledby", a.id), L.tabIndex = 0, L.append(a);
    let l = null, u = "";
    for (const g of I) {
      (!l || g.group !== u) && (u = g.group, l = p(c, "ul", "afv-legend-list"), L.append(oe(3, "afv-legend-group", g.said.group), l));
      const S = p(c, "li", "afv-legend-entry");
      S.dataset.symbol = g.symbol;
      const b = p(c, "div", "afv-legend-picture"), E = Gt(c, g.drawing, `${A}legend-`);
      E && b.append(E);
      const R = p(c, "div", "afv-legend-words");
      R.append(p(c, "span", "afv-legend-name", g.said.name), p(c, "span", "afv-hidden-text", ": "), p(c, "span", "afv-legend-meaning", g.said.meaning)), S.append(b, R), l.append(S);
    }
  }
  const Kt = () => {
    if (!ee) return;
    const a = ee.read(r.window.location.hash);
    if (a === null) return;
    if (typeof a != "string") {
      we.textContent = ce(d.noSuchNode, { name: a.missing });
      return;
    }
    const l = y.findIndex((g) => g.id === a), u = l < 0 ? l : Ce(y, l, m);
    if (u >= 0 && !m[u]) {
      we.textContent = ce(d.noSuchNode, { name: r.window.location.hash.slice(1) });
      return;
    }
    if (u < 0) {
      const g = ua(n, a);
      g >= 0 && g !== i && h(g, { select: a, focus: null, follow: !1 });
      return;
    }
    ge(u);
  };
  ee && N(r.window, "hashchange", Kt);
  const Xt = () => e.classList.toggle("afv-below", f.outline === "below" || f.narrowAt !== null && e.clientWidth <= f.narrowAt), Ne = () => {
    Xt();
    const a = { width: Math.max(1, C.clientWidth), height: Math.max(1, C.clientHeight) };
    a.width === $.width && a.height === $.height || ($ = a, ve && (G = St(je, $), s.view = G), Re || qe());
  }, yt = new ResizeObserver(() => Ne());
  yt.observe(C), yt.observe(e), me.push(() => yt.disconnect()), N(r.window, "beforeprint", () => {
    Re = G;
    const [a, l, u, g] = je;
    q.setAttribute("viewBox", `${a} ${l} ${u} ${g}`);
  }), N(r.window, "afterprint", () => {
    Re && (G = Re), Re = null, qe();
  }), Xt(), $ = { width: Math.max(1, C.clientWidth), height: Math.max(1, C.clientHeight) };
  const Yt = o.keepView === !0 ? s.view : null;
  ve = Yt === null || s.fitted, G = ve ? St(je, $) : Yt, s.view = G, s.fitted = ve, qe(), o.keepView === !0 && (J = new Set(M.flatMap((a, l) => !a.reference && s.folded.has(a.node) && pe(M, l) ? [l] : []))), Me();
  const Zt = (a) => {
    const l = Pe(y, a), u = l < 0 ? l : Ce(y, l, m);
    u >= 0 && ge(u, !1, !1, !0);
  }, kn = ee ? r.window.location.hash : "";
  if (o.follow && ee && ee.read(kn) !== null) Kt();
  else if (o.select !== null) {
    const a = y.findIndex((u) => u.id === o.select), l = a < 0 ? a : Ce(y, a, m);
    l >= 0 && (o.keepView === !0 ? Cn(l) : ge(l));
  } else if (o.follow && f.selected !== null) Zt(f.selected);
  else if (!o.follow) {
    we.textContent = "";
    const a = r.window.location;
    ee && a.hash.startsWith(`#${w}.`) && r.window.history.replaceState(r.window.history.state, "", `${a.pathname}${a.search}`);
  }
  return o.focus === "picker" ? re?.focus() : o.focus === "tree" && T >= 0 && ne[T].focus({ preventScroll: !0 }), {
    teardown: () => {
      s.folded = new Set([...J].map((a) => M[a].node)), s.detailsHidden = z.hidden;
      for (const a of me.splice(0)) a();
      e.replaceChildren();
    },
    select: Zt,
    clear: () => {
      s.selected = null, r.window.cancelAnimationFrame(ut), ne.forEach((a) => a.setAttribute("aria-selected", "false")), he = null, Je(), Le(!1);
    }
  };
}
function pa(e, t, n) {
  const [i, o] = t.map((h) => Number.isFinite(h) ? h : 0), s = e.createElementNS(Y, "g");
  s.setAttribute("class", `afv-problem-mark afv-${n}`);
  const r = (h, f) => {
    const c = e.createElementNS(Y, h);
    for (const [d, w] of Object.entries(f)) c.setAttribute(d, String(w));
    s.append(c);
  };
  return n === "error" ? (r("circle", { class: "afv-mark-ground", cx: i, cy: o, r: 8 }), r("path", { class: "afv-mark-glyph", d: `M${i - 3.2} ${o - 3.2}L${i + 3.2} ${o + 3.2}M${i + 3.2} ${o - 3.2}L${i - 3.2} ${o + 3.2}` })) : (r("path", { class: "afv-mark-ground", d: `M${i} ${o - 8}L${i + 8.5} ${o + 7}L${i - 8.5} ${o + 7}Z` }), r("path", { class: "afv-mark-glyph", d: `M${i} ${o - 3}L${i} ${o + 1.5}M${i} ${o + 4.2}L${i} ${o + 4.3}` })), s;
}
function ma(e, t, n, i, o) {
  const s = p(e, "section", "afv-problems"), r = p(e, "ul", "afv-issue-list");
  for (const h of o) {
    const f = p(e, "li", `afv-problem afv-${h.severity}`), c = xi(
      {
        code: h.code,
        arguments: h.arguments,
        elements: h.elements.map((d) => ({ id: String(d.id), identifier: d.identifier ?? null, kind: d.kind ?? null }))
      },
      i
    );
    f.append(
      p(e, "span", "afv-severity", h.severity === "error" ? n.error : n.warning),
      p(e, "span", "afv-issue-text afv-reader-text", c),
      p(e, "span", "afv-issue-meta afv-literal", [h.code, h.requirement].filter(Boolean).join(" · "))
    ), r.append(f);
  }
  return s.append(t(3, "afv-section-title", n.problems), r), s;
}
function Aa(e, t, n, i) {
  const o = p(e, "section", "afv-findings"), s = p(e, "ul", "afv-issue-list");
  for (const r of i) {
    const h = p(e, "li", "afv-finding"), f = p(e, "p", "afv-finding-head", ce(n.finding, { id: r.id }));
    r.stale === !0 && f.append(" ", p(e, "span", "afv-finding-stale", `(${n.stale})`));
    const c = p(e, "ul", "afv-guidelines");
    for (const d of r.guidelines) {
      if (typeof d?.id != "string") continue;
      const w = p(e, "li", "");
      w.append(p(e, "span", "afv-literal", d.id)), typeof d.title == "string" && d.title !== "" && w.append(" ", p(e, "span", "afv-reader-text", d.title)), c.append(w);
    }
    if (h.append(f, c, p(e, "p", "afv-issue-text afv-reader-text", r.problem)), typeof r.repair == "string" && r.repair !== "") {
      const d = p(e, "dl", "afv-finding-repair");
      d.append(p(e, "dt", "", n.repair), p(e, "dd", "afv-reader-text", r.repair)), h.append(d);
    }
    s.append(h);
  }
  return o.append(t(3, "afv-section-title", n.findings), s), o;
}
const pn = "af-diagram", ya = ["src", "view", "show", "highlight", "selected", "outline", "theme", "lang"], bt = { view: "view", show: "show", highlight: "highlight", selected: "selected", outline: "outline", lang: "language", id: "elementId" }, wa = "af-diagram-1.css";
function Sa(e) {
  return typeof e == "string" && e.length < 300 && /\.woff2$/i.test(e) && !/[/\\]/.test(e) && !e.startsWith(".");
}
function ba(e, t) {
  return Array.isArray(e.fonts) ? e.fonts.filter((n) => n && ["sans", "sansJp", "mono"].includes(n.family) && (n.weight === 400 || n.weight === 600) && Sa(n.file)).map((n) => ({ ...n, url: new URL(encodeURIComponent(n.file), t).href })) : [];
}
const va = ["'Hiragino Sans'", "'Yu Gothic UI'", "'Noto Sans CJK JP'", "'Noto Sans JP'"];
function Ma(e) {
  const t = (n) => `'${n}'`;
  return {
    sans: [t(e.sans), t(e.sansJp), "system-ui", ...va, "sans-serif"].join(","),
    mono: [t(e.mono), t(e.sans), t(e.sansJp), "ui-monospace", "monospace"].join(",")
  };
}
function xa(e) {
  const t = (e ?? "").trim().toLowerCase();
  return t === "below" || t === "none" ? t : "beside";
}
function Na(e) {
  return e === "light" || e === "dark" ? e : null;
}
let vt = null;
const Mt = /* @__PURE__ */ new Map(), mn = /* @__PURE__ */ new Map();
let An = 0, et = 0;
function Ea() {
  return vt ??= fetch(new URL(wa, import.meta.url)).then((e) => {
    if (!e.ok) throw new Error(String(e.status));
    return e.text();
  }).then((e) => {
    const t = new CSSStyleSheet();
    return t.replaceSync(e), t;
  }).catch((e) => {
    throw vt = null, e;
  }), vt;
}
function Fa(e) {
  let t = Mt.get(e);
  return t || (t = fetch(e, { credentials: "same-origin" }).then((n) => n.ok ? n.text() : Promise.reject(new Error(String(n.status)))).then((n) => $n(n)), t.catch(() => Mt.delete(e)), Mt.set(e, t)), t;
}
function Ca(e, t) {
  const n = ba(t, import.meta.url), i = n.map((s) => `${s.family} ${s.weight} ${s.url}`).join(`
`);
  let o = mn.get(i);
  if (!o) {
    et += 1;
    const s = { sans: `af-diagram-${et}-sans`, sansJp: `af-diagram-${et}-sans-jp`, mono: `af-diagram-${et}-mono` }, r = n.map((h) => {
      const f = new FontFace(s[h.family], `url("${h.url}") format("woff2")`, { weight: String(h.weight), style: "normal" });
      return e.fonts.add(f), f.load().catch(() => null);
    });
    o = Promise.all(r).then(() => {
      const { sans: h, mono: f } = Ma(s), c = new CSSStyleSheet();
      return c.replaceSync(`:host{--afv-sans:${h};--afv-mono:${f}}`), c;
    }), mn.set(i, o);
  }
  return o;
}
class Ga extends HTMLElement {
  // The id too, which names the element in links (DX21).
  static observedAttributes = [...ya, "id"];
  #i;
  #e;
  #c;
  #t = null;
  /** Which load is the latest: one that ends after another began is dropped. */
  #a = 0;
  /** Set while the element writes `selected` itself, which is the reader's choice, not the page's. */
  #r = !1;
  /** The attributes the page changed since the viewer was last told, which it is once the page's script is done. */
  #o = /* @__PURE__ */ new Set();
  #s = /* @__PURE__ */ new Set();
  #n = null;
  constructor() {
    super(), this.#i = this.attachShadow({ mode: "open" }), An += 1, this.#c = `af-diagram-${An}-`, this.#e = this.ownerDocument.createElement("div"), this.#e.className = "af-viewer", this.#i.append(this.#e);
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
    t && !this.#n && (this.#n = t.matchMedia?.("(prefers-color-scheme: dark)") ?? null, this.#n?.addEventListener("change", this.#l)), this.#t || this.#f();
  }
  disconnectedCallback() {
    this.#a += 1, this.#t?.destroy(), this.#t = null, this.#n?.removeEventListener("change", this.#l), this.#n = null;
  }
  attributeChangedCallback(t, n, i) {
    n === i || !this.isConnected || (t === "src" ? this.#f() : t === "theme" ? this.#l() : t === "selected" ? this.#r || this.#d("selected") : t in bt && this.#d(t));
  }
  /**
   * The page changed `name`: the viewer is told of it with what else the page changes at once, so a view and
   * the node selected in it come together whichever is set first, and of nothing else, so what the reader
   * chose stays (#1773).
   */
  #d(t) {
    this.#o.add(t), !(this.#o.size > 1) && queueMicrotask(() => {
      const n = this.#u(), i = Object.fromEntries([...this.#o].map((o) => [bt[o], n[bt[o]]]));
      this.#o.clear(), this.#t?.update(i);
    });
  }
  #l = () => {
    for (const t of this.#s) t();
  };
  /** What the attributes choose. */
  #u() {
    return {
      // Links name the element by its id, `case` when it has none (DX21).
      elementId: this.id || "case",
      prefix: this.#c,
      language: this.getAttribute("lang"),
      view: this.getAttribute("view"),
      show: this.hasAttribute("show") ? an(this.getAttribute("show")) : null,
      highlight: an(this.getAttribute("highlight")),
      selected: this.getAttribute("selected"),
      outline: xa(this.getAttribute("outline")),
      narrowAt: 760,
      headings: !1,
      wheelMoves: !1,
      onSelect: (t) => this.#h(t)
    };
  }
  /** The reader chose a node: written to `selected`, and told to the page. */
  #h({ node: t, name: n, view: i }) {
    this.#r = !0;
    try {
      this.setAttribute("selected", n);
    } finally {
      this.#r = !1;
    }
    const o = { id: t.id, identifier: t.identifier, name: t.name ?? null, kind: t.kind, selected: n, view: i.module?.id ?? null };
    t.sacm && (o.sacm = { ...t.sacm }), this.dispatchEvent(new CustomEvent("af-select", { detail: o, bubbles: !0, composed: !0 }));
  }
  /** The page as the viewer holds it: the element's shadow root, and light and dark as its `theme` chooses. */
  #g() {
    const t = this.ownerDocument, n = {
      isDark: () => {
        const i = Na(this.getAttribute("theme"));
        return i === null ? this.#n?.matches ?? !1 : i === "dark";
      },
      toggle: () => this.setAttribute("theme", n.isDark() ? "light" : "dark"),
      watch: (i) => (this.#s.add(i), () => this.#s.delete(i))
    };
    return { window: t.defaultView ?? window, document: t, root: this.#i, theme: n };
  }
  async #f() {
    const t = ++this.#a;
    this.#t?.destroy(), this.#t = null;
    const n = () => this.getAttribute("lang") ?? (this.ownerDocument.documentElement.lang || "en"), i = this.getAttribute("src");
    if (i === null || i.trim() === "") {
      this.#e.replaceChildren();
      return;
    }
    const o = this.ownerDocument;
    try {
      const s = new URL(i, o.baseURI).href, [r, h] = await Promise.all([Ea(), Fa(s)]);
      if (t !== this.#a) return;
      if (this.#i.adoptedStyleSheets = [r], Tn(h)) {
        It(this.#e, h, n());
        return;
      }
      const f = await Ca(o, h);
      if (t !== this.#a) return;
      this.#i.adoptedStyleSheets = [r, f], this.#t = ha(this.#e, h, this.#g(), this.#u());
    } catch {
      if (t !== this.#a) return;
      It(this.#e, { refused: "load" }, n());
    }
  }
}
function ka(e = customElements) {
  return e.get(pn) ? !1 : (e.define(pn, Ga), !0);
}
ka();
export {
  ya as ATTRIBUTES,
  Ga as AfDiagram,
  pn as TAG,
  Na as chosenTheme,
  ka as define,
  ba as fontsOf,
  Sa as isFontFile,
  xa as outlinePlace,
  Ma as stacks
};