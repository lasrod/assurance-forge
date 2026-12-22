//! What an export is asked for, and what it gives.

use serde::{Deserialize, Serialize};
#[cfg(feature = "typescript")]
use ts_rs::TS;

/// File ▸ Export ▸ Diagram as SVG… as the page asks it (X1 of
/// `docs/roadmap/diagram-export.md`).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct SvgExport {
    pub scope: ExportScope,
    pub theme: ExportTheme,
    /// The open case's file name, which the export is named after: `brake.svg`
    /// for `brake.sacm.xmi`, as the review's report is named beside it.
    pub file: String,
    pub words: ExportWords,
    /// The diagram shown split at the nodes the user picked, a file for
    /// each fragment in one `.zip` (X2, DX7 to DX9); `None` for one file.
    pub split: Option<ExportSplit>,
}

/// File ▸ Export ▸ Interactive Diagram… as the page asks it (X3 of
/// `docs/roadmap/diagram-export.md`): the diagram shown as one HTML page.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct PageExport {
    /// The open case's file name, which the page is named after:
    /// `brake.html` for `brake.sacm.xmi`.
    pub file: String,
    /// The words the page holds, as an SVG's: its title, its description
    /// and the notice of its faces.
    pub words: ExportWords,
    pub viewer: ExportViewer,
    /// What readers can see (X4), as the dialog's checkboxes leave it.
    pub reading: PageReading,
    /// The website kit in place of the page (X5): `<case>.zip` of the
    /// viewer as a module, its data, its faces and its README; `viewer` is
    /// then the module and its style. `None` for the page.
    #[serde(default)]
    pub kit: Option<ExportKit>,
}

/// What the website kit (X5 of `docs/roadmap/diagram-export.md`) holds
/// beside the viewer: the README, in the interface's words, which the core
/// fills with `{title}`, `{stem}`, `{data}` (the data's file as a URL),
/// `{script}` and `{version}`; and what its preview says where it cannot
/// show the diagram.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ExportKit {
    pub readme: String,
    pub unopened: KitUnopened,
}

/// What the kit's preview, `index.html`, says in the diagram's place where
/// the viewer cannot run, as on a page opened from disk (#1226): the
/// interface's words, shown as given.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct KitUnopened {
    /// Why no diagram is shown.
    pub why: String,
    /// How to see it on this computer: `command`, shown after it.
    pub serve: String,
    pub command: String,
    /// What to open once the command runs.
    pub open: String,
    /// The export to open from disk or send instead.
    pub instead: String,
}

/// What readers of the interactive page can see (X4 of
/// `docs/roadmap/diagram-export.md`): each a checkbox of the dialog, the
/// data carrying it only when it is on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct PageReading {
    /// Each node's description (its statement, T3) in the details.
    pub descriptions: bool,
    /// The terms of the glossary the diagram uses, as toggletips on the
    /// terms and a list (L5).
    pub glossary: bool,
    /// Every argument package and contract module (R30) as a view of its
    /// own, an away element's compartment opening its module (DX6, M1) and
    /// a module or contract reference what it names.
    pub modules: bool,
    /// Each node's SACM class and assertion declaration.
    pub sacm: bool,
    /// Each piece of evidence's locations (X7, DX15), a web address a link.
    #[serde(default)]
    pub evidence: bool,
    /// The problem list's errors and warnings on their nodes, at the
    /// revision exported (X7, DX16).
    #[serde(default)]
    pub problems: bool,
    /// The review's open findings on their nodes, with their guidelines and
    /// without who filed them (X7, DX16).
    #[serde(default)]
    pub findings: bool,
}

/// The viewer of the interactive page as the interface built it
/// (`ui/src/viewer/`): a classic script and a style sheet, put in the page
/// as written and named by their SHA-256 in its policy (DX14).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ExportViewer {
    pub script: String,
    pub style: String,
}

/// Where the diagram shown is split (DX7): the nodes cut at, in the order
/// the fragments are numbered, and each fragment's name (DX9), in the
/// interface's language, which the off-diagram decorators show.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ExportSplit {
    /// The name of the first fragment, which holds the top of the argument.
    pub first: String,
    pub cuts: Vec<ExportCut>,
}

/// A node the diagram is cut at, and the name of the fragment it heads.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ExportCut {
    /// The node's SACM id: a goal or a strategy another node supports.
    pub node: String,
    pub name: String,
}

/// What the export dialog offers to split the diagram shown at (X2, DX7):
/// the start of the files' names, as the core names them from the case's
/// file (`brake` of `brake-1.svg`), and the nodes it may be cut at, in the
/// diagram's order. Anything else is refused (`AF-EXPORT-009`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ExportSplitOffer {
    pub stem: String,
    pub cuts: Vec<String>,
}

/// What one export draws (DX6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum ExportScope {
    /// The diagram shown: the whole case, or the argument package shown. One
    /// `.svg`.
    Shown,
    /// Every argument package, a file each, in one `.zip`.
    Modules,
}

/// The look of the SVG (DX5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum ExportTheme {
    Light,
    Dark,
}

/// The words an exported file holds (DX4), in the interface's language: the
/// core sends codes, not sentences, so the page hands them in. Each is a
/// template whose `{name}`s the core fills.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ExportWords {
    /// The title of the whole case's diagram: `{case}`, the case's name.
    pub case_title: String,
    /// The title of an argument package's diagram: `{case}` and `{module}`.
    pub module_title: String,
    /// The description: `{goals}`, `{strategies}`, `{solutions}` and
    /// `{undeveloped}`, the counts drawn, away elements left out.
    pub description: String,
    /// The name of a case that has none.
    pub unnamed_case: String,
    /// The name of an argument package that has none.
    pub unnamed_module: String,
    /// The title of the whole case's architecture view (contracts plan
    /// CA9): `{case}`.
    pub case_architecture_title: String,
    /// The title of a module of modules' architecture view: `{case}` and
    /// `{module}`.
    pub module_architecture_title: String,
    /// The description of an architecture view: `{modules}` and
    /// `{contracts}`, the symbols drawn.
    pub architecture_description: String,
    /// What the file says of the faces it carries, before their licence (the
    /// SIL Open Font License, in English as written): `{version}`, the
    /// application's, and `{sans}`, `{sansJp}` and `{mono}`, the names the
    /// faces are embedded as.
    pub notice: String,
    /// The title of a fragment of a split diagram: `{title}`, the diagram's
    /// title, and `{fragment}`, the fragment's name.
    pub fragment_title: String,
    /// Between the names of the fragments an off-diagram decorator names,
    /// when the node it is on is repeated in several.
    pub separator: String,
}
