//! The case's glossaries, its terminology packages, added and renamed
//! through the core (W110, W111, #1602): by a person, from the Glossary and
//! the Case Explorer, and by an agent's proposal.

use af_agent::{Answer, Refusal, Request};
use af_api::contract::{EditResult, GlossaryPackage, OpenResult, WriteResult};
use af_api::{AgentContext, Core};
use af_layout::Style;

/// A case in English and Japanese, with one glossary, and a pattern's copy
/// (TP14) with its own.
const CASE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name lang="en" content="Brakes"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1">
      <name lang="ja" content="安全"/>
    </argumentElement>
  </argumentPackage>
  <terminologyPackage xmi:id="tp"><name lang="en" content="Glossary"/></terminologyPackage>
  <assuranceCasePackage xmi:id="copy" isAbstract="true"><name content="Hazards"/>
    <terminologyPackage xmi:id="tp_copy"><name lang="en" content="Pattern terms"/></terminologyPackage>
  </assuranceCasePackage>
</sacm:AssuranceCasePackage>"#;

fn opened() -> Core {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(CASE.as_bytes()), OpenResult::Opened { .. }),
        "setup"
    );
    core
}

fn written(core: &mut Core) -> String {
    match core.write() {
        WriteResult::Written { xmi, .. } => xmi,
        other => panic!("{other:?}"),
    }
}

fn applied(result: EditResult) -> Option<String> {
    match result {
        EditResult::Applied { element, .. } => element,
        other => panic!("{other:?}"),
    }
}

fn refused(result: &EditResult, code: &str) {
    assert!(
        matches!(result, EditResult::Refused { code: given } if given == code),
        "{code}: {result:?}"
    );
}

/// The glossary `id` as the Glossary lists it.
fn listed(core: &Core, id: &str) -> GlossaryPackage {
    core.glossary()
        .expect("open")
        .packages
        .into_iter()
        .find(|package| package.id == id)
        .unwrap_or_else(|| panic!("no glossary {id}"))
}

#[test]
fn a_glossary_is_renamed_in_one_undo_step_and_only_its_name_changes() {
    let mut core = opened();
    let before = written(&mut core);
    applied(core.set_glossary_name("tp", " Core terms ", Some("en")));
    assert_eq!(
        written(&mut core),
        before.replace(r#"content="Glossary""#, r#"content="Core terms""#)
    );
    assert!(matches!(
        core.set_glossary_name("tp", "Core terms", None),
        EditResult::Unchanged
    ));
    // The Case Explorer's row says the same.
    let row = core
        .packages()
        .into_iter()
        .find(|package| package.id == "tp")
        .expect("its row");
    assert_eq!(row.name.as_deref(), Some("Core terms"));
    // LG6: written in Japanese it takes `ja`, which is kept after.
    applied(core.set_glossary_name("tp", "用語", Some("ja")));
    applied(core.set_glossary_name("tp", "基本用語", None));
    let named = listed(&core, "tp");
    assert_eq!(named.name.as_deref(), Some("基本用語"));
    assert_eq!(named.name_language.as_deref(), Some("ja"));
    for _ in 0..3 {
        applied(core.undo());
    }
    assert_eq!(written(&mut core), before);
    assert!(!core.history().can_undo, "one step each");
}

#[test]
fn a_glossary_is_added_in_one_undo_step_and_takes_a_term() {
    let mut core = opened();
    let before = written(&mut core);
    let made = applied(core.add_glossary("規格", Some("ja"))).expect("the glossary made");
    let added = listed(&core, &made);
    assert_eq!(added.name.as_deref(), Some("規格"));
    assert_eq!(added.name_language.as_deref(), Some("ja"));
    assert!(added.addable && added.terms.is_empty() && added.categories.is_empty());
    let term = applied(core.add_term(Some(&made), "", "SOTIF", "", "en", &[])).expect("a term");
    assert_eq!(listed(&core, &made).terms[0].id, term);
    assert!(listed(&core, "tp").terms.is_empty());
    applied(core.undo());
    applied(core.undo());
    assert_eq!(written(&mut core), before);
    assert!(!core.history().can_undo, "one step each");
}

#[test]
fn a_name_taken_empty_or_in_another_language_is_refused() {
    let mut core = opened();
    let before = written(&mut core);
    let made = applied(core.add_glossary("Standards", None)).expect("made");
    refused(&core.add_glossary("Standards", None), "AF-TERM-013");
    refused(&core.add_glossary(" ", None), "AF-TERM-014");
    refused(&core.add_glossary("Normes", Some("fr")), "AF-EDIT-127");
    refused(
        &core.set_glossary_name(&made, "Glossary", None),
        "AF-TERM-013",
    );
    refused(&core.set_glossary_name(&made, "", None), "AF-TERM-014");
    refused(
        &core.set_glossary_name(&made, "Normes", Some("fr")),
        "AF-EDIT-127",
    );
    refused(&core.set_glossary_name("p", "Terms", None), "AF-TERM-007");
    // A pattern's copy is read only (TP14), and its names are its own.
    refused(
        &core.set_glossary_name("tp_copy", "Terms", None),
        "AF-EDIT-103",
    );
    applied(core.undo());
    assert_eq!(written(&mut core), before);
    applied(core.add_glossary("Pattern terms", None));
}

fn propose(core: &mut Core, commands: &[serde_json::Value]) -> Result<af_agent::Proposed, Refusal> {
    let context = || AgentContext {
        answerer: "file-1",
        case: "case.sacm.xmi",
        client: Some("Claude Code"),
        session: "s1",
        at: 1_764_000_000_000.0,
        mode: af_agent::modes::FILE,
    };
    let packages = core.glossary().expect("open").packages;
    let has_tp = packages.iter().any(|package| package.id == "tp");
    let state = match core.answer(Request::CaseOverview, context()) {
        Ok(Answer::Overview(overview)) => {
            assert!(
                !has_tp
                    || overview
                        .packages
                        .iter()
                        .any(|package| package.name.ends_with("(TerminologyPackage, id tp)")),
                "{:?}",
                overview.packages
            );
            overview.of.state
        }
        other => panic!("{other:?}"),
    };
    let asked = af_agent::ProposeRequest {
        commands: commands
            .iter()
            .map(|command| {
                af_agent::ProposedCommand(command.as_object().cloned().unwrap_or_default())
            })
            .collect(),
        answers: Vec::new(),
        state,
        preview: Some(false),
        reviewer: None,
        after: None,
        new_pattern: None,
        why: None,
    };
    match core.answer(Request::Propose(asked), context())? {
        Answer::Proposed(proposed) => Ok(proposed),
        other => panic!("{other:?}"),
    }
}

#[test]
fn an_agent_proposes_a_glossary_with_a_term_in_it_and_a_new_name() {
    let mut core = opened();
    let before = written(&mut core);
    propose(
        &mut core,
        &[
            serde_json::json!({ "command": "addGlossary", "name": "規格", "language": "ja-JP", "as": "norms" }),
            serde_json::json!({ "command": "addTerm", "package": "$norms", "newPackageName": "", "text": "SOTIF" }),
            serde_json::json!({ "command": "setGlossaryName", "element": "tp", "name": "Core terms" }),
        ],
    )
    .expect("filed");
    assert_eq!(written(&mut core), before, "a proposal changes nothing");
    let filed = core.review().expect("a review").proposals.remove(0);
    let said: Vec<_> = filed
        .changes
        .iter()
        .map(|change| (change.command.as_str(), change.texts[0].as_str()))
        .collect();
    assert_eq!(
        [said[0], said[2]],
        [("addGlossary", "規格"), ("setGlossaryName", "Core terms")]
    );
    // As the case writes its Japanese (LG7), and the name's own kept.
    assert_eq!(filed.changes[0].text_languages, [Some("ja".to_owned())]);
    assert_eq!(filed.changes[2].text_languages, [Some("en".to_owned())]);
    applied(core.accept_proposal(&filed.id, None, None, 2.0));
    let packages = core.glossary().expect("open").packages;
    let made = packages
        .iter()
        .find(|package| package.name.as_deref() == Some("規格"))
        .expect("made");
    assert_eq!(made.terms[0].value, "SOTIF");
    assert_eq!(listed(&core, "tp").name.as_deref(), Some("Core terms"));
    applied(core.undo());
    assert_eq!(written(&mut core), before);
}

#[test]
fn an_agents_glossary_is_refused_as_a_persons_is() {
    let mut core = opened();
    for (command, code) in [
        (
            serde_json::json!({ "command": "addGlossary", "name": "Glossary" }),
            "AF-TERM-013",
        ),
        (
            serde_json::json!({ "command": "setGlossaryName", "element": "tp", "name": " " }),
            "AF-TERM-014",
        ),
        (
            serde_json::json!({ "command": "setGlossaryName", "element": "p", "name": "Terms" }),
            "AF-TERM-007",
        ),
        (
            serde_json::json!({ "command": "addGlossary", "name": "Normes", "language": "fr" }),
            "AF-EDIT-127",
        ),
    ] {
        let refusal = propose(&mut core, &[command]).expect_err("refused");
        assert_eq!(refusal.code, "AF-REVIEW-028", "{refusal:?}");
        assert_eq!(refusal.arguments[..2], ["1".to_owned(), code.to_owned()]);
        assert!(af_agent::meanings::meaning(code).is_some(), "{code}");
    }
}

#[test]
fn an_agent_proposes_a_term_in_a_category_it_adds_and_the_change_names_it() {
    let mut core = opened();
    propose(
        &mut core,
        &[
            serde_json::json!({ "command": "addCategory", "package": "tp", "newPackageName": "", "name": "Methods", "as": "methods" }),
            serde_json::json!({ "command": "addTerm", "package": "tp", "newPackageName": "", "text": "SOTIF", "categories": ["$methods"] }),
        ],
    )
    .expect("filed");
    let filed = core.review().expect("a review").proposals.remove(0);
    // The category alone, not the glossary: what the user is told of it.
    let named: Vec<&str> = filed.changes[1]
        .elements
        .iter()
        .map(|element| element.id.as_str())
        .collect();
    assert_eq!(named, [filed.changes[0].created[0].as_str()]);
}

/// The language of the name of a glossary an agent's command makes is one of
/// the case's two (LG7); where the case has one, or a command before it made
/// one, none is made and it is of nothing (#1772).
#[test]
fn issue_1772_an_agents_package_name_is_in_one_of_the_two_where_one_is_made() {
    let without = CASE.replace(
        r#"<terminologyPackage xmi:id="tp"><name lang="en" content="Glossary"/></terminologyPackage>"#,
        "",
    );
    assert!(without.len() < CASE.len(), "setup");
    let add = |name: &str, language: &str| {
        serde_json::json!({ "command": "addCategory", "package": null, "newPackageName": "Glossaire",
            "newPackageLanguage": language, "name": name, "language": "en" })
    };
    let proposed = |case: &str, commands: &[serde_json::Value]| {
        let mut core = Core::without_fonts(Style::default(), "en");
        let opened = core.open(case.as_bytes());
        assert!(matches!(opened, OpenResult::Opened { .. }), "setup");
        propose(&mut core, commands).map(|_| core)
    };
    let refusal = proposed(&without, &[add("Risk", "fr")]).map(|_| ());
    let refusal = refusal.expect_err("refused");
    assert_eq!(refusal.code, "AF-REVIEW-028", "{refusal:?}");
    assert_eq!(refusal.arguments[..3], ["1", "AF-EDIT-127", "fr"]);
    proposed(CASE, &[add("Risk", "fr")]).expect("none is made");
    // `ja-JP` as the case writes it.
    let mut core = proposed(&without, &[add("Risk", "ja-JP"), add("Scope", "fr")])
        .expect("the first makes it");
    let filed = core.review().expect("a review").proposals.remove(0);
    applied(core.accept_proposal(&filed.id, None, None, 2.0));
    let text = written(&mut core);
    assert!(
        text.contains(r#"<name lang="ja" content="Glossaire" />"#),
        "{text}"
    );
}
