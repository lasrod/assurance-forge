//! A case in English and one more language (`docs/roadmap/languages.md`,
//! LG1 to LG8; #837): through the core, as the page and an agent edit. An
//! edit never replaces or mislabels another language's text, for every kind
//! of text: a statement, a name, a pattern's topic (W77), a participant text
//! (W78) and a glossary definition (W41). The two languages written are
//! read from the file (LG4); a write in any other is refused (AF-EDIT-127).

use af_agent::{Answer, Refusal, Request};
use af_api::contract::{
    EditResult, LangText, LangValue, OpenResult, PatternBall, PatternFormResult, PatternTopic,
    PatternUseAsk, PatternValue, TermField, TextField, WriteResult,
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
        // #1307: with no value tagged English, the first with none is read as English.
        english: if values
            .iter()
            .any(|(lang, _)| lang.is_some_and(|lang| lang.split('-').next() == Some("en")))
        {
            None
        } else {
            values
                .iter()
                .position(|(lang, _)| lang.is_none_or(str::is_empty))
                .map(|at| at as u32)
        },
    }
}

/// #837, as the maintainer's scenario says it: the Japanese interface, a
/// case held in English. A Japanese edit keeps the English and adds
/// Japanese tagged `ja`; a name typed in Japanese takes `ja`, and Undo
/// brings the English name back.
#[test]
fn issue_837_japanese_interface_english_text_keeps_the_english() {
    let mut core = opened(ENGLISH_CASE.as_bytes(), JA);
    // As the switch's Japanese reads it (#1690).
    core.read_in(JA);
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
    core.read_in(JA);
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
    core.read_in(JA);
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
    // `lang=""` names no language either: none, read as English (#1307),
    // not "", which is a term's text.
    let empty = opened(
        ENGLISH_CASE
            .replace(
                r#"<name lang="en" content="Safe"/>"#,
                r#"<name lang="" content="Safe"/>"#,
            )
            .as_bytes(),
        "en",
    );
    assert_eq!(row(&empty, "G1").0, None);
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
    // is in no language: a term's value is a `String` (SACM 2.3 §10.9). It
    // says "", not none, which a text with no language is, marked English
    // (#1307).
    let terms = sample("terms.sacm.xmi", "en");
    assert_eq!(row(&terms, "G3"), (None, Some(String::new())));
}

/// #1190: the other views that show a case's text give its language too,
/// for the page's `lang` (WCAG 3.1.2): the Claims and evidence tab, the
/// away dialog, the contract table, a term context's term, Use pattern…'s
/// form, and the words a proposal writes.
#[test]
fn issue_1190_every_view_gives_the_language_of_each_text_it_shows() {
    let some = |tag: &str| Some(tag.to_owned());
    let core = sample("languages.sacm.xmi", "en");
    let cse = core.cse().expect("cse");
    let (claim, piece) = cse
        .rows
        .iter()
        .find_map(|row| {
            row.evidence
                .iter()
                .find(|piece| piece.evidence.id == "Sn1")
                .map(|piece| (row, piece))
        })
        .expect("Sn1's claim");
    assert_eq!(
        (
            piece.evidence.name_language.clone(),
            piece.evidence.statement_language.clone()
        ),
        (some("de"), some("de"))
    );
    // G3: an English name, its statement held in German alone (LG5).
    assert_eq!(
        (
            claim.node.name_language.clone(),
            claim.node.statement_language.clone()
        ),
        (some("en"), some("de"))
    );

    // The contract table and the away dialog: statements in English and
    // Japanese, names with no `lang`.
    let mut core = sample("contract-table.sacm.xmi", JA);
    let table = core.contract_table("contract_vehicle").expect("a table");
    let required = &table.matched[0].required;
    assert_eq!(
        (
            required.name_language.clone(),
            required.statement_language.clone()
        ),
        (None, some("ja"))
    );
    core.set_language("en");
    let table = core.contract_table("contract_vehicle").expect("a table");
    assert_eq!(table.matched[0].required.statement_language, some("en"));
    let choices = core.away_choices("v_G1").expect("away choices");
    let candidate = choices
        .modules
        .iter()
        .flat_map(|module| &module.elements)
        .find(|element| element.id == "s_G1")
        .expect("s_G1");
    assert_eq!(
        (
            candidate.name_language.clone(),
            candidate.statement_language.clone()
        ),
        (None, some("en"))
    );

    // A term context's term: its name's `lang`; none for a term shown by
    // its value, which is in no language (LG7).
    let named = std::fs::read_to_string(format!(
        "{}/../../testdata/sacm/terms.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("setup");
    let tagged = opened(
        named
            .replace(
                r#"<name content="Hazard" />"#,
                r#"<name content="Gefährdung" lang="de" />"#,
            )
            .as_bytes(),
        "en",
    );
    let term = tagged
        .element("C1")
        .and_then(|c1| c1.term)
        .expect("C1's term");
    assert_eq!(
        (term.name.as_str(), term.name_language),
        ("Gefährdung", some("de"))
    );
    let untagged = opened(named.as_bytes(), "en");
    let term = untagged
        .element("C1")
        .and_then(|c1| c1.term)
        .expect("C1's term");
    assert_eq!(term.name_language, None);
    let by_value = opened(
        named
            .replace(
                r#"<name content="Hazard" />"#,
                r#"<name lang="en" content="" />"#,
            )
            .as_bytes(),
        "en",
    );
    let term = by_value
        .element("C1")
        .and_then(|c1| c1.term)
        .expect("C1's term");
    // Labelled by its text, in no language (LG7, #1307).
    assert_eq!(
        (term.name.as_str(), term.name_language.as_deref()),
        ("hazard", Some(""))
    );

    // Use pattern…: each text in the language it is read in (LG5).
    let pattern = std::fs::read_to_string(format!(
        "{}/../../testdata/sacm/pattern-choice.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("setup");
    let mut core = opened(ENGLISH_CASE.as_bytes(), JA);
    core.read_in(JA);
    let PatternFormResult::Form { form } = core.pattern_form(&pattern) else {
        panic!("not a form")
    };
    assert_eq!(form.name_language, None);
    assert_eq!(form.intent_language, some("ja"));
    assert_eq!(form.applicability_language, some("ja"));
    assert_eq!(form.consequences_language, some("ja"));
    assert_eq!(form.top_statement_language, some("ja"));
    let choice = &form.choices[0];
    // "1 of 3" is held in English alone.
    assert_eq!(choice.label_language, some("en"));
    assert!(
        choice
            .alternatives
            .iter()
            .all(|each| each.statement_language == some("ja")),
        "{:?}",
        choice.alternatives
    );
    let hazards = std::fs::read_to_string(format!(
        "{}/../../testdata/sacm/pattern-hazards.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("setup");
    let PatternFormResult::Form { form } = core.pattern_form(&hazards) else {
        panic!("not a form")
    };
    assert!(!form.balls.is_empty(), "setup: balls");
    assert!(
        form.balls
            .iter()
            .filter(|ball| ball.statement.is_some())
            .all(|ball| ball.statement_language == some("en")),
        "{:?}",
        form.balls
    );
    // A solid ball's label, and a parameter's definition (its (?)).
    let g3 = form
        .balls
        .iter()
        .find(|ball| ball.identifier == "G3")
        .expect("G3's ball");
    assert_eq!(g3.label_language, some("en"));
    assert!(
        form.parameters
            .iter()
            .chain(form.balls.iter().flat_map(|ball| &ball.parameters))
            .all(|parameter| parameter.definition.is_some()
                && parameter.definition_language == some("en")),
        "{:?}",
        form.parameters
    );

    // A new pattern an agent proposes: its name and intent in their
    // languages, as the Review tab shows them.
    let mut core = opened(ENGLISH_CASE.as_bytes(), JA);
    core.read_in(JA);
    let state = state(&mut core);
    let filed = core.answer(
        Request::Propose(af_agent::ProposeRequest {
            commands: Vec::new(),
            answers: Vec::new(),
            state,
            preview: Some(false),
            reviewer: None,
            after: None,
            new_pattern: Some(pattern.clone()),
            why: None,
        }),
        context(),
    );
    assert!(matches!(filed, Ok(Answer::Proposed(_))), "{filed:?}");
    let proposed = core.review().expect("review").proposals[0]
        .pattern
        .clone()
        .expect("a new pattern");
    assert_eq!(
        (proposed.name_language, proposed.intent_language),
        (None, some("ja"))
    );

    // A proposal's words, each in the language its command writes.
    let mut core = opened(ENGLISH_CASE.as_bytes(), JA);
    let started = core.start_proposal(None, Some("Ana"), 1.0);
    assert!(matches!(started, EditResult::Shown { .. }), "{started:?}");
    applied(core.set_text_in("G1", TextField::Statement, "安全である", JA));
    applied(core.set_text_in("G1", TextField::Identifier, "G9", JA));
    applied(core.add_term(None, "Glossary", "hazard", "危害の源", JA, &[]));
    applied(core.add_module(None, "Braking"));
    let review = core.review().expect("review");
    let languages: Vec<_> = review.proposals[0]
        .changes
        .iter()
        .map(|change| (change.texts.clone(), change.text_languages.clone()))
        .collect();
    assert_eq!(
        languages,
        [
            (vec!["安全である".to_owned()], vec![some("ja")]),
            (vec!["G9".to_owned()], vec![None]),
            (
                vec![String::new(), "hazard".to_owned(), "危害の源".to_owned()],
                vec![some("en"), None, some("ja")]
            ),
            (vec!["Braking".to_owned()], vec![None]),
        ]
    );
    // What the file says once accepted: the term's definition in Japanese,
    // the module's name with no `lang`.
    let proposal = review.proposals[0].id.clone();
    applied(core.accept_proposal(&proposal, None, None, 2.0));
    let xmi = written(&mut core);
    assert!(
        xmi.contains(r#"<value lang="ja" content="危害の源""#),
        "{xmi}"
    );
    assert!(xmi.contains(r#"<name content="Braking""#), "{xmi}");
}

/// A name a proposal renames is quoted in the language the rename leaves it
/// in, as `af_terms::text::renamed` writes it (W16, LG6; #1190): a category
/// an earlier change adds, first named in English, renamed with no language
/// stays English; a module named with no `lang` keeps none.
#[test]
fn issue_1190_a_proposal_quotes_a_name_renamed_in_the_language_it_is_written() {
    let some = |tag: &str| Some(tag.to_owned());
    let mut core = opened(ENGLISH_CASE.as_bytes(), "en");
    let started = core.start_proposal(None, Some("Ana"), 1.0);
    assert!(matches!(started, EditResult::Shown { .. }), "{started:?}");
    let EditResult::Applied {
        element: Some(category),
        ..
    } = core.add_category(None, "Glossary", "Hazards", None)
    else {
        panic!("no category added");
    };
    applied(core.set_category_name(&category, "Hazard kinds"));
    let EditResult::Applied {
        element: Some(module),
        ..
    } = core.add_module(None, "Braking")
    else {
        panic!("no module added");
    };
    applied(core.rename_module(&module, "Brakes"));
    let review = core.review().expect("review");
    let languages: Vec<_> = review.proposals[0]
        .changes
        .iter()
        .map(|change| change.text_languages.clone())
        .collect();
    assert_eq!(
        languages,
        [vec![some("en")], vec![some("en")], vec![None], vec![None]]
    );
    let proposal = review.proposals[0].id.clone();
    applied(core.accept_proposal(&proposal, None, None, 2.0));
    let xmi = written(&mut core);
    assert!(
        xmi.contains(r#"<name lang="en" content="Hazard kinds""#),
        "{xmi}"
    );
    assert!(xmi.contains(r#"<name content="Brakes""#), "{xmi}");

    // A category the case holds with no name is first named in English; one
    // named with no `lang` keeps none.
    let path = format!(
        "{}/../../testdata/sacm/terms.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).expect("setup");
    let unnamed = r#"<name content="Risk" />"#;
    assert!(text.contains(unnamed), "setup");
    let mut core = opened(text.replacen(unnamed, "", 1).as_bytes(), "en");
    let started = core.start_proposal(None, Some("Ana"), 1.0);
    assert!(matches!(started, EditResult::Shown { .. }), "{started:?}");
    applied(core.set_category_name("cat_risk", "Risks"));
    applied(core.set_category_name("cat_scope", "Scopes"));
    let review = core.review().expect("review");
    let languages: Vec<_> = review.proposals[0]
        .changes
        .iter()
        .map(|change| change.text_languages.clone())
        .collect();
    assert_eq!(languages, [vec![some("en")], vec![None]]);
    let proposal = review.proposals[0].id.clone();
    applied(core.accept_proposal(&proposal, None, None, 2.0));
    let xmi = written(&mut core);
    assert!(xmi.contains(r#"<name lang="en" content="Risks""#), "{xmi}");
    assert!(xmi.contains(r#"<name content="Scopes""#), "{xmi}");
}

/// The languages of each change's texts in the proposal at `index`.
fn proposed_languages(core: &Core, index: usize) -> Vec<Vec<Option<String>>> {
    core.review().expect("review").proposals[index]
        .changes
        .iter()
        .map(|change| change.text_languages.clone())
        .collect()
}

/// A rename that names no language is quoted in the one the changes before
/// it leave the name in (LG6, #1190), whether or not the proposal is shown:
/// a module the proposal adds, named with no `lang`; a name an earlier change
/// re-tagged; and one the proposal it is built on re-tagged (AU4).
#[test]
fn issue_1190_a_rename_is_quoted_in_the_language_the_changes_before_it_leave() {
    let some = |tag: &str| Some(tag.to_owned());
    let path = format!(
        "{}/../../testdata/sacm/terms.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).expect("setup");
    let mut core = opened(&bytes, JA);
    let started = core.start_proposal(None, Some("Ana"), 1.0);
    assert!(matches!(started, EditResult::Shown { .. }), "{started:?}");
    let EditResult::Applied {
        element: Some(module),
        ..
    } = core.add_module(None, "Braking")
    else {
        panic!("no module added");
    };
    applied(core.rename_module(&module, "Brakes"));
    applied(core.set_category_name_in("cat_scope", "範囲", Some(JA)));
    applied(core.set_category_name("cat_scope", "適用範囲"));
    let expected = [vec![None], vec![None], vec![some("ja")], vec![some("ja")]];
    assert_eq!(proposed_languages(&core, 0), expected, "shown");
    let closed = core.close_proposal(2.0);
    assert!(matches!(closed, EditResult::Shown { .. }), "{closed:?}");
    assert_eq!(proposed_languages(&core, 0), expected, "not shown");

    // Built on that one: the category is as it leaves it.
    let state = state(&mut core);
    let after = core.review().expect("review").proposals[0].id.clone();
    let filed = core.answer(
        Request::Propose(af_agent::ProposeRequest {
            commands: vec![af_agent::ProposedCommand(
                serde_json::json!({
                    "command": "setCategoryName",
                    "element": "cat_scope",
                    "name": "範囲の種類"
                })
                .as_object()
                .cloned()
                .unwrap_or_default(),
            )],
            answers: Vec::new(),
            state,
            preview: Some(false),
            reviewer: None,
            after: Some(after),
            new_pattern: None,
            why: None,
        }),
        context(),
    );
    assert!(matches!(filed, Ok(Answer::Proposed(_))), "{filed:?}");
    assert_eq!(proposed_languages(&core, 1), [vec![some("ja")]]);
}

/// #1190 and #1195: a name renamed after the proposal tags the case's
/// untagged texts has the language it gives them, as the rename leaves it.
#[test]
fn issue_1190_a_rename_after_tagging_is_quoted_in_the_language_tagged() {
    let path = format!(
        "{}/../../testdata/sacm/terms.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).expect("setup");
    let mut core = opened(&bytes, JA);
    let started = core.start_proposal(None, Some("Ana"), 1.0);
    assert!(matches!(started, EditResult::Shown { .. }), "{started:?}");
    let added = |result: EditResult| match result {
        EditResult::Applied {
            element: Some(module),
            ..
        } => module,
        other => panic!("{other:?}"),
    };
    let before = added(core.add_module(None, "Braking"));
    let revision = core.revision();
    applied(core.tag_untagged("ja", revision));
    let after = added(core.add_module(None, "Steering"));
    applied(core.rename_module(&before, "制動"));
    applied(core.rename_module(&after, "操舵"));
    let last: Vec<_> = proposed_languages(&core, 0).split_off(3);
    assert_eq!(last, [vec![Some("ja".to_owned())], vec![None]]);
}

/// A module a proposal adds and renames is named with no `lang`, also while
/// the proposal is not shown and no document holds it (#1190).
#[test]
fn issue_1190_a_module_added_and_renamed_is_quoted_in_no_language() {
    let mut core = opened(ENGLISH_CASE.as_bytes(), "en");
    let started = core.start_proposal(None, Some("Ana"), 1.0);
    assert!(matches!(started, EditResult::Shown { .. }), "{started:?}");
    let EditResult::Applied {
        element: Some(module),
        ..
    } = core.add_module(None, "Braking")
    else {
        panic!("no module added");
    };
    applied(core.rename_module(&module, "Brakes"));
    assert_eq!(proposed_languages(&core, 0), [[None], [None]]);
    let closed = core.close_proposal(2.0);
    assert!(matches!(closed, EditResult::Shown { .. }), "{closed:?}");
    assert_eq!(proposed_languages(&core, 0), [[None], [None]], "not shown");
}

/// A text written in English into a value tagged `en-GB` keeps that tag
/// (LG1, LG6), and is quoted in it (#1190).
#[test]
fn issue_1190_a_text_is_quoted_in_the_tag_its_value_keeps() {
    // G1's texts alone: the case's English is `en`.
    let british = ENGLISH_CASE
        .replace(
            r#"lang="en" content="Safe""#,
            r#"lang="en-GB" content="Safe""#,
        )
        .replace(
            r#"lang="en" content="The system"#,
            r#"lang="en-GB" content="The system"#,
        );
    assert_eq!(british.matches("en-GB").count(), 2, "setup");
    let mut core = opened(british.as_bytes(), "en");
    let started = core.start_proposal(None, Some("Ana"), 1.0);
    assert!(matches!(started, EditResult::Shown { .. }), "{started:?}");
    applied(core.set_text_in("G1", TextField::Name, "Safer", "en"));
    applied(core.set_text_in("G1", TextField::Statement, "The system is safer", "en"));
    let tag = Some("en-GB".to_owned());
    assert_eq!(proposed_languages(&core, 0), [vec![tag.clone()], vec![tag]]);
    let proposal = core.review().expect("review").proposals[0].id.clone();
    applied(core.accept_proposal(&proposal, None, None, 2.0));
    assert_eq!(written(&mut core).matches("en-GB").count(), 2, "kept");
}

/// A parameter a proposal declares: its token is a term's text, in no
/// language (LG7), its definition in English as it is written (#1190).
#[test]
fn issue_1190_a_declared_parameters_token_is_quoted_in_no_language() {
    let path = format!(
        "{}/../../testdata/sacm/pattern-file.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut core = opened(&std::fs::read(&path).expect("setup"), "en");
    let started = core.start_proposal(None, Some("Ana"), 1.0);
    assert!(matches!(started, EditResult::Shown { .. }), "{started:?}");
    applied(core.declare_parameter("{vehicle}", "The vehicle.", "Glossary"));
    assert_eq!(
        proposed_languages(&core, 0),
        [vec![None, Some("en".to_owned())]]
    );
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
    proposed(core, commands, true)
}

/// Previews `commands`, or files them.
fn proposed(
    core: &mut Core,
    commands: serde_json::Value,
    preview: bool,
) -> Result<Answer, Refusal> {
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

/// A problem's argument that quotes a case's text carries its language, for
/// the sentence that quotes it (WCAG 3.1.2, #1190): an acronym in the
/// Japanese value of a statement in Japanese, a term's text in none (LG7);
/// an argument that is no case text, such as the texts an away element
/// differs in, none at all.
#[test]
fn issue_1190_a_problem_gives_the_language_of_the_text_it_quotes() {
    let mut core = sample("problems-registers.sacm.xmi", "en");
    let problems = core.problems().expect("problems").problems;
    let quoted = |code: &str, text: &str| {
        problems
            .iter()
            .filter(|problem| problem.code == code)
            .flat_map(|problem| &problem.arguments)
            .find(|argument| {
                matches!(&argument.value, af_api::contract::ArgumentValue::Text(value) if value == text)
            })
            .map(|argument| argument.language.clone())
            .unwrap_or_else(|| panic!("no {code} quoting {text}"))
    };
    assert_eq!(quoted("AF-GLOS-003", "SOTIF"), Some(Some("ja".to_owned())));
    assert_eq!(quoted("AF-GLOS-003", "ECU"), Some(Some("en".to_owned())));
    // A term's text is in no language (LG7): ""; a name with none is read
    // as English (#1307): none, which the frontend marks English.
    assert_eq!(quoted("AF-GLOS-001", "ODD"), Some(Some(String::new())));
    assert_eq!(quoted("AF-REG-003", "Old report"), Some(None));
    // The texts an away element differs in (AF-GSN-015) are no case text.
    let mut core = sample("modular-checks.sacm.xmi", "en");
    let problems = core.problems().expect("problems").problems;
    let differs: Vec<_> = problems
        .iter()
        .filter(|problem| problem.code == "AF-GSN-015")
        .flat_map(|problem| &problem.arguments)
        .collect();
    assert!(!differs.is_empty());
    assert!(differs.iter().all(|argument| argument.language.is_none()));
}

/// The renumber repair names each node it gives a new identifier by its
/// name, with the name's language (#1190).
#[test]
fn issue_1190_the_renumber_repair_gives_each_name_its_language() {
    let tagged = |id: &str, name: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:Claim" xmi:id="{id}">{name}<taggedValue xmi:id="t{id}"><key><value content="assuranceForge.gsn.identifier"/></key><content><value content="G1"/></content></taggedValue></argumentElement>"#
        )
    };
    let xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>{}{}{}</argumentPackage>
</sacm:AssuranceCasePackage>"#,
        tagged("a", r#"<name lang="en" content="Safe"/>"#),
        tagged("b", r#"<name lang="de" content="Sicher"/>"#),
        tagged("c", r#"<name content="Untagged"/>"#),
    );
    let mut core = opened(xml.as_bytes(), "en");
    let problems = core.problems().expect("problems").problems;
    let given: Vec<_> = problems
        .iter()
        .filter(|problem| problem.code == "AF-GSN-009")
        .flat_map(|problem| &problem.repairs)
        .flat_map(|repair| match repair {
            af_api::contract::ProblemRepair::Renumber { given, .. } => given.clone(),
            _ => Vec::new(),
        })
        .map(|node| (node.name, node.name_language))
        .collect();
    assert_eq!(
        given,
        [
            (Some("Sicher".to_owned()), Some("de".to_owned())),
            (Some("Untagged".to_owned()), None)
        ]
    );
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

/// #1307: an English text proposed over a statement read as English, held
/// with `lang=""`, is quoted in English, as it is written.
#[test]
fn issue_1307_a_proposal_over_an_empty_tag_is_quoted_in_english() {
    let held = UNTAGGED_CASE.replace(
        r#"<value content="Das Bremsen ist sicher"/>"#,
        r#"<value lang="" content="Braking is safe"/>"#,
    );
    assert_ne!(held, UNTAGGED_CASE, "setup");
    let mut core = opened(held.as_bytes(), "en");
    let started = core.start_proposal(None, Some("Ana"), 1.0);
    assert!(matches!(started, EditResult::Shown { .. }), "{started:?}");
    applied(core.set_text("G1", TextField::Statement, "Braking is acceptably safe"));
    assert_eq!(proposed_languages(&core, 0), [vec![Some("en".to_owned())]]);
    let proposal = core.review().expect("review").proposals[0].id.clone();
    applied(core.accept_proposal(&proposal, None, None, 2.0));
    let xmi = written(&mut core);
    assert!(
        xmi.contains(r#"<value lang="en" content="Braking is acceptably safe""#),
        "{xmi}"
    );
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

/// #1219: a file that holds German and French beside English already: only
/// the one that is its second language in the interface shown (LG4), which
/// the dialog offers, is taken; the other's texts are read only.
#[test]
fn issue_1195_of_two_other_languages_held_only_the_second_is_taken() {
    let held = UNTAGGED_CASE.replace(
        r#"<name lang="en" content="Tested"/>"#,
        r#"<name lang="de" content="Geprüft"/><description xmi:id="dx"><content><value lang="de" content="Sicher"/><value lang="fr" content="Sûr"/></content></description>"#,
    );
    assert_ne!(held, UNTAGGED_CASE, "setup");
    for (interface, second, third) in [("en", "de", "fr"), ("fr", "fr", "de")] {
        let mut core = opened(held.as_bytes(), interface);
        let two = core.edit_languages().expect("open");
        assert_eq!(two.second.as_deref(), Some(second), "setup");
        let counted = core.untagged_texts(Some(third)).expect("open");
        assert_eq!(counted.refusal.as_deref(), Some("AF-EDIT-129"));
        refused(core.tag_untagged(third, counted.revision), "AF-EDIT-129");
        let tag = |language: &str| serde_json::json!([{ "command": "tagUntagged", "language": language }]);
        match propose(&mut core, tag(third)) {
            Err(refusal) => assert_eq!(refusal.arguments, ["1", "AF-EDIT-129"]),
            other => panic!("not refused: {other:?}"),
        }
        let taken = core.untagged_texts(Some(second)).expect("open");
        assert_eq!(taken.refusal, None);
        assert!(matches!(
            propose(&mut core, tag(second)),
            Ok(Answer::Proposed(_))
        ));
    }
}

/// #1219: a proposal that gives an untagged case its second language may
/// write in it from there on.
#[test]
fn issue_1195_a_proposal_tags_the_texts_and_then_writes_in_that_language() {
    let mut core = opened(UNTAGGED_CASE.as_bytes(), "en");
    let write = |language: &str| {
        serde_json::json!([
            { "command": "tagUntagged", "language": "de" },
            { "command": "setText", "element": "G2", "field": "Name", "text": "Geprüft", "language": language },
        ])
    };
    let answer = propose(&mut core, write("de"));
    assert!(matches!(answer, Ok(Answer::Proposed(_))), "{answer:?}");
    match propose(&mut core, write("fr")) {
        Err(refusal) => assert_eq!(refusal.arguments, ["2", "AF-EDIT-127", "fr", "en", "de"]),
        other => panic!("not refused: {other:?}"),
    }
}

/// #1438: a language held in an evidence's location alone is held, so
/// another is the case's third.
#[test]
fn issue_1438_a_language_held_in_a_location_alone_is_the_second() {
    let file = std::fs::read_to_string(format!(
        "{}/../../testdata/sacm/evidence.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("setup");
    assert_eq!(file.matches(r#"lang="ja""#).count(), 1, "setup");
    let file = file.replace(r#"lang="ja""#, r#"lang="de""#);
    let mut core = opened(file.as_bytes(), "en");
    assert_eq!(
        core.edit_languages().and_then(|two| two.second).as_deref(),
        Some("de")
    );
    let asked = core.untagged_texts(Some("fr")).expect("open");
    assert_eq!(asked.held, ["en", "de"]);
    assert_eq!(asked.refusal.as_deref(), Some("AF-EDIT-129"));
    refused(core.tag_untagged("fr", asked.revision), "AF-EDIT-129");
}

/// #1195: a GSN Metamodel file, open read-only, is not tagged (AF-EDIT-126).
#[test]
fn issue_1195_a_file_open_read_only_is_not_tagged() {
    let mut core = sample("gsn-metamodel.xmi", "en");
    let counted = core.untagged_texts(Some("en")).expect("open");
    assert_eq!(counted.refusal.as_deref(), Some("AF-EDIT-126"));
    refused(core.tag_untagged("en", counted.revision), "AF-EDIT-126");
}

/// The case [`UNTAGGED_CASE`] with `pattern-use.sacm.xmi` used on its G2,
/// for one command: the pattern's copy below the case's package (TP14), its
/// instances in the case's argument. With `bilingual` the pattern is as the
/// file has it, every text in English and Japanese; without, its argument is
/// in English alone, and only what stays in the copy (the intent, the
/// parameters' definitions) is in Japanese too.
fn with_a_pattern_used(bilingual: bool) -> Core {
    let mut core = opened(UNTAGGED_CASE.as_bytes(), "en");
    let path = format!(
        "{}/../../testdata/sacm/pattern-use.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text =
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let (texts, argument) = text.split_once("<argumentPackage").expect("setup");
    let pattern = if bilingual {
        text.clone()
    } else {
        // Each Japanese value taken out, with what closes it.
        let mut parts = argument.split(r#"<value lang="ja""#);
        let first = parts.next().unwrap_or_default().to_owned();
        let english = parts.fold(first, |kept, part| {
            kept + part.split_once("/>").expect("setup").1
        });
        assert!(texts.contains(r#"lang="ja""#), "setup");
        format!("{texts}<argumentPackage{english}")
    };
    let value = |token: &str, value: &str| PatternValue {
        token: token.to_owned(),
        value: value.to_owned(),
    };
    let ask = PatternUseAsk {
        goal: Some("G2".to_owned()),
        values: vec![value("{list}", "die Befehlsliste")],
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
    let revision = core.revision();
    applied(core.use_pattern(&pattern, &ask, revision));
    core
}

/// #1222: the texts inside a pattern's copy do not set the case's second
/// language. A German case with no tags, after a pattern whose copy holds
/// Japanese is used, still has none, so its texts can be tagged German, by
/// the person and by an agent; the languages it can be read in still list
/// Japanese, which the copy's diagram is shown in.
#[test]
fn issue_1222_a_patterns_copy_does_not_set_the_second_language() {
    let mut core = with_a_pattern_used(false);
    let two = core.edit_languages().expect("open");
    assert_eq!((two.second, two.others), (None, vec![]));
    assert_eq!(core.case_languages(), ["en", "ja"]);
    match core.answer(Request::CaseOverview, context()) {
        Ok(Answer::Overview(overview)) => {
            assert_eq!(overview.edit_languages, ["en"]);
            assert_eq!(overview.languages, ["en", "ja"]);
        }
        other => panic!("{other:?}"),
    }
    let counted = core.untagged_texts(Some("de")).expect("open");
    assert_eq!(counted.refusal, None);
    assert_eq!(counted.held, ["en"]);
    // Nothing of the case's is written in the copy's language (AF-EDIT-127).
    refused(
        core.set_text_in("G1", TextField::Statement, "安全", "ja"),
        "AF-EDIT-127",
    );
    let tag = serde_json::json!([{ "command": "tagUntagged", "language": "de" }]);
    let answer = propose(&mut core, tag);
    assert!(matches!(answer, Ok(Answer::Proposed(_))), "{answer:?}");
    applied(core.tag_untagged("de", counted.revision));
    assert_eq!(
        core.edit_languages().and_then(|two| two.second).as_deref(),
        Some("de")
    );
}

/// #1222: the nodes a use builds are the case's own, so they are built in
/// the case's own two languages (W81): a German case with no tags, in the
/// English interface, gets the English of a pattern in English and
/// Japanese, has no second language still, and can be tagged German, which
/// is then its second.
#[test]
fn the_texts_a_use_builds_are_in_the_cases_own_languages() {
    let mut core = with_a_pattern_used(true);
    let two = core.edit_languages().expect("open");
    assert_eq!((two.second, two.others), (None, vec![]));
    // The copy keeps the pattern's Japanese.
    assert_eq!(core.case_languages(), ["en", "ja"]);
    let counted = core.untagged_texts(Some("de")).expect("open");
    assert_eq!(counted.refusal, None);
    applied(core.tag_untagged("de", counted.revision));
    let two = core.edit_languages().expect("open");
    assert_eq!((two.second.as_deref(), two.others), (Some("de"), vec![]));
}

/// #1222: an agent's `usePattern` builds in the case's two languages as the
/// page's use does, read with the interface's language, whatever language
/// it asks the pattern's texts to be read in.
#[test]
fn issue_1222_an_agents_use_builds_in_the_cases_own_languages() {
    let pattern = std::fs::read_to_string(format!(
        "{}/../../testdata/sacm/pattern-use.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("setup");
    let second = |interface: &str, asked: &str| {
        let mut core = opened(ENGLISH_CASE.as_bytes(), interface);
        let use_it = serde_json::json!([{
            "command": "usePattern",
            "pattern": pattern,
            "goal": "G1",
            "package": null,
            "values": [{ "token": "{list}", "value": "the table" }],
            "balls": [
                { "ball": "optional", "element": "A1", "included": true },
                { "ball": "many", "element": "G2",
                  "instances": [[{ "token": "{command}", "value": "open_case" }]] }
            ],
            "takeStatement": false,
            "language": asked,
        }]);
        let state = state(&mut core);
        let commands = use_it
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|command| command.as_object().cloned())
            .map(af_agent::ProposedCommand)
            .collect();
        let answer = core.answer(
            Request::Propose(af_agent::ProposeRequest {
                commands,
                answers: Vec::new(),
                state,
                preview: Some(false),
                reviewer: None,
                after: None,
                new_pattern: None,
                why: None,
            }),
            context(),
        );
        let Ok(Answer::Proposed(filed)) = answer else {
            panic!("{answer:?}");
        };
        let id = filed.proposal.expect("filed");
        applied(core.accept_proposal(&id, None, None, 1_764_000_000_001.0));
        // The texts the case holds, as the English interface reads them.
        let xmi = written(&mut core);
        let again = opened(xmi.as_bytes(), "en");
        again.edit_languages().and_then(|two| two.second)
    };
    assert_eq!(second("en", "ja"), None);
    assert_eq!(second("en", "en"), None);
    assert_eq!(second("ja", "en").as_deref(), Some("ja"));
}

/// #1307: a term context labelled by its term's text, when the term has no
/// name, is in no language (L8, LG7): "", which the frontend marks
/// `lang=""`; labelled by the term's name with no language, none, which it
/// marks English.
#[test]
fn issue_1307_a_term_context_labelled_by_its_terms_text_is_in_no_language() {
    let row = |core: &Core, id: &str| {
        core.outline()
            .expect("outline")
            .rows
            .into_iter()
            .find(|row| row.id == id && !row.reference)
            .expect("row")
            .name_language
    };
    let named = sample("terms.sacm.xmi", "en");
    assert_eq!(row(&named, "C1"), None);
    let path = format!(
        "{}/../../testdata/sacm/terms.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {error}"));
    let nameless = text.replacen(r#"<name content="Hazard" />"#, "", 1);
    assert_ne!(nameless, text, "setup: the term's name");
    let unnamed = opened(nameless.as_bytes(), "en");
    assert_eq!(row(&unnamed, "C1").as_deref(), Some(""));
    // Element Properties' term row too: the term named, its name's language
    // (none, read as English); unnamed, its text, in no language.
    let term_language = |core: &Core| {
        core.element("C1")
            .and_then(|c1| c1.term)
            .expect("C1's term")
            .name_language
    };
    assert_eq!(term_language(&named), None);
    assert_eq!(term_language(&unnamed).as_deref(), Some(""));
}

/// #1307: a file with texts with no language lists AF-LANG-001, whose one
/// repair is the dialog that tags them; nothing is changed by listing it,
/// and a file open read only is offered no repair.
#[test]
fn issue_1307_texts_with_no_language_offer_the_dialog_that_tags_them() {
    let mut core = sample("untagged.sacm.xmi", "en");
    let before = written(&mut core);
    let problems = core.problems().expect("problems");
    let said: Vec<_> = problems
        .problems
        .iter()
        .filter(|problem| problem.code == "AF-LANG-001")
        .collect();
    assert_eq!(said.len(), 1);
    assert_eq!(said[0].severity, af_api::contract::ProblemSeverity::Info);
    assert_eq!(said[0].source, af_api::contract::ProblemSource::Read);
    assert_eq!(
        said[0].repairs,
        [af_api::contract::ProblemRepair::TagUntagged {}]
    );
    // Listing it writes nothing: the file is as it was read.
    assert_eq!(written(&mut core), before);
    // Tagged German, as the sample's texts are, it goes.
    let revision = problems.revision;
    applied(core.tag_untagged("de", revision));
    let after = core.problems().expect("problems");
    assert!(
        !after
            .problems
            .iter()
            .any(|problem| problem.code == "AF-LANG-001"),
        "{:?}",
        after.problems
    );
}

/// #1421: of two tags in one proposal, the second is the fault, whichever
/// of the two a later step writes in.
#[test]
fn a_second_language_tagged_after_another_is_the_step_refused() {
    let tag =
        |language: &str| serde_json::json!({ "command": "tagUntagged", "language": language });
    let write = |language: &str| {
        serde_json::json!({
            "command": "setText", "element": "G1", "field": "Statement",
            "text": "Le freinage est sur", "language": language,
        })
    };
    let refused = |commands: serde_json::Value| {
        let mut core = opened(UNTAGGED_CASE.as_bytes(), "en");
        propose(&mut core, commands).expect_err("a third language is refused")
    };
    for written in ["fr", "de"] {
        let refusal = refused(serde_json::json!([tag("fr"), tag("de"), write(written)]));
        assert_eq!(refusal.code, "AF-REVIEW-028", "{written}");
        assert_eq!(refusal.arguments, ["2", "AF-EDIT-129"], "{written}");
    }
    // Where nothing lacks a language, a tag gives the case none.
    let tagged = UNTAGGED_CASE
        .replace("<value content", r#"<value lang="en" content"#)
        .replace("<name content", r#"<name lang="en" content"#);
    let mut core = opened(tagged.as_bytes(), "en");
    propose(&mut core, serde_json::json!([tag("fr"), tag("de")])).expect_err("they change nothing");
    let refusal = propose(
        &mut core,
        serde_json::json!([tag("fr"), tag("de"), write("de")]),
    )
    .expect_err("the case has no second language still");
    assert_eq!(refusal.arguments, ["3", "AF-EDIT-127", "de", "en"]);
    // One tag, and a text in it, is a proposal.
    let mut core = opened(UNTAGGED_CASE.as_bytes(), "en");
    propose(&mut core, serde_json::json!([tag("fr"), write("fr")])).expect("it is taken");
}

/// A category added takes the language it is named in (W42, LG6; #1570):
/// English with none said, the case's second language as the case writes
/// its tag, and no other; a proposal quotes the name in that language.
#[test]
fn w42_a_category_is_named_in_the_language_asked() {
    let path = format!(
        "{}/../../testdata/sacm/terms.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).expect("setup");
    let mut core = opened(&bytes, "en");
    let before = written(&mut core);
    assert_eq!(
        core.add_category(Some("tp_core"), "Glossary", "Risque", Some("fr")),
        EditResult::Refused {
            code: "AF-EDIT-127".to_owned()
        }
    );
    assert_eq!(written(&mut core), before);
    applied(core.add_category(Some("tp_core"), "Glossary", "手法", Some("ja")));
    applied(core.add_category(Some("tp_core"), "Glossary", "Method", None));
    let xmi = written(&mut core);
    assert!(xmi.contains(r#"<name lang="ja" content="手法""#), "{xmi}");
    assert!(xmi.contains(r#"<name lang="en" content="Method""#), "{xmi}");

    let started = core.start_proposal(None, Some("Ana"), 1.0);
    assert!(matches!(started, EditResult::Shown { .. }), "{started:?}");
    applied(core.add_category(Some("tp_core"), "Glossary", "範囲外", Some("ja")));
    let review = core.review().expect("review");
    assert_eq!(
        review.proposals[0].changes[0].text_languages,
        [Some("ja".to_owned())]
    );
    let proposal = review.proposals[0].id.clone();
    applied(core.accept_proposal(&proposal, None, None, 2.0));
    let xmi = written(&mut core);
    assert!(xmi.contains(r#"<name lang="ja" content="範囲外""#), "{xmi}");
}

/// The core gives every text a proposal writes with its language, a new
/// Goal's statement in both of the case's two; Element Properties has both,
/// and what is drawn the one of the language read.
#[test]
fn issue_1776_a_proposal_gives_a_new_statement_in_every_language() {
    let mut core = opened(ENGLISH_CASE.as_bytes(), JA);
    let writes = |text: &str, language: &str| {
        serde_json::json!({ "command": "setText", "element": "$g", "field": "Statement",
            "text": text, "language": language })
    };
    let commands = serde_json::json!([
        { "command": "add", "parent": null, "kind": "Goal", "package": null, "as": "g" },
        writes("Braking is optional.", "en"),
        writes("制動は必須である。", "ja"),
    ]);
    let state = state(&mut core);
    let filed = core.answer(
        Request::Propose(af_agent::ProposeRequest {
            commands: commands
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|command| command.as_object().cloned())
                .map(af_agent::ProposedCommand)
                .collect(),
            answers: Vec::new(),
            state,
            preview: Some(false),
            reviewer: None,
            after: None,
            new_pattern: None,
            why: None,
        }),
        context(),
    );
    assert!(matches!(filed, Ok(Answer::Proposed(_))), "{filed:?}");
    let proposal = core.review().expect("review").proposals.remove(0);
    let written: Vec<_> = proposal.changes[1..]
        .iter()
        .map(|change| {
            (
                change.text_languages[0].as_deref(),
                change.texts[0].as_str(),
            )
        })
        .collect();
    let both = [
        (Some("en"), "Braking is optional."),
        (Some("ja"), "制動は必須である。"),
    ];
    assert_eq!(written, both);
    let made = &proposal.changes[0].created[0];
    for change in &proposal.changes[1..] {
        assert_eq!(change.command, "setText");
        assert_eq!(change.field, Some(af_api::contract::TextField::Statement));
        assert_eq!(&change.elements[0].id, made);
    }
    let shown = core.open_proposal(&proposal.id);
    assert!(matches!(shown, EditResult::Shown { .. }), "{shown:?}");
    let made = core
        .element(&proposal.changes[0].created[0])
        .expect("the goal");
    assert_eq!(made.statement_texts, texts(&both, Some(0)));
    assert_eq!(made.statement.as_deref(), Some(both[0].1));
    // In the other language, the text shown is that language's (#1779).
    core.read_in(JA);
    let made = core
        .element(&proposal.changes[0].created[0])
        .expect("the goal");
    assert_eq!(made.statement_texts, texts(&both, Some(1)));
    assert_eq!(made.statement.as_deref(), Some(both[1].1));
}

/// What the open case holds as the name of its one element of kind `kind`:
/// the tag, as it is written.
fn name_tag(core: &mut Core, kind: &str) -> String {
    let text = written(core);
    let at = text
        .find(kind)
        .unwrap_or_else(|| panic!("no {kind}: {text}"));
    let from = at + text[at..].find("<name").unwrap_or_default();
    text[from..=from + text[from..].find('>').unwrap_or_default()].to_owned()
}

/// #1772, decided by the maintainer on 26 December 2026: a name the
/// application gives by itself is in the interface's language, whose words
/// it is, and is tagged so.
#[test]
fn issue_1772_a_package_named_by_the_interface_is_in_its_language() {
    let mut core = opened(ENGLISH_CASE.as_bytes(), JA);
    applied(core.add_term(None, "用語集", "ODD", "", "en", &[]));
    assert_eq!(
        name_tag(&mut core, "<terminologyPackage"),
        r#"<name lang="ja" content="用語集" />"#
    );
    let mut core = opened(ENGLISH_CASE.as_bytes(), JA);
    applied(core.add_category(None, "用語集", "Risk", Some("en")));
    assert_eq!(
        name_tag(&mut core, "<terminologyPackage"),
        r#"<name lang="ja" content="用語集" />"#
    );
    let with_evidence = ENGLISH_CASE.replace(
        "  </argumentPackage>",
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1"><name content=""/></argumentElement><argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E1" source="Sn1" target="G1"/></argumentPackage>"#,
    );
    let mut core = opened(with_evidence.as_bytes(), JA);
    applied(core.set_evidence_location("Sn1", None, "証拠", "a.pdf"));
    assert_eq!(
        name_tag(&mut core, "<artifactPackage"),
        r#"<name lang="ja" content="証拠" />"#
    );
    let mut core = opened(with_evidence.as_bytes(), JA);
    let version = af_api::contract::ArtifactField::Version;
    applied(core.set_evidence_artifact("Sn1", None, "証拠", version, "2", None));
    assert_eq!(
        name_tag(&mut core, "<artifactPackage"),
        r#"<name lang="ja" content="証拠" />"#
    );
    // A pattern's glossary, made for its first parameter (W79).
    let mut core = Core::without_fonts(Style::default(), JA);
    let made = core.new_pattern("Shell pattern", "主論証", "shell", "0.1");
    assert!(matches!(made, OpenResult::Opened { .. }), "setup");
    applied(core.declare_parameter("{item}", "", "用語集"));
    assert_eq!(
        name_tag(&mut core, "<terminologyPackage"),
        r#"<name lang="ja" content="用語集" />"#
    );
    // A new case's own name; a module's is its identifier, in no language.
    let mut core = Core::without_fonts(Style::default(), JA);
    let made = core.new_case("新しいアシュアランスケース", "主論証");
    assert!(matches!(made, OpenResult::Opened { .. }), "setup");
    assert_eq!(
        name_tag(&mut core, "AssuranceCasePackage"),
        r#"<name lang="ja" content="新しいアシュアランスケース" />"#
    );
    assert_eq!(
        name_tag(&mut core, "<argumentPackage"),
        r#"<name content="主論証" />"#
    );
    // In an English interface, English.
    let mut core = opened(ENGLISH_CASE.as_bytes(), "en");
    applied(core.add_term(None, "Glossary", "ODD", "", "en", &[]));
    assert_eq!(
        name_tag(&mut core, "<terminologyPackage"),
        r#"<name lang="en" content="Glossary" />"#
    );
}

/// #1772, decided by the maintainer on 27 December 2026 (LG4): the name of a
/// package does not count when the case's second language is worked out, so an
/// English case with a glossary made in the Japanese interface is still an
/// English one. The file can be read in Japanese all the same.
#[test]
fn issue_1772_a_packages_name_makes_no_second_language() {
    let mut core = opened(ENGLISH_CASE.as_bytes(), JA);
    applied(core.add_term(None, "用語集", "ODD", "", "en", &[]));
    let made = written(&mut core);
    let read = |text: &str| {
        let output = sacm::xmi::read(text.as_bytes(), &sacm::xmi::ReadOptions::default());
        output.expect("setup: read").document().clone()
    };
    let document = read(&made);
    assert_eq!(af_terms::text::languages(&document), ["en", "ja"]);
    assert_eq!(af_terms::text::own_languages(&document), ["en"]);
    let two = af_terms::text::EditLanguages::of(&document, "en");
    assert_eq!((two.second, two.others), (None, Vec::new()));
    assert_eq!(
        af_terms::text::EditLanguages::start(&document, JA, false),
        "en"
    );
    // Nor among several: one German statement and one Japanese, and three
    // packages named in Japanese.
    let mut several = made;
    for (from, to) in [
        (
            r#"<value lang="en" content="The system is safe" />"#,
            r#"<value lang="en" content="The system is safe" /><value lang="de" content="Sicher" /><value lang="ja" content="安全" />"#,
        ),
        (
            r#"<name lang="en" content="Case" />"#,
            r#"<name lang="ja" content="事例" />"#,
        ),
        (
            r#"<name lang="en" content="P" />"#,
            r#"<name lang="ja" content="論証" />"#,
        ),
    ] {
        assert_eq!(several.matches(from).count(), 1, "setup: {from}");
        several = several.replace(from, to);
    }
    let document = read(&several);
    assert_eq!(af_terms::text::own_languages(&document), ["en", "de", "ja"]);
    let held = af_terms::text::held_second(&document, JA);
    assert_eq!(held, Some(("ja".to_owned(), 1)));
    // Read in English neither is preferred: one text each, and the first used.
    let held = af_terms::text::held_second(&document, "en");
    assert_eq!(held, Some(("de".to_owned(), 1)));
}

/// #1772, LG4: a proposal is filed on the same terms it is accepted on. A tag
/// that lands on a package's name alone gives the case no second language, so
/// a later step written in it is refused at filing, by its place.
#[test]
fn issue_1772_a_tag_on_a_packages_name_alone_lets_no_later_step_write_in_it() {
    let tag = serde_json::json!({ "command": "tagUntagged", "language": JA });
    let write = serde_json::json!({ "command": "setText", "element": "G1",
        "field": "Statement", "text": "安全", "language": JA });
    let module = ENGLISH_CASE.replace(r#"<name lang="en" content="P"/>"#, r#"<name content="P"/>"#);
    assert_ne!(module, ENGLISH_CASE, "setup");
    let mut core = opened(module.as_bytes(), "en");
    let refusal = propose(&mut core, serde_json::json!([tag, write])).expect_err("refused");
    assert_eq!(refusal.code, "AF-REVIEW-028", "{refusal:?}");
    assert_eq!(refusal.arguments, ["2", "AF-EDIT-127", JA, "en"]);
    // The tag alone is filed and accepted, and so are both where the tag
    // lands on a text of the case's own.
    let goal = ENGLISH_CASE.replace(
        r#"<name lang="en" content="Safe"/>"#,
        r#"<name content="Safe"/>"#,
    );
    assert_ne!(goal, ENGLISH_CASE, "setup");
    for (case, steps) in [
        (&module, serde_json::json!([tag])),
        (&goal, serde_json::json!([tag, write])),
    ] {
        let mut core = opened(case.as_bytes(), "en");
        proposed(&mut core, steps, false).expect("filed");
        let filed = core.review().expect("review").proposals[0].id.clone();
        applied(core.accept_proposal(&filed, None, None, 2.0));
    }
}

/// #1772: the glossary an earlier step makes by another command,
/// `addGlossary`, is there for a later one, which makes none, so the language
/// it gives for its name is of nothing.
#[test]
fn issue_1772_a_package_another_command_made_is_there_for_a_later_step() {
    let mut core = opened(ENGLISH_CASE.as_bytes(), "en");
    let steps = serde_json::json!([
        { "command": "addGlossary", "name": "Terms", "language": "en" },
        { "command": "addCategory", "package": null, "newPackageName": "Glossaire",
          "newPackageLanguage": "fr", "name": "Risk", "language": "en" },
    ]);
    proposed(&mut core, steps, false).expect("filed");
    let filed = core.review().expect("review").proposals[0].id.clone();
    applied(core.accept_proposal(&filed, None, None, 2.0));
    let text = written(&mut core);
    assert_eq!(text.matches("<terminologyPackage").count(), 1, "{text}");
    assert!(!text.contains("Glossaire"), "{text}");
}

/// #1772: a step that cannot be made is the one blamed, and none after it.
#[test]
fn issue_1772_a_step_that_fails_is_blamed_before_a_later_ones_language() {
    let mut core = opened(ENGLISH_CASE.as_bytes(), "en");
    let steps = serde_json::json!([
        { "command": "addGlossary", "name": " ", "language": "en" },
        { "command": "addCategory", "package": null, "newPackageName": "Glossaire",
          "newPackageLanguage": "fr", "name": "Risk", "language": "en" },
    ]);
    let refusal = propose(&mut core, steps).expect_err("refused");
    assert_eq!(
        refusal.arguments.first().map(String::as_str),
        Some("1"),
        "{refusal:?}"
    );
}

/// W45, W53: the evidence package a pattern brings is its copy's (TP14), so
/// evidence of the case's own goes in a package of the case's own: one made,
/// named and in the language given, then that one again. By hand and in a
/// proposal, a location and a version alike.
#[test]
fn w45_w53_a_patterns_evidence_package_is_not_the_cases() {
    let pattern = std::fs::read_to_string(format!(
        "{}/../../testdata/sacm/pattern-use.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("setup");
    let holding = pattern.replace(
        "</sacm:AssuranceCasePackage>",
        r#"<artifactPackage xmi:id="ap_pattern"><name content="Pattern evidence"/></artifactPackage></sacm:AssuranceCasePackage>"#,
    );
    assert_ne!(holding, pattern, "setup");
    let case = ENGLISH_CASE.replace(
        "  </argumentPackage>",
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1"><name content=""/></argumentElement><argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E1" source="Sn1" target="G1"/><argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn2"><name content=""/></argumentElement><argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E2" source="Sn2" target="G1"/></argumentPackage>"#,
    );
    let use_it = serde_json::json!({
        "command": "usePattern", "pattern": holding, "goal": null, "package": null,
        "values": [{ "token": "{list}", "value": "the table" }],
        "balls": [
            { "ball": "optional", "element": "A1", "included": true },
            { "ball": "many", "element": "G2",
              "instances": [[{ "token": "{command}", "value": "open_case" }]] }
        ],
        "takeStatement": false, "language": "en",
    });
    let location = serde_json::json!({ "command": "setEvidenceLocation", "evidence": "Sn1",
        "resource": null, "newPackageName": "Evidence", "text": "a.pdf", "language": "en" });
    let version = serde_json::json!({ "command": "setEvidenceArtifact", "evidence": "Sn1",
        "artifact": null, "newPackageName": "Evidence", "field": "Version", "text": "2" });
    let accepted = |steps: serde_json::Value| {
        let mut core = opened(case.as_bytes(), "en");
        proposed(&mut core, steps, false).expect("filed");
        let filed = core.review().expect("review").proposals[0].id.clone();
        applied(core.accept_proposal(&filed, None, None, 2.0));
        core
    };
    // The packages of evidence, each by its name and what it holds.
    let packages = |core: &mut Core| -> Vec<(String, usize)> {
        let text = written(core);
        let output = sacm::xmi::read(text.as_bytes(), &sacm::xmi::ReadOptions::default());
        let output = output.expect("setup: read");
        let mut found: Vec<_> = output
            .document()
            .elements()
            .filter(|element| element.kind() == sacm::model::ElementKind::ArtifactPackage)
            .map(|package| {
                let name = package.name().map(|name| name.content().map(str::to_owned));
                let held = package.children().filter(|child| {
                    matches!(
                        child.kind(),
                        sacm::model::ElementKind::Resource | sacm::model::ElementKind::Artifact
                    )
                });
                (name.flatten().unwrap_or_default(), held.count())
            })
            .collect();
        found.sort();
        found
    };
    let expected = |held: usize| {
        vec![
            ("Evidence".to_owned(), held),
            ("Pattern evidence".to_owned(), 0),
        ]
    };
    for step in [&location, &version] {
        let mut core = accepted(serde_json::json!([use_it, step]));
        assert_eq!(packages(&mut core), expected(1), "{step}");
    }
    let field = af_api::contract::ArtifactField::Version;
    let mut core = accepted(serde_json::json!([use_it]));
    applied(core.set_evidence_location("Sn1", None, "Evidence", "a.pdf"));
    assert_eq!(packages(&mut core), expected(1));
    applied(core.set_evidence_artifact("Sn2", None, "Other", field, "2", None));
    assert_eq!(packages(&mut core), expected(2));
    let mut core = accepted(serde_json::json!([use_it]));
    applied(core.set_evidence_artifact("Sn1", None, "Evidence", field, "2", None));
    applied(core.set_evidence_location("Sn2", None, "Other", "b.pdf"));
    assert_eq!(packages(&mut core), expected(2));
}
