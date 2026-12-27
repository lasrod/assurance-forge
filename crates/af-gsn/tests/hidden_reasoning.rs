//! What refuses a removal for a `reasoning` its relationship names and the
//! diagram does not show there (W19, AF-EDIT-015) names that element and the
//! relationship: a node, what is under one, an ACP with its confidence
//! argument, and a line. A move does not refuse for it with this code. A
//! refusal for another cause names nothing.

use af_gsn::commands::{
    AddError, HeldLine, Holding, Line, Refusal, acp_removal, held_by, line_removable, line_removal,
    move_targets, removal, remove_acp, watched,
};
use af_gsn::view::view;
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};

fn case(body: &str) -> Document {
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <argumentPackage xmi:id="p"><name content="P"/>{body}</argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"))
    .into_document()
}

fn element(kind: &str, id: &str, rest: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"{rest}><name content="{id}"/></argumentElement>"#
    )
}

/// `top` supported by `g`, `g` in the context of `c`, and challenged by
/// `k`; `s` is the reasoning of the relationships `rest` gives it to.
fn argument(context: &str, challenge: &str) -> Document {
    case(
        &[
            element("Claim", "top", ""),
            element("Claim", "g", ""),
            element("Claim", "k", ""),
            element("ArtifactReference", "c", ""),
            element("ArgumentReasoning", "s", ""),
            element("AssertedInference", "i", r#" source="g" target="top""#),
            element(
                "AssertedContext",
                "x",
                &format!(r#" source="c" target="g"{context}"#),
            ),
            element(
                "AssertedInference",
                "y",
                &format!(r#" source="k" target="g" isCounter="true"{challenge}"#),
            ),
        ]
        .concat(),
    )
}

const REASONING: &str = r#" reasoning="s""#;

fn hidden(relationship: &str) -> Option<HeldLine> {
    Some(HeldLine {
        relationship: relationship.into(),
        holding: Holding::Reasoning,
        hidden: Some("s".into()),
    })
}

#[test]
fn a_node_and_what_is_under_it_name_the_reasoning() {
    // The context, the goal it is of, a goal above both, the strategy
    // itself, which is drawn on its own.
    for id in ["c", "g", "top", "s"] {
        let document = argument(REASONING, "");
        let shown = view(&document, "en");
        let (answer, held) = held_by(|| removal(&document, &shown, id));
        assert_eq!(answer.err(), Some(Refusal::Entangled), "{id}");
        assert_eq!(held, hidden("x"), "{id}");
    }
    // A challenge's (E5).
    for id in ["k", "g"] {
        let document = argument("", REASONING);
        let shown = view(&document, "en");
        let (answer, held) = held_by(|| removal(&document, &shown, id));
        assert_eq!(answer.err(), Some(Refusal::Entangled), "{id}");
        assert_eq!(held, hidden("y"), "{id}");
    }
    // With neither, the same nodes go.
    let document = argument("", "");
    let shown = view(&document, "en");
    for id in ["c", "g", "top", "k", "s"] {
        let (answer, held) = held_by(|| removal(&document, &shown, id));
        assert!(answer.is_ok(), "{id}: {answer:?}");
        assert_eq!(held, None, "{id}");
    }
}

#[test]
fn a_line_names_the_reasoning() {
    let document = argument(REASONING, "");
    let shown = view(&document, "en");
    let line = Line {
        relationship: "x",
        from: "g",
        to: "c",
    };
    let (answer, held) = held_by(|| line_removal(&document, &shown, line));
    assert_eq!(answer.err(), Some(Refusal::Entangled));
    assert_eq!(held, hidden("x"));
    // As a problem's repair asks it.
    let (answer, held) = held_by(|| line_removable(&document, &shown, line));
    assert_eq!(answer, Err(Refusal::Entangled));
    assert_eq!(held, hidden("x"));
}

#[test]
fn a_move_is_not_refused_with_this_code_for_it() {
    // A line with a reasoning is not carried: AF-EDIT-017, which names no
    // line; and one of its node's own lines does not hold a node back.
    let document = argument(REASONING, REASONING);
    let shown = view(&document, "en");
    assert_eq!(
        move_targets(&document, &shown, "c").err(),
        Some(Refusal::JoinNotMoved)
    );
    for id in ["g", "k"] {
        let targets = move_targets(&document, &shown, id)
            .unwrap_or_else(|refusal| panic!("{id}: {refusal:?}"));
        assert!(
            targets
                .nodes
                .iter()
                .all(|target| target.refusal != Some(Refusal::Entangled) && target.held.is_none()),
            "{id}: {targets:?}"
        );
    }
}

/// `line` with the ACP `a`, whose argument `own` holds beside `a`, in the
/// module `m` or in the line's own.
fn with_acp(module: bool) -> Document {
    let goal = if module {
        element("Claim", "a", "")
    } else {
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="a"><name content="a"/><taggedValue xmi:id="t"><key><value content="assuranceForge.gsn.acp"/></key><content><value content="goal"/></content></taggedValue></argumentElement>"#.to_owned()
    };
    let own = [
        goal,
        element("ArtifactReference", "c", ""),
        element("ArgumentReasoning", "s", ""),
        element(
            "AssertedContext",
            "x",
            r#" source="c" target="a" reasoning="s""#,
        ),
    ]
    .concat();
    let line = [
        element("Claim", "top", ""),
        element("Claim", "g", ""),
        element(
            "AssertedInference",
            "i",
            r#" source="g" target="top" metaClaim="a""#,
        ),
    ]
    .concat();
    if module {
        case(&format!(
            r#"{line}</argumentPackage><argumentPackage xmi:id="m"><name content="M"/>{own}"#
        ))
    } else {
        case(&format!("{line}{own}"))
    }
}

#[test]
fn an_acp_with_its_argument_names_the_reasoning() {
    for module in [true, false] {
        let mut document = with_acp(module);
        let shown = view(&document, "en");
        let plan = acp_removal(&document, &shown, "i", "a")
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
        let argument = plan.argument.unwrap_or_else(|| panic!("its argument"));
        assert_eq!(argument.package.is_some(), module, "setup");
        assert_eq!(argument.refusal, Some(Refusal::Entangled), "{module}");
        assert_eq!(argument.held, hidden("x"), "{module}");
        // Made, it is refused naming the same, as a proposal is told.
        let (answer, held) = watched(|| remove_acp(&mut document, &shown, "i", "a", true));
        assert!(
            matches!(answer, Err(AddError::Refused(Refusal::Entangled))),
            "{module}: {answer:?}"
        );
        assert_eq!(held, hidden("x"), "{module}");
        // The ACP alone goes.
        let (answer, held) = watched(|| remove_acp(&mut document, &shown, "i", "a", false));
        assert!(answer.is_ok(), "{module}: {answer:?}");
        assert_eq!(held, None, "{module}");
    }
}

#[test]
fn another_cause_names_nothing() {
    let goals = [element("Claim", "g", ""), element("Claim", "h", "")].concat();
    for (what, inside) in [
        (
            "a source in another file",
            r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="x" target="g"><source xmi:idref="h"/><source href="other.xmi#g9"/></argumentElement>"#,
        ),
        (
            "a reasoning in another file",
            r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="x" source="h" target="g"><reasoning href="other.xmi#s9"/></argumentElement>"#,
        ),
        (
            "a source held in an interface",
            r#"<argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api"><argumentElement xmi:type="sacm:Claim" xmi:id="shared" isCitation="true" citedElement="h" assertionDeclaration="asCited"/></argumentElement><argumentElement xmi:type="sacm:AssertedInference" xmi:id="x" source="h shared" target="g"/>"#,
        ),
    ] {
        let document = case(&format!("{goals}{inside}"));
        let shown = view(&document, "en");
        let (answer, held) = held_by(|| removal(&document, &shown, "g"));
        assert_eq!(answer.err(), Some(Refusal::Entangled), "{what}");
        assert_eq!(held, None, "{what}");
    }
}
