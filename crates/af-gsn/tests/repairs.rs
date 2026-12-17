//! The repairs a GSN problem offers (F1 of
//! `docs/roadmap/milestone-2-repair.md`): each rule has its repair, and a
//! repair offered clears the problem it was offered for, adds no error, and
//! leaves the file valid.

use af_gsn::commands::{
    AddError, Line, Refusal, Repair, TextField, clear_away_text, fold_strategy, line_removable,
    line_removal, remove, remove_line, renumber, repair_join, repairs, set_ball, set_text,
    set_undeveloped, set_uninstantiated,
};
use af_gsn::view::{MultiplicityKind, view};
use af_gsn::wellformed::{Finding, Rule, check};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

const SAMPLES: [&str; 13] = [
    "assurance-forge-example.sacm.xmi",
    "sacm_example_core_argument.sacm.xmi",
    "sample.sacm.xmi",
    "open-autonomy-safety-case.updated.v2.sacm.xmi",
    "oasc-ja.sacm.xmi",
    "safety-case-sanitized-strict.sacm.xmi",
    "challenges.sacm.xmi",
    "acps.sacm.xmi",
    "gallery-roots-and-cycle.sacm.xmi",
    "gallery-shared-support.sacm.xmi",
    // Patterns, and multiplicity as another tool may write it (AF-GSN-011
    // to 013).
    "pattern.sacm.xmi",
    "multiplicity.sacm.xmi",
    // Away elements, modules and contracts (AF-GSN-014 to 019, #1365).
    "modular-checks.sacm.xmi",
];

fn read(bytes: &[u8]) -> Document {
    match xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => output.document().clone(),
        Err(error) => panic!("setup: a strict read refused the file: {error:?}"),
    }
}

fn sample(name: &str) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    read(&bytes)
}

/// An AssuranceCasePackage holding one ArgumentPackage with `body`.
fn case(body: &[String]) -> Document {
    file("", body)
}

/// The same, a pattern file (TP2): its root package abstract.
fn pattern(body: &[String]) -> Document {
    file(r#" isAbstract="true""#, body)
}

fn file(root: &str, body: &[String]) -> Document {
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case"{root}>
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    {}
  </argumentPackage>
</sacm:AssuranceCasePackage>"#,
        body.concat()
    );
    read(text.as_bytes())
}

fn element(kind: &str, id: &str, attributes: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"{attributes}><name content="{id}"/></argumentElement>"#
    )
}

fn goal(id: &str) -> String {
    element("Claim", id, "")
}

/// The one finding of `rule` in `document`.
fn finding(document: &Document, rule: Rule) -> Finding {
    let found: Vec<Finding> = check(document, &view(document, "en"))
        .into_iter()
        .filter(|finding| finding.rule == rule)
        .collect();
    match found.as_slice() {
        [one] => one.clone(),
        other => panic!("setup: {} findings of {rule:?}: {other:?}", other.len()),
    }
}

/// Makes `repair`, which must be offered.
fn make(document: &mut Document, repair: &Repair) {
    let now = view(document, "en");
    let made = match repair {
        Repair::MakeContext {
            element,
            relationship,
            ..
        } => repair_join(document, &now, element, relationship).map(|_| ()),
        Repair::RemoveLine {
            relationship,
            from,
            to,
            refusal: None,
            ..
        } => remove_line(
            document,
            &now,
            Line {
                relationship,
                from,
                to,
            },
        )
        .map(|_| ()),
        Repair::ClearUndeveloped {
            element,
            refusal: None,
        } => set_undeveloped(document, &now, element, false).map(|_| ()),
        Repair::Renumber {
            nodes,
            refusal: None,
            ..
        } => renumber(document, &now, nodes).map(|_| ()),
        Repair::FoldStrategy {
            strategy,
            refusal: None,
            ..
        } => fold_strategy(document, &now, strategy).map(|_| ()),
        Repair::MarkUninstantiated {
            element,
            refusal: None,
        } => set_uninstantiated(document, &now, element, true).map(|_| ()),
        Repair::RemoveLabel {
            relationship,
            from,
            to,
            refusal: None,
            ..
        } => set_ball(
            document,
            &now,
            Line {
                relationship,
                from,
                to,
            },
            Some(MultiplicityKind::Optional),
        )
        .map(|_| ()),
        Repair::RemoveBall {
            relationship,
            from,
            to,
            refusal: None,
            ..
        } => set_ball(
            document,
            &now,
            Line {
                relationship,
                from,
                to,
            },
            None,
        )
        .map(|_| ()),
        Repair::RemoveAway {
            element,
            refusal: None,
        } => remove(document, &now, element).map(|_| ()),
        Repair::ClearLabel {
            element,
            refusal: None,
        } => set_text(
            document,
            &now,
            element,
            TextField::MultiplicityLabel,
            "",
            "en",
        )
        .map(|_| ()),
        Repair::ClearAwayText {
            element,
            refusal: None,
        } => clear_away_text(document, &now, element).map(|_| ()),
        refused => panic!("{refused:?} is not offered"),
    };
    made.unwrap_or_else(|error| panic!("{repair:?}: {error}"));
}

/// Each repair `rule`'s one finding offers clears it, adds no error, and
/// leaves the file valid.
fn clears(document: &Document, rule: Rule) -> Vec<Repair> {
    let reported = finding(document, rule);
    let offered = repairs(document, &view(document, "en"), &reported);
    assert!(!offered.is_empty(), "{rule:?}: no repair");
    for repair in &offered {
        let mut repaired = document.clone();
        make(&mut repaired, repair);
        let after = check(&repaired, &view(&repaired, "en"));
        assert!(
            !after.contains(&reported),
            "{repair:?}: {reported:?} is still reported"
        );
        assert!(
            after.iter().all(|found| !found.rule.is_error()),
            "{repair:?}: {after:?}"
        );
        assert!(
            sacm::validation::validate(&repaired).is_empty(),
            "{repair:?}"
        );
        assert!(
            xmi::write(&repaired, &WriteOptions::default()).is_ok(),
            "{repair:?}"
        );
    }
    offered
}

fn removes(relationship: &str, from: &str, to: &str) -> Repair {
    Repair::RemoveLine {
        relationship: relationship.to_owned(),
        from: from.to_owned(),
        to: to.to_owned(),
        refusal: None,
        held: None,
    }
}

#[test]
fn af_gsn_001_a_cycle_offers_each_of_its_lines() {
    // c supports a from outside the cycle: its line is not offered.
    let document = case(&[
        goal("a"),
        goal("b"),
        goal("c"),
        element("AssertedInference", "i1", r#" source="b" target="a""#),
        element("AssertedInference", "i2", r#" source="a" target="b""#),
        element("AssertedInference", "i3", r#" source="c" target="a""#),
    ]);
    assert_eq!(
        clears(&document, Rule::Cycle),
        [removes("i1", "a", "b"), removes("i2", "b", "a")]
    );
    // A goal that supports itself: its one line.
    let itself = case(&[
        goal("a"),
        element("AssertedInference", "i", r#" source="a" target="a""#),
    ]);
    assert_eq!(clears(&itself, Rule::Cycle), [removes("i", "a", "a")]);
}

#[test]
fn af_gsn_001_a_line_whose_removal_leaves_the_circle_is_not_offered() {
    // a, b and c support each other in a circle, a -> b -> c -> a, and a
    // also supports c: without the line from a to c the circle stays.
    // Without another, the problem changes: a and c still support each
    // other, a smaller circle reported as a problem of its own.
    let document = case(&[
        goal("a"),
        goal("b"),
        goal("c"),
        element("AssertedInference", "i1", r#" source="b" target="a""#),
        element("AssertedInference", "i2", r#" source="c" target="b""#),
        element("AssertedInference", "i3", r#" source="a" target="c""#),
        element("AssertedInference", "i4", r#" source="c" target="a""#),
    ]);
    let reported = finding(&document, Rule::Cycle);
    let offered = repairs(&document, &view(&document, "en"), &reported);
    assert_eq!(
        offered,
        [
            removes("i1", "a", "b"),
            removes("i2", "b", "c"),
            removes("i3", "c", "a"),
        ]
    );
    for repair in &offered {
        let mut repaired = document.clone();
        make(&mut repaired, repair);
        let after = check(&repaired, &view(&repaired, "en"));
        assert!(!after.contains(&reported), "{repair:?}: still reported");
    }
}

#[test]
fn af_gsn_002_a_supported_leaf_loses_the_line() {
    let document = case(&[
        goal("g"),
        element("Claim", "a", r#" assertionDeclaration="assumed""#),
        element("AssertedInference", "i", r#" source="g" target="a""#),
    ]);
    assert_eq!(
        clears(&document, Rule::LeafSupported),
        [removes("i", "a", "g")]
    );
}

#[test]
fn af_gsn_003_context_of_a_leaf_is_removed() {
    let document = case(&[
        element("Claim", "a", r#" assertionDeclaration="assumed""#),
        element("Claim", "j", r#" assertionDeclaration="axiomatic""#),
        element("AssertedContext", "x", r#" source="j" target="a""#),
    ]);
    assert_eq!(
        clears(&document, Rule::LeafHasContext),
        [removes("x", "a", "j")]
    );
}

#[test]
fn af_gsn_004_is_joined_as_context_or_under_a_strategy_loses_its_line() {
    let plain = case(&[
        goal("g"),
        element("Claim", "a", r#" assertionDeclaration="assumed""#),
        element("AssertedInference", "i", r#" source="a" target="g""#),
    ]);
    assert_eq!(
        clears(&plain, Rule::ContextualSupports),
        [Repair::MakeContext {
            element: "a".to_owned(),
            relationship: "i".to_owned(),
            described: Vec::new(),
        }]
    );
    // U7: W27 does not say whether it is context of the Strategy or of its Goal.
    let under = case(&[
        goal("g"),
        goal("sub"),
        element("Claim", "a", r#" assertionDeclaration="assumed""#),
        element("ArgumentReasoning", "s", ""),
        element(
            "AssertedInference",
            "i",
            r#" source="sub a" target="g" reasoning="s""#,
        ),
    ]);
    assert_eq!(
        clears(&under, Rule::ContextualSupports),
        [removes("i", "s", "a")]
    );
}

#[test]
fn af_gsn_005_a_goal_given_as_context_loses_the_line() {
    let document = case(&[
        goal("g"),
        goal("h"),
        element("AssertedContext", "x", r#" source="h" target="g""#),
    ]);
    assert_eq!(
        clears(&document, Rule::NotContextual),
        [removes("x", "g", "h")]
    );
}

#[test]
fn af_gsn_006_a_strategy_supported_by_a_strategy_loses_the_line() {
    let document = case(&[
        goal("g"),
        goal("sub"),
        element("ArgumentReasoning", "s", ""),
        element("ArgumentReasoning", "s2", ""),
        element(
            "AssertedInference",
            "i",
            r#" source="sub s2" target="g" reasoning="s""#,
        ),
    ]);
    assert_eq!(
        clears(&document, Rule::StrategySupportedByNonGoal),
        [removes("i", "s", "s2")]
    );
}

#[test]
fn af_gsn_010_a_stale_mark_is_cleared() {
    let document = case(&[
        element("Claim", "g", r#" assertionDeclaration="needsSupport""#),
        goal("sub"),
        element("AssertedInference", "i", r#" source="sub" target="g""#),
    ]);
    assert_eq!(
        clears(&document, Rule::UndevelopedSupported),
        [Repair::ClearUndeveloped {
            element: "g".to_owned(),
            refusal: None,
        }]
    );
}

/// An element with `body` inside it, after its name.
fn with_body(kind: &str, id: &str, attributes: &str, body: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"{attributes}><name content="{id}"/>{body}</argumentElement>"#
    )
}

/// A multiplicity tag `value` on an element, with id `tag`.
fn ball(tag: &str, value: &str) -> String {
    format!(
        r#"<taggedValue xmi:id="{tag}"><key><value content="assuranceForge.gsn.multiplicity"/></key><content><value content="{value}"/></content></taggedValue>"#
    )
}

#[test]
fn af_gsn_011_pattern_notation_has_no_repair() {
    // Instantiating would repair it, which no command does (PT13).
    let document = case(&[
        goal("g"),
        element("Claim", "pattern", r#" isAbstract="true""#),
        element("AssertedInference", "i", r#" source="pattern" target="g""#),
    ]);
    let reported = finding(&document, Rule::PatternNotation);
    assert!(repairs(&document, &view(&document, "en"), &reported).is_empty());
}

#[test]
fn af_gsn_012_the_node_below_a_ball_is_marked_uninstantiated() {
    let document = pattern(&[
        goal("g"),
        with_body("Claim", "concrete", "", &ball("tv", "many")),
        element("AssertedInference", "i", r#" source="concrete" target="g""#),
    ]);
    assert_eq!(
        clears(&document, Rule::BallOnInstantiated),
        [Repair::MarkUninstantiated {
            element: "concrete".to_owned(),
            refusal: None,
        }]
    );
    // An instance of a pattern element is not marked (AF-EDIT-052): the
    // repair is offered with why.
    let instance = pattern(&[
        goal("g"),
        element("Claim", "form", r#" isAbstract="true""#),
        with_body(
            "Claim",
            "instance",
            r#" abstractForm="form""#,
            &ball("tv", "many"),
        ),
        element("AssertedInference", "i", r#" source="instance" target="g""#),
    ]);
    let reported = finding(&instance, Rule::BallOnInstantiated);
    assert_eq!(
        repairs(&instance, &view(&instance, "en"), &reported),
        [Repair::MarkUninstantiated {
            element: "instance".to_owned(),
            refusal: Some(Refusal::InstanceOfPattern),
        }]
    );
}

#[test]
fn af_gsn_013_a_hollow_balls_label_is_removed() {
    let body = format!(
        r#"<implementationConstraint xmi:id="ic"><content><value lang="en" content="one per hazard"/></content></implementationConstraint>{}<taggedValue xmi:id="tv_label"><key><value content="assuranceForge.gsn.multiplicity.label"/></key><content><value content="ic"/></content></taggedValue>"#,
        ball("tv", "optional")
    );
    let document = pattern(&[
        goal("g"),
        with_body("Claim", "hollow", r#" isAbstract="true""#, &body),
        element("AssertedInference", "i", r#" source="hollow" target="g""#),
    ]);
    assert_eq!(
        clears(&document, Rule::LabelOnHollowBall),
        [Repair::RemoveLabel {
            relationship: "i".to_owned(),
            from: "g".to_owned(),
            to: "hollow".to_owned(),
            marks: false,
            refusal: None,
        }]
    );
    // The ball stays, and the element's mark: only the label went.
    let mut repaired = document.clone();
    make(
        &mut repaired,
        &Repair::RemoveLabel {
            relationship: "i".to_owned(),
            from: "g".to_owned(),
            to: "hollow".to_owned(),
            marks: false,
            refusal: None,
        },
    );
    let after = view(&repaired, "en");
    let line = after.edges.iter().find(|edge| edge.to == "hollow");
    assert_eq!(
        line.and_then(|edge| edge.multiplicity.as_ref())
            .map(|ball| (ball.kind, ball.label.clone())),
        Some((MultiplicityKind::Optional, None))
    );
    assert!(repaired.get("ic").is_none());
    assert!(
        repaired
            .get("hollow")
            .is_some_and(|element| element.is_abstract())
    );
}

#[test]
fn af_gsn_013_on_a_node_not_yet_uninstantiated_says_the_repair_marks_it() {
    // Another tool's hollow ball with a label, on a Claim it did not mark:
    // AF-GSN-012 and 013 both. Setting the hollow ball again marks it too
    // (PT6), and the repair says so before it is made.
    let body = format!(
        r#"<implementationConstraint xmi:id="ic"><content><value lang="en" content="one per hazard"/></content></implementationConstraint>{}<taggedValue xmi:id="tv_label"><key><value content="assuranceForge.gsn.multiplicity.label"/></key><content><value content="ic"/></content></taggedValue>"#,
        ball("tv", "optional")
    );
    let document = pattern(&[
        goal("g"),
        with_body("Claim", "hollow", "", &body),
        element("AssertedInference", "i", r#" source="hollow" target="g""#),
    ]);
    let offered = clears(&document, Rule::LabelOnHollowBall);
    assert_eq!(
        offered,
        [Repair::RemoveLabel {
            relationship: "i".to_owned(),
            from: "g".to_owned(),
            to: "hollow".to_owned(),
            marks: true,
            refusal: None,
        }]
    );
    let mut repaired = document.clone();
    make(&mut repaired, &offered[0]);
    assert!(
        repaired
            .get("hollow")
            .is_some_and(|element| element.is_abstract())
    );
}

#[test]
fn a_line_that_cannot_go_is_offered_with_why() {
    // The Goal g is given as context of h (AF-GSN-005), and that line is
    // challenged: its removal is offered, refused, with why (AF-EDIT-038).
    let document = case(&[
        goal("g"),
        goal("h"),
        goal("k"),
        element("AssertedContext", "x", r#" source="g" target="h""#),
        element(
            "AssertedInference",
            "ch",
            r#" source="k" target="x" isCounter="true""#,
        ),
    ]);
    let reported = finding(&document, Rule::NotContextual);
    assert_eq!(
        repairs(&document, &view(&document, "en"), &reported),
        [Repair::RemoveLine {
            relationship: "x".to_owned(),
            from: "h".to_owned(),
            to: "g".to_owned(),
            refusal: Some(Refusal::LineChallenged),
            held: None,
        }]
    );
}

/// An element `id` of `kind` with the identifier `identifier` (T1).
fn identified(kind: &str, id: &str, identifier: &str, attributes: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"{attributes}><name content="{id}"/><taggedValue xmi:id="t{id}"><key><value content="assuranceForge.gsn.identifier"/></key><content><value content="{identifier}"/></content></taggedValue></argumentElement>"#
    )
}

#[test]
fn af_gsn_009_the_first_keeps_the_identifier_and_the_others_are_renumbered() {
    // G1 three times, and G4 taken already: the others get G5 and G6.
    let document = case(&[
        identified("Claim", "a", "G1", ""),
        identified("Claim", "b", "G1", ""),
        identified("Claim", "c", "G1", ""),
        identified("Claim", "d", "G4", ""),
    ]);
    let offered = clears(&document, Rule::DuplicateIdentifier);
    assert_eq!(
        offered,
        [Repair::Renumber {
            nodes: vec!["a".to_owned(), "b".to_owned(), "c".to_owned()],
            given: vec![
                ("b".to_owned(), "G5".to_owned()),
                ("c".to_owned(), "G6".to_owned()),
            ],
            refusal: None,
        }]
    );
    let mut repaired = document.clone();
    make(&mut repaired, &offered[0]);
    let identifiers: Vec<(String, String)> = view(&repaired, "en")
        .nodes
        .iter()
        .map(|node| (node.id.clone(), node.identifier.clone()))
        .collect();
    assert_eq!(
        identifiers,
        [
            ("a".to_owned(), "G1".to_owned()),
            ("b".to_owned(), "G5".to_owned()),
            ("c".to_owned(), "G6".to_owned()),
            ("d".to_owned(), "G4".to_owned()),
        ]
    );
}

#[test]
fn w38_a_node_keeps_the_prefix_of_its_identifier_or_takes_its_kinds() {
    // The file's own scheme stays: cl_sub_ for cl_sub_1. An identifier that
    // ends in no digits, or is only digits, takes the kind's prefix (W10).
    for (shared, kind, attributes, wanted) in [
        ("cl_sub_1", "Claim", "", "cl_sub_2"),
        ("TopGoal", "Claim", "", "G1"),
        ("7", "Claim", r#" assertionDeclaration="assumed""#, "A1"),
        ("Sn3", "ArtifactReference", "", "Sn4"),
    ] {
        let mut body = vec![
            identified(kind, "a", shared, attributes),
            identified(kind, "b", shared, attributes),
        ];
        if kind == "ArtifactReference" {
            // Drawn as Solutions by their evidence (R9).
            body.push(element("Claim", "g", ""));
            body.push(element(
                "AssertedEvidence",
                "e",
                r#" source="a b" target="g""#,
            ));
        }
        let document = case(&body);
        let reported = finding(&document, Rule::DuplicateIdentifier);
        let offered = repairs(&document, &view(&document, "en"), &reported);
        let Some(Repair::Renumber { given, .. }) = offered.first() else {
            panic!("{shared}: {offered:?}");
        };
        assert_eq!(given, &[("b".to_owned(), wanted.to_owned())], "{shared}");
    }
}

#[test]
fn w38_only_the_nodes_that_share_it_each_once_are_renumbered() {
    let document = case(&[
        identified("Claim", "a", "G1", ""),
        identified("Claim", "b", "G1", ""),
        identified("Claim", "c", "G1", ""),
    ]);
    let shown = view(&document, "en");
    for nodes in [
        // The first twice: it would lose the identifier it keeps.
        vec!["a", "a"],
        // One left out: the problem would stay.
        vec!["a", "b"],
        // Out of order.
        vec!["b", "a", "c"],
    ] {
        let nodes: Vec<String> = nodes.into_iter().map(str::to_owned).collect();
        let mut edited = document.clone();
        assert!(
            matches!(
                renumber(&mut edited, &shown, &nodes),
                Err(AddError::Refused(Refusal::NothingToRenumber))
            ),
            "{nodes:?}"
        );
        assert!(edited == document, "{nodes:?}");
    }
}

#[test]
fn w38_an_identifier_with_space_around_it_is_renumbered_as_w15_sets_it() {
    // " G1" twice, and G2 taken: W15 sets the new one without the space.
    let document = case(&[
        identified("Claim", "a", " G1", ""),
        identified("Claim", "b", " G1", ""),
        identified("Claim", "c", "G2", ""),
    ]);
    let offered = clears(&document, Rule::DuplicateIdentifier);
    let Some(Repair::Renumber { given, .. }) = offered.first() else {
        panic!("{offered:?}");
    };
    assert_eq!(given, &[("b".to_owned(), "G3".to_owned())]);
}

#[test]
fn w38_nodes_that_no_longer_share_an_identifier_are_not_renumbered() {
    let document = case(&[
        identified("Claim", "a", "G1", ""),
        identified("Claim", "b", "G2", ""),
    ]);
    let shown = view(&document, "en");
    let mut edited = document.clone();
    let nodes = ["a".to_owned(), "b".to_owned()];
    assert!(matches!(
        renumber(&mut edited, &shown, &nodes),
        Err(AddError::Refused(Refusal::NothingToRenumber))
    ));
    assert!(edited == document);
    assert!(matches!(
        renumber(&mut edited, &shown, &nodes[..1]),
        Err(AddError::Refused(Refusal::NothingToRenumber))
    ));
}

#[test]
fn a_strategy_with_no_goal_offers_no_repair() {
    // AF-GSN-008: the file does not say which Goal it reasons for.
    let document = case(&[element("ArgumentReasoning", "alone", "")]);
    let shown = view(&document, "en");
    let found = check(&document, &shown);
    assert!(
        found
            .iter()
            .any(|finding| finding.rule == Rule::StrategyUnsupported),
        "setup: {found:?}"
    );
    for finding in &found {
        assert!(repairs(&document, &shown, finding).is_empty());
    }
}

/// Every finding of every sample: each repair offered clears it, adds no
/// error, and leaves the file valid; one not offered says why.
/// #1365: removing the line from the away goal to C1 would draw C1, an
/// `ArtifactReference` that is a Context only by that line, as another
/// kind (AF-EDIT-037). The repair is shown with that refusal, as the
/// command gives it, not offered and then refused.
#[test]
fn issue_1365_a_line_removal_that_changes_a_kind_is_not_offered() {
    let document = sample("modular-checks.sacm.xmi");
    let drawn = view(&document, "en");
    let finding = check(&document, &drawn)
        .into_iter()
        .find(|finding| {
            finding.rule == Rule::AwayDeveloped
                && finding.relationship.as_deref() == Some("ctx_developed")
        })
        .expect("setup: AF-GSN-014 at the line from away_goal to C1");
    let offered = repairs(&document, &drawn, &finding);
    let line = Line {
        relationship: "ctx_developed",
        from: "away_goal",
        to: "C1",
    };
    let mut made = document.clone();
    let command = remove_line(&mut made, &drawn, line).err();
    assert!(
        matches!(command, Some(AddError::Refused(Refusal::KindFromLine))),
        "setup: the command refuses with AF-EDIT-037, {command:?}"
    );
    assert!(
        offered.iter().any(|repair| matches!(
            repair,
            Repair::RemoveLine {
                relationship,
                refusal: Some(Refusal::KindFromLine),
                ..
            } if relationship == "ctx_developed"
        )),
        "the repair is shown refused as its command refuses it: {offered:?}"
    );
}

/// A Claim tagged `key` = `value`, with no name: R16's placeholder or
/// R17's description, as the editor makes them.
fn tagged(id: &str, key: &str, value: &str, attributes: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="{id}"{attributes}><taggedValue xmi:id="tv_{id}"><key><value content="{key}"/></key><content><value content="{value}"/></content></taggedValue></argumentElement>"#
    )
}

/// R16 (#1365): taking G2 out of the inference leaves P, a placeholder, as
/// its one source, which the view then no longer draws.
fn placeholder_left() -> Document {
    case(&[
        goal("G1"),
        element("ArgumentReasoning", "S1", ""),
        goal("G2"),
        tagged("P", "assuranceForge.gsn.placeholder", "subGoal", ""),
        element(
            "AssertedInference",
            "I1",
            r#" source="G2 P" target="G1" reasoning="S1""#,
        ),
    ])
}

/// R17 (#1365): D, tagged as an ACP's description, is the description of
/// the ACP on I1 and supports G3 too, so it is drawn as a Goal; without
/// the line to G3 it is a description only, not drawn.
fn description_left() -> Document {
    case(&[
        goal("G1"),
        element("ArgumentReasoning", "S1", ""),
        goal("G2"),
        goal("G3"),
        tagged("D", "assuranceForge.gsn.acp", "description", ""),
        element(
            "AssertedInference",
            "I1",
            r#" source="G2" target="G1" reasoning="S1" metaClaim="D""#,
        ),
        element("AssertedInference", "I2", r#" source="D" target="G3""#),
    ])
}

/// #1365: the offer's check (`line_removable`) refuses what the command
/// refuses, a removal that would stop drawing a node (AF-EDIT-015) by
/// R16 or R17, as for one that would draw it as another kind.
#[test]
fn issue_1365_a_line_removal_that_stops_drawing_a_node_is_not_offered() {
    for (document, line) in [
        (
            placeholder_left(),
            Line {
                relationship: "I1",
                from: "S1",
                to: "G2",
            },
        ),
        (
            description_left(),
            Line {
                relationship: "I2",
                from: "G3",
                to: "D",
            },
        ),
    ] {
        let drawn = view(&document, "en");
        assert!(
            drawn.nodes.iter().any(|node| node.id == line.to)
                && drawn
                    .edges
                    .iter()
                    .any(|edge| edge.relationship == line.relationship),
            "setup: {line:?} drawn"
        );
        assert_eq!(
            line_removal(&document, &drawn, line).err(),
            Some(Refusal::Entangled),
            "setup: the command refuses {line:?}"
        );
        assert_eq!(
            line_removable(&document, &drawn, line),
            Err(Refusal::Entangled),
            "{line:?}"
        );
    }
}

/// #1365: on every sample, and on the cases above, the offer's check and
/// the command agree on every line the view draws.
#[test]
fn issue_1365_the_offer_and_the_command_agree_on_every_line() {
    let mut documents: Vec<(String, Document)> = SAMPLES
        .iter()
        .map(|name| ((*name).to_owned(), sample(name)))
        .collect();
    documents.push(("placeholder_left".to_owned(), placeholder_left()));
    documents.push(("description_left".to_owned(), description_left()));
    let mut asked = 0;
    for (name, document) in &documents {
        let drawn = view(document, "en");
        for edge in &drawn.edges {
            let line = Line {
                relationship: &edge.relationship,
                from: &edge.from,
                to: &edge.to,
            };
            assert_eq!(
                line_removable(document, &drawn, line),
                line_removal(document, &drawn, line).map(|_| ()),
                "{name} {line:?}"
            );
            asked += 1;
        }
    }
    assert!(asked > 100, "only {asked} lines");
}

#[test]
fn every_repair_offered_on_the_samples_clears_its_problem() {
    let mut made = 0;
    for name in SAMPLES {
        let document = sample(name);
        let before = view(&document, "en");
        let diagnostics = sacm::validation::validate(&document).len();
        let before_findings = check(&document, &before);
        for reported in before_findings.clone() {
            for repair in repairs(&document, &before, &reported) {
                let what = format!("{name} {repair:?}");
                let offered = match &repair {
                    Repair::RemoveLine { refusal, .. }
                    | Repair::ClearUndeveloped { refusal, .. }
                    | Repair::Renumber { refusal, .. }
                    | Repair::FoldStrategy { refusal, .. }
                    | Repair::MarkUninstantiated { refusal, .. }
                    | Repair::RemoveLabel { refusal, .. }
                    | Repair::RemoveBall { refusal, .. }
                    | Repair::ClearLabel { refusal, .. }
                    | Repair::ClearAwayText { refusal, .. }
                    | Repair::RemoveAway { refusal, .. }
                    | Repair::DeclareParameter { refusal, .. } => refusal.is_none(),
                    Repair::RemoveParameter { refusal, .. } => refusal.is_none(),
                    Repair::MakeContext { .. } => true,
                };
                if !offered {
                    continue;
                }
                let mut repaired = document.clone();
                make(&mut repaired, &repair);
                let after = check(&repaired, &view(&repaired, "en"));
                assert!(!after.contains(&reported), "{what}: still reported");
                for found in &after {
                    assert!(
                        !found.rule.is_error() || before_findings.contains(found),
                        "{what}: a new error {found:?}"
                    );
                }
                assert!(
                    sacm::validation::validate(&repaired).len() <= diagnostics,
                    "{what}: new validation diagnostics"
                );
                made += 1;
            }
        }
    }
    assert!(made >= 4, "only {made} repairs were made on the samples");
}
