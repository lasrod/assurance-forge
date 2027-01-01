//! The diagram: its layout, the package or architecture shown, the legend, the
//! outline, and the faces and sizes it is drawn with.

use crate::contract::{
    self, CseLine, DiagramAt, DiagramAtRef, Outline, OutlineDescription, OutlineRelation,
    OutlineRow,
};
use crate::exporting::{mark_evidence, mark_links, mark_terms, named_part};
use crate::{Core, convert, count};
use af_gsn::view;
use af_layout::{Engine, Fonts, SharedLeaves, Style};

/// A layout that wants the Japanese faces, not handed in yet (#1124):
/// [`Core::laid_out`] laid nothing out with a face standing in for them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FacesWanted;

/// The GSN view's kind of a node the contract names.
pub(crate) fn view_kind(kind: contract::NodeKind) -> af_gsn::view::NodeKind {
    use af_gsn::view::NodeKind as Kind;
    match kind {
        contract::NodeKind::Goal => Kind::Goal,
        contract::NodeKind::Strategy => Kind::Strategy,
        contract::NodeKind::Solution => Kind::Solution,
        contract::NodeKind::Context => Kind::Context,
        contract::NodeKind::Assumption => Kind::Assumption,
        contract::NodeKind::Justification => Kind::Justification,
        contract::NodeKind::ModuleReference => Kind::ModuleReference,
        contract::NodeKind::ContractReference => Kind::ContractReference,
        contract::NodeKind::Choice => Kind::Choice,
        contract::NodeKind::Neutral => Kind::Neutral,
        contract::NodeKind::Module => Kind::Module,
        contract::NodeKind::Contract => Kind::Contract,
    }
}

/// The view of the package `package` as the canvas shows it: a pattern
/// package's own diagram (TP14), or an argument package's or contract
/// module's view of `whole` (A5, R30); `None` for any other package.
pub(crate) fn shown_view(
    document: &sacm::model::Document,
    whole: &view::View,
    package: &str,
    language: &str,
) -> Option<view::View> {
    view::pattern_view(document, package, language)
        .or_else(|| view::of_package(document, whole, package))
}

/// The name of the package `id`, or `words`' for a package with none.
pub(crate) fn module_name(
    document: &sacm::model::Document,
    id: &str,
    words: &contract::ExportWords,
) -> String {
    named_part(document.get(id), &words.unnamed_module).text
}

impl Core {
    /// Lays text out with `fonts` from now on. What is open is laid out again.
    pub fn set_fonts(&mut self, fonts: Fonts) {
        let mut engine = Engine::new(fonts, self.style);
        engine.set_shared_leaves(self.shared_leaves);
        self.engine = Some(engine);
        self.layout += 1;
        if let Some(open) = self.open.as_mut() {
            open.diagram = None;
            open.faces_wanted = false;
        }
    }

    /// Whether the fonts have been handed in, so a diagram can be laid out.
    pub fn has_fonts(&self) -> bool {
        self.engine.is_some()
    }

    /// Adds the two Japanese faces to the fonts handed in without them
    /// (#1124): the web application fetches them once a text needs them,
    /// which a diagram asked for says ([`Core::laid_out`]). Nothing laid out
    /// before changes, so nothing is laid out again: a diagram is never
    /// kept that wanted them.
    ///
    /// # Errors
    ///
    /// A [`FontError`](af_layout::FontError) naming the first file the
    /// shaper cannot read; [`af_layout::FaceName::JapaneseRegular`] when no
    /// fonts have been handed in at all.
    pub fn add_japanese(
        &mut self,
        regular: Vec<u8>,
        semibold: Vec<u8>,
    ) -> Result<(), af_layout::FontError> {
        let Some(engine) = self.engine.as_mut() else {
            return Err(af_layout::FontError {
                face: af_layout::FaceName::JapaneseRegular,
            });
        };
        engine.add_japanese(regular, semibold)?;
        if let Some(open) = self.open.as_mut() {
            open.faces_wanted = false;
        }
        Ok(())
    }

    /// How many layouts the engine has run ([`af_layout::Engine::layouts`]):
    /// what a test counts to see that a diagram known to want faces is not
    /// laid out again (#1124).
    #[doc(hidden)]
    pub fn layouts_run(&self) -> u64 {
        self.engine.as_ref().map_or(0, Engine::layouts)
    }

    /// Whether `face` has been handed in.
    pub fn has_face(&self, face: af_layout::FaceName) -> bool {
        self.engine
            .as_ref()
            .is_some_and(|engine| engine.fonts().has(face))
    }

    /// The bytes of `face` as handed in, which `af_export::pack` subsets
    /// (DX3); `None` before the fonts are.
    pub fn font_bytes(&self, face: af_layout::FaceName) -> Option<&[u8]> {
        self.engine
            .as_ref()
            .map(|engine| engine.fonts().bytes(face))
    }

    /// The diagram of the open document, or `None` when nothing is open or
    /// the fonts have not been handed in.
    pub fn diagram(&mut self) -> Option<DiagramAt> {
        self.diagram_ref().map(|at| DiagramAt {
            revision: at.revision,
            layout: at.layout,
            package: at.package.map(str::to_owned),
            architecture: at.architecture,
            diagram: at.diagram.clone(),
        })
    }

    /// The diagram of the open document, borrowed: what a shell serializes
    /// without copying it first. `None` too while it wants faces not handed
    /// in ([`Core::laid_out`]).
    pub fn diagram_ref(&mut self) -> Option<DiagramAtRef<'_>> {
        self.laid_out().ok().flatten()
    }

    /// [`Core::diagram_ref`], or [`FacesWanted`] when a text of it needs
    /// the Japanese faces and they have not been handed in (#1124): the
    /// shell hands them in ([`Core::add_japanese`]) and asks again. Nothing
    /// is laid out with a face standing in for one not there, so no node
    /// drawn changes size once the faces come.
    ///
    /// # Errors
    ///
    /// [`FacesWanted`], and nothing laid out is kept.
    pub fn laid_out(&mut self) -> Result<Option<DiagramAtRef<'_>>, FacesWanted> {
        self.laid_out_until(&|| false)
    }

    /// [`Core::laid_out`], asking `stop` as the diagram is laid out whether
    /// to give up (RS8): nothing is kept then, and the answer is none.
    pub(crate) fn laid_out_until(
        &mut self,
        stop: &dyn Fn() -> bool,
    ) -> Result<Option<DiagramAtRef<'_>>, FacesWanted> {
        let (Some(open), Some(engine)) = (self.open.as_mut(), self.engine.as_mut()) else {
            return Ok(None);
        };
        let language = &open.reads;
        // Known to want them: not laid out again to learn it (#1124).
        if open.diagram.is_none() && open.faces_wanted {
            return Err(FacesWanted);
        }
        if open.diagram.is_none() {
            let laid = if open.architecture {
                // CA9: derived as it is drawn, and nothing of it kept in
                // the document.
                let architecture = af_gsn::architecture::architecture(
                    open.session.document(),
                    &open.view,
                    open.package.as_deref(),
                    language,
                )
                .unwrap_or_default();
                let mut laid = engine.layout_architecture(&architecture);
                if !engine.wants_faces() {
                    // A module's description is its symbol's statement.
                    let view = architecture.as_view();
                    mark_terms(engine, open.session.document(), &view, language, &mut laid);
                }
                laid
            } else {
                let document = open.session.document();
                // A pattern package of the case shows the pattern's view (TP14).
                let shown = open
                    .package
                    .as_deref()
                    .and_then(|package| shown_view(document, &open.view, package, language));
                let view = shown.as_ref().unwrap_or(&open.view);
                let Some(mut laid) = engine.layout_until(view, stop) else {
                    return Ok(None);
                };
                if !engine.wants_faces() {
                    mark_terms(engine, open.session.document(), view, language, &mut laid);
                    mark_links(engine, view, &mut laid);
                    mark_evidence(open.session.document(), view, language, &mut laid);
                }
                laid
            };
            if engine.wants_faces() {
                open.faces_wanted = true;
                return Err(FacesWanted);
            }
            open.legend_used = if open.architecture {
                af_layout::legend::used_in_architecture(&laid)
            } else {
                af_layout::legend::used(&laid)
            };
            open.diagram = Some(convert::diagram(&laid));
        }
        let Some(diagram) = open.diagram.as_ref() else {
            return Ok(None);
        };
        Ok(Some(DiagramAtRef {
            revision: self.revision,
            layout: self.layout,
            package: open.package.as_deref(),
            architecture: open.architecture,
            diagram,
        }))
    }

    /// The legend of GSN's symbols (#1320): a small diagram for each, by
    /// its code, which the frontend words and draws as it draws the
    /// diagram; and the symbols the diagram shown draws, its "In this
    /// case", none while nothing is open. `None` before the fonts are
    /// handed in.
    pub fn legend(&mut self) -> Option<contract::Legend> {
        // The diagram shown, laid out if it is not, says what it draws.
        let _ = self.laid_out();
        let used = self
            .open
            .as_ref()
            .filter(|open| open.diagram.is_some())
            .map(|open| {
                open.legend_used
                    .iter()
                    .copied()
                    .map(convert::legend_symbol)
                    .collect()
            })
            .unwrap_or_default();
        let engine = self.engine.as_ref()?;
        let entries = engine
            .legend()
            .iter()
            .map(|piece| contract::LegendEntry {
                symbol: convert::legend_symbol(piece.symbol),
                group: convert::legend_group(piece.symbol.group()),
                diagram: convert::diagram(&piece.diagram),
            })
            .collect();
        Some(contract::Legend { entries, used })
    }

    /// Shows the argument package with SACM id `package` as the diagram, or
    /// the contract module (R30; contracts plan CA5), or the pattern
    /// package of the case, whose diagram is the pattern's and read only
    /// (TP14), or the whole case when `None` (A5 of the ACP plan); a module of modules with no
    /// argument, which has no argument view, shows its architecture view
    /// (MX21, CA9), as a module reference naming it opens it. Answers
    /// whether it is shown: `false` when nothing is open or `package` is
    /// neither an argument package nor a contract module the view draws,
    /// and the diagram is then as it was. Another package than the one
    /// shown is a new layout of the same revision.
    pub fn show_package(&mut self, package: Option<&str>) -> bool {
        let Some(open) = self.open.as_ref() else {
            return false;
        };
        if let Some(id) = package {
            let Some(element) = open.session.document().get(id) else {
                return false;
            };
            // TP14: a pattern package of the case shows the pattern's
            // diagram, read only.
            if view::pattern_view(open.session.document(), id, &open.reads).is_some() {
                return self.show_view(package, false);
            }
            if view::holds_modules(element) && !view::has_argument_view(element) {
                return self.show_architecture(Some(id));
            }
            if !view::has_argument_view(element) && !view::is_contract_module(element) {
                return false;
            }
        }
        self.show_view(package, false)
    }

    /// Shows the architecture view (contracts plan CA9) of the module of
    /// modules with SACM id `of` (MX21: an argument package that holds
    /// modules, mixed or not), or of the whole case when `None`: its
    /// modules and contract modules and the module relationships between
    /// them (CA10, CA11), derived and laid out at each request. Answers
    /// whether it is shown: `false` when nothing is open or `of` holds no
    /// modules, and the diagram is then as it was. An assurance case
    /// package's view, which [`crate::contract::Package::architecture`] marks, is the whole
    /// case's.
    pub fn show_architecture(&mut self, of: Option<&str>) -> bool {
        let Some(open) = self.open.as_ref() else {
            return false;
        };
        let mut of = of;
        if let Some(id) = of {
            let document = open.session.document();
            if !af_gsn::architecture::has_view(document, id) {
                return false;
            }
            if !document.get(id).is_some_and(view::holds_modules) {
                of = None;
            }
        }
        self.show_view(of, true)
    }

    /// Shows `package`'s argument view, or its architecture view.
    fn show_view(&mut self, package: Option<&str>, architecture: bool) -> bool {
        let Some(open) = self.open.as_mut() else {
            return false;
        };
        if open.package.as_deref() != package || open.architecture != architecture {
            open.package = package.map(str::to_owned);
            open.architecture = architecture;
            open.diagram = None;
            open.faces_wanted = false;
            self.layout += 1;
        }
        true
    }

    /// The argument as a tree, for the Argument Navigator: the tree the
    /// diagram is laid out from, so the two agree. `None` when nothing is
    /// open. It needs no fonts.
    pub fn outline(&self) -> Option<Outline> {
        self.outline_placed().map(|(outline, _)| outline)
    }

    /// The outline, with the index in the view's edges of the line that
    /// puts each row under the row above it (`af_layout::OutlineRow::edge`).
    pub(crate) fn outline_placed(&self) -> Option<(Outline, Vec<Option<usize>>)> {
        let view = &self.open.as_ref()?.view;
        let laid = af_layout::outline(view);
        let edges = laid.iter().map(|row| row.edge).collect();
        let roles = af_sccg::roles(view);
        let rows = laid
            .into_iter()
            .map(|row| {
                let node = &view.nodes[row.node];
                OutlineRow {
                    id: node.id.clone(),
                    level: count(row.level),
                    kind: convert::node_kind(node.kind),
                    undeveloped: node.undeveloped,
                    identifier: node.shown_identifier(),
                    module: node.module_shown.clone(),
                    name: node.name.clone(),
                    statement: node.statement.clone(),
                    name_language: node.name_language.clone(),
                    statement_language: node.statement_language.clone(),
                    reference: row.reference,
                    defeated: node.defeated,
                    supported_by_contract: node.supported_by_contract,
                    uninstantiated: node.uninstantiated,
                    public: node.public,
                    away: node.away.as_ref().map(|away| away.module_name.clone()),
                    reviewable: roles.contains_key(node.id.as_str()),
                    relation: row.edge.map(|edge| {
                        let edge = &view.edges[edge];
                        match edge.kind {
                            af_gsn::view::EdgeKind::SupportedBy => OutlineRelation::Supports,
                            af_gsn::view::EdgeKind::InContextOf => OutlineRelation::InContextOf,
                            af_gsn::view::EdgeKind::Challenge if edge.to_relationship => {
                                OutlineRelation::ChallengesLine
                            }
                            af_gsn::view::EdgeKind::Challenge => OutlineRelation::Challenges,
                            af_gsn::view::EdgeKind::Neutral => OutlineRelation::Neutral,
                        }
                    }),
                    line_defeated: row.edge.is_some_and(|edge| view.edges[edge].defeated),
                    line: row.edge.map(|edge| {
                        let edge = &view.edges[edge];
                        CseLine {
                            relationship: edge.relationship.clone(),
                            from: edge.from.clone(),
                            to: edge.to.clone(),
                        }
                    }),
                }
            })
            .collect();
        let mut descriptions: Vec<OutlineDescription> = Vec::new();
        for acp in &view.acps {
            if let Some(known) = descriptions.iter_mut().find(|each| each.id == acp.claim) {
                // One Claim may describe the ACPs of several lines.
                if !known.from.contains(&acp.from) {
                    known.from.push(acp.from.clone());
                }
            } else if let Some(node) = view.descriptions.iter().find(|node| node.id == acp.claim) {
                descriptions.push(OutlineDescription {
                    id: node.id.clone(),
                    identifier: node.shown_identifier(),
                    from: vec![acp.from.clone()],
                    name: node.name.clone(),
                    statement: node.statement.clone(),
                    name_language: node.name_language.clone(),
                    statement_language: node.statement_language.clone(),
                });
            }
        }
        Some((
            Outline {
                revision: self.revision,
                rows,
                descriptions,
            },
            edges,
        ))
    }

    /// Draws a shared leaf once, with a line from each node that uses it,
    /// when `once`; else once under each of them, the default (#996, View ▸
    /// Draw shared elements once). A change lays the diagram out again, at
    /// the same revision: nothing of the case changes. Answers whether
    /// anything changed.
    pub fn set_shared_leaves(&mut self, once: bool) -> bool {
        let shared = if once {
            SharedLeaves::Once
        } else {
            SharedLeaves::Copied
        };
        if shared == self.shared_leaves {
            return false;
        }
        self.shared_leaves = shared;
        if let Some(engine) = self.engine.as_mut() {
            engine.set_shared_leaves(shared);
        }
        self.layout += 1;
        if let Some(open) = self.open.as_mut() {
            open.diagram = None;
            open.faces_wanted = false;
        }
        true
    }

    /// Changes the text sizes, which lays the diagram out again.
    pub fn set_style(&mut self, style: Style) {
        // Without an engine yet, checked as the engine checks it and kept.
        let changed = match self.engine.as_mut() {
            Some(engine) => engine.set_style(style),
            None => style != self.style && Engine::style_is_usable(style),
        };
        if !changed {
            return;
        }
        self.style = style;
        self.layout += 1;
        if let Some(open) = self.open.as_mut() {
            open.diagram = None;
            open.faces_wanted = false;
        }
    }
}
