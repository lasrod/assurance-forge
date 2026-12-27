//! The session's revisions, change records, and undo and redo.

use af_gsn::ElementKind;
use af_gsn::commands::{Line, Target, connect_targets, line_removal};
use af_gsn::view::view;
use af_session::{Command, HISTORY, Origin, Session};
use sacm::compare;
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};

fn sample() -> Document {
    read_sample("sacm_example_core_argument.sacm.xmi", false)
}

/// The core sample as a pattern file (TP2): its root package abstract, so
/// the pattern editor's commands are taken (W65).
fn pattern_sample() -> Document {
    read_sample("sacm_example_core_argument.sacm.xmi", true)
}

fn read_sample(name: &str, pattern: bool) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let mut bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    if pattern {
        let text = String::from_utf8(bytes).unwrap_or_default();
        let root = r#"xmi:id="acp_vehicle_braking">"#;
        assert!(text.contains(root), "setup: the core sample's root");
        bytes = text
            .replacen(
                root,
                r#"xmi:id="acp_vehicle_braking" isAbstract="true">"#,
                1,
            )
            .into_bytes();
    }
    match xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => output.document().clone(),
        Err(error) => panic!("setup: {error:?}"),
    }
}

/// Adds a Solution under the core sample's top claim.
fn add_solution(session: &mut Session) -> String {
    let now = view(session.document(), "en");
    match session.add(&now, Target::Node("cl_top"), ElementKind::Solution) {
        Ok((added, _)) => added.element,
        Err(error) => panic!("{error}"),
    }
}

#[test]
fn an_add_makes_a_revision_and_one_record_of_it() {
    let mut session = Session::new(sample(), 4);
    let now = view(session.document(), "en");
    let (added, record) = match session.add(&now, Target::Node("cl_top"), ElementKind::Goal) {
        Ok(made) => made,
        Err(error) => panic!("{error}"),
    };
    assert_eq!(session.revision(), 5);
    assert_eq!(record.revision, 5);
    assert_eq!(
        record.command,
        Command::Add {
            parent: Some("cl_top".to_owned()),
            kind: ElementKind::Goal,
            package: None,
        }
    );
    assert_eq!(record.origin, Origin::User);
    // The claim, its identifier tag and the inference.
    assert!(record.created.contains(&added.element), "{record:?}");
    assert_eq!(record.created.len(), 3, "{record:?}");
    assert!(record.deleted.is_empty());
    assert_eq!(session.records(), [record]);
    assert_eq!(session.can_undo(), Some(5));
    assert_eq!(session.can_redo(), None);
}

#[test]
fn a_strategys_placeholder_is_given_by_the_goal_add_that_takes_it() {
    let mut session = Session::new(sample(), 0);
    let now = view(session.document(), "en");
    let (strategy, record) = match session.add(&now, Target::Node("cl_top"), ElementKind::Strategy)
    {
        Ok((added, record)) => (added.element, record),
        Err(error) => panic!("{error}"),
    };
    // The placeholder for its first Goal is created (W2) but not drawn
    // (R16): the record has it, and gives it no later command to name.
    let now = view(session.document(), "en");
    let placeholder = now
        .unplaced
        .iter()
        .find(|item| item.code == af_gsn::view::Code::Placeholder)
        .map(|item| item.id.clone())
        .unwrap_or_else(|| panic!("setup: no placeholder"));
    assert!(record.created.contains(&placeholder), "{record:?}");
    assert!(!record.given.contains(&placeholder), "{record:?}");
    assert_eq!(record.given[0], strategy);
    assert_eq!(session.steps()[0].created, record.given);
    // The Goal added next takes it (W3), and gives it first.
    let (goal, record) = match session.add(&now, Target::Node(&strategy), ElementKind::Goal) {
        Ok((added, record)) => (added.element, record),
        Err(error) => panic!("{error}"),
    };
    assert_eq!(goal, placeholder);
    assert!(!record.created.contains(&goal), "{record:?}");
    // Nothing the Strategy's add gave goes: not the placeholder's tag.
    let given = &session.steps()[0].created;
    assert!(
        given.iter().all(|id| !record.deleted.contains(id)),
        "{given:?} {record:?}"
    );
    assert_eq!(record.given[0], goal, "{record:?}");
    assert_eq!(session.steps()[1].created, record.given);
    // One still held, by another Strategy, is given by no add beside it.
    let now = view(session.document(), "en");
    if let Err(error) = session.add(&now, Target::Node("cl_top"), ElementKind::Strategy) {
        panic!("{error}");
    }
    let solution = add_solution(&mut session);
    let given = &session.steps()[3].created;
    assert_eq!(given[0], solution, "{given:?}");
    assert_eq!(
        *given,
        session.records()[3].created,
        "nothing held is given"
    );
}

#[test]
fn a_refused_add_makes_no_revision_and_no_record() {
    let mut session = Session::new(sample(), 1);
    let before = session.document().clone();
    let now = view(session.document(), "en");
    // A Solution is a leaf.
    assert!(
        session
            .add(&now, Target::Node("ev_1"), ElementKind::Goal)
            .is_err()
    );
    assert_eq!(session.revision(), 1);
    assert!(session.records().is_empty());
    assert_eq!(session.can_undo(), None);
    assert!(compare::semantic_compare(&before, session.document()).is_empty());
}

#[test]
fn undo_returns_the_document_to_what_it_was_and_redo_brings_the_add_back() {
    let original = sample();
    let mut session = Session::new(original.clone(), 1);
    let element = add_solution(&mut session);
    let added = session.document().clone();

    let undone = session.undo().unwrap_or_else(|| panic!("nothing to undo"));
    assert_eq!(undone.revision, 3);
    assert_eq!(undone.command, Command::Undo { revision: 2 });
    // What the add created, the undo deletes.
    assert!(undone.deleted.contains(&element));
    assert!(compare::semantic_compare(&original, session.document()).is_empty());
    assert!(original == *session.document());
    assert!(session.document().get(&element).is_none());
    assert_eq!((session.can_undo(), session.can_redo()), (None, Some(2)));

    let redone = session.redo().unwrap_or_else(|| panic!("nothing to redo"));
    assert_eq!(redone.revision, 4);
    assert_eq!(redone.command, Command::Redo { revision: 2 });
    assert!(redone.created.contains(&element));
    assert!(compare::semantic_compare(&added, session.document()).is_empty());
    assert_eq!((session.can_undo(), session.can_redo()), (Some(2), None));
    assert_eq!(session.records().len(), 3);
    assert!(session.undo().is_some());
    assert!(session.undo().is_none(), "one add, one undo");
}

#[test]
fn a_line_removal_is_one_command_that_undo_takes_back() {
    let original = sample();
    let mut session = Session::new(original.clone(), 1);
    let now = view(session.document(), "en");
    let line = now
        .edges
        .iter()
        .map(|edge| Line {
            relationship: &edge.relationship,
            from: &edge.from,
            to: &edge.to,
        })
        .find(|line| line_removal(session.document(), &now, *line).is_ok())
        .unwrap_or_else(|| panic!("setup: the sample has no removable line"));
    let record = session
        .remove_line(&now, line)
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(record.revision, 2);
    assert_eq!(
        record.command,
        Command::RemoveLine {
            relationship: line.relationship.to_owned(),
            from: line.from.to_owned(),
            to: line.to.to_owned(),
        }
    );
    assert!(!(original == *session.document()));
    assert!(session.undo().is_some());
    assert!(original == *session.document());
    assert!(session.undo().is_none(), "one removal, one undo");
}

#[test]
fn a_connection_is_one_command_that_undo_takes_back_and_redo_brings_back() {
    let original = sample();
    let mut session = Session::new(original.clone(), 1);
    let now = view(session.document(), "en");
    // A node with a parent, and a place it may be connected to.
    let (element, to) = now
        .nodes
        .iter()
        .find_map(|node| {
            let targets = connect_targets(session.document(), &now, &node.id).ok()?;
            let to = targets
                .nodes
                .into_iter()
                .find(|target| target.refusal.is_none())?;
            Some((node.id.clone(), to.node))
        })
        .unwrap_or_else(|| panic!("setup: nothing in the sample can be connected"));
    let (_, record) = session
        .connect_node(&now, &element, &to)
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(record.revision, 2);
    assert_eq!(
        record.command,
        Command::Connect {
            element: element.clone(),
            to: to.clone(),
            as_context: None,
        }
    );
    let connected = session.document().clone();
    assert!(!(original == connected));
    assert!(session.undo().is_some());
    assert!(original == *session.document());
    assert!(session.undo().is_none(), "one connection, one undo");
    assert!(session.redo().is_some());
    assert!(connected == *session.document());
}

#[test]
fn a_new_command_after_an_undo_clears_redo() {
    let mut session = Session::new(sample(), 1);
    add_solution(&mut session);
    assert!(session.undo().is_some());
    assert!(session.can_redo().is_some());
    add_solution(&mut session);
    assert_eq!(session.can_redo(), None);
    assert!(session.redo().is_none());
}

#[test]
fn the_document_of_each_state_the_history_holds_is_given_back() {
    let original = sample();
    let mut session = Session::new(original.clone(), 4);
    assert_eq!(session.opened(), 4);
    add_solution(&mut session);
    let first = session.document().clone();
    let one = session.state();
    add_solution(&mut session);
    let second = session.document().clone();
    let two = session.state();
    assert_eq!(session.document_at(4), Some(&original));
    assert_eq!(session.document_at(one), Some(&first));
    assert_eq!(session.document_at(two), Some(&second));
    // Undone, a state is held for redo; undo's own revision is no state.
    assert!(session.undo().is_some());
    assert_eq!(session.document_at(two), Some(&second));
    assert_eq!(session.document_at(session.revision()), None);
    // Replaced by a new command, it is held no more.
    add_solution(&mut session);
    assert_eq!(session.document_at(two), None);
    assert_eq!(session.document_at(one), Some(&first));
    assert_eq!(session.opened(), 4);
}

/// SF8, #1765: a rewrite of the references is recorded at a revision of its
/// own and is no step: every state keeps its name, and what undo and redo
/// return to is rewritten with it. One that cannot follow is forgotten, with
/// those beyond it.
#[test]
fn a_rewrite_of_the_references_goes_through_the_history_and_is_no_step_of_it() {
    use af_session::Relinked;
    let parts = |document: &Document| -> Vec<String> {
        let cited = document.elements().flat_map(|element| {
            element
                .hrefs(sacm::model::ReferenceEnd::CitedElement)
                .iter()
                .map(|href| href.document().to_owned())
        });
        cited
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect()
    };
    let (old, new) = (
        "linked-steering.sacm.xmi",
        "../src/linked-steering.sacm.xmi",
    );
    let absent = "linked-absent.sacm.xmi";
    let to = [
        Relinked {
            from: old.to_owned(),
            to: new.to_owned(),
        },
        // Named the same from the new folder.
        Relinked {
            from: absent.to_owned(),
            to: absent.to_owned(),
        },
    ];
    // Four states, 4 to 7, at the third: one to redo.
    let made = || {
        let mut session = Session::new(read_sample("linked-case.sacm.xmi", false), 4);
        for _ in 0..3 {
            let now = view(session.document(), "en");
            let added = session.add(&now, Target::Node("G1"), ElementKind::Goal);
            assert!(added.is_ok(), "setup");
        }
        assert!(session.undo().is_some(), "setup");
        session
    };
    let mut session = made();
    assert_eq!((session.revision(), session.state()), (8, 6));
    let record = session.relink(&to, |_| true);
    let record = record
        .ok()
        .flatten()
        .unwrap_or_else(|| panic!("not rewritten"));
    assert_eq!(record.revision, 9);
    assert_eq!(
        record.command,
        Command::Relink {
            documents: to[..1].to_vec()
        }
    );
    session.mark_saved();
    assert_eq!((session.state(), session.state_before_last()), (6, Some(6)));
    assert_eq!((session.can_undo(), session.can_redo()), (Some(6), Some(7)));
    for state in 4..=7 {
        let document = session
            .document_at(state)
            .unwrap_or_else(|| panic!("{state}"));
        assert_eq!(parts(document), [new, absent], "{state}");
    }
    assert!(session.undo().is_some());
    assert!(session.is_modified());
    assert!(session.redo().is_some());
    assert!(!session.is_modified());

    // The state the first command left cannot follow, nor what redo gives.
    let mut session = made();
    let first = session.document_at(5).cloned();
    let last = session.document_at(7).cloned();
    let follows =
        |document: &Document| Some(document) != first.as_ref() && Some(document) != last.as_ref();
    assert!(matches!(session.relink(&to, follows), Ok(Some(_))));
    assert_eq!((session.can_undo(), session.can_redo()), (None, None));
    assert_eq!((session.state(), session.base()), (6, 6));
    assert!(session.document_at(4).is_none() && session.document_at(5).is_none());
}

#[test]
fn undo_takes_back_the_last_hundred_commands() {
    let original = sample();
    let mut session = Session::new(original.clone(), 0);
    for _ in 0..HISTORY + 2 {
        add_solution(&mut session);
    }
    let mut undone = 0;
    while session.undo().is_some() {
        undone += 1;
    }
    assert_eq!(undone, HISTORY);
    // The first two adds are kept.
    assert!(!compare::semantic_compare(&original, session.document()).is_empty());
    assert_eq!(
        session.revision(),
        u32::try_from(2 * HISTORY + 2).unwrap_or(0)
    );
}

#[test]
fn a_text_set_is_recorded_with_the_language_it_was_set_in() {
    use af_gsn::commands::TextField;
    let mut session = Session::new(sample(), 1);
    let now = view(session.document(), "ja");
    let record = match session.set_text(&now, "cl_top", TextField::Statement, "安全である", "ja")
    {
        Ok(Some(record)) => record,
        other => panic!("not recorded: {other:?}"),
    };
    assert_eq!(
        record.command,
        Command::SetText {
            element: "cl_top".to_owned(),
            field: TextField::Statement,
            text: "安全である".to_owned(),
            language: "ja".to_owned(),
        }
    );
    assert_eq!(record.revision, 2);
    assert_eq!(session.records().len(), 1);
    // The same text again is no command.
    let now = view(session.document(), "ja");
    assert!(matches!(
        session.set_text(&now, "cl_top", TextField::Statement, "安全である", "ja"),
        Ok(None)
    ));
    assert_eq!(session.records().len(), 1);
}

#[test]
fn a_session_starts_saved_and_an_edit_is_a_change_not_saved() {
    let mut session = Session::new(sample(), 3);
    assert!(!session.is_modified(), "what was opened is what is on disk");
    add_solution(&mut session);
    assert!(session.is_modified());
    session.mark_saved();
    assert!(!session.is_modified());
}

#[test]
fn undo_back_to_the_saved_state_is_saved_again() {
    let mut session = Session::new(sample(), 1);
    add_solution(&mut session);
    session.mark_saved();
    let saved = session.document().clone();
    add_solution(&mut session);
    assert!(session.is_modified());
    assert!(session.undo().is_some());
    assert!(!session.is_modified(), "the saved state, by undo");
    assert!(session.document() == &saved);
    assert!(session.undo().is_some());
    assert!(session.is_modified(), "before the saved state");
    assert!(session.redo().is_some());
    assert!(!session.is_modified(), "the saved state, by redo");
    assert!(session.redo().is_some());
    assert!(session.is_modified());
}

#[test]
fn a_saved_state_that_redo_can_no_longer_reach_is_not_saved_again() {
    let mut session = Session::new(sample(), 1);
    add_solution(&mut session);
    session.mark_saved();
    assert!(session.undo().is_some());
    // A new command clears redo: the saved state is gone for good.
    add_solution(&mut session);
    assert!(session.is_modified());
    assert!(session.undo().is_some());
    assert!(session.is_modified(), "the state opened, not the one saved");
}

#[test]
fn the_saved_state_is_known_past_the_end_of_the_history() {
    let mut session = Session::new(sample(), 0);
    add_solution(&mut session);
    add_solution(&mut session);
    session.mark_saved();
    let saved = session.document().clone();
    for _ in 0..HISTORY {
        add_solution(&mut session);
    }
    // The steps that made the saved state have left the history; undo can go
    // back exactly to it, and no further.
    let mut undone = 0;
    while session.undo().is_some() {
        undone += 1;
    }
    assert_eq!(undone, HISTORY);
    assert!(session.document() == &saved);
    assert!(!session.is_modified());
}

#[test]
fn a_restore_is_one_command_that_undo_takes_back() {
    let original = sample();
    // The document a recovery copy kept: the sample with a Solution added.
    let mut elsewhere = Session::new(original.clone(), 1);
    let element = add_solution(&mut elsewhere);
    let kept = elsewhere.document().clone();

    let mut session = Session::new(original.clone(), 7);
    let record = match session.restore(kept.clone()) {
        Some(record) => record,
        None => panic!("the copy differs from the file"),
    };
    assert_eq!(record.revision, 8);
    assert_eq!(record.command, Command::Restore);
    assert!(record.created.contains(&element), "{record:?}");
    assert!(record.deleted.is_empty(), "{record:?}");
    assert!(record.changed.iter().any(|id| id == "cl_top"), "{record:?}");
    assert_eq!(session.document(), &kept);
    assert!(session.is_modified());

    // Undo shows the file as it was saved.
    assert!(session.undo().is_some());
    assert_eq!(session.document(), &original);
    assert!(!session.is_modified());
    assert!(session.redo().is_some());
    assert_eq!(session.document(), &kept);
}

#[test]
fn restoring_the_document_it_is_records_nothing() {
    let mut session = Session::new(sample(), 1);
    assert_eq!(session.restore(sample()), None);
    assert_eq!(session.revision(), 1);
    assert!(session.records().is_empty());
    assert_eq!(session.can_undo(), None);
    assert!(!session.is_modified());
}

#[test]
fn a_restore_clears_redo() {
    let mut session = Session::new(sample(), 1);
    add_solution(&mut session);
    assert!(session.undo().is_some());
    assert!(session.can_redo().is_some());
    let mut other = Session::new(sample(), 1);
    add_solution(&mut other);
    add_solution(&mut other);
    assert!(session.restore(other.document().clone()).is_some());
    assert_eq!(session.can_redo(), None);
}

fn evidence_sample() -> Document {
    let path = format!(
        "{}/../../testdata/sacm/evidence.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    match xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    }
}

#[test]
fn a_first_location_is_one_command_that_undo_takes_back_whole() {
    use af_registers::edit::Place;
    let original = evidence_sample();
    let mut session = Session::new(original.clone(), 1);
    let now = view(session.document(), "en");
    let place = Place {
        resource: None,
        new_package_name: "Evidence",
        new_package_language: None,
    };
    let record = match session.set_evidence_location(&now, "Sn7", place, "reviews/a.md", "en") {
        Ok(Some(record)) => record,
        other => panic!("{other:?}"),
    };
    // The Resource made and the reference that cites it, in one revision.
    assert_eq!(session.revision(), 2);
    assert_eq!(record.created.len(), 1);
    assert!(record.changed.iter().any(|id| id == "Sn7"));
    assert_eq!(
        record.command,
        Command::SetEvidenceLocation {
            evidence: "Sn7".to_owned(),
            resource: None,
            new_package_name: "Evidence".to_owned(),
            new_package_language: None,
            text: "reviews/a.md".to_owned(),
            language: "en".to_owned(),
        }
    );
    // One undo takes all of it back.
    assert!(session.undo().is_some());
    assert!(compare::semantic_compare(&original, session.document()).is_empty());
    assert_eq!(session.can_undo(), None);
    let records = session.records().len();

    // A refusal, and a location that is that already, record nothing.
    let now = view(session.document(), "en");
    let refused = session.set_evidence_location(&now, "G1", place, "a.md", "en");
    assert!(refused.is_err());
    let cited = Place {
        resource: Some("RES_report"),
        new_package_name: "Evidence",
        new_package_language: None,
    };
    let same = session.set_evidence_location(
        &now,
        "Sn1",
        cited,
        "https://example.org/reports/brake-0412.pdf",
        "en",
    );
    assert!(matches!(same, Ok(None)), "{same:?}");
    assert_eq!(session.records().len(), records);
}

fn registers_sample() -> Document {
    let path = format!(
        "{}/../../testdata/sacm/problems-registers.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    match xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    }
}

#[test]
fn a_resource_removed_is_one_command_that_undo_restores_exactly() {
    let original = registers_sample();
    let mut session = Session::new(original.clone(), 1);
    let record = session
        .remove_resource("RES_old")
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(session.revision(), 2);
    assert_eq!(
        record.command,
        Command::RemoveResource {
            resource: "RES_old".to_owned()
        }
    );
    assert_eq!(record.deleted, ["RES_old"]);
    assert!(record.created.is_empty());
    assert!(!session.document().contains("RES_old"));
    // Undo gives back the very document, ids and all; redo takes it again.
    assert!(session.undo().is_some());
    assert!(*session.document() == original, "undo did not restore it");
    assert!(session.redo().is_some());
    assert!(!session.document().contains("RES_old"));
    // Run again from its record, as a proposal is: the same change.
    let mut again = Session::new(original.clone(), 1);
    let ran = again.run(&record.command, "en");
    assert!(matches!(ran, Ok(Some(_))), "{ran:?}");
    assert!(*again.document() == *session.document());

    // A refusal records nothing: the Resource is gone now, and Sn1 is no
    // Resource.
    let records = session.records().len();
    let gone = session.run(&record.command, "en");
    assert_eq!(gone, Err(af_session::RunError::Refused("AF-EVID-006")));
    assert!(session.remove_resource("Sn1").is_err());
    assert_eq!(session.records().len(), records);
}

#[test]
fn a_version_given_is_one_command_that_undo_restores_exactly() {
    use af_registers::edit::ArtifactPlace;
    use af_session::ArtifactField;
    let original = evidence_sample();
    let mut session = Session::new(original.clone(), 1);
    let now = view(session.document(), "en");
    let place = ArtifactPlace {
        artifact: None,
        new_package_name: "Evidence",
        new_package_language: None,
    };
    // Sn7 cites nothing: a new Artifact, and the reference citing it.
    let record = match session.set_evidence_artifact(
        &now,
        "Sn7",
        place,
        ArtifactField::Version,
        "v1",
        Some("ja"),
    ) {
        Ok(Some(record)) => record,
        other => panic!("{other:?}"),
    };
    assert_eq!(session.revision(), 2);
    assert_eq!(record.created.len(), 1);
    assert!(record.changed.iter().any(|id| id == "Sn7"));
    assert_eq!(
        record.command,
        Command::SetEvidenceArtifact {
            evidence: "Sn7".to_owned(),
            artifact: None,
            new_package_name: "Evidence".to_owned(),
            new_package_language: None,
            field: ArtifactField::Version,
            text: "v1".to_owned(),
            // A version is in no language: none is recorded.
            language: None,
        }
    );
    let after = session.document().clone();
    assert!(session.undo().is_some());
    assert!(*session.document() == original, "undo did not restore it");
    // Run again from its record, as a proposal is: the same change.
    let ran = session.run(&record.command, "en");
    assert!(matches!(ran, Ok(Some(_))), "{ran:?}");
    assert!(*session.document() == after);
    // A refusal records nothing.
    let records = session.records().len();
    let now = view(session.document(), "en");
    assert!(
        session
            .set_evidence_artifact(&now, "G1", place, ArtifactField::Date, "x", None)
            .is_err()
    );
    assert_eq!(session.records().len(), records);
}

#[test]
fn w101_a_citation_is_one_command_that_undo_restores_exactly() {
    let original = evidence_sample();
    let mut session = Session::new(original.clone(), 1);
    let now = view(session.document(), "en");
    // Sn2 cites the Artifact Sn1 cites: only the reference changes.
    let record = match session.cite_evidence(&now, "Sn2", "ART_report") {
        Ok(record) => record,
        other => panic!("{other:?}"),
    };
    assert_eq!(session.revision(), 2);
    assert!(record.created.is_empty());
    assert_eq!(record.changed, ["Sn2"]);
    assert_eq!(
        record.command,
        Command::CiteEvidence {
            evidence: "Sn2".to_owned(),
            element: "ART_report".to_owned(),
        }
    );
    let after = session.document().clone();
    assert!(session.undo().is_some());
    assert!(*session.document() == original, "undo did not restore it");
    // Run again from its record, as a proposal is: the same change.
    let ran = session.run(&record.command, "en");
    assert!(matches!(ran, Ok(Some(_))), "{ran:?}");
    assert!(*session.document() == after);
    // Cited again, it is refused (AF-EVID-012), and nothing is recorded.
    let records = session.records().len();
    let revision = session.revision();
    let ran = session.run(&record.command, "en");
    assert!(
        matches!(ran, Err(af_session::RunError::Refused("AF-EVID-012"))),
        "{ran:?}"
    );
    assert_eq!(session.records().len(), records);
    assert_eq!(session.revision(), revision);
}

#[test]
fn w104_a_stopped_citation_is_one_command_that_undo_restores_exactly() {
    let original = evidence_sample();
    let mut session = Session::new(original.clone(), 1);
    let now = view(session.document(), "en");
    // Sn4 stops citing the Resource Sn5 cites too: only its reference changes.
    let record = match session.stop_citing(&now, "Sn4", "RES_shared") {
        Ok(record) => record,
        other => panic!("{other:?}"),
    };
    assert_eq!(session.revision(), 2);
    assert!(record.created.is_empty());
    assert!(record.deleted.is_empty());
    assert_eq!(record.changed, ["Sn4"]);
    assert_eq!(
        record.command,
        Command::StopCiting {
            evidence: "Sn4".to_owned(),
            element: "RES_shared".to_owned(),
        }
    );
    assert!(session.document().get("RES_shared").is_some());
    let after = session.document().clone();
    // One undo step restores it exactly.
    assert!(session.undo().is_some());
    assert!(*session.document() == original, "undo did not restore it");
    assert_eq!(session.revision(), 3);
    assert!(session.undo().is_none(), "more than one step");
    assert!(session.redo().is_some());
    assert!(*session.document() == after);
    assert!(session.undo().is_some());
    // Run again from its record, as a proposal is: the same change.
    let ran = session.run(&record.command, "en");
    assert!(matches!(ran, Ok(Some(_))), "{ran:?}");
    assert!(*session.document() == after);
    // Stopped again, it is refused (AF-EVID-017), and nothing is recorded.
    let records = session.records().len();
    let revision = session.revision();
    let ran = session.run(&record.command, "en");
    assert!(
        matches!(ran, Err(af_session::RunError::Refused("AF-EVID-017"))),
        "{ran:?}"
    );
    assert_eq!(session.records().len(), records);
    assert_eq!(session.revision(), revision);
    // Through JSON, as a proposal holds it.
    let json = serde_json::to_value(&record.command).expect("written");
    assert_eq!(
        json,
        serde_json::json!({"command": "stopCiting", "evidence": "Sn4", "element": "RES_shared"})
    );
}

#[test]
fn issue_1362_an_artifact_name_is_one_command_in_its_language_that_undo_restores() {
    use af_registers::edit::ArtifactPlace;
    use af_session::ArtifactField;
    let original = evidence_sample();
    let mut session = Session::new(original.clone(), 1);
    let now = view(session.document(), "en");
    let place = ArtifactPlace {
        artifact: None,
        new_package_name: "Evidence",
        new_package_language: None,
    };
    // Sn7 cites nothing: a new Artifact holding the name alone.
    let record = match session.set_evidence_artifact(
        &now,
        "Sn7",
        place,
        ArtifactField::Name,
        "Rig log",
        Some("en"),
    ) {
        Ok(Some(record)) => record,
        other => panic!("{other:?}"),
    };
    assert_eq!(record.created.len(), 1);
    let artifact = |artifact: Option<String>, field: ArtifactField, language: &str| {
        Command::SetEvidenceArtifact {
            evidence: "Sn7".to_owned(),
            artifact,
            new_package_name: "Evidence".to_owned(),
            new_package_language: None,
            field,
            text: "Rig log".to_owned(),
            language: Some(language.to_owned()),
        }
    };
    let command = artifact(None, ArtifactField::Name, "en");
    assert_eq!(record.command, command);
    // The name is a text in a language (LG6): the one it is written in.
    let two = af_terms::text::EditLanguages::of(&original, "en");
    assert_eq!(
        command.edit_language(&original, &two),
        Ok(Some("en".to_owned()))
    );
    let third = artifact(None, ArtifactField::Name, "de");
    assert_eq!(third.edit_language(&original, &two), Err("de".to_owned()));
    // A version's language is not one asked.
    let version = artifact(None, ArtifactField::Version, "de");
    assert_eq!(version.edit_language(&original, &two), Ok(None));
    let after = session.document().clone();
    assert!(session.undo().is_some());
    assert!(*session.document() == original, "undo did not restore it");
    let ran = session.run(&record.command, "en");
    assert!(matches!(ran, Ok(Some(_))), "{ran:?}");
    assert!(*session.document() == after);
    // The name it has now may be written again in its own language.
    let named = after
        .elements()
        .find(|element| {
            element.kind() == sacm::model::ElementKind::Artifact
                && element.name().and_then(|name| name.content()) == Some("Rig log")
        })
        .map(|element| element.id().as_str().to_owned())
        .expect("the Artifact made");
    let held = artifact(Some(named), ArtifactField::Name, "en");
    assert_eq!(held.held_name_language(&after), Some(Some("en".to_owned())));
}

#[test]
fn the_uninstantiated_mark_is_one_command_that_undo_restores_exactly() {
    let original = pattern_sample();
    let mut session = Session::new(original.clone(), 1);
    let now = view(session.document(), "en");
    let record = match session.set_uninstantiated(&now, "cl_top", true) {
        Ok(Some(record)) => record,
        other => panic!("{other:?}"),
    };
    assert_eq!(session.revision(), 2);
    assert!(record.created.is_empty() && record.deleted.is_empty());
    assert_eq!(record.changed, ["cl_top"]);
    assert_eq!(
        record.command,
        Command::SetUninstantiated {
            element: "cl_top".to_owned(),
            uninstantiated: true,
        }
    );
    assert!(
        session
            .document()
            .get("cl_top")
            .is_some_and(|element| element.is_abstract())
    );
    let after = session.document().clone();
    assert!(session.undo().is_some());
    assert!(*session.document() == original, "undo did not restore it");
    // Run again from its record, as a proposal is: the same change.
    let ran = session.run(&record.command, "en");
    assert!(matches!(ran, Ok(Some(_))), "{ran:?}");
    assert!(*session.document() == after);
    // Set to what it is, nothing is recorded; a refusal records nothing.
    let records = session.records().len();
    let now = view(session.document(), "en");
    assert!(matches!(
        session.set_uninstantiated(&now, "cl_top", true),
        Ok(None)
    ));
    assert!(session.set_uninstantiated(&now, "nothing", true).is_err());
    assert_eq!(session.records().len(), records);
}

#[test]
fn a_ball_and_its_label_are_each_one_command_that_undo_restores_exactly() {
    use af_gsn::commands::TextField;
    use af_gsn::view::MultiplicityKind;
    let original = pattern_sample();
    let mut session = Session::new(original.clone(), 1);
    let line = Line {
        relationship: "inf_1",
        from: "ar_1",
        to: "cl_sub_2",
    };
    let now = view(session.document(), "en");
    // The ball and the uninstantiated mark it brings (PT6): one command.
    let record = match session.set_multiplicity(&now, line, Some(MultiplicityKind::Many)) {
        Ok(Some(record)) => record,
        other => panic!("{other:?}"),
    };
    assert_eq!(session.revision(), 2);
    assert_eq!(
        record.command,
        Command::SetMultiplicity {
            relationship: "inf_1".to_owned(),
            from: "ar_1".to_owned(),
            to: "cl_sub_2".to_owned(),
            multiplicity: Some(MultiplicityKind::Many),
        }
    );
    let balled = session.document().clone();
    assert!(
        balled
            .get("cl_sub_2")
            .is_some_and(|element| element.is_abstract())
    );
    // The label: one command more.
    let now = view(session.document(), "en");
    let labelled = match session.set_text(
        &now,
        "cl_sub_2",
        TextField::MultiplicityLabel,
        "one per hazard",
        "en",
    ) {
        Ok(Some(record)) => record,
        other => panic!("{other:?}"),
    };
    assert_eq!(session.revision(), 3);
    let after = session.document().clone();
    // Undo takes back one step each.
    assert!(session.undo().is_some());
    assert!(*session.document() == balled, "undo of the label");
    assert!(session.undo().is_some());
    assert!(*session.document() == original, "undo of the ball");
    // Run again from their records, as a proposal is: the same change.
    let ran = session.run(&record.command, "en");
    assert!(matches!(ran, Ok(Some(_))), "{ran:?}");
    let ran = session.run(&labelled.command, "en");
    assert!(matches!(ran, Ok(Some(_))), "{ran:?}");
    assert!(*session.document() == after);
    // The command serializes as a proposal holds it.
    let json = serde_json::to_value(&record.command).unwrap_or_default();
    assert_eq!(json["command"], "setMultiplicity");
    assert_eq!(json["multiplicity"], "many");
    // Set to what it is, nothing is recorded; a refusal records nothing.
    let records = session.records().len();
    let now = view(session.document(), "en");
    assert!(matches!(
        session.set_multiplicity(&now, line, Some(MultiplicityKind::Many)),
        Ok(None)
    ));
    let unknown = Line {
        relationship: "nothing",
        from: "ar_1",
        to: "cl_sub_2",
    };
    assert!(
        session
            .set_multiplicity(&now, unknown, Some(MultiplicityKind::Many))
            .is_err()
    );
    assert_eq!(session.records().len(), records);
}

/// W65 (pattern templates plan, TP20): in a case, adding pattern notation
/// is refused with AF-EDIT-069 and records nothing, from a call and from a
/// command run again as a proposal runs it; removing it is one command that
/// undo restores exactly.
#[test]
fn a_case_refuses_adding_pattern_notation_and_undo_restores_each_removal() {
    use af_gsn::commands::{AddError, Refusal, TextField};
    use af_gsn::view::MultiplicityKind;
    let original = read_sample("pattern.sacm.xmi", false);
    let mut session = Session::new(original.clone(), 1);
    let now = view(session.document(), "en");
    let ball_line = now
        .edges
        .iter()
        .find(|edge| {
            edge.to == "G2"
                && edge
                    .multiplicity
                    .as_ref()
                    .is_some_and(|ball| ball.label.is_some())
        })
        .expect("setup: G2's labelled ball")
        .clone();
    let line = Line {
        relationship: &ball_line.relationship,
        from: &ball_line.from,
        to: &ball_line.to,
    };
    let refused = |result: Result<Option<af_session::ChangeRecord>, AddError>| {
        assert!(
            matches!(result, Err(AddError::Refused(Refusal::PatternOnly))),
            "{result:?}"
        );
    };
    refused(session.set_uninstantiated(&now, "G1", true));
    refused(session.set_multiplicity(&now, line, Some(MultiplicityKind::Optional)));
    refused(session.set_text(
        &now,
        "G2",
        TextField::MultiplicityLabel,
        "one per item",
        "en",
    ));
    let commands = [
        Command::SetUninstantiated {
            element: "G1".to_owned(),
            uninstantiated: true,
        },
        Command::SetMultiplicity {
            relationship: ball_line.relationship.clone(),
            from: ball_line.from.clone(),
            to: ball_line.to.clone(),
            // A hollow ball where the file has a solid one.
            multiplicity: Some(MultiplicityKind::Optional),
        },
    ];
    for command in &commands {
        assert!(session.run(command, "en").is_err(), "{command:?}");
    }
    assert_eq!(session.revision(), 1, "nothing made a revision");
    assert!(session.records().is_empty(), "nothing recorded");
    assert!(*session.document() == original);

    // The label removed alone: one command, undone exactly.
    let record = match session.set_text(&now, "G2", TextField::MultiplicityLabel, "", "en") {
        Ok(Some(record)) => record,
        other => panic!("{other:?}"),
    };
    assert!(record.created.is_empty() && !record.deleted.is_empty());
    let unlabelled = session.document().clone();
    assert!(
        unlabelled
            .get("G2")
            .is_some_and(|element| element.is_abstract()),
        "the mark stays"
    );
    // Then the ball removed: one command more.
    let now = view(session.document(), "en");
    let removed = match session.set_multiplicity(&now, line, None) {
        Ok(Some(record)) => record,
        other => panic!("{other:?}"),
    };
    assert_eq!(session.revision(), 3);
    let after = session.document().clone();
    assert!(session.undo().is_some());
    assert!(*session.document() == unlabelled, "undo of the ball");
    assert!(session.undo().is_some());
    assert!(*session.document() == original, "undo of the label");
    // Run again from their records, as a proposal is: the same change.
    assert!(matches!(session.run(&record.command, "en"), Ok(Some(_))));
    assert!(matches!(session.run(&removed.command, "en"), Ok(Some(_))));
    assert!(*session.document() == after);
}

#[test]
fn a_module_added_renamed_and_removed_is_each_one_command_that_undo_restores_exactly() {
    let original = sample();
    let mut session = Session::new(original.clone(), 1);
    // Added beside the sample's one argument package; recorded as written,
    // without the space around the name.
    let (added, record) = match session.add_module(Some("argpkg_braking"), " Steering  ") {
        Ok(made) => made,
        Err(error) => panic!("{error}"),
    };
    assert_eq!(session.revision(), 2);
    assert_eq!(
        record.command,
        Command::AddModule {
            beside: Some("argpkg_braking".to_owned()),
            name: "Steering".to_owned(),
        }
    );
    assert_eq!(record.given.first(), Some(&added.element));
    let with_module = session.document().clone();
    // Renamed: one command more.
    let renamed = match session.rename_module(&added.element, "Chassis ") {
        Ok(Some(record)) => record,
        other => panic!("{other:?}"),
    };
    assert_eq!(
        renamed.command,
        Command::RenameModule {
            element: added.element.clone(),
            name: "Chassis".to_owned(),
        }
    );
    assert_eq!(session.revision(), 3);
    let after_rename = session.document().clone();
    // Removed: one command more.
    let removed = match session.remove_module(&added.element) {
        Ok(record) => record,
        Err(error) => panic!("{error}"),
    };
    assert_eq!(session.revision(), 4);
    assert!(*session.document() == original, "as before the add");
    // Undo takes back one step each.
    assert!(session.undo().is_some());
    assert!(*session.document() == after_rename, "undo of the removal");
    assert!(session.undo().is_some());
    assert!(*session.document() == with_module, "undo of the rename");
    assert!(session.undo().is_some());
    assert!(*session.document() == original, "undo of the add");
    // Run again from their records, as a proposal is: the same changes.
    for command in [&record.command, &renamed.command, &removed.command] {
        let ran = session.run(command, "en");
        assert!(matches!(ran, Ok(Some(_))), "{command:?}: {ran:?}");
    }
    assert!(*session.document() == original);
    // The commands serialize as a proposal holds them.
    let json = |command: &Command| serde_json::to_value(command).unwrap_or_default();
    assert_eq!(json(&record.command)["command"], "addModule");
    assert_eq!(json(&record.command)["beside"], "argpkg_braking");
    assert_eq!(json(&renamed.command)["command"], "renameModule");
    assert_eq!(json(&removed.command)["command"], "removeModule");
    // A refusal records nothing; a name it has already, nothing either.
    let records = session.records().len();
    assert!(session.add_module(None, " ").is_err());
    assert!(session.add_module(None, "BrakingArgumentPackage").is_err());
    assert!(session.rename_module("cl_top", "Steering").is_err());
    assert!(session.remove_module("argpkg_braking").is_err());
    assert!(matches!(
        session.rename_module("argpkg_braking", "BrakingArgumentPackage"),
        Ok(None)
    ));
    assert_eq!(session.records().len(), records);
    assert!(*session.document() == original);
}

#[test]
fn a_module_added_inside_another_is_one_command_that_undo_restores_exactly() {
    // MX21 (a): inside the sample's argument package, which holds an
    // argument, it is refused; inside an empty module made beside it, made.
    let original = sample();
    let mut session = Session::new(original.clone(), 1);
    let records = session.records().len();
    assert!(
        session
            .add_module_inside("argpkg_braking", "Steering")
            .is_err()
    );
    assert_eq!(session.records().len(), records);
    assert!(*session.document() == original);
    let (outer, _) = match session.add_module(Some("argpkg_braking"), "Vehicle") {
        Ok(made) => made,
        Err(error) => panic!("{error}"),
    };
    let with_outer = session.document().clone();
    let (inner, record) = match session.add_module_inside(&outer.element, " Steering ") {
        Ok(made) => made,
        Err(error) => panic!("{error}"),
    };
    assert_eq!(
        record.command,
        Command::AddModuleInside {
            inside: outer.element.clone(),
            name: "Steering".to_owned(),
        }
    );
    assert_eq!(record.given.first(), Some(&inner.element));
    let held = session
        .document()
        .get(&inner.element)
        .and_then(|package| package.parent())
        .map(|parent| parent.id().as_str().to_owned());
    assert_eq!(held.as_deref(), Some(outer.element.as_str()));
    let after = session.document().clone();
    assert!(session.undo().is_some());
    assert!(*session.document() == with_outer, "undo of the add inside");
    let ran = session.run(&record.command, "en");
    assert!(matches!(ran, Ok(Some(_))), "{ran:?}");
    assert!(*session.document() == after, "run again from its record");
    let json = serde_json::to_value(&record.command).unwrap_or_default();
    assert_eq!(json["command"], "addModuleInside");
    assert_eq!(json["inside"], outer.element.as_str());
}

#[test]
fn an_away_element_added_is_one_command_that_undo_restores_exactly() {
    let path = format!(
        "{}/../../testdata/sacm/modular.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let original = match xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => output.document().clone(),
        Err(error) => panic!("setup: {error:?}"),
    };
    let mut session = Session::new(original.clone(), 1);
    let now = view(session.document(), "en");
    // An away goal as context of G1, citing BG1 of the braking module.
    let (added, record) = match session.add_away(&now, "G1", ElementKind::Goal, "BG1", true) {
        Ok(made) => made,
        Err(error) => panic!("{error}"),
    };
    assert_eq!(session.revision(), 2);
    assert_eq!(
        record.command,
        Command::AddAway {
            parent: "G1".to_owned(),
            kind: ElementKind::Goal,
            cites: "BG1".to_owned(),
            as_context: true,
            module: None,
        }
    );
    assert_eq!(record.given.first(), Some(&added.element));
    let with_away = session.document().clone();
    // Undo takes it back exactly; redo puts it back.
    assert!(session.undo().is_some());
    assert!(*session.document() == original, "undo of the add");
    assert!(session.redo().is_some());
    assert!(*session.document() == with_away, "redo of the add");
    assert!(session.undo().is_some());
    // Run again from its record, as a proposal is: the same change.
    let ran = session.run(&record.command, "en");
    assert!(matches!(ran, Ok(Some(_))), "{ran:?}");
    assert!(compare::semantic_compare(&with_away, session.document()).is_empty());
    // It serializes as a proposal holds it; an assumption is always context.
    let json = serde_json::to_value(&record.command).unwrap_or_default();
    assert_eq!(json["command"], "addAway");
    assert_eq!(json["asContext"], true);
    let now = view(session.document(), "en");
    let (_, assumption) = match session.add_away(&now, "G1", ElementKind::Assumption, "BA1", true) {
        Ok(made) => made,
        Err(error) => panic!("{error}"),
    };
    assert!(matches!(
        assumption.command,
        Command::AddAway {
            as_context: false,
            ..
        }
    ));
    // A refusal records nothing and changes nothing.
    let records = session.records().len();
    let before = session.document().clone();
    let now = view(session.document(), "en");
    assert!(
        session
            .add_away(&now, "G1", ElementKind::Goal, "S1", false)
            .is_err()
    );
    assert!(
        session
            .add_away(&now, "away_goal_cited", ElementKind::Goal, "BG1", false)
            .is_err()
    );
    assert_eq!(session.records().len(), records);
    assert!(*session.document() == before);
}

#[test]
fn the_public_mark_is_one_command_that_undo_restores_exactly() {
    // W67 (MX16): Steering has no interface, so setting it makes one and
    // its citation, together, one step.
    let original = read_sample("modular-public.sacm.xmi", false);
    let mut session = Session::new(original.clone(), 1);
    let now = view(session.document(), "en");
    let record = match session.set_public(&now, "SG1", true, None) {
        Ok(Some(record)) => record,
        other => panic!("{other:?}"),
    };
    assert_eq!(session.revision(), 2);
    assert_eq!(record.created.len(), 2, "the interface and its citation");
    assert_eq!(
        record.command,
        Command::SetPublic {
            element: "SG1".to_owned(),
            public: true,
            module: None,
        }
    );
    let after = session.document().clone();
    assert!(session.undo().is_some());
    assert!(*session.document() == original, "undo did not restore it");
    // Run again from its record, as a proposal is: the same change.
    let ran = session.run(&record.command, "en");
    assert!(matches!(ran, Ok(Some(_))), "{ran:?}");
    assert!(*session.document() == after);
    // Set to what it is, nothing is recorded; a refusal records nothing.
    let records = session.records().len();
    let now = view(session.document(), "en");
    assert!(matches!(
        session.set_public(&now, "SG1", true, None),
        Ok(None)
    ));
    assert!(session.set_public(&now, "BA1", false, None).is_err());
    assert_eq!(session.records().len(), records);
    // Cleared, one step that undo takes back.
    assert!(matches!(
        session.set_public(&now, "SG1", false, None),
        Ok(Some(_))
    ));
    assert!(session.undo().is_some());
    assert!(*session.document() == after);
}

#[test]
fn the_contract_mark_is_one_command_that_undo_restores_exactly() {
    // W70 (MX18): the declaration and the tag, together, one step.
    let original = read_sample("modular-contract.sacm.xmi", false);
    let mut session = Session::new(original.clone(), 1);
    let now = view(session.document(), "en");
    let record = match session.set_supported_by_contract(&now, "G1", false) {
        Ok(None) => match session.set_supported_by_contract(&now, "G3", true) {
            Ok(Some(record)) => record,
            other => panic!("{other:?}"),
        },
        other => panic!("G1 has no mark to clear: {other:?}"),
    };
    assert_eq!(session.revision(), 2);
    assert_eq!(record.created.len(), 1, "the tag");
    assert_eq!(
        record.command,
        Command::SetSupportedByContract {
            element: "G3".to_owned(),
            supported_by_contract: true,
        }
    );
    let after = session.document().clone();
    assert!(session.undo().is_some());
    assert!(*session.document() == original, "undo did not restore it");
    // Run again from its record, as a proposal is: the same change.
    let ran = session.run(&record.command, "en");
    assert!(matches!(ran, Ok(Some(_))), "{ran:?}");
    assert!(*session.document() == after);
    // A refusal records nothing: G1 is supported (AF-EDIT-077), S1 no Goal.
    let records = session.records().len();
    let now = view(session.document(), "en");
    assert!(session.set_supported_by_contract(&now, "G1", true).is_err());
    assert!(session.set_supported_by_contract(&now, "S1", true).is_err());
    assert_eq!(session.records().len(), records);
    // Cleared, one step that undo takes back.
    assert!(matches!(
        session.set_supported_by_contract(&now, "G2", false),
        Ok(Some(_))
    ));
    assert!(session.undo().is_some());
    assert!(*session.document() == after);
}

/// W79 (pattern templates plan, T3): a parameter is declared by one
/// command, `declareParameter`, that undo takes back exactly and that runs
/// again from its record, as a proposal runs it, its term given the id a
/// later command names; its definition is then set, and an unused one
/// removed, by the glossary's commands. In a case it is refused with
/// AF-EDIT-091 and records nothing.
#[test]
fn a_parameter_is_declared_by_a_command_undo_restores_and_a_case_refuses() {
    use af_gsn::commands::{AddError, Refusal};
    use af_gsn::parameters::parameters;
    use af_terms::edit::TermField;
    let original = read_sample("pattern-file.sacm.xmi", false);
    let mut session = Session::new(original.clone(), 1);
    let (declared, record) =
        match session.declare_parameter("{threat}", "A threat to a command.", "Glossary", None) {
            Ok(made) => made,
            Err(error) => panic!("{error:?}"),
        };
    let json = serde_json::to_value(&record.command).expect("serializes");
    assert_eq!(
        json,
        serde_json::json!({
            "command": "declareParameter", "token": "{threat}",
            "definition": "A threat to a command.", "newPackageName": "Glossary"
        })
    );
    let defined = match session.set_term_text(&declared.term, TermField::Definition, "脅威。", "ja")
    {
        Ok(Some(record)) => record,
        other => panic!("{other:?}"),
    };
    let after = session.document().clone();
    let listed = parameters(&after, "ja");
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[1].token, "{threat}");
    assert_eq!(listed[1].definition.as_deref(), Some("脅威。"));
    assert!(session.undo().is_some());
    assert!(session.undo().is_some());
    assert!(*session.document() == original);
    let mut given = std::collections::HashMap::new();
    let made = session
        .run(&record.command, "en")
        .expect("ran")
        .expect("made");
    given.insert(declared.term.clone(), made.given[0].clone());
    let again = defined.command.with_ids(&given);
    assert!(matches!(session.run(&again, "en"), Ok(Some(_))));
    assert!(*session.document() == after);

    // In a case: refused from a call and from a record, nothing recorded.
    let case = sample();
    let mut session = Session::new(case.clone(), 1);
    assert!(matches!(
        session.declare_parameter("{threat}", "", "Glossary", None),
        Err(AddError::Refused(Refusal::ParameterPatternOnly))
    ));
    assert!(matches!(
        session.run(&record.command, "en"),
        Err(af_session::RunError::Refused("AF-EDIT-091"))
    ));
    assert_eq!(session.revision(), 1);
    assert!(session.records().is_empty());
    assert!(*session.document() == case);
}

/// W77, W78 (pattern templates plan, T2): a topic of a pattern's
/// description and an element's participant text are each one command that
/// undo takes back exactly and that runs again from its record, as a
/// proposal runs it; it serializes as `setPatternText` and `setText`. In a
/// case each is refused with AF-EDIT-090 and records nothing.
#[test]
fn a_patterns_description_is_set_by_commands_undo_restores_and_a_case_refuses() {
    use af_gsn::commands::{AddError, Refusal, TextField};
    use af_gsn::pattern::{PatternTopic, participant, pattern_text};
    let original = read_sample("pattern-file.sacm.xmi", false);
    let mut session = Session::new(original.clone(), 1);
    let topic = match session.set_pattern_text(PatternTopic::Motivation, "Many alike claims.", "en")
    {
        Ok(Some(record)) => record,
        other => panic!("{other:?}"),
    };
    let json = serde_json::to_value(&topic.command).expect("serializes");
    assert_eq!(
        json,
        serde_json::json!({
            "command": "setPatternText", "topic": "Motivation",
            "text": "Many alike claims.", "language": "en"
        })
    );
    let now = view(session.document(), "ja");
    let element = match session.set_text(&now, "G2", TextField::Participant, "主張。", "ja") {
        Ok(Some(record)) => record,
        other => panic!("{other:?}"),
    };
    let after = session.document().clone();
    assert_eq!(
        pattern_text(&after, PatternTopic::Motivation, "en").as_deref(),
        Some("Many alike claims.")
    );
    assert_eq!(participant(&after, "G2", "ja").as_deref(), Some("主張。"));
    assert!(session.undo().is_some());
    assert!(session.undo().is_some());
    assert!(*session.document() == original);
    for record in [&topic, &element] {
        assert!(matches!(session.run(&record.command, "en"), Ok(Some(_))));
    }
    assert!(*session.document() == after);

    // In a case: refused from a call and from a record, nothing recorded.
    let case = sample();
    let mut session = Session::new(case.clone(), 1);
    let now = view(session.document(), "en");
    let goal = now.nodes.first().expect("a node").id.clone();
    assert!(matches!(
        session.set_pattern_text(PatternTopic::Intent, "x", "en"),
        Err(AddError::Refused(Refusal::DescriptionPatternOnly))
    ));
    assert!(matches!(
        session.set_text(&now, &goal, TextField::Participant, "x", "en"),
        Err(AddError::Refused(Refusal::DescriptionPatternOnly))
    ));
    for command in [
        topic.command.clone(),
        Command::SetText {
            element: goal.clone(),
            field: TextField::Participant,
            text: "x".to_owned(),
            language: "en".to_owned(),
        },
    ] {
        assert!(
            matches!(
                session.run(&command, "en"),
                Err(af_session::RunError::Refused("AF-EDIT-090"))
            ),
            "{command:?}"
        );
    }
    assert_eq!(session.revision(), 1);
    assert!(session.records().is_empty());
    assert!(*session.document() == case);
}

/// W83 to W85 (pattern plan G5): adding a choice, its label and its removal
/// are each one command that undo restores exactly, and that runs again
/// from its record as a proposal runs it; in a case adding one is refused
/// with AF-EDIT-069 and removing one is still one command.
#[test]
fn a_choice_its_label_and_its_removal_are_each_one_command_that_undo_restores() {
    use af_gsn::commands::{AddError, Refusal, TextField};
    use af_gsn::view::NodeKind;
    let original = read_sample("pattern-choice.sacm.xmi", false);
    let mut session = Session::new(original.clone(), 1);
    let now = view(session.document(), "en");
    // G2 is over G5, G6 and G7, one inference each: one command makes the choice.
    let (choice, record) = match session.add_choice(&now, "G2") {
        Ok(added) => added,
        Err(error) => panic!("{error:?}"),
    };
    assert_eq!(session.revision(), 2);
    assert_eq!(
        record.command,
        Command::AddChoice {
            element: "G2".to_owned()
        }
    );
    let json = serde_json::to_value(&record.command).unwrap_or_default();
    assert_eq!(json["command"], "addChoice");
    let chosen = session.document().clone();
    let now = view(session.document(), "en");
    assert!(
        now.nodes
            .iter()
            .any(|node| node.id == choice && node.kind == NodeKind::Choice)
    );
    // The label: one command more.
    let labelled = match session.set_text(&now, &choice, TextField::Statement, "1 of 2", "en") {
        Ok(Some(record)) => record,
        other => panic!("{other:?}"),
    };
    assert_eq!(session.revision(), 3);
    let after = session.document().clone();
    assert!(session.undo().is_some());
    assert!(*session.document() == chosen, "undo of the label");
    assert!(session.undo().is_some());
    assert!(*session.document() == original, "undo of the choice");
    // Run again from their records: the same change.
    let ran = session.run(&record.command, "en");
    assert!(matches!(ran, Ok(Some(_))), "{ran:?}");
    let ran = session.run(&labelled.command, "en");
    assert!(matches!(ran, Ok(Some(_))), "{ran:?}");
    assert!(*session.document() == after);
    // Removed: one command, undone exactly.
    let now = view(session.document(), "en");
    let removed = match session.remove_choice(&now, &choice) {
        Ok(record) => record,
        Err(error) => panic!("{error:?}"),
    };
    assert_eq!(
        removed.command,
        Command::RemoveChoice {
            element: choice.clone()
        }
    );
    assert!(session.undo().is_some());
    assert!(*session.document() == after, "undo of the removal");

    // In a case: adding is refused and records nothing; removal is one command.
    let path = format!(
        "{}/../../testdata/sacm/pattern-choice.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("setup: {path}: {error}"))
        .replacen(r#" isAbstract="true""#, "", 1);
    let case = match xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => output.document().clone(),
        Err(error) => panic!("setup: {error:?}"),
    };
    let mut session = Session::new(case.clone(), 1);
    let now = view(session.document(), "en");
    assert!(
        matches!(
            session.add_choice(&now, "G2"),
            Err(AddError::Refused(Refusal::PatternOnly))
        ),
        "a case adds no choice"
    );
    assert!(
        session
            .run(
                &Command::AddChoice {
                    element: "G2".to_owned()
                },
                "en"
            )
            .is_err()
    );
    assert!(session.records().is_empty() && *session.document() == case);
    let removed = session.remove_choice(&now, "Ch1");
    assert!(removed.is_ok(), "{removed:?}");
    assert!(session.undo().is_some());
    assert!(*session.document() == case);
}

#[test]
fn an_id_reserved_is_given_in_no_state_of_the_history() {
    // A review names elements by id, and the core reserves those ids
    // (#1094): every state undo and redo return to keeps the reservation.
    let mut session = Session::new(sample(), 1);
    let first = add_solution(&mut session);
    add_solution(&mut session);
    assert!(session.undo().is_some());
    session.reserve_ids([first.as_str()]);
    session.reserve_ids([first.as_str()]);
    for state in 1..=3 {
        let document = session
            .document_at(state)
            .unwrap_or_else(|| panic!("setup: state {state}"));
        assert!(document.is_id_reserved(&first), "state {state}");
    }
    // Back before the add, whose state was kept before the reservation:
    // the next Solution is given another id.
    assert!(session.undo().is_some());
    assert!(session.document().get(&first).is_none());
    let again = add_solution(&mut session);
    assert_ne!(again, first);
}

#[test]
fn a_document_taken_whole_keeps_the_ids_reserved() {
    // A recovery copy restored, or a proposal accepted, replaces the
    // document by one that holds no reservation of the session's (#1094).
    let takes: [fn(&mut Session, Document) -> bool; 2] = [
        |session, document| session.restore(document).is_some(),
        |session, document| session.accept(document, "P1").is_some(),
    ];
    for take in takes {
        let mut session = Session::new(sample(), 1);
        let first = add_solution(&mut session);
        session.reserve_ids([first.as_str()]);
        assert!(take(&mut session, sample()), "setup");
        assert!(session.document().is_id_reserved(&first));
        let again = add_solution(&mut session);
        assert_ne!(again, first);
    }
}

/// A case whose `Artifact` `A_lone` nothing cites (#1380).
fn uncited_artifact_sample() -> Document {
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="Safe"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1" referencedArtifactElement="A_cited"><name content="Tests"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1" source="Sn1" target="G1"><name content="AE1"/></argumentElement>
  </argumentPackage>
  <artifactPackage xmi:id="a"><name content="A"/>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A_cited"><name content="Test report"/></artifactElement>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A_lone" version="1"><name content="Old report"/><description xmi:id="d_lone"><content><value lang="en" content="Before the rig changed."/></content></description></artifactElement>
  </artifactPackage>
</sacm:AssuranceCasePackage>"#;
    match xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    }
}

#[test]
fn an_artifact_removed_is_one_command_that_undo_restores_exactly() {
    let original = uncited_artifact_sample();
    let mut session = Session::new(original.clone(), 1);
    let record = session
        .remove_artifact("A_lone")
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(session.revision(), 2);
    assert_eq!(
        record.command,
        Command::RemoveArtifact {
            artifact: "A_lone".to_owned()
        }
    );
    assert_eq!(record.deleted, ["A_lone", "d_lone"]);
    assert!(record.created.is_empty());
    assert!(!session.document().contains("A_lone"));
    assert!(!session.document().contains("d_lone"));
    // One undo step gives back the very document, what it held too.
    assert!(session.undo().is_some());
    assert!(*session.document() == original, "undo did not restore it");
    assert!(session.redo().is_some());
    assert!(!session.document().contains("A_lone"));
    // Run again from its record, as a proposal is: the same change.
    let mut again = Session::new(original.clone(), 1);
    let ran = again.run(&record.command, "en");
    assert!(matches!(ran, Ok(Some(_))), "{ran:?}");
    assert!(*again.document() == *session.document());

    // A refusal records nothing: the Artifact is gone now, and the cited
    // one is referred to.
    let records = session.records().len();
    let gone = session.run(&record.command, "en");
    assert_eq!(gone, Err(af_session::RunError::Refused("AF-EVID-013")));
    let cited = session.run(
        &Command::RemoveArtifact {
            artifact: "A_cited".to_owned(),
        },
        "en",
    );
    assert_eq!(cited, Err(af_session::RunError::Refused("AF-EVID-014")));
    assert_eq!(session.records().len(), records);
}

#[test]
fn a_state_is_undone_until_its_own_command_is_made_again() {
    let mut session = Session::new(sample(), 4);
    add_solution(&mut session);
    add_solution(&mut session);
    assert!(!session.undone(5) && !session.undone(6), "both stand");

    session.undo();
    assert!(session.undone(6), "taken back");
    assert!(!session.undone(5), "the one before it stands");

    session.undo();
    session.redo();
    assert!(!session.undone(5), "made again");
    assert!(session.undone(6), "another made again leaves it undone");

    add_solution(&mut session);
    assert!(session.undone(6), "and so does a command made since");
}

#[test]
fn a_command_forgotten_is_not_made_again_nor_those_made_on_it() {
    let mut session = Session::new(sample(), 4);
    for _ in 0..3 {
        add_solution(&mut session);
    }
    for _ in 0..3 {
        session.undo();
    }

    session.forget_redo(9);
    assert_eq!(session.can_redo(), Some(5), "no command to redo made 9");

    session.forget_redo(6);
    assert!(session.redo().is_some(), "the one before it");
    assert_eq!(session.can_redo(), None);
    assert!(!session.undone(5) && session.undone(6) && session.undone(7));
}

/// #1765: a state a save to another folder forgot is not said to be the one
/// before the last change, though the document itself had nothing to rewrite.
#[test]
fn the_state_before_the_last_change_is_none_once_it_is_forgotten() {
    let original = read_sample("linked-case.sacm.xmi", false);
    let mut session = Session::new(original.clone(), 4);
    let now = view(session.document(), "en");
    assert!(
        session
            .add(&now, Target::Node("G1"), ElementKind::Goal)
            .is_ok()
    );
    assert!(
        session
            .add(&now, Target::Node("G1"), ElementKind::Goal)
            .is_ok()
    );
    assert!(session.undo().is_some());
    assert_eq!(session.state_before_last(), Some(6), "what redo gives");
    // Nothing is named anew; what redo gives and the first cannot follow.
    let kept = session.document().clone();
    assert!(matches!(
        session.relink(&[], |document| *document == kept),
        Ok(None)
    ));
    assert_eq!((session.can_undo(), session.can_redo()), (None, None));
    assert_eq!(session.state_before_last(), None);
    // Nor of a command itself.
    let mut session = Session::new(original, 4);
    assert!(
        session
            .add(&now, Target::Node("G1"), ElementKind::Goal)
            .is_ok()
    );
    assert_eq!(session.state_before_last(), Some(4));
    assert!(matches!(session.relink(&[], |_| false), Ok(None)));
    assert_eq!(session.state_before_last(), None);
}
