const De = "af-diagram";
function qt(t) {
  return t.module ? `[${t.module}]${t.identifier}` : t.identifier;
}
const wt = (t) => typeof t == "object" && t !== null && !Array.isArray(t);
function Re(t) {
  let e;
  try {
    e = JSON.parse(t);
  } catch {
    return { refused: "format" };
  }
  return !wt(e) || e.format !== De ? { refused: "format" } : typeof e.version != "number" ? { refused: "format" } : e.version !== 1 ? { refused: "version", version: e.version } : !wt(e.drawing) || !Array.isArray(e.nodes) || !Array.isArray(e.outline) ? { refused: "format" } : e;
}
function Oe(t) {
  return "refused" in t;
}
function He(t) {
  return wt(t) && wt(t.drawing) && Array.isArray(t.nodes) && Array.isArray(t.outline) && typeof t.title == "string";
}
function Be(t) {
  const e = Array.isArray(t.modules) ? t.modules.filter(He) : [];
  return [{ title: t.title, module: t.module, architecture: t.architecture, drawing: t.drawing, nodes: t.nodes, outline: t.outline, edges: t.edges }, ...e];
}
function Pe(t) {
  return Array.isArray(t.glossary) ? t.glossary.filter((e) => wt(e) && typeof e.value == "string") : [];
}
function we(t) {
  return t.name?.trim() || t.value;
}
function je(t, e = []) {
  const i = e.filter((a) => Number.isInteger(a.start) && Number.isInteger(a.end) && a.start >= 0 && a.end > a.start && a.end <= t.length).sort((a, c) => a.start - c.start), o = [];
  let r = 0;
  for (const a of i)
    a.start < r || (a.start > r && o.push(t.slice(r, a.start)), o.push({ use: a, text: t.slice(a.start, a.end) }), r = a.end);
  return r < t.length && o.push(t.slice(r)), o;
}
function ze(t) {
  const e = /* @__PURE__ */ new Set(), i = [];
  for (const o of t)
    for (const r of o.nodes)
      e.has(r.id) || (e.add(r.id), i.push(r));
  return i;
}
function Gt(t, e) {
  if (e === "") return -1;
  const i = t.map((r, a) => ({ node: r, index: a })).filter(({ node: r }) => r.identifier.trim() === e);
  if (i.length === 1) return i[0].index;
  const o = i.filter(({ node: r }) => !r.away);
  return o.length === 1 ? o[0].index : -1;
}
function Fe(t, e) {
  const i = e[0]?.nodes ?? [], o = e.length > 1 ? ze(e) : i, r = (c) => {
    const p = c.startsWith("#") ? c.slice(1) : c, h = `${t}.`;
    if (!p.startsWith(h)) return null;
    let d;
    try {
      d = decodeURIComponent(p.slice(h.length));
    } catch {
      return { missing: p.slice(h.length) };
    }
    const f = Gt(o, d);
    if (f >= 0) return o[f].id;
    const H = Gt(i, d);
    return H >= 0 ? i[H].id : o.find((v) => v.id === d)?.id ?? { missing: d };
  };
  return { read: r, write: (c) => {
    const p = o.find((h) => h.id === c);
    if (!p) return null;
    for (const h of [p.identifier.trim(), c]) {
      if (h === "") continue;
      const d = `#${t}.${encodeURIComponent(h)}`;
      if (r(d) === c) return d;
    }
    return null;
  } };
}
function Tt(t, e) {
  const i = e.trim();
  if (i === "") return -1;
  const o = Gt(t, i);
  if (o >= 0) return o;
  const r = t.findIndex((a) => a.module !== void 0 && qt(a) === i);
  return r >= 0 ? r : t.findIndex((a) => a.id === i);
}
function Ue(t, e) {
  const i = t[e], o = i.identifier.trim();
  return o !== "" && Tt(t, o) === e ? o : i.id;
}
function be(t) {
  return (t ?? "").split(/[\s,]+/).filter(Boolean);
}
function We(t, e) {
  if (e === null) return t.map(() => !0);
  const i = t.map(() => !1);
  for (const o of e) {
    const r = Tt(t, o);
    r >= 0 && (i[r] = !0);
  }
  return i;
}
function Ve(t, e, i, o) {
  if (!Array.isArray(t) || t.length !== e) return Array.from({ length: e }, () => !0);
  const r = new Map(i.map((c, p) => [c.id, o[p]])), a = t.map((c) => !c.toRelationship && r.get(c.from) === !0 && r.get(c.to) === !0);
  for (let c = !0; c; ) {
    c = !1;
    const p = new Set(t.filter((h, d) => a[d]).map((h) => h.relationship));
    t.forEach((h, d) => {
      a[d] || !h.toRelationship || r.get(h.from) === !0 && p.has(h.to) && (a[d] = !0, c = !0);
    });
  }
  return a;
}
function _e(t, e) {
  if (e.every(Boolean)) return [...t];
  const i = [], o = [];
  for (const r of t)
    if (e[r.node]) {
      for (; o.length > 0 && o[o.length - 1] >= r.level; ) o.pop();
      i.push({ ...r, level: o.length + 1 }), o.push(r.level);
    }
  return i;
}
const Xe = "http://www.w3.org/2000/svg", Ye = "http://www.w3.org/XML/1998/namespace", qe = /* @__PURE__ */ new Set(["svg", "g", "title", "desc", "rect", "circle", "ellipse", "line", "polyline", "polygon", "path", "text", "tspan"]);
function Ge(t) {
  const e = t.toLowerCase();
  return e.startsWith("on") || e === "style" || e === "href" || e === "xmlns" ? !1 : e.includes(":") ? e === "xml:lang" || e === "xml:space" : /^[a-z][a-z0-9-]*$/.test(e);
}
function Je(t) {
  return qe.has(t);
}
const Ke = /* @__PURE__ */ new Set(["aria-labelledby", "aria-describedby"]);
function ke(t, e, i) {
  if (!Je(e.name)) return null;
  const o = t.createElementNS(Xe, e.name);
  for (const [r, a] of Object.entries(e.attributes))
    Ge(r) && (r === "id" ? o.setAttribute("id", i + a) : Ke.has(r) ? o.setAttribute(r, a.split(/\s+/).filter(Boolean).map((c) => i + c).join(" ")) : r.startsWith("xml:") ? o.setAttributeNS(Ye, r, a) : o.setAttribute(r, a));
  for (const r of e.children)
    if (typeof r == "string") o.append(t.createTextNode(r));
    else {
      const a = ke(t, r, i);
      a && o.append(a);
    }
  return o;
}
function lt(t, e) {
  return !t[e].reference && e + 1 < t.length && t[e + 1].level > t[e].level;
}
function Dt(t, e) {
  for (let i = e - 1; i >= 0; i--) if (t[i].level < t[e].level) return i;
  return null;
}
function Zt(t, e) {
  const i = [];
  let o = 1 / 0;
  return t.forEach((r, a) => {
    r.level > o || (o = 1 / 0, i.push(a), e.has(a) && lt(t, a) && (o = r.level));
  }), i;
}
function Ee(t, e, i) {
  let o = null;
  for (let r = Dt(t, i); r !== null; r = Dt(t, r))
    e.has(r) && (o ??= new Set(e), o.delete(r));
  return o ?? e;
}
function Ze(t, e) {
  const i = Dt(t, e), o = t[e].level;
  let r = 0, a = 0;
  for (let c = i === null ? 0 : i + 1; c < t.length && !(i !== null && t[c].level <= t[i].level); c++)
    t[c].level === o && (a += 1, c <= e && (r += 1));
  return { position: r, size: a };
}
function Qe(t) {
  return ["ArrowDown", "ArrowUp", "ArrowRight", "ArrowLeft", "Home", "End"].includes(t);
}
function tn(t, e, i, o) {
  const r = Ee(t, e, i), a = Zt(t, r), c = a.indexOf(i);
  switch (o) {
    case "ArrowDown":
      return { at: a[Math.min(c + 1, a.length - 1)] ?? i, folded: r };
    case "ArrowUp":
      return { at: a[Math.max(c - 1, 0)] ?? i, folded: r };
    case "Home":
      return { at: a[0] ?? i, folded: r };
    case "End":
      return { at: a[a.length - 1] ?? i, folded: r };
    case "ArrowRight": {
      if (!lt(t, i)) return { at: i, folded: r };
      if (r.has(i)) {
        const p = new Set(r);
        return p.delete(i), { at: i, folded: p };
      }
      return { at: i + 1, folded: r };
    }
    case "ArrowLeft":
      return lt(t, i) && !r.has(i) ? { at: i, folded: new Set(r).add(i) } : { at: Dt(t, i) ?? i, folded: r };
  }
}
function en(t, e, i) {
  const o = t.findIndex((r) => r.node === i && !r.reference);
  return o < 0 ? null : { row: o, folded: Ee(t, e, o) };
}
function nn(t, e, i, o) {
  if (!lt(t, i)) return { at: o, folded: e };
  const r = new Set(e);
  return r.has(i) ? r.delete(i) : r.add(i), { at: o >= 0 && !Zt(t, r).includes(o) ? i : o, folded: r };
}
const rn = 0.05, sn = 4, Lt = 1.25, It = 0.2;
function _t(t, e, i = 16) {
  const [o, r, a, c] = t, p = { width: Math.max(1, e.width - 2 * i), height: Math.max(1, e.height - 2 * i) }, h = Math.min(p.width / Math.max(1, a), p.height / Math.max(1, c), 1);
  return {
    x: o + a / 2 - e.width / 2 / h,
    y: r + c / 2 - e.height / 2 / h,
    scale: h
  };
}
function gt(t, e, i) {
  const o = Math.min(sn, Math.max(Math.min(rn, t.scale), t.scale * e)), r = t.x + i.x / t.scale, a = t.y + i.y / t.scale;
  return { x: r - i.x / o, y: a - i.y / o, scale: o };
}
function $t(t, e, i) {
  return { ...t, x: t.x - e / t.scale, y: t.y - i / t.scale };
}
function ve(t, e, i, o = 24) {
  const [r, a, c, p] = e, h = o / t.scale, d = i.width / t.scale, f = i.height / t.scale, H = (v, I, y, A) => I + 2 * h > A ? v + I / 2 - A / 2 : v - h < y ? v - h : v + I + h > y + A ? v + I + h - A : y;
  return { ...t, x: H(r, c, t.x, d), y: H(a, p, t.y, f) };
}
const on = (t) => Math.round(t * 100) / 100;
function an(t, e) {
  return [t.x, t.y, e.width / t.scale, e.height / t.scale].map(on).join(" ");
}
const ln = {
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
  zoomLevel: "Zoom {percent}%",
  hint: "Arrow keys move between elements; Enter shows the details.",
  panHint: "Arrow keys pan the diagram; + and − zoom.",
  noSuchNode: "This diagram has no element {name}.",
  refusedFormat: "This file does not hold a diagram this viewer can show.",
  refusedVersion: "This diagram is of format version {version}, which this viewer cannot show. Export it again, or open it with the viewer of that version.",
  refusedLoad: "The diagram could not be loaded."
}, Me = {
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
  zoomLevel: "{percent}% 表示",
  hint: "矢印キーで要素を移動し、Enter で詳細を表示します。",
  panHint: "矢印キーでダイアグラムを動かし、+ と − で拡大・縮小します。",
  noSuchNode: "このダイアグラムに要素 {name} はありません。",
  refusedFormat: "このファイルには、このビューアーで表示できるダイアグラムがありません。",
  refusedVersion: "このダイアグラムは形式バージョン {version} で、このビューアーでは表示できません。もう一度書き出すか、そのバージョンのビューアーで開いてください。",
  refusedLoad: "ダイアグラムを読み込めませんでした。"
};
function Ce(t) {
  return t.toLowerCase().split("-")[0] === "ja" ? Me : ln;
}
function Q(t, e) {
  return t.replace(/\{(\w+)\}/g, (i, o) => o in e ? String(e[o]) : i);
}
function Jt(t, e) {
  const i = t[e.kind] ?? t.neutral;
  return e.away ? Q(t.away, { kind: t === Me ? i : i.toLowerCase() }) : i;
}
function cn(t, e) {
  const i = [
    e.undeveloped ? t.undeveloped : null,
    e.supportedByContract ? t.supportedByContract : null,
    e.uninstantiated ? t.uninstantiated : null
  ].filter(Boolean), o = Jt(t, e);
  return i.length > 0 ? `${o} (${i.join(", ")})` : o;
}
function dn(t) {
  if (t.label !== void 0) return t.label;
  const i = (t.name && t.name.trim() !== "" && t.name.trim() !== t.identifier.trim() ? t.name : null) || t.statement || "";
  return i.trim() === t.identifier.trim() ? "" : i;
}
const at = "http://www.w3.org/2000/svg", un = 4, fn = 300, hn = 300;
function m(t, e, i, o) {
  const r = t.createElement(e);
  return i && (r.className = i), o !== void 0 && (r.textContent = o), r;
}
function X(t, e, i, o) {
  const r = m(t, "button", `afv-button ${o}`, i);
  return r.type = "button", r.setAttribute("aria-label", e), r.title = e, r;
}
function Kt(t, e, i) {
  const o = Ce(i), r = e.refused === "version" ? Q(o.refusedVersion, { version: e.version }) : e.refused === "load" ? o.refusedLoad : o.refusedFormat;
  t.replaceChildren(m(t.ownerDocument, "p", "afv-refused", r));
}
function mn(t, e) {
  const i = e.documentElement, o = t.matchMedia?.("(prefers-color-scheme: dark)"), r = /* @__PURE__ */ new Set(), a = () => i.dataset.theme ? i.dataset.theme === "dark" : o?.matches ?? !1;
  return {
    isDark: a,
    toggle: () => {
      i.dataset.theme = a() ? "light" : "dark";
      for (const c of r) c();
    },
    watch: (c) => (r.add(c), o?.addEventListener("change", c), () => {
      r.delete(c), o?.removeEventListener("change", c);
    })
  };
}
function pn(t, e) {
  return { window: t, document: e, root: e, theme: mn(t, e) };
}
function ye(t, e) {
  if (e === null || e.trim() === "") return -1;
  const i = e.trim(), o = (a) => a.module !== void 0 && (a.module.identifier === i || a.module.id === i), r = t.findIndex((a) => o(a) && a.architecture !== !0);
  return r >= 0 ? r : t.findIndex(o);
}
function gn(t, e, i = !1) {
  return t.findIndex((o) => o.module?.id === e && o.architecture === !0 === i);
}
function wn(t, e) {
  const i = t.map((r, a) => ({ view: r, index: a })).filter(({ view: r }) => r.nodes.some((a) => a.id === e));
  return (i.find(({ view: r }) => r.module && r.nodes.some((a) => a.id === e && a.opens?.select !== e)) ?? i.find(({ view: r }) => r.module) ?? i[0])?.index ?? -1;
}
function bn(t, e, i) {
  const o = t.bottom + 6;
  if (o + e <= i - 8) return o;
  const r = t.top - e - 6;
  return r >= 8 ? r : Math.max(8, Math.min(o, i - 8 - e));
}
function vn(t, e, i = pn(window, document), o = {}) {
  const r = Be(e), a = o.elementId === void 0 ? t.id || "case" : o.elementId;
  let c = {
    elementId: a,
    prefix: `${a ?? "case"}-`,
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
    ...o
  };
  const p = { navigatorHidden: null, glossaryHidden: !1, view: null, fitted: !0, selected: null };
  let h = { teardown: () => {
  }, select: () => {
  } }, d = 0, f = !1, H = null;
  const v = (A, x) => {
    if (f) {
      H = [A, x];
      return;
    }
    h.teardown(), A !== d && (p.view = null, p.selected = null), d = A, f = !0;
    try {
      h = yn(t, e, r, A, x, p, i, v, c);
    } finally {
      f = !1;
    }
    const R = H;
    H = null, R && v(...R);
  }, I = ye(r, c.view);
  v(I >= 0 ? I : 0, { select: null, focus: null, follow: !0 });
  const y = (A, x) => Array.isArray(A) && Array.isArray(x) ? A.join(" ") === x.join(" ") : A === x;
  return {
    update(A) {
      const x = c;
      c = { ...c, ...A };
      const R = (Y) => Y in A && !y(x[Y], c[Y]);
      if (R("view")) {
        const Y = ye(r, c.view);
        v(Y >= 0 ? Y : 0, { select: null, focus: null, follow: !1 });
        return;
      }
      R("outline") && (p.navigatorHidden = null), ["language", "show", "highlight", "outline", "narrowAt", "headings", "wheelPans", "elementId", "prefix"].some(R) && v(d, { select: p.selected, focus: null, follow: !1, keepView: !0 }), R("selected") && c.selected !== null && h.select(c.selected);
    },
    destroy: () => h.teardown()
  };
}
function yn(t, e, i, o, r, a, c, p, h) {
  const { document: d } = c, f = Ce(h.language ?? e.language), { elementId: H, prefix: v } = h, I = i[o], y = I.nodes, A = We(y, h.show), x = _e(I.outline, A), R = Pe(e), W = H === null ? null : Fe(H, i), Y = (n) => W?.write(y[n].id) ?? null, Qt = (n, s, l) => m(d, h.headings ? n === 1 ? "h1" : "h2" : "p", s, l), Rt = (n, s = !1) => gn(i, n, s), ct = [], b = (n, s, l, u) => {
    n.addEventListener(s, l, u), ct.push(() => n.removeEventListener(s, l, u));
  }, bt = m(d, "header", "afv-bar");
  bt.setAttribute("part", "toolbar");
  const te = Qt(1, "afv-title", I.title), dt = m(d, "div", "afv-tools");
  dt.setAttribute("role", "group"), dt.setAttribute("aria-label", f.toolbar);
  const it = X(d, f.navigator, f.navigator, "afv-navigator-toggle"), ee = X(d, f.zoomOut, "−", "afv-zoom-out"), ne = X(d, f.zoomIn, "+", "afv-zoom-in"), ie = X(d, f.fit, f.fit, "afv-fit"), re = m(d, "output", "afv-zoom-level"), se = [
    [f.panLeft, "←", "afv-pan-left", 1, 0],
    [f.panUp, "↑", "afv-pan-up", 0, 1],
    [f.panDown, "↓", "afv-pan-down", 0, -1],
    [f.panRight, "→", "afv-pan-right", -1, 0]
  ].map(([n, s, l, u, g]) => ({ made: X(d, n, s, l), dx: u, dy: g })), Ot = X(d, f.dark, f.dark, "afv-dark"), tt = R.length > 0 ? X(d, f.glossary, f.glossary, "afv-glossary-toggle") : null;
  dt.append(it, ...tt ? [tt] : [], ee, ne, ie, re, ...se.map((n) => n.made), Ot);
  let q = null;
  if (i.length > 1) {
    const n = m(d, "label", "afv-view");
    q = m(d, "select", "afv-view-picker"), q.id = `${v}view`, n.htmlFor = q.id, n.append(m(d, "span", "afv-view-label", f.view), q), i.forEach((s, l) => {
      const u = m(d, "option", "", s.title);
      u.value = String(l), u.selected = l === o, q.append(u);
    }), bt.append(te, n, dt);
  } else bt.append(te, dt);
  const ut = m(d, "div", "afv-body"), $ = m(d, "nav", "afv-navigator");
  $.id = `${v}navigator`, $.setAttribute("part", "outline");
  const vt = Qt(2, "afv-navigator-title", f.navigator);
  vt.id = `${v}navigator-title`, $.setAttribute("aria-labelledby", vt.id), it.setAttribute("aria-controls", $.id), it.setAttribute("aria-pressed", "true");
  const _ = m(d, "ul", "afv-tree");
  _.setAttribute("role", "tree"), _.setAttribute("aria-labelledby", vt.id), $.append(vt, _);
  const S = m(d, "div", "afv-stage");
  S.setAttribute("part", "diagram"), S.tabIndex = 0, S.setAttribute("role", "region"), S.setAttribute("aria-label", Q(f.drawing, { title: I.title }));
  const z = m(d, "aside", "afv-details");
  z.id = `${v}details`, z.setAttribute("part", "details"), z.setAttribute("aria-label", f.details), z.setAttribute("aria-live", "polite"), z.hidden = !0;
  const rt = m(d, "p", "afv-status");
  rt.setAttribute("role", "status");
  const Ht = m(d, "p", "afv-hidden-text", f.hint);
  Ht.id = `${v}hint`, _.setAttribute("aria-describedby", Ht.id);
  const Bt = m(d, "p", "afv-hidden-text", f.panHint);
  Bt.id = `${v}pan-hint`, S.setAttribute("aria-describedby", Bt.id);
  const N = R.length > 0 ? m(d, "section", "afv-glossary") : null;
  N?.setAttribute("part", "glossary");
  const T = m(d, "div", "afv-tip");
  T.id = `${v}tip`, T.setAttribute("aria-live", "polite"), T.hidden = !0, ut.append(S, z, $, ...N ? [N] : []), ut.classList.toggle("afv-has-glossary", N !== null), t.replaceChildren(bt, ut, rt, Ht, Bt, T);
  const F = ke(d, I.drawing, v);
  if (!F)
    return Kt(t, { refused: "format" }, h.language ?? e.language), { teardown: () => {
    }, select: () => {
    } };
  const yt = (I.drawing.attributes.viewBox ?? "0 0 1 1").split(/\s+/).map(Number);
  F.setAttribute("width", "100%"), F.setAttribute("height", "100%"), F.setAttribute("preserveAspectRatio", "xMinYMin meet"), S.append(F);
  const ft = d.createElementNS(at, "g");
  ft.setAttribute("class", "afv-marks"), ft.setAttribute("aria-hidden", "true");
  const Le = new Set(h.highlight.map((n) => Tt(y, n)).filter((n) => n >= 0 && A[n]));
  for (const n of Le) {
    const s = d.createElementNS(at, "rect");
    s.setAttribute("class", "afv-highlight");
    const [l, u, g, w] = y[n].bounds;
    s.setAttribute("x", String(l - 6)), s.setAttribute("y", String(u - 6)), s.setAttribute("width", String(g + 12)), s.setAttribute("height", String(w + 12)), ft.append(s);
  }
  const Pt = d.createElementNS(at, "rect");
  Pt.setAttribute("class", "afv-selection afv-hide");
  const At = d.createElementNS(at, "rect");
  At.setAttribute("class", "afv-ring afv-hide"), ft.append(Pt, At), F.append(ft);
  const st = d.createElementNS(at, "g");
  st.setAttribute("class", "afv-hits"), st.setAttribute("aria-hidden", "true");
  const oe = (n, s, l) => {
    const u = d.createElementNS(at, "rect");
    u.setAttribute("class", `afv-hit ${s}`);
    const [g, w, L, C] = n;
    u.setAttribute("x", String(g)), u.setAttribute("y", String(w)), u.setAttribute("width", String(Math.max(0, L))), u.setAttribute("height", String(Math.max(0, C))), Object.assign(u.dataset, l), st.append(u);
  };
  y.forEach((n, s) => {
    if (A[s]) {
      if (n.opens && Rt(n.opens.package, n.opens.architecture) >= 0)
        for (const l of n.opens.areas ?? []) oe(l, "afv-hit-open", { open: String(s) });
      (n.terms ?? []).forEach((l, u) => {
        R[l.term] && oe(l.area, "afv-hit-term", { termOf: String(s), use: String(u) });
      });
    }
  }), F.append(st);
  let E = { x: 0, y: 0, scale: 1 }, M = { width: 1, height: 1 }, ot = !0, D = x.length > 0 ? 0 : -1, G = /* @__PURE__ */ new Set(), jt = !1, ht = null;
  const Ie = y.map((n) => F.querySelector(`[id="${CSS.escape(v + n.element)}"]`));
  y.forEach((n, s) => {
    const l = Ie[s];
    l && (l.dataset.node = String(s), A[s] || l.classList.add("afv-hide"));
  });
  const zt = F.querySelector(".af-edges")?.children ?? null;
  if (zt && !A.every(Boolean)) {
    const n = Ve(I.edges, zt.length, y, A);
    [...zt].forEach((s, l) => {
      n[l] || s.classList.add("afv-hide");
    });
  }
  const et = x.map((n, s) => {
    const l = y[n.node], u = m(d, "li", n.reference ? "afv-row afv-reference" : "afv-row");
    u.setAttribute("role", "treeitem"), u.tabIndex = -1, u.dataset.row = String(s), u.dataset.node = String(n.node);
    const g = Ze(x, s);
    u.setAttribute("aria-level", String(n.level)), u.setAttribute("aria-posinset", String(g.position)), u.setAttribute("aria-setsize", String(g.size)), u.setAttribute("aria-selected", "false"), u.style.setProperty("--afv-level", String(n.level));
    const w = m(d, "span", "afv-row-toggle");
    w.setAttribute("aria-hidden", "true");
    const L = dn(l), C = m(d, "span", "afv-row-label afv-case-text");
    if (L && (C.title = L), C.append(m(d, "span", "afv-hidden-text", `${cn(f, l)} `)), n.reference) {
      const P = m(d, "span", "", "↪ ");
      P.setAttribute("aria-hidden", "true"), C.append(P, L, m(d, "span", "afv-hidden-text", ` (${f.reference})`));
    } else C.append(L);
    return u.append(w, C, m(d, "span", "afv-row-meta af-mono", qt(l))), u;
  });
  _.append(...et);
  const Ft = (n, s, l) => {
    if (!s) {
      n.classList.add("afv-hide");
      return;
    }
    const [u, g, w, L] = s;
    n.setAttribute("x", String(u - l)), n.setAttribute("y", String(g - l)), n.setAttribute("width", String(w + 2 * l)), n.setAttribute("height", String(L + 2 * l)), n.classList.remove("afv-hide");
  }, St = () => {
    F.setAttribute("viewBox", an(E, M)), re.textContent = Q(f.zoomLevel, { percent: Math.round(E.scale * 100) });
  }, B = (n, s = !1) => {
    E = n, ot = s, a.view = E, a.fitted = ot, St();
  }, xt = (n) => y[n].bounds, mt = () => {
    const n = new Set(Zt(x, G));
    et.forEach((s, l) => {
      s.hidden = !n.has(l), lt(x, l) && s.setAttribute("aria-expanded", String(!G.has(l))), s.tabIndex = l === D ? 0 : -1;
    }), Ft(At, jt && D >= 0 ? xt(x[D].node) : null, 5);
  }, ae = (n) => {
    const s = et[n];
    if (!s || $.hidden) return;
    const l = $.getBoundingClientRect(), u = s.getBoundingClientRect();
    u.top < l.top ? $.scrollTop -= l.top - u.top + 4 : u.bottom > l.bottom && ($.scrollTop += u.bottom - l.bottom + 4);
  }, J = (n, s, l, u = "") => {
    n.append(m(d, "dt", "", s), m(d, "dd", u, l));
  }, $e = (n) => {
    const s = y[n], l = m(d, "div", "afv-details-head"), u = m(d, "h2", "afv-details-title", [Jt(f, s), qt(s)].filter(Boolean).join(" ")), g = X(d, f.close, "×", "afv-close");
    g.addEventListener("click", () => kt(!0)), l.append(u, g);
    const w = m(d, "dl", "afv-details-list");
    if (J(w, f.kind, Jt(f, s)), s.identifier && J(w, f.identifier, s.identifier, "afv-case-text af-mono"), s.name && J(w, f.name, s.name, "afv-case-text"), s.statement) {
      const V = m(d, "dd", "afv-case-text afv-description");
      for (const U of je(s.statement, s.terms)) {
        const Ct = typeof U == "string" ? void 0 : R[U.use.term];
        if (typeof U == "string" || !Ct) {
          V.append(typeof U == "string" ? U : U.text);
          continue;
        }
        const j = m(d, "button", "afv-term", U.text);
        j.type = "button", j.setAttribute("aria-expanded", "false"), j.setAttribute("aria-controls", T.id), j.addEventListener("click", () => k === j ? Z(!1) : Ut(Ct, j, j)), j.addEventListener("keydown", (ge) => {
          ge.key === "Escape" && k === j && (ge.stopPropagation(), Z(!0));
        }), V.append(j);
      }
      w.append(m(d, "dt", "", f.statement), V);
    }
    s.away && J(w, f.module, s.away.module, "afv-case-text"), s.sacm && (J(w, f.sacmClass, s.sacm.class, "afv-literal"), s.sacm.declaration && J(w, f.declaration, s.sacm.declaration, "afv-literal"), J(w, f.sacmId, s.id, "afv-literal"));
    const L = [
      s.undeveloped && f.undeveloped,
      s.supportedByContract && f.supportedByContract,
      s.uninstantiated && f.uninstantiated,
      s.public && f.public
    ].filter(
      (V) => typeof V == "string"
    );
    L.length > 0 && J(w, f.marks, L.join(", "));
    const C = [l, w], P = s.opens ? Rt(s.opens.package, s.opens.architecture) : -1;
    if (s.opens && P >= 0) {
      const V = X(d, Q(f.openModule, { module: i[P].module?.identifier ?? "" }), Q(f.openModule, { module: i[P].module?.identifier ?? "" }), "afv-open-module"), U = s.opens.select ?? null;
      V.addEventListener("click", () => p(P, { select: U, focus: "tree", follow: !1 })), C.push(V);
    }
    z.replaceChildren(...C), z.hidden = !1;
  }, kt = (n) => {
    z.hidden || (Z(!1), z.hidden = !0, n && D >= 0 && et[D].focus({ preventScroll: !0 }));
  };
  let k = null, pt = !1, Et = 0;
  const K = () => {
    c.window.clearTimeout(Et), Et = 0;
  };
  ct.push(K);
  const Ut = (n, s, l, u = !1) => {
    K(), k && k !== l && k instanceof HTMLElement && k.setAttribute("aria-expanded", "false"), k = l, pt = u;
    const g = we(n), L = [m(d, "p", "afv-tip-term afv-reader-text", g)];
    g !== n.value && L.push(m(d, "p", "afv-tip-value afv-reader-text", n.value)), L.push(m(d, "p", n.definition ? "afv-tip-definition afv-reader-text" : "afv-tip-definition afv-tip-none", n.definition ?? f.noDefinition)), T.replaceChildren(...L), T.hidden = !1, l instanceof HTMLElement && l.setAttribute("aria-expanded", "true");
    const C = s.getBoundingClientRect(), P = T.offsetWidth, V = T.offsetHeight, U = c.window.innerWidth, Ct = Math.max(8, Math.min(C.left, U - P - 8)), j = bn(C, V, c.window.innerHeight);
    T.style.left = `${Math.round(Ct)}px`, T.style.top = `${Math.round(j)}px`;
  }, Z = (n) => {
    if (K(), !k) return;
    const s = k;
    k = null, pt = !1, T.hidden = !0, T.replaceChildren(), s instanceof HTMLElement && (s.setAttribute("aria-expanded", "false"), n && s.focus());
  }, le = (n) => {
    const s = Number(n.dataset.termOf), l = y[s]?.terms?.[Number(n.dataset.use)], u = l ? R[l.term] : void 0;
    return u ? { term: u, node: s } : null;
  };
  b(st, "pointerover", (n) => {
    const s = n.target.closest?.(".afv-hit-term");
    if (!s || n.pointerType === "touch") return;
    if (k === s) {
      K();
      return;
    }
    if (k && !pt) return;
    const l = le(s);
    l && (K(), Et = c.window.setTimeout(() => Ut(l.term, s, s, !0), fn));
  });
  const ce = () => {
    if (!pt) {
      K();
      return;
    }
    K(), Et = c.window.setTimeout(() => Z(!1), hn);
  };
  b(st, "pointerout", (n) => {
    n.target.closest?.(".afv-hit-term") && ce();
  }), b(T, "pointerenter", () => {
    pt && K();
  }), b(T, "pointerleave", ce), b(c.document, "keydown", (n) => {
    n.key !== "Escape" || !k || (n.stopPropagation(), Z(k instanceof HTMLElement && c.root.activeElement === k));
  }), b(c.document, "pointerdown", (n) => {
    if (!k) return;
    const s = n.composedPath()[0] ?? n.target;
    T.contains(s) || s === k || k instanceof HTMLElement && k.contains(s) || Z(!1);
  });
  const nt = (n, s = !1, l = !1) => {
    if (!A[n]) return;
    a.selected = y[n].id;
    const u = en(x, G, n);
    if (u && (G = u.folded, s || (D = u.row)), et.forEach((g, w) => g.setAttribute("aria-selected", String(w === u?.row))), mt(), u && ae(u.row), Ft(Pt, xt(n), 3), $e(n), rt.textContent = "", W) {
      const g = c.window.location, w = Y(n) ?? "";
      g.hash !== w && c.window.history.replaceState(null, "", w || `${g.pathname}${g.search}`);
    }
    l && h.onSelect?.({ node: y[n], name: Ue(y, n), view: I }), c.window.requestAnimationFrame(() => {
      Mt(), B(ve(E, xt(n), M));
    });
  }, Ne = (n) => {
    D = n, mt(), et[n].focus({ preventScroll: !0 }), ae(n), B(ve(E, xt(x[n].node), M));
  };
  b(_, "keydown", (n) => {
    if (!(D < 0))
      if (Qe(n.key)) {
        n.preventDefault();
        const s = tn(x, G, D, n.key);
        G = s.folded, Ne(s.at);
      } else n.key === "Enter" || n.key === " " ? (n.preventDefault(), nt(x[D].node, !0, !0)) : n.key === "Escape" && (k ? Z(!1) : kt(!0));
  }), b(_, "click", (n) => {
    const s = n.target.closest?.("[role=treeitem]");
    if (!s) return;
    const l = Number(s.dataset.row);
    if (n.target.closest(".afv-row-toggle") && lt(x, l)) {
      const u = nn(x, G, l, D);
      G = u.folded, D = u.at, mt();
      return;
    }
    D = l, s.focus({ preventScroll: !0 }), nt(x[l].node, !0, !0);
  }), b(_, "focusin", (n) => {
    jt = !0;
    const s = n.target.closest?.("[role=treeitem]");
    s && (D = Number(s.dataset.row)), mt();
  }), b(_, "focusout", () => {
    jt = !1, Ft(At, null, 0);
  }), b(S, "keydown", (n) => {
    if (n.target !== S) return;
    const l = { ArrowLeft: [1, 0], ArrowRight: [-1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }[n.key];
    l ? (n.preventDefault(), B($t(E, l[0] * M.width * It, l[1] * M.height * It))) : n.key === "+" || n.key === "=" ? B(gt(E, Lt, { x: M.width / 2, y: M.height / 2 })) : n.key === "-" ? B(gt(E, 1 / Lt, { x: M.width / 2, y: M.height / 2 })) : n.key === "Escape" && (k ? Z(!1) : kt(!1));
  }), b(z, "keydown", (n) => {
    n.key === "Escape" && !k && kt(!0);
  });
  let O = null;
  b(S, "pointerdown", (n) => {
    n.button === 0 && (O = { id: n.pointerId, x: n.clientX, y: n.clientY, dragging: !1 });
  }), b(S, "pointermove", (n) => {
    if (!O || O.id !== n.pointerId) return;
    const s = n.clientX - O.x, l = n.clientY - O.y;
    !O.dragging && Math.hypot(s, l) < un || (O.dragging || (O.dragging = !0, S.setPointerCapture?.(n.pointerId), S.classList.add("afv-dragging")), B($t(E, s, l)), O.x = n.clientX, O.y = n.clientY);
  });
  const de = (n) => {
    if (!O || O.id !== n.pointerId) return;
    const s = O.dragging;
    if (O = null, S.classList.remove("afv-dragging"), s || n.type === "pointercancel") return;
    const l = n.target, u = l.closest?.(".afv-hit-open");
    if (u) {
      const C = y[Number(u.dataset.open)]?.opens, P = C ? Rt(C.package, C.architecture) : -1;
      if (C && P >= 0) {
        p(P, { select: C.select ?? null, focus: "tree", follow: !1 });
        return;
      }
    }
    const g = l.closest?.(".afv-hit-term"), w = g ? le(g) : null;
    if (g && w) {
      nt(w.node, !1, !0), Ut(w.term, g, g);
      return;
    }
    const L = l.closest?.("[data-node]");
    L && nt(Number(L.dataset.node), !1, !0);
  };
  b(S, "pointerup", de), b(S, "pointercancel", de), b(
    S,
    "wheel",
    (n) => {
      const s = n.ctrlKey || n.metaKey;
      if (!s && (!h.wheelPans || ut.scrollHeight > ut.clientHeight)) return;
      n.preventDefault();
      const l = S.getBoundingClientRect(), u = n.deltaMode === 1 ? 16 : n.deltaMode === 2 ? M.height : 1;
      B(s ? gt(E, Math.exp(-n.deltaY * u * 2e-3), { x: n.clientX - l.left, y: n.clientY - l.top }) : $t(E, -n.deltaX * u, -n.deltaY * u));
    },
    { passive: !1 }
  );
  const ue = () => ({ x: M.width / 2, y: M.height / 2 });
  b(ne, "click", () => B(gt(E, Lt, ue()))), b(ee, "click", () => B(gt(E, 1 / Lt, ue()))), b(ie, "click", () => B(_t(yt, M), !0));
  for (const n of se)
    b(n.made, "click", () => B($t(E, n.dx * M.width * It, n.dy * M.height * It)));
  if (b(it, "click", () => {
    $.hidden = !$.hidden, a.navigatorHidden = $.hidden, it.setAttribute("aria-pressed", String(!$.hidden)), c.window.requestAnimationFrame(() => Mt());
  }), $.hidden = a.navigatorHidden ?? h.outline === "none", it.setAttribute("aria-pressed", String(!$.hidden)), tt && N && (N.id = `${v}glossary`, tt.setAttribute("aria-controls", N.id), N.hidden = a.glossaryHidden, tt.setAttribute("aria-pressed", String(!N.hidden)), b(tt, "click", () => {
    N.hidden = !N.hidden, a.glossaryHidden = N.hidden, tt.setAttribute("aria-pressed", String(!N.hidden)), c.window.requestAnimationFrame(() => Mt());
  })), q) {
    const n = q;
    b(n, "change", () => {
      const s = Number(n.value);
      s === o || !i[s] || p(s, { select: null, focus: "picker", follow: !1 });
    });
  }
  const Wt = () => Ot.setAttribute("aria-pressed", String(c.theme.isDark()));
  if (b(Ot, "click", () => {
    c.theme.toggle(), Wt();
  }), ct.push(c.theme.watch(Wt)), Wt(), N) {
    const n = m(d, "h2", "afv-glossary-title", f.glossary);
    n.id = `${v}glossary-title`, N.setAttribute("aria-labelledby", n.id);
    const s = m(d, "dl", "afv-glossary-list");
    for (const l of R) {
      const u = we(l), g = m(d, "dt", "afv-glossary-term afv-reader-text", u);
      u !== l.value && g.append(" ", m(d, "span", "afv-glossary-value", `(${l.value})`)), s.append(g, m(d, "dd", l.definition ? "afv-reader-text" : "afv-tip-none", l.definition ?? f.noDefinition));
    }
    N.append(n, s);
  }
  const fe = () => {
    if (!W) return;
    const n = W.read(c.window.location.hash);
    if (n === null) return;
    if (typeof n != "string") {
      rt.textContent = Q(f.noSuchNode, { name: n.missing });
      return;
    }
    const s = y.findIndex((l) => l.id === n);
    if (s >= 0 && !A[s]) {
      rt.textContent = Q(f.noSuchNode, { name: c.window.location.hash.slice(1) });
      return;
    }
    if (s < 0) {
      const l = wn(i, n);
      l >= 0 && l !== o && p(l, { select: n, focus: null, follow: !1 });
      return;
    }
    nt(s);
  };
  W && b(c.window, "hashchange", fe);
  const he = () => t.classList.toggle("afv-below", h.outline === "below" || h.narrowAt !== null && t.clientWidth <= h.narrowAt), Mt = () => {
    he();
    const n = { width: Math.max(1, S.clientWidth), height: Math.max(1, S.clientHeight) };
    n.width === M.width && n.height === M.height || (M = n, ot && (E = _t(yt, M), a.view = E), ht || St());
  }, Vt = new ResizeObserver(() => Mt());
  Vt.observe(S), Vt.observe(t), ct.push(() => Vt.disconnect()), b(c.window, "beforeprint", () => {
    ht = E;
    const [n, s, l, u] = yt;
    F.setAttribute("viewBox", `${n} ${s} ${l} ${u}`);
  }), b(c.window, "afterprint", () => {
    ht && (E = ht), ht = null, St();
  }), he(), M = { width: Math.max(1, S.clientWidth), height: Math.max(1, S.clientHeight) };
  const me = r.keepView === !0 ? a.view : null;
  ot = me === null || a.fitted, E = ot ? _t(yt, M) : me, a.view = E, a.fitted = ot, St(), mt();
  const pe = (n) => {
    const s = Tt(y, n);
    s >= 0 && nt(s);
  }, Te = W ? c.window.location.hash : "";
  if (r.follow && W && W.read(Te) !== null) fe();
  else if (r.select !== null) {
    const n = y.findIndex((s) => s.id === r.select);
    n >= 0 && nt(n);
  } else if (r.follow && h.selected !== null) pe(h.selected);
  else if (!r.follow) {
    rt.textContent = "";
    const n = c.window.location;
    W && n.hash.startsWith(`#${H}.`) && c.window.history.replaceState(null, "", `${n.pathname}${n.search}`);
  }
  return r.focus === "picker" ? q?.focus() : r.focus === "tree" && D >= 0 && et[D].focus({ preventScroll: !0 }), {
    teardown: () => {
      for (const n of ct.splice(0)) n();
      t.replaceChildren();
    },
    select: pe
  };
}
const Ae = "af-diagram", An = ["src", "view", "show", "highlight", "selected", "outline", "theme", "lang"], Sn = "af-diagram-1.css";
function xn(t) {
  return typeof t == "string" && t.length < 300 && /\.woff2$/i.test(t) && !/[/\\]/.test(t) && !t.startsWith(".");
}
function kn(t, e) {
  return Array.isArray(t.fonts) ? t.fonts.filter((i) => i && ["sans", "sansJp", "mono"].includes(i.family) && (i.weight === 400 || i.weight === 600) && xn(i.file)).map((i) => ({ ...i, url: new URL(encodeURIComponent(i.file), e).href })) : [];
}
function En(t) {
  const e = (i) => `'${i}'`;
  return {
    sans: [e(t.sans), e(t.sansJp), "system-ui", "sans-serif"].join(","),
    mono: [e(t.mono), e(t.sans), e(t.sansJp), "ui-monospace", "monospace"].join(",")
  };
}
function Mn(t) {
  const e = (t ?? "").trim().toLowerCase();
  return e === "below" || e === "none" ? e : "beside";
}
function Cn(t) {
  const e = (t ?? "").trim().toLowerCase();
  return e === "light" || e === "dark" ? e : null;
}
let Xt = null;
const Yt = /* @__PURE__ */ new Map(), Se = /* @__PURE__ */ new Map();
let xe = 0, Nt = 0;
function Ln() {
  return Xt ??= fetch(new URL(Sn, import.meta.url)).then((t) => {
    if (!t.ok) throw new Error(String(t.status));
    return t.text();
  }).then((t) => {
    const e = new CSSStyleSheet();
    return e.replaceSync(t), e;
  }).catch((t) => {
    throw Xt = null, t;
  }), Xt;
}
function In(t) {
  let e = Yt.get(t);
  return e || (e = fetch(t, { credentials: "same-origin" }).then((i) => i.ok ? i.text() : Promise.reject(new Error(String(i.status)))).then((i) => Re(i)), e.catch(() => Yt.delete(t)), Yt.set(t, e)), e;
}
function $n(t, e) {
  const i = kn(e, import.meta.url), o = i.map((a) => `${a.family} ${a.weight} ${a.url}`).join(`
`);
  let r = Se.get(o);
  if (!r) {
    Nt += 1;
    const a = { sans: `af-diagram-${Nt}-sans`, sansJp: `af-diagram-${Nt}-sans-jp`, mono: `af-diagram-${Nt}-mono` }, c = i.map((p) => {
      const h = new FontFace(a[p.family], `url("${p.url}") format("woff2")`, { weight: String(p.weight), style: "normal" });
      return t.fonts.add(h), h.load().catch(() => null);
    });
    r = Promise.all(c).then(() => {
      const { sans: p, mono: h } = En(a), d = new CSSStyleSheet();
      return d.replaceSync(`:host{--afv-sans:${p};--afv-mono:${h}}`), d;
    }), Se.set(o, r);
  }
  return r;
}
class Nn extends HTMLElement {
  // The id too, which names the element in links (DX21).
  static observedAttributes = [...An, "id"];
  #i;
  #e;
  #l;
  #t = null;
  /** Which load is the latest: one that ends after another began is dropped. */
  #r = 0;
  /** Set while the element writes `selected` itself, which is the reader's choice, not the page's. */
  #s = !1;
  #o = /* @__PURE__ */ new Set();
  #n = null;
  constructor() {
    super(), this.#i = this.attachShadow({ mode: "open" }), xe += 1, this.#l = `af-diagram-${xe}-`, this.#e = this.ownerDocument.createElement("div"), this.#e.className = "af-viewer", this.#i.append(this.#e);
  }
  /** The node selected, by identifier or SACM id. */
  get selected() {
    return this.getAttribute("selected");
  }
  set selected(e) {
    e === null ? this.removeAttribute("selected") : this.setAttribute("selected", e);
  }
  connectedCallback() {
    const e = this.ownerDocument.defaultView;
    e && !this.#n && (this.#n = e.matchMedia?.("(prefers-color-scheme: dark)") ?? null, this.#n?.addEventListener("change", this.#a)), this.#t || this.#d();
  }
  disconnectedCallback() {
    this.#r += 1, this.#t?.destroy(), this.#t = null, this.#n?.removeEventListener("change", this.#a), this.#n = null;
  }
  attributeChangedCallback(e, i, o) {
    i === o || !this.isConnected || (e === "src" ? this.#d() : e === "theme" ? this.#a() : e === "selected" ? this.#s || this.#t?.update({ selected: o }) : this.#t?.update(this.#c()));
  }
  #a = () => {
    for (const e of this.#o) e();
  };
  /** What the attributes choose. */
  #c() {
    return {
      // Links name the element by its id, `case` when it has none (DX21).
      elementId: this.id || "case",
      prefix: this.#l,
      language: this.getAttribute("lang"),
      view: this.getAttribute("view"),
      show: this.hasAttribute("show") ? be(this.getAttribute("show")) : null,
      highlight: be(this.getAttribute("highlight")),
      selected: this.getAttribute("selected"),
      outline: Mn(this.getAttribute("outline")),
      narrowAt: 760,
      headings: !1,
      wheelPans: !1,
      onSelect: (e) => this.#u(e)
    };
  }
  /** The reader chose a node: written to `selected`, and told to the page. */
  #u({ node: e, name: i, view: o }) {
    this.#s = !0;
    try {
      this.setAttribute("selected", i);
    } finally {
      this.#s = !1;
    }
    const r = { id: e.id, identifier: e.identifier, name: e.name ?? null, kind: e.kind, selected: i, view: o.module?.id ?? null };
    e.sacm && (r.sacm = { ...e.sacm }), this.dispatchEvent(new CustomEvent("af-select", { detail: r, bubbles: !0, composed: !0 }));
  }
  /** The page as the viewer holds it: the element's shadow root, and light and dark as its `theme` chooses. */
  #f() {
    const e = this.ownerDocument, i = {
      isDark: () => {
        const o = Cn(this.getAttribute("theme"));
        return o === null ? this.#n?.matches ?? !1 : o === "dark";
      },
      toggle: () => this.setAttribute("theme", i.isDark() ? "light" : "dark"),
      watch: (o) => (this.#o.add(o), () => this.#o.delete(o))
    };
    return { window: e.defaultView ?? window, document: e, root: this.#i, theme: i };
  }
  async #d() {
    const e = ++this.#r;
    this.#t?.destroy(), this.#t = null;
    const i = () => this.getAttribute("lang") ?? (this.ownerDocument.documentElement.lang || "en"), o = this.getAttribute("src");
    if (o === null || o.trim() === "") {
      this.#e.replaceChildren();
      return;
    }
    const r = this.ownerDocument;
    try {
      const a = new URL(o, r.baseURI).href, [c, p] = await Promise.all([Ln(), In(a)]);
      if (e !== this.#r) return;
      if (this.#i.adoptedStyleSheets = [c], Oe(p)) {
        Kt(this.#e, p, i());
        return;
      }
      const h = await $n(r, p);
      if (e !== this.#r) return;
      this.#i.adoptedStyleSheets = [c, h], this.#t = vn(this.#e, p, this.#f(), this.#c());
    } catch {
      if (e !== this.#r) return;
      Kt(this.#e, { refused: "load" }, i());
    }
  }
}
function Tn(t = customElements) {
  return t.get(Ae) ? !1 : (t.define(Ae, Nn), !0);
}
Tn();
export {
  An as ATTRIBUTES,
  Nn as AfDiagram,
  Ae as TAG,
  Cn as chosenTheme,
  Tn as define,
  kn as fontsOf,
  xn as isFontFile,
  Mn as outlinePlace,
  En as stacks
};