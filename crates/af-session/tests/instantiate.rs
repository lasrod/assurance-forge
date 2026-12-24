//! Instantiate… through the session (pattern templates plan, T10; TP17;
//! W90): the move of the branch into a pattern package and its use are one
//! command and one undo step, made again from its record as a proposal is,
//! and a refusal changes neither the document nor the revision.

use af_gsn::view::view;
use af_session::{Command, PatternBall, PatternChoice, PatternValue, RunError, Session, Step};
use af_terms::scope::{pattern_package_id, pattern_packages};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};

/// The 99-command argument drawn as a pattern inside a case.
fn drawn() -> Document {
    sample("pattern.sacm.xmi")
}

fn sample(name: &str) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict))
        .expect("read")
        .into_document()
}

fn value(token: &str, value: &str) -> PatternValue {
    PatternValue {
        token: token.to_owned(),
        value: value.to_owned(),
    }
}

fn rows(count: usize) -> Vec<Vec<PatternValue>> {
    vec![Vec::new(); count]
}

/// Instantiate… on `element` with one command, `open_case`, its one
/// threat, one test and no files claim.
fn instantiate(element: &str) -> Command {
    Command::Instantiate {
        element: element.to_owned(),
        values: Vec::new(),
        balls: vec![
            PatternBall::Many {
                element: "G2".to_owned(),
                within: Vec::new(),
                instances: vec![vec![value("{command}", "open_case")]],
            },
            PatternBall::Many {
                element: "C2".to_owned(),
                within: vec![0],
                instances: rows(1),
            },
            PatternBall::Optional {
                element: "G4".to_owned(),
                within: vec![0],
                included: false,
            },
            PatternBall::Many {
                element: "Sn1".to_owned(),
                within: vec![0],
                instances: rows(1),
            },
        ],
        choices: Vec::new(),
        language: "en".to_owned(),
    }
}

#[test]
fn the_move_and_the_use_are_one_undo_step_and_made_again_from_the_record() {
    let before = drawn();
    let mut session = Session::new(before.clone(), 1);
    let record = session
        .run(&instantiate("G2"), "en")
        .expect("instantiated")
        .expect("a change");
    assert_eq!(record.revision, 2);
    let after = session.document().clone();
    let packages = pattern_packages(&after);
    assert_eq!(packages.len(), 1);
    // The copy is given last, as a use gives it, so a later command of a
    // proposal can name it.
    assert_eq!(
        record.given.last().map(String::as_str),
        Some(packages[0].id().as_str())
    );
    assert_eq!(
        pattern_package_id(&after, "G2").as_deref(),
        Some(packages[0].id().as_str())
    );
    // G1, S1, C1, and open_case's G2, C2, G3 and Sn1.
    assert_eq!(view(&after, "en").nodes.len(), 7);

    // One undo takes back the use and the move.
    session.undo().expect("undone");
    assert_eq!(*session.document(), before);
    session.redo().expect("redone");
    assert_eq!(*session.document(), after);

    // Made again from its step, through JSON, as a proposal is kept.
    let steps = session.steps();
    let json = serde_json::to_string(&steps).expect("written");
    assert!(json.contains(r#""command":"instantiate""#), "{json}");
    let read: Vec<Step> = serde_json::from_str(&json).expect("read");
    assert_eq!(read, steps);
    let again = Session::replayed(before, 1, &read, "en").expect("made again");
    assert_eq!(view(again.document(), "en"), view(&after, "en"));
}

#[test]
fn a_refusal_changes_neither_the_document_nor_the_revision() {
    let before = drawn();
    let mut session = Session::new(before.clone(), 1);
    let mut wrong = instantiate("G2");
    if let Command::Instantiate { balls, .. } = &mut wrong {
        balls.truncate(1);
    }
    assert_eq!(
        session.run(&wrong, "en"),
        Err(RunError::Refused("AF-EDIT-101"))
    );
    assert_eq!(*session.document(), before);
    assert_eq!(session.revision(), 1);
    // Done once, nothing is left to instantiate.
    session.run(&instantiate("G2"), "en").expect("instantiated");
    assert_eq!(
        session.run(&instantiate("G1"), "en"),
        Err(RunError::Refused("AF-EDIT-123"))
    );
    assert_eq!(session.revision(), 2);
}

#[test]
fn the_answers_name_the_cases_own_elements() {
    // A change to a ball's element makes a proposal of it stale (PP7,
    // AF-MCP-006), as one to the node it is asked on does.
    let mut command = instantiate("G1");
    if let Command::Instantiate { choices, .. } = &mut command {
        choices.push(PatternChoice {
            element: "K1".to_owned(),
            within: Vec::new(),
            chosen: vec!["G5".to_owned()],
        });
    }
    for id in ["G1", "G2", "C2", "G4", "Sn1", "K1", "G5"] {
        assert!(command.names(id), "{id}");
    }
    assert!(!command.names("S1"));
}

/// G5-Q1 (decided 13 December 2026, option a): a ball on the line into a
/// choice drawn inside a case, instantiated as one undo step and made again
/// from its record.
#[test]
fn a_ball_before_a_choice_drawn_in_a_case_is_one_undo_step() {
    let path = format!(
        "{}/../../testdata/sacm/pattern-choice-ball.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("setup: {path}: {error}"))
        .replace(
            r#"xmi:id="pattern_choice_ball" isAbstract="true""#,
            r#"xmi:id="pattern_choice_ball""#,
        )
        .replace(r#"xmi:id="G1" isAbstract="true""#, r#"xmi:id="G1""#)
        .replace("{system} のすべて", "ブレーキのすべて")
        .replace("hazard of {system}", "hazard of the brake");
    let before = xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .expect("read")
    .into_document();
    let mut session = Session::new(before.clone(), 1);
    let choose = |within: usize, chosen: &str| PatternChoice {
        element: "Ch1".to_owned(),
        within: vec![within],
        chosen: vec![chosen.to_owned()],
    };
    let command = Command::Instantiate {
        element: "Ch1".to_owned(),
        values: Vec::new(),
        balls: vec![PatternBall::Many {
            element: "Ch1".to_owned(),
            within: Vec::new(),
            instances: vec![
                vec![value("{hazard}", "overheating")],
                vec![value("{hazard}", "lock-up")],
            ],
        }],
        choices: vec![choose(0, "G3"), choose(1, "G2")],
        language: "en".to_owned(),
    };
    session
        .run(&command, "en")
        .expect("instantiated")
        .expect("a change");
    let after = session.document().clone();
    // G1; overheating: G3; lock-up: G2 and Sn1.
    assert_eq!(view(&after, "en").nodes.len(), 4);
    session.undo().expect("undone");
    assert_eq!(*session.document(), before);
    session.redo().expect("redone");
    let json = serde_json::to_string(&session.steps()).expect("written");
    let read: Vec<Step> = serde_json::from_str(&json).expect("read");
    let again = Session::replayed(before, 1, &read, "en").expect("made again");
    assert_eq!(view(again.document(), "en"), view(&after, "en"));
}

#[test]
fn issue_962_the_branchs_points_go_and_come_back_in_the_same_undo_step() {
    let before = sample("pattern-acps.sacm.xmi");
    let mut session = Session::new(before.clone(), 1);
    session
        .run(&instantiate("G2"), "en")
        .expect("instantiated")
        .expect("a change");
    let after = session.document().clone();
    assert_eq!(view(&after, "en").acps.len(), 4);
    assert!(pattern_package_id(&after, "ACP3").is_some());
    session.undo().expect("undone");
    assert_eq!(*session.document(), before);
    let steps = {
        session.redo().expect("redone");
        assert_eq!(*session.document(), after);
        session.steps()
    };
    let again = Session::replayed(before, 1, &steps, "en").expect("made again");
    assert_eq!(view(again.document(), "en"), view(&after, "en"));
}
