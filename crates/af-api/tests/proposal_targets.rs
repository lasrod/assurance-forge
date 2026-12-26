//! A proposal changes what it was made to change, or nothing: the element
//! it names is never another once the proposal it is built on is removed
//! or edited (#1749), nor the description another one of the node (#1750),
//! and a line's description the user edited since is not written over
//! (#1751). Each goes the way an agent and the user go it.

use af_agent::{Answer, Request};
use af_api::contract::{
    EditResult, ElementKind, OpenResult, ProposalState, RecoveryCopy, ReviewProposal, ReviewResult,
    TextField,
};
use af_api::{AgentContext, Core};
use af_layout::Style;
use serde_json::{Value, json};

const AT: f64 = 1_764_000_000_000.0;

fn opened(name: &str) -> Core {
    let path = format!(
        "{}/../../testdata/sacm/{name}.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    opened_from(&std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}")))
}

fn opened_from(bytes: &[u8]) -> Core {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(bytes), OpenResult::Opened { .. }),
        "setup"
    );
    core
}

fn context() -> AgentContext<'static> {
    AgentContext {
        answerer: "app-1",
        case: "case.sacm.xmi",
        client: Some("Claude Code"),
        session: "s1",
        at: AT,
        mode: af_agent::modes::APPLICATION,
    }
}

/// An agent's proposal of `commands`, built on `after` if given: its id and
/// the first id its first command created, empty for none.
fn propose(core: &mut Core, commands: &Value, after: Option<&str>) -> (String, String) {
    let state = match core.answer(Request::CaseOverview, context()) {
        Ok(Answer::Overview(overview)) => overview.of.state,
        other => panic!("{other:?}"),
    };
    let commands = commands
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|command| command.as_object().cloned())
        .map(af_agent::ProposedCommand)
        .collect();
    let asked = af_agent::ProposeRequest {
        commands,
        answers: None,
        state,
        preview: Some(false),
        reviewer: None,
        after: after.map(str::to_owned),
        new_pattern: None,
        why: None,
    };
    match core.answer(Request::Propose(asked), context()) {
        Ok(Answer::Proposed(proposed)) => (
            proposed.proposal.expect("filed"),
            proposed.created[0].first().cloned().unwrap_or_default(),
        ),
        other => panic!("{other:?}"),
    }
}

/// A Goal under `parent` that says `text`.
fn goal(parent: &str, text: &str) -> Value {
    json!([
        { "command": "add", "parent": parent, "kind": "Goal", "package": null, "as": "g" },
        { "command": "setText", "element": "$g", "field": "Statement", "text": text, "language": "en" }
    ])
}

fn says(element: &str, text: &str) -> Value {
    json!([{ "command": "setText", "element": element, "field": "Statement", "text": text,
        "language": "en" }])
}

fn done(result: EditResult) -> Vec<String> {
    match result {
        EditResult::Applied { created, .. } => created,
        EditResult::Refused { code } => panic!("refused: {code}"),
        _ => Vec::new(),
    }
}

fn of(core: &Core, id: &str) -> ReviewProposal {
    core.review()
        .and_then(|review| review.proposals.into_iter().find(|each| each.id == id))
        .unwrap_or_else(|| panic!("no {id}"))
}

fn held(core: &Core, id: &str) -> (String, Vec<String>) {
    let proposal = of(core, id);
    assert_eq!(proposal.state, ProposalState::Stale, "{proposal:?}");
    let held = proposal.held.expect("why it is stale");
    (held.code, held.arguments)
}

/// Make again is refused, with its code and arguments, and the proposal
/// stays one that cannot be accepted, alone or with the one it is built on.
fn not_made(core: &mut Core, id: &str) -> (String, Vec<String>) {
    let refused = match core.remake_proposal(id, AT) {
        ReviewResult::Refused { code, arguments } => (code, arguments),
        other => panic!("made again: {other:?}"),
    };
    let proposal = of(core, id);
    assert_eq!(proposal.state, ProposalState::Stale, "{proposal:?}");
    let alone = vec![id.to_owned()];
    let chain = proposal.after.map(|after| vec![after, id.to_owned()]);
    for ids in std::iter::once(alone).chain(chain) {
        let accepted = core.accept_chain(&ids, &vec![None; ids.len()], None, AT);
        assert!(
            matches!(accepted, EditResult::Refused { .. }),
            "{accepted:?}"
        );
    }
    refused
}

fn made_again(core: &mut Core, id: &str) {
    let made = core.remake_proposal(id, AT);
    assert!(matches!(made, ReviewResult::Done { .. }), "{made:?}");
}

fn statement(core: &Core, id: &str) -> Option<String> {
    core.element(id).and_then(|element| element.statement)
}

/// The user's own Goals under G3, `many` of them, each saying its number.
fn own_goals(core: &mut Core, many: usize) -> Vec<String> {
    (0..many)
        .map(|number| {
            let made = done(core.add(Some("G3"), ElementKind::Goal, core.revision()));
            done(core.set_text(&made[0], TextField::Statement, &format!("Own {number}.")));
            made[0].clone()
        })
        .collect()
}

fn started(core: &mut Core) -> String {
    match core.start_proposal(None, None, AT) {
        EditResult::Shown {
            proposal: Some(id), ..
        } => id,
        other => panic!("{other:?}"),
    }
}

// ----- #1749 -----

#[test]
fn issue_1749_built_on_one_removed_it_never_names_an_element_of_the_case() {
    let mut core = opened("prechecks");
    let own = own_goals(&mut core, 12);
    let (first, made) = propose(&mut core, &goal("G3", "The first's."), None);
    let (second, _) = propose(&mut core, &says(&made, "Reworded."), Some(&first));
    let (third, _) = propose(&mut core, &goal(&made, "Under it."), Some(&second));
    done(core.remove_proposal(&first, AT));
    assert_eq!(
        held(&core, &second),
        (
            "AF-REVIEW-033".to_owned(),
            vec![second.clone(), first.clone()]
        )
    );
    // Nothing they name is in the case, nor becomes so.
    let later = own_goals(&mut core, 12);
    for proposal in [&second, &third] {
        let named = of(&core, proposal).changes[0].elements[0].id.clone();
        assert!(core.element(&named).is_none(), "{proposal} names {named}");
    }
    assert_eq!(not_made(&mut core, &second).0, "AF-REVIEW-014");
    assert_eq!(not_made(&mut core, &third).0, "AF-REVIEW-033");
    for goals in [own, later] {
        for (number, each) in goals.iter().enumerate() {
            assert_eq!(
                statement(&core, each).as_deref(),
                Some(format!("Own {number}.").as_str())
            );
        }
    }
    // The report keeps the proposal, and is read back.
    let json = match core.write_review("case.sacm.xmi", AT) {
        af_api::contract::ReviewWrite::Written { json, .. } => json,
        other => panic!("{other:?}"),
    };
    let mut read = opened("prechecks");
    let opened = read.open_review(json.as_bytes(), AT);
    assert!(
        !matches!(opened, af_api::contract::ReviewOpened::Refused { .. }),
        "{opened:?}"
    );
    for proposal in [&second, &third] {
        let named = |core: &Core| of(core, proposal).changes[0].elements[0].id.clone();
        assert_eq!(named(&read), named(&core));
        assert_eq!(of(&read, proposal).state, ProposalState::Stale);
    }
    assert_eq!(not_made(&mut read, &second).0, "AF-REVIEW-014");
    assert_eq!(not_made(&mut read, &third).0, "AF-REVIEW-033");
}

/// The same where the one it is built on stays, or is dropped as it changes
/// nothing, but no longer makes the element: the user took its add back.
#[test]
fn issue_1749_built_on_what_the_user_took_back_it_never_names_what_another_made() {
    for dropped in [true, false] {
        let mut core = opened("prechecks");
        let (another, same) = propose(&mut core, &goal("G3", "Another's."), None);
        let open = started(&mut core);
        let made = done(core.add(Some("G3"), ElementKind::Goal, core.revision()));
        assert_eq!(made[0], same, "setup: both make the same id");
        let (built, _) = propose(&mut core, &says(&same, "Reworded."), Some(&open));
        done(core.undo());
        if !dropped {
            done(core.set_text("G1", TextField::Statement, "Something else."));
        }
        done(core.close_proposal(AT));
        assert_eq!(held(&core, &built).0, "AF-REVIEW-034");
        done(core.accept_proposal(&another, None, None, AT));
        assert_eq!(statement(&core, &same).as_deref(), Some("Another's."));
        assert_eq!(not_made(&mut core, &built).0, "AF-REVIEW-014");
    }
}

/// What a stale one makes itself has no id of the case either, while it
/// waits to be made again under other ids: an agent told of it would write
/// under another element.
#[test]
fn issue_1749_what_a_stale_one_makes_is_said_by_no_id_of_the_case() {
    let mut core = opened("prechecks");
    own_goals(&mut core, 12);
    let (another, same) = propose(&mut core, &goal("G3", "Another's."), None);
    let (first, made) = propose(&mut core, &goal("G3", "The first's."), None);
    assert_eq!(made, same, "setup: both make the same id");
    let (second, _) = propose(&mut core, &goal(&made, "Under the first's."), Some(&first));
    done(core.open_proposal(&first));
    done(core.set_text(&made, TextField::Statement, "Edited."));
    done(core.close_proposal(AT));
    assert_eq!(held(&core, &second).0, "AF-REVIEW-034");
    // The first's Goal gets the id the second gives its own.
    done(core.accept_proposal(&another, None, None, AT));
    let said = of(&core, &second).changes[0].created[0].clone();
    assert!(core.element(&said).is_none(), "{said} is in the case");
    // An agent is told of no id for it, which it could name.
    let told = match core.answer(Request::Review(Default::default()), context()) {
        Ok(Answer::Review(review)) => review.proposals,
        other => panic!("{other:?}"),
    };
    let told = told.iter().find(|each| each.id == second).expect("told");
    assert!(told.created.is_empty(), "{told:?}");
    assert!(told.renamed.is_empty(), "{told:?}");
    made_again(&mut core, &second);
    done(core.accept_chain(&[first, second.clone()], &[None, None], None, AT));
    let now = of(&core, &second).changes[0].created[0].clone();
    assert_eq!(
        statement(&core, &now).as_deref(),
        Some("Under the first's.")
    );
}

/// Not even in a file that holds an element by the very mark, which is no
/// id a file may give.
#[test]
fn issue_1749_what_is_made_no_more_is_no_element_whatever_the_file_holds() {
    let marked = "claim_1!gone1";
    let xmi = std::fs::read_to_string(format!(
        "{}/../../testdata/sacm/prechecks.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("setup")
    .replace(r#"xmi:id="G4""#, &format!(r#"xmi:id="{marked}""#))
    .replace(r#""G4""#, &format!(r#""{marked}""#));
    let mut core = opened_from(xmi.as_bytes());
    let had = statement(&core, marked).expect("setup: the element is read");
    let (first, made) = propose(&mut core, &goal("G3", "The first's."), None);
    assert_eq!(made, "claim_1", "setup");
    let (second, _) = propose(&mut core, &says(&made, "Reworded."), Some(&first));
    done(core.remove_proposal(&first, AT));
    assert_eq!(not_made(&mut core, &second).0, "AF-REVIEW-014");
    assert_eq!(statement(&core, marked), Some(had));
}

/// Deleted at the end, or taken back and made again by another command,
/// which gets its id: what the user has is not what it was built on. So in
/// a recovery copy made while the proposal is open.
#[test]
fn issue_1749_built_on_what_the_user_deleted_or_made_anew_it_never_names_what_another_made() {
    for (how, dropped, recovered) in [
        ("deleted", true, false),
        ("deleted", false, false),
        ("deleted", false, true),
        ("anew", false, false),
        ("anew", false, true),
        ("elsewhere", false, false),
    ] {
        let mut core = opened("prechecks");
        let (another, same) = propose(&mut core, &goal("G3", "Another's."), None);
        let open = started(&mut core);
        let made = done(core.add(Some("G3"), ElementKind::Goal, core.revision()));
        assert_eq!(made[0], same, "setup: both make the same id");
        let (built, _) = propose(&mut core, &says(&same, "Reworded."), Some(&open));
        let mut anew = None;
        if how == "deleted" {
            done(core.remove(&same, core.revision()));
        } else {
            done(core.undo());
            let parent = if how == "anew" { "G3" } else { "G1" };
            let made = done(core.add(Some(parent), ElementKind::Goal, core.revision()));
            done(core.set_text(&made[0], TextField::Statement, "Mine now."));
            anew = Some(made[0].clone());
        }
        if !dropped {
            done(core.set_text("G1", TextField::Statement, "Something else."));
        }
        if recovered {
            let RecoveryCopy::Keep { copy, .. } = core.recovery_copy("prechecks", AT) else {
                panic!("no copy");
            };
            core = opened("prechecks");
            done(core.restore(copy.as_bytes()));
        } else {
            done(core.close_proposal(AT));
        }
        assert_eq!(held(&core, &built).0, "AF-REVIEW-034", "{how}");
        // Another's gets the id now, which the user's own never got.
        assert_ne!(anew.as_ref(), Some(&same), "{how}");
        done(core.accept_proposal(&another, None, None, AT));
        assert_eq!(statement(&core, &same).as_deref(), Some("Another's."));
        assert_eq!(
            not_made(&mut core, &built),
            (
                "AF-REVIEW-014".to_owned(),
                vec![built.clone(), "1".to_owned()]
            ),
            "{how}"
        );
        assert_eq!(statement(&core, &same).as_deref(), Some("Another's."));
    }
}

/// Three built one on another are made again one by one: the third names
/// what the second makes, whatever it was called while the second waited.
#[test]
fn issue_1749_a_chain_of_three_is_made_again_one_by_one() {
    let mut core = opened("prechecks");
    let (another, same) = propose(&mut core, &goal("G3", "Another's."), None);
    let (first, made) = propose(&mut core, &goal("G3", "The first's."), None);
    assert_eq!(made, same, "setup: both make the same id");
    let (second, under) = propose(&mut core, &goal(&made, "Under the first's."), Some(&first));
    let (third, _) = propose(&mut core, &says(&under, "Reworded."), Some(&second));
    done(core.open_proposal(&first));
    done(core.set_text(&made, TextField::Statement, "Edited."));
    done(core.close_proposal(AT));
    done(core.accept_proposal(&another, None, None, AT));
    made_again(&mut core, &second);
    let now = of(&core, &third);
    assert_eq!(now.state, ProposalState::Current, "{:?}", now.held);
    let chain = [first, second.clone(), third];
    done(core.accept_chain(&chain, &[None, None, None], None, AT));
    let now = of(&core, &second).changes[0].created[0].clone();
    assert_eq!(statement(&core, &now).as_deref(), Some("Reworded."));
}

/// An element of the case itself, or its line, taken back by the user is not
/// the next one made: the ids a proposal names are given to none, also where
/// another proposal, stale, had made one of the same id.
#[test]
fn issue_1749_what_the_user_took_back_in_the_case_is_not_the_next_one_made() {
    for stale_too in [false, true] {
        for of_the_line in [false, true] {
            let mut core = opened("prechecks");
            if stale_too {
                let mut commands = goal("G3", "A stale one's.");
                let edits = says("G1", "The agent's.")[0].clone();
                commands.as_array_mut().expect("a list").push(edits);
                let (stale, _) = propose(&mut core, &commands, None);
                done(core.set_text("G1", TextField::Statement, "The user's."));
                held(&core, &stale);
            }
            let made = done(core.add(Some("G3"), ElementKind::Goal, core.revision()));
            let named = &made[if of_the_line { 2 } else { 0 }];
            let (built, _) = propose(&mut core, &says(named, "Reworded."), None);
            done(core.undo());
            let next = done(core.add(Some("G3"), ElementKind::Goal, core.revision()));
            assert!(!next.contains(named), "{named} is given again: {next:?}");
            not_made(&mut core, &built);
        }
    }
}

// ----- #1750 -----

/// G1 with the further descriptions the file has, then "Third", "Fourth".
fn described() -> Core {
    let mut core = opened("oasc-ja");
    done(core.add_description("G1", "Third", "en"));
    done(core.add_description("G1", "Fourth", "en"));
    core
}

fn descriptions(core: &Core) -> Vec<String> {
    let element = core.element("G1").expect("G1");
    let texts = element.further_descriptions.into_iter();
    texts.map(|each| each.values[0].text.clone()).collect()
}

fn remove_first_description(core: &mut Core) {
    let keys = core.element("G1").expect("G1").further_description_keys;
    done(core.remove_description("G1", &keys[0]));
}

fn sets(index: usize) -> Value {
    json!({ "command": "setDescriptionText", "element": "G1", "index": index, "text": "Changed",
        "language": "en" })
}

fn removes(index: usize) -> Value {
    json!({ "command": "removeDescription", "element": "G1", "index": index })
}

#[test]
fn issue_1750_made_again_it_changes_the_description_it_was_made_on_or_none() {
    for command in [sets(2), removes(2)] {
        let mut core = described();
        let (id, _) = propose(&mut core, &json!([command]), None);
        remove_first_description(&mut core);
        assert_eq!(held(&core, &id).0, "AF-REVIEW-030");
        assert_eq!(
            not_made(&mut core, &id),
            ("AF-REVIEW-031".to_owned(), vec![id.clone(), "1".to_owned()])
        );
        assert_eq!(descriptions(&core), ["Third", "Fourth"]);
    }
}

#[test]
fn issue_1750_made_again_with_the_same_description_there_it_is_current() {
    let mut core = described();
    // The one it adds itself is another each time, and still its own.
    let added = json!({ "command": "addDescription", "element": "G1", "text": "Fifth",
        "language": "en" });
    let (id, _) = propose(
        &mut core,
        &json!([added, sets(4), removes(1), sets(1)]),
        None,
    );
    done(core.set_text("G1", TextField::Statement, "Edited since."));
    assert_eq!(held(&core, &id).0, "AF-REVIEW-030");
    made_again(&mut core, &id);
    done(core.accept_proposal(&id, None, None, AT));
    assert_eq!(descriptions(&core), ["Changed", "Fourth", "Changed"]);
}

/// Built on another, it is compared on what that one left then and leaves
/// now; and made again with that one, or not at all.
#[test]
fn issue_1750_built_on_another_it_changes_the_description_it_was_made_on_or_none() {
    for (with_the_first, moved) in [(true, true), (false, true), (true, false), (false, false)] {
        let mut core = described();
        let file_s = descriptions(&core)[0].clone();
        let (first, _) = propose(&mut core, &says("G3", "The first's."), None);
        let (second, _) = propose(&mut core, &json!([removes(2)]), Some(&first));
        if moved {
            remove_first_description(&mut core);
        } else {
            done(core.set_text("G1", TextField::Statement, "Edited since."));
        }
        if with_the_first {
            // Stale too, so made again itself, with the second.
            done(core.set_text("G3", TextField::Statement, "Edited since."));
            made_again(&mut core, &first);
        }
        if moved {
            // Not made with the first, whether that was made again or not.
            assert_eq!(held(&core, &second).0, "AF-REVIEW-030");
            assert_eq!(
                not_made(&mut core, &second),
                (
                    "AF-REVIEW-031".to_owned(),
                    vec![second.clone(), "1".to_owned()]
                )
            );
            assert_eq!(descriptions(&core), ["Third", "Fourth"]);
        } else {
            made_again(&mut core, &second);
            done(core.accept_chain(&[first, second], &[None, None], None, AT));
            assert_eq!(descriptions(&core), [file_s.as_str(), "Fourth"]);
        }
    }
}

/// The one it is built on removed, no case tells which description it was
/// made on: that one had moved them.
#[test]
fn issue_1750_not_known_which_description_it_was_made_on_it_changes_none() {
    let mut core = described();
    let (first, _) = propose(&mut core, &json!([removes(1)]), None);
    let (second, _) = propose(&mut core, &json!([removes(1)]), Some(&first));
    done(core.remove_proposal(&first, AT));
    assert_eq!(not_made(&mut core, &second).0, "AF-REVIEW-031");
    assert_eq!(descriptions(&core).len(), 3);
}

#[test]
fn issue_1750_the_review_says_which_text_goes_or_changes() {
    let mut core = described();
    let mut again = sets(1);
    again["text"] = json!("Changed twice");
    let commands = json!([removes(1), sets(1), again]);
    let (id, _) = propose(&mut core, &commands, None);
    let replaced = |core: &Core| -> Vec<Option<String>> {
        let changes = of(core, &id).changes.into_iter();
        changes.map(|change| change.replaced).collect()
    };
    let said = replaced(&core);
    assert!(
        said[0]
            .as_deref()
            .is_some_and(|text| text.starts_with("Top-level safety claim")),
        "{said:?}"
    );
    assert_eq!(said[1].as_deref(), Some("Third"));
    assert_eq!(said[2].as_deref(), Some("Changed"));
    // Stale, it says what it was made on, not what has the place now.
    remove_first_description(&mut core);
    assert_eq!(replaced(&core), said);
}

/// Undo gives an id back: a description added after it, by the same id, is
/// another, and so is one the user has reworded.
#[test]
fn issue_1750_a_description_given_the_same_id_after_an_undo_is_another() {
    for command in [sets(4), removes(4)] {
        for undone in [true, false] {
            let mut core = described();
            done(core.add_description("G1", "Mine", "en"));
            let key = |core: &Core| -> String {
                let keys = core.element("G1").expect("G1").further_description_keys;
                keys[3].clone()
            };
            let before = key(&core);
            let (id, _) = propose(&mut core, &json!([command]), None);
            if undone {
                done(core.undo());
                done(core.add_description("G1", "Another", "en"));
            } else {
                done(core.set_description_text("G1", &before, "Another", "en"));
            }
            assert_eq!(key(&core), before, "setup: the same id");
            assert_eq!(
                not_made(&mut core, &id),
                ("AF-REVIEW-031".to_owned(), vec![id.clone(), "1".to_owned()])
            );
            assert_eq!(descriptions(&core)[3], "Another");
        }
    }
}

/// The one it adds itself is told from the user's, given its id since.
#[test]
fn issue_1750_a_description_it_adds_is_not_the_users_that_got_its_id() {
    let mut core = described();
    let added = json!({ "command": "addDescription", "element": "G1", "text": "Fifth",
        "language": "en" });
    let edits = says("G3", "The agent's.")[0].clone();
    let (id, _) = propose(&mut core, &json!([added, removes(4), edits]), None);
    done(core.add_description("G1", "Mine", "en"));
    let refused = not_made(&mut core, &id);
    assert_eq!(refused.0, "AF-REVIEW-031", "{refused:?}");
    assert_eq!(descriptions(&core)[3], "Mine");
}

/// Another that says already what it would set is another all the same.
#[test]
fn issue_1750_another_that_says_the_same_already_is_another() {
    let mut core = described();
    let mut same = sets(2);
    same["text"] = json!("Fourth");
    let edits = says("G3", "The agent's.")[0].clone();
    let (id, _) = propose(&mut core, &json!([same, edits]), None);
    remove_first_description(&mut core);
    assert_eq!(
        not_made(&mut core, &id),
        ("AF-REVIEW-031".to_owned(), vec![id.clone(), "1".to_owned()])
    );
}

/// A Goal under G3 with two further descriptions, "One" and "Two".
fn described_goal() -> Value {
    let mut commands = goal("G3", "The first's.");
    let list = commands.as_array_mut().expect("a list");
    for text in ["One", "Two"] {
        list.push(
            json!({ "command": "addDescription", "element": "$g", "text": text,
            "language": "en" }),
        );
    }
    commands
}

fn rewords(element: &str) -> Value {
    json!([{ "command": "setDescriptionText", "element": element, "index": 1, "text": "Reworded",
        "language": "en" }])
}

fn further(core: &Core, id: &str) -> Vec<String> {
    let element = core.element(id).expect("the element");
    let texts = element.further_descriptions.into_iter();
    texts.map(|each| each.values[0].text.clone()).collect()
}

/// Built on one the user edits elsewhere, a description that one makes is
/// the same; edited or removed there, it is another. Also where that one's
/// elements have got other ids since, and where the agent built it while
/// the user had that one open.
#[test]
fn issue_1750_a_description_the_one_it_is_built_on_makes_is_the_same_while_unchanged() {
    for while_open in [false, true] {
        for (edit, renumbered) in [
            ("statement", false),
            ("statement", true),
            ("description", false),
            ("removed", false),
        ] {
            let mut core = opened("oasc-ja");
            let (another, same) = propose(&mut core, &goal("G3", "Another's."), None);
            let (first, made) = propose(&mut core, &described_goal(), None);
            assert_eq!(made, same, "setup: both make the same id");
            if while_open {
                done(core.open_proposal(&first));
            }
            let (second, _) = propose(&mut core, &rewords(&made), Some(&first));
            if !while_open {
                done(core.open_proposal(&first));
            }
            let key = core
                .element(&made)
                .expect("made")
                .further_description_keys
                .remove(0);
            match edit {
                "statement" => {
                    done(core.set_text(&made, TextField::Statement, "A typo less."));
                }
                "description" => {
                    done(core.set_description_text(&made, &key, "The user's", "en"));
                }
                _ => {
                    done(core.remove_description(&made, &key));
                }
            }
            done(core.close_proposal(AT));
            assert_eq!(held(&core, &second).0, "AF-REVIEW-034");
            if renumbered {
                done(core.accept_proposal(&another, None, None, AT));
            }
            if edit == "statement" {
                made_again(&mut core, &second);
                done(core.accept_chain(&[first.clone(), second], &[None, None], None, AT));
                let now = of(&core, &first).changes[0].created[0].clone();
                assert_eq!(further(&core, &now), ["Reworded", "Two"], "{edit}");
            } else {
                assert_eq!(
                    not_made(&mut core, &second),
                    (
                        "AF-REVIEW-031".to_owned(),
                        vec![second.clone(), "1".to_owned()]
                    ),
                    "{edit}"
                );
            }
        }
    }
}

/// Opened again, the one it is built on gives its elements other ids: the
/// description is compared, not the element it is of.
#[test]
fn issue_1750_a_description_is_compared_not_the_element_it_is_of() {
    let mut core = opened("oasc-ja");
    let (first, made) = propose(&mut core, &described_goal(), None);
    let (second, _) = propose(&mut core, &rewords(&made), Some(&first));
    let rejected = core.reject_proposal(&first, None, None, AT);
    assert!(
        matches!(rejected, ReviewResult::Done { .. }),
        "{rejected:?}"
    );
    let opened = core.reopen_proposal(&first);
    assert!(matches!(opened, ReviewResult::Done { .. }), "{opened:?}");
    let now = of(&core, &second);
    assert_eq!(now.state, ProposalState::Current, "{:?}", now.held);
    done(core.accept_chain(&[first.clone(), second], &[None, None], None, AT));
    let now = of(&core, &first).changes[0].created[0].clone();
    assert_eq!(further(&core, &now), ["Reworded", "Two"]);
}

/// While it waits to be made again, the text is what it was made on, or not
/// said; and it is read in the interface's language.
#[test]
fn issue_1750_the_text_the_review_says_goes_is_that_one_in_the_interfaces_language() {
    let mut core = described();
    core.rebase_in_slices(true);
    let (first, _) = propose(&mut core, &says("G3", "The first's."), None);
    let (second, _) = propose(&mut core, &json!([removes(1)]), Some(&first));
    let said = |core: &Core, id: &str| of(core, id).changes[0].replaced.clone();
    let was = said(&core, &second).expect("said");
    assert!(was.starts_with("Top-level safety claim"), "{was}");
    remove_first_description(&mut core);
    assert!(of(&core, &second).checking, "setup: it waits");
    assert_eq!(said(&core, &second), Some(was));

    let mut core = described();
    let keys = core.element("G1").expect("G1").further_description_keys;
    done(core.set_description_text("G1", &keys[1], "三つ目", "ja"));
    let (id, _) = propose(&mut core, &json!([removes(2)]), None);
    assert!(core.read_in("ja"));
    assert_eq!(said(&core, &id).as_deref(), Some("Third"));
    assert_eq!(
        of(&core, &id).changes[0].text_languages,
        [Some("en".to_owned())]
    );
}

// ----- #1751 -----

/// The relationship of the lines from S1, one for them all.
const LINE: &str = "I1";

fn text_of(core: &Core, line: &str) -> String {
    let line = core.relationship(line).expect("a line");
    let first = line.description_texts.values.into_iter().next();
    first.map(|value| value.text).unwrap_or_default()
}

#[test]
fn issue_1751_a_lines_description_edited_since_is_not_written_over() {
    let mut core = opened("prechecks");
    done(core.set_text(LINE, TextField::Statement, "Before."));
    let mut commands = goal("S1", "One more part.");
    let described = says(LINE, "The agent's.")[0].clone();
    commands.as_array_mut().expect("a list").push(described);
    let (id, _) = propose(&mut core, &commands, None);
    let (only_adds, _) = propose(&mut core, &goal("S1", "Another part."), None);
    done(core.set_text(LINE, TextField::Statement, "The user's."));
    assert_eq!(
        held(&core, &id),
        (
            "AF-REVIEW-030".to_owned(),
            vec![id.clone(), LINE.to_owned()]
        )
    );
    let accepted = core.accept_proposal(&id, None, None, AT);
    assert!(matches!(accepted, EditResult::Refused { .. }));
    assert_eq!(text_of(&core, LINE), "The user's.");
    // One that adds there and says nothing of the line is current still.
    assert_eq!(of(&core, &only_adds).state, ProposalState::Current);
}

// ----- #1752 -----

#[test]
fn issue_1752_elements_renumbered_twice_keep_their_own_identifiers() {
    let mut core = opened("prechecks");
    let (first, _) = propose(&mut core, &goal("G3", "The first's."), None);
    let (second, _) = propose(&mut core, &goal("G3", "The second's."), None);
    let two = json!([
        { "command": "add", "parent": "G3", "kind": "Goal", "package": null, "as": "a" },
        { "command": "add", "parent": "G3", "kind": "Goal", "package": null, "as": "b" }
    ]);
    let (both, _) = propose(&mut core, &two, None);
    let was = of(&core, &both);
    let made = |proposal: &ReviewProposal| -> Vec<String> {
        let changes = proposal.changes.iter();
        changes.map(|change| change.created[0].clone()).collect()
    };
    done(core.accept_proposal(&first, None, None, AT));
    done(core.accept_proposal(&second, None, None, AT));
    let now = of(&core, &both);
    assert_eq!(now.state, ProposalState::Current, "{now:?}");
    let expected: Vec<(String, String)> = made(&was).into_iter().zip(made(&now)).collect();
    let said: Vec<(String, String)> = now
        .renamed
        .iter()
        .filter(|pair| made(&was).contains(&pair.was))
        .map(|pair| (pair.was.clone(), pair.is.clone()))
        .collect();
    assert_eq!(said, expected);
    // And by the identifiers the user reads: both, each up by the two
    // accepted.
    let number = |identifier: &Option<String>| -> u32 {
        let identifier = identifier.as_deref().expect("an identifier");
        identifier
            .trim_start_matches('G')
            .parse()
            .expect("a number")
    };
    let read: Vec<(String, u32, u32)> = now
        .renamed
        .iter()
        .filter(|pair| pair.was_identifier.is_some() || pair.is_identifier.is_some())
        .map(|pair| {
            let (was, is) = (number(&pair.was_identifier), number(&pair.is_identifier));
            (pair.was.clone(), was, is)
        })
        .collect();
    let first = read[0].1;
    let expected: Vec<(String, u32, u32)> = (first..)
        .zip(made(&was))
        .map(|(number, id)| (id, number, number + 2))
        .collect();
    assert_eq!(read.len(), 2, "{read:?}");
    assert_eq!(read, expected);
}
