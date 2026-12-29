//! Use pattern… through the session (pattern templates plan, T4: TP10 to
//! TP15; W80, W81). A use is one command and one undo step, made again
//! from its record as a proposal is; an edit inside the copy it made is
//! taken back and refused, AF-EDIT-103 (TP14), whichever command made it.

use af_gsn::commands::new_case;
use af_gsn::view::view;
use af_session::{Command, PatternBall, PatternChoice, PatternValue, RunError, Session, Step};
use af_terms::edit::TermField;
use af_terms::scope::{pattern_package_id, pattern_packages};
use sacm::model::{Document, ElementKind as SacmKind};

fn pattern_text() -> String {
    let path = format!(
        "{}/../../testdata/sacm/pattern-use.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn value(token: &str, value: &str) -> PatternValue {
    PatternValue {
        token: token.to_owned(),
        value: value.to_owned(),
    }
}

fn use_on(goal: Option<&str>, commands: &[&str]) -> Command {
    Command::UsePattern {
        pattern: pattern_text(),
        copy: None,
        goal: goal.map(str::to_owned),
        package: None,
        values: vec![value("{list}", "the shell's command table")],
        balls: vec![
            PatternBall::Optional {
                element: "A1".to_owned(),
                within: Vec::new(),
                included: true,
            },
            PatternBall::Many {
                element: "G2".to_owned(),
                within: Vec::new(),
                instances: commands
                    .iter()
                    .map(|command| vec![value("{command}", command)])
                    .collect(),
            },
        ],
        choices: Vec::new(),
        take_statement: true,
        language: "en".to_owned(),
    }
}

/// A new case with the pattern used on its G1.
fn used() -> (Session, String, Document) {
    let made = new_case("Shell case", "Main argument").expect("made");
    let before = made.document.clone();
    let mut session = Session::new(made.document, 1);
    let record = session
        .run(&use_on(Some(&made.goal), &["open_case", "save_case"]), "en")
        .expect("used")
        .expect("a change");
    assert_eq!(record.revision, 2);
    (session, made.goal, before)
}

/// The SACM id of the element of the copy that `pick` finds.
fn in_copy(document: &Document, pick: impl Fn(sacm::model::SacmElement<'_>) -> bool) -> String {
    document
        .elements()
        .find(|element| {
            pattern_package_id(document, element.id().as_str()).is_some() && pick(*element)
        })
        .map(|element| element.id().as_str().to_owned())
        .expect("in the copy")
}

#[test]
fn a_use_is_one_undo_step_and_is_made_again_from_its_record() {
    let (mut session, _, before) = used();
    let after = session.document().clone();
    assert_eq!(pattern_packages(&after).len(), 1);
    assert_eq!(view(&after, "en").nodes.len(), 14);
    session.undo().expect("undone");
    assert_eq!(*session.document(), before);
    session.redo().expect("redone");
    assert_eq!(*session.document(), after);

    // Made again from its step, as a proposal is: the same document.
    let steps = session.steps();
    assert_eq!(steps.len(), 1);
    let again = Session::replayed(before.clone(), 1, &steps, "en").expect("made again");
    assert_eq!(view(again.document(), "en"), view(&after, "en"));
    // Through JSON, as a proposal is kept.
    let json = serde_json::to_string(&steps).expect("written");
    let read: Vec<Step> = serde_json::from_str(&json).expect("read");
    assert_eq!(read, steps);
}

#[test]
fn a_pattern_text_that_is_not_a_pattern_is_refused() {
    let made = new_case("Shell case", "Main argument").expect("made");
    let mut session = Session::new(made.document.clone(), 1);
    let mut command = use_on(Some(&made.goal), &["open_case"]);
    if let Command::UsePattern { pattern, .. } = &mut command {
        *pattern = "not a file".to_owned();
    }
    assert_eq!(
        session.run(&command, "en"),
        Err(RunError::Refused("AF-EDIT-094"))
    );
    assert_eq!(*session.document(), made.document);
    assert_eq!(session.revision(), 1);
}

#[test]
fn an_edit_inside_the_copy_is_refused_and_taken_back() {
    let (mut session, _, _) = used();
    let after = session.document().clone();
    let term = in_copy(&after, |element| element.kind() == SacmKind::Term);
    let glossary = in_copy(&after, |element| {
        element.kind() == SacmKind::TerminologyPackage
    });
    let module = in_copy(&after, |element| {
        element.kind() == SacmKind::ArgumentPackage
    });
    let refused = [
        Command::SetTermText {
            element: term.clone(),
            field: TermField::Definition,
            text: "Changed".to_owned(),
            language: "en".to_owned(),
        },
        Command::RemoveTerm {
            element: term.clone(),
        },
        Command::AddTerm {
            package: Some(glossary),
            new_package_name: "Glossary".to_owned(),
            new_package_language: None,
            name: "Shell".to_owned(),
            text: "shell".to_owned(),
            definition: String::new(),
            language: None,
            categories: Vec::new(),
        },
        Command::RenameModule {
            element: module,
            name: "Changed".to_owned(),
        },
    ];
    for command in &refused {
        assert_eq!(
            session.run(command, "en"),
            Err(RunError::Refused("AF-EDIT-103")),
            "{command:?}"
        );
        assert_eq!(*session.document(), after, "{command:?}");
        assert_eq!(session.revision(), 2, "{command:?}");
    }
}

#[test]
fn nothing_is_moved_into_the_copy_or_out_of_it() {
    let (mut session, goal, _) = used();
    let after = session.document().clone();
    let inside = in_copy(&after, |element| {
        element.kind() == SacmKind::ArgumentPackage
    });
    let claim = in_copy(&after, |element| element.kind() == SacmKind::Claim);
    let own = after
        .get(&goal)
        .and_then(|element| element.parent())
        .map(|package| package.id().as_str().to_owned())
        .expect("the case's module");
    for (element, module) in [(&goal, &inside), (&claim, &own)] {
        let command = Command::MoveToModule {
            element: element.clone(),
            module: module.clone(),
        };
        assert!(session.run(&command, "en").is_err(), "{command:?}");
        assert_eq!(*session.document(), after, "{command:?}");
    }
}

#[test]
fn an_instance_is_edited_and_removed_as_any_node_is() {
    let (mut session, _, _) = used();
    let shown = view(session.document(), "en");
    let instance = shown
        .nodes
        .iter()
        .find(|node| {
            node.statement.as_deref()
                == Some("open_case refuses an argument outside what it accepts.")
        })
        .map(|node| node.id.clone())
        .expect("an instance");
    session
        .run(
            &Command::SetText {
                element: instance.clone(),
                field: af_gsn::commands::TextField::Statement,
                text: "open_case refuses what it does not accept.".to_owned(),
                language: "en".to_owned(),
            },
            "en",
        )
        .expect("set");
    session
        .run(&Command::Remove { element: instance }, "en")
        .expect("removed");
    assert_eq!(pattern_packages(session.document()).len(), 1);
}

#[test]
fn a_term_of_the_case_goes_into_the_cases_glossary_written_as_a_parameter_is() {
    let (mut session, _, _) = used();
    let record = session
        .run(
            &Command::AddTerm {
                package: None,
                new_package_name: "Glossary".to_owned(),
                new_package_language: None,
                name: "Command".to_owned(),
                text: "{command}".to_owned(),
                definition: String::new(),
                language: None,
                categories: Vec::new(),
            },
            "en",
        )
        .expect("added")
        .expect("a change");
    let document = session.document();
    let term = record
        .created
        .iter()
        .find(|id| {
            document
                .get(id.as_str())
                .is_some_and(|element| element.kind() == SacmKind::Term)
        })
        .expect("the term");
    assert_eq!(pattern_package_id(document, term), None);
    // The Glossary offers adding to the case's glossary, not the copy's.
    let glossary = af_terms::glossary(document, "en");
    for package in &glossary.packages {
        assert_eq!(package.addable, package.pattern.is_none(), "{}", package.id);
    }
    assert!(
        glossary
            .packages
            .iter()
            .any(|package| package.pattern.is_some())
    );
}

/// A use made again on a case that holds the copy already gives as many
/// ids as it did, none of them of what the copy holds, and last the copy
/// (TP14, AU2, #881): a later command of a proposal still names its
/// instances, and the copy.
#[test]
fn a_use_gives_the_same_ids_whether_or_not_it_made_the_copy() {
    let (session, _, _) = used();
    let first = session.steps()[0].created.clone();
    // The same use on a case that holds the copy: made from the canvas.
    let made = new_case("Shell case", "Main argument").expect("made");
    let mut again = Session::new(made.document, 1);
    again
        .run(&use_on(None, &[]), "en")
        .expect("used")
        .expect("a change");
    let record = again
        .run(&use_on(Some(&made.goal), &["open_case", "save_case"]), "en")
        .expect("used")
        .expect("a change");
    assert_eq!(pattern_packages(again.document()).len(), 1);
    assert_eq!(record.given.len(), first.len());
    let copy = pattern_packages(again.document())[0]
        .id()
        .as_str()
        .to_owned();
    let (last, instances) = record.given.split_last().expect("given");
    assert_eq!(*last, copy);
    for id in instances {
        assert_eq!(pattern_package_id(again.document(), id), None, "{id}");
    }
    assert_eq!(first.last(), Some(&copy));
}

/// A use with no instance, of the pattern at `version`, on `goal`, which
/// keeps its statement: its copy can be removed (W82).
fn use_without_instances(goal: &str, version: &str) -> Command {
    let mut command = use_on(Some(goal), &[]);
    if let Command::UsePattern {
        pattern,
        balls,
        take_statement,
        ..
    } = &mut command
    {
        *take_statement = false;
        *pattern = pattern.replacen(
            r#"<value content="1.1" />"#,
            &format!(r#"<value content="{version}" />"#),
            1,
        );
        balls[0] = PatternBall::Optional {
            element: "A1".to_owned(),
            within: Vec::new(),
            included: false,
        };
    }
    command
}

/// #881: a removePattern of the copy an earlier use of the same list made
/// is given the copy's id this time. Made again on a case whose own copy,
/// of another version, has taken the id the list's copy had, the list
/// removes its own copy and leaves the case's.
#[test]
fn a_removal_of_a_copy_the_list_made_names_that_copy_made_again() {
    let made = new_case("Shell case", "Main argument").expect("made");
    let mut session = Session::new(made.document, 1);
    session
        .run(&use_without_instances(&made.goal, "1.1"), "en")
        .expect("used")
        .expect("a change");
    let copy = pattern_packages(session.document())[0]
        .id()
        .as_str()
        .to_owned();
    session
        .run(
            &Command::RemovePattern {
                element: copy.clone(),
            },
            "en",
        )
        .expect("removed")
        .expect("a change");
    let json = serde_json::to_string(&session.steps()).expect("written");
    let steps: Vec<Step> = serde_json::from_str(&json).expect("read");

    // Since the list was made, the case has used version 1.2, whose copy
    // has the id.
    let base = new_case("Shell case", "Main argument").expect("made");
    let mut since = Session::new(base.document, 1);
    since
        .run(&use_without_instances(&base.goal, "1.2"), "en")
        .expect("used")
        .expect("a change");
    let case_copy = pattern_packages(since.document())[0]
        .id()
        .as_str()
        .to_owned();
    assert_eq!(case_copy, copy, "setup: the case's copy has the list's id");

    let again = Session::replayed(since.document().clone(), 2, &steps, "en").expect("made again");
    let left: Vec<String> = pattern_packages(again.document())
        .iter()
        .map(|package| package.id().as_str().to_owned())
        .collect();
    assert_eq!(left, [case_copy]);
    assert_eq!(*again.document(), *since.document());
}

/// A use recorded before it gave its copy (#881), made again where its
/// Goal has a statement since, gives as many ids as it recorded, one fewer
/// made and the copy: paired, each id would stand for the next one's
/// element. It is not paired, so a later command naming one of them is
/// not made again on the wrong element.
#[test]
fn a_use_recorded_without_its_copy_is_not_paired_out_of_step() {
    let (mut session, goal, before) = used();
    let instance = view(session.document(), "en")
        .nodes
        .iter()
        .find(|node| {
            node.statement.as_deref()
                == Some("open_case refuses an argument outside what it accepts.")
        })
        .map(|node| node.id.clone())
        .expect("an instance");
    session
        .run(
            &Command::SetText {
                element: instance,
                field: af_gsn::commands::TextField::Statement,
                text: "open_case refuses what it does not accept.".to_owned(),
                language: "en".to_owned(),
            },
            "en",
        )
        .expect("set")
        .expect("a change");
    let mut steps = session.steps();
    let given = steps[0].created.len();
    steps[0].created.pop();

    let mut since = Session::new(before, 1);
    since
        .run(
            &Command::SetText {
                element: goal,
                field: af_gsn::commands::TextField::Statement,
                text: "The shell is safe.".to_owned(),
                language: "en".to_owned(),
            },
            "en",
        )
        .expect("set")
        .expect("a change");
    let record = Session::new(since.document().clone(), 2)
        .run(&steps[0].command, "en")
        .expect("used")
        .expect("a change");
    assert_eq!(record.given.len(), given - 1, "setup: as many as recorded");
    assert!(matches!(
        Session::replayed(since.document().clone(), 2, &steps, "en"),
        Err(af_session::Replayed {
            index: 0,
            error: None
        })
    ));
}

/// W82 (T5): the copy is removed whole, as one undo step made again from
/// its record, while no instance names it; refused while one does, with
/// the document and the revision as they were. The guard that refuses an
/// edit inside the copy (AF-EDIT-103) does not refuse its removal.
#[test]
fn the_copy_is_removed_whole_only_while_no_instance_names_it() {
    let (mut session, _, _) = used();
    let copy = pattern_packages(session.document())[0]
        .id()
        .as_str()
        .to_owned();
    let remove = Command::RemovePattern {
        element: copy.clone(),
    };
    let before = session.document().clone();
    assert_eq!(
        session.run(&remove, "en"),
        Err(RunError::Refused("AF-EDIT-106"))
    );
    assert_eq!(*session.document(), before);
    assert_eq!(session.revision(), 2);

    // A use that builds no instance: no command, the assumption left out.
    let made = new_case("Shell case", "Main argument").expect("made");
    let mut command = use_on(Some(&made.goal), &[]);
    if let Command::UsePattern { balls, .. } = &mut command {
        balls[0] = PatternBall::Optional {
            element: "A1".to_owned(),
            within: Vec::new(),
            included: false,
        };
    }
    let mut session = Session::new(made.document, 1);
    session
        .run(&command, "en")
        .expect("used")
        .expect("a change");
    let used = session.document().clone();
    let copy = pattern_packages(&used)[0].id().as_str().to_owned();
    let record = session
        .run(
            &Command::RemovePattern {
                element: copy.clone(),
            },
            "en",
        )
        .expect("removed")
        .expect("a change");
    assert!(record.deleted.contains(&copy));
    let removed = session.document().clone();
    assert!(pattern_packages(&removed).is_empty());
    session.undo().expect("undone");
    assert_eq!(*session.document(), used);
    session.redo().expect("redone");
    assert_eq!(*session.document(), removed);
    // Made again from its steps, through JSON, as a proposal is kept.
    let steps = session.steps();
    assert_eq!(steps.len(), 2);
    let json = serde_json::to_string(&steps).expect("written");
    let read: Vec<Step> = serde_json::from_str(&json).expect("read");
    let base = new_case("Shell case", "Main argument").expect("made");
    let again = Session::replayed(base.document, 1, &read, "en").expect("made again");
    assert!(pattern_packages(again.document()).is_empty());
    assert_eq!(view(again.document(), "en"), view(&removed, "en"));
}

/// #880 (b): with the pattern's top uninstantiated, the Goal the use was
/// made on stands for it and does not keep the copy. Removing the copy
/// clears that Goal's `abstractForm` in the same step: one undo brings back
/// both, and the step is made again from its record.
#[test]
fn the_goal_standing_for_the_top_is_unlinked_in_the_removals_step() {
    let made = new_case("Shell case", "Main argument").expect("made");
    let mut command = use_on(Some(&made.goal), &[]);
    if let Command::UsePattern { pattern, balls, .. } = &mut command {
        *pattern = pattern.replacen(r#"xmi:id="G1">"#, r#"xmi:id="G1" isAbstract="true">"#, 1);
        balls[0] = PatternBall::Optional {
            element: "A1".to_owned(),
            within: Vec::new(),
            included: false,
        };
    }
    let mut session = Session::new(made.document, 1);
    session
        .run(&command, "en")
        .expect("used")
        .expect("a change");
    let used = session.document().clone();
    let form = |document: &Document| {
        document
            .get(&made.goal)
            .and_then(|goal| goal.abstract_form())
            .map(|form| form.as_str().to_owned())
    };
    assert!(form(&used).is_some(), "setup: G1 stands for the top");
    let copy = pattern_packages(&used)[0].id().as_str().to_owned();
    let record = session
        .run(
            &Command::RemovePattern {
                element: copy.clone(),
            },
            "en",
        )
        .expect("removed")
        .expect("a change");
    assert!(record.deleted.contains(&copy));
    assert!(record.changed.contains(&made.goal));
    let removed = session.document().clone();
    assert!(pattern_packages(&removed).is_empty());
    assert_eq!(form(&removed), None);
    // One undo: the copy and the link both back.
    session.undo().expect("undone");
    assert_eq!(*session.document(), used);
    session.redo().expect("redone");
    assert_eq!(*session.document(), removed);
    // Made again from its steps, through JSON, as a proposal is kept.
    let json = serde_json::to_string(&session.steps()).expect("written");
    let read: Vec<Step> = serde_json::from_str(&json).expect("read");
    let base = new_case("Shell case", "Main argument").expect("made");
    let again = Session::replayed(base.document, 1, &read, "en").expect("made again");
    assert!(pattern_packages(again.document()).is_empty());
    assert_eq!(form(again.document()), None);
    assert_eq!(view(again.document(), "en"), view(&removed, "en"));
}

/// The 99-command pattern, with balls under its solid ball (T7), used on
/// `goal` with two commands: open_case with two threats, its files claim
/// and one test; save_case with one threat, no files claim and four tests.
fn nested_use(goal: &str) -> Command {
    let path = format!(
        "{}/../../testdata/sacm/pattern-file.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let pattern =
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let rows = |count: usize| vec![Vec::new(); count];
    Command::UsePattern {
        pattern,
        copy: None,
        goal: Some(goal.to_owned()),
        package: None,
        values: Vec::new(),
        balls: vec![
            PatternBall::Many {
                element: "G2".to_owned(),
                within: Vec::new(),
                instances: vec![
                    vec![value("{command}", "open_case")],
                    vec![value("{command}", "save_case")],
                ],
            },
            PatternBall::Many {
                element: "C2".to_owned(),
                within: vec![0],
                instances: rows(2),
            },
            PatternBall::Many {
                element: "Sn1".to_owned(),
                within: vec![0],
                instances: rows(1),
            },
            PatternBall::Optional {
                element: "G4".to_owned(),
                within: vec![0],
                included: true,
            },
            PatternBall::Many {
                element: "C2".to_owned(),
                within: vec![1],
                instances: rows(1),
            },
            PatternBall::Many {
                element: "Sn1".to_owned(),
                within: vec![1],
                instances: rows(4),
            },
            PatternBall::Optional {
                element: "G4".to_owned(),
                within: vec![1],
                included: false,
            },
        ],
        choices: Vec::new(),
        take_statement: true,
        language: "en".to_owned(),
    }
}

#[test]
fn a_use_with_balls_under_a_ball_is_one_undo_step_and_is_made_again() {
    let made = new_case("Shell case", "Main argument").expect("made");
    let before = made.document.clone();
    let mut session = Session::new(made.document, 1);
    session
        .run(&nested_use(&made.goal), "en")
        .expect("used")
        .expect("a change");
    let after = session.document().clone();
    // G1, S1, C1; open_case: G2, 2 × C2, G3, G4, Sn1; save_case: G2, C2,
    // G3, 4 × Sn1. Each command's answers its own: open_case's taken for
    // both would make 15.
    assert_eq!(view(&after, "en").nodes.len(), 16);
    session.undo().expect("undone");
    assert_eq!(*session.document(), before);
    session.redo().expect("redone");
    assert_eq!(*session.document(), after);

    // Made again from its record through JSON, as a proposal is kept: the
    // inner answers keep the instance they are for.
    let json = serde_json::to_string(&session.steps()).expect("written");
    assert!(json.contains(r#""within":[1]"#), "{json}");
    let read: Vec<Step> = serde_json::from_str(&json).expect("read");
    let again = Session::replayed(before, 1, &read, "en").expect("made again");
    assert_eq!(view(again.document(), "en"), view(&after, "en"));
}

#[test]
fn a_ball_no_solid_ball_holds_is_written_as_before_t7() {
    // `within` is left out when empty, so a use recorded before T7 reads
    // and writes the same.
    let command = use_on(Some("G1"), &["open_case"]);
    let json = serde_json::to_string(&command).expect("written");
    assert!(!json.contains("within"), "{json}");
    // `choices` too, so a use recorded before T9 reads and writes the same.
    assert!(!json.contains("choices"), "{json}");
    let read: Command = serde_json::from_str(&json).expect("read");
    assert_eq!(read, command);
}

/// A use in a pattern file is refused first, whatever it names (T8): no
/// pattern, both a text and a copy, or a copy, each is AF-EDIT-102.
#[test]
fn a_use_in_a_pattern_file_is_refused_before_what_it_names_is_read() {
    let file = sacm::xmi::read(
        pattern_text().as_bytes(),
        &sacm::xmi::ReadOptions::default().with_mode(sacm::xmi::Mode::Strict),
    )
    .expect("a pattern file")
    .document()
    .clone();
    let mut session = Session::new(file.clone(), 1);
    for (pattern, copy) in [
        (String::new(), None),
        (pattern_text(), Some("pattern_commands".to_owned())),
        (String::new(), Some("pattern_commands".to_owned())),
    ] {
        let mut command = use_on(Some("G1"), &["open_case"]);
        if let Command::UsePattern {
            pattern: given,
            copy: named,
            ..
        } = &mut command
        {
            *given = pattern;
            *named = copy;
        }
        assert_eq!(
            session.run(&command, "en"),
            Err(RunError::Refused("AF-EDIT-102"))
        );
    }
    assert_eq!(*session.document(), file);
}

/// A use names its pattern by text or by copy, one of the two (T8).
#[test]
fn a_use_names_a_text_or_a_copy_and_not_both() {
    let (mut session, _, _) = used();
    let copy = pattern_packages(session.document())[0]
        .id()
        .as_str()
        .to_owned();
    for (pattern, named) in [(String::new(), None), (pattern_text(), Some(copy.clone()))] {
        let mut command = use_on(None, &["open_case"]);
        if let Command::UsePattern {
            pattern: given,
            copy: c,
            ..
        } = &mut command
        {
            *given = pattern;
            *c = named;
        }
        assert_eq!(
            session.run(&command, "en"),
            Err(RunError::Refused("AF-EDIT-109"))
        );
    }
    // By the copy alone, a second use as a new top-level Goal.
    let mut command = use_on(None, &["open_case"]);
    if let Command::UsePattern {
        pattern, copy: c, ..
    } = &mut command
    {
        *pattern = String::new();
        *c = Some(copy);
    }
    assert!(session.run(&command, "en").is_ok());
}

/// A use of `pattern-choice-nested.sacm.xmi` on `goal` (T9): two hazards,
/// the first eliminated by design, the second mitigated by a safety
/// function shown by testing and field experience.
fn choice_use(goal: &str) -> Command {
    let path = format!(
        "{}/../../testdata/sacm/pattern-choice-nested.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let pattern =
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let choose = |element: &str, within: usize, chosen: &[&str]| PatternChoice {
        element: element.to_owned(),
        within: vec![within],
        chosen: chosen.iter().map(|each| (*each).to_owned()).collect(),
    };
    Command::UsePattern {
        pattern,
        copy: None,
        goal: Some(goal.to_owned()),
        package: None,
        values: vec![value("{system}", "the brake")],
        balls: vec![PatternBall::Many {
            element: "G2".to_owned(),
            within: Vec::new(),
            instances: vec![
                vec![value("{hazard}", "overheating")],
                vec![value("{hazard}", "lock-up")],
            ],
        }],
        choices: vec![
            choose("Ch1", 0, &["G3"]),
            choose("Ch1", 1, &["G4"]),
            choose("Ch2", 1, &["G5", "G7"]),
        ],
        take_statement: true,
        language: "en".to_owned(),
    }
}

#[test]
fn a_use_answering_choices_is_one_undo_step_and_is_made_again() {
    let made = new_case("Brake case", "Main argument").expect("made");
    let before = made.document.clone();
    let mut session = Session::new(made.document, 1);
    let record = session
        .run(&choice_use(&made.goal), "en")
        .expect("used")
        .expect("a change");
    assert_eq!(record.revision, 2);
    let after = session.document().clone();
    // G1, S1; overheating: G2, G3, Sn1; lock-up: G2, G4, G5, G7. No choice.
    let shown = view(&after, "en");
    assert_eq!(shown.nodes.len(), 9, "{:?}", shown.nodes);
    assert!(
        shown
            .nodes
            .iter()
            .all(|node| node.kind != af_gsn::view::NodeKind::Choice)
    );
    session.undo().expect("undone");
    assert_eq!(*session.document(), before);
    session.redo().expect("redone");
    assert_eq!(*session.document(), after);

    // Made again from its record through JSON, as a proposal is kept: each
    // choice keeps the instance it is for.
    let json = serde_json::to_string(&session.steps()).expect("written");
    assert!(
        json.contains(r#""choices":[{"element":"Ch1","within":[0],"chosen":["G3"]}"#),
        "{json}"
    );
    let read: Vec<Step> = serde_json::from_str(&json).expect("read");
    let again = Session::replayed(before, 1, &read, "en").expect("made again");
    assert_eq!(view(again.document(), "en"), view(&after, "en"));
}

#[test]
fn a_choice_answered_with_the_wrong_count_changes_nothing() {
    let made = new_case("Brake case", "Main argument").expect("made");
    let before = made.document.clone();
    let mut session = Session::new(made.document, 1);
    let mut command = choice_use(&made.goal);
    if let Command::UsePattern { choices, .. } = &mut command {
        choices[0].chosen = vec!["G3".to_owned(), "G4".to_owned()];
    }
    assert_eq!(
        session.run(&command, "en"),
        Err(RunError::Refused("AF-EDIT-115"))
    );
    assert_eq!(*session.document(), before);
    assert_eq!(session.revision(), 1);
}

/// G5-Q1 (decided 13 December 2026, option a): a use of
/// `pattern-choice-ball.sacm.xmi`, a solid ball on the line into a choice,
/// one undo step, made again from its record.
#[test]
fn a_use_with_a_ball_before_a_choice_is_one_undo_step_and_is_made_again() {
    let path = format!(
        "{}/../../testdata/sacm/pattern-choice-ball.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let pattern =
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let made = new_case("Brake case", "Main argument").expect("made");
    let before = made.document.clone();
    let mut session = Session::new(made.document, 1);
    let choose = |within: usize, chosen: &str| PatternChoice {
        element: "Ch1".to_owned(),
        within: vec![within],
        chosen: vec![chosen.to_owned()],
    };
    let command = Command::UsePattern {
        pattern,
        copy: None,
        goal: Some(made.goal.clone()),
        package: None,
        values: vec![value("{system}", "the brake")],
        balls: vec![PatternBall::Many {
            element: "Ch1".to_owned(),
            within: Vec::new(),
            instances: vec![
                vec![value("{hazard}", "overheating")],
                vec![value("{hazard}", "lock-up")],
            ],
        }],
        choices: vec![choose(0, "G2"), choose(1, "G3")],
        take_statement: true,
        language: "en".to_owned(),
    };
    session
        .run(&command, "en")
        .expect("used")
        .expect("a change");
    let after = session.document().clone();
    // G1; overheating: G2 and Sn1; lock-up: G3. No choice.
    let shown = view(&after, "en");
    assert_eq!(shown.nodes.len(), 4, "{:?}", shown.nodes);
    session.undo().expect("undone");
    assert_eq!(*session.document(), before);
    session.redo().expect("redone");
    let json = serde_json::to_string(&session.steps()).expect("written");
    let read: Vec<Step> = serde_json::from_str(&json).expect("read");
    let again = Session::replayed(before, 1, &read, "en").expect("made again");
    assert_eq!(view(again.document(), "en"), view(&after, "en"));
}

/// The copy a use took from the case is the case's, not the session's to
/// make again: its id stays one that may be reserved (#1782). What the use
/// made is the session's, while undo or redo holds it.
#[test]
fn the_cases_own_copy_is_no_id_the_session_makes_again() {
    let made = new_case("Shell case", "Main argument").expect("made");
    let mut first = Session::new(made.document, 1);
    first
        .run(&use_on(None, &[]), "en")
        .expect("used")
        .expect("a change");
    let copy = first.records()[0].given.last().expect("the copy").clone();
    let mut again = Session::new(first.document().clone(), 2);
    let record = again
        .run(&use_on(Some(&made.goal), &["open_case"]), "en")
        .expect("used")
        .expect("a change");
    assert_eq!(record.given.last(), Some(&copy), "setup: the case's own");
    let made = record.created[0].clone();
    for undone in [false, true] {
        if undone {
            assert!(again.undo().is_some());
        }
        let ids: Vec<&String> = again.replayable_ids().collect();
        assert!(!ids.contains(&&copy), "{undone}");
        assert!(ids.contains(&&made), "{undone}");
    }
}
