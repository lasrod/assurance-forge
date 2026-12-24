//! Away goals, assumptions and justifications added (W60 to W63 of
//! `docs/standards/sacm-gsn-mapping.md`; M3 of
//! `docs/roadmap/modular-extension.md`, MX2 to MX9, MX13): a `Claim` of the
//! parent's module citing an element of another, declared `asCited`, joined
//! as its kind is joined; and away solutions and contexts (W66; M4), an
//! `ArtifactReference` citing one, with no declaration. Each write reads
//! back strictly with no diagnostic as the away element of its kind; each
//! refusal leaves the document as it was, to the byte.

use af_gsn::ElementKind;
use af_gsn::commands::{
    AddError, AwayChoice, Refusal, Target, TextField, add, add_away, away_choices, connect_targets,
    move_targets, removal, removal_citers, remove, set_text, set_undeveloped, term_context_refusal,
    undeveloped_change,
};
use af_gsn::view::{Code, EdgeKind, NodeKind, View, view};
use af_gsn::wellformed;
use sacm::model::{AssertionDeclaration, Document, ReferenceEnd};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

fn strict(bytes: &[u8]) -> sacm::xmi::ReadOutput {
    xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("a strict read refused it: {error:?}"))
}

fn sample(name: &str) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    strict(&bytes).document().clone()
}

fn bytes(document: &Document) -> String {
    xmi::write(document, &WriteOptions::default()).expect("written")
}

/// Written and read back strictly: no diagnostic, the same document, and
/// the same bytes written again.
fn reads_back(document: &Document) {
    let written = bytes(document);
    let read = strict(written.as_bytes());
    assert!(read.diagnostics().is_empty(), "{:?}", read.diagnostics());
    assert_eq!(read.document(), document, "reads back as written");
    assert_eq!(bytes(read.document()), written);
}

fn element(kind: &str, id: &str, attributes: &str, body: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"{attributes}><name content="{id}"/>{body}</argumentElement>"#
    )
}

fn described(kind: &str, id: &str, attributes: &str, text: &str) -> String {
    element(
        kind,
        id,
        attributes,
        &format!(
            r#"<description xmi:id="d_{id}"><content><value lang="en" content="{text}"/></content></description>"#
        ),
    )
}

fn citation(id: &str, cited: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="{id}" isCitation="true" citedElement="{cited}" assertionDeclaration="asCited"><name content=""/></argumentElement>"#
    )
}

/// An away solution or context, as W66 writes it.
fn reference(id: &str, cited: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="{id}" isCitation="true" citedElement="{cited}"><name content=""/></argumentElement>"#
    )
}

/// Two modules. In Vehicle (`a`): a top Goal under a Strategy with one
/// Goal and its Solution; an undeveloped Goal; a Strategy holding the place
/// of its first Goal (W2); a Strategy that is no inference's reasoning; an
/// away justification, an away goal, an away solution and an away context;
/// a citation of its own package (neutral). In Braking (`b`): a Goal, an
/// Assumption, a Justification, a Strategy, a Solution, a Context, counter
/// evidence, a counter goal, a placeholder, and an away goal citing
/// Vehicle's `g2`; and an interface citing `bg`, `bg2`, `ba`, `bj`, `bsn`
/// and `bc`, every element of Braking an away element may repeat.
fn case() -> Document {
    case_with("")
}

/// [`case`] with the argument packages `more` after Braking.
fn case_with(more: &str) -> Document {
    let a = [
        described("Claim", "top", "", "The vehicle is safe."),
        element("ArgumentReasoning", "s", "", ""),
        described("Claim", "g2", "", "Each subsystem is safe."),
        element("ArtifactReference", "sn", "", ""),
        described("Claim", "u", r#" assertionDeclaration="needsSupport""#, "Undeveloped."),
        element("ArgumentReasoning", "s2", "", ""),
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="held"><name content=""/><taggedValue xmi:id="tv_held"><key><value content="assuranceForge.gsn.placeholder"/></key><content><value content="subGoal"/></content></taggedValue></argumentElement>"#
            .to_owned(),
        element("ArgumentReasoning", "s3", "", ""),
        citation("a_away", "bj"),
        citation("a_away_goal", "bg"),
        citation("a_away_api", "api_bg"),
        reference("a_away_sn", "bsn"),
        reference("a_away_c", "bc"),
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="own" isCitation="true" citedElement="g2" assertionDeclaration="asCited"><name content=""/></argumentElement>"#
            .to_owned(),
        element(
            "AssertedInference",
            "i_s",
            r#" source="g2" target="top" reasoning="s""#,
            "",
        ),
        element("AssertedEvidence", "e_sn", r#" source="sn" target="g2""#, ""),
        element(
            "AssertedInference",
            "i_held",
            r#" source="held" target="top" reasoning="s2""#,
            "",
        ),
        element(
            "AssertedInference",
            "i_away",
            r#" source="a_away_goal" target="top""#,
            "",
        ),
        element(
            "AssertedContext",
            "c_a",
            r#" source="a_away own a_away_api" target="top""#,
            "",
        ),
        element("AssertedInference", "i_u", r#" source="u" target="top""#, ""),
        element(
            "AssertedEvidence",
            "e_away",
            r#" source="a_away_sn" target="top""#,
            "",
        ),
        element(
            "AssertedContext",
            "c_away",
            r#" source="a_away_c" target="top""#,
            "",
        ),
    ]
    .concat();
    let b = [
        described("Claim", "bg", "", "Braking is safe."),
        described("Claim", "bg2", "", "Braking stops in time."),
        described("Claim", "ba", r#" assertionDeclaration="assumed""#, "Driver."),
        described("Claim", "bj", r#" assertionDeclaration="axiomatic""#, "Service."),
        element("ArgumentReasoning", "bs", "", ""),
        element("ArtifactReference", "bsn", "", ""),
        described("ArtifactReference", "bc", "", "Dry roads."),
        element("ArtifactReference", "bce", "", ""),
        described("Claim", "bcg", "", "Braking fades."),
        element("ArgumentReasoning", "bs2", "", ""),
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="bheld"><name content=""/><taggedValue xmi:id="tv_bheld"><key><value content="assuranceForge.gsn.placeholder"/></key><content><value content="subGoal"/></content></taggedValue></argumentElement>"#
            .to_owned(),
        citation("b_away", "g2"),
        element(
            "AssertedInference",
            "i_b",
            r#" source="bg2" target="bg" reasoning="bs""#,
            "",
        ),
        element("AssertedEvidence", "e_b", r#" source="bsn" target="bg2""#, ""),
        element("AssertedContext", "c_b", r#" source="ba bj bc" target="bg""#, ""),
        element(
            "AssertedEvidence",
            "k_be",
            r#" source="bce" target="bg" isCounter="true""#,
            "",
        ),
        element(
            "AssertedInference",
            "k_b",
            r#" source="bcg" target="bg" isCounter="true""#,
            "",
        ),
        element(
            "AssertedInference",
            "i_bheld",
            r#" source="bheld" target="bg" reasoning="bs2""#,
            "",
        ),
        element("AssertedInference", "i_bway", r#" source="b_away" target="bg2""#, ""),
        r#"<argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_b" implements="b"><name content="BrakingApi"/>"#.to_owned(),
        citation("api_bg", "bg"),
        reference("api_bsn", "bsn"),
        // M7: with an interface, only what it publishes may be cited (MX6 c),
        // so it publishes what the tests here cite.
        citation("api_bg2", "bg2"),
        citation("api_ba", "ba"),
        citation("api_bj", "bj"),
        reference("api_bc", "bc"),
        "</argumentElement>".to_owned(),
    ]
    .concat();
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="a"><name content="Vehicle"/>{a}</argumentPackage>
  <argumentPackage xmi:id="b"><name content="Braking"/>{b}</argumentPackage>{more}
</sacm:AssuranceCasePackage>"#
    );
    let read = strict(text.as_bytes());
    assert!(
        read.diagnostics().is_empty(),
        "setup: {:?}",
        read.diagnostics()
    );
    read.document().clone()
}

fn node<'v>(view: &'v View, id: &str) -> &'v af_gsn::view::Node {
    view.nodes
        .iter()
        .find(|node| node.id == id)
        .unwrap_or_else(|| panic!("{id} is not a node"))
}

fn codes_of(view: &View, id: &str) -> Vec<Code> {
    view.findings
        .iter()
        .filter(|finding| finding.element == id)
        .map(|finding| finding.code)
        .collect()
}

fn refused<T: std::fmt::Debug>(result: Result<T, AddError>) -> Refusal {
    match result {
        Err(AddError::Refused(refusal)) => refusal,
        other => panic!("not refused: {other:?}"),
    }
}

#[test]
fn the_setup_reads_as_described() {
    let document = case();
    let shown = view(&document, "en");
    assert_eq!(node(&shown, "a_away").kind, NodeKind::Justification);
    assert!(node(&shown, "a_away").away.is_some());
    assert_eq!(node(&shown, "a_away_goal").kind, NodeKind::Goal);
    assert_eq!(
        node(&shown, "a_away_api")
            .away
            .as_ref()
            .map(|away| away.cites.as_str()),
        Some("bg")
    );
    assert_eq!(node(&shown, "b_away").kind, NodeKind::Goal);
    assert_eq!(node(&shown, "own").kind, NodeKind::Neutral);
    assert_eq!(node(&shown, "bsn").kind, NodeKind::Solution);
    assert_eq!(node(&shown, "bc").kind, NodeKind::Context);
    assert_eq!(node(&shown, "a_away_sn").kind, NodeKind::Solution);
    assert!(node(&shown, "a_away_sn").away.is_some());
    assert_eq!(node(&shown, "a_away_c").kind, NodeKind::Context);
    assert!(node(&shown, "a_away_c").away.is_some());
    assert_eq!(node(&shown, "bs").kind, NodeKind::Strategy);
    assert!(node(&shown, "u").undeveloped);
    assert!(
        shown
            .nodes
            .iter()
            .all(|node| node.id != "bheld" && node.id != "held")
    );
    assert!(
        shown
            .edges
            .iter()
            .any(|edge| edge.kind == EdgeKind::Challenge && edge.from == "bcg")
    );
    assert!(
        shown
            .edges
            .iter()
            .any(|edge| edge.kind == EdgeKind::Challenge && edge.from == "bce")
    );
}

/// One add of each kind and join: the away element of its kind, its line
/// from the parent, and a write that reads back strictly with no
/// diagnostic and no view code on it.
#[test]
fn w60_each_kind_is_added_joined_as_its_kind_and_reads_back_as_the_away_element() {
    struct Case {
        parent: &'static str,
        kind: ElementKind,
        cites: &'static str,
        as_context: bool,
        drawn: NodeKind,
        line: EdgeKind,
    }
    let cases = [
        // W1: an away goal supports a Goal.
        Case {
            parent: "top",
            kind: ElementKind::Goal,
            cites: "bg",
            as_context: false,
            drawn: NodeKind::Goal,
            line: EdgeKind::SupportedBy,
        },
        // §1:4.3.8: an away goal as context.
        Case {
            parent: "top",
            kind: ElementKind::Goal,
            cites: "bg2",
            as_context: true,
            drawn: NodeKind::Goal,
            line: EdgeKind::InContextOf,
        },
        // W6, W7.
        Case {
            parent: "top",
            kind: ElementKind::Assumption,
            cites: "ba",
            as_context: false,
            drawn: NodeKind::Assumption,
            line: EdgeKind::InContextOf,
        },
        Case {
            parent: "top",
            kind: ElementKind::Justification,
            cites: "bj",
            as_context: false,
            drawn: NodeKind::Justification,
            line: EdgeKind::InContextOf,
        },
        // W3: a premise of the Strategy's one inference.
        Case {
            parent: "s",
            kind: ElementKind::Goal,
            cites: "bg",
            as_context: false,
            drawn: NodeKind::Goal,
            line: EdgeKind::SupportedBy,
        },
        // Context of a Strategy, even of one that is no inference's reasoning.
        Case {
            parent: "s",
            kind: ElementKind::Assumption,
            cites: "ba",
            as_context: false,
            drawn: NodeKind::Assumption,
            line: EdgeKind::InContextOf,
        },
        Case {
            parent: "s3",
            kind: ElementKind::Goal,
            cites: "bg",
            as_context: true,
            drawn: NodeKind::Goal,
            line: EdgeKind::InContextOf,
        },
        Case {
            parent: "s3",
            kind: ElementKind::Justification,
            cites: "bj",
            // Ignored: a justification is always context.
            as_context: false,
            drawn: NodeKind::Justification,
            line: EdgeKind::InContextOf,
        },
        // W66: an away solution is evidence of a Goal (W4), an away context
        // context of a Goal or a Strategy (W5).
        Case {
            parent: "top",
            kind: ElementKind::Solution,
            cites: "bsn",
            // Ignored: a solution is always evidence.
            as_context: true,
            drawn: NodeKind::Solution,
            line: EdgeKind::SupportedBy,
        },
        Case {
            parent: "g2",
            kind: ElementKind::Solution,
            cites: "bsn",
            as_context: false,
            drawn: NodeKind::Solution,
            line: EdgeKind::SupportedBy,
        },
        Case {
            parent: "top",
            kind: ElementKind::Context,
            cites: "bc",
            as_context: false,
            drawn: NodeKind::Context,
            line: EdgeKind::InContextOf,
        },
        Case {
            parent: "s3",
            kind: ElementKind::Context,
            cites: "bc",
            as_context: false,
            drawn: NodeKind::Context,
            line: EdgeKind::InContextOf,
        },
    ];
    for case_ in cases {
        let label = format!("{} {:?} {}", case_.parent, case_.kind, case_.cites);
        let mut document = case();
        let before = view(&document, "en");
        let problems = sacm::validation::validate(&document).len();
        let added = add_away(
            &mut document,
            &before,
            case_.parent,
            case_.kind,
            case_.cites,
            case_.as_context,
        )
        .unwrap_or_else(|error| panic!("{label}: {error}"));
        let id = added.element.as_str();
        // MX2 to MX4, MX11: a Claim of the parent's module, citing, asCited,
        // with no text and no identifier of its own; for a solution or a
        // context an ArtifactReference, which has no declaration (W66).
        let made = document.get(id).expect("made");
        let reference = matches!(case_.kind, ElementKind::Solution | ElementKind::Context);
        assert_eq!(
            made.kind(),
            if reference {
                sacm::model::ElementKind::ArtifactReference
            } else {
                sacm::model::ElementKind::Claim
            },
            "{label}"
        );
        assert!(made.is_citation(), "{label}");
        assert_eq!(
            made.cited_element().map(|cited| cited.as_str()),
            Some(case_.cites),
            "{label}"
        );
        assert_eq!(
            made.assertion_declaration(),
            (!reference).then_some(AssertionDeclaration::AsCited),
            "{label}"
        );
        assert!(
            made.references(ReferenceEnd::ReferencedArtifactElement)
                .is_empty(),
            "{label}: it cites no artifact of its own"
        );
        assert_eq!(
            made.name()
                .and_then(|name| name.content())
                .unwrap_or_default(),
            "",
            "{label}: an empty name (W12)"
        );
        assert_eq!(made.descriptions().count(), 0, "{label}");
        assert_eq!(made.children().count(), 0, "{label}: no tag");
        assert_eq!(
            af_gsn::view::argument_package_of(&document, id).as_deref(),
            Some("a"),
            "{label}"
        );
        // R19: drawn as the away element of its kind, the cited texts, no code.
        let after = view(&document, "en");
        let drawn = node(&after, id);
        let cited = node(&after, case_.cites);
        assert_eq!(drawn.kind, case_.drawn, "{label}");
        assert_eq!(drawn.identifier, cited.identifier, "{label}");
        assert_eq!(drawn.statement, cited.statement, "{label}");
        let away = drawn.away.as_ref().expect("away");
        assert_eq!(away.cites, case_.cites, "{label}");
        assert_eq!(away.package, "b", "{label}");
        assert_eq!(away.module_name, "Braking", "{label}");
        assert_eq!(codes_of(&after, id), [], "{label}");
        assert!(
            after
                .edges
                .iter()
                .any(|edge| edge.from == case_.parent && edge.to == id && edge.kind == case_.line),
            "{label}: joined"
        );
        // Nothing else the view says changed: the findings it had, and one
        // node more.
        assert_eq!(after.findings, before.findings, "{label}");
        assert_eq!(after.nodes.len(), before.nodes.len() + 1, "{label}");
        // libSACM: nothing new to say; written and read back strictly.
        assert_eq!(
            sacm::validation::validate(&document).len(),
            problems,
            "{label}"
        );
        reads_back(&document);
        // And no new GSN problem names it.
        assert!(
            wellformed::check(&document, &after)
                .iter()
                .all(|finding| !finding.nodes.iter().any(|named| named == id)),
            "{label}: {:?}",
            wellformed::check(&document, &after)
        );
    }
}

#[test]
fn w3_an_away_goal_under_a_strategy_takes_its_held_place() {
    let mut document = case();
    let shown = view(&document, "en");
    let added =
        add_away(&mut document, &shown, "s2", ElementKind::Goal, "bg", false).expect("added");
    // The placeholder becomes the away goal, as it becomes a Goal (W3).
    assert_eq!(added.element, "held");
    let held = document.get("held").expect("kept");
    assert!(held.is_citation());
    assert_eq!(held.children().count(), 0, "its placeholder tag is gone");
    let after = view(&document, "en");
    assert_eq!(node(&after, "held").kind, NodeKind::Goal);
    assert!(node(&after, "held").away.is_some());
    assert!(
        after.edges.iter().any(|edge| edge.from == "s2"
            && edge.to == "held"
            && edge.kind == EdgeKind::SupportedBy)
    );
    assert_eq!(codes_of(&after, "held"), []);
    reads_back(&document);
}

#[test]
fn w11_an_away_goal_supporting_an_undeveloped_goal_develops_it_and_as_context_does_not() {
    let mut document = case();
    let shown = view(&document, "en");
    add_away(&mut document, &shown, "u", ElementKind::Goal, "bg", true).expect("as context");
    assert!(
        node(&view(&document, "en"), "u").undeveloped,
        "context develops nothing"
    );
    let shown = view(&document, "en");
    add_away(&mut document, &shown, "u", ElementKind::Goal, "bg", false).expect("as support");
    let after = view(&document, "en");
    assert!(!node(&after, "u").undeveloped);
    assert_eq!(
        document.get("u").and_then(|u| u.assertion_declaration()),
        Some(AssertionDeclaration::Asserted)
    );
    reads_back(&document);
}

#[test]
fn w11_an_away_goal_taking_the_place_an_undeveloped_strategy_holds_develops_it() {
    let mut document = case();
    let shown = view(&document, "en");
    set_undeveloped(&mut document, &shown, "s2", true).expect("marked");
    let shown = view(&document, "en");
    assert!(node(&shown, "s2").undeveloped);
    let added =
        add_away(&mut document, &shown, "s2", ElementKind::Goal, "bg", false).expect("added");
    assert_eq!(added.element, "held");
    assert!(!node(&view(&document, "en"), "s2").undeveloped);
    reads_back(&document);
}

#[test]
fn w11_an_away_solution_develops_an_undeveloped_goal_and_an_away_context_does_not() {
    let mut document = case();
    let shown = view(&document, "en");
    add_away(
        &mut document,
        &shown,
        "u",
        ElementKind::Context,
        "bc",
        false,
    )
    .expect("context");
    assert!(node(&view(&document, "en"), "u").undeveloped);
    let shown = view(&document, "en");
    let added = add_away(
        &mut document,
        &shown,
        "u",
        ElementKind::Solution,
        "bsn",
        false,
    )
    .expect("evidence");
    let after = view(&document, "en");
    assert!(!node(&after, "u").undeveloped);
    assert!(after.edges.iter().any(|edge| edge.from == "u"
        && edge.to == added.element
        && edge.kind == EdgeKind::SupportedBy));
    reads_back(&document);
}

#[test]
fn the_fixture_takes_an_away_goal_of_each_kind_from_the_braking_module() {
    let mut document = sample("modular.sacm.xmi");
    for (kind, cites) in [
        (ElementKind::Goal, "BG1"),
        (ElementKind::Solution, "BSn1"),
        (ElementKind::Context, "BC1"),
        (ElementKind::Assumption, "BA1"),
        (ElementKind::Justification, "BJ1"),
    ] {
        let shown = view(&document, "en");
        let added = add_away(&mut document, &shown, "G1", kind, cites, false).expect("added");
        let after = view(&document, "en");
        assert_eq!(
            node(&after, &added.element)
                .away
                .as_ref()
                .map(|away| away.cites.as_str()),
            Some(cites)
        );
        assert_eq!(codes_of(&after, &added.element), []);
    }
    reads_back(&document);
}

/// Every refusal, and the document as it was, to the byte.
#[test]
fn w60_w61_each_refusal_leaves_the_document_as_it_was() {
    let cases: [(&str, ElementKind, &str, bool, Refusal); 30] = [
        // MX6: an element of its own module, or of no argument package.
        (
            "top",
            ElementKind::Goal,
            "g2",
            false,
            Refusal::AwayNotElsewhere,
        ),
        (
            "top",
            ElementKind::Goal,
            "b",
            false,
            Refusal::AwayNotElsewhere,
        ),
        // MX7: a kind no away goal, assumption or justification repeats.
        (
            "top",
            ElementKind::Goal,
            "bs",
            false,
            Refusal::AwayNotOfKind,
        ),
        (
            "top",
            ElementKind::Goal,
            "bsn",
            false,
            Refusal::AwayNotOfKind,
        ),
        (
            "top",
            ElementKind::Goal,
            "bcg",
            false,
            Refusal::AwayNotOfKind,
        ),
        (
            "top",
            ElementKind::Goal,
            "bheld",
            false,
            Refusal::AwayNotOfKind,
        ),
        (
            "top",
            ElementKind::Goal,
            "nothing",
            false,
            Refusal::AwayNotOfKind,
        ),
        // Not of the kind asked for.
        (
            "top",
            ElementKind::Goal,
            "ba",
            false,
            Refusal::AwayNotOfKind,
        ),
        (
            "top",
            ElementKind::Assumption,
            "bg",
            false,
            Refusal::AwayNotOfKind,
        ),
        (
            "top",
            ElementKind::Solution,
            "bg",
            false,
            Refusal::AwayNotOfKind,
        ),
        (
            "top",
            ElementKind::Context,
            "bsn",
            false,
            Refusal::AwayNotOfKind,
        ),
        (
            "top",
            ElementKind::Solution,
            "bc",
            false,
            Refusal::AwayNotOfKind,
        ),
        (
            "top",
            ElementKind::Context,
            "ba",
            false,
            Refusal::AwayNotOfKind,
        ),
        // W66 (MX7): counter evidence challenges, a Strategy is no away kind.
        (
            "top",
            ElementKind::Solution,
            "bce",
            false,
            Refusal::AwayNotOfKind,
        ),
        (
            "top",
            ElementKind::Strategy,
            "bs",
            false,
            Refusal::AwayNotOfKind,
        ),
        // MX6: a Solution or Context of its own module.
        (
            "top",
            ElementKind::Solution,
            "sn",
            false,
            Refusal::AwayNotElsewhere,
        ),
        // MX9: an away element, or an interface's citation: cite the element.
        (
            "top",
            ElementKind::Solution,
            "a_away_sn",
            false,
            Refusal::AwayNotElsewhere,
        ),
        (
            "bg",
            ElementKind::Solution,
            "a_away_sn",
            false,
            Refusal::AwayNotOfKind,
        ),
        (
            "top",
            ElementKind::Solution,
            "api_bsn",
            false,
            Refusal::AwayNotOfKind,
        ),
        (
            "top",
            ElementKind::Goal,
            "b_away",
            false,
            Refusal::AwayNotOfKind,
        ),
        (
            "top",
            ElementKind::Goal,
            "api_bg",
            false,
            Refusal::AwayNotOfKind,
        ),
        // Where nothing of the kind goes (W1 to W8).
        ("sn", ElementKind::Goal, "bg", false, Refusal::Leaf),
        ("own", ElementKind::Goal, "bg", false, Refusal::KindUnknown),
        ("nothing", ElementKind::Goal, "bg", false, Refusal::NotANode),
        (
            "s3",
            ElementKind::Goal,
            "bg",
            false,
            Refusal::NoOneInference,
        ),
        // W4: a Solution goes under a Goal, not a Strategy (GSN v3 Table
        // 1:2-2), nor under a leaf.
        (
            "s",
            ElementKind::Solution,
            "bsn",
            false,
            Refusal::NotUnderStrategy,
        ),
        ("sn", ElementKind::Context, "bc", false, Refusal::Leaf),
        // MX8: nothing goes under an away element.
        (
            "a_away_goal",
            ElementKind::Goal,
            "bg",
            false,
            Refusal::UnderAway,
        ),
        (
            "a_away_goal",
            ElementKind::Solution,
            "bsn",
            false,
            Refusal::UnderAway,
        ),
        (
            "a_away_sn",
            ElementKind::Context,
            "bc",
            false,
            Refusal::UnderAway,
        ),
    ];
    for (parent, kind, cites, as_context, refusal) in cases {
        let mut document = case();
        let written = bytes(&document);
        let shown = view(&document, "en");
        assert_eq!(
            refused(add_away(
                &mut document,
                &shown,
                parent,
                kind,
                cites,
                as_context
            )),
            refusal,
            "{parent} {kind:?} {cites}"
        );
        assert_eq!(bytes(&document), written, "{parent} {kind:?} {cites}");
    }
}

#[test]
fn the_add_menu_offers_the_kinds_and_the_elements_of_other_modules() {
    let document = case();
    let shown = view(&document, "en");
    let choices = away_choices(&document, &shown, "top");
    // GSN v3 Table 1:4-1's order, which is the add menu's own.
    let offered = |kind: ElementKind| AwayChoice {
        kind,
        refusal: None,
        context_refusal: None,
        described: Vec::new(),
    };
    assert_eq!(
        choices.kinds,
        [
            offered(ElementKind::Goal),
            offered(ElementKind::Solution),
            offered(ElementKind::Context),
            offered(ElementKind::Assumption),
            offered(ElementKind::Justification),
        ]
    );
    // Braking alone, with what may be cited: not its Strategy, counter
    // goal, counter evidence, placeholder or away goal (MX7, MX9).
    assert_eq!(choices.modules.len(), 1);
    let braking = &choices.modules[0];
    assert_eq!(braking.package, "b");
    assert_eq!(braking.identifier, "Braking");
    assert_eq!(braking.elements, ["bg", "bg2", "ba", "bj", "bsn", "bc"]);
    // From Braking, Vehicle's elements: not its away elements or the
    // citation of its own package; nor top, which bg stands under by its
    // repetition a_away_goal (W60).
    let from_b = away_choices(&document, &shown, "bg");
    assert_eq!(from_b.modules.len(), 1);
    assert_eq!(from_b.modules[0].package, "a");
    assert_eq!(from_b.modules[0].elements, ["g2", "sn", "u"]);
    // Vehicle holds a Solution, and no Context, Assumption or Justification
    // of its own to cite.
    assert_eq!(from_b.kinds[1].refusal, None);
    for kind in &from_b.kinds[2..] {
        assert_eq!(kind.refusal, Some(Refusal::AwayNotElsewhere), "{kind:?}");
    }
    // A Strategy that is no inference's reasoning: an away goal only as
    // context.
    let s3 = away_choices(&document, &shown, "s3");
    assert_eq!(s3.kinds[0].refusal, Some(Refusal::NoOneInference));
    assert_eq!(s3.kinds[0].context_refusal, None);
    // Under a Strategy: no away solution (W4), an away context (W5).
    let s = away_choices(&document, &shown, "s");
    assert_eq!(s.kinds[1].kind, ElementKind::Solution);
    assert_eq!(s.kinds[1].refusal, Some(Refusal::NotUnderStrategy));
    assert_eq!(s.kinds[1].context_refusal, Some(Refusal::NotUnderStrategy));
    assert_eq!(s.kinds[2].kind, ElementKind::Context);
    assert_eq!(s.kinds[2].refusal, None);
    // Under a leaf, a neutral node or an away element: nothing.
    for (parent, refusal) in [
        ("sn", Refusal::Leaf),
        ("own", Refusal::KindUnknown),
        ("a_away_goal", Refusal::UnderAway),
        ("a_away_sn", Refusal::UnderAway),
        ("a_away_c", Refusal::UnderAway),
        ("nothing", Refusal::NotANode),
    ] {
        let choices = away_choices(&document, &shown, parent);
        assert!(choices.modules.is_empty(), "{parent}");
        for choice in choices.kinds {
            assert_eq!(choice.refusal, Some(refusal), "{parent}");
            assert_eq!(choice.context_refusal, Some(refusal), "{parent}");
        }
    }
}

#[test]
fn a_module_with_nothing_to_cite_is_listed_with_nothing() {
    // An empty module, and one holding only a Solution: each is listed, in
    // document order, so the dialog can say it holds nothing of a kind
    // (MX6), and offers nothing; the kinds are offered as before.
    let document = case_with(&format!(
        r#"<argumentPackage xmi:id="e"><name content="Empty"/></argumentPackage><argumentPackage xmi:id="v"><name content="Evidence"/>{}</argumentPackage>"#,
        element("ArtifactReference", "vsn", "", "")
    ));
    let plain = case();
    let before = away_choices(&plain, &view(&plain, "en"), "top");
    let shown = view(&document, "en");
    let choices = away_choices(&document, &shown, "top");
    let listed: Vec<(&str, &str, usize)> = choices
        .modules
        .iter()
        .map(|module| {
            (
                module.package.as_str(),
                module.identifier.as_str(),
                module.elements.len(),
            )
        })
        .collect();
    assert_eq!(
        listed,
        [("b", "Braking", 6), ("e", "Empty", 0), ("v", "Evidence", 0)]
    );
    assert_eq!(choices.kinds, before.kinds);
    // From Braking, Vehicle and the two: never the parent's own module.
    let from_b = away_choices(&document, &shown, "bg");
    let packages: Vec<&str> = from_b
        .modules
        .iter()
        .map(|module| module.package.as_str())
        .collect();
    assert_eq!(packages, ["a", "e", "v"]);
    assert_eq!(from_b.modules[0].elements, ["g2", "sn", "u"]);
}

#[test]
fn a_file_of_one_module_offers_no_away_element() {
    let mut document = sample("no-problems.sacm.xmi");
    let shown = view(&document, "en");
    let top = shown.nodes[0].id.clone();
    let choices = away_choices(&document, &shown, &top);
    assert!(choices.modules.is_empty());
    assert!(
        choices
            .kinds
            .iter()
            .all(|choice| choice.refusal == Some(Refusal::AwayNotElsewhere))
    );
    let written = bytes(&document);
    assert_eq!(
        refused(add_away(
            &mut document,
            &shown,
            &top,
            ElementKind::Goal,
            &top,
            false
        )),
        Refusal::AwayNotElsewhere
    );
    assert_eq!(bytes(&document), written);
}

#[test]
fn w61_nothing_is_added_moved_or_connected_under_an_away_element() {
    let mut document = case();
    let written = bytes(&document);
    let shown = view(&document, "en");
    for kind in ElementKind::ALL {
        assert_eq!(
            refused(add(
                &mut document,
                &shown,
                Target::Node("a_away_goal"),
                kind
            )),
            Refusal::UnderAway,
            "{kind:?}"
        );
    }
    // An away justification is a leaf, but it says why: it is away.
    assert_eq!(
        refused(add(
            &mut document,
            &shown,
            Target::Node("a_away"),
            ElementKind::Context
        )),
        Refusal::UnderAway
    );
    assert_eq!(
        term_context_refusal(&document, &shown, "a_away_goal"),
        Some(Refusal::UnderAway)
    );
    let moves = move_targets(&document, &shown, "g2").expect("g2 moves");
    let to_away = moves
        .nodes
        .iter()
        .find(|target| target.node == "a_away_goal")
        .expect("listed");
    assert_eq!(to_away.refusal, Some(Refusal::UnderAway));
    let connections = connect_targets(&document, &shown, "g2").expect("g2 connects");
    let to_away = connections
        .nodes
        .iter()
        .find(|target| target.node == "a_away_goal")
        .expect("listed");
    assert_eq!(to_away.refusal, Some(Refusal::UnderAway));
    // An away solution or context (W66) is a leaf that says why: it is away.
    for away in ["a_away_sn", "a_away_c"] {
        for kind in ElementKind::ALL {
            assert_eq!(
                refused(add(&mut document, &shown, Target::Node(away), kind)),
                Refusal::UnderAway,
                "{away} {kind:?}"
            );
        }
        assert_eq!(
            term_context_refusal(&document, &shown, away),
            Some(Refusal::UnderAway),
            "{away}"
        );
        let moves = move_targets(&document, &shown, "sn").expect("sn moves");
        assert_eq!(
            moves
                .nodes
                .iter()
                .find(|target| target.node == away)
                .and_then(|target| target.refusal),
            Some(Refusal::UnderAway),
            "{away}"
        );
    }
    assert_eq!(bytes(&document), written);
}

#[test]
fn w62_an_away_element_s_texts_and_mark_are_the_cited_element_s() {
    let mut document = case();
    let written = bytes(&document);
    let shown = view(&document, "en");
    for id in [
        "a_away",
        "a_away_goal",
        "a_away_api",
        "a_away_sn",
        "a_away_c",
    ] {
        for field in [TextField::Identifier, TextField::Name, TextField::Statement] {
            assert_eq!(
                refused(set_text(&mut document, &shown, id, field, "Other", "en")),
                Refusal::AwayRepeats,
                "{id} {field:?}"
            );
        }
    }
    for mark in [true, false] {
        assert_eq!(
            undeveloped_change(&document, &shown, "a_away_goal", mark),
            Err(Refusal::AwayRepeats)
        );
    }
    // An away justification, solution or context is no Goal: as any.
    for id in ["a_away", "a_away_sn", "a_away_c"] {
        assert_eq!(
            undeveloped_change(&document, &shown, id, true),
            Err(Refusal::NotAGoal),
            "{id}"
        );
    }
    assert_eq!(bytes(&document), written);
}

#[test]
fn w63_removing_what_away_elements_cite_is_refused_naming_them() {
    let mut document = case();
    let written = bytes(&document);
    let shown = view(&document, "en");
    // Directly: bj by a_away.
    assert_eq!(removal(&document, &shown, "bj"), Err(Refusal::CitedByAway));
    assert_eq!(removal_citers(&document, &shown, "bj"), ["a_away"]);
    // An away solution and an away context (W66): bsn by a_away_sn, bc by
    // a_away_c.
    assert_eq!(removal(&document, &shown, "bsn"), Err(Refusal::CitedByAway));
    assert_eq!(removal_citers(&document, &shown, "bsn"), ["a_away_sn"]);
    assert_eq!(removal(&document, &shown, "bc"), Err(Refusal::CitedByAway));
    assert_eq!(removal_citers(&document, &shown, "bc"), ["a_away_c"]);
    // Through the interface too: bg by a_away_goal and a_away_api, and
    // what goes with it: bj by a_away, bsn by a_away_sn, bc by a_away_c.
    assert_eq!(removal(&document, &shown, "bg"), Err(Refusal::CitedByAway));
    assert_eq!(
        removal_citers(&document, &shown, "bg"),
        [
            "a_away",
            "a_away_goal",
            "a_away_api",
            "a_away_sn",
            "a_away_c"
        ]
    );
    // What goes with a removal: top takes g2, which b_away, in Braking,
    // cites; top's own away elements go with it and do not count.
    assert_eq!(removal(&document, &shown, "top"), Err(Refusal::CitedByAway));
    assert_eq!(removal_citers(&document, &shown, "top"), ["b_away"]);
    for id in ["bj", "bsn", "bc", "bg", "top"] {
        assert_eq!(
            refused(remove(&mut document, &shown, id)),
            Refusal::CitedByAway
        );
        assert_eq!(bytes(&document), written, "{id}");
    }
    // Nothing cites an away element, a Strategy or what nothing cites.
    assert_eq!(
        removal_citers(&document, &shown, "ba"),
        Vec::<String>::new()
    );
    assert!(removal(&document, &shown, "ba").is_ok());
    // The away element removed first, the element goes.
    remove(&mut document, &shown, "a_away").expect("an away element is removed");
    let shown = view(&document, "en");
    assert!(removal_citers(&document, &shown, "bj").is_empty());
    remove(&mut document, &shown, "bj").expect("then bj");
    let shown = view(&document, "en");
    remove(&mut document, &shown, "a_away_c").expect("an away context is removed");
    let shown = view(&document, "en");
    assert!(removal_citers(&document, &shown, "bc").is_empty());
    remove(&mut document, &shown, "bc").expect("then bc");
    // bsn is published by the interface too: its citation there goes with
    // it, and is listed (MX16).
    let shown = view(&document, "en");
    remove(&mut document, &shown, "a_away_sn").expect("an away solution is removed");
    let shown = view(&document, "en");
    assert!(removal_citers(&document, &shown, "bsn").is_empty());
    assert_eq!(
        removal(&document, &shown, "bsn").map(|removal| removal.publications),
        Ok(vec![("bsn".to_owned(), "api_bsn".to_owned())])
    );
    remove(&mut document, &shown, "bsn").expect("then bsn, with its publication");
    assert!(!document.contains("api_bsn"));
    reads_back(&document);
}

#[test]
fn w63_a_citation_that_is_no_away_element_still_refuses_as_before() {
    // `own` cites g2 of its own package: AF-VIEW-004, not an away element.
    // It refuses as any citation does (W19).
    let mut document = case();
    let shown = view(&document, "en");
    remove(&mut document, &shown, "b_away").expect("b_away removed");
    let shown = view(&document, "en");
    assert!(removal_citers(&document, &shown, "g2").is_empty());
    assert_eq!(removal(&document, &shown, "g2"), Err(Refusal::Entangled));
}

#[test]
fn an_away_element_is_cited_through_the_reference_end_libsacm_indexes() {
    // What the removal's refusal rests on: the citation is a reference
    // libSACM knows, so a removal it allowed would leave it naming nothing.
    let document = case();
    let ends: Vec<ReferenceEnd> = document
        .referrers("bj")
        .iter()
        .filter(|referrer| referrer.holder().id().as_str() == "a_away")
        .map(|referrer| referrer.end())
        .collect();
    assert_eq!(ends, [ReferenceEnd::CitedElement]);
}

/// W60: an away element does not repeat what its parent stands under, by
/// lines or by a repetition of it in another module, or the argument would
/// be circular. In the fixture BG1 stands under S1 of the vehicle module
/// (away_goal_cited), so G1 is above BG2.
#[test]
fn w60_an_away_goal_repeating_what_its_parent_stands_under_is_refused() {
    let mut document = sample("modular.sacm.xmi");
    let shown = view(&document, "en");
    let before = bytes(&document);
    for parent in ["BG1", "BG2"] {
        assert_eq!(
            refused(add_away(
                &mut document,
                &shown,
                parent,
                ElementKind::Goal,
                "G1",
                false
            )),
            Refusal::UnderItself,
            "{parent}"
        );
        assert_eq!(
            refused(add_away(
                &mut document,
                &shown,
                parent,
                ElementKind::Goal,
                "G1",
                true
            )),
            Refusal::UnderItself,
            "{parent} as context"
        );
        // Nor is it offered.
        let choices = away_choices(&document, &shown, parent);
        assert!(
            choices
                .modules
                .iter()
                .all(|module| !module.elements.iter().any(|id| id == "G1")),
            "{parent}: {choices:?}"
        );
    }
    assert_eq!(bytes(&document), before);
}

#[test]
fn an_away_goal_under_a_strategy_says_its_inference_keeps_its_description() {
    // #944: an away goal joined by support under a Strategy is one more
    // premise of its inference (W60, W3), which keeps its description.
    let mut written = bytes(&case());
    let name = r#"<name content="i_s""#;
    assert_eq!(written.matches(name).count(), 1, "setup: i_s's name");
    let at = written.find(name).unwrap_or_default();
    let end = at + written[at..].find('>').unwrap_or_default() + 1;
    written.insert_str(
        end,
        r#"<description xmi:id="d_i_s"><content><value lang="en" content="Each subsystem."/></content></description>"#,
    );
    let document = strict(written.as_bytes()).document().clone();
    let shown = view(&document, "en");
    let s = away_choices(&document, &shown, "s");
    assert_eq!(s.kinds[0].kind, ElementKind::Goal);
    assert_eq!(s.kinds[0].refusal, None);
    assert_eq!(s.kinds[0].described, ["i_s"]);
    // As context, or elsewhere, nothing gains a premise.
    assert!(s.kinds[1..].iter().all(|kind| kind.described.is_empty()));
    let top = away_choices(&document, &shown, "top");
    assert!(top.kinds.iter().all(|kind| kind.described.is_empty()));
    // Unchanged without the description.
    let plain = case();
    let shown = view(&plain, "en");
    assert!(
        away_choices(&plain, &shown, "s").kinds[0]
            .described
            .is_empty()
    );
}
