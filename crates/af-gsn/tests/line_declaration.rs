//! A line's declaration (#940): a change of premises refused for what a
//! relationship holds names that relationship (AF-EDIT-015), for a removal
//! (W18), a move (W23, W24), a connection (W50), an add under a Strategy
//! (W3) and a repair (W27); and W89 sets the declaration back to
//! `asserted`, one batch, read back strictly, after which the change is
//! made. A defeated line, and one declared `asCited`, are refused.

use af_gsn::ElementKind;
use af_gsn::commands::{
    AddError, HeldLine, Holding, Refusal, Target, TextSet, choices, clear_declaration,
    connect_targets, declaration_change, held_by, line_declaration, move_targets, removal, remove,
    repairable,
};
use af_gsn::view::view;
use sacm::model::{AssertionDeclaration, Document};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

fn strict(bytes: &[u8]) -> Document {
    let output = xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("a strict read refused it: {error:?}"));
    assert!(
        output.diagnostics().is_empty(),
        "the strict read reported {:?}",
        output.diagnostics()
    );
    output.document().clone()
}

fn bytes(document: &Document) -> String {
    xmi::write(document, &WriteOptions::default()).expect("written")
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
    strict(text.as_bytes())
}

fn element(kind: &str, id: &str, attributes: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"{attributes}><name content="{id}"/></argumentElement>"#
    )
}

const DESCRIBED: &str = r#"<description xmi:id="d"><content><value lang="en" content="Both together"/></content></description>"#;

/// `premises` support `g` by `r` (through the Strategy `s` when
/// `strategy`), with `attributes`, holding `inner`; `c` supports `h` by
/// the plain `ic`; `a` is an Assumption when `assumption`.
fn argument(strategy: bool, premises: &str, attributes: &str, inner: &str) -> Document {
    let reasoning = if strategy { r#" reasoning="s""# } else { "" };
    case(&format!(
        r#"{}<argumentElement xmi:type="sacm:AssertedInference" xmi:id="r" source="{premises}" target="g"{reasoning}{attributes}><name content="r"/>{inner}</argumentElement>"#,
        [
            element("Claim", "g", ""),
            element("Claim", "h", ""),
            element("Claim", "a", r#" assertionDeclaration="assumed""#),
            element("Claim", "b", ""),
            element("Claim", "c", ""),
            element("ArgumentReasoning", "s", ""),
            element("AssertedInference", "ic", r#" source="c" target="h""#),
        ]
        .concat()
    ))
}

/// What each relationship below holds, and the attributes that say it.
const HOLDINGS: [(Holding, &str); 5] = [
    (Holding::Assumed, r#" assertionDeclaration="assumed""#),
    (Holding::Axiomatic, r#" assertionDeclaration="axiomatic""#),
    (
        Holding::NeedsSupport,
        r#" assertionDeclaration="needsSupport""#,
    ),
    (Holding::Abstract, r#" isAbstract="true""#),
    // Clearing the declaration would leave the line abstract and the
    // change refused: what is named is what clearing does not undo.
    (
        Holding::Abstract,
        r#" isAbstract="true" assertionDeclaration="assumed""#,
    ),
];

fn held(holding: Holding) -> Option<HeldLine> {
    Some(HeldLine {
        relationship: "r".into(),
        holding,
        hidden: None,
    })
}

#[test]
fn each_change_of_premises_refused_for_what_a_line_holds_names_the_line() {
    let mut wrong: Vec<String> = Vec::new();
    for (holding, attributes) in HOLDINGS {
        let name = holding.as_str();
        // A removal of `b` takes it out of `r`, which stays with `a`.
        let document = argument(false, "a b", attributes, "");
        let shown = view(&document, "en");
        let (answer, line) = held_by(|| removal(&document, &shown, "b"));
        if answer.err() != Some(Refusal::Entangled) || line != held(holding) {
            wrong.push(format!("{name}: removal named {line:?}"));
        }
        // A move of `b` under `h`, and to the top level.
        let targets = move_targets(&document, &shown, "b").unwrap_or_else(|r| panic!("{r:?}"));
        let to_h = targets.nodes.iter().find(|t| t.node == "h");
        if to_h.map(|t| (t.refusal, t.held.clone()))
            != Some((Some(Refusal::Entangled), held(holding)))
        {
            wrong.push(format!("{name}: move named {:?}", to_h.map(|t| &t.held)));
        }
        if (targets.canvas, targets.canvas_held.clone())
            != (Some(Refusal::Entangled), held(holding))
        {
            wrong.push(format!("{name}: top level named {:?}", targets.canvas_held));
        }
        // A plain place names nothing.
        if targets
            .nodes
            .iter()
            .any(|t| t.refusal != Some(Refusal::Entangled) && t.held.is_some())
        {
            wrong.push(format!("{name}: a place not refused so names a line"));
        }
        // A repair of the Assumption `a` out of `r`.
        let (answer, line) = held_by(|| repairable(&document, &shown, "a", "r"));
        if answer.err() != Some(Refusal::Entangled) || line != held(holding) {
            wrong.push(format!("{name}: repair named {line:?}"));
        }
        // A connection and an add give the Strategy's `r` one more premise.
        let document = argument(true, "b", attributes, "");
        let shown = view(&document, "en");
        let targets = connect_targets(&document, &shown, "c").unwrap_or_else(|r| panic!("{r:?}"));
        let to_s = targets.nodes.iter().find(|t| t.node == "s");
        if to_s.map(|t| (t.refusal, t.held.clone()))
            != Some((Some(Refusal::Entangled), held(holding)))
        {
            wrong.push(format!("{name}: connect named {:?}", to_s.map(|t| &t.held)));
        }
        let goal = choices(&document, &shown, Target::Node("s"))
            .into_iter()
            .find(|choice| choice.kind == ElementKind::Goal);
        if goal.map(|choice| (choice.refusal, choice.held))
            != Some((Some(Refusal::Entangled), held(holding)))
        {
            wrong.push(format!("{name}: add named it wrongly"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_cited_line_is_named_cited_whatever_it_declares() {
    // Clearing the declaration of a citation is refused (AF-EDIT-121) and
    // would leave it cited: it is named for being cited.
    let document = argument(
        false,
        "a b",
        r#" isCitation="true" assertionDeclaration="assumed""#,
        "",
    );
    let shown = view(&document, "en");
    let (answer, line) = held_by(|| removal(&document, &shown, "b"));
    assert_eq!(answer.err(), Some(Refusal::Entangled));
    assert_eq!(line, held(Holding::Cited));
}

#[test]
fn a_described_line_carried_to_another_conclusion_is_named() {
    // `b` alone under `g`: moving it gives `r` another target (W25), and its
    // description, written for `g`, would go with it unseen.
    let document = argument(false, "b", "", DESCRIBED);
    let shown = view(&document, "en");
    let targets = move_targets(&document, &shown, "b").unwrap_or_else(|r| panic!("{r:?}"));
    let to_h = targets
        .nodes
        .iter()
        .find(|t| t.node == "h")
        .expect("h is a place");
    assert_eq!(to_h.refusal, Some(Refusal::Entangled));
    assert_eq!(to_h.held, held(Holding::Described));

    // A move carries a declaration with the line (W25): one declared
    // `assumed` is named for its description, which clearing would not
    // take away, and one holding something else names nothing.
    let tag = r#"<taggedValue xmi:id="t"><key><value content="k"/></key><content><value content="v"/></content></taggedValue>"#;
    for (inner, named) in [(DESCRIBED, held(Holding::Described)), (tag, None)] {
        let document = argument(false, "b", r#" assertionDeclaration="assumed""#, inner);
        let shown = view(&document, "en");
        let targets = move_targets(&document, &shown, "b").unwrap_or_else(|r| panic!("{r:?}"));
        let to_h = targets
            .nodes
            .iter()
            .find(|t| t.node == "h")
            .expect("h is a place");
        assert_eq!(to_h.refusal, Some(Refusal::Entangled), "{inner}");
        assert_eq!(to_h.held, named, "{inner}");
    }
}

#[test]
fn a_refusal_for_anything_else_names_no_line() {
    // An ACP's Claim on `r` refuses the removal (W25) before what `r`
    // declares does: clearing the declaration would not allow it, so no
    // line is named.
    let document = case(&format!(
        r#"{}<argumentElement xmi:type="sacm:AssertedInference" xmi:id="r" source="a b" target="g" metaClaim="m" assertionDeclaration="assumed"><name content="r"/></argumentElement>"#,
        [
            element("Claim", "g", ""),
            element("Claim", "a", ""),
            element("Claim", "b", ""),
            element("Claim", "m", ""),
        ]
        .concat()
    ));
    let shown = view(&document, "en");
    let (answer, line) = held_by(|| removal(&document, &shown, "b"));
    assert_eq!(answer.err(), Some(Refusal::Entangled));
    assert_eq!(line, None);

    // So does a context of `r` itself, which refers to it: what refers to
    // the line is said before what it declares.
    let document = case(&format!(
        r#"{}<argumentElement xmi:type="sacm:AssertedInference" xmi:id="r" source="a b" target="g" assertionDeclaration="assumed"><name content="r"/></argumentElement><argumentElement xmi:type="sacm:AssertedContext" xmi:id="x" source="c" target="r"><name content="x"/></argumentElement>"#,
        [
            element("Claim", "g", ""),
            element("Claim", "a", ""),
            element("Claim", "b", ""),
            element("Claim", "c", ""),
        ]
        .concat()
    ));
    let shown = view(&document, "en");
    let (answer, line) = held_by(|| removal(&document, &shown, "b"));
    assert_eq!(answer.err(), Some(Refusal::Entangled));
    assert_eq!(line, None);
}

#[test]
fn w89_a_declaration_is_cleared_in_one_batch_and_reads_back_strictly() {
    for declared in ["assumed", "axiomatic", "needsSupport"] {
        let mut document = argument(
            false,
            "a b",
            &format!(r#" assertionDeclaration="{declared}""#),
            "",
        );
        let shown = view(&document, "en");
        assert_eq!(declaration_change(&document, &shown, "r"), Ok(true));
        let Ok(TextSet::Changed(_)) = clear_declaration(&mut document, &shown, "r") else {
            panic!("{declared}: not cleared");
        };
        let back = strict(bytes(&document).as_bytes());
        assert_eq!(
            back.get("r").and_then(|r| r.assertion_declaration()),
            Some(AssertionDeclaration::Asserted),
            "{declared}"
        );
        assert_eq!(
            line_declaration(&back, "r"),
            Some((AssertionDeclaration::Asserted, None))
        );
        // Nothing else changed: the file is what one declared `asserted` is.
        assert_eq!(
            bytes(&back),
            bytes(&argument(
                false,
                "a b",
                r#" assertionDeclaration="asserted""#,
                ""
            ))
        );
        // And the removal it refused is made.
        let shown = view(&back, "en");
        let mut removed = back.clone();
        remove(&mut removed, &shown, "b").unwrap_or_else(|error| panic!("{declared}: {error}"));
        assert_eq!(
            removed.get("r").map(|r| r.sources().len()),
            Some(1),
            "{declared}"
        );
    }
}

#[test]
fn w89_what_is_not_cleared_is_refused_and_left_as_it_was() {
    let refused = |document: Document, at: &str, refusal: Refusal| {
        let mut changed = document.clone();
        let shown = view(&document, "en");
        assert_eq!(declaration_change(&document, &shown, at), Err(refusal));
        match clear_declaration(&mut changed, &shown, at) {
            Err(AddError::Refused(got)) => assert_eq!(got, refusal),
            other => panic!("{at}: {:?}", other.err()),
        }
        assert_eq!(bytes(&changed), bytes(&document));
    };
    // `asCited`: the cited relationship's declaration (PROPOSED).
    refused(
        argument(false, "a b", r#" assertionDeclaration="asCited""#, ""),
        "r",
        Refusal::DeclarationCited,
    );
    // `defeated`: DF8 leaves it until the defeat is cleared.
    let defeated = case(&format!(
        r#"{}<argumentElement xmi:type="sacm:AssertedInference" xmi:id="r" source="a" target="g" assertionDeclaration="defeated"><name content="r"/><taggedValue xmi:id="t"><key><value content="assuranceForge.gsn.declaration"/></key><content><value content="assumed"/></content></taggedValue></argumentElement>"#,
        [
            element("Claim", "g", ""),
            element("Claim", "a", ""),
            element("Claim", "k", ""),
            element(
                "AssertedInference",
                "ch",
                r#" source="k" target="r" isCounter="true""#,
            ),
        ]
        .concat()
    ));
    assert_eq!(
        line_declaration(&defeated, "r"),
        Some((
            AssertionDeclaration::Defeated,
            Some(AssertionDeclaration::Assumed)
        ))
    );
    refused(defeated, "r", Refusal::Defeated);
    // A node, or what the view draws no line for.
    refused(argument(false, "a b", "", ""), "g", Refusal::NotANode);
    refused(argument(false, "a b", "", ""), "nothing", Refusal::NotANode);
}

#[test]
fn w89_clearing_what_is_asserted_changes_nothing() {
    let mut document = argument(false, "a b", "", "");
    let before = bytes(&document);
    let shown = view(&document, "en");
    assert_eq!(declaration_change(&document, &shown, "r"), Ok(false));
    assert!(matches!(
        clear_declaration(&mut document, &shown, "r"),
        Ok(TextSet::Unchanged)
    ));
    assert_eq!(bytes(&document), before);
}
