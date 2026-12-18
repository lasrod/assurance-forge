const Mn = "af-diagram";
function gt(e) {
  return e.module ? `[${e.module}]${e.identifier}` : e.identifier;
}
const B = (e) => typeof e == "object" && e !== null && !Array.isArray(e);
function Fn(e) {
  let t;
  try {
    t = JSON.parse(e);
  } catch {
    return { refused: "format" };
  }
  return !B(t) || t.format !== Mn ? { refused: "format" } : typeof t.version != "number" ? { refused: "format" } : t.version !== 1 ? { refused: "version", version: t.version } : !B(t.drawing) || !Array.isArray(t.nodes) || !Array.isArray(t.outline) ? { refused: "format" } : t;
}
function En(e) {
  return "refused" in e;
}
function Nn(e) {
  return B(e) && B(e.drawing) && Array.isArray(e.nodes) && Array.isArray(e.outline) && typeof e.title == "string";
}
function kn(e) {
  const t = Array.isArray(e.modules) ? e.modules.filter(Nn) : [];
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
  const i = (l, h) => Array.isArray(l) ? l.map((f) => Number.isInteger(f) ? h[f] : null).filter((f) => f != null) : [], o = { problems: i(e.problems, t), findings: i(e.findings, n) }, r = o.problems.some((l) => l.severity === "error") ? "error" : o.problems.length > 0 || o.findings.length > 0 ? "warning" : null;
  return { ...o, worst: r };
}
function qt(e) {
  return e.name?.trim() || e.value;
}
function _t(e) {
  return e.name?.trim() ? e.nameLanguage : pt;
}
const pt = "";
function q(e, t) {
  return t === null ? e.setAttribute("lang", Wn) : typeof t == "string" && e.setAttribute("lang", t.replace(/_/g, "-")), e;
}
const Wn = "en";
function Kt({ title: e, titleParts: t }) {
  return Array.isArray(t) && t.every((i) => B(i) && typeof i.text == "string") && t.map((i) => i.text).join("") === e ? t : [{ text: typeof e == "string" ? e : "" }];
}
function Dn(e, t = []) {
  const n = t.filter((r) => Number.isInteger(r.start) && Number.isInteger(r.end) && r.start >= 0 && r.end > r.start && r.end <= e.length).sort((r, l) => r.start - l.start), i = [];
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
function mt(e, t) {
  if (t === "") return -1;
  const n = e.map((o, r) => ({ node: o, index: r })).filter(({ node: o, index: r }) => o.identifier.trim() === t && e.findIndex((l) => l.id === o.id) === r);
  if (n.length === 1) return n[0].index;
  const i = n.filter(({ node: o }) => !o.away);
  return i.length === 1 ? i[0].index : -1;
}
function Pn(e, t) {
  const n = t[0]?.nodes ?? [], i = t.length > 1 ? On(t) : n, o = (l) => {
    const h = l.startsWith("#") ? l.slice(1) : l, f = `${e}.`;
    if (!h.startsWith(f)) return null;
    let c;
    try {
      c = decodeURIComponent(h.slice(f.length));
    } catch {
      return { missing: h.slice(f.length) };
    }
    const d = mt(i, c);
    if (d >= 0) return i[d].id;
    const S = mt(n, c);
    return S >= 0 ? n[S].id : i.find((m) => m.id === c)?.id ?? { missing: c };
  };
  return { read: o, write: (l) => {
    const h = i.find((f) => f.id === l);
    if (!h) return null;
    for (const f of [h.identifier.trim(), l]) {
      if (f === "") continue;
      const c = `#${e}.${encodeURIComponent(f)}`;
      if (o(c) === l) return c;
    }
    return null;
  } };
}
function Le(e, t) {
  const n = t.trim();
  if (n === "") return -1;
  const i = mt(e, n);
  if (i >= 0) return i;
  const o = e.findIndex((r) => r.module !== void 0 && gt(r) === n);
  return o >= 0 ? o : e.findIndex((r) => r.id === n);
}
function jn(e, t) {
  const n = e[t], i = n.identifier.trim();
  return i !== "" && e[Le(e, i)]?.id === n.id ? i : n.id;
}
function Xt(e) {
  return (e ?? "").split(/[\s,]+/).filter(Boolean);
}
function _e(e, t) {
  const n = e[t]?.id;
  return e.flatMap((i, o) => i.id === n ? [o] : []);
}
function Ie(e, t, n) {
  return _e(e, t).find((i) => n[i]) ?? t;
}
function Bn(e, t) {
  if (t === null) return e.map(() => !0);
  const n = e.map(() => !1);
  for (const r of t) {
    const l = Le(e, r);
    if (!(l < 0))
      for (const h of _e(e, l)) n[h] = !0;
  }
  const i = new Set(e.filter((r, l) => n[l] && r.copyUnder === void 0).map((r) => r.id)), o = e.map((r, l) => n[l] && (r.copyUnder === void 0 || i.has(r.copyUnder)));
  return e.forEach((r, l) => {
    if (!n[l] || r.copyUnder === void 0) return;
    const h = _e(e, l);
    h.some((f) => o[f]) || (o[h[0]] = !0);
  }), o;
}
function Un(e, t, n, i) {
  if (!Array.isArray(e) || e.length !== t) return Array.from({ length: t }, () => !0);
  const o = /* @__PURE__ */ new Map(), r = /* @__PURE__ */ new Map();
  n.forEach((c, d) => {
    c.copyUnder === void 0 ? o.set(c.id, i[d]) : r.set(c.id, (r.get(c.id) ?? /* @__PURE__ */ new Map()).set(c.copyUnder, i[d]));
  });
  const l = (c, d) => r.get(c)?.get(d) ?? o.get(c), h = e.map((c) => !c.toRelationship && o.get(c.from) === !0 && l(c.to, c.from) === !0), f = /* @__PURE__ */ new Map();
  e.forEach((c, d) => {
    f.has(c.relationship) || f.set(c.relationship, d);
  });
  for (let c = !0; c; )
    c = !1, e.forEach((d, S) => {
      if (h[S] || !d.toRelationship) return;
      const m = f.get(d.to);
      o.get(d.from) === !0 && m !== void 0 && h[m] && (h[S] = !0, c = !0);
    });
  return h;
}
function Hn(e, t, n = []) {
  if (t.every(Boolean)) return [...e];
  const i = [], o = [];
  for (const r of e) {
    const l = r.node < n.length ? Ie(n, r.node, t) : r.node;
    if (t[l]) {
      for (; o.length > 0 && o[o.length - 1] >= r.level; ) o.pop();
      i.push({ ...r, node: l, level: o.length + 1 }), o.push(r.level);
    }
  }
  return i;
}
const zn = 40, Jn = 200;
function qn(e, t, n) {
  return t && n - t.at >= 0 && n - t.at < Jn ? t.device : e.deltaMode !== 0 || e.deltaX === 0 && Math.abs(e.deltaY) >= zn ? "mouse" : "touchpad";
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
const Yt = 160, Yn = 120, Zt = typeof Intl.Segmenter == "function" ? new Intl.Segmenter(void 0, { granularity: "sentence" }) : null, Qt = typeof Intl.Segmenter == "function" ? new Intl.Segmenter(void 0, { granularity: "grapheme" }) : null;
function Zn(e) {
  return e.split(/\r\n|[\r\n\u2028\u2029\u0085]/).find((t) => t.trim() !== "")?.trim() ?? "";
}
const Qn = /(?:(?:^|[\s(])(?:[Ee]\.[Gg]|[Ii]\.[Ee]|[Cc]f|[Vv]iz|[Vv]s|Mr|Mrs|Ms|Dr|Rev)|^(?:[0-9]+|[A-Za-z]))\.$/;
function ei(e) {
  const t = Zn(e);
  if (Zt === null) return t;
  let n = "";
  for (const { segment: i } of Zt.segment(t))
    if (n += i, !Qn.test(n.trimEnd())) break;
  return n.trim();
}
function ti(e) {
  return Qt === null ? [...e] : Array.from(Qt.segment(e), (t) => t.segment);
}
function ni(e) {
  const t = ei(e), n = ti(t);
  if (n.length <= Yt) return t;
  const i = n.slice(0, Yt - 1);
  let o = -1;
  for (let r = i.length - 1; r >= Yn; r -= 1)
    if (/^\s$/u.test(i[r])) {
      o = r;
      break;
    }
  return `${(o >= 0 ? i.slice(0, o) : i).join("").trimEnd()}…`;
}
const ii = 57344, Ke = 57345, ai = 57355, [un, oi, ri, fn] = [ii, Ke, Ke + 9, ai].map((e) => String.fromCharCode(e)), si = new RegExp(`${un}([${oi}-${ri}]+)${fn}`);
function hn(e) {
  return un + String(e).replace(/\d/g, (t) => String.fromCharCode(Ke + Number(t))) + fn;
}
function li(e) {
  return e.split(si).map((t, n) => n % 2 === 0 ? t : Number([...t].map((i) => i.charCodeAt(0) - Ke).join("")));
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
}, At = {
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
}, yt = { en: ", ", ja: "、" }, fi = { en: "with no name", ja: "（名前なし）" }, hi = {
  en: { identifier: "ID", name: "name", statement: "description" },
  ja: { identifier: "ID", name: "名前", statement: "説明" }
}, gi = {
  en: { identifier: "identifier", version: "version", intent: "intent", applicability: "applicability", consequences: "consequences" },
  ja: { identifier: "識別子", version: "バージョン", intent: "意図", applicability: "適用可能性", consequences: "結果" }
};
function pi(e, t) {
  return e.split(" ").filter(Boolean).map((n) => hi[t][n] ?? n).join(yt[t]);
}
const mi = /* @__PURE__ */ new Set(["error", "message", "reason", "detail", "label"]);
function Ue(e, t) {
  return e.identifier === null ? e.id : e.kind ? `${At[t][e.kind]} ${e.identifier}` : e.identifier;
}
function Ai(e, t) {
  const { text: n, quoted: i } = yi(e, t);
  return gn(n, i);
}
function yi(e, t) {
  const n = t === "ja" ? di : ci, [i, o, r] = e.elements, l = [], h = (m) => e.arguments.find((y) => y.name === m)?.value.value, f = (m) => {
    const y = e.arguments.find((b) => b.name === m), A = String(y?.value.value ?? "");
    return y?.language === void 0 || A === "" ? A : (l.push({ text: A, language: y.language }), hn(l.length - 1));
  }, c = h("end"), d = wi(e, c !== void 0), S = n[d];
  if (S !== void 0) {
    const m = {
      a: i ? Ue(i, t) : "",
      b: o ? Ue(o, t) : "",
      // The lower end of a line part of its own confidence argument (AF-GSN-035).
      c: r ? Ue(r, t) : "",
      kindA: At[t][i?.kind ?? "neutral"],
      kindB: At[t][o?.kind ?? "neutral"],
      all: e.elements.map((A) => Ue(A, t)).join(yt[t]),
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
      problem: ni(String(h("problem") ?? "")),
      // The agent that filed it, if one did (FI5).
      // One with no name, which the core stamps blank (#965), as one.
      client: String(h("client") ?? "").trim() === "" ? fi[t] : String(h("client")),
      // An away element's own texts that differ (AF-GSN-015).
      differs: pi(String(h("differs") ?? ""), t),
      // The module that does not publish what an away element cites (AF-GSN-016).
      module: String(h("module") ?? ""),
      // The contract module whose top away goal cites a supported goal (AF-GSN-026).
      contract: String(h("contract") ?? ""),
      // A pattern's token, and the tokens a concrete node uses (AF-GSN-027 to 029).
      token: String(h("token") ?? ""),
      // The branch a location of a piece of evidence is on (EV.8, #998).
      branch: String(h("branch") ?? ""),
      tokens: String(h("tokens") ?? "").split(" {").map((A, b) => b === 0 ? A : `{${A}`).join(yt[t]),
      // What the pattern lacks (AF-GSN-031, AF-GSN-032).
      topic: gi[t][String(h("topic") ?? "")] ?? String(h("topic") ?? "")
    }, y = S.replace(/\{(\w+)\}/g, (A, b) => m[b] ?? `{${b}}`);
    return e.code.startsWith("SACM-") && e.code !== "SACM-SEC-004" ? { text: en(gn(y, l), e), quoted: [] } : { text: y, quoted: l };
  }
  return { text: en(ui[t], e), quoted: [] };
}
function wi(e, t) {
  const n = e.elements.length > 1;
  return (e.code === "AF-GSN-001" || e.code === "AF-GSN-025") && !n ? `${e.code}-self` : e.code === "AF-GSN-007" && n ? "AF-GSN-007-many" : e.code === "AF-GSN-027" && n ? "AF-GSN-027-many" : e.code === "AF-GSN-033" && e.arguments.some((i) => i.name === "tokens" && String(i.value.value).includes(" {")) ? "AF-GSN-033-many" : e.code === "AF-GSN-030" ? e.elements.length === 0 ? "AF-GSN-030-none" : n ? "AF-GSN-030-many" : e.code : e.code === "AF-GSN-034" && e.arguments.some((i) => i.name === "line") ? n ? "AF-GSN-034-line" : "AF-GSN-034-challenge" : e.code === "AF-VIEW-009" && t ? "AF-VIEW-009-end" : e.code === "AF-REG-003" && !e.arguments.some((i) => i.name === "name") ? "AF-REG-003-id" : e.code === "check-evidence-state-fixed" && e.arguments.some((i) => i.name === "branch") ? "check-evidence-state-fixed-branch" : (e.code === "AF-REVIEW-101" || e.code === "AF-REVIEW-102") && e.arguments.some((i) => i.name === "client") ? `${e.code}-agent` : e.code;
}
function en(e, t) {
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
const Fi = /* @__PURE__ */ new Set(["aria-labelledby", "aria-describedby"]);
function wt(e, t, n) {
  if (!Mi(t.name)) return null;
  const i = e.createElementNS(Si, t.name);
  for (const [o, r] of Object.entries(t.attributes))
    xi(o) && (o === "id" ? i.setAttribute("id", n + r) : Fi.has(o) ? i.setAttribute(o, r.split(/\s+/).filter(Boolean).map((l) => n + l).join(" ")) : o.startsWith("xml:") ? i.setAttributeNS(bi, o, r) : i.setAttribute(o, r));
  for (const o of t.children)
    if (typeof o == "string") i.append(e.createTextNode(o));
    else {
      const r = wt(e, o, n);
      r && i.append(r);
    }
  return i;
}
const Ei = /* @__PURE__ */ new Set(["https:", "http:", "mailto:"]);
function Ni(e) {
  if (e === "" || /[\u0000-\u0020\u007f-\u009f\u00a0\u1680\u2000-\u200f\u2028-\u202f\u205f-\u206f\u3000\ufeff\\]/.test(e)) return null;
  let t;
  try {
    t = new URL(e);
  } catch {
    return null;
  }
  return !Ei.has(t.protocol) || !e.startsWith(t.protocol) ? null : t.protocol === "mailto:" ? t.pathname !== "" ? t.href : null : !e.startsWith(`${t.protocol}//`) || t.hostname === "" || t.username !== "" || t.password !== "" ? null : t.href;
}
function ki(e, t) {
  const n = Ni(t);
  if (n === null) {
    const o = e.createElement("span");
    return o.className = "afv-location afv-reader-text", o.textContent = t, o;
  }
  const i = e.createElement("a");
  return i.className = "afv-location afv-reader-text", i.href = n, i.rel = "noopener noreferrer", n.startsWith("mailto:") || (i.target = "_blank"), i.textContent = t, i;
}
function tn(e, t) {
  const n = e.length;
  let i = 0;
  for (let l = 0; l < n; l += 1) {
    const h = e[l], f = e[(l + 1) % n];
    i += h.x * f.y - f.x * h.y;
  }
  const o = i >= 0 ? 1 : -1, r = e.map((l, h) => {
    const f = e[(h + 1) % n], c = Math.hypot(f.x - l.x, f.y - l.y) || 1, d = { x: (f.y - l.y) / c * o, y: -(f.x - l.x) / c * o };
    return { a: { x: l.x + d.x * t, y: l.y + d.y * t }, b: { x: f.x + d.x * t, y: f.y + d.y * t } };
  });
  return r.map((l, h) => {
    const f = r[(h + n - 1) % n], c = { x: f.b.x - f.a.x, y: f.b.y - f.a.y }, d = { x: l.b.x - l.a.x, y: l.b.y - l.a.y }, S = c.x * d.y - c.y * d.x;
    if (Math.abs(S) < 1e-9) return l.a;
    const m = ((l.a.x - f.a.x) * d.y - (l.a.y - f.a.y) * d.x) / S;
    return { x: f.a.x + c.x * m, y: f.a.y + c.y * m };
  });
}
function Gi(e) {
  return (Math.max(1, e) / 2 + 1 + 0.5) / e;
}
const St = { width: 2, gap: 2 }, nn = 8, x = (e) => String(Math.round(e * 1e3) / 1e3), pn = (e) => e.trim().split(/\s+/).map((t) => t.split(",").map(Number)).map(([t, n]) => ({ x: t, y: n })), an = (e) => e.map((t) => `${x(t.x)},${x(t.y)}`).join(" ");
function $e(e, t, n) {
  return e * n > nn && t * n > nn;
}
function Ci(e, t, n) {
  let [i, o, r, l] = [e[0], e[1], e[0] + e[2], e[1] + e[3]], h = Math.max(1, n) / 2;
  for (const c of t)
    if (!(!c.ring || c.tag !== "polygon")) {
      for (const d of pn(c.attributes.points))
        i = Math.min(i, d.x), o = Math.min(o, d.y), r = Math.max(r, d.x), l = Math.max(l, d.y);
      h = Math.max(h, St.width / 2);
    }
  const f = (h + 3 + 1) / n;
  return [i - f, o - f, r - i + 2 * f, l - o + 2 * f];
}
function Ii(e, t, n, i) {
  if (e !== "rect" && e !== "ellipse" && e !== "polygon" && e !== "path") return [];
  const o = (d) => Number(t(d) ?? "NaN"), r = e === "rect" ? ["x", "y", "width", "height", "rx", "ry"] : e === "ellipse" ? ["cx", "cy", "rx", "ry"] : e === "polygon" ? ["points"] : ["d"], l = { tag: e, attributes: {} };
  for (const d of r) {
    const S = t(d);
    S !== null && (l.attributes[d] = S);
  }
  const h = n.split(/\s+/), f = Gi(i);
  if (e === "polygon") {
    const d = pn(t("points") ?? "");
    if (d.length < 3 || d.some((y) => !Number.isFinite(y.x) || !Number.isFinite(y.y))) return [l];
    if (h.includes("af-choice")) {
      const y = (Math.max(1, i) / 2 + St.gap + St.width / 2) / i;
      return [{ tag: "polygon", attributes: { points: an(tn(d, y)) }, ring: !0 }];
    }
    const S = d.map((y) => y.x), m = d.map((y) => y.y);
    return $e(Math.max(...S) - Math.min(...S), Math.max(...m) - Math.min(...m), i) ? [l, { tag: "polygon", attributes: { points: an(tn(d, -f)) } }] : [{ ...l, heavy: !0 }];
  }
  if (e === "rect") {
    const [d, S, m, y] = ["x", "y", "width", "height"].map(o), A = h.includes("af-neutral");
    if (![d, S, m, y].every(Number.isFinite)) return [];
    if (!$e(m, y, i)) return [{ ...l, heavy: !0, ...A ? { dashed: !0 } : {} }];
    const b = { tag: "rect", attributes: { x: x(d + f), y: x(S + f), width: x(m - 2 * f), height: x(y - 2 * f) } }, E = o("rx");
    if (Number.isFinite(E)) {
      const L = o("ry");
      b.attributes.rx = x(Math.max(0, E - f)), b.attributes.ry = x(Math.max(0, (Number.isFinite(L) ? L : E) - f));
    }
    return A ? [{ ...b, dashed: !0 }] : [l, b];
  }
  if (e === "ellipse") {
    const [d, S, m, y] = ["cx", "cy", "rx", "ry"].map(o);
    return [d, S, m, y].every(Number.isFinite) ? $e(2 * m, 2 * y, i) ? [l, { tag: "ellipse", attributes: { cx: x(d), cy: x(S), rx: x(m - f), ry: x(y - f) } }] : [{ ...l, heavy: !0 }] : [];
  }
  const c = $i(t("d") ?? "", f, i);
  return c ? [l, { tag: "path", attributes: { d: c } }] : [{ ...l, heavy: !0 }];
}
function $i(e, t, n) {
  const i = (e.match(/-?\d+(?:\.\d+)?(?:e-?\d+)?/gi) ?? []).map(Number), o = (e.match(/A/gi) ?? []).length;
  if (o === 2 && i.length === 22) {
    const [r, l, h, f, c] = [i[0], i[2], i[8], i[16], i[19]];
    if (!$e(f - r, c - h, n)) return null;
    const [d, S, m, y] = [r + t, h + t, f - t, c - t], A = Math.max(0, l - t);
    return `M${x(d)},${x(S + A)}A${x(A)},${x(A)} 0 0 1 ${x(d + A)},${x(S)}L${x(m - A)},${x(S)}A${x(A)},${x(A)} 0 0 1 ${x(m)},${x(S + A)}L${x(m)},${x(y)}L${x(d)},${x(y)}Z`;
  }
  if (o === 1 && i.length === 13) {
    const [r, l, h, f, c] = [i[0], i[1], i[3], i[7], i[10]];
    if (!$e(f - r, c - (l - h), n)) return null;
    const [d, S, m] = [r + t, f - t, c - t], y = Math.max(0, h - t);
    return `M${x(d)},${x(l)}A${x((S - d) / 2)},${x(y)} 0 0 1 ${x(S)},${x(l)}L${x(S)},${x(m)}L${x(d)},${x(m)}Z`;
  }
  return null;
}
function we(e, t) {
  return !e[t].reference && t + 1 < e.length && e[t + 1].level > e[t].level;
}
function Xe(e, t) {
  for (let n = t - 1; n >= 0; n--) if (e[n].level < e[t].level) return n;
  return null;
}
function xt(e, t) {
  const n = [];
  let i = 1 / 0;
  return e.forEach((o, r) => {
    o.level > i || (i = 1 / 0, n.push(r), t.has(r) && we(e, r) && (i = o.level));
  }), n;
}
function mn(e, t, n) {
  let i = null;
  for (let o = Xe(e, n); o !== null; o = Xe(e, o))
    t.has(o) && (i ??= new Set(t), i.delete(o));
  return i ?? t;
}
function Li(e, t) {
  const n = Xe(e, t), i = e[t].level;
  let o = 0, r = 0;
  for (let l = n === null ? 0 : n + 1; l < e.length && !(n !== null && e[l].level <= e[n].level); l++)
    e[l].level === i && (r += 1, l <= t && (o += 1));
  return { position: o, size: r };
}
function Ri(e) {
  return ["ArrowDown", "ArrowUp", "ArrowRight", "ArrowLeft", "Home", "End"].includes(e);
}
function Ti(e, t, n, i) {
  const o = mn(e, t, n), r = xt(e, o), l = r.indexOf(n);
  switch (i) {
    case "ArrowDown":
      return { at: r[Math.min(l + 1, r.length - 1)] ?? n, folded: o };
    case "ArrowUp":
      return { at: r[Math.max(l - 1, 0)] ?? n, folded: o };
    case "Home":
      return { at: r[0] ?? n, folded: o };
    case "End":
      return { at: r[r.length - 1] ?? n, folded: o };
    case "ArrowRight": {
      if (!we(e, n)) return { at: n, folded: o };
      if (o.has(n)) {
        const h = new Set(o);
        return h.delete(n), { at: n, folded: h };
      }
      return { at: n + 1, folded: o };
    }
    case "ArrowLeft":
      return we(e, n) && !o.has(n) ? { at: n, folded: new Set(o).add(n) } : { at: Xe(e, n) ?? n, folded: o };
  }
}
function Vi(e, t, n) {
  const i = e.findIndex((o) => o.node === n && !o.reference);
  return i < 0 ? null : { row: i, folded: mn(e, t, i) };
}
function Wi(e, t, n, i) {
  if (!we(e, n)) return { at: i, folded: t };
  const o = new Set(t);
  return o.has(n) ? o.delete(n) : o.add(n), { at: i >= 0 && !xt(e, o).includes(i) ? n : i, folded: o };
}
const Di = 0.05, Oi = 4, He = 1.25, ze = 0.2;
function ut(e, t, n = 16) {
  const [i, o, r, l] = e, h = { width: Math.max(1, t.width - 2 * n), height: Math.max(1, t.height - 2 * n) }, f = Math.min(h.width / Math.max(1, r), h.height / Math.max(1, l), 1);
  return {
    x: i + r / 2 - t.width / 2 / f,
    y: o + l / 2 - t.height / 2 / f,
    scale: f
  };
}
function Ce(e, t, n) {
  const i = Math.min(Oi, Math.max(Math.min(Di, e.scale), e.scale * t)), o = e.x + n.x / e.scale, r = e.y + n.y / e.scale;
  return { x: o - n.x / i, y: r - n.y / i, scale: i };
}
function Je(e, t, n) {
  return { ...e, x: e.x - t / e.scale, y: e.y - n / e.scale };
}
function on(e, t, n, i = 24) {
  const [o, r, l, h] = t, f = i / e.scale, c = n.width / e.scale, d = n.height / e.scale, S = (m, y, A, b) => y + 2 * f > b ? m + y / 2 - b / 2 : m - f < A ? m - f : m + y + f > A + b ? m + y + f - b : A;
  return { ...e, x: S(o, l, e.x, c), y: S(r, h, e.y, d) };
}
const Pi = (e) => Math.round(e * 100) / 100;
function ji(e, t) {
  return [e.x, e.y, t.width / e.scale, t.height / e.scale].map(Pi).join(" ");
}
const Bi = {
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
  return Mt(e) === "ja" ? An : Bi;
}
function Mt(e) {
  return e.toLowerCase().split("-")[0] === "ja" ? "ja" : "en";
}
function re(e, t) {
  return e.replace(/\{(\w+)\}/g, (n, i) => i in t ? String(t[i]) : n);
}
function bt(e, t) {
  const n = e[t.kind] ?? e.neutral;
  return t.away ? re(e.away, { kind: e === An ? n : n.toLowerCase() }) : n;
}
function Ui(e, t, n = null) {
  const i = [
    t.defeated ? e.defeated : null,
    t.undeveloped ? e.undeveloped : null,
    t.supportedByContract ? e.supportedByContract : null,
    t.uninstantiated ? e.uninstantiated : null,
    n === "error" ? e.error : n === "warning" ? e.warning : null
  ].filter(Boolean), o = bt(e, t);
  return i.length > 0 ? `${o} (${i.join(e.listSeparator)})` : o;
}
function Hi(e) {
  if (e.label !== void 0) return e.label;
  const n = (e.name && e.name.trim() !== "" && e.name.trim() !== e.identifier.trim() ? e.name : null) || e.statement || "";
  return n.trim() === e.identifier.trim() ? "" : n;
}
function zi(e, t, n) {
  const i = (f) => f.charAt(0).toUpperCase() + f.slice(1), o = e, r = o[`legend${i(t)}`], l = o[`legend${i(t)}Meaning`], h = o[`legendGroup${i(n)}`];
  return r && l && h ? { name: r, meaning: l, group: h } : null;
}
const _ = "http://www.w3.org/2000/svg", Ji = 4, qi = 300, _i = 300;
function p(e, t, n, i) {
  const o = e.createElement(t);
  return n && (o.className = n), i !== void 0 && (o.textContent = i), o;
}
function X(e, t, n, i) {
  const o = p(e, "button", `afv-button ${i}`, n);
  return o.type = "button", o.setAttribute("aria-label", t), o.title = t, o;
}
function rn(e, t, n, i, o) {
  return n.definition ? q(p(e, t, `${i}afv-reader-text`, n.definition), n.definitionLanguage) : p(e, t, `${i}afv-tip-none`, o.noDefinition);
}
function vt(e, t, n) {
  const i = yn(n);
  e.lang = Mt(n);
  const o = t.refused === "version" ? re(i.refusedVersion, { version: t.version }) : t.refused === "load" ? i.refusedLoad : i.refusedFormat;
  e.replaceChildren(p(e.ownerDocument, "p", "afv-refused", o));
}
function Ki(e, t) {
  const n = t.documentElement, i = e.matchMedia?.("(prefers-color-scheme: dark)"), o = /* @__PURE__ */ new Set(), r = () => n.dataset.theme ? n.dataset.theme === "dark" : i?.matches ?? !1;
  return {
    isDark: r,
    toggle: () => {
      n.dataset.theme = r() ? "light" : "dark";
      for (const l of o) l();
    },
    watch: (l) => (o.add(l), i?.addEventListener("change", l), () => {
      o.delete(l), i?.removeEventListener("change", l);
    })
  };
}
function Xi(e, t) {
  return { window: e, document: t, root: t, theme: Ki(e, t) };
}
function sn(e, t) {
  if (t === null || t.trim() === "") return -1;
  const n = t.trim(), i = (r) => r.module !== void 0 && (r.module.identifier === n || r.module.id === n), o = e.findIndex((r) => i(r) && r.architecture !== !0);
  return o >= 0 ? o : e.findIndex(i);
}
function Yi(e, t, n = !1) {
  return e.findIndex((i) => i.module?.id === t && i.architecture === !0 === n);
}
function Zi(e, t) {
  const n = e.map((o, r) => ({ view: o, index: r })).filter(({ view: o }) => o.nodes.some((r) => r.id === t));
  return (n.find(({ view: o }) => o.module && o.nodes.some((r) => r.id === t && r.opens?.select !== t)) ?? n.find(({ view: o }) => o.module) ?? n[0])?.index ?? -1;
}
function Qi(e, t, n) {
  const i = e.bottom + 6;
  if (i + t <= n - 8) return i;
  const o = e.top - t - 6;
  return o >= 8 ? o : Math.max(8, Math.min(i, n - 8 - t));
}
function ea(e, t, n = Xi(window, document), i = {}) {
  const o = kn(t), r = i.elementId === void 0 ? e.id || "case" : i.elementId;
  let l = {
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
  } }, c = 0, d = !1, S = null;
  const m = (b, E) => {
    if (d) {
      S = [b, E];
      return;
    }
    f.teardown(), b !== c && (h.view = null, h.selected = null), c = b, d = !0;
    try {
      f = ta(e, t, o, b, E, h, n, m, l);
    } finally {
      d = !1;
    }
    const L = S;
    S = null, L && m(...L);
  }, y = sn(o, l.view);
  m(y >= 0 ? y : 0, { select: null, focus: null, follow: !0 });
  const A = (b, E) => Array.isArray(b) && Array.isArray(E) ? b.join(" ") === E.join(" ") : b === E;
  return {
    update(b) {
      const E = l;
      l = { ...l, ...b };
      const L = (H) => H in b && !A(E[H], l[H]);
      if (L("view")) {
        const H = sn(o, l.view);
        m(H >= 0 ? H : 0, { select: null, focus: null, follow: !1 });
        return;
      }
      if (L("outline") && (h.navigatorHidden = null), ["language", "show", "highlight", "outline", "narrowAt", "headings", "wheelMoves", "elementId", "prefix"].some(L) && m(c, { select: h.selected, focus: null, follow: !1, keepView: !0 }), "selected" in b)
        if (l.selected === null)
          h.selected !== null && f.clear();
        else {
          const { nodes: H } = o[c], Te = Le(H, l.selected);
          Te >= 0 && H[Te].id !== h.selected && f.select(l.selected);
        }
    },
    destroy: () => f.teardown()
  };
}
function ta(e, t, n, i, o, r, l, h, f) {
  const { document: c } = l, d = yn(f.language ?? t.language), { elementId: S, prefix: m } = f, y = n[i], A = y.nodes, b = Bn(A, f.show), E = Hn(y.outline, b, A), L = Cn(t), Re = Gn(t).flatMap((a) => {
    const s = zi(d, a.symbol, a.group);
    return s ? [{ ...a, said: s }] : [];
  }), H = Rn(t), Te = Tn(t), Ye = A.map((a) => Vn(a, H, Te)), Ft = Mt(f.language ?? t.language);
  e.lang = Ft;
  const Y = S === null ? null : Pn(S, n), wn = (a) => Y?.write(A[a].id) ?? null, Et = (a, s, u) => p(c, f.headings ? a === 1 ? "h1" : "h2" : "p", s, u), Ze = (a, s = !1) => Yi(n, a, s), Se = [], M = (a, s, u, g) => {
    a.addEventListener(s, u, g), Se.push(() => a.removeEventListener(s, u, g));
  }, Ve = p(c, "header", "afv-bar");
  Ve.setAttribute("part", "toolbar");
  const be = Et(1, "afv-title", "");
  be.id = `${m}title`, be.append(...Kt(y).map((a) => a.language === void 0 ? a.text : q(p(c, "span", "", a.text), a.language)));
  const ve = p(c, "div", "afv-tools");
  ve.setAttribute("role", "group"), ve.setAttribute("aria-label", d.toolbar);
  const de = X(c, d.navigator, d.navigator, "afv-navigator-toggle"), Nt = X(c, d.zoomOut, "−", "afv-zoom-out"), kt = X(c, d.zoomIn, "+", "afv-zoom-in"), Gt = X(c, d.fit, d.fit, "afv-fit"), Ct = p(c, "output", "afv-zoom-level"), It = [
    [d.panLeft, "←", "afv-pan-left", 1, 0],
    [d.panUp, "↑", "afv-pan-up", 0, 1],
    [d.panDown, "↓", "afv-pan-down", 0, -1],
    [d.panRight, "→", "afv-pan-right", -1, 0]
  ].map(([a, s, u, g, w]) => ({ made: X(c, a, s, u), dx: g, dy: w })), Qe = X(c, d.dark, d.dark, "afv-dark"), se = L.length > 0 ? X(c, d.glossary, d.glossary, "afv-glossary-toggle") : null, le = Re.length > 0 ? X(c, d.legend, d.legend, "afv-legend-toggle") : null;
  ve.append(de, ...se ? [se] : [], ...le ? [le] : [], Nt, kt, Gt, Ct, ...It.map((a) => a.made), Qe);
  let ee = null;
  if (n.length > 1) {
    const a = p(c, "label", "afv-view");
    ee = p(c, "select", "afv-view-picker"), ee.id = `${m}view`, a.htmlFor = ee.id, a.append(p(c, "span", "afv-view-label", d.view), ee), n.forEach((s, u) => {
      const g = p(c, "option", "", s.title), [w, ...v] = Kt(s);
      v.length === 0 && q(g, w.language), g.value = String(u), g.selected = u === i, ee.append(g);
    }), Ve.append(be, a, ve);
  } else Ve.append(be, ve);
  const ue = p(c, "div", "afv-body"), R = p(c, "nav", "afv-navigator");
  R.id = `${m}navigator`, R.setAttribute("part", "outline");
  const We = Et(2, "afv-navigator-title", d.navigator);
  We.id = `${m}navigator-title`, R.setAttribute("aria-labelledby", We.id), de.setAttribute("aria-controls", R.id), de.setAttribute("aria-pressed", "true");
  const Z = p(c, "ul", "afv-tree");
  Z.setAttribute("role", "tree"), Z.setAttribute("aria-labelledby", We.id), R.append(We, Z);
  const N = p(c, "div", "afv-stage");
  N.setAttribute("part", "diagram"), N.tabIndex = 0, N.setAttribute("role", "region"), N.setAttribute("aria-label", d.drawing);
  const z = p(c, "aside", "afv-details");
  z.id = `${m}details`, z.setAttribute("part", "details"), z.setAttribute("aria-label", d.details), z.setAttribute("aria-live", "polite"), z.hidden = !0;
  const fe = p(c, "p", "afv-status");
  fe.setAttribute("role", "status");
  const et = p(c, "p", "afv-hidden-text", d.hint);
  et.id = `${m}hint`, Z.setAttribute("aria-describedby", et.id);
  const tt = p(c, "p", "afv-hidden-text", d.panHint);
  tt.id = `${m}pan-hint`, N.setAttribute("aria-describedby", `${be.id} ${tt.id}`);
  const T = L.length > 0 ? p(c, "section", "afv-glossary") : null;
  T?.setAttribute("part", "glossary");
  const I = Re.length > 0 ? p(c, "section", "afv-legend") : null;
  I?.setAttribute("part", "legend");
  const V = p(c, "div", "afv-tip");
  V.id = `${m}tip`, V.setAttribute("aria-live", "polite"), V.hidden = !0, ue.append(N, z, R, ...T ? [T] : [], ...I ? [I] : []), ue.classList.toggle("afv-has-glossary", T !== null), ue.classList.toggle("afv-has-legend", I !== null), e.replaceChildren(Ve, ue, fe, et, tt, V);
  const U = wt(c, y.drawing, m);
  if (!U)
    return vt(e, { refused: "format" }, f.language ?? t.language), { teardown: () => {
    }, select: () => {
    }, clear: () => {
    } };
  const De = (y.drawing.attributes.viewBox ?? "0 0 1 1").split(/\s+/).map(Number);
  U.setAttribute("width", "100%"), U.setAttribute("height", "100%"), U.setAttribute("preserveAspectRatio", "xMinYMin meet"), N.append(U);
  const he = c.createElementNS(_, "g");
  he.setAttribute("class", "afv-marks"), he.setAttribute("aria-hidden", "true");
  const Sn = new Set(
    f.highlight.flatMap((a) => {
      const s = Le(A, a);
      return s < 0 ? [] : _e(A, s).filter((u) => b[u]);
    })
  );
  for (const a of Sn) {
    const s = c.createElementNS(_, "rect");
    s.setAttribute("class", "afv-highlight");
    const [u, g, w, v] = A[a].bounds;
    s.setAttribute("x", String(u - 6)), s.setAttribute("y", String(g - 6)), s.setAttribute("width", String(w + 12)), s.setAttribute("height", String(v + 12)), he.append(s);
  }
  const Oe = c.createElementNS(_, "g");
  Oe.setAttribute("class", "afv-problem-marks"), Oe.setAttribute("aria-hidden", "true"), A.forEach((a, s) => {
    const { worst: u } = Ye[s];
    !u || !b[s] || !Array.isArray(a.mark) || Oe.append(na(c, a.mark, u));
  }), U.append(Oe);
  const Pe = c.createElementNS(_, "g");
  Pe.setAttribute("aria-hidden", "true"), he.append(Pe);
  const nt = c.createElementNS(_, "g"), xe = c.createElementNS(_, "rect");
  xe.setAttribute("class", "afv-ring afv-hide"), he.append(nt, xe), U.append(he);
  const ge = c.createElementNS(_, "g");
  ge.setAttribute("class", "afv-hits"), ge.setAttribute("aria-hidden", "true");
  const $t = (a, s, u) => {
    const g = c.createElementNS(_, "rect");
    g.setAttribute("class", `afv-hit ${s}`);
    const [w, v, F, $] = a;
    g.setAttribute("x", String(w)), g.setAttribute("y", String(v)), g.setAttribute("width", String(Math.max(0, F))), g.setAttribute("height", String(Math.max(0, $))), Object.assign(g.dataset, u), ge.append(g);
  };
  A.forEach((a, s) => {
    if (b[s]) {
      if (a.opens && Ze(a.opens.package, a.opens.architecture) >= 0)
        for (const u of a.opens.areas ?? []) $t(u, "afv-hit-open", { open: String(s) });
      (a.terms ?? []).forEach((u, g) => {
        L[u.term] && $t(u.area, "afv-hit-term", { termOf: String(s), use: String(g) });
      });
    }
  }), U.append(ge);
  let k = { x: 0, y: 0, scale: 1 }, C = { width: 1, height: 1 }, pe = !0, W = E.length > 0 ? 0 : -1, te = /* @__PURE__ */ new Set(), it = !1, Me = null;
  const Lt = A.map((a) => U.querySelector(`[id="${CSS.escape(m + a.element)}"]`));
  A.forEach((a, s) => {
    const u = Lt[s];
    u && (u.dataset.node = String(s), b[s] || u.classList.add("afv-hide"));
  });
  const at = U.querySelector(".af-edges")?.children ?? null;
  if (at && !b.every(Boolean)) {
    const a = Un(y.edges, at.length, A, b);
    [...at].forEach((s, u) => {
      a[u] || s.classList.add("afv-hide");
    });
  }
  const ne = E.map((a, s) => {
    const u = A[a.node], g = p(c, "li", a.reference ? "afv-row afv-reference" : "afv-row");
    g.setAttribute("role", "treeitem"), g.tabIndex = -1, g.dataset.row = String(s), g.dataset.node = String(a.node);
    const w = Li(E, s);
    g.setAttribute("aria-level", String(a.level)), g.setAttribute("aria-posinset", String(w.position)), g.setAttribute("aria-setsize", String(w.size)), g.setAttribute("aria-selected", "false"), g.style.setProperty("--afv-level", String(a.level));
    const v = p(c, "span", "afv-row-toggle");
    v.setAttribute("aria-hidden", "true");
    const F = Hi(u), $ = q(p(c, "span", "", F), u.labelLanguage), P = p(c, "span", "afv-row-label afv-case-text");
    if (F && (P.title = F), P.append(p(c, "span", "afv-hidden-text", `${Ui(d, u, Ye[a.node].worst)} `)), a.reference) {
      const Q = p(c, "span", "", "↪ ");
      Q.setAttribute("aria-hidden", "true"), P.append(Q, $, p(c, "span", "afv-hidden-text", ` (${d.reference})`));
    } else P.append($);
    return g.append(v, P, p(c, "span", "afv-row-meta af-mono", gt(u))), g;
  });
  Z.append(...ne);
  const ot = (a, s, u) => {
    if (!s) {
      a.classList.add("afv-hide");
      return;
    }
    const [g, w, v, F] = s;
    a.setAttribute("x", String(g - u)), a.setAttribute("y", String(w - u)), a.setAttribute("width", String(v + 2 * u)), a.setAttribute("height", String(F + 2 * u)), a.classList.remove("afv-hide");
  }, je = () => {
    U.setAttribute("viewBox", ji(k, C)), st(), Vt(), Ct.textContent = re(d.zoomLevel, { percent: Math.round(k.scale * 100) });
  }, J = (a, s = !1) => {
    k = a, pe = s, r.view = k, r.fitted = pe, je();
  }, rt = (a) => A[a].bounds;
  let me = null;
  const Rt = (a) => {
    const s = Lt[a]?.querySelector(".af-shape");
    return s ? Ii(s.tagName.toLowerCase(), (u) => s.getAttribute(u), s.getAttribute("class") ?? "", k.scale) : [];
  }, Tt = (a, s) => {
    for (const u of Rt(s)) {
      const g = c.createElementNS(_, u.tag);
      for (const [v, F] of Object.entries(u.attributes)) g.setAttribute(v, F);
      const w = [u.ring || u.heavy ? "afv-selection-heavy" : null, u.dashed ? "afv-selection-dashed" : null].filter(Boolean);
      g.setAttribute("class", ["afv-selection", ...w].join(" ")), a.append(g);
    }
  }, st = () => {
    if (nt.replaceChildren(), Pe.replaceChildren(), me === null) return;
    const a = me;
    Tt(nt, a), A.forEach((s, u) => {
      u !== a && s.id === A[a].id && b[u] && Tt(Pe, u);
    });
  }, Fe = () => {
    const a = new Set(xt(E, te));
    ne.forEach((s, u) => {
      s.hidden = !a.has(u), we(E, u) && s.setAttribute("aria-expanded", String(!te.has(u))), s.tabIndex = u === W ? 0 : -1;
    }), Vt();
  };
  function Vt() {
    if (!it || W < 0) {
      ot(xe, null, 0);
      return;
    }
    const a = E[W].node, s = A[a].id === (me === null ? null : A[me].id) ? Rt(a) : [];
    ot(xe, Ci(rt(a), s, k.scale), 0);
  }
  const Wt = (a) => {
    const s = ne[a];
    if (!s || R.hidden) return;
    const u = R.getBoundingClientRect(), g = s.getBoundingClientRect();
    g.top < u.top ? R.scrollTop -= u.top - g.top + 4 : g.bottom > u.bottom && (R.scrollTop += g.bottom - u.bottom + 4);
  }, ie = (a, s, u, g = "", w) => {
    a.append(p(c, "dt", "", s), q(p(c, "dd", g, u), w));
  }, bn = (a) => {
    const s = A[a], u = p(c, "div", "afv-details-head"), g = p(c, "h2", "afv-details-title", [bt(d, s), gt(s)].filter(Boolean).join(" ")), w = X(c, d.close, "×", "afv-close");
    w.addEventListener("click", () => Ee(!0)), u.append(g, w);
    const v = p(c, "dl", "afv-details-list");
    if (ie(v, d.kind, bt(d, s)), s.identifier && ie(v, d.identifier, s.identifier, "afv-case-text af-mono"), s.name && ie(v, d.name, s.name, "afv-case-text", s.nameLanguage), s.statement) {
      const D = q(p(c, "dd", "afv-case-text afv-description"), s.statementLanguage);
      for (const j of Dn(s.statement, s.terms)) {
        const Ge = typeof j == "string" ? void 0 : L[j.use.term];
        if (typeof j == "string" || !Ge) {
          D.append(typeof j == "string" ? j : j.text);
          continue;
        }
        const K = p(c, "button", "afv-term", j.text);
        K.type = "button", K.setAttribute("aria-expanded", "false"), K.setAttribute("aria-controls", V.id), K.addEventListener("click", () => G === K ? oe(!1) : lt(Ge, K, K)), K.addEventListener("keydown", (Jt) => {
          Jt.key === "Escape" && G === K && (Jt.stopPropagation(), oe(!0));
        }), D.append(K);
      }
      v.append(p(c, "dt", "", d.statement), D);
    }
    s.away && ie(v, d.module, s.away.module, "afv-case-text"), s.sacm && (ie(v, d.sacmClass, s.sacm.class, "afv-literal"), s.sacm.declaration && ie(v, d.declaration, s.sacm.declaration, "afv-literal"), ie(v, d.sacmId, s.id, "afv-literal"));
    const F = [
      s.defeated === !0 && d.defeated,
      s.undeveloped && d.undeveloped,
      s.supportedByContract && d.supportedByContract,
      s.uninstantiated && d.uninstantiated,
      s.public && d.public
    ].filter(
      (D) => typeof D == "string"
    );
    F.length > 0 && ie(v, d.marks, F.join(d.listSeparator));
    const $ = Array.isArray(s.locationLanguages) ? s.locationLanguages : [], P = (Array.isArray(s.locations) ? s.locations : []).map((D, j) => ({ text: D, language: $[j] })).filter(({ text: D }) => typeof D == "string");
    P.length > 0 && v.append(p(c, "dt", "", d.location));
    for (const { text: D, language: j } of P) {
      const Ge = p(c, "dd", "afv-location-value");
      Ge.append(q(ki(c, D), j)), v.append(Ge);
    }
    const Q = [u, v], Ae = Ye[a];
    Ae.problems.length > 0 && Q.push(ia(c, d, Ft, Ae.problems)), Ae.findings.length > 0 && Q.push(aa(c, d, Ae.findings));
    const ye = s.opens ? Ze(s.opens.package, s.opens.architecture) : -1;
    if (s.opens && ye >= 0) {
      const D = X(c, re(d.openModule, { module: n[ye].module?.identifier ?? "" }), re(d.openModule, { module: n[ye].module?.identifier ?? "" }), "afv-open-module"), j = s.opens.select ?? null;
      D.addEventListener("click", () => h(ye, { select: j, focus: "tree", follow: !1 })), Q.push(D);
    }
    z.replaceChildren(...Q), z.hidden = !1;
  }, Ee = (a) => {
    z.hidden || (oe(!1), z.hidden = !0, a && W >= 0 && ne[W].focus({ preventScroll: !0 }));
  };
  let G = null, Ne = !1, Be = 0;
  const ae = () => {
    l.window.clearTimeout(Be), Be = 0;
  };
  Se.push(ae);
  const lt = (a, s, u, g = !1) => {
    ae(), G && G !== u && G instanceof HTMLElement && G.setAttribute("aria-expanded", "false"), G = u, Ne = g;
    const w = qt(a), F = [q(p(c, "p", "afv-tip-term afv-reader-text", w), _t(a))];
    w !== a.value && F.push(q(p(c, "p", "afv-tip-value afv-reader-text", a.value), pt)), F.push(rn(c, "p", a, "afv-tip-definition ", d)), V.replaceChildren(...F), V.hidden = !1, u instanceof HTMLElement && u.setAttribute("aria-expanded", "true");
    const $ = s.getBoundingClientRect(), P = V.offsetWidth, Q = V.offsetHeight, Ae = l.window.innerWidth, ye = Math.max(8, Math.min($.left, Ae - P - 8)), D = Qi($, Q, l.window.innerHeight);
    V.style.left = `${Math.round(ye)}px`, V.style.top = `${Math.round(D)}px`;
  }, oe = (a) => {
    if (ae(), !G) return;
    const s = G;
    G = null, Ne = !1, V.hidden = !0, V.replaceChildren(), s instanceof HTMLElement && (s.setAttribute("aria-expanded", "false"), a && s.focus());
  }, Dt = (a) => {
    const s = Number(a.dataset.termOf), u = A[s]?.terms?.[Number(a.dataset.use)], g = u ? L[u.term] : void 0;
    return g ? { term: g, node: s } : null;
  };
  M(ge, "pointerover", (a) => {
    const s = a.target.closest?.(".afv-hit-term");
    if (!s || a.pointerType === "touch") return;
    if (G === s) {
      ae();
      return;
    }
    if (G && !Ne) return;
    const u = Dt(s);
    u && (ae(), Be = l.window.setTimeout(() => lt(u.term, s, s, !0), qi));
  });
  const Ot = () => {
    if (!Ne) {
      ae();
      return;
    }
    ae(), Be = l.window.setTimeout(() => oe(!1), _i);
  };
  M(ge, "pointerout", (a) => {
    a.target.closest?.(".afv-hit-term") && Ot();
  }), M(V, "pointerenter", () => {
    Ne && ae();
  }), M(V, "pointerleave", Ot), M(l.document, "keydown", (a) => {
    a.key !== "Escape" || !G || (a.stopPropagation(), oe(G instanceof HTMLElement && l.root.activeElement === G));
  }), M(l.document, "pointerdown", (a) => {
    if (!G) return;
    const s = a.composedPath()[0] ?? a.target;
    V.contains(s) || s === G || G instanceof HTMLElement && G.contains(s) || oe(!1);
  });
  const ce = (a, s = !1, u = !1, g = !1) => {
    if (!b[a]) return;
    r.selected = A[a].id;
    const w = Vi(E, te, Ie(A, a, b));
    if (w && (te = w.folded, s || (W = w.row)), ne.forEach((v, F) => v.setAttribute("aria-selected", String(F === w?.row))), Fe(), w && Wt(w.row), me = a, st(), bn(a), fe.textContent = "", Y && !g) {
      const v = l.window.location, F = wn(a) ?? "";
      v.hash !== F && l.window.history.replaceState(null, "", F || `${v.pathname}${v.search}`);
    }
    u && f.onSelect?.({ node: A[a], name: jn(A, a), view: y }), l.window.requestAnimationFrame(() => {
      ke(), J(on(k, rt(a), C));
    });
  }, vn = (a) => {
    W = a, Fe(), ne[a].focus({ preventScroll: !0 }), Wt(a), J(on(k, rt(E[a].node), C));
  };
  M(Z, "keydown", (a) => {
    if (!(W < 0))
      if (Ri(a.key)) {
        a.preventDefault();
        const s = Ti(E, te, W, a.key);
        te = s.folded, vn(s.at);
      } else a.key === "Enter" || a.key === " " ? (a.preventDefault(), ce(E[W].node, !0, !0)) : a.key === "Escape" && (G ? oe(!1) : Ee(!0));
  }), M(Z, "click", (a) => {
    const s = a.target.closest?.("[role=treeitem]");
    if (!s) return;
    const u = Number(s.dataset.row);
    if (a.target.closest(".afv-row-toggle") && we(E, u)) {
      const g = Wi(E, te, u, W);
      te = g.folded, W = g.at, Fe();
      return;
    }
    W = u, s.focus({ preventScroll: !0 }), ce(E[u].node, !0, !0);
  }), M(Z, "focusin", (a) => {
    it = !0;
    const s = a.target.closest?.("[role=treeitem]");
    s && (W = Number(s.dataset.row)), Fe();
  }), M(Z, "focusout", () => {
    it = !1, ot(xe, null, 0);
  }), M(N, "keydown", (a) => {
    if (a.target !== N) return;
    const u = { ArrowLeft: [1, 0], ArrowRight: [-1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }[a.key];
    u ? (a.preventDefault(), J(Je(k, u[0] * C.width * ze, u[1] * C.height * ze))) : a.key === "+" || a.key === "=" ? J(Ce(k, He, { x: C.width / 2, y: C.height / 2 })) : a.key === "-" ? J(Ce(k, 1 / He, { x: C.width / 2, y: C.height / 2 })) : a.key === "Escape" && (G ? oe(!1) : Ee(!1));
  }), M(z, "keydown", (a) => {
    a.key === "Escape" && !G && Ee(!0);
  });
  let O = null;
  M(N, "pointerdown", (a) => {
    a.button === 0 && (O = { id: a.pointerId, x: a.clientX, y: a.clientY, dragging: !1 });
  }), M(N, "pointermove", (a) => {
    if (!O || O.id !== a.pointerId) return;
    const s = a.clientX - O.x, u = a.clientY - O.y;
    !O.dragging && Math.hypot(s, u) < Ji || (O.dragging || (O.dragging = !0, N.setPointerCapture?.(a.pointerId), N.classList.add("afv-dragging")), J(Je(k, s, u)), O.x = a.clientX, O.y = a.clientY);
  });
  const Pt = (a) => {
    if (!O || O.id !== a.pointerId) return;
    const s = O.dragging;
    if (O = null, N.classList.remove("afv-dragging"), s || a.type === "pointercancel") return;
    const u = a.target, g = u.closest?.(".afv-hit-open");
    if (g) {
      const $ = A[Number(g.dataset.open)]?.opens, P = $ ? Ze($.package, $.architecture) : -1;
      if ($ && P >= 0) {
        h(P, { select: $.select ?? null, focus: "tree", follow: !1 });
        return;
      }
    }
    const w = u.closest?.(".afv-hit-term"), v = w ? Dt(w) : null;
    if (w && v) {
      ce(v.node, !1, !0), lt(v.term, w, w);
      return;
    }
    const F = u.closest?.("[data-node]");
    F && ce(Number(F.dataset.node), !1, !0);
  };
  M(N, "pointerup", Pt), M(N, "pointercancel", Pt), M(
    N,
    "wheel",
    (a) => {
      if (!(a.ctrlKey || a.metaKey) && (!f.wheelMoves || ue.scrollHeight > ue.clientHeight)) return;
      a.preventDefault();
      const u = N.getBoundingClientRect(), g = a.deltaMode === 1 ? 16 : a.deltaMode === 2 ? C.height : 1, w = qn(a, r.wheel, a.timeStamp);
      r.wheel = _n(a, w, a.timeStamp, r.wheel);
      const v = Kn(a, w, g);
      J(
        v.kind === "zoom" ? Ce(k, v.factor, { x: a.clientX - u.left, y: a.clientY - u.top }) : Je(k, v.dx, v.dy)
      );
    },
    { passive: !1 }
  );
  const jt = () => ({ x: C.width / 2, y: C.height / 2 });
  M(kt, "click", () => J(Ce(k, He, jt()))), M(Nt, "click", () => J(Ce(k, 1 / He, jt()))), M(Gt, "click", () => J(ut(De, C), !0));
  for (const a of It)
    M(a.made, "click", () => J(Je(k, a.dx * C.width * ze, a.dy * C.height * ze)));
  if (M(de, "click", () => {
    R.hidden = !R.hidden, r.navigatorHidden = R.hidden, de.setAttribute("aria-pressed", String(!R.hidden)), l.window.requestAnimationFrame(() => ke());
  }), R.hidden = r.navigatorHidden ?? f.outline === "none", de.setAttribute("aria-pressed", String(!R.hidden)), se && T && (T.id = `${m}glossary`, se.setAttribute("aria-controls", T.id), T.hidden = r.glossaryHidden, se.setAttribute("aria-pressed", String(!T.hidden)), M(se, "click", () => {
    T.hidden = !T.hidden, r.glossaryHidden = T.hidden, se.setAttribute("aria-pressed", String(!T.hidden)), l.window.requestAnimationFrame(() => ke());
  })), le && I && (I.id = `${m}legend`, le.setAttribute("aria-controls", I.id), I.hidden = r.legendHidden, le.setAttribute("aria-pressed", String(!I.hidden)), M(le, "click", () => {
    I.hidden = !I.hidden, r.legendHidden = I.hidden, le.setAttribute("aria-pressed", String(!I.hidden)), l.window.requestAnimationFrame(() => ke());
  })), ee) {
    const a = ee;
    M(a, "change", () => {
      const s = Number(a.value);
      s === i || !n[s] || h(s, { select: null, focus: "picker", follow: !1 });
    });
  }
  const ct = () => Qe.setAttribute("aria-pressed", String(l.theme.isDark()));
  if (M(Qe, "click", () => {
    l.theme.toggle(), ct();
  }), Se.push(l.theme.watch(ct)), ct(), T) {
    const a = p(c, "h2", "afv-glossary-title", d.glossary);
    a.id = `${m}glossary-title`, T.setAttribute("aria-labelledby", a.id);
    const s = p(c, "dl", "afv-glossary-list");
    for (const u of L) {
      const g = qt(u), w = p(c, "dt", "afv-glossary-term afv-reader-text");
      w.append(q(p(c, "span", "", g), _t(u))), g !== u.value && w.append(" ", q(p(c, "span", "afv-glossary-value", `(${u.value})`), pt)), s.append(w, rn(c, "dd", u, "", d));
    }
    T.append(a, s);
  }
  if (I) {
    const a = p(c, "h2", "afv-legend-title", d.legend);
    a.id = `${m}legend-title`, I.setAttribute("aria-labelledby", a.id), I.tabIndex = 0, I.append(a);
    let s = null, u = "";
    for (const g of Re) {
      (!s || g.group !== u) && (u = g.group, s = p(c, "ul", "afv-legend-list"), I.append(p(c, "h3", "afv-legend-group", g.said.group), s));
      const w = p(c, "li", "afv-legend-entry");
      w.dataset.symbol = g.symbol;
      const v = p(c, "div", "afv-legend-picture"), F = wt(c, g.drawing, `${m}legend-`);
      F && v.append(F);
      const $ = p(c, "div", "afv-legend-words");
      $.append(p(c, "span", "afv-legend-name", g.said.name), p(c, "span", "afv-hidden-text", ": "), p(c, "span", "afv-legend-meaning", g.said.meaning)), w.append(v, $), s.append(w);
    }
  }
  const Bt = () => {
    if (!Y) return;
    const a = Y.read(l.window.location.hash);
    if (a === null) return;
    if (typeof a != "string") {
      fe.textContent = re(d.noSuchNode, { name: a.missing });
      return;
    }
    const s = A.findIndex((g) => g.id === a), u = s < 0 ? s : Ie(A, s, b);
    if (u >= 0 && !b[u]) {
      fe.textContent = re(d.noSuchNode, { name: l.window.location.hash.slice(1) });
      return;
    }
    if (u < 0) {
      const g = Zi(n, a);
      g >= 0 && g !== i && h(g, { select: a, focus: null, follow: !1 });
      return;
    }
    ce(u);
  };
  Y && M(l.window, "hashchange", Bt);
  const Ut = () => e.classList.toggle("afv-below", f.outline === "below" || f.narrowAt !== null && e.clientWidth <= f.narrowAt), ke = () => {
    Ut();
    const a = { width: Math.max(1, N.clientWidth), height: Math.max(1, N.clientHeight) };
    a.width === C.width && a.height === C.height || (C = a, pe && (k = ut(De, C), r.view = k), Me || je());
  }, dt = new ResizeObserver(() => ke());
  dt.observe(N), dt.observe(e), Se.push(() => dt.disconnect()), M(l.window, "beforeprint", () => {
    Me = k;
    const [a, s, u, g] = De;
    U.setAttribute("viewBox", `${a} ${s} ${u} ${g}`);
  }), M(l.window, "afterprint", () => {
    Me && (k = Me), Me = null, je();
  }), Ut(), C = { width: Math.max(1, N.clientWidth), height: Math.max(1, N.clientHeight) };
  const Ht = o.keepView === !0 ? r.view : null;
  pe = Ht === null || r.fitted, k = pe ? ut(De, C) : Ht, r.view = k, r.fitted = pe, je(), Fe();
  const zt = (a) => {
    const s = Le(A, a), u = s < 0 ? s : Ie(A, s, b);
    u >= 0 && ce(u, !1, !1, !0);
  }, xn = Y ? l.window.location.hash : "";
  if (o.follow && Y && Y.read(xn) !== null) Bt();
  else if (o.select !== null) {
    const a = A.findIndex((u) => u.id === o.select), s = a < 0 ? a : Ie(A, a, b);
    s >= 0 && ce(s, !1, !1, o.keepView === !0);
  } else if (o.follow && f.selected !== null) zt(f.selected);
  else if (!o.follow) {
    fe.textContent = "";
    const a = l.window.location;
    Y && a.hash.startsWith(`#${S}.`) && l.window.history.replaceState(null, "", `${a.pathname}${a.search}`);
  }
  return o.focus === "picker" ? ee?.focus() : o.focus === "tree" && W >= 0 && ne[W].focus({ preventScroll: !0 }), {
    teardown: () => {
      for (const a of Se.splice(0)) a();
      e.replaceChildren();
    },
    select: zt,
    clear: () => {
      r.selected = null, ne.forEach((a) => a.setAttribute("aria-selected", "false")), me = null, st(), Ee(!1);
    }
  };
}
function na(e, t, n) {
  const [i, o] = t.map((h) => Number.isFinite(h) ? h : 0), r = e.createElementNS(_, "g");
  r.setAttribute("class", `afv-problem-mark afv-${n}`);
  const l = (h, f) => {
    const c = e.createElementNS(_, h);
    for (const [d, S] of Object.entries(f)) c.setAttribute(d, String(S));
    r.append(c);
  };
  return n === "error" ? (l("circle", { class: "afv-mark-ground", cx: i, cy: o, r: 8 }), l("path", { class: "afv-mark-glyph", d: `M${i - 3.2} ${o - 3.2}L${i + 3.2} ${o + 3.2}M${i + 3.2} ${o - 3.2}L${i - 3.2} ${o + 3.2}` })) : (l("path", { class: "afv-mark-ground", d: `M${i} ${o - 8}L${i + 8.5} ${o + 7}L${i - 8.5} ${o + 7}Z` }), l("path", { class: "afv-mark-glyph", d: `M${i} ${o - 3}L${i} ${o + 1.5}M${i} ${o + 4.2}L${i} ${o + 4.3}` })), r;
}
function ia(e, t, n, i) {
  const o = p(e, "section", "afv-problems"), r = p(e, "ul", "afv-issue-list");
  for (const l of i) {
    const h = p(e, "li", `afv-problem afv-${l.severity}`), f = Ai(
      {
        code: l.code,
        arguments: l.arguments,
        elements: l.elements.map((c) => ({ id: String(c.id), identifier: c.identifier ?? null, kind: c.kind ?? null }))
      },
      n
    );
    h.append(
      p(e, "span", "afv-severity", l.severity === "error" ? t.error : t.warning),
      p(e, "span", "afv-issue-text afv-reader-text", f),
      p(e, "span", "afv-issue-meta afv-literal", [l.code, l.requirement].filter(Boolean).join(" · "))
    ), r.append(h);
  }
  return o.append(p(e, "h3", "afv-section-title", t.problems), r), o;
}
function aa(e, t, n) {
  const i = p(e, "section", "afv-findings"), o = p(e, "ul", "afv-issue-list");
  for (const r of n) {
    const l = p(e, "li", "afv-finding"), h = p(e, "p", "afv-finding-head", re(t.finding, { id: r.id }));
    r.stale === !0 && h.append(" ", p(e, "span", "afv-finding-stale", `(${t.stale})`));
    const f = p(e, "ul", "afv-guidelines");
    for (const c of r.guidelines) {
      if (typeof c?.id != "string") continue;
      const d = p(e, "li", "");
      d.append(p(e, "span", "afv-literal", c.id)), typeof c.title == "string" && c.title !== "" && d.append(" ", p(e, "span", "afv-reader-text", c.title)), f.append(d);
    }
    if (l.append(h, f, p(e, "p", "afv-issue-text afv-reader-text", r.problem)), typeof r.repair == "string" && r.repair !== "") {
      const c = p(e, "dl", "afv-finding-repair");
      c.append(p(e, "dt", "", t.repair), p(e, "dd", "afv-reader-text", r.repair)), l.append(c);
    }
    o.append(l);
  }
  return i.append(p(e, "h3", "afv-section-title", t.findings), o), i;
}
const ln = "af-diagram", oa = ["src", "view", "show", "highlight", "selected", "outline", "theme", "lang"], ra = "af-diagram-1.css";
function sa(e) {
  return typeof e == "string" && e.length < 300 && /\.woff2$/i.test(e) && !/[/\\]/.test(e) && !e.startsWith(".");
}
function la(e, t) {
  return Array.isArray(e.fonts) ? e.fonts.filter((n) => n && ["sans", "sansJp", "mono"].includes(n.family) && (n.weight === 400 || n.weight === 600) && sa(n.file)).map((n) => ({ ...n, url: new URL(encodeURIComponent(n.file), t).href })) : [];
}
const ca = ["'Hiragino Sans'", "'Yu Gothic UI'", "'Noto Sans CJK JP'", "'Noto Sans JP'"];
function da(e) {
  const t = (n) => `'${n}'`;
  return {
    sans: [t(e.sans), t(e.sansJp), "system-ui", ...ca, "sans-serif"].join(","),
    mono: [t(e.mono), t(e.sans), t(e.sansJp), "ui-monospace", "monospace"].join(",")
  };
}
function ua(e) {
  const t = (e ?? "").trim().toLowerCase();
  return t === "below" || t === "none" ? t : "beside";
}
function fa(e) {
  return e === "light" || e === "dark" ? e : null;
}
let ft = null;
const ht = /* @__PURE__ */ new Map(), cn = /* @__PURE__ */ new Map();
let dn = 0, qe = 0;
function ha() {
  return ft ??= fetch(new URL(ra, import.meta.url)).then((e) => {
    if (!e.ok) throw new Error(String(e.status));
    return e.text();
  }).then((e) => {
    const t = new CSSStyleSheet();
    return t.replaceSync(e), t;
  }).catch((e) => {
    throw ft = null, e;
  }), ft;
}
function ga(e) {
  let t = ht.get(e);
  return t || (t = fetch(e, { credentials: "same-origin" }).then((n) => n.ok ? n.text() : Promise.reject(new Error(String(n.status)))).then((n) => Fn(n)), t.catch(() => ht.delete(e)), ht.set(e, t)), t;
}
function pa(e, t) {
  const n = la(t, import.meta.url), i = n.map((r) => `${r.family} ${r.weight} ${r.url}`).join(`
`);
  let o = cn.get(i);
  if (!o) {
    qe += 1;
    const r = { sans: `af-diagram-${qe}-sans`, sansJp: `af-diagram-${qe}-sans-jp`, mono: `af-diagram-${qe}-mono` }, l = n.map((h) => {
      const f = new FontFace(r[h.family], `url("${h.url}") format("woff2")`, { weight: String(h.weight), style: "normal" });
      return e.fonts.add(f), f.load().catch(() => null);
    });
    o = Promise.all(l).then(() => {
      const { sans: h, mono: f } = da(r), c = new CSSStyleSheet();
      return c.replaceSync(`:host{--afv-sans:${h};--afv-mono:${f}}`), c;
    }), cn.set(i, o);
  }
  return o;
}
class ma extends HTMLElement {
  // The id too, which names the element in links (DX21).
  static observedAttributes = [...oa, "id"];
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
      show: this.hasAttribute("show") ? Xt(this.getAttribute("show")) : null,
      highlight: Xt(this.getAttribute("highlight")),
      selected: this.getAttribute("selected"),
      outline: ua(this.getAttribute("outline")),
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
        const i = fa(this.getAttribute("theme"));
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
      const r = new URL(i, o.baseURI).href, [l, h] = await Promise.all([ha(), ga(r)]);
      if (t !== this.#a) return;
      if (this.#i.adoptedStyleSheets = [l], En(h)) {
        vt(this.#t, h, n());
        return;
      }
      const f = await pa(o, h);
      if (t !== this.#a) return;
      this.#i.adoptedStyleSheets = [l, f], this.#e = ea(this.#t, h, this.#f(), this.#c());
    } catch {
      if (t !== this.#a) return;
      vt(this.#t, { refused: "load" }, n());
    }
  }
}
function Aa(e = customElements) {
  return e.get(ln) ? !1 : (e.define(ln, ma), !0);
}
Aa();
export {
  oa as ATTRIBUTES,
  ma as AfDiagram,
  ln as TAG,
  fa as chosenTheme,
  Aa as define,
  la as fontsOf,
  sa as isFontFile,
  ua as outlinePlace,
  da as stacks
};