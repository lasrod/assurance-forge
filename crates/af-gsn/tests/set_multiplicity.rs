//! Setting a ball of multiplicity or optionality and its label, against the
//! writing rules W55 and W56 and the reading rule R18 of
//! `docs/standards/sacm-gsn-mapping.md` (G3 of
//! `docs/roadmap/pattern-multiplicity.md`).

use std::collections::BTreeSet;

use af_gsn::commands::{
    AddError, Line, Refusal, TextField, TextSet, balls, connect_targets, set_ball, set_text,
    set_uninstantiated,
};
use af_gsn::view::{Code, Multiplicity, MultiplicityKind, View, view};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

fn read(bytes: &[u8]) -> Document {
    match xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => {
            assert!(
                output.diagnostics().is_empty(),
                "the strict read reported {:?}",
                output.diagnostics()
            );
            output.document().clone()
        }
        Err(error) => panic!("a strict read refused the file: {error:?}"),
    }
}

/// A pattern file (TP2): its root package abstract, so the pattern editor's
/// commands are offered (W65).
fn pattern(body: &str) -> Document {
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case" isAbstract="true">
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

fn tag(id: &str, key: &str, value: &str) -> String {
    format!(
        r#"<taggedValue xmi:id="{id}"><key><value content="{key}"/></key><content><value content="{value}"/></content></taggedValue>"#
    )
}

/// `g` is supported through the Strategy `s` by `sub` and `own`, in the
/// context `c`; `e` is evidence for `sub`. `own` is abstract with a
/// constraint of its own, `rule`. `both` is under `g` and under `sub`.
/// `instance` names `form` as its abstract form. `cg` challenges `sub`.
/// `cited` is reached by a cited relationship, drawn neutral.
fn argument() -> Document {
    pattern(
        &[
            element("Claim", "g", "", ""),
            element("Claim", "sub", "", ""),
            element(
                "Claim",
                "own",
                r#" isAbstract="true""#,
                r#"<implementationConstraint xmi:id="rule"><content><value lang="en" content="{command} is in the list"/></content></implementationConstraint>"#,
            ),
            element("Claim", "both", "", ""),
            element("Claim", "form", r#" isAbstract="true""#, ""),
            element("Claim", "instance", r#" abstractForm="form""#, ""),
            element("Claim", "cg", "", ""),
            element("Claim", "cited", "", ""),
            element("ArgumentReasoning", "s", "", ""),
            element("ArtifactReference", "e", "", ""),
            element("ArtifactReference", "c", "", ""),
            element(
                "AssertedInference",
                "is",
                r#" source="sub own" target="g" reasoning="s""#,
                "",
            ),
            element("AssertedEvidence", "ie", r#" source="e" target="sub""#, ""),
            element("AssertedContext", "ic", r#" source="c" target="g""#, ""),
            element("AssertedInference", "ib1", r#" source="both" target="g""#, ""),
            element("AssertedInference", "ib2", r#" source="both" target="sub""#, ""),
            element(
                "AssertedInference",
                "ii",
                r#" source="instance" target="g""#,
                "",
            ),
            element(
                "AssertedInference",
                "ich",
                r#" source="cg" target="sub" isCounter="true""#,
                "",
            ),
            element(
                "AssertedInference",
                "icited",
                r#" source="cited" target="g" isCitation="true""#,
                "",
            ),
        ]
        .concat(),
    )
}

fn line<'a>(relationship: &'a str, from: &'a str, to: &'a str) -> Line<'a> {
    Line {
        relationship,
        from,
        to,
    }
}

fn ids(document: &Document) -> BTreeSet<String> {
    document
        .elements()
        .map(|element| element.id().as_str().to_owned())
        .collect()
}

fn ball(document: &Document, to: &str) -> Option<Multiplicity> {
    view(document, "en")
        .edges
        .iter()
        .find(|edge| edge.to == to && edge.multiplicity.is_some())
        .and_then(|edge| edge.multiplicity.clone())
}

fn uninstantiated(document: &Document, id: &str) -> bool {
    view(document, "en")
        .nodes
        .iter()
        .any(|node| node.id == id && node.uninstantiated)
}

fn set(
    document: &mut Document,
    at: Line<'_>,
    kind: Option<MultiplicityKind>,
) -> Result<TextSet, AddError> {
    let shown = view(document, "en");
    set_ball(document, &shown, at, kind)
}

fn label(
    document: &mut Document,
    id: &str,
    text: &str,
    language: &str,
) -> Result<TextSet, AddError> {
    let shown = view(document, language);
    set_text(
        document,
        &shown,
        id,
        TextField::MultiplicityLabel,
        text,
        language,
    )
}

fn refusal(result: Result<TextSet, AddError>) -> Option<Refusal> {
    match result {
        Err(AddError::Refused(refusal)) => Some(refusal),
        _ => None,
    }
}

fn changed(result: Result<TextSet, AddError>) {
    match result {
        Ok(TextSet::Changed(_)) => {}
        other => panic!("not changed: {other:?}"),
    }
}

fn unchanged(result: Result<TextSet, AddError>) {
    match result {
        Ok(TextSet::Unchanged) => {}
        other => panic!("changed: {other:?}"),
    }
}

fn written(document: &Document) -> Document {
    let bytes = xmi::write(document, &WriteOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("{error:?}"));
    read(bytes.as_bytes())
}

/// Each ball as (from, to, ball), and each code of the view.
type Meaning = (Vec<(String, String, Multiplicity)>, Vec<(Code, String)>);

fn meaning(view: &View) -> Meaning {
    (
        view.edges
            .iter()
            .filter_map(|edge| {
                edge.multiplicity
                    .clone()
                    .map(|ball| (edge.from.clone(), edge.to.clone(), ball))
            })
            .collect(),
        view.findings
            .iter()
            .map(|finding| (finding.code, finding.element.clone()))
            .collect(),
    )
}

/// The view's codes of a ball or a label not drawn (AF-VIEW-016 to 018).
fn ball_codes(view: &View) -> Vec<Code> {
    view.findings
        .iter()
        .map(|finding| finding.code)
        .filter(|code| {
            matches!(
                code,
                Code::MultiplicityNotDrawn
                    | Code::MultiplicityAmbiguous
                    | Code::MultiplicityLabelNotDrawn
            )
        })
        .collect()
}

/// No `ImplementationConstraint` on a concrete element: libSACM's
/// SACM-ABS-001 is not reported.
fn valid(document: &Document) {
    let reported: Vec<_> = sacm::validation::validate(document)
        .into_iter()
        .filter(|diagnostic| diagnostic.code().as_str().contains("ABS"))
        .collect();
    assert!(reported.is_empty(), "{reported:?}");
}

fn many(label: Option<&str>) -> Option<Multiplicity> {
    Some(Multiplicity {
        kind: MultiplicityKind::Many,
        label: label.map(str::to_owned),
    })
}

#[test]
fn a_solid_ball_set_on_a_premise_marks_it_and_draws_on_its_line() {
    let mut document = argument();
    assert!(!uninstantiated(&document, "sub"));
    let before = ids(&document);
    changed(set(
        &mut document,
        line("is", "s", "sub"),
        Some(MultiplicityKind::Many),
    ));
    // PT6: the mark comes with the ball; both are drawn.
    assert!(uninstantiated(&document, "sub"));
    assert_eq!(ball(&document, "sub"), many(None));
    let element = document.get("sub").expect("sub");
    assert!(element.is_abstract());
    // One tag made, nothing else.
    let made: Vec<_> = ids(&document).difference(&before).cloned().collect();
    assert_eq!(made.len(), 1, "{made:?}");
    // The line through the Strategy carries it, not the line into it.
    let shown = view(&document, "en");
    let carried: Vec<_> = shown
        .edges
        .iter()
        .filter(|edge| edge.multiplicity.is_some())
        .map(|edge| (edge.from.as_str(), edge.to.as_str()))
        .collect();
    assert_eq!(carried, [("s", "sub")]);
    assert!(ball_codes(&shown).is_empty(), "{:?}", shown.findings);
    valid(&document);
    // Set to what it is: nothing changes.
    unchanged(set(
        &mut document,
        line("is", "s", "sub"),
        Some(MultiplicityKind::Many),
    ));
}

#[test]
fn a_ball_goes_on_a_strategy_and_on_a_context() {
    let mut document = argument();
    changed(set(
        &mut document,
        line("is", "g", "s"),
        Some(MultiplicityKind::Optional),
    ));
    changed(set(
        &mut document,
        line("ic", "g", "c"),
        Some(MultiplicityKind::Many),
    ));
    let shown = view(&document, "en");
    let carried: Vec<_> = shown
        .edges
        .iter()
        .filter_map(|edge| {
            edge.multiplicity
                .as_ref()
                .map(|ball| (edge.to.as_str(), ball.kind))
        })
        .collect();
    assert_eq!(
        carried,
        [
            ("s", MultiplicityKind::Optional),
            ("c", MultiplicityKind::Many)
        ]
    );
    assert!(uninstantiated(&document, "s") && uninstantiated(&document, "c"));
    valid(&document);
}

#[test]
fn a_label_is_set_changed_and_cleared_as_the_elements_constraint() {
    let mut document = argument();
    changed(set(
        &mut document,
        line("is", "s", "own"),
        Some(MultiplicityKind::Many),
    ));
    let before = ids(&document);
    changed(label(&mut document, "own", "  one per command (99) ", "en"));
    assert_eq!(ball(&document, "own"), many(Some("one per command (99)")));
    // A constraint and the tag naming it, beside the element's own rule.
    let made: Vec<_> = ids(&document).difference(&before).cloned().collect();
    assert_eq!(made.len(), 2, "{made:?}");
    let element = document.get("own").expect("own");
    assert_eq!(element.implementation_constraints().count(), 2);
    let named = element
        .tagged_values()
        .find(|tag| {
            tag.key().and_then(|key| key.values().first()?.content())
                == Some("assuranceForge.gsn.multiplicity.label")
        })
        .and_then(|tag| {
            tag.content()?
                .values()
                .first()?
                .content()
                .map(str::to_owned)
        })
        .expect("the label tag");
    assert_ne!(named, "rule");
    assert!(made.contains(&named));
    valid(&document);

    // Changed: the same constraint's text, nothing made.
    let before = ids(&document);
    changed(label(&mut document, "own", "one per command (98)", "en"));
    assert_eq!(ids(&document), before);
    assert_eq!(ball(&document, "own"), many(Some("one per command (98)")));
    unchanged(label(&mut document, "own", "one per command (98)", "en"));

    // Cleared: the tag and the constraint go; the rule and the mark stay.
    changed(label(&mut document, "own", " ", "en"));
    assert_eq!(ball(&document, "own"), many(None));
    let element = document.get("own").expect("own");
    let kept: Vec<_> = element
        .implementation_constraints()
        .map(|constraint| constraint.id().as_str().to_owned())
        .collect();
    assert_eq!(kept, ["rule"]);
    assert!(uninstantiated(&document, "own"));
    unchanged(label(&mut document, "own", "", "en"));
    assert!(ball_codes(&view(&document, "en")).is_empty());
}

#[test]
fn a_label_in_another_language_is_kept_beside_the_first() {
    let mut document = argument();
    changed(set(
        &mut document,
        line("is", "s", "sub"),
        Some(MultiplicityKind::Many),
    ));
    changed(label(&mut document, "sub", "one per hazard", "en"));
    // Japanese is the interface's: the value it reads is the English one,
    // which is replaced and keeps its tag (W17, as a statement is).
    changed(label(&mut document, "sub", "ハザードごとに 1 つ", "ja"));
    let shown = view(&document, "ja");
    let drawn = shown
        .edges
        .iter()
        .find_map(|edge| edge.multiplicity.clone())
        .and_then(|ball| ball.label);
    assert_eq!(drawn.as_deref(), Some("ハザードごとに 1 つ"));
}

/// LG1: a label in English and Japanese. Emptying the English field
/// empties the English value alone and keeps the label in Japanese;
/// emptying the last one removes the label.
#[test]
fn a_label_emptied_in_one_language_keeps_the_other() {
    let mut document = argument();
    changed(set(
        &mut document,
        line("is", "s", "sub"),
        Some(MultiplicityKind::Many),
    ));
    changed(label(&mut document, "sub", "one per hazard", "en"));
    changed(label(&mut document, "sub", "ハザードごとに 1 つ", "ja"));
    let constraints = |document: &Document| {
        document
            .get("sub")
            .expect("sub")
            .implementation_constraints()
            .count()
    };
    let held = constraints(&document);
    changed(label(&mut document, "sub", "", "en"));
    let drawn = |document: &Document| {
        view(document, "ja")
            .edges
            .iter()
            .find_map(|edge| edge.multiplicity.clone())
            .and_then(|ball| ball.label)
    };
    assert_eq!(drawn(&document).as_deref(), Some("ハザードごとに 1 つ"));
    assert_eq!(constraints(&document), held);
    valid(&document);
    // The Japanese emptied too: nothing holds the label, which goes.
    changed(label(&mut document, "sub", "", "ja"));
    assert_eq!(drawn(&document), None);
    assert_eq!(constraints(&document), held - 1);
}

#[test]
fn a_hollow_ball_takes_no_label_and_none_removes_the_ball_and_its_label() {
    let mut document = argument();
    changed(set(
        &mut document,
        line("is", "s", "own"),
        Some(MultiplicityKind::Many),
    ));
    let bare = ids(&document);
    changed(label(&mut document, "own", "one per command (99)", "en"));
    // A hollow ball takes no label (Table 1:3-1): it goes with the change.
    changed(set(
        &mut document,
        line("is", "s", "own"),
        Some(MultiplicityKind::Optional),
    ));
    assert_eq!(
        ball(&document, "own"),
        Some(Multiplicity {
            kind: MultiplicityKind::Optional,
            label: None
        })
    );
    assert_eq!(ids(&document), bare);
    assert!(ball_codes(&view(&document, "en")).is_empty());
    // No label on a hollow ball, by the menu or by Element Properties.
    assert_eq!(
        refusal(label(&mut document, "own", "two", "en")),
        Some(Refusal::NoSolidBall)
    );

    // Back to a solid ball, labelled, then none: the ball and the label go,
    // the element's own rule and its mark stay (PT5, PT6).
    changed(set(
        &mut document,
        line("is", "s", "own"),
        Some(MultiplicityKind::Many),
    ));
    changed(label(&mut document, "own", "one per command (99)", "en"));
    changed(set(&mut document, line("is", "s", "own"), None));
    assert_eq!(ball(&document, "own"), None);
    let element = document.get("own").expect("own");
    assert!(element.is_abstract());
    assert_eq!(element.implementation_constraints().count(), 1);
    assert_eq!(element.tagged_values().count(), 0);
    assert!(ball_codes(&view(&document, "en")).is_empty());
    unchanged(set(&mut document, line("is", "s", "own"), None));
    assert_eq!(
        refusal(label(&mut document, "own", "two", "en")),
        Some(Refusal::NoSolidBall)
    );
}

#[test]
fn a_ball_goes_only_on_a_support_or_context_line_to_a_node_with_one_parent() {
    let mut document = argument();
    let original = document.clone();
    // A challenge, and a cited line drawn neutral (AF-EDIT-053).
    assert_eq!(
        refusal(set(
            &mut document,
            line("ich", "cg", "sub"),
            Some(MultiplicityKind::Many)
        )),
        Some(Refusal::NotABallPlace)
    );
    let shown = view(&document, "en");
    let neutral = shown
        .edges
        .iter()
        .find(|edge| edge.relationship == "icited")
        .expect("the cited line is drawn");
    assert_eq!(
        refusal(set(
            &mut document,
            line("icited", &neutral.from.clone(), &neutral.to.clone()),
            Some(MultiplicityKind::Many)
        )),
        Some(Refusal::NotABallPlace)
    );
    // Several parents (PT7, AF-EDIT-054): no ball is set, and with none
    // recorded there is none to remove.
    for kind in [
        Some(MultiplicityKind::Many),
        Some(MultiplicityKind::Optional),
    ] {
        assert_eq!(
            refusal(set(&mut document, line("ib1", "g", "both"), kind)),
            Some(Refusal::BallOnSeveralParents)
        );
    }
    unchanged(set(&mut document, line("ib1", "g", "both"), None));
    // An instance of a pattern element is concrete (§8.2, AF-EDIT-052).
    assert_eq!(
        refusal(set(
            &mut document,
            line("ii", "g", "instance"),
            Some(MultiplicityKind::Many)
        )),
        Some(Refusal::InstanceOfPattern)
    );
    // A line the view does not draw.
    assert_eq!(
        refusal(set(
            &mut document,
            line("nothing", "g", "sub"),
            Some(MultiplicityKind::Many)
        )),
        Some(Refusal::NotANode)
    );
    assert!(document == original, "a refusal changed the document");

    // The menu says the same.
    let shown = view(&document, "en");
    assert_eq!(
        balls(&document, &shown, line("ib1", "g", "both")).err(),
        Some(Refusal::BallOnSeveralParents)
    );
    assert_eq!(
        balls(&document, &shown, line("ich", "cg", "sub")).err(),
        Some(Refusal::NotABallPlace)
    );
    let offered = balls(&document, &shown, line("ii", "g", "instance")).expect("offered");
    assert_eq!(
        offered.choices,
        [
            (None, None),
            (
                Some(MultiplicityKind::Many),
                Some(Refusal::InstanceOfPattern)
            ),
            (
                Some(MultiplicityKind::Optional),
                Some(Refusal::InstanceOfPattern)
            ),
        ]
    );
    let offered = balls(&document, &shown, line("is", "s", "sub")).expect("offered");
    assert_eq!(offered.element, "sub");
    assert_eq!(offered.current, None);
    assert!(offered.marks && !offered.labelled);
    assert!(offered.choices.iter().all(|(_, refusal)| refusal.is_none()));
}

#[test]
fn a_node_with_a_ball_takes_no_second_parent_and_keeps_its_mark() {
    let mut document = argument();
    let shown = view(&document, "en");
    assert!(connect_targets(&document, &shown, "sub").is_ok());
    changed(set(
        &mut document,
        line("is", "s", "sub"),
        Some(MultiplicityKind::Optional),
    ));
    let shown = view(&document, "en");
    // PT7: AF-EDIT-055.
    assert_eq!(
        connect_targets(&document, &shown, "sub").err(),
        Some(Refusal::BallHasOneParent)
    );
    // PT9: the mark is not cleared while the ball needs it (AF-EDIT-056).
    assert!(matches!(
        set_uninstantiated(&mut document, &shown, "sub", false),
        Err(AddError::Refused(Refusal::BallNeedsMark))
    ));
    // Once the ball is cleared, the mark is the user's to clear.
    changed(set(&mut document, line("is", "s", "sub"), None));
    let shown = view(&document, "en");
    assert!(matches!(
        set_uninstantiated(&mut document, &shown, "sub", false),
        Ok(TextSet::Changed(_))
    ));
}

#[test]
fn a_ball_a_file_has_where_no_one_line_draws_it_can_be_removed_and_does_not_hold_the_mark() {
    // `both` is under `g` and `x` with a solid ball the view cannot draw
    // (AF-VIEW-017); `loose` records one with no line into it (AF-VIEW-016).
    let mut document = pattern(
        &[
            element("Claim", "g", "", ""),
            element("Claim", "x", "", ""),
            element(
                "Claim",
                "both",
                r#" isAbstract="true""#,
                &[
                    tag("t1", "assuranceForge.gsn.multiplicity", "many"),
                    tag("t2", "assuranceForge.gsn.multiplicity.label", "nothing"),
                ]
                .concat(),
            ),
            element(
                "Claim",
                "loose",
                r#" isAbstract="true""#,
                &tag("t3", "assuranceForge.gsn.multiplicity", "optional"),
            ),
            element("AssertedInference", "i1", r#" source="x" target="g""#, ""),
            element(
                "AssertedInference",
                "i2",
                r#" source="both" target="g""#,
                "",
            ),
            element(
                "AssertedInference",
                "i3",
                r#" source="both" target="x""#,
                "",
            ),
        ]
        .concat(),
    );
    let shown = view(&document, "en");
    assert!(ball_codes(&shown).contains(&Code::MultiplicityAmbiguous));
    // The menu offers None alone; a label tag naming no constraint is no
    // label to say removed.
    let offered = balls(&document, &shown, line("i2", "g", "both")).expect("offered");
    assert_eq!(
        offered.choices,
        [
            (None, None),
            (
                Some(MultiplicityKind::Many),
                Some(Refusal::BallOnSeveralParents)
            ),
            (
                Some(MultiplicityKind::Optional),
                Some(Refusal::BallOnSeveralParents)
            ),
        ]
    );
    assert!(!offered.labelled);
    assert_eq!(
        refusal(set(
            &mut document,
            line("i2", "g", "both"),
            Some(MultiplicityKind::Optional)
        )),
        Some(Refusal::BallOnSeveralParents)
    );
    // None removes the tag, and the label tag with it; the mark may then be
    // cleared.
    changed(set(&mut document, line("i3", "x", "both"), None));
    let after: BTreeSet<String> = ids(&document);
    assert!(!after.contains("t1") && !after.contains("t2"));
    let shown = view(&document, "en");
    assert!(!ball_codes(&shown).contains(&Code::MultiplicityAmbiguous));
    assert_eq!(
        balls(&document, &shown, line("i2", "g", "both")).err(),
        Some(Refusal::BallOnSeveralParents)
    );
    assert!(matches!(
        set_uninstantiated(&mut document, &shown, "both", false),
        Ok(TextSet::Changed(_))
    ));
    // A tag no line reaches decorates nothing: the mark is the user's to
    // clear, and the tag is the file's.
    let shown = view(&document, "en");
    assert!(ball_codes(&shown).contains(&Code::MultiplicityNotDrawn));
    assert!(matches!(
        set_uninstantiated(&mut document, &shown, "loose", false),
        Ok(TextSet::Changed(_))
    ));
    assert!(ids(&document).contains("t3"));
}

#[test]
fn a_ball_another_tool_wrote_twice_or_on_a_concrete_element_is_set_as_one() {
    let mut document = pattern(
        &[
            element("Claim", "g", "", ""),
            element(
                "Claim",
                "twice",
                r#" isAbstract="true""#,
                &[
                    tag("t1", "assuranceForge.gsn.multiplicity", "many"),
                    tag("t2", "assuranceForge.gsn.multiplicity", "many"),
                    tag("t3", "assuranceForge.gsn.multiplicity.label", "missing"),
                ]
                .concat(),
            ),
            element(
                "Claim",
                "concrete",
                "",
                &tag("t4", "assuranceForge.gsn.multiplicity", "many"),
            ),
            element(
                "AssertedInference",
                "i1",
                r#" source="twice" target="g""#,
                "",
            ),
            element(
                "AssertedInference",
                "i2",
                r#" source="concrete" target="g""#,
                "",
            ),
        ]
        .concat(),
    );
    // A label tag naming no constraint is not drawn (AF-VIEW-018).
    assert!(
        view(&document, "en")
            .findings
            .iter()
            .any(|finding| finding.code == Code::MultiplicityLabelNotDrawn)
    );
    // Optional: one tag stays, the label tag goes.
    changed(set(
        &mut document,
        line("i1", "g", "twice"),
        Some(MultiplicityKind::Optional),
    ));
    let element = document.get("twice").expect("twice");
    let kept: Vec<_> = element
        .tagged_values()
        .map(|tag| tag.id().as_str().to_owned())
        .collect();
    assert_eq!(kept, ["t1"]);
    assert!(ball_codes(&view(&document, "en")).is_empty());

    // A ball drawn on a concrete element: a label marks it (PT6), so no
    // constraint is left on a concrete element.
    changed(label(&mut document, "concrete", "one per thing", "en"));
    assert!(uninstantiated(&document, "concrete"));
    assert_eq!(ball(&document, "concrete"), many(Some("one per thing")));
    valid(&document);
}

#[test]
fn what_is_set_is_written_and_read_back_with_the_same_meaning() {
    let mut document = argument();
    changed(set(
        &mut document,
        line("is", "s", "own"),
        Some(MultiplicityKind::Many),
    ));
    changed(label(&mut document, "own", "one per command (99)", "en"));
    changed(set(
        &mut document,
        line("ic", "g", "c"),
        Some(MultiplicityKind::Optional),
    ));
    let again = written(&document);
    for language in ["en", "ja"] {
        assert_eq!(
            meaning(&view(&again, language)),
            meaning(&view(&document, language))
        );
    }
    let (balls, _) = meaning(&view(&again, "en"));
    assert_eq!(balls.len(), 2);
    assert!(ball_codes(&view(&again, "en")).is_empty());
    valid(&again);
}
