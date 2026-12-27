//! Commands run again from their records (milestone 4, step 2, G1): a list
//! made again on an equal document gives the same document and ids; on a
//! case that has used an id since, a later command reaches the element the
//! list made, not the case's (PP7); a refusal names its place; Accept is one
//! command undo takes back (PP5).

use af_gsn::ElementKind;
use af_gsn::commands::{Target, TextField};
use af_gsn::view::view;
use af_session::{Command, HISTORY, Replayed, RunError, Session, Step};
use af_terms::edit::{Place, TermField};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};

fn sample() -> Document {
    let path = format!(
        "{}/../../testdata/sacm/sacm_example_core_argument.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    match xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    }
}

fn add(session: &mut Session, parent: &str, kind: ElementKind) -> String {
    let now = view(session.document(), "en");
    match session.add(&now, Target::Node(parent), kind) {
        Ok((added, _)) => added.element,
        Err(error) => panic!("{error}"),
    }
}

fn set_statement(session: &mut Session, element: &str, text: &str) {
    let now = view(session.document(), "en");
    if let Err(error) = session.set_text(&now, element, TextField::Statement, text, "en") {
        panic!("{error}");
    }
}

fn statement(document: &Document, element: &str) -> Option<String> {
    view(document, "en")
        .nodes
        .into_iter()
        .find(|node| node.id == element)
        .and_then(|node| node.statement)
}

/// A proposal's worth of commands of several kinds, made on `session`.
fn edits(session: &mut Session) {
    let solution = add(session, "cl_top", ElementKind::Solution);
    set_statement(session, &solution, "Brake test report.");
    let goal = add(session, "cl_top", ElementKind::Goal);
    set_statement(session, &goal, "The brake is tested.");
    let context = add(session, &goal, ElementKind::Context);
    set_statement(session, &context, "On a dry road.");
    let now = view(session.document(), "en");
    if let Err(error) = session.move_node(&now, &solution, Target::Node(&goal)) {
        panic!("{error}");
    }
    // The context of both Goals (W47 to W50): removed below with both lines.
    let now = view(session.document(), "en");
    if let Err(error) = session.connect_node(&now, &context, "cl_top") {
        panic!("{error}");
    }
    let open = add(session, "cl_top", ElementKind::Goal);
    let now = view(session.document(), "en");
    match session.set_undeveloped(&now, &open, true) {
        Ok(Some(_)) => {}
        other => panic!("{other:?}"),
    }
    let place = Place {
        package: None,
        new_package_name: "Glossary",
        new_package_language: None,
    };
    let term = match session.add_term(
        place,
        "Brake",
        "brake",
        Some(af_terms::edit::Definition {
            text: "Slows the car.",
            language: "en",
        }),
        &[],
    ) {
        Ok((made, _)) => made.element,
        Err(error) => panic!("{error}"),
    };
    if let Err(error) = session.set_term_text(&term, TermField::Definition, "Stops it.", "en") {
        panic!("{error}");
    }
    let glossary = match session.add_glossary("Standards", Some("en")) {
        Ok((made, _)) => made.element,
        Err(error) => panic!("{error}"),
    };
    if let Err(error) = session.set_glossary_name(&glossary, "Norms", None) {
        panic!("{error}");
    }
    let place = Place {
        package: Some(&glossary),
        new_package_name: "Glossary",
        new_package_language: None,
    };
    let category = match session.add_category(place, "Parts", None) {
        Ok((made, _)) => made.element,
        Err(error) => panic!("{error}"),
    };
    if let Err(error) = session.set_term_categories(&term, &[category]) {
        panic!("{error}");
    }
    let now = view(session.document(), "en");
    if let Err(error) = session.remove(&now, &context) {
        panic!("{error}");
    }
}

#[test]
fn a_list_made_again_on_an_equal_document_gives_the_same_document_and_ids() {
    let original = sample();
    let mut made = Session::unbounded(original.clone(), 0);
    edits(&mut made);
    let steps = made.steps();
    assert_eq!(steps.len(), 17, "every edit is a step: {steps:#?}");

    let again = Session::replayed(original, 0, &steps, "en").unwrap_or_else(|replayed| {
        panic!("{replayed:?}");
    });
    assert!(again.document() == made.document());
    assert_eq!(again.steps(), steps);
}

#[test]
fn a_step_serializes_and_reads_back() {
    let mut made = Session::unbounded(sample(), 0);
    edits(&mut made);
    let steps = made.steps();
    let json = serde_json::to_string(&steps).unwrap_or_else(|error| panic!("{error}"));
    assert!(json.contains(r#""command":"setText""#), "{json}");
    let read: Vec<Step> = serde_json::from_str(&json).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(read, steps);
}

#[test]
fn made_again_after_the_case_used_its_id_a_later_command_reaches_the_new_element() {
    let original = sample();
    // The proposal adds a Solution and sets its statement.
    let mut proposal = Session::unbounded(original.clone(), 0);
    let proposed = add(&mut proposal, "cl_top", ElementKind::Solution);
    set_statement(&mut proposal, &proposed, "Proposed.");
    // The case adds one of its own since: it gets the same id.
    let mut case = Session::new(original, 0);
    let its_own = add(&mut case, "cl_top", ElementKind::Solution);
    assert_eq!(its_own, proposed, "setup: the case took the proposal's id");

    let again = Session::replayed(case.document().clone(), 0, &proposal.steps(), "en")
        .unwrap_or_else(|replayed| panic!("{replayed:?}"));
    let steps = again.steps();
    let made = steps[0].created[0].clone();
    assert_ne!(made, its_own);
    // The statement went to the proposal's element, the case's is untouched.
    assert_eq!(
        statement(again.document(), &made),
        Some("Proposed.".to_owned())
    );
    assert_eq!(statement(again.document(), &its_own), None);
    assert!(
        matches!(&steps[1].command, Command::SetText { element, .. } if *element == made),
        "{steps:#?}"
    );
}

/// A Strategy under `cl_top`, a Goal under it and the Goal's statement,
/// made on `session`: the Goal's id.
fn strategy_and_goal(session: &mut Session, text: &str) -> String {
    let strategy = add(session, "cl_top", ElementKind::Strategy);
    let goal = add(session, &strategy, ElementKind::Goal);
    set_statement(session, &goal, text);
    goal
}

#[test]
fn a_strategys_placeholder_is_paired_through_the_goal_that_takes_it() {
    let original = sample();
    let mut proposal = Session::unbounded(original.clone(), 0);
    let proposed = strategy_and_goal(&mut proposal, "Proposed.");
    let steps = proposal.steps();
    // Given by the Goal's add, first (issue #669), not by the Strategy's.
    assert!(!steps[0].created.contains(&proposed), "{steps:#?}");
    assert_eq!(steps[1].created[0], proposed, "{steps:#?}");
    // The case makes its own since, with the same ids.
    let mut case = Session::new(original, 0);
    let its_own = strategy_and_goal(&mut case, "The case's.");
    assert_eq!(its_own, proposed, "setup: the case took the proposal's id");
    // Steps recorded before #669 gave what libSACM created: the Strategy's
    // add the placeholder, the Goal's add not. They pair alike.
    let recorded: Vec<Step> = proposal
        .records()
        .iter()
        .map(|record| Step {
            command: record.command.clone(),
            created: record.created.clone(),
        })
        .collect();
    assert!(
        recorded[0].created.contains(&proposed),
        "setup: {recorded:#?}"
    );
    assert!(
        !recorded[1].created.contains(&proposed),
        "setup: {recorded:#?}"
    );
    for steps in [steps, recorded] {
        let again = Session::replayed(case.document().clone(), 0, &steps, "en")
            .unwrap_or_else(|replayed| panic!("{replayed:?}"));
        let made = again.steps()[1].created[0].clone();
        assert_ne!(made, its_own);
        assert_eq!(
            statement(again.document(), &made),
            Some("Proposed.".to_owned())
        );
        assert_eq!(
            statement(again.document(), &its_own),
            Some("The case's.".to_owned())
        );
    }
}

#[test]
fn a_refused_command_is_named_by_its_place() {
    let original = sample();
    let mut proposal = Session::unbounded(original.clone(), 0);
    let proposed = add(&mut proposal, "cl_top", ElementKind::Goal);
    set_statement(&mut proposal, "cl_top", "Changed.");
    let mut steps = proposal.steps();
    // A command naming a node no case holds.
    steps.push(Step {
        command: Command::Remove {
            element: "nothing".to_owned(),
        },
        created: Vec::new(),
    });
    let refused = Session::replayed(original.clone(), 0, &steps, "en").err();
    assert!(
        matches!(
            refused,
            Some(Replayed {
                index: 2,
                error: Some(RunError::Refused(_))
            })
        ),
        "{refused:?}"
    );
    // Made to pass: without it, the list is made again.
    steps.pop();
    assert!(Session::replayed(original.clone(), 0, &steps, "en").is_ok());

    // A command that creates a different number of elements than recorded,
    // one of which a later command names: which it means cannot be told.
    let more = format!("{proposed}-more");
    steps[0].created.push(more.clone());
    let named = Step {
        command: Command::Remove { element: more },
        created: Vec::new(),
    };
    let mut naming = steps.clone();
    naming.push(named);
    let refused = Session::replayed(original.clone(), 0, &naming, "en").err();
    assert_eq!(
        refused,
        Some(Replayed {
            index: 0,
            error: None
        })
    );
    // Named by none, it is made as it is.
    assert!(Session::replayed(original, 0, &steps, "en").is_ok());
}

#[test]
fn a_statement_set_on_a_node_that_has_one_since_is_made_again() {
    // A Goal with no statement yet, in the case and in the proposal.
    let mut start = Session::new(sample(), 0);
    let goal = add(&mut start, "cl_top", ElementKind::Goal);
    let original = start.document().clone();
    // The proposal gives it a statement: a description is created.
    let mut proposal = Session::unbounded(original.clone(), 0);
    set_statement(&mut proposal, &goal, "Proposed.");
    assert_eq!(
        proposal.steps()[0].created.len(),
        1,
        "setup: {:?}",
        proposal.steps()
    );
    // The case gives it one of its own since.
    let mut case = Session::new(original, 0);
    set_statement(&mut case, &goal, "The case's.");

    let again = Session::replayed(case.document().clone(), 0, &proposal.steps(), "en")
        .unwrap_or_else(|replayed| panic!("{replayed:?}"));
    assert_eq!(
        statement(again.document(), &goal),
        Some("Proposed.".to_owned())
    );
}

#[test]
fn a_command_names_the_ids_it_holds() {
    let command = Command::MoveToLine {
        element: "a".to_owned(),
        relationship: "r".to_owned(),
        from: "f".to_owned(),
        to: "t".to_owned(),
    };
    for id in ["a", "r", "f", "t"] {
        assert!(command.names(id), "{id}");
    }
    assert!(!command.names("x"));
    // A text is not an id.
    let set = Command::SetText {
        element: "a".to_owned(),
        field: TextField::Statement,
        text: "b".to_owned(),
        language: "en".to_owned(),
    };
    assert!(set.names("a") && !set.names("b") && !set.names("en"));
}

#[test]
fn undo_redo_restore_and_accept_are_not_run_from_a_record() {
    let mut session = Session::new(sample(), 0);
    for command in [
        Command::Undo { revision: 1 },
        Command::Redo { revision: 1 },
        Command::Restore,
        Command::Accept {
            proposal: "P1".to_owned(),
        },
    ] {
        assert!(!command.runnable());
        assert_eq!(session.run(&command, "en"), Err(RunError::NotRunnable));
    }
    assert_eq!(session.revision(), 0);
    let remove = Command::Remove {
        element: "cl_top".to_owned(),
    };
    assert!(remove.runnable());
    assert!(matches!(session.run(&remove, "en"), Ok(Some(_))));
}

#[test]
fn an_accept_is_one_command_that_undo_takes_back() {
    let original = sample();
    let mut proposal = Session::unbounded(original.clone(), 0);
    edits(&mut proposal);
    let mut case = Session::new(original.clone(), 4);
    let record = case
        .accept(proposal.document().clone(), "P1")
        .unwrap_or_else(|| panic!("an accept"));
    assert_eq!(record.revision, 5);
    assert_eq!(
        record.command,
        Command::Accept {
            proposal: "P1".to_owned()
        }
    );
    // What libSACM's comparison finds, as a restore records it.
    let changes = sacm::compare::changes(&original, proposal.document());
    let ids = |list: &[sacm::model::ElementId]| {
        list.iter()
            .map(|id| id.as_str().to_owned())
            .collect::<Vec<_>>()
    };
    assert!(!record.created.is_empty());
    assert_eq!(record.created, ids(changes.created_ids()));
    assert_eq!(record.changed, ids(changes.changed_ids()));
    assert_eq!(record.deleted, ids(changes.deleted_ids()));
    assert!(case.document() == proposal.document());
    assert!(case.is_modified());
    case.undo();
    assert!(*case.document() == original);
    assert!(!case.is_modified());
    case.redo();
    assert!(case.document() == proposal.document());

    // Accepting what the case is already records nothing.
    let same = case.document().clone();
    let revision = case.revision();
    assert_eq!(case.accept(same, "P2"), None);
    assert_eq!(case.revision(), revision);
}

#[test]
fn a_proposal_session_keeps_every_command_and_moves_its_revision_forward() {
    let mut unbounded = Session::unbounded(sample(), 0);
    let mut bounded = Session::new(sample(), 0);
    for index in 0..=HISTORY {
        let text = format!("Statement {index}.");
        set_statement(&mut unbounded, "cl_top", &text);
        set_statement(&mut bounded, "cl_top", &text);
    }
    assert_eq!(unbounded.steps().len(), HISTORY + 1);
    assert_eq!(bounded.steps().len(), HISTORY);

    let mut session = Session::new(sample(), 3);
    session.advance(10);
    assert_eq!(session.revision(), 10);
    session.advance(4);
    assert_eq!(session.revision(), 10, "never back");
    set_statement(&mut session, "cl_top", "After.");
    assert_eq!(session.revision(), 11);
}

/// LG7 checked again as a kept step is made: on a case in English and
/// Japanese, a statement step in German, kept from before the two
/// languages, is refused AF-EDIT-127 at its place, in the preview and the
/// accept alike; one in either of the two is made, and one in the
/// interface language, as the page writes until it offers the two (LG2).
#[test]
fn a_kept_step_in_a_language_not_of_the_two_is_refused_when_made_again() {
    let case = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name lang="en" content="Case"/>
  <argumentPackage xmi:id="p"><name lang="en" content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1">
      <name lang="en" content="Safe"/>
      <description xmi:id="d1"><content><value lang="en" content="Safe"/><value lang="ja" content="安全"/></content></description>
    </argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let document = match xmi::read(case.as_bytes(), &ReadOptions::default()) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    let step = |language: &str| Step {
        command: Command::SetText {
            element: "G1".to_owned(),
            field: TextField::Statement,
            text: "Sicher".to_owned(),
            language: language.to_owned(),
        },
        created: Vec::new(),
    };
    let first = step("en");
    let made = |steps: &[Step], interface: &str| {
        Session::replayed(document.clone(), 0, steps, interface).map(|_| ())
    };
    assert_eq!(
        made(&[first.clone(), step("de")], "ja"),
        Err(Replayed {
            index: 1,
            error: Some(RunError::Refused("AF-EDIT-127")),
        })
    );
    assert_eq!(made(&[step("ja-JP")], "ja"), Ok(()));
    assert_eq!(made(&[step("en")], "ja"), Ok(()));
    assert_eq!(made(&[step("de")], "de-AT"), Ok(()));
}

/// W92 checked again as a kept step is made (#1219): on a case that holds
/// German and French, most of it German, its texts with no language may be
/// tagged German in the English interface, and not in the French one, where
/// French is its second language (LG4) and German is read only.
#[test]
fn a_kept_tag_that_is_now_a_third_language_is_refused_when_made_again() {
    let case = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Fall"/>
  <argumentPackage xmi:id="p"><name lang="de" content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1">
      <name lang="de" content="Sicher"/>
      <description xmi:id="d1"><content><value lang="fr" content="Sûr"/></content></description>
    </argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let document = match xmi::read(case.as_bytes(), &ReadOptions::default()) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    let made = |language: &str, interface: &str| {
        let step = Step {
            command: Command::TagUntagged {
                language: language.to_owned(),
            },
            created: Vec::new(),
        };
        Session::replayed(document.clone(), 0, &[step], interface).map(|_| ())
    };
    let third = Err(Replayed {
        index: 0,
        error: Some(RunError::Refused("AF-EDIT-129")),
    });
    assert_eq!(made("de", "en"), Ok(()));
    assert_eq!(made("fr", "en"), third);
    assert_eq!(made("fr", "fr"), Ok(()));
    assert_eq!(made("de", "fr"), third);
}

/// The same of the name of a package a kept step makes (#1772): in German on
/// a case in English and Japanese it is refused when made again, as when it
/// was proposed; and where the case has the package by then, none is made and
/// its language is of nothing.
#[test]
fn issue_1772_a_kept_package_name_in_a_language_not_of_the_two_is_refused() {
    let case = |glossary: &str| {
        let text = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name lang="en" content="Case"/>{glossary}
  <argumentPackage xmi:id="p"><name lang="en" content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1">
      <name lang="en" content="Safe"/>
      <description xmi:id="d1"><content><value lang="en" content="Safe"/><value lang="ja" content="安全"/></content></description>
    </argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
        );
        match xmi::read(text.as_bytes(), &ReadOptions::default()) {
            Ok(output) => output.into_document(),
            Err(error) => panic!("setup: {error:?}"),
        }
    };
    let step = |name: &str, language: Option<&str>| Step {
        command: Command::AddCategory {
            package: None,
            new_package_name: "Glossar".to_owned(),
            new_package_language: language.map(str::to_owned),
            name: name.to_owned(),
            language: Some("en".to_owned()),
        },
        created: Vec::new(),
    };
    let made = |glossary: &str, steps: &[Step], interface: &str| {
        Session::replayed(case(glossary), 0, steps, interface).map(|_| ())
    };
    assert_eq!(
        made("", &[step("Risk", Some("de"))], "ja"),
        Err(Replayed {
            index: 0,
            error: Some(RunError::Refused("AF-EDIT-127")),
        })
    );
    for language in [None, Some("en"), Some("ja-JP")] {
        assert_eq!(made("", &[step("Risk", language)], "ja"), Ok(()));
    }
    // In the interface's language, as the page writes (LG2).
    assert_eq!(made("", &[step("Risk", Some("de"))], "de-AT"), Ok(()));
    let glossary =
        r#"<terminologyPackage xmi:id="t"><name lang="en" content="Terms"/></terminologyPackage>"#;
    assert_eq!(made(glossary, &[step("Risk", Some("de"))], "ja"), Ok(()));
    // Or a step before it made it.
    let both = [step("Risk", None), step("Scope", Some("de"))];
    assert_eq!(made("", &both, "ja"), Ok(()));
}
