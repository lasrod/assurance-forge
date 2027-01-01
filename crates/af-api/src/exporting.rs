//! The diagram given out: as SVG, as an interactive page, and for a website.

use crate::contract::{self, Package};
use crate::drawing::{module_name, shown_view, view_kind};
use crate::refusals::{
    EXPORT_NO_MODULES, EXPORT_NOT_A_CUT, EXPORT_NOTHING_OPEN, EXPORT_PROPOSAL_SHOWN,
    EXPORT_SPLIT_MODULES,
};
use crate::{Core, convert};
use af_gsn::view::{self, View};
use af_layout::Engine;

/// The pattern's view of the copy that holds the element `id` (TP14), or
/// `None` for an element of no pattern package of the case: what the
/// pattern's diagram draws it in, where the case's view leaves it out.
pub(crate) fn copy_view(
    document: &sacm::model::Document,
    id: &str,
    language: &str,
) -> Option<view::View> {
    let copy = af_terms::scope::pattern_package_id(document, id)?;
    view::pattern_view(document, &copy, language)
}

/// The views every module's export draws, in the Case Explorer's order:
/// each argument package's and contract module's argument view (R30), and
/// each module of modules' architecture view (MX21, CA9), after its
/// argument view when it mixes the two. `true` marks an architecture view.
/// The export dialog counts the files by the same rule from the packages
/// (`moduleFiles` in ui/src/export/ExportSvgDialog.tsx): a change here changes it.
fn export_views(packages: Vec<Package>) -> Vec<(String, bool)> {
    let mut views = Vec::new();
    for package in packages {
        // A pattern package's diagram is the pattern's, not the case's (TP14).
        if package.opens && !package.pattern {
            views.push((package.id.clone(), false));
        }
        if package.architecture && package.holds_modules {
            views.push((package.id, true));
        }
    }
    views
}

/// The name of `element`, or `unnamed`, the interface's words, where it has
/// none: as a piece of a title, with its language (#1190).
pub(crate) fn named_part(
    element: Option<sacm::model::SacmElement<'_>>,
    unnamed: &str,
) -> af_export::page::TitlePart {
    let name = element
        .and_then(|element| element.name())
        .and_then(|name| name.content())
        .map(str::trim)
        .filter(|name| !name.is_empty());
    af_export::page::TitlePart {
        text: name.unwrap_or(unnamed).to_owned(),
        language: name.map(|_| convert::name_language(element)),
    }
}

/// An exported diagram's title (DX4): `package`'s diagram or the whole
/// case's, its argument view or, with `architecture`, its architecture
/// view (contracts plan CA9), in `words`. Cut where it quotes the case's
/// text, each in its own language (#1190).
fn diagram_title(
    document: &sacm::model::Document,
    package: Option<&str>,
    architecture: bool,
    words: &contract::ExportWords,
) -> (String, Vec<af_export::page::TitlePart>) {
    let case = document
        .roots()
        .find(|root| root.kind() == sacm::model::ElementKind::AssuranceCasePackage);
    let case = named_part(case, &words.unnamed_case);
    let (module_title, case_title) = if architecture {
        (
            &words.module_architecture_title,
            &words.case_architecture_title,
        )
    } else {
        (&words.module_title, &words.case_title)
    };
    let module = package.map(|id| named_part(document.get(id), &words.unnamed_module));
    let template = if module.is_some() {
        module_title
    } else {
        case_title
    };
    let quoted: Vec<(&str, &af_export::page::TitlePart)> = std::iter::once(("case", &case))
        .chain(module.as_ref().map(|module| ("module", module)))
        .collect();
    let values: Vec<(&str, &str)> = quoted
        .iter()
        .map(|(name, part)| (*name, part.text.as_str()))
        .collect();
    let parts: Vec<af_export::page::TitlePart> = af_export::fill_parts(template, &values)
        .into_iter()
        .map(|(text, value)| af_export::page::TitlePart {
            text: text.to_owned(),
            language: value.and_then(|value| quoted[value].1.language.clone()),
        })
        .collect();
    let title = parts.iter().map(|part| part.text.as_str()).collect();
    (title, parts)
}

/// An exported diagram's description (DX4): what `laid` draws, counted;
/// the modules and contract modules of an architecture view (CA9).
fn diagram_description(
    laid: &af_layout::Diagram,
    architecture: bool,
    words: &contract::ExportWords,
) -> String {
    let counts = af_export::counts(laid);
    if architecture {
        return af_export::fill(
            &words.architecture_description,
            &[
                ("modules", &counts.modules.to_string()),
                ("contracts", &counts.contracts.to_string()),
            ],
        );
    }
    af_export::fill(
        &words.description,
        &[
            ("goals", &counts.goals.to_string()),
            ("strategies", &counts.strategies.to_string()),
            ("solutions", &counts.solutions.to_string()),
            ("undeveloped", &counts.undeveloped.to_string()),
        ],
    )
}

/// Marks where the statements of `laid`'s nodes use the glossary's terms
/// (L5), on the lines `engine` set them on: the canvas's underlines and an
/// export's, from one geometry.
pub(crate) fn mark_terms(
    engine: &mut Engine,
    document: &sacm::model::Document,
    view: &View,
    language: &str,
    laid: &mut af_layout::Diagram,
) {
    let found = af_terms::glossary(document, language);
    if found
        .packages
        .iter()
        .all(|package| package.terms.is_empty())
    {
        return;
    }
    let matcher = af_terms::Matcher::new(&found);
    let statements: std::collections::HashMap<&str, &str> = view
        .nodes
        .iter()
        .filter_map(|node| Some((node.id.as_str(), node.statement.as_deref()?)))
        .collect();
    let mut marker = engine.term_marker();
    // A shared leaf is drawn once under each node it supports: its uses are
    // found once.
    let mut found: std::collections::HashMap<&str, Vec<_>> = std::collections::HashMap::new();
    for node in &mut laid.nodes {
        let Some((id, statement)) = statements.get_key_value(node.id.as_str()) else {
            continue;
        };
        let uses = found.entry(id).or_insert_with(|| {
            matcher
                .find(statement)
                .into_iter()
                .map(|occurrence| (occurrence.start..occurrence.end, occurrence.term))
                .collect()
        });
        if !uses.is_empty() {
            node.terms = marker.term_marks(node, statement, uses);
        }
    }
}

/// Marks the web addresses the drawn names and statements of `laid`'s
/// nodes hold (#1038, CS4), on the lines `engine` set them on.
pub(crate) fn mark_links(engine: &mut Engine, view: &View, laid: &mut af_layout::Diagram) {
    let texts: std::collections::HashMap<&str, (Option<&str>, Option<&str>)> = view
        .nodes
        .iter()
        .chain(&view.descriptions)
        .filter(|node| {
            [&node.name, &node.statement]
                .into_iter()
                .flatten()
                .any(|text| text.contains("http://") || text.contains("https://"))
        })
        .map(|node| {
            (
                node.id.as_str(),
                (node.name.as_deref(), node.statement.as_deref()),
            )
        })
        .collect();
    if texts.is_empty() {
        return;
    }
    let mut marker = engine.term_marker();
    for node in &mut laid.nodes {
        if let Some((name, statement)) = texts.get(node.id.as_str()) {
            node.links = marker.link_marks(node, *name, *statement);
        }
    }
}

/// Marks the identifier of each Solution of `laid` whose locations hold one
/// web address, in `language`, as that address (#2019): a click there opens
/// it. With several nothing says which would open, so none is marked: its
/// menu lists them. An away solution's evidence is the cited one's (V1).
/// After [`mark_links`], whose addresses are counted first.
pub(crate) fn mark_evidence(
    document: &sacm::model::Document,
    view: &View,
    language: &str,
    laid: &mut af_layout::Diagram,
) {
    let mut opens: std::collections::HashMap<&str, String> = std::collections::HashMap::new();
    for node in &view.nodes {
        if node.kind != af_gsn::view::NodeKind::Solution || node.away.is_some() {
            continue;
        }
        let locations = af_registers::evidence::locations(document, &node.id, language);
        // The candidates, as the page's parser says which of them opens.
        let addresses: std::collections::BTreeSet<&str> = locations
            .iter()
            .flat_map(|text| {
                af_weblink::candidates(text)
                    .into_iter()
                    .map(move |range| &text[range])
            })
            .collect();
        if let (Some(address), 1) = (addresses.first(), addresses.len()) {
            opens.insert(node.id.as_str(), (*address).to_owned());
        }
    }
    if opens.is_empty() {
        return;
    }
    for node in &mut laid.nodes {
        let Some(address) = opens.get(node.id.as_str()) else {
            continue;
        };
        let occurrence = node
            .links
            .iter()
            .map(|mark| mark.occurrence.saturating_add(1))
            .max()
            .unwrap_or(0);
        let marks: Vec<af_layout::LinkMark> = node
            .text
            .iter()
            .filter(|line| line.role == af_layout::TextRole::Identifier)
            .map(|line| af_layout::LinkMark {
                address: address.clone(),
                occurrence,
                x: line.x,
                baseline: line.baseline,
                width: line.width,
                size: line.size,
            })
            .collect();
        node.links.extend(marks);
    }
}

/// The problems an interactive export carries (X7, DX16): the list's errors
/// and warnings, as codes and arguments. Information is not a defect, and
/// the review's open findings are their own choice (`export_findings`),
/// without the agent that filed them.
fn export_problems(list: Vec<contract::Problem>) -> Vec<af_export::page::Problem> {
    use af_export::page::{Argument, Named, Problem, Severity};
    list.into_iter()
        .filter(|problem| problem.source != contract::ProblemSource::Review)
        .filter_map(|problem| {
            let severity = match problem.severity {
                contract::ProblemSeverity::Error => Severity::Error,
                contract::ProblemSeverity::Warning => Severity::Warning,
                contract::ProblemSeverity::Info => return None,
            };
            Some(Problem {
                code: problem.code,
                requirement: problem.requirement,
                severity,
                arguments: problem
                    .arguments
                    .into_iter()
                    .map(|argument| {
                        let value = match argument.value {
                            contract::ArgumentValue::Text(text) => Argument::Text(text),
                            contract::ArgumentValue::Count(count) => Argument::Count(count),
                        };
                        (argument.name, value)
                    })
                    .collect(),
                elements: problem
                    .elements
                    .into_iter()
                    .map(|element| Named {
                        id: element.id,
                        identifier: element.identifier,
                        kind: element.kind.map(view_kind),
                    })
                    .collect(),
            })
        })
        .collect()
}

/// The review's open findings an interactive export carries (X7, DX16):
/// those on a node of the case, stale or not, each with the guidelines it
/// cites and their titles in the catalogue, what is wrong and how to repair
/// it. Never the reviewer, the agent's client, when it was filed or
/// resolved: names are personal data, and the review's own record stays in
/// the report (DL18).
fn export_findings(
    document: &sacm::model::Document,
    view: &View,
    review: &af_review::Review,
) -> Vec<af_export::page::Finding> {
    // A catalogue that did not load leaves out the titles and whether a
    // finding is stale, not the findings: one whose node is gone is dropped
    // with the nodes not drawn (`af_export::page`).
    let catalogue = af_sccg::built_in().ok();
    review
        .findings()
        .iter()
        .filter(|finding| finding.is_open_in(view))
        .filter_map(|finding| {
            let state = catalogue.map(|catalogue| {
                let case = af_review::Case {
                    document,
                    view,
                    catalogue,
                };
                review.state(case, finding)
            });
            let stale = match state {
                Some(af_review::State::Orphaned) => return None,
                Some(af_review::State::Stale(_)) => true,
                Some(af_review::State::Current) | None => false,
            };
            Some(af_export::page::Finding {
                id: finding.id.clone(),
                node: finding.node.clone(),
                guidelines: finding
                    .guidelines
                    .iter()
                    .map(|id| {
                        let title = catalogue
                            .and_then(|catalogue| catalogue.guideline(id))
                            .map(|guideline| guideline.title.clone());
                        (id.clone(), title)
                    })
                    .collect(),
                problem: finding.problem.clone(),
                repair: finding.repair.clone(),
                stale,
            })
        })
        .collect()
}

impl Core {
    /// What the export dialog offers to split the diagram shown at (X2):
    /// the stem of the files' names for the case's file `file`, and the
    /// nodes [`af_export::split::can_cut`] allows, none in an architecture
    /// view (contracts plan CA9). `None` when nothing is open.
    pub fn export_split_offer(&self, file: &str) -> Option<contract::ExportSplitOffer> {
        let open = self.open.as_ref()?;
        if open.architecture {
            return Some(contract::ExportSplitOffer {
                stem: af_export::case_stem(file),
                cuts: Vec::new(),
            });
        }
        let shown = open
            .package
            .as_deref()
            .and_then(|id| shown_view(open.session.document(), &open.view, id, &open.reads));
        let view = shown.as_ref().unwrap_or(&open.view);
        Some(contract::ExportSplitOffer {
            stem: af_export::case_stem(file),
            cuts: af_export::split::cuttable_ids(view),
        })
    }

    /// File ▸ Export ▸ Diagram as SVG… (X1 of
    /// `docs/roadmap/diagram-export.md`), its faces not yet embedded: the
    /// diagram shown, or every argument package, drawn as the canvas draws
    /// it (DX2), in `request`'s look and words, with what each face draws.
    /// `af_export::pack` embeds the faces: the desktop at once, after the
    /// core is let go, and the browser in the module it loads on the first
    /// export (DX3). Nothing of the case changes.
    ///
    /// # Errors
    ///
    /// The `AF-EXPORT-*` code of why not: nothing is open or the fonts have
    /// not been handed in (`AF-EXPORT-001`), a proposal is shown, which is
    /// not the case (`AF-EXPORT-002`), every module was asked of a case
    /// with none (`AF-EXPORT-004`), text shapes beyond what a subset of
    /// its face carries (`AF-EXPORT-006`), the diagram was asked to be split
    /// at a node it cannot be cut at (`AF-EXPORT-009`), or a split was asked
    /// of every module (`AF-EXPORT-010`).
    pub fn export_svg(
        &mut self,
        request: &contract::SvgExport,
    ) -> Result<af_export::Export, &'static str> {
        // The argument packages and the contract modules (R30), depth first
        // in document order, as the Case Explorer lists them, and the
        // architecture view of each module of modules after its argument
        // view, if it has one (CA9).
        let modules: Vec<(String, bool)> = match request.scope {
            contract::ExportScope::Shown => Vec::new(),
            contract::ExportScope::Modules => export_views(self.packages()),
        };
        let (Some(open), Some(engine)) = (self.open.as_ref(), self.engine.as_mut()) else {
            return Err(EXPORT_NOTHING_OPEN);
        };
        if open.proposed.is_some() {
            return Err(EXPORT_PROPOSAL_SHOWN);
        }
        if request.scope == contract::ExportScope::Modules && modules.is_empty() {
            return Err(EXPORT_NO_MODULES);
        }
        if request.scope == contract::ExportScope::Modules && request.split.is_some() {
            return Err(EXPORT_SPLIT_MODULES);
        }
        let document = open.session.document();
        let theme = match request.theme {
            contract::ExportTheme::Light => af_layout::svg::Theme::Light,
            contract::ExportTheme::Dark => af_layout::svg::Theme::Dark,
        };
        let words = &request.words;
        let stem = af_export::case_stem(&request.file);
        let module_name = |id: &str| module_name(document, id, words);
        let language = open.reads.clone();
        // The view of `package`, or of the whole case when it is none or no
        // longer an argument package, as the canvas then shows it, and the
        // package it is of.
        let view_of = |package: Option<&str>| {
            let shown = package.and_then(|id| shown_view(document, &open.view, id, &language));
            let package = package.filter(|_| shown.is_some()).map(str::to_owned);
            (shown, package)
        };
        // The architecture view of `package`, or of the whole case (CA9),
        // derived as the canvas derives it.
        let architecture_of = |package: Option<&str>| {
            af_gsn::architecture::architecture(document, &open.view, package, &language)
                .unwrap_or_default()
        };
        // `view` drawn, titled as `package`'s diagram or the whole case's,
        // or as a fragment of it named `fragment`, with the off-diagram
        // decorators `marks` (X2); or `architecture` drawn, `view` being
        // its view.
        let mut draw = |view: &View,
                        package: Option<&str>,
                        marks: &[af_layout::OffDiagram],
                        fragment: Option<&str>,
                        architecture: Option<&af_gsn::architecture::Architecture>|
         -> Result<af_export::Unpacked, &'static str> {
            let laid = if let Some(architecture) = architecture {
                let mut laid = engine.layout_architecture(architecture);
                if !engine.wants_faces() {
                    mark_terms(
                        engine,
                        document,
                        &architecture.as_view(),
                        &language,
                        &mut laid,
                    );
                }
                laid
            } else {
                let mut laid = if marks.is_empty() {
                    engine.layout(view)
                } else {
                    engine.layout_split(view, marks)
                };
                if !engine.wants_faces() {
                    mark_terms(engine, document, view, &language, &mut laid);
                }
                laid
            };
            if engine.wants_faces() {
                return Err(contract::FACES_WANTED);
            }
            let (title, _) = diagram_title(document, package, architecture.is_some(), words);
            let title = match fragment {
                Some(name) => af_export::fill(
                    &words.fragment_title,
                    &[("title", &title), ("fragment", name)],
                ),
                None => title,
            };
            let description = diagram_description(&laid, architecture.is_some(), words);
            let nodes: std::collections::HashMap<&str, &view::Node> = view
                .nodes
                .iter()
                .map(|node| (node.id.as_str(), node))
                .collect();
            let picture = af_export::picture(
                engine,
                &laid,
                theme,
                &af_layout::svg::Words {
                    title: &title,
                    description: &description,
                    language: &self.language,
                    texts: Some(&language),
                },
                &words.notice,
                |node| {
                    nodes
                        .get(node.id.as_str())
                        .and_then(|node| af_export::node_title(node))
                },
            )
            .map_err(af_export::Refusal::code)?;
            Ok(picture.unpacked())
        };
        match (request.scope, &request.split) {
            (contract::ExportScope::Shown, None) if open.architecture => {
                let architecture = architecture_of(open.package.as_deref());
                let file = draw(
                    &architecture.as_view(),
                    open.package.as_deref(),
                    &[],
                    None,
                    Some(&architecture),
                )?;
                Ok(af_export::Export::Svg {
                    name: format!("{stem}.svg"),
                    file: Box::new(file),
                })
            }
            (contract::ExportScope::Shown, None) => {
                let (shown, package) = view_of(open.package.as_deref());
                let view = shown.as_ref().unwrap_or(&open.view);
                Ok(af_export::Export::Svg {
                    name: format!("{stem}.svg"),
                    file: Box::new(draw(view, package.as_deref(), &[], None, None)?),
                })
            }
            // An architecture view is not split: it has no node to cut at.
            (_, Some(_)) if open.architecture => Err(EXPORT_NOT_A_CUT),
            // The diagram shown, split at the nodes the user picked (X2):
            // `<case>-<n>.svg` for each fragment, in one `.zip`.
            (_, Some(split)) => {
                let (shown, package) = view_of(open.package.as_deref());
                let view = shown.as_ref().unwrap_or(&open.view);
                let cuts: Vec<&str> = split.cuts.iter().map(|cut| cut.node.as_str()).collect();
                let fragments =
                    af_export::split::split(view, &cuts).map_err(|_| EXPORT_NOT_A_CUT)?;
                let names: Vec<&str> = std::iter::once(split.first.as_str())
                    .chain(split.cuts.iter().map(|cut| cut.name.as_str()))
                    .collect();
                let mut files: Vec<(String, af_export::Unpacked)> = Vec::new();
                for (n, fragment) in fragments.iter().enumerate() {
                    let marks: Vec<af_layout::OffDiagram> = fragment
                        .marks
                        .iter()
                        .map(|mark| af_layout::OffDiagram {
                            node: mark.node.clone(),
                            up: mark.up,
                            label: mark
                                .fragments
                                .iter()
                                .map(|&other| names[other])
                                .collect::<Vec<_>>()
                                .join(&words.separator),
                        })
                        .collect();
                    let file = draw(
                        &fragment.view,
                        package.as_deref(),
                        &marks,
                        Some(names[n]),
                        None,
                    )?;
                    files.push((format!("{stem}-{}.svg", n + 1), file));
                }
                Ok(af_export::Export::Zip {
                    name: format!("{stem}.zip"),
                    files,
                })
            }
            (contract::ExportScope::Modules, None) => {
                let mut files: Vec<(String, af_export::Unpacked)> = Vec::new();
                for (id, architecture) in &modules {
                    let file = if *architecture {
                        let architecture = architecture_of(Some(id));
                        draw(
                            &architecture.as_view(),
                            Some(id),
                            &[],
                            None,
                            Some(&architecture),
                        )?
                    } else {
                        let (shown, package) = view_of(Some(id));
                        let view = shown.as_ref().unwrap_or(&open.view);
                        draw(view, package.as_deref(), &[], None, None)?
                    };
                    let stem = af_export::file_stem(&module_name(id))
                        .or_else(|| af_export::file_stem(&words.unnamed_module))
                        .unwrap_or_else(|| "module".to_owned());
                    // `<module>-architecture.svg` beside `<module>.svg`.
                    let stem = if *architecture {
                        format!("{stem}-architecture")
                    } else {
                        stem
                    };
                    let name = af_export::unique_name(
                        &stem,
                        "svg",
                        files.iter().map(|(name, _)| name.as_str()),
                    );
                    files.push((name, file));
                }
                Ok(af_export::Export::Zip {
                    name: format!("{stem}.zip"),
                    files,
                })
            }
        }
    }

    /// File ▸ Export ▸ Interactive Diagram… (X3 of
    /// `docs/roadmap/diagram-export.md`), its faces not yet embedded: the
    /// diagram shown as one HTML page, `<case>.html`, with `request`'s
    /// viewer and words: the drawing of [`Core::export_svg`] as data
    /// (DX11), each node's details and the argument's outline, which the
    /// viewer reads (DX13, DX22); and what `request.reading` lets readers
    /// see (X4): the descriptions, the glossary's terms the diagrams use,
    /// every other argument package and contract module (R30) as a view of
    /// its own, and each node's SACM class and declaration. `af_export::pack` embeds the faces and
    /// writes the page, as for an SVG. Nothing of the case changes.
    ///
    /// With `request.kit`, File ▸ Export ▸ Diagram for a Website… (X5): the
    /// same views and reading as the website kit, `<case>.zip`, its viewer
    /// the module `request.viewer` hands in (`af_export::kit`).
    ///
    /// # Errors
    ///
    /// As [`Core::export_svg`]: `AF-EXPORT-001`, `AF-EXPORT-002` and
    /// `AF-EXPORT-006`; and `AF-EXPORT-011` for a viewer the page cannot
    /// hold.
    pub fn export_page(
        &mut self,
        request: &contract::PageExport,
    ) -> Result<af_export::Export, &'static str> {
        let reading = request.reading;
        // The argument packages and the contract modules (R30), depth first
        // in document order, as the Case Explorer lists them: each a view of
        // its own with modules on, as every module's SVG export has them.
        // A module of modules' architecture view is a view too (CA9).
        let packages: Vec<(String, bool)> = if reading.modules {
            export_views(self.packages())
        } else {
            Vec::new()
        };
        // X7: the problem list at this revision and the evidence register,
        // as the panels have them, when chosen. The list is the app's, its
        // filters aside: it holds the CSE register's problems while the user
        // has that register's tab on (PL2), as the Problems panel does.
        let problems = if reading.problems {
            self.problems().map(|list| export_problems(list.problems))
        } else {
            None
        };
        let locations = if reading.evidence {
            self.evidence().map(|register| {
                register
                    .rows
                    .into_iter()
                    .map(|row| {
                        let texts = row
                            .locations
                            .into_iter()
                            .map(|location| {
                                // Of the value shown, as the evidence register has it (#1190).
                                let shown = location.texts.shown.map(|shown| shown as usize);
                                let values = location.texts.values.into_iter();
                                let shown = shown.and_then(|shown| values.into_iter().nth(shown));
                                af_export::page::Location {
                                    text: location.text,
                                    language: shown.and_then(|value| value.lang),
                                }
                            })
                            .collect();
                        (row.id, texts)
                    })
                    .collect()
            })
        } else {
            None
        };
        let (Some(open), Some(engine)) = (self.open.as_ref(), self.engine.as_mut()) else {
            return Err(EXPORT_NOTHING_OPEN);
        };
        if open.proposed.is_some() {
            return Err(EXPORT_PROPOSAL_SHOWN);
        }
        let document = open.session.document();
        let words = &request.words;
        let language = open.reads.clone();
        let architecture_of = |package: Option<&str>| {
            af_gsn::architecture::architecture(document, &open.view, package, &language)
                .unwrap_or_default()
        };
        // The diagram shown, then every other argument package's and
        // contract module's, and every other module of modules'
        // architecture view; an architecture view with the architecture it
        // draws.
        type Of<'v> = (
            Option<&'v str>,
            std::borrow::Cow<'v, View>,
            Option<af_gsn::architecture::Architecture>,
        );
        let mut views: Vec<Of<'_>> = Vec::new();
        let main_package = if open.architecture {
            let architecture = architecture_of(open.package.as_deref());
            views.push((
                open.package.as_deref(),
                std::borrow::Cow::Owned(architecture.as_view()),
                Some(architecture),
            ));
            open.package.as_deref()
        } else {
            let shown = open
                .package
                .as_deref()
                .and_then(|id| shown_view(document, &open.view, id, &open.reads));
            let package = open.package.as_deref().filter(|_| shown.is_some());
            views.push((
                package,
                shown.map_or(
                    std::borrow::Cow::Borrowed(&open.view),
                    std::borrow::Cow::Owned,
                ),
                None,
            ));
            package
        };
        for (id, architecture) in &packages {
            if Some(id.as_str()) == main_package && *architecture == open.architecture {
                continue;
            }
            if *architecture {
                let architecture = architecture_of(Some(id));
                views.push((
                    Some(id.as_str()),
                    std::borrow::Cow::Owned(architecture.as_view()),
                    Some(architecture),
                ));
            } else if let Some(view) = view::of_package(document, &open.view, id) {
                views.push((Some(id.as_str()), std::borrow::Cow::Owned(view), None));
            }
        }
        let mut drawn = Vec::with_capacity(views.len());
        for (package, view, architecture) in &views {
            let laid = if let Some(architecture) = architecture {
                let mut laid = engine.layout_architecture(architecture);
                if !engine.wants_faces() {
                    mark_terms(
                        engine,
                        document,
                        &architecture.as_view(),
                        &language,
                        &mut laid,
                    );
                }
                laid
            } else {
                let mut laid = engine.layout(view);
                if !engine.wants_faces() {
                    mark_terms(engine, document, view, &language, &mut laid);
                }
                laid
            };
            if engine.wants_faces() {
                return Err(contract::FACES_WANTED);
            }
            let title = diagram_title(document, *package, architecture.is_some(), words);
            let description = diagram_description(&laid, architecture.is_some(), words);
            let module = package.map(|id| af_export::page::Module {
                id: id.to_owned(),
                identifier: view::module_identifier(document, id).unwrap_or_else(|| id.to_owned()),
                name: document
                    .get(id)
                    .and_then(|package| package.name().and_then(|name| name.content()))
                    .map(str::trim)
                    .filter(|name| !name.is_empty())
                    .map(str::to_owned),
            });
            drawn.push((laid, title, description, module));
        }
        let nodes = || views.iter().flat_map(|(_, view, _)| &view.nodes);
        let glossary = reading.glossary.then(|| {
            let found = af_terms::glossary(document, &language);
            let matcher = af_terms::Matcher::new(&found);
            let mut uses = std::collections::HashMap::new();
            for node in nodes() {
                let Some(statement) = node.statement.as_deref() else {
                    continue;
                };
                let found: Vec<(std::ops::Range<usize>, String)> = matcher
                    .find(statement)
                    .into_iter()
                    .map(|occurrence| {
                        (
                            occurrence.start..occurrence.end,
                            occurrence.term.to_string(),
                        )
                    })
                    .collect();
                if !found.is_empty() {
                    uses.insert(node.id.clone(), found);
                }
            }
            af_export::page::Glossary {
                terms: found
                    .packages
                    .into_iter()
                    .flat_map(|package| package.terms)
                    .map(|term| af_export::page::Term {
                        // Each text's language, as a node's statement has it (#1190).
                        name_language: convert::name_language(document.get(&term.id)),
                        definition_language: af_terms::text::in_language_tag(
                            document,
                            &convert::description_values(document.get(&term.id)),
                            &language,
                        )
                        .map(str::to_owned),
                        id: term.id,
                        kind: match term.kind {
                            af_terms::TermKind::Term => "term",
                            af_terms::TermKind::Expression => "expression",
                        },
                        name: term.name,
                        value: term.value,
                        definition: term.definition,
                    })
                    .collect(),
                uses,
            }
        });
        let sacm = reading.sacm.then(|| {
            nodes()
                .filter_map(|node| {
                    let element = document.get(node.id.as_str())?;
                    Some((
                        node.id.clone(),
                        af_export::page::Sacm {
                            class: element.kind().name().to_owned(),
                            declaration: element
                                .assertion_declaration()
                                .map(|declaration| declaration.as_str().to_owned()),
                        },
                    ))
                })
                .collect()
        });
        let shown: Vec<af_export::page::Shown<'_>> = views
            .iter()
            .zip(&drawn)
            .map(
                |((_, view, architecture), (laid, (title, title_parts), description, module))| {
                    af_export::page::Shown {
                        view,
                        diagram: laid,
                        title,
                        title_parts,
                        description,
                        module: module.clone(),
                        architecture: architecture.is_some(),
                    }
                },
            )
            .collect();
        let Some((main, modules)) = shown.split_first() else {
            return Err(EXPORT_NOTHING_OPEN);
        };
        let viewer = af_export::page::Viewer {
            script: request.viewer.script.clone(),
            style: request.viewer.style.clone(),
        };
        let findings = reading
            .findings
            .then(|| export_findings(document, &open.view, &open.review));
        let reading = af_export::page::Reading {
            texts: Some(language),
            descriptions: reading.descriptions,
            glossary,
            sacm,
            locations,
            problems,
            findings,
        };
        let stem = af_export::case_stem(&request.file);
        // The website kit (X5): the same views and reading, as files.
        if let Some(kit) = &request.kit {
            let kit = af_export::kit::kit(
                engine,
                main,
                modules,
                &self.language,
                &words.notice,
                &viewer,
                &reading,
                &stem,
                &kit.readme,
                &af_export::kit::Unopened {
                    why: &kit.unopened.why,
                    serve: &kit.unopened.serve,
                    command: &kit.unopened.command,
                    open: &kit.unopened.open,
                    instead: &kit.unopened.instead,
                },
            )
            .map_err(af_export::Refusal::code)?;
            return Ok(af_export::Export::Kit {
                name: format!("{stem}.zip"),
                kit: Box::new(kit),
            });
        }
        let page = af_export::page::page(
            engine,
            main,
            modules,
            &self.language,
            &words.notice,
            &viewer,
            &reading,
        )
        .map_err(af_export::Refusal::code)?;
        Ok(af_export::Export::Html {
            name: format!("{stem}.html"),
            page: Box::new(page),
        })
    }
}
