//! A case in English and one more language (`docs/roadmap/languages.md`,
//! LG1 to LG8; #837): through the core, as the page and an agent edit. An
//! edit never replaces or mislabels another language's text, for every kind
//! of text: a statement, a name, a pattern's topic (W77), a participant text
//! (W78) and a glossary definition (W41). The two languages written are
//! read from the file (LG4); a write in any other is refused (AF-EDIT-127).

use af_agent::{Answer, Refusal, Request};
use af_api::contract::{
    EditResult, LangText, LangValue, OpenResult, PatternTopic, TermField, TextField, WriteResult,
};
use af_api::{AgentContext, Core};
use af_layout::Style;

/// The Japanese interface, as #837 found it.
const JA: &str = "ja";

/// A case of one Goal, its name and statement in English alone.
const ENGLISH_CASE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name lang="en" content="Case"/>
  <argumentPackage xmi:id="p"><name lang="en" content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1">
      <name lang="en" content="Safe"/>
      <description xmi:id="d1"><content><value lang="en" content="The system is safe"/></content></description>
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

fn refused(result: EditResult, code: &str) {
    match result {
        EditResult::Refused { code: given } => assert_eq!(given, code),
        other => panic!("not refused: {other:?}"),
    }
}

fn texts(values: &[(Option<&str>, &str)], shown: Option<u32>) -> LangText {
    LangText {
        values: values
            .iter()
            .map(|(lang, text)| LangValue {
                lang: lang.map(str::to_owned),
                text: (*text).to_owned(),
            })
            .collect(),
        shown,
    }
}

/// #837, as the maintainer's scenario says it: the Japanese interface, a
/// case held in English. A Japanese edit keeps the English and adds
/// Japanese tagged `ja`; a name typed in Japanese takes `ja`, and Undo
/// brings the English name back.
#[test]
fn issue_837_japanese_interface_english_text_keeps_the_english() {
    let mut core = opened(ENGLISH_CASE.as_bytes(), JA);
    // The second language is the interface's: the case holds no other.
    let two = core.edit_languages().expect("open");
    assert_eq!(
        (
            two.interface.as_str(),
            two.english.as_str(),
            two.second.as_deref()
        ),
        ("ja", "en", Some("ja"))
    );
    applied(core.set_text_in("G1", TextField::Statement, "システムは安全である", JA));
    let xmi = written(&mut core);
    assert!(
        xmi.contains(r#"lang="en" content="The system is safe""#),
        "{xmi}"
    );
    assert!(
        xmi.contains(r#"lang="ja" content="システムは安全である""#),
        "{xmi}"
    );
    assert!(!xmi.contains(r#"lang="en" content="システム"#), "{xmi}");
    let element = core.element("G1").expect("G1");
    assert_eq!(
        element.statement_texts,
        texts(
            &[
                (Some("en"), "The system is safe"),
                (Some("ja"), "システムは安全である")
            ],
            Some(1)
        )
    );

    applied(core.set_text_in("G1", TextField::Name, "安全", JA));
    let xmi = written(&mut core);
    assert!(xmi.contains(r#"lang="ja" content="安全""#), "{xmi}");
    assert_eq!(
        core.element("G1").and_then(|g1| g1.name_language),
        Some("ja".to_owned())
    );
    // Undo takes the name back, its language with it, in one step.
    applied(core.undo());
    let xmi = written(&mut core);
    assert!(xmi.contains(r#"<name lang="en" content="Safe""#), "{xmi}");
    assert!(xmi.contains(r#"lang="ja" content="システムは安全である""#));
    // And the statement's Japanese with the next.
    applied(core.undo());
    assert!(!written(&mut core).contains("システム"));
}

/// The page, until it offers the two languages, writes in the interface
/// language (`set_text`): the #837 edit is then right too.
#[test]
fn the_page_writes_in_the_interface_language_until_it_chooses() {
    let mut core = opened(ENGLISH_CASE.as_bytes(), JA);
    applied(core.set_text("G1", TextField::Statement, "システムは安全である"));
    let element = core.element("G1").expect("G1");
    assert_eq!(element.statement_texts.values.len(), 2);
    assert_eq!(element.statement.as_deref(), Some("システムは安全である"));
}

/// Until it chooses, the page's write in the interface language is not
/// checked against the two: a Japanese interface on a case in English and
/// German still edits, and adds Japanese beside them (LG1). Only a
/// language asked for is checked (LG7).
#[test]
fn the_page_writing_in_the_interface_language_is_not_refused() {
    let german = ENGLISH_CASE.replace(
        r#"<value lang="en" content="The system is safe"/>"#,
        r#"<value lang="en" content="The system is safe"/><value lang="de" content="Das System ist sicher"/>"#,
    );
    let mut core = opened(german.as_bytes(), JA);
    let two = core.edit_languages().expect("open");
    assert_eq!(two.second.as_deref(), Some("de"));
    refused(
        core.set_text_in("G1", TextField::Statement, "安全", JA),
        "AF-EDIT-127",
    );
    applied(core.set_text("G1", TextField::Statement, "システムは安全である"));
    let element = core.element("G1").expect("G1");
    assert_eq!(element.statement_texts.values.len(), 3);
    assert_eq!(element.statement.as_deref(), Some("システムは安全である"));
    let xmi = written(&mut core);
    assert!(xmi.contains(r#"lang="de" content="Das System ist sicher""#));
    assert!(xmi.contains(r#"lang="ja" content="システムは安全である""#));
}

/// LG5: the English interface shows the English, a third language falls
/// back to English, not to the first value.
#[test]
fn lg5_a_text_falls_back_to_english_then_the_first() {
    let mut core = sample("terms.sacm.xmi", "sv");
    // term_kiken holds Japanese first, then English.
    let glossary = core.glossary().expect("glossary");
    let kiken = glossary
        .packages
        .iter()
        .flat_map(|package| &package.terms)
        .find(|term| term.id == "term_kiken")
        .expect("term_kiken");
    assert_eq!(
        kiken.definition.as_deref(),
        Some("A potential source of harm (Japanese term).")
    );
    assert_eq!(kiken.definition_texts.shown, Some(1));
    core.set_language("ja");
    let glossary = core.glossary().expect("glossary");
    let kiken = glossary
        .packages
        .iter()
        .flat_map(|package| &package.terms)
        .find(|term| term.id == "term_kiken")
        .expect("term_kiken");
    assert_eq!(kiken.definition_texts.shown, Some(0));
}

/// #1171 (WCAG 3.1.2): each list's text carries its own language, so the
/// page sets `lang` on it: the Argument Navigator's name and statement (the
/// value shown, LG5), the Case Explorer's package name, the Evidence tab's
/// name and statement and the name of what a piece of evidence cites. A
/// text with no `lang` has none (LG8); a term's value is in no language.
#[test]
fn issue_1171_the_lists_give_the_language_of_each_text_they_show() {
    let mut core = sample("languages.sacm.xmi", "en");
    let row = |core: &Core, id: &str| {
        let outline = core.outline().expect("outline");
        let row = outline
            .rows
            .into_iter()
            .find(|row| row.id == id && !row.reference)
            .expect("row");
        (row.name_language, row.statement_language)
    };
    let some = |tag: &str| Some(tag.to_owned());
    assert_eq!(row(&core, "G2"), (some("de"), some("en")));
    // Held in German alone: German is shown, in either interface (LG5).
    assert_eq!(row(&core, "G3"), (some("en"), some("de")));
    assert_eq!(row(&core, "Sn1"), (some("de"), some("de")));
    let package = core
        .packages()
        .into_iter()
        .find(|package| package.id == "pkg_languages")
        .expect("package");
    assert_eq!(package.name_language, some("en"));
    let evidence = core.evidence().expect("evidence");
    let sn1 = evidence
        .rows
        .iter()
        .find(|row| row.id == "Sn1")
        .expect("Sn1");
    assert_eq!(
        (sn1.name_language.clone(), sn1.statement_language.clone()),
        (some("de"), some("de"))
    );
    assert_eq!(sn1.cites[0].name_language, some("fr"));
    // In the Japanese interface, G2's statement falls back to English.
    core.set_language(JA);
    assert_eq!(row(&core, "G2"), (some("de"), some("en")));
    // A name and a statement with no `lang` have none.
    let untagged = opened(
        ENGLISH_CASE
            .replace(
                r#"<name lang="en" content="Safe"/>"#,
                r#"<name content="Safe"/>"#,
            )
            .replace(r#"<value lang="en" "#, "<value ")
            .as_bytes(),
        "en",
    );
    assert_eq!(row(&untagged, "G1"), (None, None));
    // An empty name has no language, whatever its `lang`.
    let unnamed = opened(
        ENGLISH_CASE
            .replace(
                r#"<name lang="en" content="P"/>"#,
                r#"<name lang="en" content=""/>"#,
            )
            .as_bytes(),
        "en",
    );
    let package = unnamed
        .packages()
        .into_iter()
        .find(|package| package.id == "p")
        .expect("p");
    assert_eq!(package.name_language, None);
    // A statement read as a term's value (an `ExpressionLangString`, L8)
    // is in no language: a term's value is a `String` (SACM 2.3 §10.9).
    let terms = sample("terms.sacm.xmi", "en");
    assert_eq!(row(&terms, "G3"), (None, None));
}

/// The page's write without a language keeps a name's language: a typo
/// fixed in an English name in the Japanese interface leaves it English
/// (LG1), and a name with none keeps none: a node's name and a term's
/// alike.
#[test]
fn the_page_writing_a_name_in_no_language_keeps_its_language() {
    let mut core = opened(ENGLISH_CASE.as_bytes(), JA);
    applied(core.set_text("G1", TextField::Name, "Safety"));
    assert_eq!(
        core.element("G1").and_then(|g1| g1.name_language),
        Some("en".to_owned())
    );
    assert!(written(&mut core).contains(r#"<name lang="en" content="Safety""#));
    let mut core = sample("terms.sacm.xmi", JA);
    applied(core.set_term_text("term_safety", TermField::Name, "Safety!"));
    let glossary = core.glossary().expect("glossary");
    let safety = glossary
        .packages
        .iter()
        .flat_map(|package| &package.terms)
        .find(|term| term.id == "term_safety")
        .expect("term_safety");
    // The sample's term name has no language, and keeps none.
    assert_eq!(safety.name_language, None);
}

/// A glossary definition (W41) follows LG1: its Japanese added beside the
/// English.
#[test]
fn lg1_a_definition_in_japanese_keeps_the_english() {
    let mut core = sample("terms.sacm.xmi", JA);
    applied(core.set_term_text_in(
        "term_safety",
        TermField::Definition,
        "受け入れられないリスクがないこと。",
        JA,
    ));
    let glossary = core.glossary().expect("glossary");
    let safety = glossary
        .packages
        .iter()
        .flat_map(|package| &package.terms)
        .find(|term| term.id == "term_safety")
        .expect("term_safety");
    assert_eq!(
        safety.definition_texts,
        texts(
            &[
                (Some("en"), "Freedom from unacceptable risk."),
                (Some("ja"), "受け入れられないリスクがないこと。")
            ],
            Some(1)
        )
    );
    // A term's name takes the language it is written in (LG6).
    applied(core.set_term_text_in("term_safety", TermField::Name, "安全", JA));
    let glossary = core.glossary().expect("glossary");
    let safety = glossary
        .packages
        .iter()
        .flat_map(|package| &package.terms)
        .find(|term| term.id == "term_safety")
        .expect("term_safety");
    assert_eq!(safety.name_language.as_deref(), Some("ja"));
}

/// A pattern's topic (W77) and a participant text (W78) follow LG1: an
/// English text is kept when the Japanese is written.
#[test]
fn lg1_a_pattern_topic_and_a_participant_text_keep_the_english() {
    let mut core = sample("pattern-file.sacm.xmi", "en");
    applied(core.set_pattern_text_in(PatternTopic::Motivation, "Many alike claims.", "en"));
    // G1 has no participant text yet.
    applied(core.set_text_in("G1", TextField::Participant, "The claim.", "en"));
    core.set_language(JA);
    applied(core.set_pattern_text_in(PatternTopic::Motivation, "似た主張が多い。", JA));
    applied(core.set_text_in("G1", TextField::Participant, "主張。", JA));
    let pattern = core.history().pattern.expect("a pattern");
    let motivation = pattern
        .topic_texts
        .iter()
        .find(|topic| topic.topic == PatternTopic::Motivation)
        .expect("motivation");
    assert_eq!(
        motivation.texts,
        texts(
            &[
                (Some("en"), "Many alike claims."),
                (Some("ja"), "似た主張が多い。")
            ],
            Some(1)
        )
    );
    assert_eq!(
        core.element("G1").expect("G1").participant_texts,
        texts(
            &[(Some("en"), "The claim."), (Some("ja"), "主張。")],
            Some(1)
        )
    );
    // The pattern's name takes the language chosen (LG6).
    applied(core.set_pattern_text_in(PatternTopic::Name, "各コマンド", JA));
    assert_eq!(
        core.history()
            .pattern
            .and_then(|pattern| pattern.name_language),
        Some("ja".to_owned())
    );
}

/// LG7: a write names one of the two languages, or for a name the one it
/// has; any other is refused, the case as it was.
#[test]
fn lg7_a_language_not_of_the_two_is_refused() {
    let mut core = sample("oasc-ja.sacm.xmi", "en");
    let two = core.edit_languages().expect("open");
    assert_eq!(two.english, "en");
    assert!(
        two.second
            .as_deref()
            .is_some_and(|second| second.starts_with("ja"))
    );
    let before = written(&mut core);
    let goal = "G1".to_owned();
    assert_eq!(
        core.element(&goal)
            .map(|g1| g1.statement_texts.values.len()),
        Some(2)
    );
    refused(
        core.set_text_in(&goal, TextField::Statement, "Sicher", "de"),
        "AF-EDIT-127",
    );
    refused(
        core.set_text_in(&goal, TextField::Name, "Sicher", "de"),
        "AF-EDIT-127",
    );
    refused(
        core.set_text_in(&goal, TextField::Statement, "Sicher", "not a tag"),
        "AF-EDIT-127",
    );
    assert_eq!(written(&mut core), before);
    // A tag of one of the two is written as the case holds it.
    applied(core.set_text_in(&goal, TextField::Statement, "Safe", "EN-gb"));
    assert!(!written(&mut core).contains("EN-gb"));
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

fn state(core: &mut Core) -> String {
    match core.answer(Request::CaseOverview, context()) {
        Ok(Answer::Overview(overview)) => overview.of.state,
        other => panic!("{other:?}"),
    }
}

fn propose(core: &mut Core, commands: serde_json::Value) -> Result<Answer, Refusal> {
    let state = state(core);
    let commands = commands
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|command| af_agent::ProposedCommand(command.as_object().cloned().unwrap_or_default()))
        .collect();
    core.answer(
        Request::Propose(af_agent::ProposeRequest {
            commands,
            answers: None,
            state,
            preview: Some(true),
            reviewer: None,
            after: None,
            new_pattern: None,
            why: None,
        }),
        context(),
    )
}

/// LG7 for an agent: `setText` says the language it writes; English and
/// the second language are accepted, any other refused with AF-EDIT-127
/// naming the two; `case_overview` names them.
#[test]
fn lg7_an_agent_writes_in_one_of_the_two_languages() {
    let mut core = opened(ENGLISH_CASE.as_bytes(), JA);
    match core.answer(Request::CaseOverview, context()) {
        Ok(Answer::Overview(overview)) => {
            assert_eq!(overview.edit_languages, ["en", "ja"]);
        }
        other => panic!("{other:?}"),
    }
    let set = |language: &str| {
        serde_json::json!([{
            "command": "setText", "element": "G1", "field": "Statement",
            "text": "安全である", "language": language
        }])
    };
    assert!(matches!(
        propose(&mut core, set("ja")),
        Ok(Answer::Proposed(_))
    ));
    assert!(matches!(
        propose(&mut core, set("ja-JP")),
        Ok(Answer::Proposed(_))
    ));
    match propose(&mut core, set("de")) {
        Err(refusal) => {
            assert_eq!(refusal.code, "AF-REVIEW-028");
            assert_eq!(refusal.arguments, ["1", "AF-EDIT-127", "de", "en", "ja"]);
        }
        other => panic!("not refused: {other:?}"),
    }
    // A node the proposal adds is checked by the name it is given.
    let added = |language: &str| {
        serde_json::json!([
            { "command": "add", "parent": "G1", "kind": "Goal", "package": null, "as": "g" },
            { "command": "setText", "element": "$g", "field": "Name", "text": "下位",
              "language": language }
        ])
    };
    assert!(matches!(
        propose(&mut core, added("ja")),
        Ok(Answer::Proposed(_))
    ));
    match propose(&mut core, added("de")) {
        Err(refusal) => assert_eq!(refusal.arguments, ["2", "AF-EDIT-127", "de", "en", "ja"]),
        other => panic!("not refused: {other:?}"),
    }
    // Without a language, the command is not read: language is required.
    let without = serde_json::json!([{
        "command": "setText", "element": "G1", "field": "Statement", "text": "安全である"
    }]);
    match propose(&mut core, without) {
        Err(refusal) => assert_eq!(refusal.code, "AF-MCP-011", "{refusal:?}"),
        other => panic!("not refused: {other:?}"),
    }
    // In the English interface, an English case has no second language.
    core.set_language("en");
    match propose(&mut core, set("ja")) {
        Err(refusal) => assert_eq!(refusal.arguments, ["1", "AF-EDIT-127", "ja", "en"]),
        other => panic!("not refused: {other:?}"),
    }
}

/// A case written with no language at all, as most files are (#1195): a
/// German Goal, and one name already tagged English.
const UNTAGGED_CASE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Fall"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1">
      <name content="Bremsen"/>
      <description xmi:id="d1"><content><value content="Das Bremsen ist sicher"/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name lang="en" content="Tested"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2" target="G1"><name content=""/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;

/// #1195, "tag later": the texts with no language are counted, and tagged
/// with the one the person chooses, one undo step; a tagged text is left
/// as it is (LG1), and the language chosen is then the case's second (LG4).
#[test]
fn issue_1195_the_texts_with_no_language_are_tagged_with_the_one_chosen() {
    let mut core = opened(UNTAGGED_CASE.as_bytes(), "en");
    let counted = core.untagged_texts(None).expect("open");
    // Fall, P, Bremsen and the statement; not Tested, nor I1's empty name.
    assert_eq!((counted.texts, counted.tagged, counted.left), (4, 0, 0));
    assert_eq!(counted.held, ["en"]);
    assert_eq!(counted.refusal, None);
    let asked = core.untagged_texts(Some("de")).expect("open");
    assert_eq!((asked.texts, asked.tagged, asked.left), (4, 4, 0));
    assert_eq!(asked.refusal, None);
    assert_eq!(
        core.untagged_texts(Some("de_DE"))
            .and_then(|asked| asked.refusal)
            .as_deref(),
        Some("AF-EDIT-128")
    );
    assert_eq!(core.edit_languages().and_then(|two| two.second), None);
    let revision = counted.revision;
    refused(core.tag_untagged("de", revision + 1), "AF-EDIT-009");
    refused(core.tag_untagged("de_DE", revision), "AF-EDIT-128");
    applied(core.tag_untagged("de", revision));
    assert_eq!(core.untagged_texts(None).map(|left| left.texts), Some(0));
    assert_eq!(
        core.edit_languages().and_then(|two| two.second).as_deref(),
        Some("de")
    );
    let xmi = written(&mut core);
    assert!(xmi.contains(r#"lang="de" content="Bremsen""#), "{xmi}");
    assert!(
        xmi.contains(r#"lang="de" content="Das Bremsen ist sicher""#),
        "{xmi}"
    );
    assert!(xmi.contains(r#"lang="en" content="Tested""#), "{xmi}");
    // Nothing left to tag: unchanged.
    let now = core.untagged_texts(None).expect("open").revision;
    assert!(matches!(
        core.tag_untagged("de", now),
        EditResult::Unchanged
    ));
    // One undo step takes every tag back.
    applied(core.undo());
    assert_eq!(core.untagged_texts(None).map(|left| left.texts), Some(4));
}

/// #1195 for an agent: `propose` takes `tagUntagged`, which the person
/// accepts or rejects; a language that is no tag is refused, AF-EDIT-128.
#[test]
fn issue_1195_an_agent_proposes_the_language_of_the_untagged_texts() {
    let mut core = opened(UNTAGGED_CASE.as_bytes(), "en");
    let tag =
        |language: &str| serde_json::json!([{ "command": "tagUntagged", "language": language }]);
    assert!(matches!(
        propose(&mut core, tag("de")),
        Ok(Answer::Proposed(_))
    ));
    match propose(&mut core, tag("de_DE")) {
        Err(refusal) => {
            assert_eq!(refusal.code, "AF-REVIEW-028");
            assert_eq!(refusal.arguments, ["1", "AF-EDIT-128"]);
        }
        other => panic!("not refused: {other:?}"),
    }
}

/// #1219: in a case that holds a second language, an agent's proposal of a
/// third is refused, as the dialog does not offer one (AF-EDIT-129).
#[test]
fn issue_1195_a_third_language_is_refused() {
    let german = UNTAGGED_CASE.replace(
        r#"<name lang="en" content="Tested"/>"#,
        r#"<name lang="de" content="Geprüft"/>"#,
    );
    assert_ne!(german, UNTAGGED_CASE, "setup");
    let mut core = opened(german.as_bytes(), "en");
    let counted = core.untagged_texts(Some("fr")).expect("open");
    assert_eq!(counted.refusal.as_deref(), Some("AF-EDIT-129"));
    refused(core.tag_untagged("fr", counted.revision), "AF-EDIT-129");
    let tag =
        |language: &str| serde_json::json!([{ "command": "tagUntagged", "language": language }]);
    match propose(&mut core, tag("fr")) {
        Err(refusal) => {
            assert_eq!(refusal.code, "AF-REVIEW-028");
            assert_eq!(refusal.arguments, ["1", "AF-EDIT-129"]);
        }
        other => panic!("not refused: {other:?}"),
    }
    assert!(matches!(
        propose(&mut core, tag("de")),
        Ok(Answer::Proposed(_))
    ));
}

/// #1195: a GSN Metamodel file, open read-only, is not tagged (AF-EDIT-126).
#[test]
fn issue_1195_a_file_open_read_only_is_not_tagged() {
    let mut core = sample("gsn-metamodel.xmi", "en");
    let counted = core.untagged_texts(Some("en")).expect("open");
    assert_eq!(counted.refusal.as_deref(), Some("AF-EDIT-126"));
    refused(core.tag_untagged("en", counted.revision), "AF-EDIT-126");
}
