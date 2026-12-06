const De = "af-diagram";
function Gt(t) {
  return t.module ? `[${t.module}]${t.identifier}` : t.identifier;
}
const vt = (t) => typeof t == "object" && t !== null && !Array.isArray(t);
function Re(t) {
  let e;
  try {
    e = JSON.parse(t);
  } catch {
    return { refused: "format" };
  }
  return !vt(e) || e.format !== De ? { refused: "format" } : typeof e.version != "number" ? { refused: "format" } : e.version !== 1 ? { refused: "version", version: e.version } : !vt(e.drawing) || !Array.isArray(e.nodes) || !Array.isArray(e.outline) ? { refused: "format" } : e;
}
function Oe(t) {
  return "refused" in t;
}
function He(t) {
  return vt(t) && vt(t.drawing) && Array.isArray(t.nodes) && Array.isArray(t.outline) && typeof t.title == "string";
}
function Be(t) {
  const e = Array.isArray(t.modules) ? t.modules.filter(He) : [];
  return [{ title: t.title, module: t.module, architecture: t.architecture, drawing: t.drawing, nodes: t.nodes, outline: t.outline, edges: t.edges }, ...e];
}
function Pe(t) {
  return Array.isArray(t.glossary) ? t.glossary.filter((e) => vt(e) && typeof e.value == "string") : [];
}
function we(t) {
  return t.name?.trim() || t.value;
}
function je(t, e = []) {
  const i = e.filter((a) => Number.isInteger(a.start) && Number.isInteger(a.end) && a.start >= 0 && a.end > a.start && a.end <= t.length).sort((a, d) => a.start - d.start), o = [];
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
function Jt(t, e) {
  if (e === "") return -1;
  const i = t.map((r, a) => ({ node: r, index: a })).filter(({ node: r }) => r.identifier.trim() === e);
  if (i.length === 1) return i[0].index;
  const o = i.filter(({ node: r }) => !r.away);
  return o.length === 1 ? o[0].index : -1;
}
function Fe(t, e) {
  const i = e[0]?.nodes ?? [], o = e.length > 1 ? ze(e) : i, r = (d) => {
    const m = d.startsWith("#") ? d.slice(1) : d, h = `${t}.`;
    if (!m.startsWith(h)) return null;
    let c;
    try {
      c = decodeURIComponent(m.slice(h.length));
    } catch {
      return { missing: m.slice(h.length) };
    }
    const f = Jt(o, c);
    if (f >= 0) return o[f].id;
    const O = Jt(i, c);
    return O >= 0 ? i[O].id : o.find((y) => y.id === c)?.id ?? { missing: c };
  };
  return { read: r, write: (d) => {
    const m = o.find((h) => h.id === d);
    if (!m) return null;
    for (const h of [m.identifier.trim(), d]) {
      if (h === "") continue;
      const c = `#${t}.${encodeURIComponent(h)}`;
      if (r(c) === d) return c;
    }
    return null;
  } };
}
function yt(t, e) {
  const i = e.trim();
  if (i === "") return -1;
  const o = Jt(t, i);
  if (o >= 0) return o;
  const r = t.findIndex((a) => a.module !== void 0 && Gt(a) === i);
  return r >= 0 ? r : t.findIndex((a) => a.id === i);
}
function Ue(t, e) {
  const i = t[e], o = i.identifier.trim();
  return o !== "" && yt(t, o) === e ? o : i.id;
}
function be(t) {
  return (t ?? "").split(/[\s,]+/).filter(Boolean);
}
function Ve(t, e) {
  if (e === null) return t.map(() => !0);
  const i = t.map(() => !1);
  for (const o of e) {
    const r = yt(t, o);
    r >= 0 && (i[r] = !0);
  }
  return i;
}
function We(t, e, i, o) {
  if (!Array.isArray(t) || t.length !== e) return Array.from({ length: e }, () => !0);
  const r = new Map(i.map((m, h) => [m.id, o[h]])), a = t.map((m) => !m.toRelationship && r.get(m.from) === !0 && r.get(m.to) === !0), d = /* @__PURE__ */ new Map();
  t.forEach((m, h) => {
    d.has(m.relationship) || d.set(m.relationship, h);
  });
  for (let m = !0; m; )
    m = !1, t.forEach((h, c) => {
      if (a[c] || !h.toRelationship) return;
      const f = d.get(h.to);
      r.get(h.from) === !0 && f !== void 0 && a[f] && (a[c] = !0, m = !0);
    });
  return a;
}
function Xe(t, e) {
  if (e.every(Boolean)) return [...t];
  const i = [], o = [];
  for (const r of t)
    if (e[r.node]) {
      for (; o.length > 0 && o[o.length - 1] >= r.level; ) o.pop();
      i.push({ ...r, level: o.length + 1 }), o.push(r.level);
    }
  return i;
}
const Ye = "http://www.w3.org/2000/svg", _e = "http://www.w3.org/XML/1998/namespace", qe = /* @__PURE__ */ new Set(["svg", "g", "title", "desc", "rect", "circle", "ellipse", "line", "polyline", "polygon", "path", "text", "tspan"]);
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
  const o = t.createElementNS(Ye, e.name);
  for (const [r, a] of Object.entries(e.attributes))
    Ge(r) && (r === "id" ? o.setAttribute("id", i + a) : Ke.has(r) ? o.setAttribute(r, a.split(/\s+/).filter(Boolean).map((d) => i + d).join(" ")) : r.startsWith("xml:") ? o.setAttributeNS(_e, r, a) : o.setAttribute(r, a));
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
function Ht(t, e) {
  for (let i = e - 1; i >= 0; i--) if (t[i].level < t[e].level) return i;
  return null;
}
function Qt(t, e) {
  const i = [];
  let o = 1 / 0;
  return t.forEach((r, a) => {
    r.level > o || (o = 1 / 0, i.push(a), e.has(a) && lt(t, a) && (o = r.level));
  }), i;
}
function Ee(t, e, i) {
  let o = null;
  for (let r = Ht(t, i); r !== null; r = Ht(t, r))
    e.has(r) && (o ??= new Set(e), o.delete(r));
  return o ?? e;
}
function Ze(t, e) {
  const i = Ht(t, e), o = t[e].level;
  let r = 0, a = 0;
  for (let d = i === null ? 0 : i + 1; d < t.length && !(i !== null && t[d].level <= t[i].level); d++)
    t[d].level === o && (a += 1, d <= e && (r += 1));
  return { position: r, size: a };
}
function Qe(t) {
  return ["ArrowDown", "ArrowUp", "ArrowRight", "ArrowLeft", "Home", "End"].includes(t);
}
function tn(t, e, i, o) {
  const r = Ee(t, e, i), a = Qt(t, r), d = a.indexOf(i);
  switch (o) {
    case "ArrowDown":
      return { at: a[Math.min(d + 1, a.length - 1)] ?? i, folded: r };
    case "ArrowUp":
      return { at: a[Math.max(d - 1, 0)] ?? i, folded: r };
    case "Home":
      return { at: a[0] ?? i, folded: r };
    case "End":
      return { at: a[a.length - 1] ?? i, folded: r };
    case "ArrowRight": {
      if (!lt(t, i)) return { at: i, folded: r };
      if (r.has(i)) {
        const m = new Set(r);
        return m.delete(i), { at: i, folded: m };
      }
      return { at: i + 1, folded: r };
    }
    case "ArrowLeft":
      return lt(t, i) && !r.has(i) ? { at: i, folded: new Set(r).add(i) } : { at: Ht(t, i) ?? i, folded: r };
  }
}
function en(t, e, i) {
  const o = t.findIndex((r) => r.node === i && !r.reference);
  return o < 0 ? null : { row: o, folded: Ee(t, e, o) };
}
function nn(t, e, i, o) {
  if (!lt(t, i)) return { at: o, folded: e };
  const r = new Set(e);
  return r.has(i) ? r.delete(i) : r.add(i), { at: o >= 0 && !Qt(t, r).includes(o) ? i : o, folded: r };
}
const rn = 0.05, sn = 4, Tt = 1.25, Dt = 0.2;
function Yt(t, e, i = 16) {
  const [o, r, a, d] = t, m = { width: Math.max(1, e.width - 2 * i), height: Math.max(1, e.height - 2 * i) }, h = Math.min(m.width / Math.max(1, a), m.height / Math.max(1, d), 1);
  return {
    x: o + a / 2 - e.width / 2 / h,
    y: r + d / 2 - e.height / 2 / h,
    scale: h
  };
}
function bt(t, e, i) {
  const o = Math.min(sn, Math.max(Math.min(rn, t.scale), t.scale * e)), r = t.x + i.x / t.scale, a = t.y + i.y / t.scale;
  return { x: r - i.x / o, y: a - i.y / o, scale: o };
}
function Rt(t, e, i) {
  return { ...t, x: t.x - e / t.scale, y: t.y - i / t.scale };
}
function ve(t, e, i, o = 24) {
  const [r, a, d, m] = e, h = o / t.scale, c = i.width / t.scale, f = i.height / t.scale, O = (y, I, A, v) => I + 2 * h > v ? y + I / 2 - v / 2 : y - h < A ? y - h : y + I + h > A + v ? y + I + h - v : A;
  return { ...t, x: O(r, d, t.x, c), y: O(a, m, t.y, f) };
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
function tt(t, e) {
  return t.replace(/\{(\w+)\}/g, (i, o) => o in e ? String(e[o]) : i);
}
function Kt(t, e) {
  const i = t[e.kind] ?? t.neutral;
  return e.away ? tt(t.away, { kind: t === Me ? i : i.toLowerCase() }) : i;
}
function cn(t, e) {
  const i = [
    e.undeveloped ? t.undeveloped : null,
    e.supportedByContract ? t.supportedByContract : null,
    e.uninstantiated ? t.uninstantiated : null
  ].filter(Boolean), o = Kt(t, e);
  return i.length > 0 ? `${o} (${i.join(", ")})` : o;
}
function dn(t) {
  if (t.label !== void 0) return t.label;
  const i = (t.name && t.name.trim() !== "" && t.name.trim() !== t.identifier.trim() ? t.name : null) || t.statement || "";
  return i.trim() === t.identifier.trim() ? "" : i;
}
const at = "http://www.w3.org/2000/svg", un = 4, fn = 300, hn = 300;
function p(t, e, i, o) {
  const r = t.createElement(e);
  return i && (r.className = i), o !== void 0 && (r.textContent = o), r;
}
function _(t, e, i, o) {
  const r = p(t, "button", `afv-button ${o}`, i);
  return r.type = "button", r.setAttribute("aria-label", e), r.title = e, r;
}
function Zt(t, e, i) {
  const o = Ce(i), r = e.refused === "version" ? tt(o.refusedVersion, { version: e.version }) : e.refused === "load" ? o.refusedLoad : o.refusedFormat;
  t.replaceChildren(p(t.ownerDocument, "p", "afv-refused", r));
}
function mn(t, e) {
  const i = e.documentElement, o = t.matchMedia?.("(prefers-color-scheme: dark)"), r = /* @__PURE__ */ new Set(), a = () => i.dataset.theme ? i.dataset.theme === "dark" : o?.matches ?? !1;
  return {
    isDark: a,
    toggle: () => {
      i.dataset.theme = a() ? "light" : "dark";
      for (const d of r) d();
    },
    watch: (d) => (r.add(d), o?.addEventListener("change", d), () => {
      r.delete(d), o?.removeEventListener("change", d);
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
  let d = {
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
  const m = { navigatorHidden: null, glossaryHidden: !1, view: null, fitted: !0, selected: null };
  let h = { teardown: () => {
  }, select: () => {
  }, clear: () => {
  } }, c = 0, f = !1, O = null;
  const y = (v, k) => {
    if (f) {
      O = [v, k];
      return;
    }
    h.teardown(), v !== c && (m.view = null, m.selected = null), c = v, f = !0;
    try {
      h = yn(t, e, r, v, k, m, i, y, d);
    } finally {
      f = !1;
    }
    const H = O;
    O = null, H && y(...H);
  }, I = ye(r, d.view);
  y(I >= 0 ? I : 0, { select: null, focus: null, follow: !0 });
  const A = (v, k) => Array.isArray(v) && Array.isArray(k) ? v.join(" ") === k.join(" ") : v === k;
  return {
    update(v) {
      const k = d;
      d = { ...d, ...v };
      const H = (z) => z in v && !A(k[z], d[z]);
      if (H("view")) {
        const z = ye(r, d.view);
        y(z >= 0 ? z : 0, { select: null, focus: null, follow: !1 });
        return;
      }
      if (H("outline") && (m.navigatorHidden = null), ["language", "show", "highlight", "outline", "narrowAt", "headings", "wheelPans", "elementId", "prefix"].some(H) && y(c, { select: m.selected, focus: null, follow: !1, keepView: !0 }), "selected" in v)
        if (d.selected === null)
          m.selected !== null && h.clear();
        else {
          const { nodes: z } = r[c], ct = yt(z, d.selected);
          ct >= 0 && z[ct].id !== m.selected && h.select(d.selected);
        }
    },
    destroy: () => h.teardown()
  };
}
function yn(t, e, i, o, r, a, d, m, h) {
  const { document: c } = d, f = Ce(h.language ?? e.language), { elementId: O, prefix: y } = h, I = i[o], A = I.nodes, v = Ve(A, h.show), k = Xe(I.outline, v), H = Pe(e), W = O === null ? null : Fe(O, i), z = (n) => W?.write(A[n].id) ?? null, ct = (n, s, l) => p(c, h.headings ? n === 1 ? "h1" : "h2" : "p", s, l), Bt = (n, s = !1) => gn(i, n, s), dt = [], b = (n, s, l, u) => {
    n.addEventListener(s, l, u), dt.push(() => n.removeEventListener(s, l, u));
  }, At = p(c, "header", "afv-bar");
  At.setAttribute("part", "toolbar");
  const te = ct(1, "afv-title", I.title), ut = p(c, "div", "afv-tools");
  ut.setAttribute("role", "group"), ut.setAttribute("aria-label", f.toolbar);
  const it = _(c, f.navigator, f.navigator, "afv-navigator-toggle"), ee = _(c, f.zoomOut, "−", "afv-zoom-out"), ne = _(c, f.zoomIn, "+", "afv-zoom-in"), ie = _(c, f.fit, f.fit, "afv-fit"), re = p(c, "output", "afv-zoom-level"), se = [
    [f.panLeft, "←", "afv-pan-left", 1, 0],
    [f.panUp, "↑", "afv-pan-up", 0, 1],
    [f.panDown, "↓", "afv-pan-down", 0, -1],
    [f.panRight, "→", "afv-pan-right", -1, 0]
  ].map(([n, s, l, u, g]) => ({ made: _(c, n, s, l), dx: u, dy: g })), Pt = _(c, f.dark, f.dark, "afv-dark"), et = H.length > 0 ? _(c, f.glossary, f.glossary, "afv-glossary-toggle") : null;
  ut.append(it, ...et ? [et] : [], ee, ne, ie, re, ...se.map((n) => n.made), Pt);
  let q = null;
  if (i.length > 1) {
    const n = p(c, "label", "afv-view");
    q = p(c, "select", "afv-view-picker"), q.id = `${y}view`, n.htmlFor = q.id, n.append(p(c, "span", "afv-view-label", f.view), q), i.forEach((s, l) => {
      const u = p(c, "option", "", s.title);
      u.value = String(l), u.selected = l === o, q.append(u);
    }), At.append(te, n, ut);
  } else At.append(te, ut);
  const ft = p(c, "div", "afv-body"), $ = p(c, "nav", "afv-navigator");
  $.id = `${y}navigator`, $.setAttribute("part", "outline");
  const St = ct(2, "afv-navigator-title", f.navigator);
  St.id = `${y}navigator-title`, $.setAttribute("aria-labelledby", St.id), it.setAttribute("aria-controls", $.id), it.setAttribute("aria-pressed", "true");
  const Y = p(c, "ul", "afv-tree");
  Y.setAttribute("role", "tree"), Y.setAttribute("aria-labelledby", St.id), $.append(St, Y);
  const S = p(c, "div", "afv-stage");
  S.setAttribute("part", "diagram"), S.tabIndex = 0, S.setAttribute("role", "region"), S.setAttribute("aria-label", tt(f.drawing, { title: I.title }));
  const F = p(c, "aside", "afv-details");
  F.id = `${y}details`, F.setAttribute("part", "details"), F.setAttribute("aria-label", f.details), F.setAttribute("aria-live", "polite"), F.hidden = !0;
  const rt = p(c, "p", "afv-status");
  rt.setAttribute("role", "status");
  const jt = p(c, "p", "afv-hidden-text", f.hint);
  jt.id = `${y}hint`, Y.setAttribute("aria-describedby", jt.id);
  const zt = p(c, "p", "afv-hidden-text", f.panHint);
  zt.id = `${y}pan-hint`, S.setAttribute("aria-describedby", zt.id);
  const N = H.length > 0 ? p(c, "section", "afv-glossary") : null;
  N?.setAttribute("part", "glossary");
  const T = p(c, "div", "afv-tip");
  T.id = `${y}tip`, T.setAttribute("aria-live", "polite"), T.hidden = !0, ft.append(S, F, $, ...N ? [N] : []), ft.classList.toggle("afv-has-glossary", N !== null), t.replaceChildren(At, ft, rt, jt, zt, T);
  const U = ke(c, I.drawing, y);
  if (!U)
    return Zt(t, { refused: "format" }, h.language ?? e.language), { teardown: () => {
    }, select: () => {
    }, clear: () => {
    } };
  const xt = (I.drawing.attributes.viewBox ?? "0 0 1 1").split(/\s+/).map(Number);
  U.setAttribute("width", "100%"), U.setAttribute("height", "100%"), U.setAttribute("preserveAspectRatio", "xMinYMin meet"), S.append(U);
  const ht = c.createElementNS(at, "g");
  ht.setAttribute("class", "afv-marks"), ht.setAttribute("aria-hidden", "true");
  const Le = new Set(h.highlight.map((n) => yt(A, n)).filter((n) => n >= 0 && v[n]));
  for (const n of Le) {
    const s = c.createElementNS(at, "rect");
    s.setAttribute("class", "afv-highlight");
    const [l, u, g, w] = A[n].bounds;
    s.setAttribute("x", String(l - 6)), s.setAttribute("y", String(u - 6)), s.setAttribute("width", String(g + 12)), s.setAttribute("height", String(w + 12)), ht.append(s);
  }
  const kt = c.createElementNS(at, "rect");
  kt.setAttribute("class", "afv-selection afv-hide");
  const Et = c.createElementNS(at, "rect");
  Et.setAttribute("class", "afv-ring afv-hide"), ht.append(kt, Et), U.append(ht);
  const st = c.createElementNS(at, "g");
  st.setAttribute("class", "afv-hits"), st.setAttribute("aria-hidden", "true");
  const oe = (n, s, l) => {
    const u = c.createElementNS(at, "rect");
    u.setAttribute("class", `afv-hit ${s}`);
    const [g, w, x, L] = n;
    u.setAttribute("x", String(g)), u.setAttribute("y", String(w)), u.setAttribute("width", String(Math.max(0, x))), u.setAttribute("height", String(Math.max(0, L))), Object.assign(u.dataset, l), st.append(u);
  };
  A.forEach((n, s) => {
    if (v[s]) {
      if (n.opens && Bt(n.opens.package, n.opens.architecture) >= 0)
        for (const l of n.opens.areas ?? []) oe(l, "afv-hit-open", { open: String(s) });
      (n.terms ?? []).forEach((l, u) => {
        H[l.term] && oe(l.area, "afv-hit-term", { termOf: String(s), use: String(u) });
      });
    }
  }), U.append(st);
  let M = { x: 0, y: 0, scale: 1 }, C = { width: 1, height: 1 }, ot = !0, D = k.length > 0 ? 0 : -1, G = /* @__PURE__ */ new Set(), Ft = !1, mt = null;
  const Ie = A.map((n) => U.querySelector(`[id="${CSS.escape(y + n.element)}"]`));
  A.forEach((n, s) => {
    const l = Ie[s];
    l && (l.dataset.node = String(s), v[s] || l.classList.add("afv-hide"));
  });
  const Ut = U.querySelector(".af-edges")?.children ?? null;
  if (Ut && !v.every(Boolean)) {
    const n = We(I.edges, Ut.length, A, v);
    [...Ut].forEach((s, l) => {
      n[l] || s.classList.add("afv-hide");
    });
  }
  const J = k.map((n, s) => {
    const l = A[n.node], u = p(c, "li", n.reference ? "afv-row afv-reference" : "afv-row");
    u.setAttribute("role", "treeitem"), u.tabIndex = -1, u.dataset.row = String(s), u.dataset.node = String(n.node);
    const g = Ze(k, s);
    u.setAttribute("aria-level", String(n.level)), u.setAttribute("aria-posinset", String(g.position)), u.setAttribute("aria-setsize", String(g.size)), u.setAttribute("aria-selected", "false"), u.style.setProperty("--afv-level", String(n.level));
    const w = p(c, "span", "afv-row-toggle");
    w.setAttribute("aria-hidden", "true");
    const x = dn(l), L = p(c, "span", "afv-row-label afv-case-text");
    if (x && (L.title = x), L.append(p(c, "span", "afv-hidden-text", `${cn(f, l)} `)), n.reference) {
      const P = p(c, "span", "", "↪ ");
      P.setAttribute("aria-hidden", "true"), L.append(P, x, p(c, "span", "afv-hidden-text", ` (${f.reference})`));
    } else L.append(x);
    return u.append(w, L, p(c, "span", "afv-row-meta af-mono", Gt(l))), u;
  });
  Y.append(...J);
  const Mt = (n, s, l) => {
    if (!s) {
      n.classList.add("afv-hide");
      return;
    }
    const [u, g, w, x] = s;
    n.setAttribute("x", String(u - l)), n.setAttribute("y", String(g - l)), n.setAttribute("width", String(w + 2 * l)), n.setAttribute("height", String(x + 2 * l)), n.classList.remove("afv-hide");
  }, Ct = () => {
    U.setAttribute("viewBox", an(M, C)), re.textContent = tt(f.zoomLevel, { percent: Math.round(M.scale * 100) });
  }, B = (n, s = !1) => {
    M = n, ot = s, a.view = M, a.fitted = ot, Ct();
  }, Lt = (n) => A[n].bounds, pt = () => {
    const n = new Set(Qt(k, G));
    J.forEach((s, l) => {
      s.hidden = !n.has(l), lt(k, l) && s.setAttribute("aria-expanded", String(!G.has(l))), s.tabIndex = l === D ? 0 : -1;
    }), Mt(Et, Ft && D >= 0 ? Lt(k[D].node) : null, 5);
  }, ae = (n) => {
    const s = J[n];
    if (!s || $.hidden) return;
    const l = $.getBoundingClientRect(), u = s.getBoundingClientRect();
    u.top < l.top ? $.scrollTop -= l.top - u.top + 4 : u.bottom > l.bottom && ($.scrollTop += u.bottom - l.bottom + 4);
  }, K = (n, s, l, u = "") => {
    n.append(p(c, "dt", "", s), p(c, "dd", u, l));
  }, $e = (n) => {
    const s = A[n], l = p(c, "div", "afv-details-head"), u = p(c, "h2", "afv-details-title", [Kt(f, s), Gt(s)].filter(Boolean).join(" ")), g = _(c, f.close, "×", "afv-close");
    g.addEventListener("click", () => gt(!0)), l.append(u, g);
    const w = p(c, "dl", "afv-details-list");
    if (K(w, f.kind, Kt(f, s)), s.identifier && K(w, f.identifier, s.identifier, "afv-case-text af-mono"), s.name && K(w, f.name, s.name, "afv-case-text"), s.statement) {
      const X = p(c, "dd", "afv-case-text afv-description");
      for (const V of je(s.statement, s.terms)) {
        const Nt = typeof V == "string" ? void 0 : H[V.use.term];
        if (typeof V == "string" || !Nt) {
          X.append(typeof V == "string" ? V : V.text);
          continue;
        }
        const j = p(c, "button", "afv-term", V.text);
        j.type = "button", j.setAttribute("aria-expanded", "false"), j.setAttribute("aria-controls", T.id), j.addEventListener("click", () => E === j ? Q(!1) : Vt(Nt, j, j)), j.addEventListener("keydown", (ge) => {
          ge.key === "Escape" && E === j && (ge.stopPropagation(), Q(!0));
        }), X.append(j);
      }
      w.append(p(c, "dt", "", f.statement), X);
    }
    s.away && K(w, f.module, s.away.module, "afv-case-text"), s.sacm && (K(w, f.sacmClass, s.sacm.class, "afv-literal"), s.sacm.declaration && K(w, f.declaration, s.sacm.declaration, "afv-literal"), K(w, f.sacmId, s.id, "afv-literal"));
    const x = [
      s.undeveloped && f.undeveloped,
      s.supportedByContract && f.supportedByContract,
      s.uninstantiated && f.uninstantiated,
      s.public && f.public
    ].filter(
      (X) => typeof X == "string"
    );
    x.length > 0 && K(w, f.marks, x.join(", "));
    const L = [l, w], P = s.opens ? Bt(s.opens.package, s.opens.architecture) : -1;
    if (s.opens && P >= 0) {
      const X = _(c, tt(f.openModule, { module: i[P].module?.identifier ?? "" }), tt(f.openModule, { module: i[P].module?.identifier ?? "" }), "afv-open-module"), V = s.opens.select ?? null;
      X.addEventListener("click", () => m(P, { select: V, focus: "tree", follow: !1 })), L.push(X);
    }
    F.replaceChildren(...L), F.hidden = !1;
  }, gt = (n) => {
    F.hidden || (Q(!1), F.hidden = !0, n && D >= 0 && J[D].focus({ preventScroll: !0 }));
  };
  let E = null, wt = !1, It = 0;
  const Z = () => {
    d.window.clearTimeout(It), It = 0;
  };
  dt.push(Z);
  const Vt = (n, s, l, u = !1) => {
    Z(), E && E !== l && E instanceof HTMLElement && E.setAttribute("aria-expanded", "false"), E = l, wt = u;
    const g = we(n), x = [p(c, "p", "afv-tip-term afv-reader-text", g)];
    g !== n.value && x.push(p(c, "p", "afv-tip-value afv-reader-text", n.value)), x.push(p(c, "p", n.definition ? "afv-tip-definition afv-reader-text" : "afv-tip-definition afv-tip-none", n.definition ?? f.noDefinition)), T.replaceChildren(...x), T.hidden = !1, l instanceof HTMLElement && l.setAttribute("aria-expanded", "true");
    const L = s.getBoundingClientRect(), P = T.offsetWidth, X = T.offsetHeight, V = d.window.innerWidth, Nt = Math.max(8, Math.min(L.left, V - P - 8)), j = bn(L, X, d.window.innerHeight);
    T.style.left = `${Math.round(Nt)}px`, T.style.top = `${Math.round(j)}px`;
  }, Q = (n) => {
    if (Z(), !E) return;
    const s = E;
    E = null, wt = !1, T.hidden = !0, T.replaceChildren(), s instanceof HTMLElement && (s.setAttribute("aria-expanded", "false"), n && s.focus());
  }, le = (n) => {
    const s = Number(n.dataset.termOf), l = A[s]?.terms?.[Number(n.dataset.use)], u = l ? H[l.term] : void 0;
    return u ? { term: u, node: s } : null;
  };
  b(st, "pointerover", (n) => {
    const s = n.target.closest?.(".afv-hit-term");
    if (!s || n.pointerType === "touch") return;
    if (E === s) {
      Z();
      return;
    }
    if (E && !wt) return;
    const l = le(s);
    l && (Z(), It = d.window.setTimeout(() => Vt(l.term, s, s, !0), fn));
  });
  const ce = () => {
    if (!wt) {
      Z();
      return;
    }
    Z(), It = d.window.setTimeout(() => Q(!1), hn);
  };
  b(st, "pointerout", (n) => {
    n.target.closest?.(".afv-hit-term") && ce();
  }), b(T, "pointerenter", () => {
    wt && Z();
  }), b(T, "pointerleave", ce), b(d.document, "keydown", (n) => {
    n.key !== "Escape" || !E || (n.stopPropagation(), Q(E instanceof HTMLElement && d.root.activeElement === E));
  }), b(d.document, "pointerdown", (n) => {
    if (!E) return;
    const s = n.composedPath()[0] ?? n.target;
    T.contains(s) || s === E || E instanceof HTMLElement && E.contains(s) || Q(!1);
  });
  const nt = (n, s = !1, l = !1, u = !1) => {
    if (!v[n]) return;
    a.selected = A[n].id;
    const g = en(k, G, n);
    if (g && (G = g.folded, s || (D = g.row)), J.forEach((w, x) => w.setAttribute("aria-selected", String(x === g?.row))), pt(), g && ae(g.row), Mt(kt, Lt(n), 3), $e(n), rt.textContent = "", W && !u) {
      const w = d.window.location, x = z(n) ?? "";
      w.hash !== x && d.window.history.replaceState(null, "", x || `${w.pathname}${w.search}`);
    }
    l && h.onSelect?.({ node: A[n], name: Ue(A, n), view: I }), d.window.requestAnimationFrame(() => {
      $t(), B(ve(M, Lt(n), C));
    });
  }, Ne = (n) => {
    D = n, pt(), J[n].focus({ preventScroll: !0 }), ae(n), B(ve(M, Lt(k[n].node), C));
  };
  b(Y, "keydown", (n) => {
    if (!(D < 0))
      if (Qe(n.key)) {
        n.preventDefault();
        const s = tn(k, G, D, n.key);
        G = s.folded, Ne(s.at);
      } else n.key === "Enter" || n.key === " " ? (n.preventDefault(), nt(k[D].node, !0, !0)) : n.key === "Escape" && (E ? Q(!1) : gt(!0));
  }), b(Y, "click", (n) => {
    const s = n.target.closest?.("[role=treeitem]");
    if (!s) return;
    const l = Number(s.dataset.row);
    if (n.target.closest(".afv-row-toggle") && lt(k, l)) {
      const u = nn(k, G, l, D);
      G = u.folded, D = u.at, pt();
      return;
    }
    D = l, s.focus({ preventScroll: !0 }), nt(k[l].node, !0, !0);
  }), b(Y, "focusin", (n) => {
    Ft = !0;
    const s = n.target.closest?.("[role=treeitem]");
    s && (D = Number(s.dataset.row)), pt();
  }), b(Y, "focusout", () => {
    Ft = !1, Mt(Et, null, 0);
  }), b(S, "keydown", (n) => {
    if (n.target !== S) return;
    const l = { ArrowLeft: [1, 0], ArrowRight: [-1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }[n.key];
    l ? (n.preventDefault(), B(Rt(M, l[0] * C.width * Dt, l[1] * C.height * Dt))) : n.key === "+" || n.key === "=" ? B(bt(M, Tt, { x: C.width / 2, y: C.height / 2 })) : n.key === "-" ? B(bt(M, 1 / Tt, { x: C.width / 2, y: C.height / 2 })) : n.key === "Escape" && (E ? Q(!1) : gt(!1));
  }), b(F, "keydown", (n) => {
    n.key === "Escape" && !E && gt(!0);
  });
  let R = null;
  b(S, "pointerdown", (n) => {
    n.button === 0 && (R = { id: n.pointerId, x: n.clientX, y: n.clientY, dragging: !1 });
  }), b(S, "pointermove", (n) => {
    if (!R || R.id !== n.pointerId) return;
    const s = n.clientX - R.x, l = n.clientY - R.y;
    !R.dragging && Math.hypot(s, l) < un || (R.dragging || (R.dragging = !0, S.setPointerCapture?.(n.pointerId), S.classList.add("afv-dragging")), B(Rt(M, s, l)), R.x = n.clientX, R.y = n.clientY);
  });
  const de = (n) => {
    if (!R || R.id !== n.pointerId) return;
    const s = R.dragging;
    if (R = null, S.classList.remove("afv-dragging"), s || n.type === "pointercancel") return;
    const l = n.target, u = l.closest?.(".afv-hit-open");
    if (u) {
      const L = A[Number(u.dataset.open)]?.opens, P = L ? Bt(L.package, L.architecture) : -1;
      if (L && P >= 0) {
        m(P, { select: L.select ?? null, focus: "tree", follow: !1 });
        return;
      }
    }
    const g = l.closest?.(".afv-hit-term"), w = g ? le(g) : null;
    if (g && w) {
      nt(w.node, !1, !0), Vt(w.term, g, g);
      return;
    }
    const x = l.closest?.("[data-node]");
    x && nt(Number(x.dataset.node), !1, !0);
  };
  b(S, "pointerup", de), b(S, "pointercancel", de), b(
    S,
    "wheel",
    (n) => {
      const s = n.ctrlKey || n.metaKey;
      if (!s && (!h.wheelPans || ft.scrollHeight > ft.clientHeight)) return;
      n.preventDefault();
      const l = S.getBoundingClientRect(), u = n.deltaMode === 1 ? 16 : n.deltaMode === 2 ? C.height : 1;
      B(s ? bt(M, Math.exp(-n.deltaY * u * 2e-3), { x: n.clientX - l.left, y: n.clientY - l.top }) : Rt(M, -n.deltaX * u, -n.deltaY * u));
    },
    { passive: !1 }
  );
  const ue = () => ({ x: C.width / 2, y: C.height / 2 });
  b(ne, "click", () => B(bt(M, Tt, ue()))), b(ee, "click", () => B(bt(M, 1 / Tt, ue()))), b(ie, "click", () => B(Yt(xt, C), !0));
  for (const n of se)
    b(n.made, "click", () => B(Rt(M, n.dx * C.width * Dt, n.dy * C.height * Dt)));
  if (b(it, "click", () => {
    $.hidden = !$.hidden, a.navigatorHidden = $.hidden, it.setAttribute("aria-pressed", String(!$.hidden)), d.window.requestAnimationFrame(() => $t());
  }), $.hidden = a.navigatorHidden ?? h.outline === "none", it.setAttribute("aria-pressed", String(!$.hidden)), et && N && (N.id = `${y}glossary`, et.setAttribute("aria-controls", N.id), N.hidden = a.glossaryHidden, et.setAttribute("aria-pressed", String(!N.hidden)), b(et, "click", () => {
    N.hidden = !N.hidden, a.glossaryHidden = N.hidden, et.setAttribute("aria-pressed", String(!N.hidden)), d.window.requestAnimationFrame(() => $t());
  })), q) {
    const n = q;
    b(n, "change", () => {
      const s = Number(n.value);
      s === o || !i[s] || m(s, { select: null, focus: "picker", follow: !1 });
    });
  }
  const Wt = () => Pt.setAttribute("aria-pressed", String(d.theme.isDark()));
  if (b(Pt, "click", () => {
    d.theme.toggle(), Wt();
  }), dt.push(d.theme.watch(Wt)), Wt(), N) {
    const n = p(c, "h2", "afv-glossary-title", f.glossary);
    n.id = `${y}glossary-title`, N.setAttribute("aria-labelledby", n.id);
    const s = p(c, "dl", "afv-glossary-list");
    for (const l of H) {
      const u = we(l), g = p(c, "dt", "afv-glossary-term afv-reader-text", u);
      u !== l.value && g.append(" ", p(c, "span", "afv-glossary-value", `(${l.value})`)), s.append(g, p(c, "dd", l.definition ? "afv-reader-text" : "afv-tip-none", l.definition ?? f.noDefinition));
    }
    N.append(n, s);
  }
  const fe = () => {
    if (!W) return;
    const n = W.read(d.window.location.hash);
    if (n === null) return;
    if (typeof n != "string") {
      rt.textContent = tt(f.noSuchNode, { name: n.missing });
      return;
    }
    const s = A.findIndex((l) => l.id === n);
    if (s >= 0 && !v[s]) {
      rt.textContent = tt(f.noSuchNode, { name: d.window.location.hash.slice(1) });
      return;
    }
    if (s < 0) {
      const l = wn(i, n);
      l >= 0 && l !== o && m(l, { select: n, focus: null, follow: !1 });
      return;
    }
    nt(s);
  };
  W && b(d.window, "hashchange", fe);
  const he = () => t.classList.toggle("afv-below", h.outline === "below" || h.narrowAt !== null && t.clientWidth <= h.narrowAt), $t = () => {
    he();
    const n = { width: Math.max(1, S.clientWidth), height: Math.max(1, S.clientHeight) };
    n.width === C.width && n.height === C.height || (C = n, ot && (M = Yt(xt, C), a.view = M), mt || Ct());
  }, Xt = new ResizeObserver(() => $t());
  Xt.observe(S), Xt.observe(t), dt.push(() => Xt.disconnect()), b(d.window, "beforeprint", () => {
    mt = M;
    const [n, s, l, u] = xt;
    U.setAttribute("viewBox", `${n} ${s} ${l} ${u}`);
  }), b(d.window, "afterprint", () => {
    mt && (M = mt), mt = null, Ct();
  }), he(), C = { width: Math.max(1, S.clientWidth), height: Math.max(1, S.clientHeight) };
  const me = r.keepView === !0 ? a.view : null;
  ot = me === null || a.fitted, M = ot ? Yt(xt, C) : me, a.view = M, a.fitted = ot, Ct(), pt();
  const pe = (n) => {
    const s = yt(A, n);
    s >= 0 && nt(s, !1, !1, !0);
  }, Te = W ? d.window.location.hash : "";
  if (r.follow && W && W.read(Te) !== null) fe();
  else if (r.select !== null) {
    const n = A.findIndex((s) => s.id === r.select);
    n >= 0 && nt(n, !1, !1, r.keepView === !0);
  } else if (r.follow && h.selected !== null) pe(h.selected);
  else if (!r.follow) {
    rt.textContent = "";
    const n = d.window.location;
    W && n.hash.startsWith(`#${O}.`) && d.window.history.replaceState(null, "", `${n.pathname}${n.search}`);
  }
  return r.focus === "picker" ? q?.focus() : r.focus === "tree" && D >= 0 && J[D].focus({ preventScroll: !0 }), {
    teardown: () => {
      for (const n of dt.splice(0)) n();
      t.replaceChildren();
    },
    select: pe,
    clear: () => {
      a.selected = null, J.forEach((n) => n.setAttribute("aria-selected", "false")), Mt(kt, null, 3), gt(!1);
    }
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
  return t === "light" || t === "dark" ? t : null;
}
let _t = null;
const qt = /* @__PURE__ */ new Map(), Se = /* @__PURE__ */ new Map();
let xe = 0, Ot = 0;
function Ln() {
  return _t ??= fetch(new URL(Sn, import.meta.url)).then((t) => {
    if (!t.ok) throw new Error(String(t.status));
    return t.text();
  }).then((t) => {
    const e = new CSSStyleSheet();
    return e.replaceSync(t), e;
  }).catch((t) => {
    throw _t = null, t;
  }), _t;
}
function In(t) {
  let e = qt.get(t);
  return e || (e = fetch(t, { credentials: "same-origin" }).then((i) => i.ok ? i.text() : Promise.reject(new Error(String(i.status)))).then((i) => Re(i)), e.catch(() => qt.delete(t)), qt.set(t, e)), e;
}
function $n(t, e) {
  const i = kn(e, import.meta.url), o = i.map((a) => `${a.family} ${a.weight} ${a.url}`).join(`
`);
  let r = Se.get(o);
  if (!r) {
    Ot += 1;
    const a = { sans: `af-diagram-${Ot}-sans`, sansJp: `af-diagram-${Ot}-sans-jp`, mono: `af-diagram-${Ot}-mono` }, d = i.map((m) => {
      const h = new FontFace(a[m.family], `url("${m.url}") format("woff2")`, { weight: String(m.weight), style: "normal" });
      return t.fonts.add(h), h.load().catch(() => null);
    });
    r = Promise.all(d).then(() => {
      const { sans: m, mono: h } = En(a), c = new CSSStyleSheet();
      return c.replaceSync(`:host{--afv-sans:${m};--afv-mono:${h}}`), c;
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
      const a = new URL(o, r.baseURI).href, [d, m] = await Promise.all([Ln(), In(a)]);
      if (e !== this.#r) return;
      if (this.#i.adoptedStyleSheets = [d], Oe(m)) {
        Zt(this.#e, m, i());
        return;
      }
      const h = await $n(r, m);
      if (e !== this.#r) return;
      this.#i.adoptedStyleSheets = [d, h], this.#t = vn(this.#e, m, this.#f(), this.#c());
    } catch {
      if (e !== this.#r) return;
      Zt(this.#e, { refused: "load" }, i());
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