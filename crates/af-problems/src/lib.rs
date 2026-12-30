//! The problem list.
//!
//! Eight sources make one list (plan decision P1,
//! `docs/roadmap/milestone-1-problems.md`, and PL1 of
//! `docs/roadmap/milestone-3-problems.md`):
//!
//! - **Read**: what libSACM's strict read reported, about the file as read,
//!   and its texts with no language ([`UNTAGGED`], #1307);
//! - **SACM**: what libSACM's validation finds in the document;
//! - **GSN**: where the argument breaks GSN's rules (`af_gsn::wellformed`),
//!   and where a pattern file breaks a pattern's (`af_gsn::parameters`);
//! - **Diagram**: what the GSN view does not draw, or draws neutral;
//! - **Evidence**: the evidence register's (`af_registers::problems`);
//! - **Glossary**: the glossary's, in a case with one (`af_terms::problems`);
//! - **Guidelines**: SCCG's pre-checks' candidates (SG6);
//! - **Review**: the open findings of the session's review ([`with_review`],
//!   FI10 of "Review findings" in `ARCHITECTURE.md`), which come from the
//!   review, not from the file.
//!
//! Each problem is a code with its arguments and the SACM ids it is about;
//! the frontend words it (P5). The list is ordered by severity, then by
//! source, then in the order each source found them (P6).
//!
//! It holds no state and does no I/O: it builds for `wasm32-unknown-unknown`.

use af_gsn::view::{Code as ViewCode, View};
use af_gsn::wellformed;
use sacm::diagnostic::{ArgumentValue, Diagnostic, Severity as SacmSeverity};
use sacm::model::Document;

/// How much a problem matters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    /// The content is wrong: it does not conform, or breaks GSN.
    Error,
    /// Questionable, unfinished or stale, but usable.
    Warning,
    /// Nothing is wrong: something the user should know, such as what the
    /// diagram does not draw.
    Info,
}

/// Where a problem comes from, in the order the list shows them (P6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Source {
    Gsn,
    Sacm,
    Read,
    Diagram,
    Evidence,
    Glossary,
    /// SCCG's deterministic pre-checks (milestone 3, step 5; SG6): candidates.
    Guidelines,
    /// The review's open findings (milestone 4, step 1; FI10).
    Review,
}

/// A value a problem's words take.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Text(String),
    Count(u64),
}

/// One problem.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub source: Source,
    pub severity: Severity,
    /// Such as `AF-GSN-001`, `SACM-REF-001` or `AF-VIEW-003`.
    pub code: String,
    /// The requirement it enforces: a GSN v3 requirement, or the row of
    /// libSACM's functionality matrix.
    pub requirement: Option<String>,
    /// libSACM's template id, such as `SACM-MULT-001/too-many`: which form of
    /// the code it is.
    pub template: Option<String>,
    /// The values its words take, by name.
    pub arguments: Vec<(String, Value)>,
    /// The SACM ids of the elements it is about, in the order that matters
    /// to it: the first is the one to show.
    pub elements: Vec<String>,
    /// The SACM id of the relationship it is about, if any.
    pub relationship: Option<String>,
    /// Where in the file, for what libSACM reported reading it.
    pub line: Option<u32>,
    pub column: Option<u32>,
    /// The `lang` of each argument that quotes a case's text, by the
    /// argument's name (WCAG 3.1.2, #1190): a resource's or an artifact's
    /// name (AF-REG-003, AF-REG-005), a glossary finding's text. None for a text with no language, which
    /// is read as English (#1307); `""` for a term's text, which is in no
    /// language (LG7). An argument not listed is in the interface's words,
    /// or an identifier.
    pub languages: Vec<(String, Option<String>)>,
}

/// The list: `read`, what libSACM reported reading the file; the validation
/// of `document`; the GSN checks of `view`, the view of `document`; what
/// `view` does not draw; the evidence register's and the glossary's; and
/// SCCG's pre-checks' candidates. The CSE register raises none: a Goal with
/// nothing under it is SCCG's EV.1 candidate when it is a claim, GSN's
/// AF-GSN-037 when it is a counter goal (PF6 and PF7 of
/// `docs/roadmap/problem-filters.md`, #1329).
pub fn problems(read: &[Diagnostic], document: &Document, view: &View) -> Vec<Problem> {
    sorted(found(read, document, view))
}

/// [`problems`] of a file opened read-only as a GSN Metamodel file (GF-1,
/// GM4), `read` its tolerant read: each finding about the file's format
/// whose consequence the view fully accounts for in what it draws is
/// Information (decided by the maintainer on 18 December 2026, #1023):
///
/// - each element typed with `xsi:type` (SACM-XMI-010/xsi-type);
/// - each element's GSN class kept as its subclass
///   (SACM-XMI-003/subclass-type-kept), which the view draws it by;
/// - each GSN attribute kept that the view draws, a boolean on its own
///   class (SACM-XMI-003/attribute-kept,
///   [`af_gsn::metamodel::draws_attribute`]);
/// - each line into a Context, Choice or AwayContext the view draws, which
///   libSACM keeps and so does not check (SACM-REF-003/preserved-target);
///   the node says why with its own code (AF-VIEW-028 to AF-VIEW-030).
///
/// Every other finding keeps its severity: one about the argument, such as
/// AF-GSN-007 for a Strategy between two Goals, or about content that is
/// lost or not drawn, such as an attribute the view does not read.
pub fn gsn_metamodel_problems(
    read: &[Diagnostic],
    document: &Document,
    view: &View,
) -> Vec<Problem> {
    let mut list = found(read, document, view);
    let drawn: std::collections::HashSet<&str> =
        view.nodes.iter().map(|node| node.id.as_str()).collect();
    let drawn_foreign: std::collections::HashSet<&str> =
        af_gsn::metamodel::kept(document, af_terms::text::DEFAULT_LANGUAGE)
            .into_iter()
            .map(|kept| kept.id)
            .filter(|id| drawn.contains(id))
            .collect();
    for problem in &mut list {
        if problem.severity != Severity::Info
            && format_note(problem, document, view, &drawn_foreign)
        {
            problem.severity = Severity::Info;
        }
    }
    sorted(list)
}

/// Whether `problem` is one of the notes about a GSN Metamodel file's
/// format that [`gsn_metamodel_problems`] makes Information; `view` the
/// view of `document`, `drawn_foreign` the ids of the Contexts, Choices and AwayContexts the view draws.
fn format_note(
    problem: &Problem,
    document: &Document,
    view: &View,
    drawn_foreign: &std::collections::HashSet<&str>,
) -> bool {
    let element = || {
        problem
            .elements
            .first()
            .and_then(|id| document.get(id.as_str()))
    };
    let text = |name: &str| {
        problem
            .arguments
            .iter()
            .find(|(argument, _)| argument == name)
            .and_then(|(_, value)| match value {
                Value::Text(text) => Some(text.as_str()),
                Value::Count(_) => None,
            })
    };
    match (problem.source, problem.template.as_deref()) {
        // Every form of it, on an element, a name, a text, a value of either,
        // or a proxy: each is read as xmi:type, and nothing is lost.
        (Source::Read, Some(template)) if template.starts_with("SACM-XMI-010/xsi-type") => true,
        (Source::Read, Some("SACM-XMI-003/subclass-type-kept")) => {
            element().is_some_and(|element| af_gsn::metamodel::draws_class(element, view))
        }
        (Source::Read, Some("SACM-XMI-003/attribute-kept")) => {
            match (element(), text("attribute")) {
                (Some(element), Some(name)) => {
                    af_gsn::metamodel::draws_attribute(element, name, view)
                }
                _ => false,
            }
        }
        // A line's end, drawn as a line into the node: not, say, the
        // reasoning of a line, or what an away element cites.
        (Source::Sacm, Some("SACM-REF-003/preserved-target")) => {
            let (Some(line), Some(target)) = (element(), text("target")) else {
                return false;
            };
            let id = line.id().as_str();
            af_gsn::metamodel::is_gsn_line(line)
                && matches!(text("end"), Some("source" | "target"))
                && drawn_foreign.contains(target)
                && view.edges.iter().any(|edge| {
                    edge.relationship == id
                        && !edge.to_relationship
                        && matches!(
                            edge.kind,
                            af_gsn::view::EdgeKind::SupportedBy
                                | af_gsn::view::EdgeKind::InContextOf
                        )
                        && (edge.from == target || edge.to == target)
                })
        }
        _ => false,
    }
}

/// `list` in the order the list shows (P6): by severity, then by source;
/// within a severity and source, the order found.
fn sorted(mut list: Vec<Problem>) -> Vec<Problem> {
    list.sort_by_key(|problem| (problem.severity, problem.source));
    list
}

/// Every problem of [`problems`], in the order each source found them.
fn found(read: &[Diagnostic], document: &Document, view: &View) -> Vec<Problem> {
    let validation = sacm::validation::validate(document);
    let nodes: Vec<af_terms::problems::Node<'_>> = view
        .nodes
        .iter()
        .map(|node| af_terms::problems::Node {
            id: &node.id,
            identifier: &node.identifier,
            // A term context drawn with its term's definition (T4).
            statement_of: node
                .term
                .as_ref()
                .filter(|term| term.statement)
                .map(|term| term.term.as_str()),
        })
        .collect();
    // Each pattern package of a case is checked on its own (TP8, TP13,
    // TP14): its identifiers apart from the case's, its pattern notation in
    // place.
    let shared = wellformed::Shared::of(document);
    let copies: Vec<Problem> =
        af_gsn::view::pattern_views(document, af_terms::text::DEFAULT_LANGUAGE)
            .into_iter()
            .flat_map(|shown| {
                let lookup = wellformed::Lookup::new(document, &shown);
                wellformed::check_pattern(document, &shown, &shared)
                    .into_iter()
                    .map(|finding| gsn(document, &lookup, finding))
                    .collect::<Vec<_>>()
            })
            .collect();
    let lookup = wellformed::Lookup::new(document, view);
    wellformed::check(document, view)
        .into_iter()
        .map(|finding| gsn(document, &lookup, finding))
        .chain(copies)
        .chain(
            af_gsn::parameters::check(document, view)
                .into_iter()
                .map(pattern),
        )
        .chain(validation.iter().map(|d| diagnostic(Source::Sacm, d)))
        .chain(read.iter().map(|d| diagnostic(Source::Read, d)))
        .chain(untagged(document))
        .chain(diagram(view))
        .chain(
            af_registers::problems::evidence(document, view)
                .into_iter()
                .map(|finding| register(document, Source::Evidence, finding)),
        )
        .chain(
            af_terms::problems::problems(document, &nodes)
                .into_iter()
                .map(glossary),
        )
        .chain(prechecks(document, view))
        .collect()
}

/// A GSN finding of `view`, the view of `document`, as a problem: with its
/// requirement, and for an away element's own text (AF-GSN-015) the
/// argument `differs`, which of its texts differ, by
/// [`wellformed::OwnText::as_str`], separated by spaces; for an away element
/// its module does not publish (AF-GSN-016), `module`, that module's
/// identifier (MX5), and for one of a linked file `file`, that file's name as
/// the case cites it, since a module of this case may have the same
/// identifier (SF4); for a goal cited at the top of a contract that is
/// supported in its own module (AF-GSN-026), `contract`, the contract
/// module's identifier (R28); for a defeated line no challenge targets
/// (AF-GSN-034), `line`.
fn gsn(
    document: &Document,
    lookup: &wellformed::Lookup<'_>,
    finding: wellformed::Finding,
) -> Problem {
    let arguments = if finding.rule == wellformed::Rule::AwayTextDiffers {
        let differs: Vec<&str> = finding
            .nodes
            .first()
            .and_then(|id| lookup.node(id))
            .map(|node| wellformed::differing_texts(document, node))
            .unwrap_or_default()
            .into_iter()
            .map(wellformed::OwnText::as_str)
            .collect();
        vec![("differs".to_owned(), Value::Text(differs.join(" ")))]
    } else if finding.rule == wellformed::Rule::AwayNotPublished {
        lookup
            .unpublished_module(&finding)
            .map(|module| {
                let file = finding
                    .nodes
                    .first()
                    .and_then(|id| lookup.node(id))
                    .and_then(|node| node.away.as_ref()?.file.clone());
                std::iter::once(("module".to_owned(), Value::Text(module)))
                    .chain(file.map(|file| ("file".to_owned(), Value::Text(file))))
                    .collect()
            })
            .unwrap_or_default()
    } else if finding.rule == wellformed::Rule::ContractTopSupported {
        lookup
            .contract_of_finding(&finding)
            .and_then(|contract| lookup.module_identifier(&contract))
            .map(|contract| vec![("contract".to_owned(), Value::Text(contract))])
            .unwrap_or_default()
    } else if finding.rule == wellformed::Rule::DefeatUnchallenged && finding.relationship.is_some()
    {
        // A defeated line, not a node (G7): `line`, so the words say so.
        vec![("line".to_owned(), Value::Text("true".to_owned()))]
    } else {
        Vec::new()
    };
    Problem {
        source: Source::Gsn,
        severity: match finding.rule.severity() {
            wellformed::Severity::Error => Severity::Error,
            wellformed::Severity::Warning => Severity::Warning,
            wellformed::Severity::Info => Severity::Info,
        },
        code: finding.rule.code().to_owned(),
        requirement: Some(lookup.requirement(&finding).to_owned()),
        template: None,
        arguments,
        elements: finding.nodes,
        relationship: finding.relationship,
        line: None,
        column: None,
        languages: Vec::new(),
    }
}

/// A check of a pattern file (pattern templates plan, TP8;
/// `af_gsn::parameters`) as a problem: a GSN problem, about its tokens, its
/// parameters, its nodes or the pattern itself, with the value its words
/// take.
fn pattern(finding: af_gsn::parameters::PatternFinding) -> Problem {
    Problem {
        source: Source::Gsn,
        severity: if finding.rule.is_warning() {
            Severity::Warning
        } else {
            Severity::Info
        },
        code: finding.rule.code().to_owned(),
        requirement: Some(finding.rule.requirement().to_owned()),
        template: None,
        arguments: finding
            .argument
            .into_iter()
            .map(|(name, value)| (name.to_owned(), Value::Text(value)))
            .collect(),
        elements: finding.elements,
        relationship: None,
        line: None,
        column: None,
        languages: Vec::new(),
    }
}

/// The names of libSACM's arguments whose values are English prose, not
/// names: a sentence of its own, a parser's message.
const PROSE: [&str; 5] = ["error", "message", "reason", "detail", "label"];

fn diagnostic(source: Source, diagnostic: &Diagnostic) -> Problem {
    let severity = match diagnostic.severity() {
        SacmSeverity::Error => Severity::Error,
        SacmSeverity::Warning => Severity::Warning,
        _ => Severity::Info,
    };
    let location = diagnostic.location();
    Problem {
        source,
        severity,
        code: diagnostic.code().as_str().to_owned(),
        requirement: Some(diagnostic.requirement_id())
            .filter(|id| !id.is_empty())
            .map(str::to_owned),
        template: Some(diagnostic.template().to_owned()),
        // Names, ids and counts; never libSACM's English prose, since the
        // core sends codes, not sentences (P5): what libSACM marks as prose,
        // and the arguments that held it before it marked them.
        arguments: diagnostic
            .arguments()
            .iter()
            .filter(|argument| {
                !PROSE.contains(&argument.name())
                    && !matches!(argument.value(), ArgumentValue::Prose(_))
            })
            .map(|argument| {
                let value = match argument.value() {
                    ArgumentValue::Count(count) => Value::Count(*count),
                    other => Value::Text(other.to_string()),
                };
                (argument.name().to_owned(), value)
            })
            .collect(),
        elements: diagnostic
            .affected()
            .iter()
            .map(|id| id.as_str().to_owned())
            .collect(),
        relationship: None,
        line: location.map(|location| location.line()),
        column: location.map(|location| location.column()),
        languages: Vec::new(),
    }
}

/// The case's texts with no language (#1307): read as English, nothing
/// wrong, so information. Its repair, in the editor, is the dialog that
/// tags them with the language the person chooses (#1195).
pub const UNTAGGED: &str = "AF-LANG-001";

/// [`UNTAGGED`], when `document` has texts with no language that read as
/// something: about the file as read, as what libSACM reports reading it
/// is, and about no element of it. The texts are those tagging would tag
/// (`af_gsn::commands::untagged`): never a term's text, nor one inside a
/// pattern's copy (TP14). The names of packages alone do not make it: the
/// editor names a new case, its argument package and a module it adds with
/// no language (W34, W51), and a case made in it is not one to tag.
fn untagged(document: &Document) -> Option<Problem> {
    let counted = af_gsn::commands::untagged(document, None);
    (counted.texts > counted.package_names).then(|| Problem {
        source: Source::Read,
        severity: Severity::Info,
        code: UNTAGGED.to_owned(),
        requirement: None,
        template: None,
        arguments: Vec::new(),
        elements: Vec::new(),
        relationship: None,
        line: None,
        column: None,
        languages: Vec::new(),
    })
}

/// An open finding on a node (FI10).
pub const REVIEW_OPEN: &str = "AF-REVIEW-101";
/// An open finding whose node, or catalogue, has changed since it was filed.
pub const REVIEW_STALE: &str = "AF-REVIEW-102";

/// `list` with the open findings of `review` (FI10): each a warning about
/// its node, by its id (`finding`) and its problem's first line
/// (`problem`), and the agent that filed it (`client`), if one did (FI5),
/// with its guideline ids, joined by ", ", as the requirement.
/// A resolved finding is no problem, but a challenge recorded whose counter
/// goal is no longer in the case; nor is one whose node is gone, which
/// the Review tab lists apart. The list is ordered again as [`problems`]
/// orders it.
pub fn with_review(
    mut list: Vec<Problem>,
    document: &Document,
    view: &View,
    review: &af_review::Review,
) -> Vec<Problem> {
    let Ok(catalogue) = af_sccg::built_in() else {
        return list;
    };
    let case = af_review::Case {
        document,
        view,
        catalogue,
    };
    for finding in review.findings() {
        // A challenge recorded whose counter goal is gone is open again
        // (CR7 of the challenge round).
        if !finding.is_open_in(view) {
            continue;
        }
        let code = match review.state(case, finding) {
            af_review::State::Orphaned => continue,
            af_review::State::Current => REVIEW_OPEN,
            af_review::State::Stale(_) => REVIEW_STALE,
        };
        let first = finding
            .problem
            .lines()
            .find(|line| !line.trim().is_empty())
            .unwrap_or_default();
        let mut arguments = vec![
            ("finding".to_owned(), Value::Text(finding.id.clone())),
            ("problem".to_owned(), Value::Text(first.trim().to_owned())),
        ];
        if let Some(client) = &finding.client {
            arguments.push(("client".to_owned(), Value::Text(client.clone())));
        }
        list.push(Problem {
            source: Source::Review,
            severity: Severity::Warning,
            code: code.to_owned(),
            requirement: Some(finding.guidelines.join(", ")),
            template: None,
            arguments,
            elements: vec![finding.node.clone()],
            relationship: None,
            line: None,
            column: None,
            languages: Vec::new(),
        });
    }
    // Stable: within a severity and source, the order found.
    list.sort_by_key(|problem| (problem.severity, problem.source));
    list
}

/// SCCG's pre-checks (SG6): information, each a candidate, by the check's
/// id with the guideline it relates to as its requirement; the frontend
/// words it, with the catalogue's interpretation. An EV.8 candidate for a
/// location on a branch names the branch and the location (issue #998).
/// None when the catalogue built in is refused, which its tests do not let
/// pass.
fn prechecks(document: &Document, view: &View) -> Vec<Problem> {
    let Ok(catalogue) = af_sccg::built_in() else {
        return Vec::new();
    };
    af_sccg::prechecks::prechecks(document, view, catalogue)
        .into_iter()
        .map(|candidate| Problem {
            source: Source::Guidelines,
            severity: Severity::Info,
            code: candidate.check.to_owned(),
            requirement: Some(candidate.guideline),
            template: None,
            arguments: candidate
                .moving
                .map(|moving| {
                    vec![
                        ("branch".to_owned(), Value::Text(moving.branch)),
                        ("location".to_owned(), Value::Text(moving.location)),
                    ]
                })
                .unwrap_or_default(),
            elements: vec![candidate.element],
            relationship: None,
            line: None,
            column: None,
            languages: Vec::new(),
        })
        .collect()
}

/// A finding of a register (PL3): a warning or information, about one
/// element. An element the diagram does not draw, a `Resource` or an
/// `Artifact`, is named by its name (T2) as `name`, when it has one.
fn register(
    document: &Document,
    source: Source,
    finding: af_registers::problems::Finding,
) -> Problem {
    let named = matches!(
        finding.rule,
        af_registers::problems::Rule::ResourceUncited
            | af_registers::problems::Rule::ArtifactUncited
    )
    .then(|| document.get(&finding.element))
    .flatten()
    .and_then(|element| element.name());
    let name = named
        // A name that is a term reads as the term (L8).
        .and_then(|name| af_terms::text::value_text(document, name))
        .filter(|name| !name.trim().is_empty())
        .map(|name| ("name".to_owned(), Value::Text(name.to_owned())));
    // Its own name's language, none read as English (#1307); a term's
    // text, which it reads as, is in no language (LG7).
    let languages = name
        .as_ref()
        .map(|_| {
            let language = named
                .and_then(af_terms::text::marked_language)
                .map(str::to_owned);
            ("name".to_owned(), language)
        })
        .into_iter()
        .collect();
    Problem {
        source,
        severity: if finding.rule.is_warning() {
            Severity::Warning
        } else {
            Severity::Info
        },
        code: finding.rule.code().to_owned(),
        requirement: None,
        template: None,
        arguments: name.into_iter().collect(),
        elements: vec![finding.element],
        relationship: None,
        line: None,
        column: None,
        languages,
    }
}

/// A finding of the glossary (PL3): a warning or information, with the text
/// it names (a term's text or label, or an acronym) as `text`.
fn glossary(finding: af_terms::problems::Finding) -> Problem {
    Problem {
        source: Source::Glossary,
        severity: if finding.rule.is_warning() {
            Severity::Warning
        } else {
            Severity::Info
        },
        code: finding.rule.code().to_owned(),
        requirement: None,
        template: None,
        arguments: vec![("text".to_owned(), Value::Text(finding.text))],
        elements: finding.elements,
        relationship: None,
        line: None,
        column: None,
        languages: finding
            .language
            .map(|language| ("text".to_owned(), language))
            .into_iter()
            .collect(),
    }
}

/// What the diagram does not draw, or draws neutral: the view's findings,
/// then the elements it does not place. The editor's own placeholder (R16)
/// is not a problem.
fn diagram(view: &View) -> impl Iterator<Item = Problem> + '_ {
    let findings = view.findings.iter().map(|finding| {
        let mut arguments = Vec::new();
        if let Some(end) = &finding.end {
            arguments.push(("end".to_owned(), Value::Text(end.clone())));
        }
        info(finding.code, finding.element.clone(), arguments)
    });
    let unplaced = view
        .unplaced
        .iter()
        .filter(|item| !matches!(item.code, ViewCode::Placeholder | ViewCode::AcpDescription))
        .map(|item| info(item.code, item.id.clone(), Vec::new()));
    findings.chain(unplaced)
}

fn info(code: ViewCode, element: String, arguments: Vec<(String, Value)>) -> Problem {
    Problem {
        source: Source::Diagram,
        severity: Severity::Info,
        code: code.as_str().to_owned(),
        requirement: None,
        template: None,
        arguments,
        elements: vec![element],
        relationship: None,
        line: None,
        column: None,
        languages: Vec::new(),
    }
}
