//! Contract modules read and drawn (K1 of `docs/roadmap/modular-contracts.md`,
//! CA1 and CA5 to CA7): an `ArgumentPackageBinding` is a contract module, a
//! diagram of its own (R30 of `docs/standards/sacm-gsn-mapping.md`,
//! replacing R15 for bindings); its citations are away elements, lines from
//! them allowed (R31); a contract reference opens it (R28, AF-VIEW-022
//! narrowed); and what it may not hold is checked (AF-GSN-021 to 024).

use af_gsn::view::{self, Code, EdgeKind, NodeKind, View, of_package, view};
use af_gsn::wellformed::{self, Rule};
use sacm::model::Document;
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

/// Read strictly with no diagnostic, and validated with libSACM's
/// SACM-PKG-001 among what it reports: a binding that holds what is neither
/// a citation nor a relationship (D-IFACE-CITE), which CA5 draws as it is.
fn read_with_pkg_001(bytes: &[u8]) -> Document {
    let document = read(bytes);
    let validation = sacm::validation::validate(&document);
    let codes: Vec<String> = validation
        .iter()
        .map(|diagnostic| diagnostic.code().to_string())
        .collect();
    assert!(codes.iter().any(|code| code == "SACM-PKG-001"), "{codes:?}");
    document
}

fn sample(name: &str) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    read(&bytes)
}

fn bytes(document: &Document) -> String {
    xmi::write(document, &WriteOptions::default()).expect("written")
}

fn node<'v>(view: &'v View, id: &str) -> &'v view::Node {
    view.nodes
        .iter()
        .find(|node| node.id == id)
        .unwrap_or_else(|| panic!("{id} is drawn"))
}

fn ids(view: &View) -> Vec<&str> {
    view.nodes.iter().map(|node| node.id.as_str()).collect()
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

fn element(kind: &str, id: &str, attributes: &str, body: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"{attributes}><name content="{id}"/>{body}</argumentElement>"#
    )
}

/// Two modules, `a` with a goal `ga` its interface `ia` publishes, and `b`
/// with a goal `gb` its interface `ib` publishes; a contract module `k`
/// between the interfaces holding `away_a` (citing `ga` through `ia`),
/// `away_b` (citing `gb` through `ib`), `away_b` supporting `away_a`, and
/// `body`. `ga_attributes` and `module_a` go on `ga` and into `a`.
fn contract_case(ga_attributes: &str, module_a: &str, body: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="a"><name content="A"/>
    {ga}
    {module_a}
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="ia" implements="a"><name content="IA"/>
      <argumentElement xmi:type="sacm:Claim" xmi:id="ia_ga" isCitation="true" citedElement="ga" assertionDeclaration="asCited"><name content=""/></argumentElement>
    </argumentElement>
  </argumentPackage>
  <argumentPackage xmi:id="b"><name content="B"/>
    {gb}
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="ib" implements="b"><name content="IB"/>
      <argumentElement xmi:type="sacm:Claim" xmi:id="ib_gb" isCitation="true" citedElement="gb" assertionDeclaration="asCited"><name content=""/></argumentElement>
    </argumentElement>
  </argumentPackage>
  <argumentPackage xmi:type="sacm:ArgumentPackageBinding" xmi:id="k" participantPackage="ia ib"><name content="K"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="away_a" isCitation="true" citedElement="ia_ga" assertionDeclaration="asCited"><name content=""/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="away_b" isCitation="true" citedElement="ib_gb" assertionDeclaration="asCited"><name content=""/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="inf_k" source="away_b" target="away_a"><name content=""/></argumentElement>
    {body}
  </argumentPackage>
</sacm:AssuranceCasePackage>"#,
        ga = element("Claim", "ga", ga_attributes, ""),
        gb = element("Claim", "gb", "", ""),
    )
}

// ===== Reading (R30, R31) =====

#[test]
fn r30_the_fixture_reads_strictly_and_writes_back_unchanged() {
    let document = sample("contract.sacm.xmi");
    let written = bytes(&document);
    let again = strict(written.as_bytes());
    assert!(again.diagnostics().is_empty(), "{:?}", again.diagnostics());
    assert_eq!(again.document(), &document);
    assert_eq!(bytes(again.document()), written);
    // Valid SACM 2.3: the binding holds citations and relationships only,
    // between interfaces (§11.5, D-IFACE-CITE).
    let validation = sacm::validation::validate(&document);
    assert!(validation.is_empty(), "{validation:?}");
    // Well formed GSN: Table 1:4-2 allows each line, in a contract module
    // too, and every away element cites through a participant's interface.
    assert!(rules(&document).is_empty(), "{:?}", rules(&document));
}

#[test]
fn r30_a_binding_is_a_contract_module_of_away_elements() {
    let document = sample("contract.sacm.xmi");
    let whole = view(&document, "en");
    // In the whole case its elements are nodes like any package's.
    for (id, kind, cites, module) in [
        ("away_required", NodeKind::Goal, "G2", "VehicleInterface"),
        (
            "away_assumption",
            NodeKind::Assumption,
            "VA1",
            "VehicleInterface",
        ),
        ("away_provided", NodeKind::Goal, "BG1", "BrakingInterface"),
        ("away_context", NodeKind::Context, "BC1", "BrakingInterface"),
    ] {
        let drawn = node(&whole, id);
        assert_eq!(drawn.kind, kind, "{id}");
        let away = drawn.away.as_ref().expect("an away element");
        assert_eq!(away.cites, cites, "{id}");
        // MX5: the module named is the participant's interface (MX9).
        assert_eq!(away.module_name, module, "{id}");
        assert_eq!(drawn.contract.as_deref(), Some("contract_braking"), "{id}");
        assert!(
            codes(&whole, id).is_empty(),
            "{id}: {:?}",
            codes(&whole, id)
        );
    }
    // Its relationships are SupportedBy and InContextOf, lines from away
    // elements included (Table 1:4-2, "in a Contract module").
    assert!(has_edge(
        &whole,
        "away_required",
        "away_provided",
        EdgeKind::SupportedBy
    ));
    assert!(has_edge(
        &whole,
        "away_required",
        "away_assumption",
        EdgeKind::InContextOf
    ));
    assert!(has_edge(
        &whole,
        "away_provided",
        "away_context",
        EdgeKind::InContextOf
    ));
    // The interfaces are still kept out as nodes (R15), the binding is a
    // container and is not unplaced, and the interfaces' citations are drawn
    // as the public decorator on what they publish (R26), so nothing is
    // unplaced (#1327).
    assert!(whole.unplaced.is_empty(), "{:?}", whole.unplaced);
    for id in ["G2", "VA1", "BG1", "BC1"] {
        assert!(node(&whole, id).public, "{id}");
    }
    // A node of a module is no contract module's.
    assert_eq!(node(&whole, "G2").contract, None);
    assert_eq!(
        view::argument_package_of(&document, "away_required").as_deref(),
        Some("contract_braking")
    );
    assert_eq!(
        view::contract_module_of(&document, "away_required").as_deref(),
        Some("contract_braking")
    );
    assert_eq!(view::contract_module_of(&document, "G2"), None);
    assert_eq!(
        view::module_identifier(&document, "contract_braking").as_deref(),
        Some("BrakingContract")
    );
}

#[test]
fn r30_the_contract_module_is_a_diagram_of_its_own() {
    let document = sample("contract.sacm.xmi");
    let whole = view(&document, "en");
    let contract = of_package(&document, &whole, "contract_braking").expect("a diagram");
    assert_eq!(
        ids(&contract),
        [
            "away_required",
            "away_assumption",
            "away_provided",
            "away_context"
        ]
    );
    assert!(contract.nodes.iter().all(|node| node.elsewhere.is_none()));
    assert_eq!(contract.edges.len(), 3);
    assert!(contract.unplaced.is_empty());
    // The vehicle module's diagram holds none of it.
    let vehicle = of_package(&document, &whole, "pkg_vehicle").expect("a diagram");
    assert!(vehicle.nodes.iter().all(|node| node.contract.is_none()));
    // An interface, or a binding R15 keeps out, has no diagram.
    assert!(of_package(&document, &whole, "api_vehicle").is_none());
}

#[test]
fn r28_a_contract_reference_opens_its_contract_module() {
    let document = sample("contract.sacm.xmi");
    let whole = view(&document, "en");
    let reference = node(&whole, "ref_contract");
    assert_eq!(reference.kind, NodeKind::ContractReference);
    assert_eq!(reference.identifier, "BrakingContract");
    let named = reference.reference.as_ref().expect("names");
    assert_eq!(named.names, "contract_braking");
    assert!(named.opens);
    // AF-VIEW-022 narrowed: no code for a contract module that is drawn.
    assert!(codes(&whole, "ref_contract").is_empty());
}

#[test]
fn af_view_022_stays_for_a_binding_r15_keeps_out() {
    // A binding inside an assurance case package's binding: R15 keeps what
    // it holds out of the view, so its contract reference does not open.
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="a"><name content="A"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g"><name content="g"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="ref" referencedArtifactElement="hidden"><name content=""/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="ev" source="ref" target="g"><name content=""/></argumentElement>
  </argumentPackage>
  <assuranceCasePackage xmi:id="other"><name content="Other"/></assuranceCasePackage>
  <assuranceCasePackage xmi:type="sacm:AssuranceCasePackageBinding" xmi:id="acb" participantPackage="case other"><name content="ACB"/>
    <argumentPackage xmi:type="sacm:ArgumentPackageBinding" xmi:id="hidden" participantPackage="a a"><name content="Hidden"/>
      <argumentElement xmi:type="sacm:Claim" xmi:id="inside" isCitation="true" citedElement="g" assertionDeclaration="asCited"><name content=""/></argumentElement>
    </argumentPackage>
  </assuranceCasePackage>
</sacm:AssuranceCasePackage>"#;
    let output = xmi::read(text.as_bytes(), &ReadOptions::default())
        .unwrap_or_else(|error| panic!("setup: {error:?}"));
    let document = output.document();
    let whole = view(document, "en");
    let reference = node(&whole, "ref");
    assert_eq!(reference.kind, NodeKind::ContractReference);
    assert!(!reference.reference.as_ref().expect("names").opens);
    assert_eq!(codes(&whole, "ref"), [Code::ContractNotDrawn]);
    assert!(!ids(&whole).contains(&"inside"));
    assert!(of_package(document, &whole, "hidden").is_none());
    // The binding kept out is itself unplaced, as before R30.
    assert!(
        whole
            .unplaced
            .iter()
            .any(|unplaced| unplaced.id == "hidden" && unplaced.code == Code::KindNotDrawn)
    );
}

#[test]
fn r31_an_away_goal_in_a_contract_module_does_not_repeat_the_contract_mark() {
    // ga is to be supported by contract (R29); the contract's top away goal
    // cites it, and is drawn without the decorator (Table 1:4-1, "cannot be
    // used within a contract module"; Figure 2:9-1).
    let mark = r#"<taggedValue xmi:id="tv"><key><value content="assuranceForge.gsn.supportedByContract"/></key><content><value content="true"/></content></taggedValue>"#;
    let text = contract_case(r#" assertionDeclaration="needsSupport""#, "", "").replace(
        r#"<name content="ga"/>"#,
        &format!(r#"<name content="ga"/>{mark}"#),
    );
    let document = read(text.as_bytes());
    let whole = view(&document, "en");
    assert!(node(&whole, "ga").supported_by_contract);
    let top = node(&whole, "away_a");
    assert!(top.away.is_some());
    assert!(!top.supported_by_contract && !top.undeveloped);
    // Outside a contract module an away goal shows it, as M9 decided.
    let outside = contract_case(
        r#" assertionDeclaration="needsSupport""#,
        &element(
            "Claim",
            "away_in_a",
            r#" isCitation="true" citedElement="ib_gb" assertionDeclaration="asCited""#,
            "",
        ),
        "",
    )
    .replace(
        r#"<name content="gb"/>"#,
        &format!(r#"<name content="gb"/>{mark}"#),
    )
    .replace(
        r#"xmi:id="gb""#,
        r#"xmi:id="gb" assertionDeclaration="needsSupport""#,
    );
    let document = read(outside.as_bytes());
    let whole = view(&document, "en");
    assert!(node(&whole, "away_in_a").supported_by_contract);
    assert!(!node(&whole, "away_b").supported_by_contract);
    // And nothing is reported: the contract's away goal shows no mark.
    assert!(
        !rules(&document)
            .iter()
            .any(|(rule, _)| *rule == Rule::ContractMarkInContract),
        "{:?}",
        rules(&document)
    );
}

#[test]
fn r30_elements_of_its_own_are_drawn_by_the_ordinary_rules() {
    // CA4, CA5: SACM 2.3 cannot hold them (libSACM's SACM-PKG-001), and a
    // file that has them is drawn as it is: a Goal, a Strategy, a
    // Justification, a Solution.
    let body = [
        element("Claim", "own_goal", "", ""),
        element(
            "Claim",
            "own_justification",
            r#" assertionDeclaration="axiomatic""#,
            "",
        ),
        element("ArgumentReasoning", "own_strategy", "", ""),
        element("ArtifactReference", "own_solution", "", ""),
        element(
            "AssertedInference",
            "inf_own",
            r#" source="own_goal" target="away_b" reasoning="own_strategy""#,
            "",
        ),
        element(
            "AssertedEvidence",
            "ev_own",
            r#" source="own_solution" target="own_goal""#,
            "",
        ),
        element(
            "AssertedContext",
            "ctx_own",
            r#" source="own_justification" target="own_strategy""#,
            "",
        ),
    ]
    .concat();
    let document = read_with_pkg_001(contract_case("", "", &body).as_bytes());
    let whole = view(&document, "en");
    for (id, kind) in [
        ("own_goal", NodeKind::Goal),
        ("own_justification", NodeKind::Justification),
        ("own_strategy", NodeKind::Strategy),
        ("own_solution", NodeKind::Solution),
    ] {
        assert_eq!(node(&whole, id).kind, kind, "{id}");
        assert_eq!(node(&whole, id).contract.as_deref(), Some("k"), "{id}");
        assert!(codes(&whole, id).is_empty(), "{id}");
    }
    let contract = of_package(&document, &whole, "k").expect("a diagram");
    assert_eq!(contract.nodes.len(), 6);
}

#[test]
fn r30_a_binding_in_a_package_is_its_own_module() {
    let document = sample("contract-checks.sacm.xmi");
    let whole = view(&document, "en");
    // The system module holds the contract; its diagram does not hold the
    // contract's nodes as its own.
    let system = of_package(&document, &whole, "pkg_system").expect("a diagram");
    assert!(system.nodes.is_empty(), "{:?}", ids(&system));
    let contract = of_package(&document, &whole, "contract_checks").expect("a diagram");
    assert!(ids(&contract).contains(&"away_required"));
    assert_eq!(
        view::argument_package_of(&document, "away_required").as_deref(),
        Some("contract_checks")
    );
}

// ===== The checks (AF-GSN-014, 021 to 024) =====

#[test]
fn af_gsn_014_a_line_from_an_away_goal_in_a_contract_module_is_no_problem() {
    let document = read(contract_case("", "", "").as_bytes());
    assert!(rules(&document).is_empty(), "{:?}", rules(&document));
    // The same line in a module is (§1:4.3.2, MX8).
    let in_module = contract_case(
        "",
        &[
            element(
                "Claim",
                "away_in_a",
                r#" isCitation="true" citedElement="ib_gb" assertionDeclaration="asCited""#,
                "",
            ),
            element("Claim", "under", "", ""),
            element(
                "AssertedInference",
                "inf_a",
                r#" source="under" target="away_in_a""#,
                "",
            ),
        ]
        .concat(),
        "",
    );
    let document = read(in_module.as_bytes());
    assert!(
        rules(&document)
            .iter()
            .any(|(rule, nodes)| *rule == Rule::AwayDeveloped && nodes[0] == "away_in_a"),
        "{:?}",
        rules(&document)
    );
}

#[test]
fn af_gsn_021_a_module_or_contract_reference_in_a_contract_module() {
    let body = [
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="ref_module" referencedArtifactElement="b"><name content=""/></argumentElement>"#.to_owned(),
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="ref_contract" referencedArtifactElement="k"><name content=""/></argumentElement>"#.to_owned(),
        element(
            "AssertedEvidence",
            "ev_refs",
            r#" source="ref_module ref_contract" target="away_b""#,
            "",
        ),
    ]
    .concat();
    let document = read_with_pkg_001(contract_case("", "", &body).as_bytes());
    let whole = view(&document, "en");
    let found = wellformed::check(&document, &whole);
    let of = |id: &str| {
        found
            .iter()
            .filter(|finding| finding.rule == Rule::ReferenceInContract && finding.nodes == [id])
            .collect::<Vec<_>>()
    };
    let module = of("ref_module");
    let contract = of("ref_contract");
    assert_eq!((module.len(), contract.len()), (1, 1), "{found:?}");
    assert_eq!(module[0].requirement(&whole), "GSN3-MOD-008");
    assert_eq!(contract[0].requirement(&whole), "GSN3-MOD-009");
    assert!(Rule::ReferenceInContract.is_error());
}

#[test]
fn af_gsn_022_a_goal_of_its_own_marked_to_be_supported_by_contract() {
    let mark = r#"<taggedValue xmi:id="tv_own"><key><value content="assuranceForge.gsn.supportedByContract"/></key><content><value content="true"/></content></taggedValue>"#;
    let body = [
        element(
            "Claim",
            "marked",
            r#" assertionDeclaration="needsSupport""#,
            mark,
        ),
        element(
            "AssertedInference",
            "inf_marked",
            r#" source="marked" target="away_b""#,
            "",
        ),
    ]
    .concat();
    let document = read_with_pkg_001(contract_case("", "", &body).as_bytes());
    let whole = view(&document, "en");
    assert!(node(&whole, "marked").supported_by_contract);
    let found: Vec<_> = wellformed::check(&document, &whole)
        .into_iter()
        .filter(|finding| finding.rule == Rule::ContractMarkInContract)
        .collect();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].nodes, ["marked"]);
    assert_eq!(found[0].requirement(&whole), "GSN3-MOD-013");
    assert!(Rule::ContractMarkInContract.is_error());
}

#[test]
fn af_gsn_023_and_024_the_checks_fixture() {
    let document = sample("contract-checks.sacm.xmi");
    let whole = view(&document, "en");
    let found = wellformed::check(&document, &whole);
    let reported: Vec<(Rule, Vec<String>, &str)> = found
        .iter()
        .map(|finding| {
            (
                finding.rule,
                finding.nodes.clone(),
                finding.requirement(&whole),
            )
        })
        .collect();
    let expected: Vec<(Rule, Vec<String>, &str)> = vec![
        // Through a participant interface, and the system interface
        // publishes it (§1:4.7.3: "cannot publish public elements").
        (
            Rule::PublicInContract,
            vec!["away_provided".to_owned()],
            "GSN3-MOD-012",
        ),
    ];
    for item in &expected {
        assert!(reported.contains(item), "{item:?} in {reported:?}");
    }
    // The steering module takes no part; the braking evidence is not
    // published: AF-GSN-024, by kind, in place of AF-GSN-016.
    let outside: Vec<(&str, &str)> = found
        .iter()
        .filter(|finding| finding.rule == Rule::AwayOutsideContract)
        .map(|finding| (finding.nodes[0].as_str(), finding.requirement(&whole)))
        .collect();
    assert_eq!(
        outside,
        [
            ("away_steering", "GSN3-MOD-003"),
            ("away_unpublished", "GSN3-MOD-004")
        ]
    );
    assert!(
        !found
            .iter()
            .any(|finding| finding.rule == Rule::AwayNotPublished),
        "{reported:?}"
    );
    // The goal it cites directly is published by a participant: nothing.
    assert!(
        !found
            .iter()
            .any(|finding| finding.nodes.iter().any(|id| id == "away_required")),
        "{reported:?}"
    );
    assert_eq!(
        Rule::AwayOutsideContract.severity(),
        wellformed::Severity::Warning
    );
    assert!(Rule::PublicInContract.is_error());
}

#[test]
fn af_gsn_024_a_participant_package_without_an_interface_lends_what_it_holds() {
    // SACM's OCL asks for interfaces; a package named as a participant
    // takes part with what AF-GSN-016 lets be cited of it.
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="a"><name content="A"/><argumentElement xmi:type="sacm:Claim" xmi:id="ga"><name content="ga"/></argumentElement></argumentPackage>
  <argumentPackage xmi:id="b"><name content="B"/><argumentElement xmi:type="sacm:Claim" xmi:id="gb"><name content="gb"/></argumentElement></argumentPackage>
  <argumentPackage xmi:id="c"><name content="C"/><argumentElement xmi:type="sacm:Claim" xmi:id="gc"><name content="gc"/></argumentElement></argumentPackage>
  <argumentPackage xmi:type="sacm:ArgumentPackageBinding" xmi:id="k" participantPackage="a b"><name content="K"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="away_a" isCitation="true" citedElement="ga" assertionDeclaration="asCited"><name content=""/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="away_b" isCitation="true" citedElement="gb" assertionDeclaration="asCited"><name content=""/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="away_c" isCitation="true" citedElement="gc" assertionDeclaration="asCited"><name content=""/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="inf_k" source="away_b away_c" target="away_a"><name content=""/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let document = read(text.as_bytes());
    let outside: Vec<Vec<String>> = rules(&document)
        .into_iter()
        .filter(|(rule, _)| *rule == Rule::AwayOutsideContract)
        .map(|(_, nodes)| nodes)
        .collect();
    assert_eq!(outside, [vec!["away_c".to_owned()]]);
}

#[test]
fn af_gsn_024_a_participant_package_lends_what_its_own_interface_publishes() {
    // C4: `a` holds `inner`; `a`'s interface promotes `g1`, and `inner`'s
    // alone publishes `g2`. Named as a participant by its package, `a` lends
    // `g1` and not `g2` (CA6, §1:4.7.3). With no interface of its own, it
    // lends what `inner` publishes.
    let text = |own: &str| {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="a"><name content="A"/>
    <argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="inner"><name content="Inner"/>
      <argumentElement xmi:type="sacm:Claim" xmi:id="g1"/><argumentElement xmi:type="sacm:Claim" xmi:id="g2"/>
      <argumentElement xmi:type="sacm:Claim" xmi:id="g3"/>
      <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_inner" implements="inner">
        <argumentElement xmi:type="sacm:Claim" xmi:id="inner_g1" isCitation="true" citedElement="g1" assertionDeclaration="asCited"/>
        <argumentElement xmi:type="sacm:Claim" xmi:id="inner_g2" isCitation="true" citedElement="g2" assertionDeclaration="asCited"/>
      </argumentElement>
    </argumentElement>{own}
  </argumentPackage>
  <argumentPackage xmi:id="b"><name content="B"/><argumentElement xmi:type="sacm:Claim" xmi:id="gb"/></argumentPackage>
  <argumentPackage xmi:type="sacm:ArgumentPackageBinding" xmi:id="k" participantPackage="a b"><name content="K"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="away_1" isCitation="true" citedElement="g1" assertionDeclaration="asCited"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="away_2" isCitation="true" citedElement="g2" assertionDeclaration="asCited"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="away_3" isCitation="true" citedElement="g3" assertionDeclaration="asCited"/>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
        )
    };
    let outside = |own: &str| -> Vec<String> {
        rules(&read(text(own).as_bytes()))
            .into_iter()
            .filter(|(rule, _)| *rule == Rule::AwayOutsideContract)
            .flat_map(|(_, nodes)| nodes)
            .collect()
    };
    let own = r#"
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_a" implements="a">
      <argumentElement xmi:type="sacm:Claim" xmi:id="a_g1" isCitation="true" citedElement="inner_g1" assertionDeclaration="asCited"/>
    </argumentElement>"#;
    assert_eq!(outside(own), ["away_2", "away_3"]);
    assert_eq!(outside(""), ["away_3"]);
}

#[test]
fn v16_a_contract_modules_own_goal_is_not_what_a_contract_reference_stands_for() {
    // C3: V16 follows a contract reference into the contract's top away
    // goals; a goal of its own, which a file may hold (CA4), is not one.
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <argumentPackage xmi:id="a"><name content="A"/><argumentElement xmi:type="sacm:Claim" xmi:id="ga"/></argumentPackage>
  <argumentPackage xmi:id="b"><name content="B"/><argumentElement xmi:type="sacm:Claim" xmi:id="gb"/></argumentPackage>
  <argumentPackage xmi:type="sacm:ArgumentPackageBinding" xmi:id="k" participantPackage="a b"><name content="K"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="own"/>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="sn"/>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="ev" source="sn" target="own"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="away_a" isCitation="true" citedElement="ga" assertionDeclaration="asCited"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="away_b" isCitation="true" citedElement="gb" assertionDeclaration="asCited"/>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="inf_k" source="away_b" target="away_a"/>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let document = read(text.as_bytes());
    let shown = view(&document, "en");
    assert_eq!(view::referenced_goals(&document, &shown, "k"), ["away_a"]);
}

// ===== The editor (K2 edits a contract module: tests/contract_edit.rs) =====

/// A module `outer` holding a module `a`, with its interface, and a
/// contract module `k` holding an element of its own, `own`: the commands'
/// package of `own` is `k`, never `outer` around it.
const NESTED: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="outer"><name content="Outer"/>
    <argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="a"><name content="A"/>
      <argumentElement xmi:type="sacm:Claim" xmi:id="ga"><name content="ga"/></argumentElement>
      <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="ia" implements="a"><name content="IA"/>
        <argumentElement xmi:type="sacm:Claim" xmi:id="ia_ga" isCitation="true" citedElement="ga" assertionDeclaration="asCited"><name content=""/></argumentElement>
      </argumentElement>
    </argumentElement>
    <argumentElement xmi:type="sacm:ArgumentPackageBinding" xmi:id="k" participantPackage="ia ia"><name content="K"/>
      <argumentElement xmi:type="sacm:Claim" xmi:id="own"><name content="own"/></argumentElement>
    </argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;

#[test]
fn af_edit_080_and_082_the_editor_adds_nothing_of_its_own_in_a_contract_module() {
    use af_gsn::ElementKind;
    use af_gsn::commands::{self, AddError, Refusal, Target};

    let mut document = read_with_pkg_001(NESTED.as_bytes());
    let before = bytes(&document);
    let whole = view(&document, "en");
    assert_eq!(node(&whole, "own").contract.as_deref(), Some("k"));
    // A Goal from the empty canvas of the contract module shown goes into
    // no other module (W9): a contract module holds none of its own (CA4,
    // W74; K2 replaced K1's AF-EDIT-079 here).
    let refused = commands::add_in(
        &mut document,
        &whole,
        Target::Canvas,
        ElementKind::Goal,
        Some("k"),
    );
    assert!(
        matches!(refused, Err(AddError::Refused(Refusal::ContractOwnElement))),
        "{refused:?}"
    );
    assert_eq!(Refusal::InContractModule.code(), "AF-EDIT-079");
    assert_eq!(Refusal::ContractOwnElement.code(), "AF-EDIT-080");
    // Nor under its own goal, into the module around it.
    let refused = commands::add(
        &mut document,
        &whole,
        Target::Node("own"),
        ElementKind::Goal,
    );
    assert!(
        matches!(refused, Err(AddError::Refused(Refusal::ContractOwnElement))),
        "{refused:?}"
    );
    // Nor made public by the interface of the module around it (CA7).
    assert_eq!(
        commands::public_change(&document, &whole, "own", true),
        Err(Refusal::DecoratorInContract)
    );
    assert_eq!(bytes(&document), before);
    // A Goal from the empty canvas of a module goes into it, as before.
    let added = commands::add_in(
        &mut document,
        &whole,
        Target::Canvas,
        ElementKind::Goal,
        Some("a"),
    )
    .expect("added to a");
    assert_eq!(
        view::argument_package_of(&document, &added.element).as_deref(),
        Some("a")
    );
}

#[test]
fn a_proposal_narrows_no_away_element_of_a_contract_module() {
    // AF-GSN-024 reports these by the participants (CA6), not AF-GSN-016's
    // module interfaces, so what an agent is told a new interface narrows
    // leaves them out.
    let document = sample("contract-checks.sacm.xmi");
    let whole = view(&document, "en");
    assert_eq!(
        node(&whole, "away_unpublished").contract.as_deref(),
        Some("contract_checks")
    );
    assert!(wellformed::unpublished(&document, &whole).is_empty());
}
