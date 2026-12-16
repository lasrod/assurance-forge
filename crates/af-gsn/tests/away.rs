//! Away goals, assumptions and justifications read (R12 and R19 to R23 of
//! `docs/standards/sacm-gsn-mapping.md`; M1 of
//! `docs/roadmap/modular-extension.md`, MX2 to MX5, MX7 to MX11), and away
//! solutions and contexts (R25; M4).

use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};

use af_gsn::view::{Away, Code, EdgeKind, NodeKind, View, module_identifier, of_package, view};
use af_gsn::wellformed::{self, Rule};
use sacm::model::{AssertionDeclaration, Document, ElementKind as SacmKind, MetamodelPackage};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

fn read(bytes: &[u8]) -> Document {
    match xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => {
            assert!(
                output.diagnostics().is_empty(),
                "setup: the strict read reported {:?}",
                output.diagnostics()
            );
            output.document().clone()
        }
        Err(error) => panic!("setup: a strict read refused the file: {error:?}"),
    }
}

fn sample(name: &str) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    read(&bytes)
}

/// Two argument packages: `a`, which cites, and `b`, which is cited.
fn modules(a: &str, b: &str) -> Document {
    modules_named("A", "B", a, b)
}

fn modules_named(a_name: &str, b_name: &str, a: &str, b: &str) -> Document {
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="a"><name content="{a_name}"/>
    {a}
  </argumentPackage>
  <argumentPackage xmi:id="b"><name content="{b_name}"/>
    {b}
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    read(text.as_bytes())
}

fn element(kind: &str, id: &str, attributes: &str, body: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"{attributes}><name content="{id}"/>{body}</argumentElement>"#
    )
}

fn claim(id: &str, attributes: &str) -> String {
    element("Claim", id, attributes, "")
}

/// A citation with no text of its own, as ACEditor and this editor write it.
fn citation(id: &str, cited: &str, declaration: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="{id}" isCitation="true" citedElement="{cited}" assertionDeclaration="{declaration}"><name content=""/></argumentElement>"#
    )
}

fn described(id: &str, attributes: &str, text: &str) -> String {
    element(
        "Claim",
        id,
        attributes,
        &format!(
            r#"<description xmi:id="d_{id}"><content><value lang="en" content="{text}"/></content></description>"#
        ),
    )
}

fn tagged(key: &str, value: &str) -> String {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    format!(
        r#"<taggedValue xmi:id="tv_{id}"><key><value content="{key}"/></key><content><value content="{value}"/></content></taggedValue>"#
    )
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

fn away(cites: &str, module: &str, module_name: &str, package: &str) -> Option<Away> {
    Some(Away {
        cites: cites.into(),
        module: module.into(),
        module_name: module_name.into(),
        package: package.into(),
        file: None,
        differs: Vec::new(),
    })
}

/// A neutral node, not away, with one code.
fn assert_neutral(view: &View, id: &str, code: Code) {
    let drawn = node(view, id);
    assert_eq!(drawn.kind, NodeKind::Neutral, "{id}");
    assert_eq!(drawn.away, None, "{id}");
    assert_eq!(codes_of(view, id), [code], "{id}");
}

// ===== The fixture =====

#[test]
fn the_fixture_reads_each_away_kind_both_declarations_and_each_neutral_citation() {
    let document = sample("modular.sacm.xmi");
    let view = view(&document, "en");
    let drawn: Vec<(&str, NodeKind, &str, bool)> = view
        .nodes
        .iter()
        .filter(|node| node.away.is_some())
        .map(|node| {
            (
                node.id.as_str(),
                node.kind,
                node.identifier.as_str(),
                node.undeveloped,
            )
        })
        .collect();
    assert_eq!(
        drawn,
        [
            ("away_goal_cited", NodeKind::Goal, "BG1", false),
            ("away_goal_asserted", NodeKind::Goal, "BG2", true),
            ("away_goal_interface", NodeKind::Goal, "BG2", true),
            ("away_assumption_cited", NodeKind::Assumption, "BA1", false),
            (
                "away_assumption_assumed",
                NodeKind::Assumption,
                "BA1",
                false
            ),
            (
                "away_justification_cited",
                NodeKind::Justification,
                "BJ1",
                false
            ),
            (
                "away_justification_axiomatic",
                NodeKind::Justification,
                "BJ1",
                false
            ),
            ("away_solution", NodeKind::Solution, "BSn1", false),
            ("away_solution_interface", NodeKind::Solution, "BSn1", false),
            ("away_context", NodeKind::Context, "BC1", false),
        ]
    );
    assert_eq!(
        node(&view, "away_goal_cited").away,
        away("BG1", "pkg_braking", "Braking", "pkg_braking")
    );
    // R20: through the interface, the compartment names the interface and
    // the diagram opened is the package that holds the goal.
    assert_eq!(
        node(&view, "away_goal_interface").away,
        away("BG2", "api_braking", "BrakingInterface", "pkg_braking")
    );
    // MX4: the texts are the cited element's.
    let cited = node(&view, "away_goal_cited");
    assert_eq!(cited.name.as_deref(), Some("BrakingSafe"));
    assert_eq!(
        cited.statement.as_deref(),
        Some("The braking system is acceptably safe.")
    );
    assert_neutral(&view, "cites_own", Code::Citation);
    assert_neutral(&view, "declared_otherwise", Code::AwayDeclaration);
    assert_neutral(&view, "names_nothing", Code::NotAway);
    assert_neutral(&view, "other_file", Code::CitesAnotherFile);
    // R25: an away solution or context, directly and through the interface;
    // a reference citing a goal is neither.
    assert_eq!(
        node(&view, "away_solution").away,
        away("BSn1", "pkg_braking", "Braking", "pkg_braking")
    );
    assert_eq!(
        node(&view, "away_solution_interface").away,
        away("BSn1", "api_braking", "BrakingInterface", "pkg_braking")
    );
    assert_eq!(
        node(&view, "away_context").away,
        away("BC1", "pkg_braking", "Braking", "pkg_braking")
    );
    assert_eq!(
        node(&view, "away_context").statement.as_deref(),
        Some("Public roads, dry and wet.")
    );
    for id in ["away_solution", "away_solution_interface", "away_context"] {
        assert!(codes_of(&view, id).is_empty(), "{id}");
    }
    assert_neutral(&view, "reference_cites_goal", Code::NotAway);
    // The C++ application's away justification: axiomatic with its role
    // tag, which agrees (MX3 b), so no AF-VIEW-001.
    assert!(codes_of(&view, "away_justification_axiomatic").is_empty());
    // The interface and its citations are not drawn as nodes (R15): what
    // each publishes is drawn with the public decorator (R26), so none of
    // them raises a code (#1327).
    assert!(view.unplaced.is_empty(), "{:?}", view.unplaced);
    for id in ["BG2", "BSn1", "BG1", "BA1", "BJ1", "BC1"] {
        assert!(node(&view, id).public, "{id}");
    }
}

#[test]
fn the_fixture_reads_in_japanese_with_the_cited_texts_and_writes_back_strictly() {
    let document = sample("modular.sacm.xmi");
    let japanese = view(&document, "ja");
    assert_eq!(
        node(&japanese, "away_goal_cited").statement.as_deref(),
        Some("制動システムは許容できる程度に安全である。")
    );
    assert_eq!(
        node(&japanese, "away_context").statement.as_deref(),
        Some("乾いた路面と濡れた路面の公道。")
    );
    let bytes = xmi::write(&document, &WriteOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("{error:?}"));
    let again = read(bytes.as_bytes());
    assert_eq!(view(&again, "en"), view(&document, "en"));
}

#[test]
fn in_its_own_package_diagram_an_away_element_is_its_package_s_and_the_cited_one_is_not_drawn() {
    let document = sample("modular.sacm.xmi");
    let whole = view(&document, "en");
    let vehicle = of_package(&document, &whole, "pkg_vehicle").expect("a package");
    let ids: Vec<&str> = vehicle.nodes.iter().map(|node| node.id.as_str()).collect();
    assert!(ids.contains(&"away_goal_cited"));
    assert!(ids.contains(&"away_solution"));
    assert!(ids.contains(&"away_context"));
    assert!(!ids.contains(&"BG1"), "the cited goal is in its own module");
    assert!(
        !ids.contains(&"BSn1"),
        "the cited solution is in its own module"
    );
    assert!(vehicle.nodes.iter().all(|node| node.elsewhere.is_none()));
    assert_eq!(
        node(&vehicle, "away_goal_interface").away,
        node(&whole, "away_goal_interface").away
    );
}

// ===== R19: an away element =====

#[test]
fn r19_an_away_element_draws_the_cited_texts_not_its_own() {
    let document = modules(
        &element(
            "Claim",
            "away",
            r#" isCitation="true" citedElement="g" assertionDeclaration="asCited""#,
            &format!(
                r#"<description xmi:id="d_away"><content><value lang="en" content="A stale copy."/></content></description>{}"#,
                tagged("assuranceForge.gsn.identifier", "OLD")
            ),
        ),
        &[
            element(
                "Claim",
                "g",
                "",
                &tagged("assuranceForge.gsn.identifier", "G7"),
            ),
            described("unused", "", "Unused."),
        ]
        .concat(),
    );
    let view = view(&document, "en");
    let drawn = node(&view, "away");
    assert_eq!(drawn.kind, NodeKind::Goal);
    assert_eq!(drawn.identifier, "G7");
    assert_eq!(drawn.name.as_deref(), Some("g"));
    assert_eq!(drawn.statement, None);
    assert!(codes_of(&view, "away").is_empty());
    // The file keeps its own text: the view never changes it.
    let own = document.get("away").expect("the Claim");
    assert_eq!(own.descriptions().count(), 1);
}

#[test]
fn r19_each_kind_is_repeated_by_its_own_declaration_or_as_cited() {
    let cases = [
        ("", "asserted", NodeKind::Goal),
        ("", "asCited", NodeKind::Goal),
        (
            r#" assertionDeclaration="needsSupport""#,
            "asserted",
            NodeKind::Goal,
        ),
        (
            r#" assertionDeclaration="assumed""#,
            "assumed",
            NodeKind::Assumption,
        ),
        (
            r#" assertionDeclaration="assumed""#,
            "asCited",
            NodeKind::Assumption,
        ),
        (
            r#" assertionDeclaration="axiomatic""#,
            "axiomatic",
            NodeKind::Justification,
        ),
        (
            r#" assertionDeclaration="axiomatic""#,
            "asCited",
            NodeKind::Justification,
        ),
    ];
    for (cited, declaration, kind) in cases {
        let document = modules(&citation("away", "g", declaration), &claim("g", cited));
        let view = view(&document, "en");
        let drawn = node(&view, "away");
        assert_eq!(drawn.kind, kind, "{cited} {declaration}");
        assert_eq!(
            drawn.away,
            away("g", "b", "B", "b"),
            "{cited} {declaration}"
        );
        assert!(codes_of(&view, "away").is_empty(), "{cited} {declaration}");
    }
}

#[test]
fn r19_the_undeveloped_mark_is_the_cited_goal_s_and_the_uninstantiated_mark_its_own() {
    let document = modules(
        &[
            citation("away", "g", "asCited"),
            claim(
                "abstract",
                r#" isCitation="true" citedElement="plain" isAbstract="true""#,
            ),
        ]
        .concat(),
        &[
            claim("g", r#" assertionDeclaration="needsSupport""#),
            claim("plain", r#" isAbstract="false""#),
        ]
        .concat(),
    );
    let view = view(&document, "en");
    assert!(node(&view, "away").undeveloped);
    assert!(!node(&view, "away").uninstantiated);
    assert!(!node(&view, "abstract").undeveloped);
    assert!(node(&view, "abstract").uninstantiated);
    assert_eq!(node(&view, "abstract").kind, NodeKind::Goal);
}

#[test]
fn r19_lines_to_and_from_an_away_element_are_drawn_as_the_file_says() {
    // MX8: a line from an away element is a GSN problem (M5's check), not
    // something the view hides.
    let document = modules(
        &[
            claim("top", ""),
            citation("away", "g", "asCited"),
            claim("below", ""),
            element(
                "AssertedInference",
                "into",
                r#" source="away" target="top""#,
                "",
            ),
            element(
                "AssertedInference",
                "from",
                r#" source="below" target="away""#,
                "",
            ),
        ]
        .concat(),
        &claim("g", ""),
    );
    let view = view(&document, "en");
    let edges: Vec<(&str, &str, EdgeKind)> = view
        .edges
        .iter()
        .map(|edge| (edge.from.as_str(), edge.to.as_str(), edge.kind))
        .collect();
    assert_eq!(
        edges,
        [
            ("top", "away", EdgeKind::SupportedBy),
            ("away", "below", EdgeKind::SupportedBy)
        ]
    );
    assert!(codes_of(&view, "into").is_empty());
    assert!(codes_of(&view, "from").is_empty());
}

// ===== R20: through interfaces =====

/// Package `b` holding `g` and an interface citing it; the interface's
/// own attributes, and what its citation cites, are given.
fn interface(implements: &str, cites: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api" implements="{implements}"><name content="Api"/>{}</argumentElement>"#,
        citation("api_g", cites, "asCited")
    )
}

#[test]
fn r20_an_interface_citation_is_read_through_and_named_as_the_module() {
    let document = modules(
        &citation("away", "api_g", "asCited"),
        &[claim("g", ""), interface("b", "g")].concat(),
    );
    let view = view(&document, "en");
    assert_eq!(node(&view, "away").kind, NodeKind::Goal);
    assert_eq!(node(&view, "away").away, away("g", "api", "Api", "b"));
    assert!(codes_of(&view, "away").is_empty());
}

#[test]
fn r20_a_chain_of_interfaces_is_read_through_each_once_and_names_the_first() {
    // Promotion (§1:4.6.5): `b` holds module `n`, whose interface publishes
    // `g`; `b`'s interface publishes that citation.
    let inner = format!(
        r#"<argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="n"><name content="N"/>{}<argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="n_api" implements="n"><name content="NApi"/>{}</argumentElement></argumentElement>"#,
        claim("g", ""),
        citation("n_api_g", "g", "asCited")
    );
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="a"><name content="A"/>{}</argumentPackage>
  <argumentPackage xmi:id="b"><name content="B"/>{inner}{}</argumentPackage>
</sacm:AssuranceCasePackage>"#,
        citation("away", "api_g", "asCited"),
        interface("b", "n_api_g"),
    );
    let document = read(text.as_bytes());
    let view = view(&document, "en");
    assert_eq!(node(&view, "away").away, away("g", "api", "Api", "n"));
}

#[test]
fn r20_r22_an_interface_that_does_not_implement_a_package_holding_the_element_reads_nothing() {
    for implements in ["a", ""] {
        let attribute = if implements.is_empty() {
            String::new()
        } else {
            format!(r#" implements="{implements}""#)
        };
        let api = format!(
            r#"<argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api"{attribute}><name content="Api"/>{}</argumentElement>"#,
            citation("api_g", "g", "asCited")
        );
        let text = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="a"><name content="A"/>{}</argumentPackage>
  <argumentPackage xmi:id="b"><name content="B"/>{}{api}</argumentPackage>
</sacm:AssuranceCasePackage>"#,
            citation("away", "api_g", "asCited"),
            claim("g", ""),
        );
        // Read tolerantly: an interface with no `implements` is a
        // multiplicity problem libSACM reports.
        let document = xmi::read(text.as_bytes(), &ReadOptions::default())
            .unwrap_or_else(|error| panic!("{error:?}"))
            .into_document();
        let view = view(&document, "en");
        assert_neutral(&view, "away", Code::NotAway);
    }
}

#[test]
fn r22_a_chain_that_returns_and_a_signpost_are_not_away_elements() {
    // Two interface citations citing each other.
    let looped = format!(
        r#"<argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api" implements="b"><name content="Api"/>{}{}</argumentElement>"#,
        citation("one", "two", "asCited"),
        citation("two", "one", "asCited"),
    );
    let document = modules(
        &citation("away", "one", "asCited"),
        &[claim("g", ""), looped].concat(),
    );
    assert_neutral(&view(&document, "en"), "away", Code::NotAway);
    // An ordinary away element of `b`, citing a goal of `a`: a signpost.
    let document = modules(
        &[claim("g", ""), citation("away", "signpost", "asCited")].concat(),
        &citation("signpost", "g", "asCited"),
    );
    let view = view(&document, "en");
    assert_eq!(node(&view, "signpost").kind, NodeKind::Goal);
    assert_neutral(&view, "away", Code::NotAway);
}

// ===== R21: another file =====

#[test]
fn r21_a_citation_by_href_is_neutral_and_kept() {
    let document = modules(
        &element(
            "Claim",
            "away",
            r#" isCitation="true" assertionDeclaration="asCited""#,
            r#"<citedElement href="other.sacm.xmi#g"/>"#,
        ),
        &claim("g", ""),
    );
    assert_neutral(&view(&document, "en"), "away", Code::CitesAnotherFile);
    // The same through an interface whose citation is of another file.
    let api = r#"<argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api" implements="b"><name content="Api"/><argumentElement xmi:type="sacm:Claim" xmi:id="api_g" isCitation="true" assertionDeclaration="asCited"><name content=""/><citedElement href="other.sacm.xmi#g"/></argumentElement></argumentElement>"#;
    let document = modules(&citation("away", "api_g", "asCited"), api);
    assert_neutral(&view(&document, "en"), "away", Code::CitesAnotherFile);
}

// ===== R22: not an away element =====

#[test]
fn r22_a_citation_that_names_nothing_is_not_an_away_element() {
    let document = modules(&claim("away", r#" isCitation="true""#), &claim("g", ""));
    assert_neutral(&view(&document, "en"), "away", Code::NotAway);
    // An id of no element: libSACM keeps it (SACM-REF-001).
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="a"><name content="A"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="away" isCitation="true" citedElement="missing"><name content=""/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let document = read(text.as_bytes());
    assert_neutral(&view(&document, "en"), "away", Code::NotAway);
}

#[test]
fn r22_a_citation_of_its_own_package_keeps_af_view_004() {
    let document = modules(
        &[claim("g", ""), citation("away", "g", "asCited")].concat(),
        "",
    );
    assert_neutral(&view(&document, "en"), "away", Code::Citation);
}

#[test]
fn r22_kinds_no_away_goal_assumption_or_justification_repeats_are_not_away_elements() {
    let b = [
        claim("g", ""),
        element("ArgumentReasoning", "s", "", ""),
        element("ArtifactReference", "sn", "", ""),
        element("ArtifactReference", "lonely", "", ""),
        claim("challenger", ""),
        claim("defeated", r#" assertionDeclaration="defeated""#),
        element("AssertedEvidence", "ev", r#" source="sn" target="g""#, ""),
        element(
            "AssertedInference",
            "counter",
            r#" source="challenger" target="g" isCounter="true""#,
            "",
        ),
        element("ArgumentGroup", "group", "", ""),
    ]
    .concat();
    // A Claim citing a Strategy, a Solution, a neutral reference, a counter
    // goal, a Claim drawn neutral, a relationship and a group.
    for cited in ["s", "sn", "lonely", "challenger", "defeated", "ev", "group"] {
        let document = modules(&citation("away", cited, "asCited"), &b);
        let view = view(&document, "en");
        assert_neutral(&view, "away", Code::NotAway);
    }
    // A cited Strategy, which no away element is.
    let document = modules(
        &element(
            "ArgumentReasoning",
            "away",
            r#" isCitation="true" citedElement="s""#,
            "",
        ),
        &b,
    );
    assert_neutral(&view(&document, "en"), "away", Code::NotAway);
    // A reference citing a Goal.
    let document = modules(
        &element(
            "ArtifactReference",
            "away",
            r#" isCitation="true" citedElement="g""#,
            "",
        ),
        &b,
    );
    assert_neutral(&view(&document, "en"), "away", Code::NotAway);
}

#[test]
fn r22_an_element_the_view_does_not_draw_is_not_repeated() {
    // A Claim inside an interface that is no citation: hidden (R15).
    let api = format!(
        r#"<argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api" implements="b"><name content="Api"/>{}</argumentElement>"#,
        claim("inside", "")
    );
    let document = modules(&citation("away", "inside", "asCited"), &api);
    assert_neutral(&view(&document, "en"), "away", Code::NotAway);
}

#[test]
fn r22_r16_a_cited_placeholder_says_more_so_it_is_drawn_and_repeated() {
    // R16 leaves a placeholder undrawn only while nothing else names it: a
    // citation does, so it is a Goal, and the citation an away goal.
    let document = modules(
        &citation("away", "held", "asCited"),
        &[
            claim("g", ""),
            element("ArgumentReasoning", "s", "", ""),
            element(
                "Claim",
                "held",
                "",
                &tagged("assuranceForge.gsn.placeholder", "subGoal"),
            )
            .replace(r#"<name content="held"/>"#, r#"<name content=""/>"#),
            element(
                "AssertedInference",
                "i",
                r#" source="held" target="g" reasoning="s""#,
                "",
            ),
        ]
        .concat(),
    );
    let view = view(&document, "en");
    assert_eq!(node(&view, "held").kind, NodeKind::Goal);
    assert_eq!(node(&view, "away").away, away("held", "b", "B", "b"));
}

// ===== R25: away solutions and contexts =====

/// A reference citing `cited`, with no text of its own, as this editor
/// writes it (W66).
fn reference(id: &str, cited: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="{id}" isCitation="true" citedElement="{cited}"><name content=""/></argumentElement>"#
    )
}

/// Module `b` with a Goal `g`, its Solution `sn` and its Context `c`.
fn evidence_and_context() -> String {
    [
        claim("g", ""),
        element(
            "ArtifactReference",
            "sn",
            "",
            &format!(
                r#"<description xmi:id="d_sn"><content><value lang="en" content="Brake test report."/></content></description>{}"#,
                tagged("assuranceForge.gsn.identifier", "Sn7")
            ),
        ),
        element(
            "ArtifactReference",
            "c",
            "",
            r#"<description xmi:id="d_c"><content><value lang="en" content="Public roads."/></content></description>"#,
        ),
        element("AssertedEvidence", "ev", r#" source="sn" target="g""#, ""),
        element("AssertedContext", "cx", r#" source="c" target="g""#, ""),
    ]
    .concat()
}

#[test]
fn r25_an_away_solution_or_context_draws_the_cited_texts_not_its_own() {
    for (cited, kind, identifier, statement) in [
        ("sn", NodeKind::Solution, "Sn7", "Brake test report."),
        ("c", NodeKind::Context, "c", "Public roads."),
    ] {
        let document = modules(
            &[
                claim("top", ""),
                element(
                    "ArtifactReference",
                    "away",
                    &format!(r#" isCitation="true" citedElement="{cited}""#),
                    &format!(
                        r#"<description xmi:id="d_away"><content><value lang="en" content="A stale copy."/></content></description>{}"#,
                        tagged("assuranceForge.gsn.identifier", "OLD")
                    ),
                ),
                element(
                    "AssertedEvidence",
                    "joined",
                    r#" source="away" target="top""#,
                    "",
                ),
            ]
            .concat(),
            &evidence_and_context(),
        );
        let view = view(&document, "en");
        let drawn = node(&view, "away");
        assert_eq!(drawn.kind, kind, "{cited}");
        assert_eq!(drawn.identifier, identifier, "{cited}");
        assert_eq!(drawn.name.as_deref(), Some(cited), "{cited}");
        assert_eq!(drawn.statement.as_deref(), Some(statement), "{cited}");
        assert!(!drawn.undeveloped, "{cited}");
        assert_eq!(drawn.away, away(cited, "b", "B", "b"), "{cited}");
        assert!(codes_of(&view, "away").is_empty(), "{cited}");
        // The file keeps its own text: the view never changes it.
        let own = document.get("away").expect("the reference");
        assert_eq!(own.descriptions().count(), 1, "{cited}");
    }
}

#[test]
fn r25_it_is_the_kind_it_cites_however_it_is_reached_and_its_lines_are_the_file_s() {
    // R9 to R11 read a local reference's kind from its lines; an away one
    // repeats the cited element's (MX7). A line the kind does not take is
    // drawn as the file says, for the GSN checks (M5) to report.
    for (cited, kind) in [("sn", NodeKind::Solution), ("c", NodeKind::Context)] {
        for (lines, drawn_lines) in [
            (
                element(
                    "AssertedEvidence",
                    "line",
                    r#" source="away" target="top""#,
                    "",
                ),
                vec![("top", "away", EdgeKind::SupportedBy)],
            ),
            (
                element(
                    "AssertedContext",
                    "line",
                    r#" source="away" target="top""#,
                    "",
                ),
                vec![("top", "away", EdgeKind::InContextOf)],
            ),
            (
                [
                    element(
                        "AssertedEvidence",
                        "line",
                        r#" source="away" target="top""#,
                        "",
                    ),
                    element(
                        "AssertedContext",
                        "line2",
                        r#" source="away" target="top""#,
                        "",
                    ),
                ]
                .concat(),
                vec![
                    ("top", "away", EdgeKind::SupportedBy),
                    ("top", "away", EdgeKind::InContextOf),
                ],
            ),
            (String::new(), vec![]),
        ] {
            let document = modules(
                &[claim("top", ""), reference("away", cited), lines].concat(),
                &evidence_and_context(),
            );
            let view = view(&document, "en");
            assert_eq!(node(&view, "away").kind, kind, "{cited} {drawn_lines:?}");
            assert!(codes_of(&view, "away").is_empty(), "{cited}");
            let edges: Vec<(&str, &str, EdgeKind)> = view
                .edges
                .iter()
                .filter(|edge| edge.to == "away")
                .map(|edge| (edge.from.as_str(), edge.to.as_str(), edge.kind))
                .collect();
            assert_eq!(edges, drawn_lines, "{cited}");
        }
    }
}

#[test]
fn r25_the_uninstantiated_mark_is_its_own() {
    let document = modules(
        &[
            reference("away", "sn"),
            element(
                "ArtifactReference",
                "abstract",
                r#" isCitation="true" citedElement="c" isAbstract="true""#,
                "",
            ),
        ]
        .concat(),
        &evidence_and_context().replace(r#"xmi:id="sn""#, r#"xmi:id="sn" isAbstract="true""#),
    );
    let view = view(&document, "en");
    assert!(!node(&view, "away").uninstantiated);
    assert!(node(&view, "abstract").uninstantiated);
    assert_eq!(node(&view, "abstract").kind, NodeKind::Context);
}

#[test]
fn r25_r20_r21_through_an_interface_and_by_href_as_an_away_goal_is() {
    let api = format!(
        r#"<argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api" implements="b"><name content="Api"/>{}</argumentElement>"#,
        reference("api_sn", "sn")
    );
    let document = modules(
        &reference("away", "api_sn"),
        &[evidence_and_context(), api].concat(),
    );
    let read = view(&document, "en");
    assert_eq!(node(&read, "away").kind, NodeKind::Solution);
    assert_eq!(node(&read, "away").away, away("sn", "api", "Api", "b"));
    // An interface that publishes another package reads nothing.
    let api = format!(
        r#"<argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api" implements="a"><name content="Api"/>{}</argumentElement>"#,
        reference("api_sn", "sn")
    );
    let document = modules(
        &reference("away", "api_sn"),
        &[evidence_and_context(), api].concat(),
    );
    assert_neutral(&view(&document, "en"), "away", Code::NotAway);
    // Another file.
    let document = modules(
        &element(
            "ArtifactReference",
            "away",
            r#" isCitation="true""#,
            r#"<citedElement href="other.sacm.xmi#sn"/>"#,
        ),
        &evidence_and_context(),
    );
    assert_neutral(&view(&document, "en"), "away", Code::CitesAnotherFile);
}

#[test]
fn r25_r22_what_no_away_solution_or_context_repeats_is_not_an_away_element() {
    let b = [
        evidence_and_context(),
        claim("assumed", r#" assertionDeclaration="assumed""#),
        element("ArgumentReasoning", "s", "", ""),
        element("ArtifactReference", "lonely", "", ""),
        element("ArtifactReference", "both", "", ""),
        element("ArtifactReference", "counter", "", ""),
        element(
            "AssertedEvidence",
            "ev_both",
            r#" source="both" target="g""#,
            "",
        ),
        element(
            "AssertedContext",
            "cx_both",
            r#" source="both" target="g""#,
            "",
        ),
        element(
            "AssertedEvidence",
            "ev_counter",
            r#" source="counter" target="g" isCounter="true""#,
            "",
        ),
        reference("signpost", "sn"),
    ]
    .concat();
    let a = [claim("top", ""), reference("away_sn", "sn")].concat();
    // A reference citing a Goal, an Assumption, a Strategy, a reference drawn
    // neutral (reached by nothing, or as both), counter evidence, an
    // ordinary away solution (a signpost) and a relationship.
    for cited in [
        "g", "assumed", "s", "lonely", "both", "counter", "away_sn", "ev",
    ] {
        let document = modules(&[a.clone(), reference("away", cited)].concat(), &b);
        let view = view(&document, "en");
        assert_neutral(&view, "away", Code::NotAway);
    }
    // A Claim citing a Solution or a Context (MX7: "a Context written as a
    // Claim ... is cited as one of them"; a Claim never repeats a reference).
    for cited in ["sn", "c"] {
        let document = modules(&citation("away", cited, "asCited"), &b);
        assert_neutral(&view(&document, "en"), "away", Code::NotAway);
    }
    // A reference of its own package keeps AF-VIEW-004.
    let document = modules(
        &[
            claim("top", ""),
            element("ArtifactReference", "own", "", ""),
            element(
                "AssertedEvidence",
                "ev_own",
                r#" source="own" target="top""#,
                "",
            ),
            reference("away", "own"),
        ]
        .concat(),
        "",
    );
    assert_neutral(&view(&document, "en"), "away", Code::Citation);
}

#[test]
fn r25_a_cited_term_context_is_repeated_with_the_term_s_text() {
    // T4: the cited context names a term and has no text of its own; the
    // away context draws the text the cited one draws, the term's.
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <terminologyPackage xmi:id="glossary"><name content="Glossary"/>
    <terminologyElement xmi:type="sacm:Term" xmi:id="term" value="ODD"><name content="ODD"/><description xmi:id="d_term"><content><value lang="en" content="Operational design domain."/></content></description></terminologyElement>
  </terminologyPackage>
  <argumentPackage xmi:id="a"><name content="A"/>{}</argumentPackage>
  <argumentPackage xmi:id="b"><name content="B"/>{}{}{}</argumentPackage>
</sacm:AssuranceCasePackage>"#,
        reference("away", "c"),
        claim("g", ""),
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="c" referencedArtifactElement="term"><name content=""/></argumentElement>"#,
        element("AssertedContext", "cx", r#" source="c" target="g""#, ""),
    );
    let document = read(text.as_bytes());
    let view = view(&document, "en");
    let cited = node(&view, "c");
    assert!(cited.term.is_some(), "setup: a term context");
    let drawn = node(&view, "away");
    assert_eq!(drawn.kind, NodeKind::Context);
    assert_eq!(drawn.name, cited.name);
    assert_eq!(
        drawn.statement.as_deref(),
        Some("Operational design domain.")
    );
    // Its texts are the cited context's, not a term of its own.
    assert_eq!(drawn.term, None);
}

#[test]
fn r25_af_gsn_015_an_away_context_repeating_a_term_context_s_drawn_text_is_no_problem() {
    // As r25_a_cited_term_context_is_repeated_with_the_term_s_text, with an
    // away context that writes out the name and statement the cited one
    // draws, its term's (T4): an exact repetition (Table 1:4-1).
    let document = |name: &str, statement: &str| {
        let away = format!(
            r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="away" isCitation="true" citedElement="c"><name content="{name}"/><description xmi:id="d_away"><content><value lang="en" content="{statement}"/></content></description></argumentElement>"#
        );
        let text = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <terminologyPackage xmi:id="glossary"><name content="Glossary"/>
    <terminologyElement xmi:type="sacm:Term" xmi:id="term" value="ODD"><name content="ODD"/><description xmi:id="d_term"><content><value lang="en" content="Operational design domain."/></content></description></terminologyElement>
  </terminologyPackage>
  <argumentPackage xmi:id="a"><name content="A"/>{}</argumentPackage>
  <argumentPackage xmi:id="b"><name content="B"/>{}{}{}</argumentPackage>
</sacm:AssuranceCasePackage>"#,
            away,
            claim("g", ""),
            r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="c" referencedArtifactElement="term"><name content=""/></argumentElement>"#,
            element("AssertedContext", "cx", r#" source="c" target="g""#, ""),
        );
        read(text.as_bytes())
    };
    let repeated = document("ODD", "Operational design domain.");
    for language in ["en", "ja"] {
        let view = view(&repeated, language);
        assert!(node(&view, "c").term.is_some(), "setup: a term context");
        let away = node(&view, "away");
        assert_eq!(away.kind, NodeKind::Context, "setup");
        assert_eq!(
            wellformed::differing_texts(&repeated, away),
            [],
            "{language}"
        );
        assert!(
            !wellformed::check(&repeated, &view)
                .iter()
                .any(|finding| finding.rule == Rule::AwayTextDiffers),
            "{language}"
        );
    }
    // What the term does not say differs.
    let stale = document("Domain", "Where it runs.");
    let view = view(&stale, "en");
    assert_eq!(
        wellformed::differing_texts(&stale, node(&view, "away")),
        [wellformed::OwnText::Name, wellformed::OwnText::Statement]
    );
}

#[test]
fn r25_r1_a_recorded_type_on_an_away_reference_is_checked_against_its_class() {
    // R1: Solution and Context agree with an ArtifactReference, whatever it
    // cites; a recorded away type is not used. Either way it is away.
    for (value, code) in [
        ("{http://acwg.org/3.0/gsn}Solution", None),
        ("{http://acwg.org/3.0/gsn}Context", None),
        (
            "{http://acwg.org/3.0/gsn}AwaySolution",
            Some(Code::RecordedTypeNotUsed),
        ),
        (
            "{http://acwg.org/3.0/gsn}Goal",
            Some(Code::RecordedTypeNotUsed),
        ),
    ] {
        let document = modules(
            &element(
                "ArtifactReference",
                "away",
                r#" isCitation="true" citedElement="sn""#,
                &tagged("sacm.import.extensionType", value),
            ),
            &evidence_and_context(),
        );
        let view = view(&document, "en");
        assert_eq!(node(&view, "away").kind, NodeKind::Solution, "{value}");
        assert!(node(&view, "away").away.is_some(), "{value}");
        assert_eq!(
            codes_of(&view, "away"),
            code.into_iter().collect::<Vec<_>>(),
            "{value}"
        );
    }
}

// ===== R23: the declaration =====

#[test]
fn r23_a_declaration_that_is_neither_as_cited_nor_the_cited_kind_is_neutral() {
    let cases = [
        ("", "assumed"),
        ("", "axiomatic"),
        ("", "needsSupport"),
        ("", "defeated"),
        (r#" assertionDeclaration="assumed""#, "asserted"),
        (r#" assertionDeclaration="axiomatic""#, "assumed"),
    ];
    for (cited, declaration) in cases {
        let document = modules(&citation("away", "g", declaration), &claim("g", cited));
        assert_neutral(&view(&document, "en"), "away", Code::AwayDeclaration);
    }
}

#[test]
fn r23_r1_a_recorded_type_on_an_away_claim_agrees_only_with_its_own_declaration() {
    // asCited agrees with no recorded type: AF-VIEW-001, and still away.
    let document = modules(
        &element(
            "Claim",
            "away",
            r#" isCitation="true" citedElement="j" assertionDeclaration="asCited""#,
            &tagged("assuranceForge.gsn.role", "Justification"),
        ),
        &claim("j", r#" assertionDeclaration="axiomatic""#),
    );
    let read = view(&document, "en");
    assert_eq!(node(&read, "away").kind, NodeKind::Justification);
    assert_eq!(codes_of(&read, "away"), [Code::RecordedTypeNotUsed]);
    // An axiomatic Claim tagged a Justification citing a Goal: the
    // declaration is not the Goal's.
    let document = modules(
        &element(
            "Claim",
            "away",
            r#" isCitation="true" citedElement="g" assertionDeclaration="axiomatic""#,
            &tagged("assuranceForge.gsn.role", "Justification"),
        ),
        &claim("g", ""),
    );
    assert_neutral(&view(&document, "en"), "away", Code::AwayDeclaration);
}

// ===== MX5: module identifiers =====

#[test]
fn mx5_a_module_is_named_by_its_name_else_its_id_and_by_its_id_when_another_has_its_name() {
    let document = modules_named(
        "A",
        "Shared",
        &citation("away", "g", "asCited"),
        &claim("g", ""),
    );
    assert_eq!(
        node(&view(&document, "en"), "away").away,
        away("g", "b", "Shared", "b")
    );
    for (a, b) in [("Same", "Same"), ("A", "  "), ("A", "")] {
        let document = modules_named(a, b, &citation("away", "g", "asCited"), &claim("g", ""));
        let view = view(&document, "en");
        assert_eq!(
            node(&view, "away").away,
            away("g", "b", "b", "b"),
            "{a:?} {b:?}"
        );
        assert_eq!(module_identifier(&document, "b").as_deref(), Some("b"));
    }
    // An interface with a package's name is named by its id too.
    let document = modules_named(
        "A",
        "Api",
        &citation("away", "api_g", "asCited"),
        &[claim("g", ""), interface("b", "g")].concat(),
    );
    assert_eq!(
        node(&view(&document, "en"), "away").away,
        away("g", "api", "api", "b")
    );
    // A name that is another module's id is not used: unnamed, `b` is named
    // `b`, so `a`, named "b", is named by its id. A module's own id as its
    // name is.
    let document = modules_named("b", "", &claim("x", ""), &claim("g", ""));
    assert_eq!(module_identifier(&document, "b").as_deref(), Some("b"));
    assert_eq!(module_identifier(&document, "a").as_deref(), Some("a"));
    let document = modules_named("a", "B", &claim("x", ""), &claim("g", ""));
    assert_eq!(module_identifier(&document, "a").as_deref(), Some("a"));
    assert_eq!(module_identifier(&document, "b").as_deref(), Some("B"));
}

#[test]
fn mx5_the_a6_mark_and_an_acp_label_name_a_package_the_same_way() {
    let document = modules_named(
        "Same",
        "Same",
        &[
            claim("top", ""),
            claim("sub", ""),
            element(
                "AssertedInference",
                "i",
                r#" source="sub" target="top" metaClaim="conf""#,
                "",
            ),
            element(
                "AssertedInference",
                "across",
                r#" source="g" target="top""#,
                "",
            ),
        ]
        .concat(),
        &[claim("g", ""), claim("conf", "")].concat(),
    );
    let whole = view(&document, "en");
    let acp = whole.acps.first().expect("an ACP");
    assert_eq!(acp.label, "conf[b]");
    let shown = of_package(&document, &whole, "a").expect("a package");
    let elsewhere = node(&shown, "g").elsewhere.as_ref().expect("a mark");
    assert_eq!(elsewhere.name, "b");
}

// ===== D4, and the checks that count identifiers =====

#[test]
fn d4_every_argument_element_of_every_sample_appears_once() {
    let folder = format!("{}/../../testdata/sacm", env!("CARGO_MANIFEST_DIR"));
    let mut names: Vec<String> = std::fs::read_dir(&folder)
        .unwrap_or_else(|error| panic!("setup: {folder}: {error}"))
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".sacm.xmi"))
        .collect();
    names.sort();
    assert!(names.iter().any(|name| name == "modular.sacm.xmi"));
    for name in &names {
        let bytes = std::fs::read(format!("{folder}/{name}"))
            .unwrap_or_else(|error| panic!("setup: {name}: {error}"));
        let document = xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict))
            .unwrap_or_else(|error| panic!("{name}: {error:?}"))
            .into_document();
        let view = view(&document, "en");
        let expected: Vec<&str> = document
            .elements()
            .filter(|element| {
                // A package and a binding (a contract module, R30) are
                // containers; an interface, and a citation in it that
                // publishes a node drawn, are drawn as that node's public
                // decorator (R15, R26; #1327).
                element.kind().package() == MetamodelPackage::Argumentation
                    && !matches!(
                        element.kind(),
                        SacmKind::ArgumentPackage | SacmKind::ArgumentPackageBinding
                    )
                    && !decorates(&document, &view, *element)
            })
            .map(|element| element.id().as_str())
            .collect();
        let mut seen: HashSet<&str> = HashSet::new();
        let relationships: HashSet<&str> = view
            .edges
            .iter()
            .map(|edge| edge.relationship.as_str())
            .collect();
        for id in view
            .nodes
            .iter()
            .map(|node| node.id.as_str())
            .chain(relationships)
            .chain(view.unplaced.iter().map(|item| item.id.as_str()))
        {
            assert!(seen.insert(id), "{name}: {id} appears more than once");
        }
        let expected: HashSet<&str> = expected.into_iter().collect();
        assert_eq!(seen, expected, "{name}");
    }
}

/// Whether the public decorator draws `element`: it is an argument
/// package's interface, or a citation in one that reads through citations
/// to a node the view draws public (R15, R26).
fn decorates(document: &Document, view: &View, element: sacm::model::SacmElement<'_>) -> bool {
    if element.kind() == SacmKind::ArgumentPackageInterface {
        return true;
    }
    if element
        .parent()
        .is_none_or(|parent| parent.kind() != SacmKind::ArgumentPackageInterface)
    {
        return false;
    }
    let mut cited = element;
    for _ in 0..16 {
        match cited
            .cited_element()
            .and_then(|id| document.get(id.as_str()))
        {
            Some(next) if next.is_citation() => cited = next,
            Some(next) => {
                return view
                    .nodes
                    .iter()
                    .any(|node| node.id == next.id().as_str() && node.public);
            }
            None => return false,
        }
    }
    false
}

#[test]
fn mx11_af_gsn_009_does_not_count_away_elements() {
    let document = sample("modular.sacm.xmi");
    let read = view(&document, "en");
    let rules: Vec<Rule> = wellformed::check(&document, &read)
        .iter()
        .map(|finding| finding.rule)
        .collect();
    assert!(!rules.contains(&Rule::DuplicateIdentifier), "{rules:?}");
    let x = element(
        "Claim",
        "x",
        "",
        &tagged("assuranceForge.gsn.identifier", "g"),
    );
    // Two non-away nodes of one module that share one still do.
    let document = modules(
        &citation("away", "g", "asCited"),
        &[claim("g", ""), x.clone()].concat(),
    );
    let view = view(&document, "en");
    let shared: Vec<Vec<String>> = wellformed::check(&document, &view)
        .into_iter()
        .filter(|finding| finding.rule == Rule::DuplicateIdentifier)
        .map(|finding| finding.nodes)
        .collect();
    assert_eq!(shared, [vec!["g".to_owned(), "x".to_owned()]]);
    // And its repair renumbers them, the away element left out as there.
    let given = af_gsn::commands::renumbering(&document, &view, &shared[0])
        .expect("the nodes AF-GSN-009 names are renumbered");
    assert_eq!(given.len(), 1);
    assert_eq!(given[0].0, "x");
    // Of two modules, they do not (MX22: GSN v3 §1:4.2.2).
    let document = modules(
        &[citation("away", "g", "asCited"), x].concat(),
        &claim("g", ""),
    );
    let apart = af_gsn::view::view(&document, "en");
    assert!(
        wellformed::check(&document, &apart)
            .iter()
            .all(|finding| finding.rule != Rule::DuplicateIdentifier)
    );
}

// ===== Edits leave an away element's own declaration as it is =====

#[test]
fn nothing_is_added_under_an_away_goal_so_its_declaration_stays() {
    // MX8 (W61): an away goal is developed in the module it cites; and its
    // mark is BG2's (R19), so its asCited is never rewritten.
    let mut document = sample("modular.sacm.xmi");
    let shown = view(&document, "en");
    assert!(node(&shown, "away_goal_interface").undeveloped);
    assert!(matches!(
        af_gsn::commands::add(
            &mut document,
            &shown,
            af_gsn::commands::Target::Node("away_goal_interface"),
            af_gsn::ElementKind::Goal,
        ),
        Err(af_gsn::commands::AddError::Refused(
            af_gsn::commands::Refusal::UnderAway
        ))
    ));
    let citation = document.get("away_goal_interface").expect("the citation");
    assert_eq!(
        citation.assertion_declaration(),
        Some(AssertionDeclaration::AsCited)
    );
}

#[test]
fn an_away_goal_is_not_marked_undeveloped_or_cleared() {
    // Declared asserted, it would take needsSupport and stop being an away
    // goal (R23); its mark is the cited goal's, set there (W62).
    let document = sample("modular.sacm.xmi");
    let shown = view(&document, "en");
    for id in ["away_goal_asserted", "away_goal_cited"] {
        for mark in [true, false] {
            assert_eq!(
                af_gsn::commands::undeveloped_change(&document, &shown, id, mark),
                Err(af_gsn::commands::Refusal::AwayRepeats),
                "{id} {mark}"
            );
        }
    }
}

#[test]
fn an_away_goal_may_be_context_and_a_goal_still_may_not() {
    // GSN v3 §1:4.3.8 and Table 1:4-2: InContextOf goal-to-away_goal.
    let document = modules(
        &[
            claim("top", ""),
            citation("away", "g", "asCited"),
            claim("local", ""),
            element(
                "AssertedContext",
                "c",
                r#" source="away local" target="top""#,
                "",
            ),
        ]
        .concat(),
        &claim("g", ""),
    );
    let view = view(&document, "en");
    let contextual: Vec<Vec<String>> = wellformed::check(&document, &view)
        .into_iter()
        .filter(|finding| finding.rule == Rule::NotContextual)
        .map(|finding| finding.nodes)
        .collect();
    assert_eq!(contextual, [vec!["top".to_owned(), "local".to_owned()]]);
}
