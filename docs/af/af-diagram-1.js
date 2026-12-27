const Tn = "af-diagram";
function xt(e) {
  return e.module ? `[${e.module}]${e.identifier}` : e.identifier;
}
const _ = (e) => typeof e == "object" && e !== null && !Array.isArray(e);
function Ln(e) {
  let t;
  try {
    t = JSON.parse(e);
  } catch {
    return { refused: "format" };
  }
  return !_(t) || t.format !== Tn ? { refused: "format" } : typeof t.version != "number" ? { refused: "format" } : t.version !== 1 ? { refused: "version", version: t.version } : !_(t.drawing) || !Array.isArray(t.nodes) || !Array.isArray(t.outline) ? { refused: "format" } : t;
}
function Rn(e) {
  return "refused" in e;
}
function Wn(e) {
  return _(e) && _(e.drawing) && Array.isArray(e.nodes) && Array.isArray(e.outline) && typeof e.title == "string";
}
function Vn(e) {
  const t = Array.isArray(e.modules) ? e.modules.filter(Wn) : [];
  return [{ title: e.title, titleParts: e.titleParts, module: e.module, architecture: e.architecture, drawing: e.drawing, nodes: e.nodes, outline: e.outline, edges: e.edges }, ...t];
}
function Dn(e) {
  return Array.isArray(e.legend) ? e.legend.filter((t) => _(t) && typeof t.symbol == "string" && typeof t.group == "string" && _(t.drawing)) : [];
}
function On(e) {
  return Array.isArray(e.glossary) ? e.glossary.filter((t) => _(t) && typeof t.value == "string") : [];
}
const Pn = /* @__PURE__ */ new Set(["goal", "strategy", "solution", "context", "assumption", "justification", "moduleReference", "contractReference", "choice", "neutral", "module", "contract"]);
function Bn(e) {
  if (!_(e) || typeof e.name != "string" || !_(e.value)) return null;
  const { type: t, value: n } = e.value;
  return t === "text" && typeof n == "string" ? { name: e.name, value: { type: t, value: n } } : t === "count" && typeof n == "number" && Number.isFinite(n) ? { name: e.name, value: { type: t, value: n } } : null;
}
function jn(e) {
  return !_(e) || typeof e.id != "string" ? null : {
    id: e.id,
    ...typeof e.identifier == "string" ? { identifier: e.identifier } : {},
    ...typeof e.kind == "string" && Pn.has(e.kind) ? { kind: e.kind } : {}
  };
}
function Hn(e) {
  return Array.isArray(e.problems) ? e.problems.map((t) => !_(t) || typeof t.code != "string" || t.severity !== "error" && t.severity !== "warning" || !Array.isArray(t.arguments) || !Array.isArray(t.elements) ? null : {
    code: t.code,
    severity: t.severity,
    ...typeof t.requirement == "string" ? { requirement: t.requirement } : {},
    arguments: t.arguments.map(Bn).filter((n) => n !== null),
    elements: t.elements.map(jn).filter((n) => n !== null)
  }) : [];
}
function Un(e) {
  return Array.isArray(e.findings) ? e.findings.map(
    (t) => _(t) && typeof t.id == "string" && typeof t.problem == "string" && Array.isArray(t.guidelines) ? t : null
  ) : [];
}
function _n(e, t, n) {
  const i = (s, h) => Array.isArray(s) ? s.map((f) => Number.isInteger(f) ? h[f] : null).filter((f) => f != null) : [], o = { problems: i(e.problems, t), findings: i(e.findings, n) }, r = o.problems.some((s) => s.severity === "error") ? "error" : o.problems.length > 0 || o.findings.length > 0 ? "warning" : null;
  return { ...o, worst: r };
}
function nn(e) {
  return e.name?.trim() || e.value;
}
function an(e) {
  return e.name?.trim() ? e.nameLanguage : Nt;
}
const Nt = "";
function X(e, t) {
  return t === null ? e.setAttribute("lang", qn) : typeof t == "string" && e.setAttribute("lang", t.replace(/_/g, "-")), e;
}
const qn = "en";
function on({ title: e, titleParts: t }) {
  return Array.isArray(t) && t.every((i) => _(i) && typeof i.text == "string") && t.map((i) => i.text).join("") === e ? t : [{ text: typeof e == "string" ? e : "" }];
}
function zn(e, t = []) {
  const n = t.filter((r) => Number.isInteger(r.start) && Number.isInteger(r.end) && r.start >= 0 && r.end > r.start && r.end <= e.length).sort((r, s) => r.start - s.start), i = [];
  let o = 0;
  for (const r of n)
    r.start < o || (r.start > o && i.push(e.slice(o, r.start)), i.push({ use: r, text: e.slice(r.start, r.end) }), o = r.end);
  return o < e.length && i.push(e.slice(o)), i;
}
function Jn(e) {
  const t = /* @__PURE__ */ new Set(), n = [];
  for (const i of e)
    for (const o of i.nodes)
      t.has(o.id) || (t.add(o.id), n.push(o));
  return n;
}
function Et(e, t) {
  if (t === "") return -1;
  const n = e.map((o, r) => ({ node: o, index: r })).filter(({ node: o, index: r }) => o.identifier.trim() === t && e.findIndex((s) => s.id === o.id) === r);
  if (n.length === 1) return n[0].index;
  const i = n.filter(({ node: o }) => !o.away);
  return i.length === 1 ? i[0].index : -1;
}
function Kn(e, t) {
  const n = t[0]?.nodes ?? [], i = t.length > 1 ? Jn(t) : n, o = (s) => {
    const h = s.startsWith("#") ? s.slice(1) : s, f = `${e}.`;
    if (!h.startsWith(f)) return null;
    let c;
    try {
      c = decodeURIComponent(h.slice(f.length));
    } catch {
      return { missing: h.slice(f.length) };
    }
    const u = Et(i, c);
    if (u >= 0) return i[u].id;
    const w = Et(n, c);
    return w >= 0 ? n[w].id : i.find((A) => A.id === c)?.id ?? { missing: c };
  };
  return { read: o, write: (s) => {
    const h = i.find((f) => f.id === s);
    if (!h) return null;
    for (const f of [h.identifier.trim(), s]) {
      if (f === "") continue;
      const c = `#${e}.${encodeURIComponent(f)}`;
      if (o(c) === s) return c;
    }
    return null;
  } };
}
function Pe(e, t) {
  const n = t.trim();
  if (n === "") return -1;
  const i = Et(e, n);
  if (i >= 0) return i;
  const o = e.findIndex((r) => r.module !== void 0 && xt(r) === n);
  return o >= 0 ? o : e.findIndex((r) => r.id === n);
}
function Xn(e, t) {
  const n = e[t], i = n.identifier.trim();
  return i !== "" && e[Pe(e, i)]?.id === n.id ? i : n.id;
}
function rn(e) {
  return (e ?? "").split(/[\s,]+/).filter(Boolean);
}
function nt(e, t) {
  const n = e[t]?.id;
  return e.flatMap((i, o) => i.id === n ? [o] : []);
}
function Fe(e, t, n) {
  return nt(e, t).find((i) => n[i]) ?? t;
}
function Yn(e, t) {
  if (t === null) return e.map(() => !0);
  const n = e.map(() => !1);
  for (const r of t) {
    const s = Pe(e, r);
    if (!(s < 0))
      for (const h of nt(e, s)) n[h] = !0;
  }
  const i = new Set(e.filter((r, s) => n[s] && r.copyUnder === void 0).map((r) => r.id)), o = e.map((r, s) => n[s] && (r.copyUnder === void 0 || i.has(r.copyUnder)));
  return e.forEach((r, s) => {
    if (!n[s] || r.copyUnder === void 0) return;
    const h = nt(e, s);
    h.some((f) => o[f]) || (o[h[0]] = !0);
  }), o;
}
function Zn(e, t, n, i) {
  if (!Array.isArray(e) || e.length !== t) return Array.from({ length: t }, () => !0);
  const o = /* @__PURE__ */ new Map(), r = /* @__PURE__ */ new Map();
  n.forEach((c, u) => {
    c.copyUnder === void 0 ? o.set(c.id, i[u]) : r.set(c.id, (r.get(c.id) ?? /* @__PURE__ */ new Map()).set(c.copyUnder, i[u]));
  });
  const s = (c, u) => r.get(c)?.get(u) ?? o.get(c), h = e.map((c) => !c.toRelationship && o.get(c.from) === !0 && s(c.to, c.from) === !0), f = /* @__PURE__ */ new Map();
  e.forEach((c, u) => {
    f.has(c.relationship) || f.set(c.relationship, u);
  });
  for (let c = !0; c; )
    c = !1, e.forEach((u, w) => {
      if (h[w] || !u.toRelationship) return;
      const A = f.get(u.to);
      o.get(u.from) === !0 && A !== void 0 && h[A] && (h[w] = !0, c = !0);
    });
  return h;
}
function Qn(e, t, n = []) {
  if (t.every(Boolean)) return [...e];
  const i = [], o = [];
  for (const r of e) {
    const s = r.node < n.length ? Fe(n, r.node, t) : r.node;
    if (t[s]) {
      for (; o.length > 0 && o[o.length - 1] >= r.level; ) o.pop();
      i.push({ ...r, node: s, level: o.length + 1 }), o.push(r.level);
    }
  }
  return i;
}
const ei = 40, ti = 200;
function ni(e, t, n) {
  return t && n - t.at >= 0 && n - t.at < ti ? t.device : e.deltaMode !== 0 || e.deltaX === 0 && Math.abs(e.deltaY) >= ei ? "mouse" : "touchpad";
}
function ii(e, t, n, i) {
  return e.ctrlKey || e.metaKey || e.shiftKey || e.deltaY === 0 ? i : { device: t, at: n };
}
function ai(e, t, n) {
  if (e.ctrlKey || e.metaKey || t === "mouse" && !e.shiftKey && e.deltaY !== 0) {
    const r = Math.max(-50, Math.min(50, e.deltaY * n));
    return { kind: "zoom", factor: Math.exp(-r * 0.01) };
  }
  let i = e.deltaX * n, o = e.deltaY * n;
  return e.shiftKey && i === 0 && ([i, o] = [o, 0]), { kind: "pan", dx: -i, dy: -o };
}
function oi(e) {
  return e.join(", ");
}
const sn = 160, ri = 120, ln = typeof Intl.Segmenter == "function" ? new Intl.Segmenter(void 0, { granularity: "sentence" }) : null, cn = typeof Intl.Segmenter == "function" ? new Intl.Segmenter(void 0, { granularity: "grapheme" }) : null;
function si(e) {
  return e.split(/\r\n|[\r\n\u2028\u2029\u0085]/).find((t) => t.trim() !== "")?.trim() ?? "";
}
const li = /(?:(?:^|[\s(])(?:[Ee]\.[Gg]|[Ii]\.[Ee]|[Cc]f|[Vv]iz|[Vv]s|Mr|Mrs|Ms|Dr|Rev)|^(?:[0-9]+|[A-Za-z]))\.$/;
function ci(e) {
  const t = si(e);
  if (ln === null) return t;
  let n = "";
  for (const { segment: i } of ln.segment(t))
    if (n += i, !li.test(n.trimEnd())) break;
  return n.trim();
}
function di(e) {
  return cn === null ? [...e] : Array.from(cn.segment(e), (t) => t.segment);
}
function ui(e) {
  const t = ci(e), n = di(t);
  if (n.length <= sn) return t;
  const i = n.slice(0, sn - 1);
  let o = -1;
  for (let r = i.length - 1; r >= ri; r -= 1)
    if (/^\s$/u.test(i[r])) {
      o = r;
      break;
    }
  return `${(o >= 0 ? i.slice(0, o) : i).join("").trimEnd()}…`;
}
const fi = 57344, it = 57345, hi = 57355, [Sn, gi, mi, bn] = [fi, it, it + 9, hi].map((e) => String.fromCharCode(e)), pi = new RegExp(`${Sn}([${gi}-${mi}]+)${bn}`);
function vn(e) {
  return Sn + String(e).replace(/\d/g, (t) => String.fromCharCode(it + Number(t))) + bn;
}
function Ai(e) {
  return e.split(pi).map((t, n) => n % 2 === 0 ? t : Number([...t].map((i) => i.charCodeAt(0) - it).join("")));
}
function Mn(e, t) {
  return Ai(e).map((n) => typeof n == "string" ? n : t[n]?.text ?? vn(n)).join("");
}
const yi = {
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
  "AF-GSN-016-file": "{a} is an away element citing an element that the interface of {module}, in {file}, does not publish.",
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
  "check-claim-requirement-phrasing": "{a} uses “shall”, “must”, “is required to” or “needs to”, so may state a requirement, not what holds: a candidate for CL.1.",
  "check-challenge-requirement-phrasing": "{a} uses “shall”, “must”, “is required to” or “needs to”, so may state a requirement, not what could fail: a candidate for CL.1.",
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
}, wi = {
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
  "AF-GSN-016-file": "{a} は、{file} の {module} のインターフェースが公開していない要素を引用する外部要素です。",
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
  "check-claim-requirement-phrasing": "{a} は“shall”・“must”・“is required to”・“needs to” のいずれかを使っており、成り立つことではなく要求を述べている可能性があります（CL.1 の候補）。",
  "check-challenge-requirement-phrasing": "{a} は“shall”・“must”・“is required to”・“needs to” のいずれかを使っており、起こりうる不成立ではなく要求を述べている可能性があります（CL.1 の候補）。",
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
}, Si = {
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
}, Ct = { en: ", ", ja: "、" }, bi = { en: "with no name", ja: "（名前なし）" }, vi = {
  en: { identifier: "ID", name: "name", statement: "description" },
  ja: { identifier: "ID", name: "名前", statement: "説明" }
}, Mi = {
  en: { identifier: "identifier", version: "version", intent: "intent", applicability: "applicability", consequences: "consequences" },
  ja: { identifier: "識別子", version: "バージョン", intent: "意図", applicability: "適用可能性", consequences: "結果" }
};
function xi(e, t) {
  return e.split(" ").filter(Boolean).map((n) => vi[t][n] ?? n).join(Ct[t]);
}
const Ni = /* @__PURE__ */ new Set(["error", "message", "reason", "detail", "label"]);
function Ye(e, t) {
  return e.identifier === null ? e.id : e.kind ? `${Ft[t][e.kind]} ${e.identifier}` : e.identifier;
}
function Ei(e, t) {
  const { text: n, quoted: i } = Fi(e, t);
  return Mn(n, i);
}
function Fi(e, t) {
  const n = t === "ja" ? wi : yi, [i, o, r] = e.elements, s = [], h = (A) => e.arguments.find((M) => M.name === A)?.value.value, f = (A) => {
    const M = e.arguments.find((p) => p.name === A), y = String(M?.value.value ?? "");
    return M?.language === void 0 || y === "" ? y : (s.push({ text: y, language: M.language }), vn(s.length - 1));
  }, c = h("end"), u = Ci(e, c !== void 0), w = n[u];
  if (w !== void 0) {
    const A = {
      a: i ? Ye(i, t) : "",
      b: o ? Ye(o, t) : "",
      // The lower end of a line part of its own confidence argument (AF-GSN-035).
      c: r ? Ye(r, t) : "",
      kindA: Ft[t][i?.kind ?? "neutral"],
      kindB: Ft[t][o?.kind ?? "neutral"],
      all: e.elements.map((y) => Ye(y, t)).join(Ct[t]),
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
      problem: ui(String(h("problem") ?? "")),
      // The agent that filed it, if one did (FI5).
      // One with no name, which the core stamps blank (#965), as one.
      client: String(h("client") ?? "").trim() === "" ? bi[t] : String(h("client")),
      // An away element's own texts that differ (AF-GSN-015).
      differs: xi(String(h("differs") ?? ""), t),
      // The module that does not publish what an away element cites (AF-GSN-016).
      module: String(h("module") ?? ""),
      // The linked file that module is in (SF4), as Element Properties names it.
      file: String(h("file") ?? ""),
      // The contract module whose top away goal cites a supported goal (AF-GSN-026).
      contract: String(h("contract") ?? ""),
      // A pattern's token, and the tokens a concrete node uses (AF-GSN-027 to 029).
      token: String(h("token") ?? ""),
      // The branch a location of a piece of evidence is on (EV.8, #998).
      branch: String(h("branch") ?? ""),
      tokens: String(h("tokens") ?? "").split(" {").map((y, p) => p === 0 ? y : `{${y}`).join(Ct[t]),
      // What the pattern lacks (AF-GSN-031, AF-GSN-032).
      topic: Mi[t][String(h("topic") ?? "")] ?? String(h("topic") ?? "")
    }, M = w.replace(/\{(\w+)\}/g, (y, p) => A[p] ?? `{${p}}`);
    return e.code.startsWith("SACM-") && e.code !== "SACM-SEC-004" ? { text: dn(Mn(M, s), e), quoted: [] } : { text: M, quoted: s };
  }
  return { text: dn(Si[t], e), quoted: [] };
}
function Ci(e, t) {
  const n = e.elements.length > 1;
  return (e.code === "AF-GSN-001" || e.code === "AF-GSN-025") && !n ? `${e.code}-self` : e.code === "AF-GSN-016" && e.arguments.some((i) => i.name === "file") ? "AF-GSN-016-file" : e.code === "AF-GSN-007" && n ? "AF-GSN-007-many" : e.code === "AF-GSN-027" && n ? "AF-GSN-027-many" : e.code === "AF-GSN-033" && e.arguments.some((i) => i.name === "tokens" && String(i.value.value).includes(" {")) ? "AF-GSN-033-many" : e.code === "AF-GSN-030" ? e.elements.length === 0 ? "AF-GSN-030-none" : n ? "AF-GSN-030-many" : e.code : e.code === "AF-GSN-034" && e.arguments.some((i) => i.name === "line") ? n ? "AF-GSN-034-line" : "AF-GSN-034-challenge" : e.code === "AF-VIEW-009" && t ? "AF-VIEW-009-end" : (e.code === "AF-REG-003" || e.code === "AF-REG-005") && !e.arguments.some((i) => i.name === "name") ? `${e.code}-id` : e.code === "check-evidence-state-fixed" && e.arguments.some((i) => i.name === "branch") ? "check-evidence-state-fixed-branch" : (e.code === "AF-REVIEW-101" || e.code === "AF-REVIEW-102") && e.arguments.some((i) => i.name === "client") ? `${e.code}-agent` : e.code;
}
function dn(e, t) {
  const n = t.arguments.filter((i) => !Ni.has(i.name)).filter((i) => i.value.type === "count" || i.value.value.length <= 80).map((i) => `${i.name}: ${String(i.value.value)}`);
  return n.length > 0 ? `${e} (${oi(n)})` : e;
}
const Gi = "http://www.w3.org/2000/svg", Ii = "http://www.w3.org/XML/1998/namespace", ki = /* @__PURE__ */ new Set(["svg", "g", "title", "desc", "rect", "circle", "ellipse", "line", "polyline", "polygon", "path", "text", "tspan"]);
function $i(e) {
  const t = e.toLowerCase();
  return t.startsWith("on") || t === "style" || t === "href" || t === "xmlns" ? !1 : t.includes(":") ? t === "xml:lang" || t === "xml:space" : /^[a-z][a-z0-9-]*$/.test(t);
}
function Ti(e) {
  return ki.has(e);
}
const Li = /* @__PURE__ */ new Set(["aria-labelledby", "aria-describedby"]);
function Gt(e, t, n) {
  if (!Ti(t.name)) return null;
  const i = e.createElementNS(Gi, t.name);
  for (const [o, r] of Object.entries(t.attributes))
    $i(o) && (o === "id" ? i.setAttribute("id", n + r) : Li.has(o) ? i.setAttribute(o, r.split(/\s+/).filter(Boolean).map((s) => n + s).join(" ")) : o.startsWith("xml:") ? i.setAttributeNS(Ii, o, r) : i.setAttribute(o, r));
  for (const o of t.children)
    if (typeof o == "string") i.append(e.createTextNode(o));
    else {
      const r = Gt(e, o, n);
      r && i.append(r);
    }
  return i;
}
const Ri = /* @__PURE__ */ new Set(["https:", "http:", "mailto:"]);
function Wi(e) {
  if (e === "" || /[\u0000-\u0020\u007f-\u009f\u00a0\u1680\u2000-\u200f\u2028-\u202f\u205f-\u206f\u3000\ufeff\\]/.test(e)) return null;
  let t;
  try {
    t = new URL(e);
  } catch {
    return null;
  }
  return !Ri.has(t.protocol) || !e.startsWith(t.protocol) ? null : t.protocol === "mailto:" ? t.pathname !== "" ? t.href : null : !e.startsWith(`${t.protocol}//`) || t.hostname === "" || t.username !== "" || t.password !== "" ? null : t.href;
}
function Vi(e, t) {
  const n = Wi(t);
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
function Di(e) {
  const { PUBLIC_INSET: t, SYMBOL_WIDTH: n, SYMBOL_HEIGHT: i, TAB_WIDTH: o, TAB_HEIGHT: r } = $t, s = e > 0 ? Math.max(t, e * (1 - Math.SQRT1_2) + 1) : t, h = { left: s + n, right: s, top: s + r, bottom: s + r + i }, f = { left: s + n, right: s + n - o, top: s, bottom: s + r };
  let c = 1 / 0;
  for (const u of [h, f])
    for (const w of [u.left, u.right])
      for (const A of [u.top, u.bottom])
        c = Math.min(c, w < e && A < e ? e - Math.hypot(e - w, e - A) : Math.min(w, A));
  return c;
}
function Oi(e) {
  const { PADDING: t, CONTEXT_RADIUS: n, COMPARTMENT_PAD: i, BAND_PAD: o } = $t, r = n - Math.hypot(n - (t + n / 2), n - t);
  let s = e.rounded ? Math.min(t, r) : t;
  return e.away && (s = Math.min(s, i)), e.public && (s = Math.min(s, Di(e.rounded ? n : 0))), e.connector && (s = Math.min(s, o)), s;
}
const Pi = 1;
function Bi(e, t, n) {
  return e + Pi <= n * t + 1e-9;
}
function un(e, t) {
  const n = e.length;
  let i = 0;
  for (let s = 0; s < n; s += 1) {
    const h = e[s], f = e[(s + 1) % n];
    i += h.x * f.y - f.x * h.y;
  }
  const o = i >= 0 ? 1 : -1, r = e.map((s, h) => {
    const f = e[(h + 1) % n], c = Math.hypot(f.x - s.x, f.y - s.y) || 1, u = { x: (f.y - s.y) / c * o, y: -(f.x - s.x) / c * o };
    return { a: { x: s.x + u.x * t, y: s.y + u.y * t }, b: { x: f.x + u.x * t, y: f.y + u.y * t } };
  });
  return r.map((s, h) => {
    const f = r[(h + n - 1) % n], c = { x: f.b.x - f.a.x, y: f.b.y - f.a.y }, u = { x: s.b.x - s.a.x, y: s.b.y - s.a.y }, w = c.x * u.y - c.y * u.x;
    if (Math.abs(w) < 1e-9) return s.a;
    const A = ((s.a.x - f.a.x) * u.y - (s.a.y - f.a.y) * u.x) / w;
    return { x: f.a.x + c.x * A, y: f.a.y + c.y * A };
  });
}
function ji(e) {
  return (Math.max(1, e) / 2 + 1 + 0.5) / e;
}
const De = { width: 1, gap: 1, label: 2 }, fn = 8, x = (e) => String(Math.round(e * 1e3) / 1e3), xn = (e) => e.trim().split(/\s+/).map((t) => t.split(",").map(Number)).map(([t, n]) => ({ x: t, y: n })), wt = (e) => e.map((t) => `${x(t.x)},${x(t.y)}`).join(" ");
function Hi(e) {
  const t = (e.match(/-?\d+(?:\.\d+)?(?:e-?\d+)?/gi) ?? []).map(Number), n = [];
  for (let i = 0; i + 1 < t.length; i += 2) n.push({ x: t[i], y: t[i + 1] });
  return n;
}
function Ui(e, t) {
  const n = e.findIndex((r) => r.x > t);
  if (n < 0) return null;
  const i = e.length, o = [];
  for (let r = 0; r < i; r += 1) {
    const s = e[(n + r) % i], h = e[(n + r + 1) % i], [f, c] = [s.x <= t, h.x <= t];
    if (f && o.push(s), f !== c) {
      const u = (t - s.x) / (h.x - s.x);
      o.push({ x: t, y: s.y + (h.y - s.y) * u });
    }
  }
  return o;
}
function Oe(e, t, n, i) {
  return e * n > fn && t * n > fn && Bi(Math.max(1, n) / 2 + 1 + 1, n, i);
}
const _i = { away: !1, public: !1, connector: !1 };
function qi(e, t, n) {
  let [i, o, r, s] = [e[0], e[1], e[0] + e[2], e[1] + e[3]], h = Math.max(1, n) / 2;
  for (const c of t)
    if (c.ring) {
      for (const u of c.tag === "polygon" ? xn(c.attributes.points) : Hi(c.attributes.d))
        i = Math.min(i, u.x), o = Math.min(o, u.y), r = Math.max(r, u.x), s = Math.max(s, u.y);
      h = Math.max(h, De.width / 2);
    }
  const f = (h + 3 + 1) / n;
  return [i - f, o - f, r - i + 2 * f, s - o + 2 * f];
}
function zi(e, t, n, i, o = null, r = _i) {
  if (e !== "rect" && e !== "ellipse" && e !== "polygon" && e !== "path") return [];
  const s = e === "rect" && t("rx") !== null && Number(t("rx")) > 0 || e === "path" && ((t("d") ?? "").match(/A/gi) ?? []).length === 2, h = r.public && (e === "rect" || s), f = e === "polygon" && n.split(/\s+/).includes("af-choice") ? $t.PADDING : Oi({ ...r, public: h, rounded: s }), c = (p) => Number(t(p) ?? "NaN"), u = e === "rect" ? ["x", "y", "width", "height", "rx", "ry"] : e === "ellipse" ? ["cx", "cy", "rx", "ry"] : e === "polygon" ? ["points"] : ["d"], w = { tag: e, attributes: {} };
  for (const p of u) {
    const v = t(p);
    v !== null && (w.attributes[p] = v);
  }
  const A = n.split(/\s+/), M = ji(i);
  if (e === "polygon") {
    const p = xn(t("points") ?? "");
    if (p.length < 3 || p.some(($) => !Number.isFinite($.x) || !Number.isFinite($.y))) return [w];
    if (A.includes("af-choice")) {
      const $ = (Math.max(1, i) / 2 + De.gap + De.width / 2) / i, V = un(p, $), j = o === null ? null : Ui(V, o - (De.label + De.width / 2) / i);
      return j === null ? [w, { tag: "polygon", attributes: { points: wt(V) }, ring: !0 }] : j.length < 2 ? [w] : [w, { tag: "path", attributes: { d: `M${wt(j).replaceAll(" ", "L")}` }, ring: !0 }];
    }
    const v = p.map(($) => $.x), F = p.map(($) => $.y);
    return Oe(Math.max(...v) - Math.min(...v), Math.max(...F) - Math.min(...F), i, f) ? [w, { tag: "polygon", attributes: { points: wt(un(p, -M)) } }] : [{ ...w, heavy: !0 }];
  }
  if (e === "rect") {
    const [p, v, F, $] = ["x", "y", "width", "height"].map(c), V = A.includes("af-neutral");
    if (![p, v, F, $].every(Number.isFinite)) return [];
    if (!Oe(F, $, i, f)) return [{ ...w, heavy: !0, ...V ? { dashed: !0 } : {} }];
    const j = { tag: "rect", attributes: { x: x(p + M), y: x(v + M), width: x(F - 2 * M), height: x($ - 2 * M) } }, de = c("rx");
    if (Number.isFinite(de)) {
      const Ce = c("ry");
      j.attributes.rx = x(Math.max(0, de - M)), j.attributes.ry = x(Math.max(0, (Number.isFinite(Ce) ? Ce : de) - M));
    }
    return V ? [{ ...j, dashed: !0 }] : [w, j];
  }
  if (e === "ellipse") {
    const [p, v, F, $] = ["cx", "cy", "rx", "ry"].map(c);
    return [p, v, F, $].every(Number.isFinite) ? Oe(2 * F, 2 * $, i, f) ? [w, { tag: "ellipse", attributes: { cx: x(p), cy: x(v), rx: x(F - M), ry: x($ - M) } }] : [{ ...w, heavy: !0 }] : [];
  }
  const y = Ji(t("d") ?? "", M, i, f);
  return y ? [w, { tag: "path", attributes: { d: y } }] : [{ ...w, heavy: !0 }];
}
function Ji(e, t, n, i) {
  const o = (e.match(/-?\d+(?:\.\d+)?(?:e-?\d+)?/gi) ?? []).map(Number), r = (e.match(/A/gi) ?? []).length;
  if (r === 2 && o.length === 22) {
    const [s, h, f, c, u] = [o[0], o[2], o[8], o[16], o[19]];
    if (!Oe(c - s, u - f, n, i)) return null;
    const [w, A, M, y] = [s + t, f + t, c - t, u - t], p = Math.max(0, h - t);
    return `M${x(w)},${x(A + p)}A${x(p)},${x(p)} 0 0 1 ${x(w + p)},${x(A)}L${x(M - p)},${x(A)}A${x(p)},${x(p)} 0 0 1 ${x(M)},${x(A + p)}L${x(M)},${x(y)}L${x(w)},${x(y)}Z`;
  }
  if (r === 1 && o.length === 13) {
    const [s, h, f, c, u] = [o[0], o[1], o[3], o[7], o[10]];
    if (!Oe(c - s, u - (h - f), n, i)) return null;
    const [w, A, M] = [s + t, c - t, u - t], y = Math.max(0, f - t);
    return `M${x(w)},${x(h)}A${x((A - w) / 2)},${x(y)} 0 0 1 ${x(A)},${x(h)}L${x(A)},${x(M)}L${x(w)},${x(M)}Z`;
  }
  return null;
}
function me(e, t) {
  return !e[t].reference && t + 1 < e.length && e[t + 1].level > e[t].level;
}
function at(e, t) {
  for (let n = t - 1; n >= 0; n--) if (e[n].level < e[t].level) return n;
  return null;
}
function ot(e, t) {
  const n = [];
  let i = 1 / 0;
  return e.forEach((o, r) => {
    o.level > i || (i = 1 / 0, n.push(r), t.has(r) && me(e, r) && (i = o.level));
  }), n;
}
function Nn(e, t, n) {
  let i = null;
  for (let o = at(e, n); o !== null; o = at(e, o))
    t.has(o) && (i ??= new Set(t), i.delete(o));
  return i ?? t;
}
function Ki(e, t) {
  const n = at(e, t), i = e[t].level;
  let o = 0, r = 0;
  for (let s = n === null ? 0 : n + 1; s < e.length && !(n !== null && e[s].level <= e[n].level); s++)
    e[s].level === i && (r += 1, s <= t && (o += 1));
  return { position: o, size: r };
}
function Xi(e) {
  return ["ArrowDown", "ArrowUp", "ArrowRight", "ArrowLeft", "Home", "End"].includes(e);
}
function Yi(e, t, n, i) {
  const o = Nn(e, t, n), r = ot(e, o), s = r.indexOf(n);
  switch (i) {
    case "ArrowDown":
      return { at: r[Math.min(s + 1, r.length - 1)] ?? n, folded: o };
    case "ArrowUp":
      return { at: r[Math.max(s - 1, 0)] ?? n, folded: o };
    case "Home":
      return { at: r[0] ?? n, folded: o };
    case "End":
      return { at: r[r.length - 1] ?? n, folded: o };
    case "ArrowRight": {
      if (!me(e, n)) return { at: n, folded: o };
      if (o.has(n)) {
        const h = new Set(o);
        return h.delete(n), { at: n, folded: h };
      }
      return { at: n + 1, folded: o };
    }
    case "ArrowLeft":
      return me(e, n) && !o.has(n) ? { at: n, folded: new Set(o).add(n) } : { at: at(e, n) ?? n, folded: o };
  }
}
function hn(e, t, n) {
  const i = e.findIndex((o) => o.node === n && !o.reference);
  return i < 0 ? null : { row: i, folded: Nn(e, t, i) };
}
function Zi(e, t, n, i) {
  if (!me(e, n)) return { at: i, folded: t };
  const o = new Set(t);
  return o.has(n) ? o.delete(n) : o.add(n), { at: i >= 0 && !ot(e, o).includes(i) ? n : i, folded: o };
}
const Qi = 0.05, ea = 4, Ze = 1.25, Qe = 0.2;
function St(e, t, n = 16) {
  const [i, o, r, s] = e, h = { width: Math.max(1, t.width - 2 * n), height: Math.max(1, t.height - 2 * n) }, f = Math.min(h.width / Math.max(1, r), h.height / Math.max(1, s), 1);
  return {
    x: i + r / 2 - t.width / 2 / f,
    y: o + s / 2 - t.height / 2 / f,
    scale: f
  };
}
function Ve(e, t, n) {
  const i = Math.min(ea, Math.max(Math.min(Qi, e.scale), e.scale * t)), o = e.x + n.x / e.scale, r = e.y + n.y / e.scale;
  return { x: o - n.x / i, y: r - n.y / i, scale: i };
}
function et(e, t, n) {
  return { ...e, x: e.x - t / e.scale, y: e.y - n / e.scale };
}
function gn(e, t, n, i = 24) {
  const [o, r, s, h] = t, f = i / e.scale, c = n.width / e.scale, u = n.height / e.scale, w = (A, M, y, p) => M + 2 * f > p ? A + M / 2 - p / 2 : A - f < y ? A - f : A + M + f > y + p ? A + M + f - p : y;
  return { ...e, x: w(o, s, e.x, c), y: w(r, h, e.y, u) };
}
const ta = (e) => Math.round(e * 100) / 100;
function na(e, t) {
  return [e.x, e.y, t.width / e.scale, t.height / e.scale].map(ta).join(" ");
}
const ia = {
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
}, En = {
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
function Fn(e) {
  return Tt(e) === "ja" ? En : ia;
}
function Tt(e) {
  return e.toLowerCase().split("-")[0] === "ja" ? "ja" : "en";
}
function ce(e, t) {
  return e.replace(/\{(\w+)\}/g, (n, i) => i in t ? String(t[i]) : n);
}
function It(e, t) {
  const n = e[t.kind] ?? e.neutral;
  return t.away ? ce(e.away, { kind: e === En ? n : n.toLowerCase() }) : n;
}
function aa(e, t, n = null) {
  const i = [
    t.defeated ? e.defeated : null,
    t.undeveloped ? e.undeveloped : null,
    t.supportedByContract ? e.supportedByContract : null,
    t.uninstantiated ? e.uninstantiated : null,
    n === "error" ? e.error : n === "warning" ? e.warning : null
  ].filter(Boolean), o = It(e, t);
  return i.length > 0 ? `${o} (${i.join(e.listSeparator)})` : o;
}
function oa(e) {
  if (e.label !== void 0) return e.label;
  const n = (e.name && e.name.trim() !== "" && e.name.trim() !== e.identifier.trim() ? e.name : null) || e.statement || "";
  return n.trim() === e.identifier.trim() ? "" : n;
}
function ra(e, t, n) {
  const i = (f) => f.charAt(0).toUpperCase() + f.slice(1), o = e, r = o[`legend${i(t)}`], s = o[`legend${i(t)}Meaning`], h = o[`legendGroup${i(n)}`];
  return r && s && h ? { name: r, meaning: s, group: h } : null;
}
const Y = "http://www.w3.org/2000/svg", sa = 4, la = 300, ca = 300;
function m(e, t, n, i) {
  const o = e.createElement(t);
  return n && (o.className = n), i !== void 0 && (o.textContent = i), o;
}
function ee(e, t, n, i) {
  const o = m(e, "button", `afv-button ${i}`, n);
  return o.type = "button", o.setAttribute("aria-label", t), o.title = t, o;
}
function mn(e, t, n, i, o) {
  return n.definition ? X(m(e, t, `${i}afv-reader-text`, n.definition), n.definitionLanguage) : m(e, t, `${i}afv-tip-none`, o.noDefinition);
}
function kt(e, t, n) {
  const i = Fn(n);
  e.lang = Tt(n);
  const o = t.refused === "version" ? ce(i.refusedVersion, { version: t.version }) : t.refused === "load" ? i.refusedLoad : i.refusedFormat;
  e.replaceChildren(m(e.ownerDocument, "p", "afv-refused", o));
}
function da(e, t) {
  const n = t.documentElement, i = e.matchMedia?.("(prefers-color-scheme: dark)"), o = /* @__PURE__ */ new Set(), r = () => n.dataset.theme ? n.dataset.theme === "dark" : i?.matches ?? !1;
  return {
    isDark: r,
    toggle: () => {
      n.dataset.theme = r() ? "light" : "dark";
      for (const s of o) s();
    },
    watch: (s) => (o.add(s), i?.addEventListener("change", s), () => {
      o.delete(s), i?.removeEventListener("change", s);
    })
  };
}
function ua(e, t) {
  return { window: e, document: t, root: t, theme: da(e, t) };
}
function pn(e, t) {
  if (t === null || t.trim() === "") return -1;
  const n = t.trim(), i = (r) => r.module !== void 0 && (r.module.identifier === n || r.module.id === n), o = e.findIndex((r) => i(r) && r.architecture !== !0);
  return o >= 0 ? o : e.findIndex(i);
}
function fa(e, t, n = !1) {
  return e.findIndex((i) => i.module?.id === t && i.architecture === !0 === n);
}
function ha(e, t) {
  const n = e.map((o, r) => ({ view: o, index: r })).filter(({ view: o }) => o.nodes.some((r) => r.id === t));
  return (n.find(({ view: o }) => o.module && o.nodes.some((r) => r.id === t && r.opens?.select !== t)) ?? n.find(({ view: o }) => o.module) ?? n[0])?.index ?? -1;
}
function ga(e, t, n) {
  const i = e.bottom + 6;
  if (i + t <= n - 8) return i;
  const o = e.top - t - 6;
  return o >= 8 ? o : Math.max(8, Math.min(i, n - 8 - t));
}
function ma(e, t, n = ua(window, document), i = {}) {
  const o = Vn(t), r = i.elementId === void 0 ? e.id || "case" : i.elementId;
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
  const h = { navigatorHidden: null, glossaryHidden: !1, legendHidden: !0, view: null, fitted: !0, selected: null, folded: /* @__PURE__ */ new Set(), detailsClosed: !1, revealing: !1, row: null, treeFocused: !1, scrolled: 0, wheel: null };
  let f = { teardown: () => {
  }, select: () => {
  }, clear: () => {
  } }, c = 0, u = !1, w = null;
  const A = (p, v) => {
    if (u) {
      w = [p, v];
      return;
    }
    f.teardown(), p !== c && (h.view = null, h.folded = /* @__PURE__ */ new Set()), v.keepView !== !0 && (h.selected = null, h.revealing = !1), c = p, u = !0;
    try {
      f = pa(e, t, o, p, v, h, n, A, s);
    } finally {
      u = !1;
    }
    const F = w;
    w = null, F && A(...F);
  }, M = pn(o, s.view);
  A(M >= 0 ? M : 0, { select: null, focus: null, follow: !0 });
  const y = (p, v) => Array.isArray(p) && Array.isArray(v) ? p.join(" ") === v.join(" ") : p === v;
  return {
    update(p) {
      const v = s;
      s = { ...s, ...p };
      const F = (V) => V in p && !y(v[V], s[V]);
      if (F("outline") && (h.navigatorHidden = null), F("view")) {
        const V = pn(o, s.view);
        A(V >= 0 ? V : 0, { select: null, focus: null, follow: !1 }), "selected" in p && s.selected !== null && f.select(s.selected);
        return;
      }
      if (["language", "show", "highlight", "outline", "narrowAt", "headings", "wheelMoves", "elementId", "prefix"].some(F) && A(c, { select: h.selected, focus: null, follow: !1, keepView: !0 }), "selected" in p)
        if (s.selected === null)
          h.selected !== null && f.clear();
        else {
          const { nodes: V } = o[c], j = Pe(V, s.selected);
          j >= 0 && V[j].id !== h.selected && f.select(s.selected);
        }
    },
    destroy: () => f.teardown()
  };
}
function pa(e, t, n, i, o, r, s, h, f) {
  const { document: c } = s, u = Fn(f.language ?? t.language), { elementId: w, prefix: A } = f, M = n[i], y = M.nodes, p = Yn(y, f.show), v = Qn(M.outline, p, y), F = On(t), $ = Dn(t).flatMap((a) => {
    const l = ra(u, a.symbol, a.group);
    return l ? [{ ...a, said: l }] : [];
  }), V = Hn(t), j = Un(t), de = y.map((a) => _n(a, V, j)), Ce = Tt(f.language ?? t.language);
  e.lang = Ce;
  const te = w === null ? null : Kn(w, n), Cn = (a) => te?.write(y[a].id) ?? null, oe = (a, l, d) => m(c, f.headings ? `h${a}` : "p", l, d), rt = (a, l = !1) => fa(n, a, l), pe = [], N = (a, l, d, g) => {
    a.addEventListener(l, d, g), pe.push(() => a.removeEventListener(l, d, g));
  }, Be = m(c, "header", "afv-bar");
  Be.setAttribute("part", "toolbar");
  const Ge = oe(1, "afv-title", "");
  Ge.id = `${A}title`, Ge.append(...on(M).map((a) => a.language === void 0 ? a.text : X(m(c, "span", "", a.text), a.language)));
  const Ie = m(c, "div", "afv-tools");
  Ie.setAttribute("role", "group"), Ie.setAttribute("aria-label", u.toolbar);
  const Ae = ee(c, u.navigator, u.navigator, "afv-navigator-toggle"), Lt = ee(c, u.zoomOut, "−", "afv-zoom-out"), Rt = ee(c, u.zoomIn, "+", "afv-zoom-in"), Wt = ee(c, u.fit, u.fit, "afv-fit"), Vt = m(c, "output", "afv-zoom-level"), Dt = [
    [u.panLeft, "←", "afv-pan-left", 1, 0],
    [u.panUp, "↑", "afv-pan-up", 0, 1],
    [u.panDown, "↓", "afv-pan-down", 0, -1],
    [u.panRight, "→", "afv-pan-right", -1, 0]
  ].map(([a, l, d, g, S]) => ({ made: ee(c, a, l, d), dx: g, dy: S })), st = ee(c, u.dark, u.dark, "afv-dark"), ue = F.length > 0 ? ee(c, u.glossary, u.glossary, "afv-glossary-toggle") : null, fe = $.length > 0 ? ee(c, u.legend, u.legend, "afv-legend-toggle") : null;
  Ie.append(Ae, ...ue ? [ue] : [], ...fe ? [fe] : [], Lt, Rt, Wt, Vt, ...Dt.map((a) => a.made), st);
  let re = null;
  if (n.length > 1) {
    const a = m(c, "label", "afv-view");
    re = m(c, "select", "afv-view-picker"), re.id = `${A}view`, a.htmlFor = re.id, a.append(m(c, "span", "afv-view-label", u.view), re), n.forEach((l, d) => {
      const g = m(c, "option", "", l.title), [S, ...b] = on(l);
      b.length === 0 && X(g, S.language), g.value = String(d), g.selected = d === i, re.append(g);
    }), Be.append(Ge, a, Ie);
  } else Be.append(Ge, Ie);
  const ye = m(c, "div", "afv-body"), R = m(c, "nav", "afv-navigator");
  R.id = `${A}navigator`, R.setAttribute("part", "outline");
  const je = oe(2, "afv-navigator-title", u.navigator);
  je.id = `${A}navigator-title`, R.setAttribute("aria-labelledby", je.id), Ae.setAttribute("aria-controls", R.id), Ae.setAttribute("aria-pressed", "true");
  const ne = m(c, "ul", "afv-tree");
  ne.setAttribute("role", "tree"), ne.setAttribute("aria-labelledby", je.id), R.append(je, ne);
  const G = m(c, "div", "afv-stage");
  G.setAttribute("part", "diagram"), G.tabIndex = 0, G.setAttribute("role", "region"), G.setAttribute("aria-label", u.drawing);
  const J = m(c, "aside", "afv-details");
  J.id = `${A}details`, J.setAttribute("part", "details"), J.setAttribute("aria-label", u.details), J.setAttribute("aria-live", "polite"), J.hidden = !0;
  const we = m(c, "p", "afv-status");
  we.setAttribute("role", "status");
  const lt = m(c, "p", "afv-hidden-text", u.hint);
  lt.id = `${A}hint`, ne.setAttribute("aria-describedby", lt.id);
  const ct = m(c, "p", "afv-hidden-text", u.panHint);
  ct.id = `${A}pan-hint`, G.setAttribute("aria-describedby", `${Ge.id} ${ct.id}`);
  const D = F.length > 0 ? m(c, "section", "afv-glossary") : null;
  D?.setAttribute("part", "glossary");
  const W = $.length > 0 ? m(c, "section", "afv-legend") : null;
  W?.setAttribute("part", "legend");
  const O = m(c, "div", "afv-tip");
  O.id = `${A}tip`, O.setAttribute("aria-live", "polite"), O.hidden = !0, ye.append(G, J, R, ...D ? [D] : [], ...W ? [W] : []), ye.classList.toggle("afv-has-glossary", D !== null), ye.classList.toggle("afv-has-legend", W !== null), e.replaceChildren(Be, ye, we, lt, ct, O);
  const q = Gt(c, M.drawing, A);
  if (!q)
    return kt(e, { refused: "format" }, f.language ?? t.language), { teardown: () => {
    }, select: () => {
    }, clear: () => {
    } };
  const He = (M.drawing.attributes.viewBox ?? "0 0 1 1").split(/\s+/).map(Number);
  q.setAttribute("width", "100%"), q.setAttribute("height", "100%"), q.setAttribute("preserveAspectRatio", "xMinYMin meet"), G.append(q);
  const Se = c.createElementNS(Y, "g");
  Se.setAttribute("class", "afv-marks"), Se.setAttribute("aria-hidden", "true");
  const Gn = new Set(
    f.highlight.flatMap((a) => {
      const l = Pe(y, a);
      return l < 0 ? [] : nt(y, l).filter((d) => p[d]);
    })
  );
  for (const a of Gn) {
    const l = c.createElementNS(Y, "rect");
    l.setAttribute("class", "afv-highlight");
    const [d, g, S, b] = y[a].bounds;
    l.setAttribute("x", String(d - 6)), l.setAttribute("y", String(g - 6)), l.setAttribute("width", String(S + 12)), l.setAttribute("height", String(b + 12)), Se.append(l);
  }
  const Ue = c.createElementNS(Y, "g");
  Ue.setAttribute("class", "afv-problem-marks"), Ue.setAttribute("aria-hidden", "true"), y.forEach((a, l) => {
    const { worst: d } = de[l];
    !d || !p[l] || !Array.isArray(a.mark) || Ue.append(Aa(c, a.mark, d));
  }), q.append(Ue);
  const _e = c.createElementNS(Y, "g");
  _e.setAttribute("aria-hidden", "true"), Se.append(_e);
  const dt = c.createElementNS(Y, "g"), ke = c.createElementNS(Y, "rect");
  ke.setAttribute("class", "afv-ring afv-hide"), Se.append(dt, ke), q.append(Se);
  const be = c.createElementNS(Y, "g");
  be.setAttribute("class", "afv-hits"), be.setAttribute("aria-hidden", "true");
  const Ot = (a, l, d) => {
    const g = c.createElementNS(Y, "rect");
    g.setAttribute("class", `afv-hit ${l}`);
    const [S, b, E, L] = a;
    g.setAttribute("x", String(S)), g.setAttribute("y", String(b)), g.setAttribute("width", String(Math.max(0, E))), g.setAttribute("height", String(Math.max(0, L))), Object.assign(g.dataset, d), be.append(g);
  };
  y.forEach((a, l) => {
    if (p[l]) {
      if (a.opens && rt(a.opens.package, a.opens.architecture) >= 0)
        for (const d of a.opens.areas ?? []) Ot(d, "afv-hit-open", { open: String(l) });
      (a.terms ?? []).forEach((d, g) => {
        F[d.term] && Ot(d.area, "afv-hit-term", { termOf: String(l), use: String(g) });
      });
    }
  }), q.append(be);
  const ut = /* @__PURE__ */ new Set(), $e = (a) => {
    const l = s.window.requestAnimationFrame(() => {
      ut.delete(l), a();
    });
    return ut.add(l), l;
  };
  pe.push(() => ut.forEach((a) => s.window.cancelAnimationFrame(a)));
  let ft = 0, I = { x: 0, y: 0, scale: 1 }, T = { width: 1, height: 1 }, ve = !0, C = v.length > 0 ? 0 : -1, z = /* @__PURE__ */ new Set(), qe = !1, Te = null;
  const ze = y.map((a) => q.querySelector(`[id="${CSS.escape(A + a.element)}"]`));
  y.forEach((a, l) => {
    const d = ze[l];
    d && (d.dataset.node = String(l), p[l] || d.classList.add("afv-hide"));
  });
  const ht = q.querySelector(".af-edges")?.children ?? null;
  if (ht && !p.every(Boolean)) {
    const a = Zn(M.edges, ht.length, y, p);
    [...ht].forEach((l, d) => {
      a[d] || l.classList.add("afv-hide");
    });
  }
  const Z = v.map((a, l) => {
    const d = y[a.node], g = m(c, "li", a.reference ? "afv-row afv-reference" : "afv-row");
    g.setAttribute("role", "treeitem"), g.tabIndex = -1, g.dataset.row = String(l), g.dataset.node = String(a.node);
    const S = Ki(v, l);
    g.setAttribute("aria-level", String(a.level)), g.setAttribute("aria-posinset", String(S.position)), g.setAttribute("aria-setsize", String(S.size)), g.setAttribute("aria-selected", "false"), g.style.setProperty("--afv-level", String(a.level));
    const b = m(c, "span", "afv-row-toggle");
    b.setAttribute("aria-hidden", "true");
    const E = oa(d), L = X(m(c, "span", "", E), d.labelLanguage), H = m(c, "span", "afv-row-label afv-case-text");
    if (E && (H.title = E), H.append(m(c, "span", "afv-hidden-text", `${aa(u, d, de[a.node].worst)} `)), a.reference) {
      const ae = m(c, "span", "", "↪ ");
      ae.setAttribute("aria-hidden", "true"), H.append(ae, L, m(c, "span", "afv-hidden-text", ` (${u.reference})`));
    } else H.append(L);
    return g.append(b, H, m(c, "span", "afv-row-meta af-mono", xt(d))), g;
  });
  ne.append(...Z);
  const Pt = (a) => !v[a].reference && me(v, a), gt = (a, l, d) => {
    if (!l) {
      a.classList.add("afv-hide");
      return;
    }
    const [g, S, b, E] = l;
    a.setAttribute("x", String(g - d)), a.setAttribute("y", String(S - d)), a.setAttribute("width", String(b + 2 * d)), a.setAttribute("height", String(E + 2 * d)), a.classList.remove("afv-hide");
  }, Je = () => {
    q.setAttribute("viewBox", na(I, T)), Ke(), Vt.textContent = ce(u.zoomLevel, { percent: Math.round(I.scale * 100) });
  }, K = (a, l = !1) => {
    I = a, ve = l, r.view = I, r.fitted = ve, Je();
  }, mt = (a) => y[a].bounds;
  let he = null;
  const Bt = (a) => {
    const l = ze[a]?.querySelector(".af-shape");
    if (!l) return [];
    const d = l.classList.contains("af-choice") ? Number(ze[a]?.querySelector("text.af-meta")?.getAttribute("x") ?? "NaN") : NaN, g = ze[a], S = { away: y[a].away !== void 0, public: g?.querySelector(".af-public") != null, connector: g?.querySelector(".af-connector") != null };
    return zi(l.tagName.toLowerCase(), (b) => l.getAttribute(b), l.getAttribute("class") ?? "", I.scale, Number.isFinite(d) ? d : null, S);
  }, jt = (a, l) => {
    for (const d of Bt(l)) {
      const g = c.createElementNS(Y, d.tag);
      for (const [b, E] of Object.entries(d.attributes)) g.setAttribute(b, E);
      const S = [d.heavy ? "afv-selection-heavy" : null, d.dashed ? "afv-selection-dashed" : null].filter(Boolean);
      g.setAttribute("class", ["afv-selection", ...S].join(" ")), a.append(g);
    }
  }, Ke = () => {
    if (dt.replaceChildren(), _e.replaceChildren(), he !== null) {
      const a = he;
      jt(dt, a), y.forEach((l, d) => {
        d !== a && l.id === y[a].id && p[d] && jt(_e, d);
      });
    }
    Ht();
  }, Le = () => {
    const a = new Set(ot(v, z));
    Z.forEach((l, d) => {
      l.hidden = !a.has(d), me(v, d) && l.setAttribute("aria-expanded", String(!z.has(d))), l.tabIndex = d === C ? 0 : -1;
    }), Ht();
  };
  function Ht() {
    if (!qe || C < 0) {
      gt(ke, null, 0);
      return;
    }
    const a = v[C].node, l = y[a].id === (he === null ? null : y[he].id) ? Bt(a) : [];
    gt(ke, qi(mt(a), l, I.scale), 0);
  }
  const Ut = (a) => {
    const l = Z[a];
    if (!l || R.hidden) return;
    const d = R.getBoundingClientRect(), g = l.getBoundingClientRect();
    g.top < d.top ? R.scrollTop -= d.top - g.top + 4 : g.bottom > d.bottom && (R.scrollTop += g.bottom - d.bottom + 4);
  }, se = (a, l, d, g = "", S) => {
    a.append(m(c, "dt", "", l), X(m(c, "dd", g, d), S));
  }, _t = (a) => {
    const l = y[a], d = m(c, "div", "afv-details-head"), g = oe(2, "afv-details-title", [It(u, l), xt(l)].filter(Boolean).join(" ")), S = ee(c, u.close, "×", "afv-close");
    S.addEventListener("click", () => Re(!0)), d.append(g, S);
    const b = m(c, "dl", "afv-details-list");
    if (se(b, u.kind, It(u, l)), l.identifier && se(b, u.identifier, l.identifier, "afv-case-text af-mono"), l.name && se(b, u.name, l.name, "afv-case-text", l.nameLanguage), l.statement) {
      const P = X(m(c, "dd", "afv-case-text afv-description"), l.statementLanguage);
      for (const U of zn(l.statement, l.terms)) {
        const We = typeof U == "string" ? void 0 : F[U.use.term];
        if (typeof U == "string" || !We) {
          P.append(typeof U == "string" ? U : U.text);
          continue;
        }
        const Q = m(c, "button", "afv-term", U.text);
        Q.type = "button", Q.setAttribute("aria-expanded", "false"), Q.setAttribute("aria-controls", O.id), Q.addEventListener("click", () => k === Q ? ie(!1) : pt(We, Q, Q)), Q.addEventListener("keydown", (tn) => {
          tn.key === "Escape" && k === Q && (tn.stopPropagation(), ie(!0));
        }), P.append(Q);
      }
      b.append(m(c, "dt", "", u.statement), P);
    }
    l.away && se(b, u.module, l.away.module, "afv-case-text"), l.sacm && (se(b, u.sacmClass, l.sacm.class, "afv-literal"), l.sacm.declaration && se(b, u.declaration, l.sacm.declaration, "afv-literal"), se(b, u.sacmId, l.id, "afv-literal"));
    const E = [
      l.defeated === !0 && u.defeated,
      l.undeveloped && u.undeveloped,
      l.supportedByContract && u.supportedByContract,
      l.uninstantiated && u.uninstantiated,
      l.public && u.public
    ].filter(
      (P) => typeof P == "string"
    );
    E.length > 0 && se(b, u.marks, E.join(u.listSeparator));
    const L = Array.isArray(l.locationLanguages) ? l.locationLanguages : [], H = (Array.isArray(l.locations) ? l.locations : []).map((P, U) => ({ text: P, language: L[U] })).filter(({ text: P }) => typeof P == "string");
    H.length > 0 && b.append(m(c, "dt", "", u.location));
    for (const { text: P, language: U } of H) {
      const We = m(c, "dd", "afv-location-value");
      We.append(X(Vi(c, P), U)), b.append(We);
    }
    const ae = [d, b], Ne = de[a];
    Ne.problems.length > 0 && ae.push(ya(c, oe, u, Ce, Ne.problems)), Ne.findings.length > 0 && ae.push(wa(c, oe, u, Ne.findings));
    const Ee = l.opens ? rt(l.opens.package, l.opens.architecture) : -1;
    if (l.opens && Ee >= 0) {
      const P = ee(c, ce(u.openModule, { module: n[Ee].module?.identifier ?? "" }), ce(u.openModule, { module: n[Ee].module?.identifier ?? "" }), "afv-open-module"), U = l.opens.select ?? null;
      P.addEventListener("click", () => h(Ee, { select: U, focus: "tree", follow: !1 })), ae.push(P);
    }
    J.replaceChildren(...ae), J.hidden = !1, r.detailsClosed = !1;
  }, Re = (a) => {
    J.hidden || (ie(!1), J.hidden = !0, r.detailsClosed = !0, a && C >= 0 && Z[C].focus({ preventScroll: !0 }));
  };
  let k = null, Me = !1, Xe = 0;
  const le = () => {
    s.window.clearTimeout(Xe), Xe = 0;
  };
  pe.push(le);
  const pt = (a, l, d, g = !1) => {
    le(), k && k !== d && k instanceof HTMLElement && k.setAttribute("aria-expanded", "false"), k = d, Me = g;
    const S = nn(a), E = [X(m(c, "p", "afv-tip-term afv-reader-text", S), an(a))];
    S !== a.value && E.push(X(m(c, "p", "afv-tip-value afv-reader-text", a.value), Nt)), E.push(mn(c, "p", a, "afv-tip-definition ", u)), O.replaceChildren(...E), O.hidden = !1, d instanceof HTMLElement && d.setAttribute("aria-expanded", "true");
    const L = l.getBoundingClientRect(), H = O.offsetWidth, ae = O.offsetHeight, Ne = s.window.innerWidth, Ee = Math.max(8, Math.min(L.left, Ne - H - 8)), P = ga(L, ae, s.window.innerHeight);
    O.style.left = `${Math.round(Ee)}px`, O.style.top = `${Math.round(P)}px`;
  }, ie = (a) => {
    if (le(), !k) return;
    const l = k;
    k = null, Me = !1, O.hidden = !0, O.replaceChildren(), l instanceof HTMLElement && (l.setAttribute("aria-expanded", "false"), a && l.focus());
  }, qt = (a) => {
    const l = Number(a.dataset.termOf), d = y[l]?.terms?.[Number(a.dataset.use)], g = d ? F[d.term] : void 0;
    return g ? { term: g, node: l } : null;
  };
  N(be, "pointerover", (a) => {
    const l = a.target.closest?.(".afv-hit-term");
    if (!l || a.pointerType === "touch") return;
    if (k === l) {
      le();
      return;
    }
    if (k && !Me) return;
    const d = qt(l);
    d && (le(), Xe = s.window.setTimeout(() => pt(d.term, l, l, !0), la));
  });
  const zt = () => {
    if (!Me) {
      le();
      return;
    }
    le(), Xe = s.window.setTimeout(() => ie(!1), ca);
  };
  N(be, "pointerout", (a) => {
    a.target.closest?.(".afv-hit-term") && zt();
  }), N(O, "pointerenter", () => {
    Me && le();
  }), N(O, "pointerleave", zt), N(s.document, "keydown", (a) => {
    a.key !== "Escape" || !k || (a.stopPropagation(), ie(k instanceof HTMLElement && s.root.activeElement === k));
  }), N(s.document, "pointerdown", (a) => {
    if (!k) return;
    const l = a.composedPath()[0] ?? a.target;
    O.contains(l) || l === k || k instanceof HTMLElement && k.contains(l) || ie(!1);
  });
  const ge = (a, l = !1, d = !1, g = !1) => {
    if (!p[a]) return;
    r.selected = y[a].id;
    const S = hn(v, z, Fe(y, a, p));
    if (S && (z = S.folded, l || (C = S.row)), Z.forEach((b, E) => b.setAttribute("aria-selected", String(E === S?.row))), Le(), S && Ut(S.row), he = a, Ke(), _t(a), we.textContent = "", te && !g) {
      const b = s.window.location, E = Cn(a) ?? "";
      b.hash !== E && s.window.history.replaceState(s.window.history.state, "", E || `${b.pathname}${b.search}`);
    }
    Jt(a), d && f.onSelect?.({ node: y[a], name: Xn(y, a), view: M });
  };
  function Jt(a) {
    s.window.cancelAnimationFrame(ft), r.revealing = !0, ft = $e(() => {
      r.revealing = !1, xe(), K(gn(I, mt(a), T));
    });
  }
  const In = (a) => {
    if (!p[a]) return;
    const l = hn(v, z, Fe(y, a, p));
    Z.forEach((d, g) => d.setAttribute("aria-selected", String(g === l?.row))), he = a, Ke(), r.detailsClosed || _t(a), r.revealing ? Jt(a) : $e(() => xe());
  }, kn = (a) => {
    C = a, Le(), Z[a].focus({ preventScroll: !0 }), Ut(a), K(gn(I, mt(v[a].node), T));
  };
  N(ne, "keydown", (a) => {
    if (!(C < 0))
      if (Xi(a.key)) {
        a.preventDefault();
        const l = Yi(v, z, C, a.key);
        z = l.folded, kn(l.at);
      } else a.key === "Enter" || a.key === " " ? (a.preventDefault(), ge(v[C].node, !0, !0)) : a.key === "Escape" && (k ? ie(!1) : Re(!0));
  }), N(ne, "click", (a) => {
    const l = a.target.closest?.("[role=treeitem]");
    if (!l) return;
    const d = Number(l.dataset.row);
    if (a.target.closest(".afv-row-toggle") && me(v, d)) {
      const g = Zi(v, z, d, C);
      z = g.folded, C = g.at, Le();
      return;
    }
    C = d, l.focus({ preventScroll: !0 }), ge(v[d].node, !0, !0);
  }), N(ne, "focusin", (a) => {
    qe = !0;
    const l = a.target.closest?.("[role=treeitem]");
    l && (C = Number(l.dataset.row)), Le();
  }), N(ne, "focusout", () => {
    qe = !1, gt(ke, null, 0);
  }), N(G, "keydown", (a) => {
    if (a.target !== G) return;
    const d = { ArrowLeft: [1, 0], ArrowRight: [-1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }[a.key];
    d ? (a.preventDefault(), K(et(I, d[0] * T.width * Qe, d[1] * T.height * Qe))) : a.key === "+" || a.key === "=" ? K(Ve(I, Ze, { x: T.width / 2, y: T.height / 2 })) : a.key === "-" ? K(Ve(I, 1 / Ze, { x: T.width / 2, y: T.height / 2 })) : a.key === "Escape" && (k ? ie(!1) : Re(!1));
  }), N(J, "keydown", (a) => {
    a.key === "Escape" && !k && Re(!0);
  });
  let B = null;
  N(G, "pointerdown", (a) => {
    a.button === 0 && (B = { id: a.pointerId, x: a.clientX, y: a.clientY, dragging: !1 });
  }), N(G, "pointermove", (a) => {
    if (!B || B.id !== a.pointerId) return;
    const l = a.clientX - B.x, d = a.clientY - B.y;
    !B.dragging && Math.hypot(l, d) < sa || (B.dragging || (B.dragging = !0, G.setPointerCapture?.(a.pointerId), G.classList.add("afv-dragging")), K(et(I, l, d)), B.x = a.clientX, B.y = a.clientY);
  });
  const Kt = (a) => {
    if (!B || B.id !== a.pointerId) return;
    const l = B.dragging;
    if (B = null, G.classList.remove("afv-dragging"), l || a.type === "pointercancel") return;
    const d = a.target, g = d.closest?.(".afv-hit-open");
    if (g) {
      const L = y[Number(g.dataset.open)]?.opens, H = L ? rt(L.package, L.architecture) : -1;
      if (L && H >= 0) {
        h(H, { select: L.select ?? null, focus: "tree", follow: !1 });
        return;
      }
    }
    const S = d.closest?.(".afv-hit-term"), b = S ? qt(S) : null;
    if (S && b) {
      const L = k === S && !Me;
      ge(b.node, !1, !0), L ? ie(!1) : pt(b.term, S, S);
      return;
    }
    const E = d.closest?.("[data-node]");
    E && ge(Number(E.dataset.node), !1, !0);
  };
  N(G, "pointerup", Kt), N(G, "pointercancel", Kt), N(
    G,
    "wheel",
    (a) => {
      if (!(a.ctrlKey || a.metaKey) && (!f.wheelMoves || ye.scrollHeight > ye.clientHeight)) return;
      a.preventDefault();
      const d = G.getBoundingClientRect(), g = a.deltaMode === 1 ? 16 : a.deltaMode === 2 ? T.height : 1, S = ni(a, r.wheel, a.timeStamp);
      r.wheel = ii(a, S, a.timeStamp, r.wheel);
      const b = ai(a, S, g);
      K(
        b.kind === "zoom" ? Ve(I, b.factor, { x: a.clientX - d.left, y: a.clientY - d.top }) : et(I, b.dx, b.dy)
      );
    },
    { passive: !1 }
  );
  const Xt = () => ({ x: T.width / 2, y: T.height / 2 });
  N(Rt, "click", () => K(Ve(I, Ze, Xt()))), N(Lt, "click", () => K(Ve(I, 1 / Ze, Xt()))), N(Wt, "click", () => K(St(He, T), !0));
  for (const a of Dt)
    N(a.made, "click", () => K(et(I, a.dx * T.width * Qe, a.dy * T.height * Qe)));
  if (N(Ae, "click", () => {
    R.hidden = !R.hidden, r.navigatorHidden = R.hidden, Ae.setAttribute("aria-pressed", String(!R.hidden)), $e(() => xe());
  }), R.hidden = r.navigatorHidden ?? f.outline === "none", Ae.setAttribute("aria-pressed", String(!R.hidden)), ue && D && (D.id = `${A}glossary`, ue.setAttribute("aria-controls", D.id), D.hidden = r.glossaryHidden, ue.setAttribute("aria-pressed", String(!D.hidden)), N(ue, "click", () => {
    D.hidden = !D.hidden, r.glossaryHidden = D.hidden, ue.setAttribute("aria-pressed", String(!D.hidden)), $e(() => xe());
  })), fe && W && (W.id = `${A}legend`, fe.setAttribute("aria-controls", W.id), W.hidden = r.legendHidden, fe.setAttribute("aria-pressed", String(!W.hidden)), N(fe, "click", () => {
    W.hidden = !W.hidden, r.legendHidden = W.hidden, fe.setAttribute("aria-pressed", String(!W.hidden)), $e(() => xe());
  })), re) {
    const a = re;
    N(a, "change", () => {
      const l = Number(a.value);
      l === i || !n[l] || h(l, { select: null, focus: "picker", follow: !1 });
    });
  }
  const At = () => st.setAttribute("aria-pressed", String(s.theme.isDark()));
  if (N(st, "click", () => {
    s.theme.toggle(), At();
  }), pe.push(s.theme.watch(At)), At(), D) {
    const a = oe(2, "afv-glossary-title", u.glossary);
    a.id = `${A}glossary-title`, D.setAttribute("aria-labelledby", a.id);
    const l = m(c, "dl", "afv-glossary-list");
    for (const d of F) {
      const g = nn(d), S = m(c, "dt", "afv-glossary-term afv-reader-text");
      S.append(X(m(c, "span", "", g), an(d))), g !== d.value && S.append(" ", X(m(c, "span", "afv-glossary-value", `(${d.value})`), Nt)), l.append(S, mn(c, "dd", d, "", u));
    }
    D.append(a, l);
  }
  if (W) {
    const a = oe(2, "afv-legend-title", u.legend);
    a.id = `${A}legend-title`, W.setAttribute("aria-labelledby", a.id), W.tabIndex = 0, W.append(a);
    let l = null, d = "";
    for (const g of $) {
      (!l || g.group !== d) && (d = g.group, l = m(c, "ul", "afv-legend-list"), W.append(oe(3, "afv-legend-group", g.said.group), l));
      const S = m(c, "li", "afv-legend-entry");
      S.dataset.symbol = g.symbol;
      const b = m(c, "div", "afv-legend-picture"), E = Gt(c, g.drawing, `${A}legend-`);
      E && b.append(E);
      const L = m(c, "div", "afv-legend-words");
      L.append(m(c, "span", "afv-legend-name", g.said.name), m(c, "span", "afv-hidden-text", ": "), m(c, "span", "afv-legend-meaning", g.said.meaning)), S.append(b, L), l.append(S);
    }
  }
  const Yt = () => {
    if (!te) return;
    const a = te.read(s.window.location.hash);
    if (a === null) return;
    if (typeof a != "string") {
      we.textContent = ce(u.noSuchNode, { name: a.missing });
      return;
    }
    const l = y.findIndex((g) => g.id === a), d = l < 0 ? l : Fe(y, l, p);
    if (d >= 0 && !p[d]) {
      we.textContent = ce(u.noSuchNode, { name: s.window.location.hash.slice(1) });
      return;
    }
    if (d < 0) {
      const g = ha(n, a);
      g >= 0 && g !== i && h(g, { select: a, focus: null, follow: !1 });
      return;
    }
    ge(d);
  };
  te && N(s.window, "hashchange", Yt);
  const Zt = () => e.classList.toggle("afv-below", f.outline === "below" || f.narrowAt !== null && e.clientWidth <= f.narrowAt), xe = () => {
    Zt();
    const a = { width: Math.max(1, G.clientWidth), height: Math.max(1, G.clientHeight) };
    a.width === T.width && a.height === T.height || (T = a, ve && (I = St(He, T), r.view = I), Te || Je());
  }, yt = new ResizeObserver(() => xe());
  yt.observe(G), yt.observe(e), pe.push(() => yt.disconnect()), N(s.window, "beforeprint", () => {
    Te = I;
    const [a, l, d, g] = He;
    q.setAttribute("viewBox", `${a} ${l} ${d} ${g}`);
  }), N(s.window, "afterprint", () => {
    Te && (I = Te), Te = null, Je();
  }), Zt(), T = { width: Math.max(1, G.clientWidth), height: Math.max(1, G.clientHeight) };
  const Qt = o.keepView === !0 ? r.view : null;
  if (ve = Qt === null || r.fitted, I = ve ? St(He, T) : Qt, r.view = I, r.fitted = ve, Je(), o.keepView === !0) {
    z = new Set(v.flatMap((d, g) => Pt(g) && r.folded.has(d.node) ? [g] : []));
    const a = v.findIndex((d) => d.node === r.row), l = new Set(ot(v, z));
    for (a >= 0 && (C = a); C > 0 && !l.has(C); ) C -= 1;
  }
  Le();
  const en = (a) => {
    const l = Pe(y, a), d = l < 0 ? l : Fe(y, l, p);
    d >= 0 && ge(d, !1, !1, !0);
  }, $n = te ? s.window.location.hash : "";
  if (o.follow && te && te.read($n) !== null) Yt();
  else if (o.select !== null) {
    const a = y.findIndex((d) => d.id === o.select), l = a < 0 ? a : Fe(y, a, p);
    l >= 0 && (o.keepView === !0 ? In(l) : ge(l));
  } else if (o.follow && f.selected !== null) en(f.selected);
  else if (!o.follow) {
    we.textContent = "";
    const a = s.window.location;
    te && a.hash.startsWith(`#${w}.`) && s.window.history.replaceState(s.window.history.state, "", `${a.pathname}${a.search}`);
  }
  return o.keepView === !0 && (R.scrollTop = r.scrolled, r.treeFocused && C >= 0 && Z[C].focus({ preventScroll: !0 })), o.focus === "picker" ? re?.focus() : o.focus === "tree" && C >= 0 && Z[C].focus({ preventScroll: !0 }), {
    teardown: () => {
      const a = new Set(v.flatMap((l, d) => Pt(d) ? [l.node] : []));
      r.folded = /* @__PURE__ */ new Set([...[...r.folded].filter((l) => !a.has(l)), ...[...z].map((l) => v[l].node)]), r.row = C >= 0 ? v[C].node : null, r.treeFocused = qe, r.scrolled = R.scrollTop;
      for (const l of pe.splice(0)) l();
      e.replaceChildren();
    },
    select: en,
    clear: () => {
      r.selected = null, s.window.cancelAnimationFrame(ft), r.revealing = !1, Z.forEach((a) => a.setAttribute("aria-selected", "false")), he = null, Ke(), Re(!1);
    }
  };
}
function Aa(e, t, n) {
  const [i, o] = t.map((h) => Number.isFinite(h) ? h : 0), r = e.createElementNS(Y, "g");
  r.setAttribute("class", `afv-problem-mark afv-${n}`);
  const s = (h, f) => {
    const c = e.createElementNS(Y, h);
    for (const [u, w] of Object.entries(f)) c.setAttribute(u, String(w));
    r.append(c);
  };
  return n === "error" ? (s("circle", { class: "afv-mark-ground", cx: i, cy: o, r: 8 }), s("path", { class: "afv-mark-glyph", d: `M${i - 3.2} ${o - 3.2}L${i + 3.2} ${o + 3.2}M${i + 3.2} ${o - 3.2}L${i - 3.2} ${o + 3.2}` })) : (s("path", { class: "afv-mark-ground", d: `M${i} ${o - 8}L${i + 8.5} ${o + 7}L${i - 8.5} ${o + 7}Z` }), s("path", { class: "afv-mark-glyph", d: `M${i} ${o - 3}L${i} ${o + 1.5}M${i} ${o + 4.2}L${i} ${o + 4.3}` })), r;
}
function ya(e, t, n, i, o) {
  const r = m(e, "section", "afv-problems"), s = m(e, "ul", "afv-issue-list");
  for (const h of o) {
    const f = m(e, "li", `afv-problem afv-${h.severity}`), c = Ei(
      {
        code: h.code,
        arguments: h.arguments,
        elements: h.elements.map((u) => ({ id: String(u.id), identifier: u.identifier ?? null, kind: u.kind ?? null }))
      },
      i
    );
    f.append(
      m(e, "span", "afv-severity", h.severity === "error" ? n.error : n.warning),
      m(e, "span", "afv-issue-text afv-reader-text", c),
      m(e, "span", "afv-issue-meta afv-literal", [h.code, h.requirement].filter(Boolean).join(" · "))
    ), s.append(f);
  }
  return r.append(t(3, "afv-section-title", n.problems), s), r;
}
function wa(e, t, n, i) {
  const o = m(e, "section", "afv-findings"), r = m(e, "ul", "afv-issue-list");
  for (const s of i) {
    const h = m(e, "li", "afv-finding"), f = m(e, "p", "afv-finding-head", ce(n.finding, { id: s.id }));
    s.stale === !0 && f.append(" ", m(e, "span", "afv-finding-stale", `(${n.stale})`));
    const c = m(e, "ul", "afv-guidelines");
    for (const u of s.guidelines) {
      if (typeof u?.id != "string") continue;
      const w = m(e, "li", "");
      w.append(m(e, "span", "afv-literal", u.id)), typeof u.title == "string" && u.title !== "" && w.append(" ", m(e, "span", "afv-reader-text", u.title)), c.append(w);
    }
    if (h.append(f, c, m(e, "p", "afv-issue-text afv-reader-text", s.problem)), typeof s.repair == "string" && s.repair !== "") {
      const u = m(e, "dl", "afv-finding-repair");
      u.append(m(e, "dt", "", n.repair), m(e, "dd", "afv-reader-text", s.repair)), h.append(u);
    }
    r.append(h);
  }
  return o.append(t(3, "afv-section-title", n.findings), r), o;
}
const An = "af-diagram", Sa = ["src", "view", "show", "highlight", "selected", "outline", "theme", "lang"], bt = { view: "view", show: "show", highlight: "highlight", selected: "selected", outline: "outline", lang: "language", id: "elementId" }, ba = "af-diagram-1.css";
function va(e) {
  return typeof e == "string" && e.length < 300 && /\.woff2$/i.test(e) && !/[/\\]/.test(e) && !e.startsWith(".");
}
function Ma(e, t) {
  return Array.isArray(e.fonts) ? e.fonts.filter((n) => n && ["sans", "sansJp", "mono"].includes(n.family) && (n.weight === 400 || n.weight === 600) && va(n.file)).map((n) => ({ ...n, url: new URL(encodeURIComponent(n.file), t).href })) : [];
}
const xa = ["'Hiragino Sans'", "'Yu Gothic UI'", "'Noto Sans CJK JP'", "'Noto Sans JP'"];
function Na(e) {
  const t = (n) => `'${n}'`;
  return {
    sans: [t(e.sans), t(e.sansJp), "system-ui", ...xa, "sans-serif"].join(","),
    mono: [t(e.mono), t(e.sans), t(e.sansJp), "ui-monospace", "monospace"].join(",")
  };
}
function Ea(e) {
  const t = (e ?? "").trim().toLowerCase();
  return t === "below" || t === "none" ? t : "beside";
}
function Fa(e) {
  return e === "light" || e === "dark" ? e : null;
}
let vt = null;
const Mt = /* @__PURE__ */ new Map(), yn = /* @__PURE__ */ new Map();
let wn = 0, tt = 0;
function Ca() {
  return vt ??= fetch(new URL(ba, import.meta.url)).then((e) => {
    if (!e.ok) throw new Error(String(e.status));
    return e.text();
  }).then((e) => {
    const t = new CSSStyleSheet();
    return t.replaceSync(e), t;
  }).catch((e) => {
    throw vt = null, e;
  }), vt;
}
function Ga(e) {
  let t = Mt.get(e);
  return t || (t = fetch(e, { credentials: "same-origin" }).then((n) => n.ok ? n.text() : Promise.reject(new Error(String(n.status)))).then((n) => Ln(n)), t.catch(() => Mt.delete(e)), Mt.set(e, t)), t;
}
function Ia(e, t) {
  const n = Ma(t, import.meta.url), i = n.map((r) => `${r.family} ${r.weight} ${r.url}`).join(`
`);
  let o = yn.get(i);
  if (!o) {
    tt += 1;
    const r = { sans: `af-diagram-${tt}-sans`, sansJp: `af-diagram-${tt}-sans-jp`, mono: `af-diagram-${tt}-mono` }, s = n.map((h) => {
      const f = new FontFace(r[h.family], `url("${h.url}") format("woff2")`, { weight: String(h.weight), style: "normal" });
      return e.fonts.add(f), f.load().catch(() => null);
    });
    o = Promise.all(s).then(() => {
      const { sans: h, mono: f } = Na(r), c = new CSSStyleSheet();
      return c.replaceSync(`:host{--afv-sans:${h};--afv-mono:${f}}`), c;
    }), yn.set(i, o);
  }
  return o;
}
class ka extends HTMLElement {
  // The id too, which names the element in links (DX21).
  static observedAttributes = [...Sa, "id"];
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
    super(), this.#i = this.attachShadow({ mode: "open" }), wn += 1, this.#c = `af-diagram-${wn}-`, this.#e = this.ownerDocument.createElement("div"), this.#e.className = "af-viewer", this.#i.append(this.#e);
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
    n === i && t !== "selected" || !this.isConnected || (t === "src" ? this.#f() : t === "theme" ? this.#l() : t === "selected" ? this.#r || this.#d("selected") : t in bt && this.#d(t));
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
      show: this.hasAttribute("show") ? rn(this.getAttribute("show")) : null,
      highlight: rn(this.getAttribute("highlight")),
      selected: this.getAttribute("selected"),
      outline: Ea(this.getAttribute("outline")),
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
        const i = Fa(this.getAttribute("theme"));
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
      const r = new URL(i, o.baseURI).href, [s, h] = await Promise.all([Ca(), Ga(r)]);
      if (t !== this.#a) return;
      if (this.#i.adoptedStyleSheets = [s], Rn(h)) {
        kt(this.#e, h, n());
        return;
      }
      const f = await Ia(o, h);
      if (t !== this.#a) return;
      this.#i.adoptedStyleSheets = [s, f], this.#t = ma(this.#e, h, this.#g(), this.#u());
    } catch {
      if (t !== this.#a) return;
      kt(this.#e, { refused: "load" }, n());
    }
  }
}
function $a(e = customElements) {
  return e.get(An) ? !1 : (e.define(An, ka), !0);
}
$a();
export {
  Sa as ATTRIBUTES,
  ka as AfDiagram,
  An as TAG,
  Fa as chosenTheme,
  $a as define,
  Ma as fontsOf,
  va as isFontFile,
  Ea as outlinePlace,
  Na as stacks
};