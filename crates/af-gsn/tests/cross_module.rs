//! Support between modules (K4 of `docs/roadmap/modular-contracts.md`, CA12,
//! and the contract check): support that, followed through away elements to
//! what they cite, module and contract references to the goals they stand
//! for, and contracts, comes back to where it began is AF-GSN-025 (GSN v3
//! §1:4.5.2, §2:9.4.2 step 1); a goal a contract's top away goal cites that
//! is supported in its own module is AF-GSN-026 (§1:4.3.2, §2:9.4.3). Two
//! modules that support each other through separate branches are no
//! problem, and a circle within one package stays AF-GSN-001's alone.

use af_gsn::view::{View, view};
use af_gsn::wellformed::{self, Rule};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};

fn read(bytes: &[u8]) -> Document {
    let output = xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("a strict read refused it: {error:?}"));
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

fn claim(id: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="{id}"><name content="{id}"/></argumentElement>"#
    )
}

/// A Claim marked to be supported by contract (R29).
fn marked(id: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="{id}" assertionDeclaration="needsSupport"><name content="{id}"/><taggedValue xmi:id="tv_{id}"><key><value content="assuranceForge.gsn.supportedByContract"/></key><content><value content="true"/></content></taggedValue></argumentElement>"#
    )
}

/// An away goal citing `cited` (R19, R20).
fn away(id: &str, cited: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="{id}" isCitation="true" citedElement="{cited}" assertionDeclaration="asCited"><name content=""/></argumentElement>"#
    )
}

fn solution(id: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="{id}"><name content="{id}"/></argumentElement>"#
    )
}

/// An `ArtifactReference` naming the package or binding `named` (R27, R28).
fn reference(id: &str, named: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="{id}" referencedArtifactElement="{named}"><name content=""/></argumentElement>"#
    )
}

/// `lower` supports `upper`: an inference between claims.
fn supports(lower: &str, upper: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i_{lower}_{upper}" source="{lower}" target="{upper}"><name content=""/></argumentElement>"#
    )
}

/// `lower`, evidence or a reference, supports `upper` (R9, R27, R28).
fn evidence(lower: &str, upper: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="e_{lower}_{upper}" source="{lower}" target="{upper}"><name content=""/></argumentElement>"#
    )
}

/// An interface `id` of `package` publishing each of `published` by a
/// citation `<id>_<cited>` (R26).
fn interface(id: &str, package: &str, published: &[&str]) -> String {
    let citations: String = published
        .iter()
        .map(|cited| away(&format!("{id}_{cited}"), cited))
        .collect();
    format!(
        r#"<argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="{id}" implements="{package}"><name content="{id}"/>{citations}</argumentElement>"#
    )
}

/// A case of argument packages, each `(id, its elements)`, and then `rest`
/// (bindings) at the top.
fn case(packages: &[(&str, &[String])], rest: &str) -> Document {
    let packages: String = packages
        .iter()
        .map(|(id, body)| {
            format!(
                r#"<argumentPackage xmi:id="{id}"><name content="{id}"/>{}</argumentPackage>"#,
                body.concat()
            )
        })
        .collect();
    read(format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>{packages}{rest}
</sacm:AssuranceCasePackage>"#
    )
    .as_bytes())
}

/// A binding `id` of the interfaces `participants`, holding `body`.
fn contract(id: &str, participants: &str, body: &[String]) -> String {
    format!(
        r#"<argumentPackage xmi:type="sacm:ArgumentPackageBinding" xmi:id="{id}" participantPackage="{participants}"><name content="{id}"/>{}</argumentPackage>"#,
        body.concat()
    )
}

fn found(document: &Document, rule: Rule) -> Vec<Vec<String>> {
    let view = view(document, "en");
    wellformed::check(document, &view)
        .into_iter()
        .filter(|finding| finding.rule == rule)
        .map(|finding| finding.nodes)
        .collect()
}

fn ids(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// Two modules, each supporting the other's top goal: `a`'s goal by an away
/// goal citing `b`'s, whose goal below is supported by an away goal citing
/// `a`'s top goal, each citation as `cite` gives it.
fn mutual(cite_b: &str, cite_a: &str, extra_a: &[String], extra_b: &[String]) -> Document {
    let mut a = vec![
        claim("a_G1"),
        away("a_away", cite_b),
        supports("a_away", "a_G1"),
    ];
    a.extend_from_slice(extra_a);
    let mut b = vec![
        claim("b_G1"),
        claim("b_G2"),
        supports("b_G2", "b_G1"),
        away("b_away", cite_a),
        supports("b_away", "b_G2"),
    ];
    b.extend_from_slice(extra_b);
    case(&[("a", &a), ("b", &b)], "")
}

#[test]
fn a_cycle_through_away_goals_across_two_modules_is_an_error() {
    let document = mutual("b_G1", "a_G1", &[], &[]);
    // The goals on it, not the away goals that repeat them.
    assert_eq!(
        found(&document, Rule::CycleAcrossModules),
        [ids(&["a_G1", "b_G1", "b_G2"])]
    );
    assert!(found(&document, Rule::Cycle).is_empty());
    let view = view(&document, "en");
    let finding = wellformed::check(&document, &view)
        .into_iter()
        .find(|finding| finding.rule == Rule::CycleAcrossModules)
        .expect("found");
    assert!(finding.rule.is_error());
    assert_eq!(finding.requirement(&view), "GSN3-MOD-014");
    assert_eq!(finding.relationship, None);
}

#[test]
fn a_cycle_through_an_interface_citation_is_an_error() {
    // `b` publishes its goal; `a` cites it through the interface (MX9).
    let document = mutual(
        "api_b_b_G1",
        "a_G1",
        &[],
        &[interface("api_b", "b", &["b_G1"])],
    );
    assert_eq!(
        found(&document, Rule::CycleAcrossModules),
        [ids(&["a_G1", "b_G1", "b_G2"])]
    );
    // And the other way, `a`'s goal through `a`'s interface.
    let document = mutual(
        "b_G1",
        "api_a_a_G1",
        &[interface("api_a", "a", &["a_G1"])],
        &[],
    );
    assert_eq!(
        found(&document, Rule::CycleAcrossModules),
        [ids(&["a_G1", "b_G1", "b_G2"])]
    );
    assert!(found(&document, Rule::AwayNotPublished).is_empty());
}

#[test]
fn a_cycle_through_a_module_reference_is_an_error() {
    // `a`'s goal is supported by a module reference naming `b`, which
    // stands for `b`'s top goal; under that, an away goal citing `a`'s.
    let a = [
        claim("a_G1"),
        reference("a_to_b", "b"),
        evidence("a_to_b", "a_G1"),
    ];
    let b = [
        claim("b_G1"),
        claim("b_G2"),
        supports("b_G2", "b_G1"),
        away("b_away", "a_G1"),
        supports("b_away", "b_G2"),
    ];
    let document = case(&[("a", &a), ("b", &b)], "");
    assert_eq!(
        found(&document, Rule::CycleAcrossModules),
        [ids(&["a_G1", "b_G1", "b_G2"])]
    );
    assert!(found(&document, Rule::ReferenceToOwnModule).is_empty());

    // With an interface, the reference stands for the goals it publishes:
    // `b_G2` published, the circle goes through it alone.
    let b_published = [
        claim("b_G1"),
        claim("b_G2"),
        supports("b_G2", "b_G1"),
        away("b_away", "a_G1"),
        supports("b_away", "b_G2"),
        interface("api_b", "b", &["b_G2"]),
    ];
    let document = case(&[("a", &a), ("b", &b_published)], "");
    assert_eq!(
        found(&document, Rule::CycleAcrossModules),
        [ids(&["a_G1", "b_G2"])]
    );
    // `b_G1` alone published: what the reference stands for supports
    // `a_G1` through `b_G2`, still a circle.
    let b_top = [
        claim("b_G1"),
        claim("b_G2"),
        supports("b_G2", "b_G1"),
        away("b_away", "a_G1"),
        supports("b_away", "b_G2"),
        interface("api_b", "b", &["b_G1"]),
    ];
    let document = case(&[("a", &a), ("b", &b_top)], "");
    assert_eq!(
        found(&document, Rule::CycleAcrossModules),
        [ids(&["a_G1", "b_G1", "b_G2"])]
    );
}

#[test]
fn a_module_reference_af_gsn_019_reports_is_that_ones_alone() {
    // Each module's goal is supported by a module reference naming the
    // other: each leads back to its own module by module references
    // (AF-GSN-019), which is the circle; it is not reported twice.
    let a = [
        claim("a_G1"),
        reference("a_to_b", "b"),
        evidence("a_to_b", "a_G1"),
    ];
    let b = [
        claim("b_G1"),
        reference("b_to_a", "a"),
        evidence("b_to_a", "b_G1"),
    ];
    let document = case(&[("a", &a), ("b", &b)], "");
    assert_eq!(found(&document, Rule::ReferenceToOwnModule).len(), 2);
    assert!(found(&document, Rule::CycleAcrossModules).is_empty());
}

/// Modules `a` and `b` with interfaces, and a contract between them whose
/// top away goal cites `a_G2`, given as `top_goal`, supported by an away
/// goal citing `b_G1`. `a_G1` is supported by `a_G2` and `a_extra`; `b`'s
/// goal below `b_G1` by `b_under`.
fn through_contract(top_goal: String, a_extra: &[String], b_under: &[String]) -> Document {
    joined_through_contract(true, top_goal, a_extra, b_under)
}

/// As [`through_contract`], `a_G2` supporting `a_G1` only when `joined`.
fn joined_through_contract(
    joined: bool,
    top_goal: String,
    a_extra: &[String],
    b_under: &[String],
) -> Document {
    let mut a = vec![claim("a_G1"), top_goal];
    if joined {
        a.push(supports("a_G2", "a_G1"));
    }
    a.extend_from_slice(a_extra);
    a.push(interface("api_a", "a", &["a_G1", "a_G2"]));
    let mut b = vec![claim("b_G1"), claim("b_G2"), supports("b_G2", "b_G1")];
    b.extend_from_slice(b_under);
    b.push(interface("api_b", "b", &["b_G1"]));
    let binding = contract(
        "contract",
        "api_a api_b",
        &[
            away("c_top", "api_a_a_G2"),
            away("c_lower", "api_b_b_G1"),
            supports("c_lower", "c_top"),
        ],
    );
    case(&[("a", &a), ("b", &b)], &binding)
}

#[test]
fn a_cycle_through_a_contract_is_an_error() {
    // `a_G1` is supported by `a_G2`, which the contract supports by `b_G1`,
    // which is supported, through `b_G2`, by an away goal citing `a_G1`.
    let document = through_contract(
        marked("a_G2"),
        &[],
        &[away("b_away", "api_a_a_G1"), supports("b_away", "b_G2")],
    );
    assert_eq!(
        found(&document, Rule::CycleAcrossModules),
        [ids(&["a_G1", "a_G2", "b_G1", "b_G2"])]
    );
    assert!(found(&document, Rule::ContractTopSupported).is_empty());
    assert!(found(&document, Rule::ContractGoalSupported).is_empty());

    // The same contract with `b` supported by evidence: no circle. The top
    // away goal is reached from the goal it cites, not the other way, so a
    // contract is no circle by itself.
    let document = through_contract(
        marked("a_G2"),
        &[],
        &[solution("b_Sn"), evidence("b_Sn", "b_G2")],
    );
    assert!(found(&document, Rule::CycleAcrossModules).is_empty());

    // Through a contract reference: `a_G1` supported by a reference to the
    // contract, which stands for its top away goal (K2), and `b` back to
    // `a_G1` as before; `a_G2`, no longer under `a_G1`, is off the circle.
    let document = joined_through_contract(
        false,
        marked("a_G2"),
        &[
            reference("a_to_contract", "contract"),
            evidence("a_to_contract", "a_G1"),
        ],
        &[away("b_away", "api_a_a_G1"), supports("b_away", "b_G2")],
    );
    assert_eq!(
        found(&document, Rule::CycleAcrossModules),
        [ids(&["a_G1", "b_G1", "b_G2"])]
    );
}

#[test]
fn modules_that_support_each_other_through_separate_branches_are_no_problem() {
    // `a` is supported by `b`'s G2 under one branch; `b`'s G3, in another
    // branch, by `a`'s G3, which nothing of `b` is under (§2:9.4.2 step 1).
    let a = [
        claim("a_G1"),
        claim("a_G2"),
        claim("a_G3"),
        supports("a_G2", "a_G1"),
        supports("a_G3", "a_G1"),
        away("a_away", "b_G2"),
        supports("a_away", "a_G2"),
        solution("a_Sn"),
        evidence("a_Sn", "a_G3"),
    ];
    let b = [
        claim("b_G1"),
        claim("b_G2"),
        claim("b_G3"),
        supports("b_G2", "b_G1"),
        supports("b_G3", "b_G1"),
        solution("b_Sn"),
        evidence("b_Sn", "b_G2"),
        away("b_away", "a_G3"),
        supports("b_away", "b_G3"),
    ];
    let document = case(&[("a", &a), ("b", &b)], "");
    let view = view(&document, "en");
    assert!(
        wellformed::check(&document, &view).is_empty(),
        "{:?}",
        wellformed::check(&document, &view)
    );

    // A module reference both ways, each standing for a published goal on
    // a separate branch, no more.
    let a = [
        claim("a_G1"),
        claim("a_G2"),
        claim("a_G3"),
        supports("a_G2", "a_G1"),
        supports("a_G3", "a_G1"),
        reference("a_to_b", "b"),
        evidence("a_to_b", "a_G2"),
        solution("a_Sn"),
        evidence("a_Sn", "a_G3"),
        interface("api_a", "a", &["a_G3"]),
    ];
    let b = [
        claim("b_G1"),
        claim("b_G2"),
        claim("b_G3"),
        supports("b_G2", "b_G1"),
        supports("b_G3", "b_G1"),
        solution("b_Sn"),
        evidence("b_Sn", "b_G2"),
        away("b_away", "api_a_a_G3"),
        supports("b_away", "b_G3"),
        interface("api_b", "b", &["b_G2"]),
    ];
    let document = case(&[("a", &a), ("b", &b)], "");
    assert!(found(&document, Rule::CycleAcrossModules).is_empty());
    assert!(found(&document, Rule::ReferenceToOwnModule).is_empty());
}

#[test]
fn a_cycle_within_one_package_is_af_gsn_001_alone() {
    // A circle of lines in `a`, with an away goal below it citing `b`.
    let a = [
        claim("a_G1"),
        claim("a_G2"),
        supports("a_G2", "a_G1"),
        supports("a_G1", "a_G2"),
        away("a_away", "b_G1"),
        supports("a_away", "a_G2"),
    ];
    let b = [claim("b_G1"), solution("b_Sn"), evidence("b_Sn", "b_G1")];
    let document = case(&[("a", &a), ("b", &b)], "");
    assert_eq!(found(&document, Rule::Cycle), [ids(&["a_G1", "a_G2"])]);
    assert!(found(&document, Rule::CycleAcrossModules).is_empty());

    // A circle in `a`, and another through `b`: two circles, each its own.
    let b = [
        claim("b_G1"),
        away("b_away", "a_G1"),
        supports("b_away", "b_G1"),
    ];
    let document = case(&[("a", &a), ("b", &b)], "");
    assert_eq!(found(&document, Rule::Cycle), [ids(&["a_G1", "a_G2"])]);
    assert_eq!(
        found(&document, Rule::CycleAcrossModules),
        [ids(&["a_G1", "a_G2", "b_G1"])]
    );
}

#[test]
fn a_goal_a_contract_cites_at_its_top_supported_in_its_own_module_is_an_error() {
    // `a_G2` is supported by evidence in `a`, yet the contract cites it as
    // the goal requiring support (§1:4.3.2, §2:9.4.3).
    let document = through_contract(
        claim("a_G2"),
        &[solution("a_Sn"), evidence("a_Sn", "a_G2")],
        &[solution("b_Sn"), evidence("b_Sn", "b_G2")],
    );
    assert_eq!(
        found(&document, Rule::ContractTopSupported),
        [ids(&["a_G2", "c_top"])]
    );
    let shown = view(&document, "en");
    let finding = wellformed::check(&document, &shown)
        .into_iter()
        .find(|finding| finding.rule == Rule::ContractTopSupported)
        .expect("found");
    assert!(finding.rule.is_error());
    assert_eq!(finding.requirement(&shown), "GSN3-MOD-014");
    assert_eq!(
        wellformed::contract_of_finding(&shown, &finding).as_deref(),
        Some("contract")
    );
    assert!(found(&document, Rule::CycleAcrossModules).is_empty());

    // Marked to be supported by contract as well: AF-GSN-020's alone.
    let document = through_contract(
        marked("a_G2"),
        &[solution("a_Sn"), evidence("a_Sn", "a_G2")],
        &[solution("b_Sn"), evidence("b_Sn", "b_G2")],
    );
    assert_eq!(
        found(&document, Rule::ContractGoalSupported),
        [ids(&["a_G2"])]
    );
    assert!(found(&document, Rule::ContractTopSupported).is_empty());

    // Under it only a contract reference: the contract's support, not its
    // own module's (as `contract.sacm.xmi` holds it).
    let document = through_contract(
        claim("a_G2"),
        &[
            reference("a_to_contract", "contract"),
            evidence("a_to_contract", "a_G2"),
        ],
        &[solution("b_Sn"), evidence("b_Sn", "b_G2")],
    );
    assert!(found(&document, Rule::ContractTopSupported).is_empty());

    // Not supported: no problem. A lower away goal's cited goal is
    // supported, as it should be.
    let document = through_contract(
        claim("a_G2"),
        &[],
        &[solution("b_Sn"), evidence("b_Sn", "b_G2")],
    );
    let unsupported = view(&document, "en");
    let errors: Vec<_> = wellformed::check(&document, &unsupported)
        .into_iter()
        .filter(|finding| finding.rule.is_error())
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn af_gsn_026_counts_a_reference_to_another_contract_and_not_an_away_goal_left_unjoined() {
    // `a_G2` is supported in `a` by a reference to the contract `other`, and
    // cited at the top of `contract`: supported elsewhere than in the
    // contract that cites it (§2:9.4.3). `other` holds only an away goal
    // citing `b_G1`, which has evidence, joined to nothing: it may be a
    // lower away goal not yet joined, so it is not read as the goal
    // requiring support.
    let a = [
        claim("a_G2"),
        reference("a_to_other", "other"),
        evidence("a_to_other", "a_G2"),
        interface("api_a", "a", &["a_G2"]),
    ];
    let b = [
        claim("b_G1"),
        solution("b_Sn"),
        evidence("b_Sn", "b_G1"),
        interface("api_b", "b", &["b_G1"]),
    ];
    let bindings = [
        contract(
            "contract",
            "api_a api_b",
            &[
                away("c_top", "api_a_a_G2"),
                away("c_lower", "api_b_b_G1"),
                supports("c_lower", "c_top"),
            ],
        ),
        contract("other", "api_a api_b", &[away("o_lower", "api_b_b_G1")]),
    ]
    .concat();
    let document = case(&[("a", &a), ("b", &b)], &bindings);
    assert_eq!(
        found(&document, Rule::ContractTopSupported),
        [ids(&["a_G2", "c_top"])]
    );
    assert!(found(&document, Rule::CycleAcrossModules).is_empty());
}

#[test]
fn a_citation_of_its_own_package_is_no_away_element_and_no_circle_across_modules() {
    // A citation of an element of its own package is drawn neutral
    // (AF-VIEW-004), not as an away element, so it is not followed.
    let a = [
        claim("a_G1"),
        away("a_cite", "a_G1"),
        supports("a_cite", "a_G1"),
    ];
    let document = case(&[("a", &a)], "");
    let view = view(&document, "en");
    let cite = view
        .nodes
        .iter()
        .find(|node| node.id == "a_cite")
        .expect("drawn");
    assert!(cite.away.is_none());
    assert!(found(&document, Rule::CycleAcrossModules).is_empty());
}

fn rules(document: &Document) -> Vec<Rule> {
    let view: View = view(document, "en");
    wellformed::check(document, &view)
        .into_iter()
        .map(|finding| finding.rule)
        .collect()
}

#[test]
fn the_fixture_has_both_and_the_other_samples_neither() {
    let document = sample("cross-module-checks.sacm.xmi");
    let view = view(&document, "en");
    let findings = wellformed::check(&document, &view);
    let of = |rule: Rule| -> Vec<Vec<String>> {
        findings
            .iter()
            .filter(|finding| finding.rule == rule)
            .map(|finding| finding.nodes.clone())
            .collect()
    };
    // Vehicle G1, S1, G2, Braking G1 and G2: the goals and the Strategy on
    // the circle, shown as `[Vehicle]G1` where two modules have a G1 (MX22).
    assert_eq!(
        of(Rule::CycleAcrossModules),
        [ids(&["v_G1", "v_S1", "v_G2", "b_G1", "b_G2"])]
    );
    let shown: Vec<String> = of(Rule::CycleAcrossModules)[0]
        .iter()
        .map(|id| {
            view.nodes
                .iter()
                .find(|node| node.id == *id)
                .expect("drawn")
                .shown_identifier()
        })
        .collect();
    assert_eq!(
        shown,
        [
            "[Vehicle]G1",
            "S1",
            "[Vehicle]G2",
            "[Braking]G1",
            "[Braking]G2"
        ]
    );
    assert_eq!(
        of(Rule::ContractTopSupported),
        [ids(&["v_G3", "c_away_required"])]
    );
    // Nothing else is wrong with it.
    let rest: Vec<_> = findings
        .iter()
        .filter(|finding| {
            !matches!(
                finding.rule,
                Rule::CycleAcrossModules | Rule::ContractTopSupported
            )
        })
        .collect();
    assert!(rest.is_empty(), "{rest:?}");

    // Every other sample: no circle across modules, no supported top goal.
    let folder = format!("{}/../../testdata/sacm", env!("CARGO_MANIFEST_DIR"));
    for entry in std::fs::read_dir(&folder).expect("the samples") {
        let path = entry.expect("an entry").path();
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        if !name.ends_with(".sacm.xmi") || name == "cross-module-checks.sacm.xmi" {
            continue;
        }
        let bytes = std::fs::read(&path).expect("read");
        let output = xmi::read(&bytes, &ReadOptions::default()).expect("read leniently");
        let found = rules(output.document());
        assert!(
            !found.contains(&Rule::CycleAcrossModules)
                && !found.contains(&Rule::ContractTopSupported),
            "{name}: {found:?}"
        );
    }
}
