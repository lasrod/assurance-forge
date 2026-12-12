//! A challenge recorded in the case (CR7 of the challenge round): a counter
//! goal made with W31's command, its statement written with it, as one
//! command undo takes back.

use af_gsn::ElementKind;
use af_gsn::commands::{AddError, Challenged};
use af_gsn::view::{EdgeKind, NodeKind, view};
use af_session::{Command, Session};
use sacm::xmi::{self, Mode, ReadOptions};

const CASE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/>
      <description xmi:id="d_G1"><content><value lang="en" content="The brake is safe."/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="S1"><name content="S1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2" target="G1" reasoning="S1"><name content="I1"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;

fn session() -> Session {
    match xmi::read(
        CASE.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => Session::new(output.into_document(), 1),
        Err(error) => panic!("setup: {error:?}"),
    }
}

/// The statement of `id` as the view reads it.
fn statement(session: &Session, id: &str) -> Option<String> {
    view(session.document(), "en")
        .nodes
        .into_iter()
        .find(|node| node.id == id)
        .and_then(|node| node.statement)
}

#[test]
fn cr7_a_counter_goal_with_its_statement_is_one_undo_step() {
    for at in ["G1", "S1"] {
        let mut session = session();
        let before = session.document().clone();
        let shown = view(session.document(), "en");
        let (added, record) = session
            .challenge_stated(&shown, Challenged::Node(at), "The brake may fade.", "en")
            .unwrap_or_else(|error| panic!("{at}: {error}"));
        // W31's command, on the node; the counter goal holds the statement.
        assert_eq!(
            record.command,
            Command::Challenge {
                at: at.to_owned(),
                line: None,
                kind: ElementKind::Goal,
            }
        );
        let now = view(session.document(), "en");
        let made = now
            .nodes
            .iter()
            .find(|node| node.id == added.element)
            .unwrap_or_else(|| panic!("{at}: no counter goal"));
        assert_eq!(made.kind, NodeKind::Goal);
        assert_eq!(made.identifier, "CG1");
        assert_eq!(
            statement(&session, &added.element).as_deref(),
            Some("The brake may fade.")
        );
        // Its challenge line is to what was challenged: G1, or for S1 the
        // inference it is the reasoning of, drawn at the Strategy (W29).
        assert!(
            now.edges
                .iter()
                .any(|edge| edge.from == added.element
                    && edge.kind == af_gsn::view::EdgeKind::Challenge),
            "{at}"
        );
        // One record, listing the claim and what its statement was written
        // into as created; one undo takes back both.
        assert!(record.created.contains(&added.element));
        assert!(record.created.len() >= 3, "{:?}", record.created);
        assert_eq!(session.records().len(), 1);
        assert!(session.undo().is_some());
        assert_eq!(session.document(), &before);
        assert!(session.redo().is_some());
        assert_eq!(
            statement(&session, &added.element).as_deref(),
            Some("The brake may fade.")
        );
    }
}

#[test]
fn cr7_what_cannot_be_challenged_changes_nothing() {
    let mut session = session();
    let before = session.document().clone();
    let shown = view(session.document(), "en");
    let refused = session.challenge_stated(&shown, Challenged::Node("G9"), "Doubt.", "en");
    assert!(matches!(refused, Err(AddError::Refused(_))), "{refused:?}");
    assert_eq!(session.document(), &before);
    assert!(session.records().is_empty());
}

#[test]
fn cr8_a_refuted_challenge_recorded_is_one_undo_step() {
    for at in ["G1", "S1"] {
        let mut session = session();
        let before = session.document().clone();
        let shown = view(session.document(), "en");
        let (made, record) = session
            .challenge_refuted(
                &shown,
                Challenged::Node(at),
                "The brake may fade.",
                "Fade is tested at 300 C.",
                "en",
            )
            .unwrap_or_else(|error| panic!("{at}: {error}"));
        // Recorded as W31's command on the node, as CR7's recording is.
        assert_eq!(
            record.command,
            Command::Challenge {
                at: at.to_owned(),
                line: None,
                kind: ElementKind::Goal,
            }
        );
        let now = view(session.document(), "en");
        let node = |id: &str| {
            now.nodes
                .iter()
                .find(|node| node.id == id)
                .unwrap_or_else(|| panic!("{at}: no {id}"))
        };
        assert_eq!(node(&made.counter_goal).identifier, "CG1");
        assert_eq!(node(&made.counter_goal).kind, NodeKind::Goal);
        assert_eq!(node(&made.countered_by).identifier, "CG2");
        assert_eq!(node(&made.countered_by).kind, NodeKind::Goal);
        assert_eq!(
            statement(&session, &made.counter_goal).as_deref(),
            Some("The brake may fade.")
        );
        assert_eq!(
            statement(&session, &made.countered_by).as_deref(),
            Some("Fade is tested at 300 C.")
        );
        // CG1 challenges what was challenged, on a line marked defeated;
        // CG2 challenges that line (GSN v3 §1:6.3.13), and is not defeated.
        let challenge_of = |id: &str| {
            now.edges
                .iter()
                .find(|edge| edge.from == id && edge.kind == EdgeKind::Challenge)
                .unwrap_or_else(|| panic!("{at}: {id} challenges nothing"))
        };
        let first = challenge_of(&made.counter_goal);
        assert_eq!(first.relationship, made.relationship);
        assert!(first.defeated, "{at}");
        let second = challenge_of(&made.countered_by);
        assert!(!second.defeated, "{at}");
        let target = session
            .document()
            .get(&second.relationship)
            .and_then(|relationship| relationship.target())
            .map(|target| target.as_str().to_owned());
        assert_eq!(target.as_deref(), Some(made.relationship.as_str()));
        // One record, one undo step takes all of it back.
        assert!(record.created.contains(&made.counter_goal));
        assert!(record.created.contains(&made.countered_by));
        assert!(record.created.contains(&made.relationship));
        assert_eq!(session.records().len(), 1);
        assert!(session.undo().is_some());
        assert_eq!(session.document(), &before);
        assert!(session.redo().is_some());
        assert!(
            view(session.document(), "en")
                .edges
                .iter()
                .any(|edge| edge.relationship == made.relationship && edge.defeated)
        );
    }
}

#[test]
fn cr8_what_cannot_be_challenged_changes_nothing() {
    let mut session = session();
    let before = session.document().clone();
    let shown = view(session.document(), "en");
    let refused = session.challenge_refuted(&shown, Challenged::Node("G9"), "Doubt.", "No.", "en");
    assert!(matches!(refused, Err(AddError::Refused(_))), "{refused:?}");
    assert_eq!(session.document(), &before);
    assert!(session.records().is_empty());
}
