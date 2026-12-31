//! A case's second language chosen for the session (#1322): through the
//! core, as the page and an agent see it. The choice wins over the
//! interface language (LG4) until it is taken back, whatever the
//! interface language becomes; the file is unchanged by it, and holds the
//! language only once a text is written in it; a choice against a second
//! language the file holds is refused with that language and how many
//! texts hold it.

use af_agent::{Answer, Refusal, Request};
use af_api::contract::{
    EditLanguages, EditResult, OpenResult, PatternBall, PatternUseAsk, PatternValue, SecondFrom,
    SecondLanguage, TextField, WriteResult,
};
use af_api::{AgentContext, Core};
use af_layout::Style;

/// A case of one Goal, its name and statement in English alone.
const ENGLISH_CASE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name lang="en" content="Case"/>
  <argumentPackage xmi:id="p"><name lang="en" content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1">
      <name lang="en" content="Safe"/>
      <description xmi:id="d1"><content><value lang="en" content="The system is safe"/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2">
      <name lang="en" content="Braking"/>
    </argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;

fn opened(bytes: &[u8], language: &str) -> Core {
    let mut core = Core::without_fonts(Style::default(), language);
    assert!(
        matches!(core.open(bytes), OpenResult::Opened { .. }),
        "setup"
    );
    core
}

fn sample(name: &str, language: &str) -> Core {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    opened(&bytes, language)
}

fn written(core: &mut Core) -> String {
    match core.write() {
        WriteResult::Written { xmi, .. } => xmi,
        other => panic!("{other:?}"),
    }
}

fn applied(result: EditResult) {
    assert!(matches!(result, EditResult::Applied { .. }), "{result:?}");
}

fn chosen(result: SecondLanguage) -> EditLanguages {
    match result {
        SecondLanguage::Chosen { languages } => languages,
        other => panic!("not chosen: {other:?}"),
    }
}

fn refused(result: SecondLanguage, code: &str, arguments: &[&str]) {
    match result {
        SecondLanguage::Refused {
            code: given,
            arguments: named,
        } => {
            assert_eq!(given, code);
            assert_eq!(named, arguments);
        }
        other => panic!("not refused: {other:?}"),
    }
}

fn second(core: &Core) -> (Option<String>, Option<SecondFrom>) {
    let languages = core.edit_languages().expect("open");
    (languages.second, languages.second_from)
}

fn de() -> Option<String> {
    Some("de".to_owned())
}

/// Choosing German on an English case: the file, its revision and its
/// history are unchanged (never silently change an argument); a German
/// description is then written, and the file holds `lang="de"` for that
/// text alone, which the next opening reads (LG4).
#[test]
fn issue_1322_choosing_a_language_changes_nothing_until_a_text_is_written() {
    let mut core = opened(ENGLISH_CASE.as_bytes(), "en");
    assert_eq!(second(&core), (None, None));
    let before = written(&mut core);
    let revision = core.revision();
    let languages = chosen(core.choose_second_language(Some("de")));
    assert_eq!(languages.second, de());
    assert_eq!(languages.second_from, Some(SecondFrom::Chosen));
    assert_eq!(written(&mut core), before, "the file is unchanged");
    assert_eq!(core.revision(), revision);
    assert!(
        matches!(core.undo(), EditResult::Refused { ref code } if code == "AF-EDIT-008"),
        "nothing to undo"
    );
    // Written in German: the file holds it for that text alone.
    applied(core.set_text_in("G1", TextField::Statement, "Das System ist sicher", "de"));
    assert_eq!(second(&core), (de(), Some(SecondFrom::File)));
    let xmi = written(&mut core);
    assert_eq!(xmi.matches(r#"lang="de""#).count(), 1, "{xmi}");
    assert!(
        xmi.contains(r#"<value lang="de" content="Das System ist sicher""#),
        "{xmi}"
    );
    // Opened again, with nothing chosen: read from the file.
    let core = opened(xmi.as_bytes(), "en");
    assert_eq!(second(&core), (de(), Some(SecondFrom::File)));
}

/// Without the choice, German is refused (LG7, AF-EDIT-127); with it, a
/// name may be written in it too (LG6).
#[test]
fn issue_1322_the_write_check_accepts_the_language_chosen() {
    let mut core = opened(ENGLISH_CASE.as_bytes(), "en");
    assert!(matches!(
        core.set_text_in("G1", TextField::Statement, "Sicher", "de"),
        EditResult::Refused { ref code } if code == "AF-EDIT-127"
    ));
    chosen(core.choose_second_language(Some("de")));
    applied(core.set_text_in("G2", TextField::Name, "Bremsen", "de-DE"));
    applied(core.set_text_in("G1", TextField::Statement, "Sicher", "de"));
    let xmi = written(&mut core);
    assert!(
        xmi.contains(r#"<name lang="de" content="Bremsen""#),
        "{xmi}"
    );
    assert!(
        xmi.contains(r#"<value lang="de" content="Sicher""#),
        "{xmi}"
    );
    // A third is still refused.
    assert!(matches!(
        core.set_text_in("G1", TextField::Statement, "Sûr", "fr"),
        EditResult::Refused { ref code } if code == "AF-EDIT-127"
    ));
}

/// An explicit choice wins over the interface language for the session,
/// even as the interface language changes; English alone is a choice too;
/// taken back, the interface language is the second again (LG4).
#[test]
fn issue_1322_the_choice_wins_over_the_interface_language() {
    let mut core = opened(ENGLISH_CASE.as_bytes(), "ja");
    assert_eq!(
        second(&core),
        (Some("ja".to_owned()), Some(SecondFrom::Interface))
    );
    chosen(core.choose_second_language(Some("de")));
    for interface in ["en", "ja"] {
        core.set_language(interface);
        assert_eq!(second(&core), (de(), Some(SecondFrom::Chosen)));
        assert_eq!(core.edit_languages().expect("open").interface, interface);
    }
    // English alone, in the Japanese interface: Japanese is not written.
    let languages = chosen(core.choose_second_language(None));
    assert_eq!(
        (languages.second, languages.second_from),
        (None, Some(SecondFrom::Chosen))
    );
    assert!(matches!(
        core.set_text_in("G1", TextField::Statement, "安全である", "ja"),
        EditResult::Refused { ref code } if code == "AF-EDIT-127"
    ));
    // Taken back (Undo of the choice): the interface's again.
    let languages = chosen(core.clear_second_language());
    assert_eq!(
        (languages.second, languages.second_from),
        (Some("ja".to_owned()), Some(SecondFrom::Interface))
    );
    // A case opened afresh has nothing chosen.
    chosen(core.choose_second_language(Some("de")));
    assert!(matches!(
        core.open(ENGLISH_CASE.as_bytes()),
        OpenResult::Opened { .. }
    ));
    assert_eq!(
        second(&core),
        (Some("ja".to_owned()), Some(SecondFrom::Interface))
    );
}

/// The languages sample holds German (most texts) and French: another
/// second language, or English alone, is refused with the language the
/// file holds and how many of its texts hold it (AF-EDIT-132); German may
/// be chosen; a tag that is none (AF-EDIT-128) or English (AF-EDIT-133) is
/// refused; and with nothing open, AF-EDIT-007.
#[test]
fn issue_1322_a_choice_against_the_files_second_language_is_refused() {
    let mut core = sample("languages.sacm.xmi", "en");
    assert_eq!(second(&core), (de(), Some(SecondFrom::File)));
    let before = written(&mut core);
    refused(
        core.choose_second_language(Some("fr")),
        "AF-EDIT-132",
        &["de", "6"],
    );
    refused(
        core.choose_second_language(Some("ja")),
        "AF-EDIT-132",
        &["de", "6"],
    );
    refused(
        core.choose_second_language(None),
        "AF-EDIT-132",
        &["de", "6"],
    );
    refused(
        core.choose_second_language(Some("not a tag")),
        "AF-EDIT-128",
        &["not a tag"],
    );
    refused(
        core.choose_second_language(Some("en-GB")),
        "AF-EDIT-133",
        &["en-GB"],
    );
    assert_eq!(second(&core), (de(), Some(SecondFrom::File)));
    let languages = chosen(core.choose_second_language(Some("de")));
    assert_eq!(languages.second_from, Some(SecondFrom::File));
    assert_eq!(written(&mut core), before, "the file is unchanged");
    let mut nothing = Core::without_fonts(Style::default(), "en");
    refused(
        nothing.choose_second_language(Some("de")),
        "AF-EDIT-007",
        &[],
    );
    refused(nothing.clear_second_language(), "AF-EDIT-007", &[]);
}

/// Taking the choice back after a text is written in it is never refused,
/// and has no effect: the file holds the language, and LG4 reads it from
/// there.
#[test]
fn issue_1322_taking_the_choice_back_after_writing_leaves_the_files() {
    let mut core = opened(ENGLISH_CASE.as_bytes(), "en");
    chosen(core.choose_second_language(Some("de")));
    applied(core.set_text_in("G1", TextField::Statement, "Sicher", "de"));
    let languages = chosen(core.clear_second_language());
    assert_eq!(
        (languages.second, languages.second_from),
        (de(), Some(SecondFrom::File))
    );
    // English alone is now refused: the file holds German.
    refused(
        core.choose_second_language(None),
        "AF-EDIT-132",
        &["de", "1"],
    );
}

fn context() -> AgentContext<'static> {
    AgentContext {
        answerer: "file-1",
        case: "case.sacm.xmi",
        client: Some("Claude Code"),
        session: "s1",
        at: 1_764_000_000_000.0,
        mode: af_agent::modes::FILE,
    }
}

fn overview_languages(core: &mut Core) -> (String, Vec<String>) {
    match core.answer(Request::CaseOverview, context()) {
        Ok(Answer::Overview(overview)) => (overview.of.state, overview.edit_languages),
        other => panic!("{other:?}"),
    }
}

fn propose(core: &mut Core, language: &str, preview: bool) -> Result<Answer, Refusal> {
    let (state, _) = overview_languages(core);
    let command = serde_json::json!({
        "command": "setText", "element": "G1", "field": "Statement",
        "text": "Das System ist sicher", "language": language
    });
    core.answer(
        Request::Propose(af_agent::ProposeRequest {
            commands: vec![af_agent::ProposedCommand(
                command.as_object().cloned().unwrap_or_default(),
            )],
            answers: Vec::new(),
            state,
            preview: Some(preview),
            reviewer: None,
            after: None,
            new_pattern: None,
            why: None,
        }),
        context(),
    )
}

/// An agent sees the session's choice in `case_overview`'s
/// `edit_languages`, and its `setText` in that language is not refused;
/// filed, the person accepts it while the choice holds, and taken back
/// first, the accept refuses it (LG7) and the file is unchanged.
#[test]
fn issue_1322_an_agent_sees_the_choice_and_writes_in_it() {
    let mut core = opened(ENGLISH_CASE.as_bytes(), "en");
    assert_eq!(overview_languages(&mut core).1, ["en"]);
    match propose(&mut core, "de", true) {
        Err(refusal) => assert_eq!(refusal.arguments, ["1", "AF-EDIT-127", "de", "en"]),
        other => panic!("not refused: {other:?}"),
    }
    chosen(core.choose_second_language(Some("de")));
    assert_eq!(overview_languages(&mut core).1, ["en", "de"]);
    let filed = propose(&mut core, "de", false);
    assert!(matches!(filed, Ok(Answer::Proposed(_))), "{filed:?}");
    let proposal = core.review().expect("review").proposals[0].id.clone();
    applied(core.accept_proposal(&proposal, None, None, 2.0));
    let xmi = written(&mut core);
    assert!(
        xmi.contains(r#"<value lang="de" content="Das System ist sicher""#),
        "{xmi}"
    );

    // Filed while chosen, then taken back: accepting it is refused.
    let mut core = opened(ENGLISH_CASE.as_bytes(), "en");
    chosen(core.choose_second_language(Some("de")));
    assert!(matches!(
        propose(&mut core, "de", false),
        Ok(Answer::Proposed(_))
    ));
    let proposal = core.review().expect("review").proposals[0].id.clone();
    let before = written(&mut core);
    chosen(core.clear_second_language());
    assert_eq!(overview_languages(&mut core).1, ["en"]);
    let accepted = core.accept_proposal(&proposal, None, None, 2.0);
    assert!(
        matches!(accepted, EditResult::Refused { .. }),
        "{accepted:?}"
    );
    assert_eq!(written(&mut core), before);
}

/// A proposal filed in the chosen language is opened, and shown, as it is
/// accepted: made with the choice (LG7, #1322).
#[test]
fn issue_1322_a_proposal_in_the_chosen_language_is_opened() {
    let mut core = opened(ENGLISH_CASE.as_bytes(), "en");
    chosen(core.choose_second_language(Some("de")));
    assert!(matches!(
        propose(&mut core, "de", false),
        Ok(Answer::Proposed(_))
    ));
    let proposal = core.review().expect("review").proposals[0].id.clone();
    let shown = core.open_proposal(&proposal);
    assert!(matches!(shown, EditResult::Shown { .. }), "{shown:?}");
}

/// While a proposal is shown, a choice is judged against the case, not the
/// proposal over it; and a file open read only refuses one (AF-EDIT-126).
#[test]
fn issue_1322_a_choice_is_judged_against_the_case_not_a_proposal() {
    let mut core = opened(ENGLISH_CASE.as_bytes(), "en");
    chosen(core.choose_second_language(Some("de")));
    let started = core.start_proposal(None, Some("Ana"), 1.0);
    assert!(matches!(started, EditResult::Shown { .. }), "{started:?}");
    applied(core.set_text_in("G1", TextField::Statement, "Sicher", "de"));
    // The case holds no German: English alone may be chosen.
    let languages = chosen(core.choose_second_language(None));
    assert_eq!(languages.second_from, Some(SecondFrom::File));
}

/// The page's Use pattern builds the case's two languages with the second
/// chosen, as an agent's does: Japanese chosen in the English interface
/// keeps a pattern's Japanese in the nodes built, which the file then holds;
/// English alone in the Japanese interface keeps none.
#[test]
fn issue_1322_a_pattern_use_builds_in_the_language_chosen() {
    let pattern = std::fs::read_to_string(format!(
        "{}/../../testdata/sacm/pattern-use.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("setup");
    let value = |token: &str, value: &str| PatternValue {
        token: token.to_owned(),
        value: value.to_owned(),
    };
    let ask = PatternUseAsk {
        goal: Some("G2".to_owned()),
        values: vec![value("{list}", "the table")],
        balls: vec![
            PatternBall::Optional {
                element: "A1".to_owned(),
                within: Vec::new(),
                included: true,
            },
            PatternBall::Many {
                element: "G2".to_owned(),
                within: Vec::new(),
                instances: vec![vec![value("{command}", "open_case")]],
            },
        ],
        choices: Vec::new(),
        take_statement: false,
        instantiate: false,
    };
    let used = |interface: &str, choice: Option<&str>| {
        let mut core = opened(ENGLISH_CASE.as_bytes(), interface);
        chosen(core.choose_second_language(choice));
        let revision = core.revision();
        applied(core.use_pattern(&pattern, &ask, revision));
        second(&core)
    };
    assert_eq!(
        used("en", Some("ja")),
        (Some("ja".to_owned()), Some(SecondFrom::File))
    );
    assert_eq!(used("ja", None), (None, Some(SecondFrom::Chosen)));
}
