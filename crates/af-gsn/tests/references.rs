//! Module and contract references (M8 of
//! `docs/roadmap/modular-extension.md`, MX17): read (R27, R28 of
//! `docs/standards/sacm-gsn-mapping.md`), added (W68, W69), and checked
//! (AF-GSN-017 to 019). A module reference is an `ArtifactReference` whose
//! `referencedArtifactElement` is exactly one `ArgumentPackage`; a contract
//! reference the same with an `ArgumentPackageBinding`; either reached by
//! `AssertedEvidence` (support) or `AssertedContext` (context), read before
//! R9 and R10. Each write reads back strictly with no diagnostic; each
//! refusal leaves the document as it was, to the byte.

use af_gsn::ElementKind;
use af_gsn::commands::TextSet;
use af_gsn::commands::{
    AddError, Challenged, Refusal, Target, TextField, add_away, add_module_reference, away_choices,
    challenge, connect_node, module_removal, move_node, reference_choice, set_text,
};
use af_gsn::view::{Code, EdgeKind, NodeKind, View, view};
use af_gsn::wellformed::{self, Rule};
use sacm::model::{AssertionDeclaration, Document, ElementKind as SacmKind, ReferenceEnd};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

fn strict(bytes: &[u8]) -> sacm::xmi::ReadOutput {
    xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("a strict read refused it: {error:?}"))
}

fn read(bytes: &[u8]) -> Document {
    let output = strict(bytes);
    assert!(
        output.diagnostics().is_empty(),
        "setup: the strict read reported {:?}",
        output.diagnostics()
    );
    output.document().clone()
}

fn sample(name: &str) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    read(&bytes)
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

/// An `ArtifactReference` naming `named` (R27, R28).
fn reference(id: &str, named: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="{id}" referencedArtifactElement="{named}"><name content=""/></argumentElement>"#
    )
}

/// Three argument packages: `a`, holding `body`, which may hold more
/// packages; `b`, with a Goal; `c`, empty. And a binding of `b` and `c`.
fn case(body: &str) -> Document {
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="a"><name content="A"/>
    {body}
  </argumentPackage>
  <argumentPackage xmi:id="b"><name content="B"/>
    {bg}
  </argumentPackage>
  <argumentPackage xmi:id="c"><name content="C"/></argumentPackage>
  <argumentPackage xmi:type="sacm:ArgumentPackageBinding" xmi:id="k" participantPackage="b c"><name content="K"/></argumentPackage>
</sacm:AssuranceCasePackage>"#,
        bg = element("Claim", "bg", "", "")
    );
    read(text.as_bytes())
}

fn node<'v>(view: &'v View, id: &str) -> &'v af_gsn::view::Node {
    view.nodes
        .iter()
        .find(|node| node.id == id)
        .unwrap_or_else(|| panic!("{id} is drawn"))
}

fn codes(view: &View, id: &str) -> Vec<Code> {
    view.findings
        .iter()
        .filter(|finding| finding.element == id)
        .map(|finding| finding.code)
        .collect()
}

fn has_edge(view: &View, from: &str, to: &str, kind: EdgeKind) -> bool {
    view.edges
        .iter()
        .any(|edge| edge.from == from && edge.to == to && edge.kind == kind)
}

fn rules(document: &Document) -> Vec<(Rule, Vec<String>)> {
    let view = view(document, "en");
    wellformed::check(document, &view)
        .into_iter()
        .map(|finding| (finding.rule, finding.nodes))
        .collect()
}

// ===== Reading (R27, R28) =====

#[test]
fn r27_r28_the_fixture_reads_its_references() {
    let document = sample("modular-references.sacm.xmi");
    let view = view(&document, "en");

    let braking = node(&view, "ref_braking");
    assert_eq!(braking.kind, NodeKind::ModuleReference);
    // Table 1:4-1: "{module Identifier}", MX5's.
    assert_eq!(braking.identifier, "Braking");
    let named = braking.reference.as_ref().expect("a reference");
    assert_eq!(named.names, "pkg_braking");
    assert_eq!(named.identifier, "Braking");
    // Its own description is the module description (§2:5.2.6).
    assert_eq!(
        braking.statement.as_deref(),
        Some("Argument that the brakes stop the vehicle safely.")
    );
    assert!(has_edge(&view, "G1", "ref_braking", EdgeKind::SupportedBy));

    let steering = node(&view, "ref_steering");
    assert_eq!(steering.kind, NodeKind::ModuleReference);
    assert_eq!(steering.identifier, "Steering");
    assert_eq!(steering.statement, None, "none of its own, none drawn");
    assert!(has_edge(&view, "G1", "ref_steering", EdgeKind::InContextOf));

    let context = node(&view, "ref_braking_context");
    assert_eq!(context.kind, NodeKind::ModuleReference);
    assert!(has_edge(
        &view,
        "S1",
        "ref_braking_context",
        EdgeKind::InContextOf
    ));

    let contract = node(&view, "ref_contract");
    assert_eq!(contract.kind, NodeKind::ContractReference);
    assert_eq!(contract.identifier, "BrakingContract");
    assert_eq!(
        contract
            .reference
            .as_ref()
            .map(|named| named.names.as_str()),
        Some("contract_brakes")
    );
    assert!(has_edge(&view, "G3", "ref_contract", EdgeKind::SupportedBy));
    // R28: drawn, and it opens its contract module (R30), so no code
    // (AF-VIEW-022 narrowed by the contracts plan's K1).
    assert!(codes(&view, "ref_contract").is_empty());
    assert!(contract.reference.as_ref().is_some_and(|named| named.opens));
    for id in ["ref_braking", "ref_steering", "ref_braking_context"] {
        assert!(codes(&view, id).is_empty(), "{id}: {:?}", codes(&view, id));
    }

    // In Japanese, the description in its language (T3).
    let ja = af_gsn::view::view(&document, "ja");
    assert_eq!(
        node(&ja, "ref_braking").statement.as_deref(),
        Some("ブレーキが車両を安全に停止させることの論証。")
    );
    // The fixture is well formed GSN: Table 1:4-2 allows each line.
    assert!(rules(&document).is_empty(), "{:?}", rules(&document));
}

#[test]
fn r27_read_before_r9_and_r10_however_reached_by_evidence_or_context() {
    let document = case(
        &[
            element("Claim", "g", "", ""),
            reference("both", "b"),
            reference("alone", "c"),
            element("AssertedEvidence", "e", r#" source="both" target="g""#, ""),
            element("AssertedContext", "x", r#" source="both" target="g""#, ""),
        ]
        .concat(),
    );
    let view = view(&document, "en");
    // "May be used in support and/or as context" (Table 1:4-1): both, and
    // neither, are a module reference still.
    assert_eq!(node(&view, "both").kind, NodeKind::ModuleReference);
    assert_eq!(node(&view, "alone").kind, NodeKind::ModuleReference);
    assert!(codes(&view, "both").is_empty());
    assert!(codes(&view, "alone").is_empty());
}

#[test]
fn r27_what_is_no_reference_is_read_as_before() {
    let document = case(&[
        element("Claim", "g", "", ""),
        // Two elements named: no one module.
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="two" referencedArtifactElement="b c"><name content=""/></argumentElement>"#.to_owned(),
        // An interface is no argument package of MX17's.
        reference("iface", "api_a"),
        // A goal is no module.
        reference("goal", "bg"),
        // Reached as the source of an inference: R11.
        reference("inferred", "b"),
        // Counter evidence (E5) is a Solution (R9).
        reference("counter", "b"),
        // A citation is read by R12 first.
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="cited" isCitation="true" citedElement="bg" referencedArtifactElement="b"><name content=""/></argumentElement>"#.to_owned(),
        // A recorded type is read by R1 first.
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="typed" referencedArtifactElement="b"><name content=""/><taggedValue xmi:id="tv_typed"><key><value content="sacm.import.extensionType"/></key><content><value content="{http://acwg.org/3.0/gsn}Solution"/></content></taggedValue></argumentElement>"#.to_owned(),
        element(
            "AssertedEvidence",
            "e",
            r#" source="two iface goal typed" target="g""#,
            "",
        ),
        element("AssertedInference", "i", r#" source="inferred" target="g""#, ""),
        element(
            "AssertedEvidence",
            "ce",
            r#" source="counter" target="g" isCounter="true""#,
            "",
        ),
        element("AssertedEvidence", "e2", r#" source="cited" target="g""#, ""),
        r#"<argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_a" implements="a"><name content="AI"/></argumentElement>"#.to_owned(),
    ]
    .concat());
    let view = view(&document, "en");
    for id in ["two", "iface", "goal", "typed", "counter"] {
        assert_eq!(node(&view, id).kind, NodeKind::Solution, "{id}");
        assert!(node(&view, id).reference.is_none(), "{id}");
    }
    assert_eq!(node(&view, "inferred").kind, NodeKind::Neutral);
    assert_eq!(
        codes(&view, "inferred"),
        vec![Code::ArtifactReferenceNotPlaced]
    );
    // An `ArtifactReference` citing a goal is no away element (R22).
    assert_eq!(node(&view, "cited").kind, NodeKind::Neutral);
    assert!(node(&view, "cited").reference.is_none());
}

#[test]
fn r28_a_contract_identifier_is_its_name_unless_a_module_has_it() {
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="a"><name content="A"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g"><name content="g"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="r" referencedArtifactElement="k"><name content=""/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="m" referencedArtifactElement="b"><name content=""/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="e" source="r m" target="g"><name content="e"/></argumentElement>
  </argumentPackage>
  <argumentPackage xmi:id="b"><name content="Shared"/></argumentPackage>
  <argumentPackage xmi:id="c"><name content="C"/></argumentPackage>
  <argumentPackage xmi:type="sacm:ArgumentPackageBinding" xmi:id="k" participantPackage="b c"><name content="Shared"/></argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let document = read(text.as_bytes());
    let view = view(&document, "en");
    // MX5: "the module identifier must uniquely identify an argument
    // module"; the contract's falls back to its id. The module's is as MX5
    // has always drawn it, counting modules and interfaces only.
    assert_eq!(node(&view, "r").identifier, "k");
    assert_eq!(node(&view, "m").identifier, "Shared");
}

#[test]
fn r28_a_contracts_id_leaves_a_modules_identifier_as_mx5_gives_it() {
    // Module `b` is named `k`, the binding's id: its identifier is still
    // its name, as MX5 has always given it, bindings or none.
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="a"><name content="A"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g"><name content="g"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="r" referencedArtifactElement="k"><name content=""/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="m" referencedArtifactElement="b"><name content=""/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="e" source="r m" target="g"><name content="e"/></argumentElement>
  </argumentPackage>
  <argumentPackage xmi:id="b"><name content="k"/></argumentPackage>
  <argumentPackage xmi:id="c"><name content="C"/></argumentPackage>
  <argumentPackage xmi:type="sacm:ArgumentPackageBinding" xmi:id="k" participantPackage="b c"><name content="Brakes"/></argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let document = read(text.as_bytes());
    let view = view(&document, "en");
    assert_eq!(node(&view, "m").identifier, "k");
    assert_eq!(node(&view, "r").identifier, "Brakes");
}

// ===== The GSN checks (AF-GSN-017 to 019) =====

#[test]
fn af_gsn_017_018_019_where_table_1_4_2_does_not_join_a_reference() {
    let document = case(
        &[
            element("Claim", "g", "", ""),
            element("Claim", "g2", "", ""),
            element("ArgumentReasoning", "s", "", ""),
            reference("developed", "b"),
            reference("contract_context", "k"),
            reference("own", "a"),
            reference("under_strategy", "c"),
            reference("contract_developed", "k"),
            element(
                "AssertedEvidence",
                "e",
                r#" source="developed own" target="g""#,
                "",
            ),
            // A line from a module reference, and from a contract reference.
            element(
                "AssertedInference",
                "i",
                r#" source="g2" target="developed""#,
                "",
            ),
            element(
                "AssertedEvidence",
                "e3",
                r#" source="contract_developed" target="g""#,
                "",
            ),
            element(
                "AssertedContext",
                "x2",
                r#" source="g2" target="contract_developed""#,
                "",
            ),
            element(
                "AssertedContext",
                "x",
                r#" source="contract_context" target="g""#,
                "",
            ),
            element(
                "AssertedInference",
                "i_s",
                r#" source="g2" target="g" reasoning="s""#,
                "",
            ),
            element(
                "AssertedEvidence",
                "e2",
                r#" source="under_strategy" target="s""#,
                "",
            ),
        ]
        .concat(),
    );
    let view = view(&document, "en");
    let findings = wellformed::check(&document, &view);
    let of = |rule: Rule| -> Vec<Vec<String>> {
        findings
            .iter()
            .filter(|finding| finding.rule == rule)
            .map(|finding| finding.nodes.clone())
            .collect()
    };
    let pair = |a: &str, b: &str| vec![a.to_owned(), b.to_owned()];
    assert_eq!(
        of(Rule::ReferenceDeveloped),
        vec![pair("developed", "g2"), pair("contract_developed", "g2")]
    );
    assert_eq!(
        of(Rule::ContractAsContext),
        vec![pair("g", "contract_context")]
    );
    assert_eq!(of(Rule::ReferenceToOwnModule), vec![vec!["own".to_owned()]]);
    // A Strategy is supported only by Goals (Table 1:4-2 lists no
    // strategy-to-module_reference under SupportedBy).
    assert!(
        findings
            .iter()
            .any(|finding| finding.rule == Rule::StrategySupportedByNonGoal
                && finding.nodes == pair("s", "under_strategy"))
    );
    // A module reference as context is no AF-GSN-005.
    assert!(
        !findings
            .iter()
            .any(|finding| finding.rule == Rule::NotContextual)
    );
    // Each names its kind's requirement, an error.
    for finding in &findings {
        let expected = match (finding.rule, finding.nodes.first().map(String::as_str)) {
            (Rule::ReferenceDeveloped, Some("contract_developed")) => "GSN3-MOD-009",
            (Rule::ReferenceDeveloped | Rule::ReferenceToOwnModule, _) => "GSN3-MOD-008",
            (Rule::ContractAsContext, _) => "GSN3-MOD-009",
            _ => continue,
        };
        assert_eq!(finding.requirement(&view), expected, "{finding:?}");
        assert!(finding.rule.is_error());
    }
}

#[test]
fn af_gsn_019_a_reference_to_a_module_that_holds_its_own() {
    let document = case(&[
        r#"<argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="inner"><name content="Inner"/>"#,
        &element("Claim", "g", "", ""),
        &reference("outer", "a"),
        &reference("self", "inner"),
        &reference("fine", "b"),
        &element("AssertedEvidence", "e", r#" source="outer self fine" target="g""#, ""),
        "</argumentElement>",
    ]
    .concat());
    let found: Vec<Vec<String>> = rules(&document)
        .into_iter()
        .filter(|(rule, _)| *rule == Rule::ReferenceToOwnModule)
        .map(|(_, nodes)| nodes)
        .collect();
    assert_eq!(
        found,
        vec![vec!["outer".to_owned()], vec!["self".to_owned()]]
    );
}

/// Packages `a`, `b` and `c`, each with a goal, and in each a module
/// reference in support of its goal to each package of `names`, its own
/// listed first: `a` naming `b` is `("a", &["b"])`.
fn referring(names: &[(&str, &[&str])]) -> Document {
    let mut packages = String::new();
    for (package, named) in names {
        let mut body = element("Claim", &format!("g_{package}"), "", "");
        for target in *named {
            let id = format!("{package}_to_{target}");
            body.push_str(&reference(&id, target));
            body.push_str(&element(
                "AssertedEvidence",
                &format!("e_{id}"),
                &format!(r#" source="{id}" target="g_{package}""#),
                "",
            ));
        }
        packages.push_str(&format!(
            r#"<argumentPackage xmi:id="{package}"><name content="{package}"/>{body}</argumentPackage>"#
        ));
    }
    read(format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>{packages}
</sacm:AssuranceCasePackage>"#
    )
    .as_bytes())
}

fn circular(document: &Document) -> Vec<String> {
    let mut found: Vec<String> = rules(document)
        .into_iter()
        .filter(|(rule, _)| *rule == Rule::ReferenceToOwnModule)
        .flat_map(|(_, nodes)| nodes)
        .collect();
    found.sort();
    found
}

#[test]
fn af_gsn_019_references_that_lead_back_to_their_own_module() {
    // `a` and `b` name each other: each goal is supported by an argument
    // that contains it, through the other module.
    let mutual = referring(&[("a", &["b"]), ("b", &["a"]), ("c", &[])]);
    assert_eq!(circular(&mutual), ["a_to_b", "b_to_a"]);
    // Through a third, the same.
    let three = referring(&[("a", &["b"]), ("b", &["c"]), ("c", &["a"])]);
    assert_eq!(circular(&three), ["a_to_b", "b_to_c", "c_to_a"]);
    // A chain that does not come back is none.
    let chain = referring(&[("a", &["b"]), ("b", &["c"]), ("c", &[])]);
    assert_eq!(circular(&chain), Vec::<String>::new());
    // A reference beside a cycle it is not on is none either, and the walk
    // through the cycle ends.
    let beside = referring(&[("a", &["b"]), ("b", &["c"]), ("c", &["b"])]);
    assert_eq!(circular(&beside), ["b_to_c", "c_to_b"]);
}

#[test]
fn w68_a_module_whose_references_lead_back_is_not_named() {
    let mut document = referring(&[("a", &["b"]), ("b", &["c"]), ("c", &[])]);
    let shown = view(&document, "en");
    let home = |package: &str| sacm::model::ElementId::new(package);
    // From `c`, `a` leads back through `b`; `b` itself does too.
    assert!(!af_gsn::commands::referable(&document, &home("c"), "a"));
    assert!(!af_gsn::commands::referable(&document, &home("c"), "b"));
    // From `b`, `a` leads back; from `a`, `c` does not.
    assert!(!af_gsn::commands::referable(&document, &home("b"), "a"));
    assert!(af_gsn::commands::referable(&document, &home("a"), "c"));
    let before = bytes(&document);
    match add_module_reference(&mut document, &shown, "g_c", "a", false) {
        Err(AddError::Refused(refusal)) => assert_eq!(refusal, Refusal::ReferenceNotElsewhere),
        other => panic!("{other:?}"),
    }
    assert_eq!(bytes(&document), before);
    assert!(add_module_reference(&mut document, &shown, "g_a", "c", false).is_ok());
}

#[test]
fn af_gsn_009_two_references_to_one_module_share_its_identifier() {
    let document = case(
        &[
            element("Claim", "g", "", ""),
            element("Claim", "g2", "", ""),
            element("AssertedInference", "i", r#" source="g2" target="g""#, ""),
            reference("r1", "b"),
            reference("r2", "b"),
            element("AssertedEvidence", "e", r#" source="r1" target="g""#, ""),
            element("AssertedEvidence", "e2", r#" source="r2" target="g2""#, ""),
        ]
        .concat(),
    );
    assert!(rules(&document).is_empty(), "{:?}", rules(&document));
}

#[test]
fn af_gsn_009_a_references_identifier_neither_blocks_its_repair_nor_is_taken() {
    // Two goals share `B`, the identifier of module `b` that a reference to
    // it carries (W69); AF-GSN-009 does not count the reference, so its
    // repair renumbers the two goals.
    let named = |id: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:Claim" xmi:id="{id}"><name content="{id}"/><taggedValue xmi:id="tv_{id}"><key><value content="assuranceForge.gsn.identifier"/></key><content><value content="B"/></content></taggedValue></argumentElement>"#
        )
    };
    let document = case(
        &[
            named("g"),
            named("g2"),
            element("AssertedInference", "i", r#" source="g2" target="g""#, ""),
            reference("r", "b"),
            element("AssertedEvidence", "e", r#" source="r" target="g2""#, ""),
        ]
        .concat(),
    );
    let shown = view(&document, "en");
    assert_eq!(node(&shown, "r").identifier, "B");
    assert_eq!(node(&shown, "g").identifier, "B");
    let shared: Vec<Vec<String>> = rules(&document)
        .into_iter()
        .filter(|(rule, _)| *rule == Rule::DuplicateIdentifier)
        .map(|(_, nodes)| nodes)
        .collect();
    assert_eq!(shared, [vec!["g".to_owned(), "g2".to_owned()]]);
    let given = af_gsn::commands::renumbering(&document, &shown, &shared[0])
        .expect("the nodes AF-GSN-009 names are renumbered");
    assert_eq!(given.len(), 1);
    assert_eq!(given[0].0, "g2");
    // Nor is `B` taken by the reference alone: a goal may be given it.
    let mut document = case(
        &[
            element("Claim", "g", "", ""),
            reference("r", "b"),
            element("AssertedEvidence", "e", r#" source="r" target="g""#, ""),
        ]
        .concat(),
    );
    let shown = view(&document, "en");
    match set_text(&mut document, &shown, "g", TextField::Identifier, "B", "en") {
        Ok(TextSet::Changed(_)) => {}
        other => panic!("{other:?}"),
    }
    assert_eq!(node(&view(&document, "en"), "g").identifier, "B");
}

// ===== Writing (W68, W69) =====

fn written<'d>(document: &'d Document, id: &str) -> sacm::model::SacmElement<'d> {
    document
        .get(id)
        .unwrap_or_else(|| panic!("{id} is written"))
}

/// The relationship of `kind` that holds `source` as its only source.
fn joined_by(document: &Document, source: &str) -> (SacmKind, String) {
    let found: Vec<_> = document
        .elements()
        .filter(|element| element.sources().iter().any(|each| each.as_str() == source))
        .map(|element| {
            (
                element.kind(),
                element
                    .target()
                    .map(|t| t.as_str().to_owned())
                    .unwrap_or_default(),
            )
        })
        .collect();
    assert_eq!(found.len(), 1, "{source}: {found:?}");
    found[0].clone()
}

#[test]
fn w68_a_module_reference_in_support_of_a_goal() {
    let mut document = case(&element(
        "Claim",
        "g",
        r#" assertionDeclaration="needsSupport""#,
        "",
    ));
    let before = view(&document, "en");
    let added = add_module_reference(&mut document, &before, "g", "b", false).expect("added");
    let id = added.element.as_str();
    let reference = written(&document, id);
    assert_eq!(reference.kind(), SacmKind::ArtifactReference);
    assert_eq!(
        reference
            .references(ReferenceEnd::ReferencedArtifactElement)
            .iter()
            .map(|id| id.as_str())
            .collect::<Vec<_>>(),
        vec!["b"]
    );
    assert!(!reference.is_citation());
    // No identifier of its own (Table 1:4-1: its module's), no text.
    assert!(
        !reference
            .children()
            .any(|child| child.kind() == SacmKind::TaggedValue)
    );
    assert_eq!(
        joined_by(&document, id),
        (SacmKind::AssertedEvidence, "g".to_owned())
    );
    // W11: support develops the undeveloped goal.
    assert_eq!(
        written(&document, "g").assertion_declaration(),
        Some(AssertionDeclaration::Asserted)
    );
    let after = view(&document, "en");
    let drawn = node(&after, id);
    assert_eq!(drawn.kind, NodeKind::ModuleReference);
    assert_eq!(drawn.identifier, "B");
    assert!(has_edge(&after, "g", id, EdgeKind::SupportedBy));
    assert!(rules(&document).is_empty(), "{:?}", rules(&document));
    reads_back(&document);
}

#[test]
fn w68_a_module_reference_as_context_of_a_goal_and_of_a_strategy() {
    let mut document = case(
        &[
            element("Claim", "g", "", ""),
            element("ArgumentReasoning", "s", "", ""),
            element("Claim", "g2", "", ""),
            element(
                "AssertedInference",
                "i",
                r#" source="g2" target="g" reasoning="s""#,
                "",
            ),
        ]
        .concat(),
    );
    for parent in ["g", "s"] {
        let now = view(&document, "en");
        let added = add_module_reference(&mut document, &now, parent, "c", true).expect("added");
        assert_eq!(
            joined_by(&document, &added.element),
            (SacmKind::AssertedContext, parent.to_owned())
        );
        let after = view(&document, "en");
        assert_eq!(node(&after, &added.element).kind, NodeKind::ModuleReference);
        assert!(has_edge(
            &after,
            parent,
            &added.element,
            EdgeKind::InContextOf
        ));
    }
    assert!(rules(&document).is_empty(), "{:?}", rules(&document));
    reads_back(&document);
}

/// `parent`, `module` and `as_context` refused with `refusal`, the document
/// as it was to the byte.
fn refused(document: &Document, parent: &str, module: &str, as_context: bool, refusal: Refusal) {
    let mut changed = document.clone();
    let now = view(&changed, "en");
    let before = bytes(&changed);
    match add_module_reference(&mut changed, &now, parent, module, as_context) {
        Err(AddError::Refused(got)) => assert_eq!(got, refusal, "{parent} {module} {as_context}"),
        other => panic!("{parent} {module} {as_context}: {other:?}"),
    }
    assert_eq!(bytes(&changed), before, "unchanged");
}

#[test]
fn w68_w69_where_a_module_reference_is_refused() {
    let document = case(&[
        element("Claim", "g", "", ""),
        element("ArgumentReasoning", "s", "", ""),
        element("Claim", "g2", "", ""),
        element("ArtifactReference", "sn", "", ""),
        reference("r", "b"),
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="away" isCitation="true" citedElement="bg" assertionDeclaration="asCited"><name content=""/></argumentElement>"#.to_owned(),
        element(
            "AssertedInference",
            "i",
            r#" source="g2 away" target="g" reasoning="s""#,
            "",
        ),
        element("AssertedEvidence", "e", r#" source="sn r" target="g2""#, ""),
    ]
    .concat());
    // Table 1:4-2: a strategy takes a module reference as context only.
    refused(&document, "s", "b", false, Refusal::NotUnderStrategy);
    refused(&document, "sn", "b", false, Refusal::Leaf);
    refused(&document, "sn", "b", true, Refusal::Leaf);
    refused(&document, "away", "b", true, Refusal::UnderAway);
    refused(&document, "r", "c", false, Refusal::UnderReference);
    refused(&document, "r", "c", true, Refusal::UnderReference);
    refused(&document, "nothing", "b", false, Refusal::NotANode);
    // §1:4.3.7: its own module's argument would support itself.
    refused(&document, "g", "a", false, Refusal::ReferenceNotElsewhere);
    // Not an argument package: a goal, a binding (a contract reference is
    // not added: contract modules are not built), nothing.
    refused(&document, "g", "bg", false, Refusal::NotAModule);
    refused(&document, "g", "k", false, Refusal::NotAModule);
    refused(&document, "g", "none", true, Refusal::NotAModule);
}

#[test]
fn w68_a_module_that_holds_the_parents_is_not_named() {
    let document = case(&[
        r#"<argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="inner"><name content="Inner"/>"#,
        &element("Claim", "g", "", ""),
        "</argumentElement>",
    ]
    .concat());
    refused(&document, "g", "a", false, Refusal::ReferenceNotElsewhere);
    refused(
        &document,
        "g",
        "inner",
        true,
        Refusal::ReferenceNotElsewhere,
    );
    let mut document = document;
    let now = view(&document, "en");
    add_module_reference(&mut document, &now, "g", "b", false).expect("another module");
    reads_back(&document);
}

#[test]
fn w68_the_add_menu_says_where_a_module_reference_goes() {
    let document = case(
        &[
            element("Claim", "g", "", ""),
            element("ArgumentReasoning", "s", "", ""),
            element("Claim", "g2", "", ""),
            element("ArtifactReference", "sn", "", ""),
            element(
                "AssertedInference",
                "i",
                r#" source="g2" target="g" reasoning="s""#,
                "",
            ),
            element("AssertedEvidence", "e", r#" source="sn" target="g2""#, ""),
        ]
        .concat(),
    );
    let view = view(&document, "en");
    let goal = reference_choice(&document, &view, "g");
    assert_eq!((goal.refusal, goal.context_refusal), (None, None));
    let strategy = reference_choice(&document, &view, "s");
    assert_eq!(
        (strategy.refusal, strategy.context_refusal),
        (Some(Refusal::NotUnderStrategy), None)
    );
    let leaf = reference_choice(&document, &view, "sn");
    assert_eq!(
        (leaf.refusal, leaf.context_refusal),
        (Some(Refusal::Leaf), Some(Refusal::Leaf))
    );
    // The add menu's away choices carry it, and say which modules it may
    // name: every other argument package.
    let choices = away_choices(&document, &view, "g");
    assert_eq!(choices.reference, goal);
    let referable: Vec<(&str, bool)> = choices
        .modules
        .iter()
        .map(|module| (module.package.as_str(), module.reference.refusal.is_none()))
        .collect();
    assert_eq!(referable, vec![("b", true), ("c", true)]);

    // One module alone: nothing to name.
    let alone = read(
        br#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="a"><name content="A"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g"><name content="g"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#,
    );
    let one = af_gsn::view::view(&alone, "en");
    let choice = reference_choice(&alone, &one, "g");
    assert_eq!(
        (choice.refusal, choice.context_refusal),
        (
            Some(Refusal::ReferenceNotElsewhere),
            Some(Refusal::ReferenceNotElsewhere)
        )
    );
}

#[test]
fn w69_a_references_identifier_is_its_modules_and_its_description_its_own() {
    let mut document = sample("modular-references.sacm.xmi");
    let now = view(&document, "en");
    let before = bytes(&document);
    match set_text(
        &mut document,
        &now,
        "ref_braking",
        TextField::Identifier,
        "M9",
        "en",
    ) {
        Err(AddError::Refused(refusal)) => assert_eq!(refusal, Refusal::ReferenceIdentifier),
        other => panic!("{other:?}"),
    }
    assert_eq!(bytes(&document), before);
    match set_text(
        &mut document,
        &now,
        "ref_steering",
        TextField::Statement,
        "Argument that the steering is safe.",
        "en",
    ) {
        Ok(TextSet::Changed(_)) => {}
        other => panic!("{other:?}"),
    }
    let after = view(&document, "en");
    assert_eq!(
        node(&after, "ref_steering").statement.as_deref(),
        Some("Argument that the steering is safe.")
    );
    reads_back(&document);
}

#[test]
fn w69_nothing_goes_under_a_reference_and_it_is_not_challenged() {
    let document = sample("modular-references.sacm.xmi");
    let now = view(&document, "en");
    for (id, kind) in [
        ("ref_braking", ElementKind::Goal),
        ("ref_contract", ElementKind::Context),
    ] {
        let choices = af_gsn::commands::choices(&document, &now, Target::Node(id));
        assert!(
            choices
                .iter()
                .all(|choice| choice.refusal == Some(Refusal::UnderReference)),
            "{id}: {choices:?}"
        );
        let mut changed = document.clone();
        match challenge(
            &mut changed,
            &now,
            Challenged::Node(id),
            ElementKind::Solution,
        ) {
            Err(AddError::Refused(refusal)) => assert_eq!(refusal, Refusal::UnderReference),
            other => panic!("{id}: {other:?}"),
        }
        let mut moved = document.clone();
        match move_node(&mut moved, &now, "ref_braking_context", Target::Node(id)) {
            Err(AddError::Refused(refusal)) => assert_eq!(refusal, Refusal::UnderReference),
            other => panic!("{id} {kind:?}: {other:?}"),
        }
    }
}

#[test]
fn w68_a_module_reference_moves_and_is_connected_keeping_its_evidence() {
    let mut document = sample("modular-references.sacm.xmi");
    // Moved from G1 to G2, in support: still evidence.
    let now = view(&document, "en");
    move_node(&mut document, &now, "ref_braking", Target::Node("G2")).expect("moved");
    let after = view(&document, "en");
    assert!(has_edge(&after, "G2", "ref_braking", EdgeKind::SupportedBy));
    assert!(!has_edge(
        &after,
        "G1",
        "ref_braking",
        EdgeKind::SupportedBy
    ));
    assert_eq!(
        joined_by(&document, "ref_braking"),
        (SacmKind::AssertedEvidence, "G2".to_owned())
    );
    // A second parent: evidence too (W49).
    let now = view(&document, "en");
    connect_node(&mut document, &now, "ref_braking", "G1").expect("connected");
    let after = view(&document, "en");
    assert!(has_edge(&after, "G1", "ref_braking", EdgeKind::SupportedBy));
    let evidence = document
        .elements()
        .filter(|element| {
            element.kind() == SacmKind::AssertedEvidence
                && element
                    .sources()
                    .iter()
                    .any(|source| source.as_str() == "ref_braking")
        })
        .count();
    assert_eq!(evidence, 2);
    // A module reference as context moves under a strategy as context.
    let now = view(&document, "en");
    move_node(&mut document, &now, "ref_steering", Target::Node("S1")).expect("moved");
    let after = view(&document, "en");
    assert!(has_edge(
        &after,
        "S1",
        "ref_steering",
        EdgeKind::InContextOf
    ));
    assert_eq!(node(&after, "ref_steering").kind, NodeKind::ModuleReference);
    assert!(rules(&document).is_empty(), "{:?}", rules(&document));
    reads_back(&document);
}

#[test]
fn w68_a_contract_reference_as_context_is_not_moved() {
    // AF-GSN-018's line is not carried to a new parent, as connecting a
    // contract reference as context is refused.
    let mut document = case(
        &[
            element("Claim", "g", "", ""),
            element("Claim", "g2", "", ""),
            element("AssertedInference", "i", r#" source="g2" target="g""#, ""),
            reference("rk", "k"),
            element("AssertedContext", "ctx", r#" source="rk" target="g""#, ""),
        ]
        .concat(),
    );
    let now = view(&document, "en");
    assert_eq!(node(&now, "rk").kind, NodeKind::ContractReference);
    let before = bytes(&document);
    match move_node(&mut document, &now, "rk", Target::Node("g2")) {
        Err(AddError::Refused(refusal)) => assert_eq!(refusal, Refusal::JoinNotMoved),
        other => panic!("{other:?}"),
    }
    assert_eq!(bytes(&document), before);
}

#[test]
fn w59_a_module_a_reference_names_is_not_removed() {
    let document = case(
        &[
            element("Claim", "g", "", ""),
            reference("r", "c"),
            element("AssertedEvidence", "e", r#" source="r" target="g""#, ""),
        ]
        .concat(),
    );
    // `c` is empty, and named by `r`.
    assert_eq!(
        module_removal(&document, "c"),
        Err(Refusal::ModuleReferredTo)
    );
}

#[test]
fn issue_1771_a_circle_through_a_module_reference_is_refused() {
    // `top` of `a` is supported by `ref_b`, a reference to `b`, which stands
    // for `bg`, its top goal (V16). An away goal citing `top` under `bg`
    // would close a circle, which AF-GSN-025 reports.
    let body = [
        element("Claim", "top", "", ""),
        element("Claim", "spare", "", ""),
        reference("ref_b", "b"),
        element(
            "AssertedEvidence",
            "e",
            r#" source="ref_b" target="top""#,
            "",
        ),
    ]
    .concat();
    let original = case(&body);
    let shown = view(&original, "en");
    let away = |document: &mut Document, cites: &str| {
        add_away(document, &shown, "bg", ElementKind::Goal, cites, false).map(|_| ())
    };
    let mut document = original.clone();
    match away(&mut document, "top") {
        Err(AddError::Refused(refusal)) => assert_eq!(refusal, Refusal::UnderItself),
        other => panic!("{other:?}"),
    }
    assert_eq!(document, original);
    // One citing `spare`, which rests on nothing, is no circle.
    away(&mut document, "spare").expect("added");
    let circle = |document: &Document| {
        rules(document)
            .iter()
            .any(|(rule, _)| *rule == Rule::CycleAcrossModules)
    };
    assert!(!circle(&document));
    // From the other side: `spare`, on which `bg` now rests, given a
    // reference to `b`; and `ref_b` moved under it.
    let shown = view(&document, "en");
    let before = document.clone();
    match add_module_reference(&mut document, &shown, "spare", "b", false) {
        Err(AddError::Refused(refusal)) => assert_eq!(refusal, Refusal::UnderItself),
        other => panic!("{other:?}"),
    }
    match move_node(&mut document, &shown, "ref_b", Target::Node("spare")) {
        Err(AddError::Refused(refusal)) => assert_eq!(refusal, Refusal::UnderItself),
        other => panic!("{other:?}"),
    }
    assert_eq!(document, before);
}
