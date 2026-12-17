//! GSN well-formedness, against the problem-list plan's "Done when" 1: each
//! check reports a fixture built to break it, naming the element ids it is
//! about, and stays silent where nothing breaks it.

use af_gsn::view::{NodeKind, view};
use af_gsn::wellformed::{Finding, Rule, Severity, check};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};

fn read(bytes: &[u8]) -> Document {
    match xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: a strict read refused the file: {error:?}"),
    }
}

fn sample(name: &str) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    read(&bytes)
}

/// An AssuranceCasePackage holding one ArgumentPackage with `body`.
fn case(body: &str) -> Document {
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    {body}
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

fn goal(id: &str) -> String {
    element("Claim", id, "", "")
}

fn claim(id: &str, declaration: &str) -> String {
    element(
        "Claim",
        id,
        &format!(r#" assertionDeclaration="{declaration}""#),
        "",
    )
}

fn strategy(id: &str) -> String {
    element("ArgumentReasoning", id, "", "")
}

/// `conclusion` SupportedBy `premise` (SACM: the premise is the source).
fn inference(id: &str, premise: &str, conclusion: &str) -> String {
    element(
        "AssertedInference",
        id,
        &format!(r#" source="{premise}" target="{conclusion}""#),
        "",
    )
}

fn inference_by(id: &str, premise: &str, conclusion: &str, reasoning: &str) -> String {
    element(
        "AssertedInference",
        id,
        &format!(r#" source="{premise}" target="{conclusion}" reasoning="{reasoning}""#),
        "",
    )
}

/// `of` InContextOf `context`.
fn context(id: &str, context: &str, of: &str) -> String {
    element(
        "AssertedContext",
        id,
        &format!(r#" source="{context}" target="{of}""#),
        "",
    )
}

/// `of` SupportedBy the Solution `solution`.
fn evidence(id: &str, solution: &str, of: &str) -> String {
    element(
        "AssertedEvidence",
        id,
        &format!(r#" source="{solution}" target="{of}""#),
        "",
    )
}

fn reference(id: &str) -> String {
    element("ArtifactReference", id, "", "")
}

fn identifier(id: &str, value: &str) -> String {
    element(
        "Claim",
        id,
        "",
        &format!(
            r#"<taggedValue xmi:id="tv_{id}"><key><value content="assuranceForge.gsn.identifier"/></key><content><value content="{value}"/></content></taggedValue>"#
        ),
    )
}

fn findings(parts: &[String]) -> Vec<Finding> {
    let document = case(&parts.concat());
    let view = view(&document, "en");
    check(&document, &view)
}

fn finding(rule: Rule, nodes: &[&str], relationship: Option<&str>) -> Finding {
    Finding {
        rule,
        nodes: nodes.iter().map(|id| (*id).to_owned()).collect(),
        relationship: relationship.map(str::to_owned),
    }
}

#[test]
fn a_well_formed_argument_has_no_findings() {
    // A Goal with context, an assumption and a justification, developed by
    // a Strategy into a Goal with a Solution, and a second Goal shared by
    // two parents (GSN3-CORE-014: a directed acyclic graph, not a tree).
    let found = findings(&[
        goal("g1"),
        goal("g2"),
        goal("g3"),
        goal("shared"),
        strategy("s"),
        reference("ctx"),
        claim("a", "assumed"),
        claim("j", "axiomatic"),
        reference("sn"),
        reference("sctx"),
        context("c1", "ctx", "g1"),
        context("c2", "a", "g1"),
        context("c3", "j", "s"),
        context("c4", "sctx", "s"),
        inference_by("i1", "g2", "g1", "s"),
        evidence("e1", "sn", "g2"),
        inference("i2", "shared", "g2"),
        inference("i3", "shared", "g3"),
        evidence("e2", "sn", "shared"),
    ]);
    assert_eq!(found, []);
}

#[test]
fn nodes_that_support_each_other_are_one_cycle_and_a_node_that_supports_itself_another() {
    let found = findings(&[
        goal("a"),
        goal("b"),
        goal("c"),
        goal("d"),
        goal("self"),
        inference("ab", "b", "a"),
        inference("bc", "c", "b"),
        inference("ca", "a", "c"),
        inference("cd", "d", "c"),
        inference("ss", "self", "self"),
    ]);
    assert_eq!(
        found,
        [
            finding(Rule::Cycle, &["a", "b", "c"], None),
            finding(Rule::Cycle, &["self"], None),
        ]
    );
}

#[test]
fn context_does_not_make_a_cycle() {
    // g1 SupportedBy g2, and g2 InContextOf g1: a circle only if context
    // were followed. g1 given as context is AF-GSN-005, not a cycle.
    let found = findings(&[
        goal("g1"),
        goal("g2"),
        inference("i1", "g2", "g1"),
        context("c1", "g1", "g2"),
    ]);
    assert_eq!(
        found,
        [finding(Rule::NotContextual, &["g2", "g1"], Some("c1"))]
    );
}

#[test]
fn a_leaf_that_is_supported_or_has_context_is_reported() {
    let found = findings(&[
        goal("g"),
        claim("a", "assumed"),
        claim("j", "axiomatic"),
        reference("ctx"),
        context("c0", "a", "g"),
        // The Assumption is supported by a Goal, and has context.
        inference("i1", "g", "a"),
        context("c1", "ctx", "j"),
        context("c2", "j", "g"),
    ]);
    assert!(
        found.contains(&finding(Rule::LeafSupported, &["a", "g"], Some("i1"))),
        "{found:?}"
    );
    assert!(
        found.contains(&finding(Rule::LeafHasContext, &["j", "ctx"], Some("c1"))),
        "{found:?}"
    );
}

#[test]
fn a_context_that_supports_and_a_goal_given_as_context_are_reported() {
    let found = findings(&[
        goal("g1"),
        goal("g2"),
        goal("g3"),
        claim("j", "axiomatic"),
        // g1 SupportedBy the Justification.
        inference("i1", "j", "g1"),
        // g3 InContextOf g2 (R6: g2 stays a Goal).
        context("c1", "g2", "g3"),
        inference("i2", "g3", "g1"),
    ]);
    assert_eq!(
        found,
        [
            finding(Rule::ContextualSupports, &["g1", "j"], Some("i1")),
            finding(Rule::NotContextual, &["g3", "g2"], Some("c1")),
        ]
    );
}

#[test]
fn a_strategy_supported_by_a_strategy_is_reported_and_so_is_the_one_at_the_end() {
    let found = findings(&[
        goal("g"),
        strategy("s"),
        strategy("s2"),
        goal("g2"),
        // g SupportedBy s SupportedBy s2: s2 is the inference's premise.
        inference_by("i1", "s2", "g", "s"),
        inference_by("i2", "g2", "g", "s2"),
    ]);
    assert!(
        found.contains(&finding(
            Rule::StrategySupportedByNonGoal,
            &["s", "s2"],
            Some("i1")
        )),
        "{found:?}"
    );
    assert!(
        found.contains(&finding(Rule::StrategyAtEnd, &["s2"], Some("i1"))),
        "{found:?}"
    );
}

#[test]
fn a_strategy_as_premise_is_at_an_end_but_one_with_context_is_not() {
    let found = findings(&[
        goal("g"),
        goal("g2"),
        strategy("s"),
        reference("ctx"),
        // g SupportedBy s, with s as the inference's premise (R8).
        inference("i1", "s", "g"),
        inference_by("i2", "g2", "g", "s"),
        // s InContextOf ctx: the Strategy's context.
        context("c1", "ctx", "s"),
    ]);
    assert_eq!(found, [finding(Rule::StrategyAtEnd, &["s"], Some("i1"))]);
}

#[test]
fn a_strategy_that_supports_nothing_is_reported() {
    let found = findings(&[goal("g"), strategy("alone")]);
    assert_eq!(
        found,
        [finding(Rule::StrategyUnsupported, &["alone"], None)]
    );
}

#[test]
fn nodes_sharing_an_identifier_are_reported_once() {
    let found = findings(&[
        identifier("one", "G1"),
        identifier("two", "G1"),
        identifier("three", "G1"),
        identifier("other", "G2"),
    ]);
    assert_eq!(
        found,
        [finding(
            Rule::DuplicateIdentifier,
            &["one", "two", "three"],
            None
        )]
    );
}

#[test]
fn an_undeveloped_element_that_is_supported_is_reported_once() {
    let found = findings(&[
        claim("g", "needsSupport"),
        goal("g2"),
        goal("g3"),
        inference("i1", "g2", "g"),
        inference("i2", "g3", "g"),
        claim("honest", "needsSupport"),
    ]);
    assert_eq!(found, [finding(Rule::UndevelopedSupported, &["g"], None)]);
}

#[test]
fn every_rule_has_a_code_a_requirement_and_a_severity() {
    let codes: Vec<&str> = Rule::ALL.iter().map(|rule| rule.code()).collect();
    // AF-GSN-027 to 033 are a pattern file's (`parameters`); 034 is the
    // Dialectic Extension's defeat (challenges plan G7); 035 the Confidence
    // Argument Extension's circular confidence (#954); 036 the Modular
    // Extension's away element joined to nothing (#1324); 037 the
    // Dialectic Extension's counter goal with nothing under it (#1329).
    let expected: Vec<String> = (1..=26)
        .chain([34, 35, 36, 37])
        .map(|n| format!("AF-GSN-{n:03}"))
        .collect();
    assert_eq!(codes, expected);
    for rule in Rule::ALL {
        // Core GSN's, the Pattern Extension's (PT12) and the Modular
        // Extension's (modular plan M5, M7 to M9; contracts plan K1, K4),
        // the Dialectic Extension's (challenges plan G7), and the
        // Confidence Argument Extension's (#954).
        let family = if rule.code() == "AF-GSN-037" {
            "GSN3-DIA-"
        } else if rule.code() == "AF-GSN-036" {
            "GSN3-MOD-"
        } else if rule.code() > "AF-GSN-034" {
            "GSN3-ACP-"
        } else if rule.code() > "AF-GSN-026" {
            "GSN3-DIA-"
        } else if rule.code() > "AF-GSN-013" {
            "GSN3-MOD-"
        } else if rule.code() > "AF-GSN-010" {
            "GSN3-PAT-"
        } else {
            "GSN3-CORE-"
        };
        assert!(rule.requirement().starts_with(family), "{rule:?}");
        assert_eq!(rule.is_error(), rule.severity() == Severity::Error);
    }
    let of = |severity: Severity| -> Vec<Rule> {
        Rule::ALL
            .into_iter()
            .filter(|rule| rule.severity() == severity)
            .collect()
    };
    assert_eq!(
        of(Severity::Warning),
        [
            Rule::StrategyUnsupported,
            Rule::UndevelopedSupported,
            Rule::BallOnInstantiated,
            Rule::LabelOnHollowBall,
            Rule::AwayTextDiffers,
            Rule::AwayNotPublished,
            Rule::AwayOutsideContract,
            Rule::DefeatUnchallenged,
            // GSN v3 §1:5 is silent on circular confidence (#954).
            Rule::CircularConfidence,
            Rule::AwayUnjoined,
        ]
    );
    // §1:3.1.3: a pattern is not wrong, only not yet delivered; nor is a
    // challenge in progress (§1:6.3.8).
    assert_eq!(
        of(Severity::Info),
        [Rule::PatternNotation, Rule::CounterGoalUndeveloped]
    );
}

/// A rule and the nodes a sample breaks it at.
type Break<'a> = (Rule, &'a [&'a str]);

/// What each sample breaks, checked against the file by hand: the checks
/// stay silent everywhere else.
#[test]
fn the_samples_break_what_they_break_and_nothing_else() {
    let expected: &[(&str, &[Break])] = &[
        (
            "sacm_example_core_argument.sacm.xmi",
            &[
                // An assumed Claim as a premise of an inference.
                (Rule::ContextualSupports, &["cl_sub_1", "cl_assumption_1"]),
                (Rule::UndevelopedSupported, &["cl_sub_2"]),
            ],
        ),
        (
            "sample.sacm.xmi",
            &[
                (Rule::StrategyUnsupported, &["S1"]),
                (Rule::StrategyUnsupported, &["S2"]),
            ],
        ),
        (
            "gallery-roots-and-cycle.sacm.xmi",
            &[(Rule::Cycle, &["Ca", "Cb", "Cc"]), (Rule::Cycle, &["Gs"])],
        ),
        (
            // The 99-command pattern, as this editor writes it: each
            // pattern element said once, as information (PT12).
            "pattern.sacm.xmi",
            &[
                (Rule::PatternNotation, &["G2"]),
                (Rule::PatternNotation, &["C2"]),
                (Rule::PatternNotation, &["G3"]),
                (Rule::PatternNotation, &["G4"]),
                (Rule::PatternNotation, &["Sn1"]),
            ],
        ),
        ("gallery-shared-support.sacm.xmi", &[]),
        ("gallery-attachments.sacm.xmi", &[]),
        ("gallery-long-text.sacm.xmi", &[]),
        ("gallery-japanese.sacm.xmi", &[]),
        (
            // Counter goals left as the doubt they raise (§1:6.3.8).
            "challenges.sacm.xmi",
            &[
                (Rule::CounterGoalUndeveloped, &["cg_sample"]),
                (Rule::CounterGoalUndeveloped, &["cg_scope"]),
                (Rule::CounterGoalUndeveloped, &["cg_rebuttal"]),
                (Rule::CounterGoalUndeveloped, &["cg_complete"]),
            ],
        ),
        ("open-autonomy-safety-case.updated.v2.sacm.xmi", &[]),
        // Strategies with only context, the reasoning of no inference.
        ("oasc-ja.sacm.xmi", &[(Rule::StrategyUnsupported, &["S71"])]),
        (
            "safety-case-sanitized-strict.sacm.xmi",
            &[
                (Rule::StrategyUnsupported, &["ARGR_011"]),
                (Rule::StrategyUnsupported, &["ARGR_012"]),
                (Rule::StrategyUnsupported, &["ARGR_013"]),
            ],
        ),
    ];
    for (name, breaks) in expected {
        let document = sample(name);
        let found: Vec<(Rule, Vec<String>)> = check(&document, &view(&document, "en"))
            .into_iter()
            .map(|finding| (finding.rule, finding.nodes))
            .collect();
        let wanted: Vec<(Rule, Vec<String>)> = breaks
            .iter()
            .map(|(rule, nodes)| (*rule, nodes.iter().map(|id| (*id).to_owned()).collect()))
            .collect();
        assert_eq!(found, wanted, "{name}");
    }
}

/// `target`, an element or a relationship, challenged by the counter goal
/// `counter` (W29).
fn challenge(id: &str, counter: &str, target: &str) -> String {
    element(
        "AssertedInference",
        id,
        &format!(r#" source="{counter}" target="{target}" isCounter="true""#),
        "",
    )
}

/// [`challenge`], the challenge line declared defeated: rebutted (CR8).
fn defeated_challenge(id: &str, counter: &str, target: &str) -> String {
    element(
        "AssertedInference",
        id,
        &format!(
            r#" source="{counter}" target="{target}" isCounter="true" assertionDeclaration="defeated""#
        ),
        "",
    )
}

#[test]
fn af_gsn_037_a_counter_goal_with_nothing_under_it_not_marked_undeveloped_is_reported() {
    // GSN v3 §1:6.3.8: "the challenge is complete only once an argument to
    // support the assertion is developed and evidenced". SCCG gives a
    // counter goal the role challenge, to which EV.1 does not apply (#1329).
    let found = findings(&[
        goal("g"),
        // A doubt with nothing under it.
        goal("bare"),
        challenge("c1", "bare", "g"),
        // Developed: a counter argument under it.
        goal("argued"),
        goal("sub"),
        challenge("c2", "argued", "g"),
        inference("i1", "sub", "argued"),
        // Marked undeveloped (W26): left so on purpose.
        claim("marked", "needsSupport"),
        challenge("c3", "marked", "g"),
        // Its only support defeated (DF4), which supports nothing.
        goal("lost"),
        goal("sub2"),
        challenge("c4", "lost", "g"),
        claim("defeating", "asserted"),
        element(
            "AssertedInference",
            "i2",
            r#" source="sub2" target="lost" assertionDeclaration="defeated""#,
            "",
        ),
        challenge("c5", "defeating", "i2"),
    ]);
    let reported: Vec<&[String]> = found
        .iter()
        .filter(|finding| finding.rule == Rule::CounterGoalUndeveloped)
        .map(|finding| finding.nodes.as_slice())
        .collect();
    // `g`, `sub`, `sub2` are claims, not counter goals: EV.1 is theirs.
    assert_eq!(
        reported,
        [
            vec!["bare".to_owned()],
            vec!["lost".to_owned()],
            vec!["defeating".to_owned()]
        ]
    );
}

#[test]
fn af_gsn_037_a_settled_challenge_is_not_reported() {
    // A defeated challenge is not to be completed (§1:6.3.8, #1329): not a
    // counter goal itself defeated, for which the undeveloped mark is
    // refused (DF8), nor one whose every challenge line is defeated,
    // rebutted (CR8). One of two lines defeated leaves a live challenge.
    let parts = [
        goal("g"),
        // Defeated itself, by a counter goal developed under it, the
        // declaration it replaced recorded (DF1, DF2).
        element(
            "Claim",
            "killed",
            r#" assertionDeclaration="defeated""#,
            r#"<taggedValue xmi:id="tv_killed"><key><value content="assuranceForge.gsn.declaration"/></key><content><value content="asserted"/></content></taggedValue>"#,
        ),
        challenge("c1", "killed", "g"),
        goal("killer"),
        goal("killer_sub"),
        inference("i1", "killer_sub", "killer"),
        challenge("c2", "killer", "killed"),
        // Its only challenge line defeated, by one developed in turn.
        goal("rebutted"),
        defeated_challenge("c3", "rebutted", "g"),
        goal("rebutter"),
        goal("rebutter_sub"),
        inference("i2", "rebutter_sub", "rebutter"),
        challenge("c4", "rebutter", "c3"),
        // One line of two defeated: the other still challenges.
        goal("half"),
        goal("g2"),
        defeated_challenge("c5", "half", "g"),
        challenge("c6", "half", "g2"),
        challenge("c7", "rebutter", "c5"),
    ];
    let document = case(&parts.concat());
    let shown = view(&document, "en");
    // `killed` is a Goal drawn defeated (R7), `c3` a defeated challenge.
    assert!(
        shown
            .nodes
            .iter()
            .any(|node| node.id == "killed" && node.kind == NodeKind::Goal && node.defeated),
        "setup"
    );
    assert!(
        shown
            .edges
            .iter()
            .any(|edge| edge.relationship == "c3" && edge.defeated),
        "setup"
    );
    let found = check(&document, &shown);
    let reported: Vec<&[String]> = found
        .iter()
        .filter(|finding| finding.rule == Rule::CounterGoalUndeveloped)
        .map(|finding| finding.nodes.as_slice())
        .collect();
    assert_eq!(reported, [vec!["half".to_owned()]]);
    // No defeat here is unchallenged.
    assert!(
        !found
            .iter()
            .any(|finding| finding.rule == Rule::DefeatUnchallenged),
        "{found:?}"
    );
}

#[test]
fn nothing_is_reported_at_a_neutral_node_but_a_cycle() {
    // A cited reasoning is drawn neutral (R12): as an inference's premise it
    // is not "a Strategy at an end". Neutral nodes do not share identifiers
    // either. A cycle through them is still a cycle.
    let found = findings(&[
        goal("g"),
        element("ArgumentReasoning", "cited", r#" isCitation="true""#, ""),
        inference("i1", "cited", "g"),
        element(
            "Claim",
            "n1",
            r#" isCitation="true""#,
            r#"<taggedValue xmi:id="tv_n1"><key><value content="assuranceForge.gsn.identifier"/></key><content><value content="X"/></content></taggedValue>"#,
        ),
        element(
            "Claim",
            "n2",
            r#" isCitation="true""#,
            r#"<taggedValue xmi:id="tv_n2"><key><value content="assuranceForge.gsn.identifier"/></key><content><value content="X"/></content></taggedValue>"#,
        ),
        inference("loop1", "n2", "n1"),
        inference("loop2", "n1", "n2"),
    ]);
    assert_eq!(found, [finding(Rule::Cycle, &["n1", "n2"], None)]);
}

#[test]
fn every_bad_premise_of_one_relationship_is_named() {
    let found = findings(&[
        goal("g"),
        claim("a", "assumed"),
        claim("j", "axiomatic"),
        element("AssertedInference", "i1", r#" source="a j" target="g""#, ""),
    ]);
    assert_eq!(
        found,
        [
            finding(Rule::ContextualSupports, &["g", "a"], Some("i1")),
            finding(Rule::ContextualSupports, &["g", "j"], Some("i1")),
        ]
    );
}

/// An abstract element: GSN's uninstantiated mark (R13), with `tags` and
/// `constraints`, each `(id, text or value)`: a constraint's text, a tag's
/// key and value.
fn pattern(
    kind: &str,
    id: &str,
    abstract_: bool,
    constraints: &[(&str, &str)],
    tags: &[(&str, &str, &str)],
) -> String {
    let mut body = String::new();
    for (constraint, text) in constraints {
        body.push_str(&format!(
            r#"<implementationConstraint xmi:id="{constraint}"><content><value lang="en" content="{text}"/></content></implementationConstraint>"#
        ));
    }
    for (tag, key, value) in tags {
        body.push_str(&format!(
            r#"<taggedValue xmi:id="{tag}"><key><value content="{key}"/></key><content><value content="{value}"/></content></taggedValue>"#
        ));
    }
    let attributes = if abstract_ {
        r#" isAbstract="true""#
    } else {
        ""
    };
    element(kind, id, attributes, &body)
}

const BALL: &str = "assuranceForge.gsn.multiplicity";
const LABEL: &str = "assuranceForge.gsn.multiplicity.label";

#[test]
fn a_file_without_pattern_notation_has_none_of_its_findings() {
    // Every sample without an abstract element or a multiplicity tag: none
    // of the Pattern Extension's checks fires there.
    let pattern_rules = [
        Rule::PatternNotation,
        Rule::BallOnInstantiated,
        Rule::LabelOnHollowBall,
    ];
    let folder = format!("{}/../../testdata/sacm", env!("CARGO_MANIFEST_DIR"));
    let mut checked = 0;
    for entry in std::fs::read_dir(&folder).unwrap_or_else(|error| panic!("{folder}: {error}")) {
        let path = entry.unwrap_or_else(|error| panic!("{error}")).path();
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        if !name.ends_with(".sacm.xmi")
            || text.contains("isAbstract=\"true\"")
            || text.contains(BALL)
        {
            continue;
        }
        let document = sample(&name);
        let found: Vec<Rule> = check(&document, &view(&document, "en"))
            .into_iter()
            .map(|finding| finding.rule)
            .filter(|rule| pattern_rules.contains(rule))
            .collect();
        assert!(found.is_empty(), "{name}: {found:?}");
        checked += 1;
    }
    assert!(checked > 10, "only {checked} samples");
}

#[test]
fn an_uninstantiated_node_is_pattern_notation() {
    let found = findings(&[
        goal("g"),
        pattern("Claim", "pt", true, &[], &[]),
        inference("i", "pt", "g"),
        // Concrete, with nothing of a pattern: nothing.
        goal("plain"),
        inference("i2", "plain", "g"),
    ]);
    assert_eq!(found, [finding(Rule::PatternNotation, &["pt"], None)]);
}

#[test]
fn a_ball_on_an_uninstantiated_node_is_only_pattern_notation() {
    // As this editor writes it (W55, W56): the element abstract, its label a
    // constraint the label tag names. Once per node, mark and ball together.
    let found = findings(&[
        goal("g"),
        pattern(
            "Claim",
            "pt",
            true,
            &[("ic_p", "one per hazard")],
            &[("tv_p", BALL, "many"), ("tv_p_label", LABEL, "ic_p")],
        ),
        inference("i", "pt", "g"),
        reference("ctx"),
        pattern(
            "ArtifactReference",
            "o",
            true,
            &[],
            &[("tv_o", BALL, "optional")],
        ),
        context("x", "o", "g"),
    ]);
    assert_eq!(
        found,
        [
            finding(Rule::PatternNotation, &["pt"], None),
            finding(Rule::PatternNotation, &["o"], None),
        ]
    );
}

#[test]
fn a_ball_on_a_node_that_is_not_uninstantiated_is_reported() {
    let found = findings(&[
        goal("g"),
        pattern("Claim", "solid", false, &[], &[("tv_s", BALL, "many")]),
        pattern("Claim", "hollow", false, &[], &[("tv_h", BALL, "optional")]),
        element(
            "AssertedInference",
            "i",
            r#" source="solid hollow" target="g""#,
            "",
        ),
        // A tag no line reaches draws no ball (AF-VIEW-016): no finding of
        // a ball, nor any of pattern notation, as the element is concrete.
        pattern("Claim", "alone", false, &[], &[("tv_a", BALL, "many")]),
    ]);
    assert_eq!(
        found,
        [
            finding(Rule::PatternNotation, &["solid"], None),
            finding(Rule::PatternNotation, &["hollow"], None),
            finding(Rule::BallOnInstantiated, &["g", "solid"], Some("i")),
            finding(Rule::BallOnInstantiated, &["g", "hollow"], Some("i")),
        ]
    );
}

#[test]
fn a_label_on_a_hollow_ball_is_reported() {
    let found = findings(&[
        goal("g"),
        pattern(
            "Claim",
            "hollow",
            true,
            &[("ic_h", "one per hazard")],
            &[("tv_h", BALL, "optional"), ("tv_h_label", LABEL, "ic_h")],
        ),
        // The same label on a solid ball is its label.
        pattern(
            "Claim",
            "solid",
            true,
            &[("ic_s", "one per hazard")],
            &[("tv_s", BALL, "many"), ("tv_s_label", LABEL, "ic_s")],
        ),
        // A label tag naming no constraint of the element is no label: the
        // view's AF-VIEW-018 says it is not drawn.
        pattern(
            "Claim",
            "dangling",
            true,
            &[],
            &[("tv_d", BALL, "optional"), ("tv_d_label", LABEL, "ic_s")],
        ),
        // A constraint no label tag names is the element's own rule (PT5).
        pattern(
            "Claim",
            "ruled",
            true,
            &[("ic_r", "a rule of its own")],
            &[("tv_r", BALL, "optional")],
        ),
        element(
            "AssertedInference",
            "i",
            r#" source="hollow solid dangling ruled" target="g""#,
            "",
        ),
    ]);
    let pattern_notation: Vec<Finding> = ["hollow", "solid", "dangling", "ruled"]
        .iter()
        .map(|id| finding(Rule::PatternNotation, &[id], None))
        .collect();
    assert_eq!(found[..4], pattern_notation[..]);
    assert_eq!(
        found[4..],
        [finding(
            Rule::LabelOnHollowBall,
            &["g", "hollow"],
            Some("i")
        )]
    );
}

#[test]
fn a_neutral_node_is_not_pattern_notation() {
    // A cited Claim is drawn neutral (R12): nothing is reported there, even
    // abstract, even with a ball.
    let found = findings(&[
        goal("g"),
        element(
            "Claim",
            "cited",
            r#" isAbstract="true" isCitation="true""#,
            r#"<taggedValue xmi:id="tv_c"><key><value content="assuranceForge.gsn.multiplicity"/></key><content><value content="optional"/></content></taggedValue>"#,
        ),
        inference("i", "cited", "g"),
    ]);
    assert_eq!(found, []);
}

#[test]
fn a_ball_below_a_neutral_node_is_still_checked() {
    // The ball is on the lower end (PT2): a node of no known kind above it
    // (a cited Claim, R12) does not keep a concrete Claim below from being
    // reported, as AF-GSN-011 reports it.
    let found = findings(&[
        element("Claim", "cited", r#" isCitation="true""#, ""),
        pattern("Claim", "concrete", false, &[], &[("tv", BALL, "many")]),
        inference("i", "concrete", "cited"),
    ]);
    assert!(found.contains(&Finding {
        rule: Rule::PatternNotation,
        nodes: vec!["concrete".to_owned()],
        relationship: None,
    }));
    assert!(
        found.contains(&Finding {
            rule: Rule::BallOnInstantiated,
            nodes: vec!["cited".to_owned(), "concrete".to_owned()],
            relationship: Some("i".to_owned()),
        }),
        "{found:?}"
    );
}

#[test]
fn another_tools_multiplicity_is_reported_as_the_view_draws_it() {
    // Each check against what the view draws of multiplicity another tool
    // wrote (`multiplicity.sacm.xmi`, R18): a ball on a concrete element,
    // and a label on a hollow ball, each a warning; every pattern element
    // once. A tag the view does not draw is not a ball here.
    let document = sample("multiplicity.sacm.xmi");
    let found: Vec<(Rule, Vec<String>, Option<String>)> = check(&document, &view(&document, "en"))
        .into_iter()
        .map(|finding| (finding.rule, finding.nodes, finding.relationship))
        .collect();
    let owned = |ids: &[&str]| ids.iter().map(|id| (*id).to_owned()).collect::<Vec<_>>();
    let mut wanted: Vec<(Rule, Vec<String>, Option<String>)> = [
        "Many",
        "Unlabelled",
        "Optional",
        "Twice",
        "Concrete",
        "Context",
        "Unknown",
        "Disagree",
        "Alone",
        "Cited",
        "Shared",
        "TwoLabels",
        "OptionalLabelled",
        "Elsewhere",
        "NoBall",
        "Blank",
    ]
    .iter()
    .map(|id| (Rule::PatternNotation, owned(&[id]), None))
    .collect();
    wanted.push((
        Rule::BallOnInstantiated,
        owned(&["G1", "Concrete"]),
        Some("I1".to_owned()),
    ));
    wanted.push((
        Rule::LabelOnHollowBall,
        owned(&["G1", "OptionalLabelled"]),
        Some("I1".to_owned()),
    ));
    assert_eq!(found, wanted);
}
