//! A ball of multiplicity or optionality goes with its line (W37, W21 and
//! W55 of `docs/standards/sacm-gsn-mapping.md`; G4 of
//! `docs/roadmap/pattern-multiplicity.md`): removing the line, or moving
//! its node to the top level, removes the ball the node records and its
//! label, and keeps the node's uninstantiated mark and its other
//! constraints. A move under another node keeps the ball, drawn on the new
//! line.

use af_gsn::commands::{
    BallGone, Line, Target, line_removal, move_node, move_targets, remove_line,
};
use af_gsn::view::{Code, MultiplicityKind, View, view};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

fn read(bytes: &[u8]) -> Document {
    match xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => output.document().clone(),
        Err(error) => panic!("setup: a strict read refused the file: {error:?}"),
    }
}

/// The 99-command pattern: G1 through the Strategy S1 by G2 (a labelled
/// solid ball, with a constraint of its own beside the label), G2 by G3 and
/// G4 (a hollow ball), G2 in the context C2 (a labelled solid ball).
fn pattern() -> Document {
    let path = format!(
        "{}/../../testdata/sacm/pattern.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    read(&std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}")))
}

fn ball_of(view: &View, id: &str) -> Option<MultiplicityKind> {
    view.edges
        .iter()
        .filter(|edge| edge.to == id)
        .find_map(|edge| edge.multiplicity.as_ref())
        .map(|ball| ball.kind)
}

/// The SACM ids of the element's tagged values and implementation
/// constraints.
fn parts(document: &Document, id: &str) -> Vec<String> {
    let element = document
        .get(id)
        .unwrap_or_else(|| panic!("{id} is not in the document"));
    element
        .tagged_values()
        .map(|tag| tag.id().as_str().to_owned())
        .chain(
            element
                .implementation_constraints()
                .map(|constraint| constraint.id().as_str().to_owned()),
        )
        .collect()
}

/// Nothing is left that the view does not draw: no multiplicity code.
fn no_tag_left(view: &View) {
    let left: Vec<_> = view
        .findings
        .iter()
        .filter(|finding| {
            matches!(
                finding.code,
                Code::MultiplicityNotDrawn
                    | Code::MultiplicityAmbiguous
                    | Code::MultiplicityLabelNotDrawn
            )
        })
        .collect();
    assert!(left.is_empty(), "{left:?}");
}

fn written_and_read_back(document: &Document) {
    let bytes = xmi::write(document, &WriteOptions::default())
        .unwrap_or_else(|error| panic!("a strict write refused it: {error:?}"));
    let again = read(bytes.as_bytes());
    assert!(sacm::validation::validate(&again).is_empty());
}

#[test]
fn a_line_removed_takes_its_hollow_ball() {
    let mut document = pattern();
    let shown = view(&document, "en");
    let line = Line {
        relationship: "I2",
        from: "G2",
        to: "G4",
    };
    assert_eq!(ball_of(&shown, "G4"), Some(MultiplicityKind::Optional));
    // What the removal says it takes, before it is made.
    let removal =
        line_removal(&document, &shown, line).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(
        removal.ball,
        Some(BallGone {
            kind: MultiplicityKind::Optional,
            labelled: false,
            marked: true,
        })
    );
    remove_line(&mut document, &shown, line).unwrap_or_else(|error| panic!("{error}"));
    let after = view(&document, "en");
    assert!(parts(&document, "G4").is_empty());
    // The mark stays, the user's to clear (W54); and the undeveloped one.
    let g4 = after.nodes.iter().find(|node| node.id == "G4");
    assert!(g4.is_some_and(|node| node.uninstantiated && node.undeveloped));
    // G3, the other premise, keeps its line and has no ball.
    assert_eq!(ball_of(&after, "G3"), None);
    no_tag_left(&after);
    written_and_read_back(&document);
}

#[test]
fn a_line_removed_takes_its_solid_ball_and_label_but_not_another_constraint() {
    let mut document = pattern();
    let shown = view(&document, "en");
    // G2 is the Strategy's one Goal: the Strategy keeps its inference (W20).
    let line = Line {
        relationship: "I1",
        from: "S1",
        to: "G2",
    };
    let removal =
        line_removal(&document, &shown, line).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(
        removal.ball,
        Some(BallGone {
            kind: MultiplicityKind::Many,
            labelled: true,
            marked: true,
        })
    );
    remove_line(&mut document, &shown, line).unwrap_or_else(|error| panic!("{error}"));
    // The tag, the label tag and the label go; the rule of its own stays.
    assert_eq!(parts(&document, "G2"), ["ic_G2_rule"]);
    assert!(
        document
            .get("G2")
            .is_some_and(|element| element.is_abstract())
    );
    let after = view(&document, "en");
    no_tag_left(&after);
    // What is below G2 keeps its balls.
    assert_eq!(ball_of(&after, "C2"), Some(MultiplicityKind::Many));
    assert_eq!(ball_of(&after, "G4"), Some(MultiplicityKind::Optional));
    written_and_read_back(&document);
}

#[test]
fn a_line_with_no_ball_takes_nothing_of_its_node() {
    let mut document = pattern();
    let shown = view(&document, "en");
    let line = Line {
        relationship: "I2",
        from: "G2",
        to: "G3",
    };
    let removal =
        line_removal(&document, &shown, line).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(removal.ball, None);
    let before = parts(&document, "G3");
    remove_line(&mut document, &shown, line).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(parts(&document, "G3"), before);
}

#[test]
fn a_tag_the_view_does_not_draw_stays_with_the_file() {
    // Two lines reach `shared` (AF-VIEW-017): no ball is drawn, so removing
    // one line takes no tag. The tag is the file's; the one line left now
    // draws it, as R18 says.
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="a"><name content="a"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="b"><name content="b"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="shared" isAbstract="true"><name content="shared"/><taggedValue xmi:id="tv"><key><value content="assuranceForge.gsn.multiplicity"/></key><content><value content="many"/></content></taggedValue></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i1" source="shared" target="a"><name content="i1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i2" source="shared" target="b"><name content="i2"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let mut document = read(text.as_bytes());
    let shown = view(&document, "en");
    let line = Line {
        relationship: "i2",
        from: "b",
        to: "shared",
    };
    assert_eq!(
        line_removal(&document, &shown, line).map(|removal| removal.ball),
        Ok(None)
    );
    remove_line(&mut document, &shown, line).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(parts(&document, "shared"), ["tv"]);
}

#[test]
fn a_label_tag_naming_nothing_stays_with_the_file() {
    // A label tag naming no constraint of the element (AF-VIEW-018) is not
    // drawn, so it does not go with the ball; the ball, drawn, does.
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="a"><name content="a"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="each" isAbstract="true"><name content="each"/><taggedValue xmi:id="tv"><key><value content="assuranceForge.gsn.multiplicity"/></key><content><value content="many"/></content></taggedValue><taggedValue xmi:id="tv_label"><key><value content="assuranceForge.gsn.multiplicity.label"/></key><content><value content="missing"/></content></taggedValue></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i1" source="each" target="a"><name content="i1"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let mut document = read(text.as_bytes());
    let shown = view(&document, "en");
    let line = Line {
        relationship: "i1",
        from: "a",
        to: "each",
    };
    assert_eq!(
        line_removal(&document, &shown, line).map(|removal| removal.ball),
        Ok(Some(BallGone {
            kind: MultiplicityKind::Many,
            labelled: false,
            marked: true,
        }))
    );
    remove_line(&mut document, &shown, line).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(parts(&document, "each"), ["tv_label"]);
}

#[test]
fn a_ball_on_a_node_another_tool_did_not_mark_goes_and_says_no_mark() {
    // `multiplicity.sacm.xmi`: Concrete has a solid ball and no mark
    // (AF-GSN-012). The ball goes with its line; nothing says a mark stays.
    let path = format!(
        "{}/../../testdata/sacm/multiplicity.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut document =
        read(&std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}")));
    let shown = view(&document, "en");
    let line = Line {
        relationship: "I1",
        from: "G1",
        to: "Concrete",
    };
    assert_eq!(
        line_removal(&document, &shown, line).map(|removal| removal.ball),
        Ok(Some(BallGone {
            kind: MultiplicityKind::Many,
            labelled: false,
            marked: false,
        }))
    );
    remove_line(&mut document, &shown, line).unwrap_or_else(|error| panic!("{error}"));
    assert!(parts(&document, "Concrete").is_empty());
    assert!(
        document
            .get("Concrete")
            .is_some_and(|element| !element.is_abstract())
    );
}

#[test]
fn a_node_moved_to_the_top_level_leaves_its_ball() {
    let mut document = pattern();
    let shown = view(&document, "en");
    let targets =
        move_targets(&document, &shown, "G2").unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(targets.canvas, None);
    assert_eq!(
        targets.canvas_ball,
        Some(BallGone {
            kind: MultiplicityKind::Many,
            labelled: true,
            marked: true,
        })
    );
    move_node(&mut document, &shown, "G2", Target::Canvas)
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(parts(&document, "G2"), ["ic_G2_rule"]);
    let after = view(&document, "en");
    assert!(
        after
            .nodes
            .iter()
            .any(|node| node.id == "G2" && node.uninstantiated)
    );
    no_tag_left(&after);
    written_and_read_back(&document);
}

#[test]
fn a_node_moved_under_another_keeps_its_ball_on_the_new_line() {
    let mut document = pattern();
    let shown = view(&document, "en");
    let before = parts(&document, "G4");
    move_node(&mut document, &shown, "G4", Target::Node("G3"))
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(parts(&document, "G4"), before);
    let after = view(&document, "en");
    let line = after
        .edges
        .iter()
        .find(|edge| edge.to == "G4")
        .unwrap_or_else(|| panic!("no line to G4"));
    assert_eq!(line.from, "G3");
    assert_eq!(
        line.multiplicity.as_ref().map(|ball| ball.kind),
        Some(MultiplicityKind::Optional)
    );
    // A node already at the top level has no line, and no ball to lose.
    let top = move_targets(&document, &after, "G1").unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(top.canvas_ball, None);
}
