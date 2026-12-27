//! A pattern file as the contract exposes it (pattern templates plan, T1:
//! TP2, TP3, TP19, TP20; R24, W64 and W65 of the mapping record): File ▸
//! New pattern opens one, the open result says what it is, and the pattern
//! editor's commands are taken there. In a case the menus' answers and the
//! commands refuse adding notation with AF-EDIT-069, and its problems are
//! repaired by removing it.

use af_api::Core;
use af_api::contract::{
    EditResult, MultiplicityKind, OpenResult, PatternFile, PatternTopic, ProblemRepair, TextField,
    WriteResult,
};
use af_layout::Style;

fn testdata(name: &str) -> Vec<u8> {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn core() -> Core {
    Core::without_fonts(Style::default(), "en")
}

/// `text`'s root `AssuranceCasePackage` made abstract: a pattern file.
fn as_pattern(text: &str) -> String {
    let root = "<sacm:AssuranceCasePackage ";
    assert!(text.contains(root), "setup: a root case package");
    text.replacen(root, &format!("{root}isAbstract=\"true\" "), 1)
}

/// A file of one argument package: `g` supports `plain`, `concrete` (a
/// ball with no mark, another tool's) and `hollow` (a labelled hollow ball,
/// no mark).
const ARGUMENT: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g"><name content="g"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="plain"><name content="plain"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="concrete"><name content="concrete"/><taggedValue xmi:id="tv_c"><key><value content="assuranceForge.gsn.multiplicity"/></key><content><value content="many"/></content></taggedValue></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="hollow"><name content="hollow"/><implementationConstraint xmi:id="ic_h"><content><value lang="en" content="one per hazard"/></content></implementationConstraint><taggedValue xmi:id="tv_h"><key><value content="assuranceForge.gsn.multiplicity"/></key><content><value content="optional"/></content></taggedValue><taggedValue xmi:id="tv_hl"><key><value content="assuranceForge.gsn.multiplicity.label"/></key><content><value content="ic_h"/></content></taggedValue></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i_plain" source="plain" target="g"><name content="i_plain"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i_concrete" source="concrete" target="g"><name content="i_concrete"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i_hollow" source="hollow" target="g"><name content="i_hollow"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;

fn opened(core: &mut Core, bytes: &[u8]) -> Option<PatternFile> {
    match core.open(bytes) {
        OpenResult::Opened { pattern, .. } => pattern.map(|file| *file),
        refused => panic!("setup: {refused:?}"),
    }
}

fn refused_with(result: EditResult, code: &str) {
    assert!(
        matches!(&result, EditResult::Refused { code: given } if given == code),
        "{result:?}"
    );
}

/// The repairs the open document's problem `code` offers.
fn repairs(core: &mut Core, code: &str) -> Vec<ProblemRepair> {
    core.problems()
        .expect("open")
        .problems
        .into_iter()
        .filter(|problem| problem.code == code)
        .flat_map(|problem| problem.repairs)
        .collect()
}

fn codes(core: &mut Core) -> Vec<String> {
    core.problems()
        .expect("open")
        .problems
        .into_iter()
        .map(|problem| problem.code)
        .collect()
}

#[test]
fn a_new_pattern_opens_as_a_pattern_with_its_identifier_and_version() {
    let mut core = core();
    let made = core.new_pattern(
        "New pattern",
        "Main argument",
        "argument-over-each-item",
        "0.1",
    );
    let OpenResult::Opened {
        pattern,
        nodes,
        revision,
        ..
    } = made
    else {
        panic!("{made:?}");
    };
    let pattern = pattern.map(|file| *file);
    assert_eq!(
        pattern,
        Some(PatternFile {
            name: Some("New pattern".to_owned()),
            identifier: Some("argument-over-each-item".to_owned()),
            version: Some("0.1".to_owned()),
            alias: None,
            intent: None,
            motivation: None,
            participants: None,
            collaboration: None,
            applicability: None,
            consequences: None,
            implementation: None,
            examples: None,
            known_uses: None,
            related_patterns: None,
            name_language: None,
            topic_texts: Vec::new(),
            parameters: Vec::new(),
        })
    );
    assert_eq!(nodes, 1, "W51's one Goal");
    assert!(core.is_pattern());
    // It opens saved, as a new case does (NC1).
    assert!(!core.history().modified);
    // What a save writes opens as the same pattern again.
    let WriteResult::Written { xmi, .. } = core.write() else {
        panic!("not written");
    };
    let mut again = Core::without_fonts(Style::default(), "en");
    assert_eq!(opened(&mut again, xmi.as_bytes()), pattern);
    assert!(
        !codes(&mut again)
            .iter()
            .any(|code| code.starts_with("SACM-"))
    );
    assert_eq!(revision, core.revision());
}

#[test]
fn a_new_case_and_a_case_file_are_not_patterns() {
    let mut core = core();
    assert!(matches!(
        core.new_case("New assurance case", "Main argument"),
        OpenResult::Opened { pattern: None, .. }
    ));
    assert!(!core.is_pattern());
    assert_eq!(opened(&mut core, &testdata("pattern.sacm.xmi")), None);
    assert!(codes(&mut core).iter().any(|code| code == "AF-GSN-011"));
    let fixture = opened(&mut core, &testdata("pattern-file.sacm.xmi"));
    assert_eq!(
        fixture.and_then(|file| file.identifier),
        Some("argument-over-each-command".to_owned())
    );
    assert!(!codes(&mut core).iter().any(|code| code == "AF-GSN-011"));
}

#[test]
fn a_case_refuses_adding_notation_and_offers_only_its_removal() {
    let mut core = core();
    assert_eq!(opened(&mut core, ARGUMENT.as_bytes()), None);
    let revision = core.revision();
    // The node's menu: marking is refused, as the core says it would be.
    let plain = core.element("plain").expect("plain");
    assert_eq!(plain.uninstantiated_refusal.as_deref(), Some("AF-EDIT-069"));
    refused_with(
        core.set_uninstantiated("plain", true, revision),
        "AF-EDIT-069",
    );
    // The line's menu: None alone, and only where there is a ball.
    let bare = core
        .multiplicity_choices("i_plain", "g", "plain")
        .expect("open");
    assert!(!bare.removable);
    let balled = core
        .multiplicity_choices("i_concrete", "g", "concrete")
        .expect("open");
    assert!(balled.removable);
    for offered in [&bare, &balled] {
        let refusals: Vec<Option<&str>> = offered
            .choices
            .iter()
            .map(|choice| choice.refusal.as_deref())
            .collect();
        assert_eq!(refusals, [None, Some("AF-EDIT-069"), Some("AF-EDIT-069")]);
    }
    for kind in [MultiplicityKind::Many, MultiplicityKind::Optional] {
        refused_with(
            core.set_multiplicity("i_plain", "g", "plain", Some(kind), revision),
            "AF-EDIT-069",
        );
    }
    // Element Properties: no label is given.
    let concrete = core.element("concrete").expect("concrete");
    assert_eq!(
        concrete.multiplicity_label_refusal.as_deref(),
        Some("AF-EDIT-069")
    );
    refused_with(
        core.set_text("concrete", TextField::MultiplicityLabel, "one per item"),
        "AF-EDIT-069",
    );
    assert_eq!(core.revision(), revision, "nothing changed");
    assert!(!core.history().modified);
}

#[test]
fn a_cases_problems_are_repaired_by_removing_notation() {
    let mut core = core();
    opened(&mut core, ARGUMENT.as_bytes());
    let balls = repairs(&mut core, "AF-GSN-012");
    assert!(
        balls.contains(&ProblemRepair::RemoveBall {
            relationship: "i_hollow".to_owned(),
            from: "g".to_owned(),
            to: "hollow".to_owned(),
            labelled: true,
            unmarks: false,
            refusal: None,
        }),
        "{balls:?}"
    );
    assert!(
        balls
            .iter()
            .all(|repair| matches!(repair, ProblemRepair::RemoveBall { .. })),
        "{balls:?}"
    );
    assert_eq!(
        repairs(&mut core, "AF-GSN-013"),
        [ProblemRepair::ClearLabel {
            element: "hollow".to_owned(),
            refusal: None,
        }]
    );
    // Made as the interface makes them: no node is marked.
    let revision = core.revision();
    assert!(matches!(
        core.set_text("hollow", TextField::MultiplicityLabel, ""),
        EditResult::Applied { .. }
    ));
    assert!(!repairs(&mut core, "AF-GSN-013").iter().any(|_| true));
    assert!(matches!(
        core.set_multiplicity("i_concrete", "g", "concrete", None, revision + 1),
        EditResult::Applied { .. }
    ));
    for id in ["plain", "concrete", "hollow"] {
        assert!(!core.element(id).expect("node").uninstantiated, "{id}");
    }
}

#[test]
fn a_pattern_file_takes_the_pattern_editors_commands_and_repairs() {
    let mut core = core();
    assert!(opened(&mut core, as_pattern(ARGUMENT).as_bytes()).is_some());
    let plain = core.element("plain").expect("plain");
    assert_eq!(plain.uninstantiated_refusal, None);
    let choices = core
        .multiplicity_choices("i_plain", "g", "plain")
        .expect("open");
    assert!(
        choices
            .choices
            .iter()
            .all(|choice| choice.refusal.is_none())
    );
    // AF-GSN-012 marks the node, AF-GSN-013 sets the hollow ball again.
    assert!(
        repairs(&mut core, "AF-GSN-012")
            .iter()
            .all(|repair| matches!(
                repair,
                ProblemRepair::MarkUninstantiated { refusal: None, .. }
            ))
    );
    assert!(matches!(
        repairs(&mut core, "AF-GSN-013").as_slice(),
        [ProblemRepair::RemoveLabel { marks: true, .. }]
    ));
    let revision = core.revision();
    assert!(matches!(
        core.set_multiplicity(
            "i_plain",
            "g",
            "plain",
            Some(MultiplicityKind::Many),
            revision
        ),
        EditResult::Applied { .. }
    ));
    assert_eq!(
        core.element("plain")
            .expect("plain")
            .multiplicity_label_refusal,
        None
    );
    assert!(matches!(
        core.set_text("plain", TextField::MultiplicityLabel, "one per item"),
        EditResult::Applied { .. }
    ));
    assert!(matches!(
        core.set_uninstantiated("g", true, core.revision()),
        EditResult::Applied { .. }
    ));
    // Undo takes each back.
    for _ in 0..3 {
        assert!(matches!(core.undo(), EditResult::Applied { .. }));
    }
    assert!(!core.history().modified);
}

/// A recovery copy of `bytes` opened and edited: its JSON.
fn copy_of(bytes: &[u8]) -> Vec<u8> {
    let mut core = core();
    opened(&mut core, bytes);
    assert!(matches!(
        core.set_text("g", TextField::Name, "edited"),
        EditResult::Applied { .. }
    ));
    match core.recovery_copy("case.sacm.xmi", 0.0) {
        af_api::contract::RecoveryCopy::Keep { copy, .. } => copy.into_bytes(),
        other => panic!("setup: {other:?}"),
    }
}

#[test]
fn history_says_what_the_document_is_after_a_restore_an_undo_and_a_redo() {
    // A pattern's recovery copy restored over a case, and a case's over a
    // pattern: the history read with each revision follows (R24, TP19).
    let case = ARGUMENT.as_bytes().to_vec();
    let pattern = as_pattern(ARGUMENT).into_bytes();
    for (opened_as, restored, from, to) in [
        (&case, copy_of(&pattern), false, true),
        (&pattern, copy_of(&case), true, false),
    ] {
        let mut core = core();
        opened(&mut core, opened_as);
        assert_eq!(core.history().pattern.is_some(), from);
        assert!(matches!(
            core.restore(&restored),
            EditResult::Applied { .. }
        ));
        assert_eq!(core.history().pattern.is_some(), to, "restored");
        assert_eq!(core.is_pattern(), to);
        assert!(matches!(core.undo(), EditResult::Applied { .. }));
        assert_eq!(core.history().pattern.is_some(), from, "undone");
        assert!(matches!(core.redo(), EditResult::Applied { .. }));
        assert_eq!(core.history().pattern.is_some(), to, "redone");
    }
}

#[test]
fn a_new_pattern_has_nothing_to_undo_and_its_history_says_pattern() {
    let mut core = core();
    core.new_pattern("New pattern", "Main argument", "new-pattern", "0.1");
    let history = core.history();
    assert!(!history.can_undo);
    assert_eq!(
        history.pattern.and_then(|file| file.identifier),
        Some("new-pattern".to_owned())
    );
    // Undo is refused, and the pattern stays one.
    assert!(matches!(core.undo(), EditResult::Refused { .. }));
    assert!(core.history().pattern.is_some());
}

// ===== The description (T2: TP4; R33, W77, W78) =====

/// Pattern Properties and Element Properties through the contract: the
/// history and the open result carry the description in the interface
/// language, each topic and the participant text are set and kept by a
/// save, and in a case every one is refused with AF-EDIT-090.
#[test]
fn the_description_is_read_set_and_saved_through_the_contract() {
    let mut core = self::core();
    let fixture = opened(&mut core, &testdata("pattern-file.sacm.xmi")).expect("a pattern");
    assert_eq!(
        fixture.intent.as_deref(),
        Some("Argue that each command of a shell is safe by one branch per command.")
    );
    assert_eq!(fixture.motivation, None);
    let g2 = core.element("G2").expect("G2");
    assert_eq!(
        g2.participant.as_deref(),
        Some("The claim made once for each command C1 lists.")
    );
    assert_eq!(g2.participant_refusal, None);
    let topics = [
        (PatternTopic::Name, "Each command"),
        (PatternTopic::Identifier, "each-command"),
        (PatternTopic::Version, "2.0"),
        (PatternTopic::Alias, "Per-command argument"),
        (PatternTopic::Intent, "Argue over each command."),
        (PatternTopic::Motivation, "99 alike claims."),
        (PatternTopic::Participants, "G1, S1, G2."),
        (PatternTopic::Collaboration, "S1 splits G1."),
        (PatternTopic::Applicability, "A known list."),
        (PatternTopic::Consequences, "Evidence per command."),
        (PatternTopic::Implementation, "List them in C1."),
        (PatternTopic::Examples, "The desktop shell."),
        (PatternTopic::KnownUses, "The security case."),
        (PatternTopic::RelatedPatterns, "None yet."),
    ];
    for (topic, text) in topics {
        assert!(
            matches!(
                core.set_pattern_text(topic, text),
                EditResult::Applied { .. }
            ),
            "{topic:?}"
        );
    }
    assert!(matches!(
        core.set_pattern_text(PatternTopic::Version, "2.0"),
        EditResult::Unchanged
    ));
    assert!(matches!(
        core.set_text("G2", TextField::Participant, "One per command."),
        EditResult::Applied { .. }
    ));
    let shown = core.history().pattern.expect("a pattern");
    let read = |file: &PatternFile| {
        [
            file.name.clone(),
            file.identifier.clone(),
            file.version.clone(),
            file.alias.clone(),
            file.intent.clone(),
            file.motivation.clone(),
            file.participants.clone(),
            file.collaboration.clone(),
            file.applicability.clone(),
            file.consequences.clone(),
            file.implementation.clone(),
            file.examples.clone(),
            file.known_uses.clone(),
            file.related_patterns.clone(),
        ]
    };
    let expected: Vec<Option<String>> = topics
        .iter()
        .map(|(_, text)| Some((*text).to_owned()))
        .collect();
    assert_eq!(read(&shown).to_vec(), expected);
    // Saved and opened again: the same.
    let WriteResult::Written { xmi, .. } = core.write() else {
        panic!("not written");
    };
    let mut again = self::core();
    let reopened = opened(&mut again, xmi.as_bytes()).expect("a pattern");
    assert_eq!(read(&reopened).to_vec(), expected);
    assert_eq!(
        again.element("G2").and_then(|g2| g2.participant).as_deref(),
        Some("One per command.")
    );
    // Undo takes each back, one at a time: the participant first.
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(
        core.element("G2").and_then(|g2| g2.participant).as_deref(),
        Some("The claim made once for each command C1 lists.")
    );

    // A case: the details say why, and each command is refused.
    let mut case = self::core();
    assert_eq!(opened(&mut case, ARGUMENT.as_bytes()), None);
    let before = case.write();
    let plain = case.element("plain").expect("plain");
    assert_eq!(plain.participant, None);
    assert_eq!(plain.participant_refusal.as_deref(), Some("AF-EDIT-090"));
    for (topic, text) in topics {
        refused_with(case.set_pattern_text(topic, text), "AF-EDIT-090");
    }
    refused_with(
        case.set_text("plain", TextField::Participant, "x"),
        "AF-EDIT-090",
    );
    assert_eq!(case.write(), before, "the case is as it was");
}

/// T3 (TP5 to TP8; R34, W79): a pattern's parameters as Pattern Properties
/// lists them, the glossary marking them, the checks with their repairs
/// made through the contract, and a declaration saved and opened again. In
/// a case nothing is checked and a declaration is refused with AF-EDIT-091.
#[test]
fn parameters_are_listed_checked_repaired_and_saved_through_the_contract() {
    use af_api::contract::{PatternParameter, TermField};
    let mut core = self::core();
    let fixture = opened(&mut core, &testdata("pattern-file.sacm.xmi")).expect("a pattern");
    let command = PatternParameter {
        token: "{command}".to_owned(),
        term: Some("term_command".to_owned()),
        definition: Some("A command the desktop shell offers its interface.".to_owned()),
        definition_texts: af_api::contract::LangText {
            values: vec![
                af_api::contract::LangValue {
                    lang: Some("en".to_owned()),
                    text: "A command the desktop shell offers its interface.".to_owned(),
                },
                af_api::contract::LangValue {
                    lang: Some("ja".to_owned()),
                    text: "デスクトップシェルがインターフェースに提供するコマンド。".to_owned(),
                },
            ],
            shown: Some(0),
            english: None,
        },
        nodes: ["G2", "C2", "G3", "G4", "Sn1"].map(str::to_owned).to_vec(),
        refusal: None,
    };
    assert_eq!(fixture.parameters, std::slice::from_ref(&command));
    let glossary = core.glossary().expect("open");
    let terms: Vec<_> = glossary.packages.iter().flat_map(|p| &p.terms).collect();
    assert!(terms.len() == 1 && terms[0].parameter, "{terms:?}");
    // The fixture has nothing for the pattern checks to say.
    let pattern_codes = [
        "AF-GSN-027",
        "AF-GSN-028",
        "AF-GSN-029",
        "AF-GSN-030",
        "AF-GSN-031",
        "AF-GSN-032",
    ];
    let found = codes(&mut core);
    assert!(
        !found
            .iter()
            .any(|code| pattern_codes.contains(&code.as_str())),
        "{found:?}"
    );

    // A token in G1, which is concrete: not declared, and not uninstantiated.
    assert!(matches!(
        core.set_text(
            "G1",
            TextField::Statement,
            "Every {item} of the shell is checked."
        ),
        EditResult::Applied { .. }
    ));
    let list = core.problems().expect("open").problems;
    let undeclared = list
        .iter()
        .find(|problem| problem.code == "AF-GSN-027")
        .expect("AF-GSN-027");
    assert_eq!(undeclared.elements[0].id, "G1");
    assert_eq!(undeclared.requirement.as_deref(), Some("GSN3-PAT-007"));
    assert_eq!(
        undeclared.repairs,
        [ProblemRepair::DeclareParameter {
            token: "{item}".to_owned(),
            refusal: None
        }]
    );
    assert_eq!(
        repairs(&mut core, "AF-GSN-029"),
        [ProblemRepair::MarkUninstantiated {
            element: "G1".to_owned(),
            refusal: None
        }]
    );
    let shown = core.history().pattern.expect("a pattern");
    assert_eq!(
        shown.parameters[0],
        PatternParameter {
            token: "{item}".to_owned(),
            term: None,
            definition: None,
            definition_texts: af_api::contract::LangText::default(),
            nodes: vec!["G1".to_owned()],
            refusal: None,
        }
    );
    // Declared through the contract, its definition set as a term's.
    let EditResult::Applied { element, .. } = core.declare_parameter("{item}", "", "Glossary")
    else {
        panic!("not declared");
    };
    let term = element.expect("the term");
    assert!(matches!(
        core.set_term_text(&term, TermField::Definition, "An item of the shell."),
        EditResult::Applied { .. }
    ));
    let rows = core.history().pattern.expect("a pattern").parameters;
    assert_eq!(rows[0].term.as_deref(), Some(term.as_str()));
    assert_eq!(rows[0].definition.as_deref(), Some("An item of the shell."));
    assert!(!codes(&mut core).contains(&"AF-GSN-027".to_owned()));
    refused_with(
        core.declare_parameter("{item}", "", "Glossary"),
        "AF-EDIT-093",
    );
    refused_with(
        core.declare_parameter("item", "", "Glossary"),
        "AF-EDIT-092",
    );
    // Its use gone, it is unused, and its row and repair offer removal.
    assert!(matches!(
        core.set_text("G1", TextField::Statement, "Every command is checked."),
        EditResult::Applied { .. }
    ));
    assert_eq!(
        repairs(&mut core, "AF-GSN-028"),
        [ProblemRepair::RemoveParameter {
            term: term.clone(),
            token: "{item}".to_owned(),
            refusal: None
        }]
    );
    let rows = core.history().pattern.expect("a pattern").parameters;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0], command);
    assert!(rows[1].nodes.is_empty() && rows[1].refusal.is_none());
    // Saved and opened again: declared, defined, and unused.
    let WriteResult::Written { xmi, .. } = core.write() else {
        panic!("not written");
    };
    let mut again = self::core();
    let reopened = opened(&mut again, xmi.as_bytes()).expect("a pattern");
    assert_eq!(reopened.parameters, rows);
    assert!(matches!(
        core.remove_term(&term),
        EditResult::Applied { .. }
    ));
    assert_eq!(
        core.history().pattern.expect("a pattern").parameters,
        [command]
    );

    // A case: nothing listed, nothing checked, a declaration refused.
    let mut case = self::core();
    assert_eq!(
        opened(
            &mut case,
            ARGUMENT
                .replace("content=\"g\"", "content=\"{g}\"")
                .as_bytes()
        ),
        None
    );
    let found = codes(&mut case);
    assert!(
        !found
            .iter()
            .any(|code| pattern_codes.contains(&code.as_str())),
        "{found:?}"
    );
    let before = case.write();
    refused_with(case.declare_parameter("{g}", "", "Glossary"), "AF-EDIT-091");
    assert_eq!(case.write(), before, "the case is as it was");
    // An abstract term written as a token, in a case: no parameter there
    // either (R34), in the glossary as in the problem list.
    let fixture = String::from_utf8(testdata("pattern-file.sacm.xmi")).expect("utf-8");
    let concrete_root = fixture.replacen(
        "xmi:id=\"pattern_commands\" isAbstract=\"true\"",
        "xmi:id=\"pattern_commands\"",
        1,
    );
    assert_ne!(concrete_root, fixture, "setup: the root made concrete");
    let mut case = self::core();
    assert_eq!(opened(&mut case, concrete_root.as_bytes()), None);
    let glossary = case.glossary().expect("open");
    let terms: Vec<_> = glossary.packages.iter().flat_map(|p| &p.terms).collect();
    assert!(
        terms.iter().all(|term| !term.parameter) && !terms.is_empty(),
        "{terms:?}"
    );
}

/// #1770: a token in the description of a challenge that points at a line is
/// said of that challenge, named with the line it points at in brackets.
#[test]
fn issue_1770_a_challenge_of_a_line_is_named_by_the_line_it_points_at() {
    let mut core = core();
    let text = String::from_utf8(testdata("challenges.sacm.xmi")).expect("setup");
    assert!(opened(&mut core, as_pattern(&text).as_bytes()).is_some());
    assert!(matches!(
        core.set_text_in(
            "k_complete",
            TextField::Statement,
            "The {hazard} log is not whole.",
            "en"
        ),
        EditResult::Applied { .. }
    ));
    let problems = core.problems().expect("open").problems;
    let undeclared = problems
        .iter()
        .find(|problem| problem.code == "AF-GSN-027")
        .expect("AF-GSN-027");
    assert_eq!(undeclared.elements[0].id, "k_complete");
    assert_eq!(
        undeclared.elements[0].identifier.as_deref(),
        Some("cg_complete – (g_top – s_hazards, g_trap, g_moving)")
    );
}
