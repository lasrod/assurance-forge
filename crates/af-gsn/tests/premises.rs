//! A premise added to, or taken out of, a relationship that stays, by every
//! command that does it (#937): a move (W23, W24), a connection (W50), an
//! add under a Strategy (W3) and a repair (W27). Each refuses what a removal
//! refuses (W18, #929) and W37 refuses for a line: a relationship declared
//! other than `asserted`, abstract or cited (AF-EDIT-015), challenged
//! (AF-EDIT-120 when a premise is taken out) or defeated (AF-EDIT-116). A
//! description is kept (W25), and the places offered say so.

use af_gsn::ElementKind;
use af_gsn::commands::{
    AddError, Refusal, Repair, Target, add, choices, connect_node, connect_targets, move_node,
    move_targets, repair_described, repair_join, repairable, repairs,
};
use af_gsn::view::view;
use af_gsn::wellformed::{Finding, Rule};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};

fn read(bytes: &[u8]) -> Document {
    match xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => output.document().clone(),
        Err(error) => panic!("setup: a strict read refused the file: {error:?}"),
    }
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

fn element(kind: &str, id: &str, attributes: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"{attributes}><name content="{id}"/></argumentElement>"#
    )
}

const DESCRIBED: &str = r#"<description xmi:id="d"><content><value lang="en" content="Both together"/></content></description>"#;

/// The relationship `r` with `attributes` and holding `inner`: what each
/// case below makes of it. `extra` goes in the package too.
struct Line {
    name: &'static str,
    attributes: &'static str,
    extra: String,
    /// The code it is refused with; `None` where an earlier rule refuses
    /// it: a cited relationship is drawn neutral (E9), so none of these
    /// commands takes its line (AF-EDIT-017 and others).
    refusal: Option<Refusal>,
}

impl Line {
    /// Whether `got` is the refusal expected.
    fn refuses(&self, got: Option<Refusal>) -> bool {
        match self.refusal {
            Some(expected) => got == Some(expected),
            None => got.is_some(),
        }
    }
}

/// What W37 and W18 refuse of a relationship that would gain or lose a
/// premise, and the code each is refused with; `out` when a premise is
/// taken out, where a challenge has its own code (AF-EDIT-120).
fn lines(out: bool) -> Vec<Line> {
    let declared = |name, attributes| Line {
        name,
        attributes,
        extra: String::new(),
        refusal: Some(Refusal::Entangled),
    };
    vec![
        declared("assumed", r#" assertionDeclaration="assumed""#),
        declared("axiomatic", r#" assertionDeclaration="axiomatic""#),
        declared("needsSupport", r#" assertionDeclaration="needsSupport""#),
        declared("abstract", r#" isAbstract="true""#),
        Line {
            refusal: None,
            ..declared("cited", r#" isCitation="true""#)
        },
        Line {
            name: "challenged",
            attributes: "",
            extra: [
                element("Claim", "k", ""),
                element(
                    "AssertedInference",
                    "ch",
                    r#" source="k" target="r" isCounter="true""#,
                ),
            ]
            .concat(),
            refusal: Some(if out {
                Refusal::PremiseLineChallenged
            } else {
                Refusal::Entangled
            }),
        },
        Line {
            name: "defeated",
            attributes: r#" assertionDeclaration="defeated""#,
            extra: [
                element("Claim", "k", ""),
                element(
                    "AssertedInference",
                    "ch",
                    r#" source="k" target="r" isCounter="true""#,
                ),
            ]
            .concat(),
            refusal: Some(Refusal::Defeated),
        },
    ]
}

fn sources(document: &Document, id: &str) -> Vec<String> {
    document
        .get(id)
        .map(|element| {
            element
                .sources()
                .iter()
                .map(|source| source.as_str().to_owned())
                .collect()
        })
        .unwrap_or_default()
}

/// `a` and `b` support `g` by `r` (through the Strategy `s` when
/// `strategy`), with `attributes`, holding `inner`; `c` supports `h` by
/// the plain `ic`; `g`, `h` and `x`, a Goal under nothing, are at the top.
fn argument(
    strategy: bool,
    premises: &str,
    attributes: &str,
    inner: &str,
    extra: &str,
) -> Document {
    let reasoning = if strategy { r#" reasoning="s""# } else { "" };
    case(&format!(
        r#"{}<argumentElement xmi:type="sacm:AssertedInference" xmi:id="r" source="{premises}" target="g"{reasoning}{attributes}><name content="r"/>{inner}</argumentElement>{extra}"#,
        [
            element("Claim", "g", ""),
            element("Claim", "h", ""),
            element("Claim", "a", ""),
            element("Claim", "b", ""),
            element("Claim", "c", ""),
            element("Claim", "x", ""),
            element("ArgumentReasoning", "s", ""),
            element("AssertedInference", "ic", r#" source="c" target="h""#),
        ]
        .concat()
    ))
}

#[test]
fn a_move_takes_a_premise_out_of_a_relationship_only_as_a_removal_does() {
    // #937's reproduction: `b` moved from under `g` to under `h` left `r`,
    // declared `assumed`, with `a` alone, and said nothing.
    let mut wrong: Vec<String> = Vec::new();
    for strategy in [false, true] {
        let under = if strategy { "s" } else { "g" };
        for line in lines(true) {
            let name = format!("{} (under {under})", line.name);
            let mut document = argument(strategy, "a b", line.attributes, "", &line.extra);
            let shown = view(&document, "en");
            let offered = move_targets(&document, &shown, "b").map_or_else(Some, |targets| {
                targets
                    .nodes
                    .into_iter()
                    .find(|t| t.node == "h")
                    .and_then(|target| target.refusal)
            });
            if !line.refuses(offered) {
                wrong.push(format!("{name}: offered {offered:?}"));
            }
            match move_node(&mut document, &shown, "b", Target::Node("h")) {
                Err(AddError::Refused(refusal)) if line.refuses(Some(refusal)) => {}
                other => wrong.push(format!("{name}: moved {:?}", other.err())),
            }
            if sources(&document, "r") != ["a", "b"] {
                wrong.push(format!("{name}: {:?}", sources(&document, "r")));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_move_adds_a_premise_to_a_strategys_relationship_only_when_it_is_plain() {
    let mut wrong: Vec<String> = Vec::new();
    for line in lines(false) {
        let mut document = argument(true, "a", line.attributes, "", &line.extra);
        let shown = view(&document, "en");
        let offered = move_targets(&document, &shown, "c").map_or_else(Some, |targets| {
            targets
                .nodes
                .into_iter()
                .find(|t| t.node == "s")
                .and_then(|target| target.refusal)
        });
        if !line.refuses(offered) {
            wrong.push(format!("{}: offered {offered:?}", line.name));
        }
        match move_node(&mut document, &shown, "c", Target::Node("s")) {
            Err(AddError::Refused(refusal)) if line.refuses(Some(refusal)) => {}
            other => wrong.push(format!("{}: moved {:?}", line.name, other.err())),
        }
        if sources(&document, "r") != ["a"] {
            wrong.push(format!("{}: {:?}", line.name, sources(&document, "r")));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_connection_adds_a_premise_to_a_strategys_relationship_only_when_it_is_plain() {
    let mut wrong: Vec<String> = Vec::new();
    for line in lines(false) {
        let mut document = argument(true, "a", line.attributes, "", &line.extra);
        let shown = view(&document, "en");
        let offered = connect_targets(&document, &shown, "c").map_or_else(Some, |targets| {
            targets
                .nodes
                .into_iter()
                .find(|t| t.node == "s")
                .and_then(|target| target.refusal)
        });
        if !line.refuses(offered) {
            wrong.push(format!("{}: offered {offered:?}", line.name));
        }
        match connect_node(&mut document, &shown, "c", "s") {
            Err(AddError::Refused(refusal)) if line.refuses(Some(refusal)) => {}
            other => wrong.push(format!("{}: connected {:?}", line.name, other.err())),
        }
        if sources(&document, "r") != ["a"] {
            wrong.push(format!("{}: {:?}", line.name, sources(&document, "r")));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_goal_is_added_under_a_strategy_only_when_its_relationship_is_plain() {
    // W3: a new Goal is a premise added to the Strategy's inference.
    let mut wrong: Vec<String> = Vec::new();
    for line in lines(false) {
        let mut document = argument(true, "a", line.attributes, "", &line.extra);
        let shown = view(&document, "en");
        match add(&mut document, &shown, Target::Node("s"), ElementKind::Goal) {
            Err(AddError::Refused(refusal)) if line.refuses(Some(refusal)) => {}
            other => wrong.push(format!("{}: added {:?}", line.name, other.err())),
        }
        if sources(&document, "r") != ["a"] {
            wrong.push(format!("{}: {:?}", line.name, sources(&document, "r")));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_repair_takes_an_assumption_out_of_a_relationship_only_as_a_removal_does() {
    // W27: the Assumption `a`, joined with `b` by the support line `r`,
    // which GSN does not allow it, is taken out of it to be context of `g`.
    let mut wrong: Vec<String> = Vec::new();
    for line in lines(true) {
        let mut document = case(&format!(
            r#"{}<argumentElement xmi:type="sacm:AssertedInference" xmi:id="r" source="a b" target="g"{}><name content="r"/></argumentElement>{}"#,
            [
                element("Claim", "g", ""),
                element("Claim", "a", r#" assertionDeclaration="assumed""#),
                element("Claim", "b", ""),
            ]
            .concat(),
            line.attributes,
            line.extra,
        ));
        let shown = view(&document, "en");
        let offered = repairable(&document, &shown, "a", "r");
        if !line.refuses(offered.err()) {
            wrong.push(format!("{}: offered {offered:?}", line.name));
        }
        match repair_join(&mut document, &shown, "a", "r") {
            Err(AddError::Refused(refusal)) if line.refuses(Some(refusal)) => {}
            other => wrong.push(format!("{}: repaired {:?}", line.name, other.err())),
        }
        if sources(&document, "r") != ["a", "b"] {
            wrong.push(format!("{}: {:?}", line.name, sources(&document, "r")));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    // A plain one is repaired, as before.
    let mut document = case(&format!(
        r#"{}<argumentElement xmi:type="sacm:AssertedInference" xmi:id="r" source="a b" target="g"><name content="r"/></argumentElement>"#,
        [
            element("Claim", "g", ""),
            element("Claim", "a", r#" assertionDeclaration="assumed""#),
            element("Claim", "b", ""),
        ]
        .concat(),
    ));
    let shown = view(&document, "en");
    repair_join(&mut document, &shown, "a", "r").unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(sources(&document, "r"), ["b"]);
}

#[test]
fn a_description_is_kept_and_said_where_a_premise_comes_or_goes() {
    // W25 keeps it; the places offered say which relationship keeps one,
    // as a removal lists it (#929).
    let document = argument(false, "a b", "", DESCRIBED, "");
    let shown = view(&document, "en");
    let targets = move_targets(&document, &shown, "b").unwrap_or_else(|r| panic!("{r:?}"));
    let to_h = targets.nodes.iter().find(|t| t.node == "h");
    assert_eq!(
        to_h.map(|t| t.described.clone()),
        Some(vec!["r".to_owned()])
    );
    // To the top level too, where its line is left behind.
    assert_eq!(targets.canvas, None);
    assert_eq!(targets.canvas_described, vec!["r".to_owned()]);
    let mut moved = document.clone();
    move_node(&mut moved, &shown, "b", Target::Node("h")).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(sources(&moved, "r"), ["a"]);
    assert!(
        moved
            .get("r")
            .is_some_and(|r| r.descriptions().next().is_some())
    );

    // A premise added to a Strategy's described inference, by a move or a
    // connection.
    let document = argument(true, "a", "", DESCRIBED, "");
    let shown = view(&document, "en");
    let moving = move_targets(&document, &shown, "c").unwrap_or_else(|r| panic!("{r:?}"));
    let connecting = connect_targets(&document, &shown, "c").unwrap_or_else(|r| panic!("{r:?}"));
    for (how, described) in [
        (
            "move",
            moving
                .nodes
                .iter()
                .find(|t| t.node == "s")
                .map(|t| t.described.clone()),
        ),
        (
            "connect",
            connecting
                .nodes
                .iter()
                .find(|t| t.node == "s")
                .map(|t| t.described.clone()),
        ),
    ] {
        assert_eq!(described, Some(vec!["r".to_owned()]), "{how}");
    }
    // A plain line elsewhere says nothing.
    assert!(
        moving
            .nodes
            .iter()
            .filter(|t| t.node != "s")
            .all(|t| t.described.is_empty())
    );
}

#[test]
fn a_description_is_kept_and_said_where_a_goal_is_added_or_a_context_repaired() {
    // #944: an add under a Strategy (W3) and a repair (W27) keep the
    // description too, and say so as a move does.
    let document = argument(true, "a", "", DESCRIBED, "");
    let shown = view(&document, "en");
    let goal = |document: &Document, shown| {
        choices(document, shown, Target::Node("s"))
            .into_iter()
            .find(|choice| choice.kind == ElementKind::Goal)
            .map(|choice| (choice.refusal, choice.described))
    };
    assert_eq!(goal(&document, &shown), Some((None, vec!["r".to_owned()])));
    // Nothing else under it joins `r`: a context goes beside it.
    assert!(
        choices(&document, &shown, Target::Node("s"))
            .iter()
            .filter(|choice| choice.kind != ElementKind::Goal)
            .all(|choice| choice.described.is_empty())
    );
    let mut added = document.clone();
    add(&mut added, &shown, Target::Node("s"), ElementKind::Goal).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(sources(&added, "r").len(), 2);
    assert!(
        added
            .get("r")
            .is_some_and(|r| r.descriptions().next().is_some())
    );
    // A plain inference says nothing.
    let plain = argument(true, "a", "", "", "");
    let shown = view(&plain, "en");
    assert_eq!(goal(&plain, &shown), Some((None, Vec::new())));

    // W27: the Assumption `a`, joined with `b` by the described support
    // line `r`, is taken out of it; `r` stays with `b`.
    let joined = |inner: &str, premises: &str| {
        case(&format!(
            r#"{}<argumentElement xmi:type="sacm:AssertedInference" xmi:id="r" source="{premises}" target="g"><name content="r"/>{inner}</argumentElement>"#,
            [
                element("Claim", "g", ""),
                element("Claim", "a", r#" assertionDeclaration="assumed""#),
                element("Claim", "b", ""),
            ]
            .concat(),
        ))
    };
    let document = joined(DESCRIBED, "a b");
    let shown = view(&document, "en");
    assert_eq!(
        repair_described(&document, &shown, "a", "r"),
        Ok(vec!["r".to_owned()])
    );
    let finding = Finding {
        rule: Rule::ContextualSupports,
        nodes: vec!["a".to_owned()],
        relationship: Some("r".to_owned()),
    };
    assert_eq!(
        repairs(&document, &shown, &finding),
        [Repair::MakeContext {
            element: "a".to_owned(),
            relationship: "r".to_owned(),
            described: vec!["r".to_owned()],
        }]
    );
    let mut repaired = document.clone();
    repair_join(&mut repaired, &shown, "a", "r").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(sources(&repaired, "r"), ["b"]);
    assert!(
        repaired
            .get("r")
            .is_some_and(|r| r.descriptions().next().is_some())
    );
    // Alone in it, the relationship goes, and nothing keeps a description
    // (one that holds a description is not deleted, W25); a plain one says
    // nothing.
    for (document, name) in [(joined("", "a"), "alone"), (joined("", "a b"), "plain")] {
        let shown = view(&document, "en");
        assert_eq!(
            repair_described(&document, &shown, "a", "r"),
            Ok(Vec::new()),
            "{name}"
        );
    }
}
