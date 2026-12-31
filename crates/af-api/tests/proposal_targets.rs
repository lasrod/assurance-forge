//! A proposal changes what it was made to change, or nothing: the element
//! it names is never another once the proposal it is built on is removed
//! or edited (#1749), nor the description another one of the node (#1750),
//! and a line's description the user edited since is not written over
//! (#1751). Each goes the way an agent and the user go it.

use af_agent::{Answer, Request};
use af_api::contract::{
    AssessGuideline, EditResult, ElementKind, FindingState, OpenResult, ProposalState,
    RecoveryCopy, ReviewProposal, ReviewResult, ReviewScope, ReviewWrite, TextField, WriteResult,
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
        answers: Vec::new(),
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
/// the next one made: the ids a proposal names are given to none.
#[test]
fn issue_1749_what_the_user_took_back_in_the_case_is_not_the_next_one_made() {
    for of_the_line in [false, true] {
        let mut core = opened("prechecks");
        let made = done(core.add(Some("G3"), ElementKind::Goal, core.revision()));
        let named = &made[if of_the_line { 2 } else { 0 }];
        let (built, _) = propose(&mut core, &says(named, "Reworded."), None);
        done(core.undo());
        let next = done(core.add(Some("G3"), ElementKind::Goal, core.revision()));
        assert!(!next.contains(named), "{named} is given again: {next:?}");
        not_made(&mut core, &built);
    }
}

/// Built on the one the user has open, it changes the element, or the line,
/// it was made on: what the user took back there before gives that one's
/// commands no other ids when they are run again on the case.
#[test]
fn issue_1749_built_on_the_open_one_after_an_undo_there_it_changes_what_it_names() {
    let another = json!([{ "command": "add", "parent": "G1", "kind": "Goal", "package": null }]);
    for of_the_line in [false, true] {
        let mut core = opened("prechecks");
        let first = started(&mut core);
        done(core.add(Some("G3"), ElementKind::Goal, core.revision()));
        propose(&mut core, &another, Some(&first));
        done(core.undo());
        let mut made = Vec::new();
        for text in ["A.", "B."] {
            let ids = done(core.add(Some("G3"), ElementKind::Goal, core.revision()));
            done(core.set_text(&ids[0], TextField::Statement, text));
            made.push(ids);
        }
        let named = &made[0][if of_the_line { 2 } else { 0 }];
        let (third, _) = propose(&mut core, &says(named, "The agent's."), Some(&first));
        done(core.close_proposal(AT));
        assert_eq!(of(&core, &third).state, ProposalState::Current);
        done(core.accept_chain(&[first, third], &[None, None], None, AT));

        let goals = [&made[0][0], &made[1][0]].map(|id| statement(&core, id));
        let lines = [&made[0][2], &made[1][2]].map(|id| text_of(&core, id));
        let said = |texts: [&str; 2]| texts.map(|text| Some(text.to_owned()));
        if of_the_line {
            assert_eq!(goals, said(["A.", "B."]));
            assert_eq!(lines, ["The agent's.", ""]);
        } else {
            assert_eq!(goals, said(["The agent's.", "B."]));
            assert_eq!(lines, ["", ""]);
        }
    }
}

/// How a review is read again: not at all, as its report, or in the copy a
/// crash leaves, once the proposal the user had open is closed or before.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Again {
    No,
    Report,
    Recovered,
    RecoveredOpen,
}

/// `core` read again, `again`: the report on the case as it is now.
fn read_again(mut core: Core, name: &str, again: Again) -> Core {
    let mut read = opened(name);
    match again {
        Again::No => return core,
        Again::Report => {
            let WriteResult::Written { xmi, .. } = core.write() else {
                panic!("setup: not written");
            };
            read = opened_from(xmi.as_bytes());
            let ReviewWrite::Written { json, .. } = core.write_review(name, AT) else {
                panic!("setup: not written");
            };
            let opened = read.open_review(json.as_bytes(), AT);
            assert!(
                !matches!(opened, af_api::contract::ReviewOpened::Refused { .. }),
                "{opened:?}"
            );
        }
        Again::Recovered | Again::RecoveredOpen => {
            let RecoveryCopy::Keep { copy, .. } = core.recovery_copy(name, AT) else {
                panic!("setup: no copy");
            };
            done(read.restore(copy.as_bytes()));
        }
    }
    read
}

/// What the user does with what one built on the open proposal names.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Then {
    Undone,
    Deleted,
    TwoUndone,
}

/// The user makes a goal in the proposal open, which one built on it names,
/// takes it back and makes A and B: one built on it then that rewords A
/// rewords A and leaves B, also once the review is read again. That holds
/// while the first names the goal taken back: its id is given to no other.
#[test]
fn issue_1749_what_was_taken_back_keeps_its_id_when_the_review_is_read_again() {
    let mut wrong = Vec::new();
    for then in [Then::Undone, Then::Deleted, Then::TwoUndone] {
        for adds in [false, true] {
            for gone in ["kept", "removed", "rejected"] {
                for again in [
                    Again::No,
                    Again::Report,
                    Again::Recovered,
                    Again::RecoveredOpen,
                ] {
                    // Nothing names the goal taken back any more: #1782.
                    if gone == "removed" && again != Again::No && then != Then::Deleted {
                        continue;
                    }
                    let found = after_taking_back(then, adds, gone, again);
                    if let Err(found) = found {
                        wrong.push(format!("{then:?}, adds {adds}, {gone}, {again:?}: {found}"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Runs one history of the test above; what A and B say where that is not
/// what they should, before P1 and the one that rewords A are accepted or
/// after.
fn after_taking_back(then: Then, adds: bool, gone: &str, again: Again) -> Result<(), String> {
    let mut core = opened("prechecks");
    let first = started(&mut core);
    let add = |core: &mut Core, text: &str| {
        let ids = done(core.add(Some("G3"), ElementKind::Goal, core.revision()));
        done(core.set_text(&ids[0], TextField::Statement, text));
        ids[0].clone()
    };
    let mut taken_back = add(&mut core, "Taken back.");
    if then == Then::TwoUndone {
        taken_back = add(&mut core, "Taken back too.");
    }
    let commands = if adds {
        goal(&taken_back, "Under it.")
    } else {
        says(&taken_back, "Reworded.")
    };
    let (second, _) = propose(&mut core, &commands, Some(&first));
    let undone = match then {
        Then::Undone => 2,
        Then::TwoUndone => 4,
        Then::Deleted => 0,
    };
    for _ in 0..undone {
        done(core.undo());
    }
    if then == Then::Deleted {
        done(core.remove(&taken_back, core.revision()));
    }
    let (a, b) = (add(&mut core, "A."), add(&mut core, "B."));
    let (third, _) = propose(&mut core, &says(&a, "The agent's."), Some(&first));
    if again == Again::RecoveredOpen {
        core = read_again(core, "prechecks", again);
    } else {
        done(core.close_proposal(AT));
    }
    if gone == "removed" {
        done(core.remove_proposal(&second, AT));
    } else if gone == "rejected" {
        let rejected = core.reject_proposal(&second, None, None, AT);
        assert!(
            matches!(rejected, ReviewResult::Done { .. }),
            "{rejected:?}"
        );
    }
    if again != Again::RecoveredOpen {
        core = read_again(core, "prechecks", again);
    }
    let say = |core: &Core, expected: [&str; 2]| {
        let found = [&a, &b].map(|id| statement(core, id));
        let same = found.iter().map(Option::as_deref).eq(expected.map(Some));
        if same {
            Ok(())
        } else {
            Err(format!("{found:?}"))
        }
    };
    done(core.open_proposal(&first));
    say(&core, ["A.", "B."])?;
    done(core.close_proposal(AT));
    assert_eq!(of(&core, &third).state, ProposalState::Current);
    done(core.accept_chain(&[first, third], &[None, None], None, AT));
    say(&core, ["The agent's.", "B."])
}

/// What stands in for the element a stale proposal makes says nothing of
/// the id it had, which another has since: taken back, that one's id is
/// given to no other while a proposal, or a finding, names it.
#[test]
fn issue_1749_a_stale_one_does_not_give_away_the_id_its_own_had() {
    for by_a_finding in [false, true] {
        let mut core = opened("prechecks");
        let (first, same) = propose(&mut core, &goal("G3", "The first's."), None);
        let (second, made) = propose(&mut core, &goal("G3", "The second's."), None);
        assert_eq!(made, same, "setup: both make the same id");
        let (third, own) = propose(&mut core, &goal(&made, "Under it."), Some(&second));
        done(core.open_proposal(&second));
        done(core.set_text(&made, TextField::Statement, "Edited."));
        done(core.close_proposal(AT));
        assert_eq!(held(&core, &third).0, "AF-REVIEW-034");
        done(core.accept_proposal(&first, None, None, AT));
        done(core.accept_proposal(&second, None, None, AT));
        assert_eq!(statement(&core, &own).as_deref(), Some("Edited."), "setup");
        let mut fourth = None;
        if by_a_finding {
            let guidelines: Vec<String> = vec!["CL.1".to_owned()];
            let filed = core.file_finding(&own, &guidelines, "Vague.", None, None, AT);
            assert!(matches!(filed, ReviewResult::Done { .. }), "{filed:?}");
        } else {
            fourth = Some(propose(&mut core, &says(&own, "The agent's."), None).0);
        }
        done(core.undo());
        let users = done(core.add(Some("G3"), ElementKind::Goal, core.revision()));
        done(core.set_text(&users[0], TextField::Statement, "The user's."));
        assert_ne!(users[0], own, "by a finding: {by_a_finding}");
        if let Some(fourth) = fourth {
            assert_eq!(not_made(&mut core, &fourth).0, "AF-REVIEW-014");
        }
        assert_eq!(statement(&core, &users[0]).as_deref(), Some("The user's."));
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
    // The same case in a Japanese interface.
    let WriteResult::Written { xmi, .. } = core.write() else {
        panic!("setup: not written");
    };
    let mut core = Core::without_fonts(Style::default(), "ja");
    assert!(
        matches!(core.open(xmi.as_bytes()), OpenResult::Opened { .. }),
        "setup"
    );
    let (id, _) = propose(&mut core, &json!([removes(2)]), None);
    assert_eq!(said(&core, &id).as_deref(), Some("三つ目"));
    assert_eq!(
        of(&core, &id).changes[0].text_languages,
        [Some("ja".to_owned())]
    );
}

/// One it adds itself is told from the user's, which said the same and whose
/// id it gets once the user took that one back.
#[test]
fn issue_1750_a_description_it_adds_itself_is_not_the_users_taken_back() {
    let mut core = described();
    done(core.add_description("G1", "Mine", "en"));
    let added = json!({ "command": "addDescription", "element": "G1", "text": "Mine",
        "language": "en" });
    let edits = says("G3", "The agent's.")[0].clone();
    let (id, _) = propose(&mut core, &json!([added, removes(4), edits]), None);
    done(core.undo());
    assert_eq!(
        not_made(&mut core, &id),
        ("AF-REVIEW-031".to_owned(), vec![id.clone(), "2".to_owned()])
    );
}

fn the_users_with_the_id_of_its_own_stays(command: &Value) {
    let added = json!({ "command": "addDescription", "element": "G1", "text": "Its own",
        "language": "en" });
    let mut core = described();
    let edits = says("G3", "The agent's.")[0].clone();
    let (alone, _) = propose(&mut core, &json!([added, command, edits]), None);
    let (first, _) = propose(&mut core, &json!([added]), None);
    let (second, _) = propose(&mut core, &json!([command]), Some(&first));
    done(core.add_description("G1", "The user's", "en"));
    made_again(&mut core, &first);
    for (id, place) in [(&alone, "2"), (&second, "1")] {
        assert_eq!(
            not_made(&mut core, id),
            (
                "AF-REVIEW-031".to_owned(),
                vec![id.clone(), place.to_owned()]
            )
        );
    }
    assert_eq!(descriptions(&core)[3], "The user's");
}

/// One the user adds gets the id of the one it added itself, which then gets
/// another: the user's is not written over, by it or by one built on it.
#[test]
fn issue_1750_the_users_with_the_id_of_its_own_is_not_written_over() {
    the_users_with_the_id_of_its_own_stays(&sets(4));
}

/// One the user adds gets the id of the one it added itself, which then gets
/// another: the user's is not removed, by it or by one built on it.
#[test]
fn issue_1750_the_users_with_the_id_of_its_own_is_not_removed() {
    the_users_with_the_id_of_its_own_stays(&removes(4));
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
    // The identifiers its two goals have, as the proposal shows them.
    let identifiers = |core: &mut Core, ids: Vec<String>| -> Vec<Option<String>> {
        done(core.open_proposal(&both));
        let shown = ids
            .iter()
            .map(|id| Some(core.element(id).expect("made").identifier))
            .collect();
        done(core.close_proposal(AT));
        shown
    };
    let first_had = identifiers(&mut core, made(&was));
    done(core.accept_proposal(&first, None, None, AT));
    done(core.accept_proposal(&second, None, None, AT));
    let now = of(&core, &both);
    let have = identifiers(&mut core, made(&now));
    assert_eq!(now.state, ProposalState::Current, "{now:?}");
    let expected: Vec<(String, String)> = made(&was).into_iter().zip(made(&now)).collect();
    let said: Vec<(String, String)> = now
        .renamed
        .iter()
        .filter(|pair| made(&was).contains(&pair.was))
        .map(|pair| (pair.was.clone(), pair.is.clone()))
        .collect();
    assert_eq!(said, expected);
    // And by the identifiers the user reads, which an agent is told too.
    assert_ne!(first_had, have, "setup: renumbered");
    let expected: Vec<_> = made(&was)
        .into_iter()
        .zip(made(&now))
        .zip(first_had.into_iter().zip(have))
        .collect();
    let read: Vec<_> = now
        .renamed
        .iter()
        .filter(|pair| pair.was_identifier.is_some() || pair.is_identifier.is_some())
        .map(|pair| {
            let ids = (pair.was.clone(), pair.is.clone());
            (
                ids,
                (pair.was_identifier.clone(), pair.is_identifier.clone()),
            )
        })
        .collect();
    assert_eq!(read, expected);
    let told = match core.answer(Request::Review(Default::default()), context()) {
        Ok(Answer::Review(review)) => review.proposals,
        other => panic!("{other:?}"),
    };
    let told = told.iter().find(|each| each.id == both).expect("told");
    let told: Vec<_> = told
        .renamed
        .iter()
        .filter(|pair| pair.was_identifier.is_some() || pair.is_identifier.is_some())
        .map(|pair| {
            let ids = (pair.was.clone(), pair.is.clone());
            (
                ids,
                (pair.was_identifier.clone(), pair.is_identifier.clone()),
            )
        })
        .collect();
    assert_eq!(told, expected);
}

// ----- #1782 -----

/// How the user makes a goal, takes it back and makes another that gets its
/// SACM id: as a Strategy's first Goal, which takes the Strategy's
/// placeholder (W3), or while an outdated proposal's own goal has the id.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Given {
    AsPlaceholder,
    ByAStaleOne,
}

/// The parent under which every goal made next gets one id, by `given`, and
/// the goal the user made there, not taken back yet.
fn given_again(core: &mut Core, given: Given) -> (String, String) {
    let parent = match given {
        Given::AsPlaceholder => {
            done(core.add(Some("G3"), ElementKind::Strategy, core.revision()))[0].clone()
        }
        Given::ByAStaleOne => {
            let mut commands = says("G2", "The agent's.");
            let adds = goal("G3", "Its own.");
            if let (Some(commands), Some(adds)) = (commands.as_array_mut(), adds.as_array()) {
                commands.extend(adds.iter().cloned());
            }
            let (stale, _) = propose(core, &commands, None);
            done(core.set_text("G2", TextField::Statement, "The user's."));
            assert_eq!(of(core, &stale).state, ProposalState::Stale, "setup");
            "G3".to_owned()
        }
    };
    let made = another(core, &parent);
    (parent, made)
}

/// A goal the user makes under `parent`, with no text: its id.
fn another(core: &mut Core, parent: &str) -> String {
    let made = core.add(Some(parent), ElementKind::Goal, core.revision());
    match made {
        EditResult::Applied {
            element: Some(element),
            ..
        } => element,
        other => panic!("{other:?}"),
    }
}

/// Undone and another made with its id, the goal a proposal rewords is not
/// that one: the proposal is outdated, and Make again and accept are
/// refused. Until then it can be redone, and the proposal is current again.
#[test]
fn issue_1782_a_proposal_never_changes_the_next_goal_given_the_id() {
    for given in [Given::AsPlaceholder, Given::ByAStaleOne] {
        let mut core = opened("prechecks");
        let (parent, named) = given_again(&mut core, given);
        let (rewords, _) = propose(&mut core, &says(&named, "The agent's."), None);
        let (built, _) = propose(&mut core, &goal(&named, "Under it."), Some(&rewords));
        let (on_it, _) = propose(&mut core, &goal("G1", "Elsewhere."), Some(&rewords));
        done(core.undo());
        assert_eq!(
            of(&core, &rewords).state,
            ProposalState::Stale,
            "{given:?}: undone"
        );
        done(core.redo());
        assert_eq!(
            of(&core, &rewords).state,
            ProposalState::Current,
            "{given:?}: redone"
        );
        done(core.undo());
        assert_eq!(another(&mut core, &parent), named, "{given:?}: setup");
        assert_eq!(held(&core, &rewords).0, "AF-REVIEW-014", "{given:?}");
        assert_eq!(held(&core, &built).0, "AF-REVIEW-014", "{given:?}");
        assert_eq!(held(&core, &on_it).0, "AF-REVIEW-033", "{given:?}");
        assert_eq!(not_made(&mut core, &rewords).0, "AF-REVIEW-014");
        assert_eq!(statement(&core, &named), None, "{given:?}");
    }
}

/// Accepted at once, without Make again first, it is refused too, alone and
/// with one built on it: each on a history of its own.
#[test]
fn issue_1782_nor_is_it_accepted_at_once() {
    for given in [Given::AsPlaceholder, Given::ByAStaleOne] {
        for chain in [false, true] {
            let mut core = opened("prechecks");
            let (parent, named) = given_again(&mut core, given);
            let (rewords, _) = propose(&mut core, &says(&named, "The agent's."), None);
            let (built, _) = propose(&mut core, &goal(&named, "Under it."), Some(&rewords));
            done(core.undo());
            assert_eq!(another(&mut core, &parent), named, "{given:?}: setup");
            let accepted = if chain {
                core.accept_chain(&[rewords, built], &[None, None], None, AT)
            } else {
                core.accept_proposal(&rewords, None, None, AT)
            };
            assert!(
                matches!(&accepted, EditResult::Refused { code } if code == "AF-REVIEW-013"),
                "{given:?}, {chain}: {accepted:?}"
            );
            assert!(core.element(&named).is_some(), "{given:?}, {chain}");
            assert_eq!(statement(&core, &named), None, "{given:?}, {chain}");
        }
    }
}

/// So is one rejected, once opened again.
#[test]
fn issue_1782_nor_does_a_rejected_one_opened_again() {
    for given in [Given::AsPlaceholder, Given::ByAStaleOne] {
        let mut core = opened("prechecks");
        let (parent, named) = given_again(&mut core, given);
        let (rewords, _) = propose(&mut core, &says(&named, "The agent's."), None);
        let rejected = core.reject_proposal(&rewords, None, None, AT);
        assert!(
            matches!(rejected, ReviewResult::Done { .. }),
            "{rejected:?}"
        );
        done(core.undo());
        assert_eq!(another(&mut core, &parent), named, "{given:?}: setup");
        let opened = core.reopen_proposal(&rewords);
        assert!(matches!(opened, ReviewResult::Done { .. }), "{opened:?}");
        assert_eq!(not_made(&mut core, &rewords).0, "AF-REVIEW-014");
    }
}

/// The nodes and the report the review says something of, as its report
/// holds them: a finding, a request, both kinds of mark, an assessment and a
/// decision, if it was made.
fn told_of(core: &Core) -> [Value; 6] {
    let ReviewWrite::Written { json, .. } = core.write_review("prechecks", AT) else {
        panic!("not written");
    };
    let file: Value = serde_json::from_str(&json).expect("the report");
    [
        file["findings"][0]["node"].clone(),
        file["requests"][0]["nodes"][0].clone(),
        file["marks"][0]["node"].clone(),
        file["challenged"][0]["node"].clone(),
        file["assessments"][0]["node"].clone(),
        file["decisions"][0]["report"].clone(),
    ]
}

fn reviewed(result: ReviewResult) {
    assert!(matches!(result, ReviewResult::Done { .. }), "{result:?}");
}

/// A pass's id and its guidelines.
type Pass = (String, Vec<String>);

/// The passes of a claim's review: the one that judges CL.1, and the others.
fn claim_passes() -> (Pass, Vec<Pass>) {
    let catalogue = af_sccg::built_in().expect("setup");
    let profile = (catalogue.review_profiles.iter()).find(|each| each.id == "claim_review");
    let passes = profile.expect("setup").review_passes.iter();
    let passes = passes.map(|pass| (pass.id.clone(), pass.guideline_ids.clone()));
    let (mut judges, others): (Vec<_>, Vec<_>) =
        passes.partition(|(_, guidelines)| guidelines.iter().any(|id| id == "CL.1"));
    (judges.remove(0), others)
}

/// Everything a review can say of `node`: see [`told_of`]. With `decide`, a
/// decision too, which keeps its id from any other but a placeholder's Goal.
fn say_all_of(core: &mut Core, node: &str, decide: bool) {
    // Two passes other than the finding's.
    let (_, passes) = claim_passes();
    reviewed(core.mark_nothing_found(node, Some(&passes[0].0), None, AT));
    reviewed(core.mark_challenged(node, None, AT));
    let judged = AssessGuideline {
        guideline: passes[1].1[0].clone(),
        code: "no_finding".to_owned(),
        package: None,
        reason: None,
    };
    reviewed(core.assess(node, &[judged], None, AT));
    reviewed(core.file_finding(node, &["CL.1".to_owned()], "Vague.", None, None, AT));
    reviewed(core.ask_review(ReviewScope::Element, vec![node.to_owned()], None, AT));
    if !decide {
        return;
    }
    // A decision on it as if it were a report, which the interface makes of
    // evidence only: read from a file.
    let ReviewWrite::Written { json, .. } = core.write_review("prechecks", AT) else {
        panic!("setup: not written");
    };
    let mut file: Value = serde_json::from_str(&json).expect("setup");
    file["decisions"] = json!([{ "report": node, "name": null, "version": null,
        "verdict": "stillValid", "reason": "Why.", "by": null, "at": AT, "change": "4.3",
        "about": [{ "key": "unit", "name": null, "examined": ["4.2"], "now": "4.3" }] }]);
    let opened = core.open_review(file.to_string().as_bytes(), AT);
    assert!(
        !matches!(opened, af_api::contract::ReviewOpened::Refused { .. }),
        "setup: {opened:?}"
    );
}

/// What the review says of the goal undone is of no element of the case,
/// not of the next given its id, also once the review is read again on the
/// case that holds that one.
#[test]
fn issue_1782_what_is_said_of_an_undone_goal_is_not_said_of_the_next() {
    for given in [Given::AsPlaceholder, Given::ByAStaleOne] {
        for again in [Again::No, Again::Report, Again::Recovered] {
            let mut core = opened("prechecks");
            let (parent, named) = given_again(&mut core, given);
            let decide = given == Given::AsPlaceholder;
            say_all_of(&mut core, &named, decide);
            let all_of = |node: &str| {
                let decided = if decide { json!(node) } else { Value::Null };
                let node = json!(node);
                [
                    node.clone(),
                    node.clone(),
                    node.clone(),
                    node.clone(),
                    node,
                    decided,
                ]
            };
            assert_eq!(told_of(&core), all_of(&named), "setup");
            done(core.undo());
            done(core.redo());
            let state = |core: &Core| core.review().expect("review").findings[0].state.clone();
            assert_eq!(state(&core), FindingState::Current, "{given:?}: redone");
            done(core.undo());
            assert_eq!(another(&mut core, &parent), named, "{given:?}: setup");
            let core = read_again(core, "prechecks", again);
            assert!(
                core.element(&named).is_some(),
                "{given:?}, {again:?}: setup"
            );
            assert_eq!(state(&core), FindingState::Orphaned, "{given:?}, {again:?}");
            let node = core.review().expect("review").findings.remove(0).node;
            assert_ne!(node.id, named, "{given:?}, {again:?}");
            assert_eq!(told_of(&core), all_of(&node.id), "{again:?}");
            // It is shown as it was called.
            assert_eq!(node.identifier.as_deref(), Some(named.as_str()));
        }
    }
}

/// Also where an older state, before a recovery copy was restored, holds an
/// element by that id: what counts is the state the command was made on.
#[test]
fn issue_1782_an_older_goal_with_the_id_hides_nothing() {
    let mut core = opened("prechecks");
    let (parent, named) = given_again(&mut core, Given::AsPlaceholder);
    let WriteResult::Written { xmi, .. } = core.write() else {
        panic!("setup: not written");
    };
    done(core.undo());
    let RecoveryCopy::Keep { copy, .. } = core.recovery_copy("prechecks", AT) else {
        panic!("setup: no copy");
    };
    let mut core = opened_from(xmi.as_bytes());
    assert!(core.element(&named).is_some(), "setup");
    done(core.restore(copy.as_bytes()));
    assert_eq!(another(&mut core, &parent), named, "setup");
    let (rewords, _) = propose(&mut core, &says(&named, "The agent's."), None);
    reviewed(core.file_finding(&named, &["CL.1".to_owned()], "Vague.", None, None, AT));
    done(core.undo());
    assert_eq!(another(&mut core, &parent), named, "setup");
    assert_eq!(not_made(&mut core, &rewords).0, "AF-REVIEW-014");
    let state = core.review().expect("review").findings[0].state.clone();
    assert_eq!(state, FindingState::Orphaned);
}

/// Nor is it said of an element the file holds by the very mark.
#[test]
fn issue_1782_what_stands_for_an_undone_goal_names_nothing_in_the_file() {
    let setup = |marked: Option<&str>| {
        let xmi = std::fs::read_to_string(format!(
            "{}/../../testdata/sacm/prechecks.sacm.xmi",
            env!("CARGO_MANIFEST_DIR")
        ))
        .expect("setup");
        let xmi = marked.map_or(xmi.clone(), |marked| {
            xmi.replace(r#""G4""#, &format!(r#""{marked}""#))
        });
        let mut core = opened_from(xmi.as_bytes());
        let (parent, named) = given_again(&mut core, Given::AsPlaceholder);
        (core, parent, named)
    };
    let marked = format!("{}!gone1", setup(None).2);
    let (mut core, parent, named) = setup(Some(&marked));
    assert_eq!(marked, format!("{named}!gone1"), "setup");
    assert!(
        core.element(&marked).is_some(),
        "setup: the element is read"
    );
    reviewed(core.file_finding(&named, &["CL.1".to_owned()], "Vague.", None, None, AT));
    done(core.undo());
    assert_eq!(another(&mut core, &parent), named, "setup");
    let finding = core.review().expect("review").findings.remove(0);
    assert_ne!(finding.node.id, marked);
    assert_eq!(finding.state, FindingState::Orphaned);
}

fn asked(core: &mut Core, request: Request) -> Result<Answer, String> {
    core.answer(request, context())
        .map_err(|refused| refused.code)
}

fn packet(node: &str) -> Request {
    Request::ReviewPacket(af_agent::PacketRequest {
        node: node.to_owned(),
        intent: None,
        pass: None,
        passes_only: None,
    })
}

/// An agent still withdraws what it filed on the goal undone, and a review
/// the user cancelled on that goal stops none of the next.
#[test]
fn issue_1782_an_agents_session_follows_what_it_filed() {
    let mut core = opened("prechecks");
    let (parent, named) = given_again(&mut core, Given::AsPlaceholder);
    let packet_ref = match asked(&mut core, packet(&named)) {
        Ok(Answer::Packet(packet)) => packet.packet_ref,
        other => panic!("{other:?}"),
    };
    let filed = asked(
        &mut core,
        Request::FileFinding(af_agent::FileFinding {
            packet: packet_ref,
            pass: Some(claim_passes().0.0),
            guideline: "CL.1".to_owned(),
            problem: "Vague.".to_owned(),
            repair: None,
            reviewer: None,
            doubt: None,
        }),
    );
    assert!(matches!(filed, Ok(Answer::Filed(_))), "{filed:?}");
    done(core.undo());
    assert_eq!(another(&mut core, &parent), named, "setup");
    // What the review of the goal undone was given is not the next one's.
    let given = core.review().and_then(|review| review.snapshots);
    let given = given.unwrap_or_default();
    assert_eq!(given.len(), 1, "setup");
    assert_ne!(given[0].node, named);
    let finding = core
        .review()
        .map(|review| review.findings[0].node.id.clone());
    assert_eq!(Some(given[0].node.clone()), finding);
    // The user does something in the review: what each session filed is
    // compared with it then.
    reviewed(core.file_finding("G1", &["CL.1".to_owned()], "Vague.", None, None, AT));
    let withdrawn = asked(
        &mut core,
        Request::WithdrawFinding(af_agent::WithdrawFinding {
            finding: "F1".to_owned(),
        }),
    );
    assert!(matches!(withdrawn, Ok(Answer::Filed(_))), "{withdrawn:?}");

    reviewed(core.ask_review(ReviewScope::Element, vec![named.clone()], None, AT));
    reviewed(core.withdraw_review_request("R1", AT + 1.0));
    assert_eq!(
        asked(&mut core, packet(&named)).err().as_deref(),
        Some("AF-MCP-024")
    );
    done(core.undo());
    assert_eq!(another(&mut core, &parent), named, "setup");
    let next = asked(&mut core, packet(&named));
    assert!(matches!(next, Ok(Answer::Packet(_))), "{next:?}");
}

/// What a proposal names that the one it is built on makes stays named when
/// that one is accepted: the goal it made is born then, and is that goal.
#[test]
fn issue_1782_what_an_accept_makes_is_what_those_built_on_it_name() {
    let mut core = opened("prechecks");
    let strategy = done(core.add(Some("G3"), ElementKind::Strategy, core.revision()))[0].clone();
    for parent in ["G3", strategy.as_str()] {
        let (first, made) = propose(&mut core, &goal(parent, "The first's."), None);
        let (second, _) = propose(&mut core, &says(&made, "Reworded."), Some(&first));
        let (third, _) = propose(&mut core, &goal(&made, "Under it."), Some(&second));
        done(core.accept_proposal(&first, None, None, AT));
        assert_eq!(of(&core, &second).state, ProposalState::Current, "{parent}");
        assert_eq!(of(&core, &third).state, ProposalState::Current, "{parent}");
        done(core.accept_proposal(&second, None, None, AT));
        assert_eq!(statement(&core, &made).as_deref(), Some("Reworded."));
    }
}

/// The accept of the first of a chain undone and another goal made in the
/// Strategy's place.
fn accept_undone(core: &mut Core, strategy: &str, first: &str, made: &str) {
    done(core.accept_proposal(first, None, None, AT));
    done(core.undo());
    assert_eq!(another(core, strategy), made, "setup");
}

/// `chain` accepted, its first a proposal opened again that makes a Goal:
/// that one says `text`, and the user's, `users`, still says nothing.
fn changes_its_own(core: &mut Core, chain: &[&str], users: &str, text: &str) {
    let ids: Vec<String> = chain.iter().map(|&id| id.to_owned()).collect();
    done(core.accept_chain(&ids, &vec![None; ids.len()], None, AT));
    let own = of(core, chain[0]).changes[0].created[0].clone();
    assert_ne!(own, users);
    assert_eq!(statement(core, &own).as_deref(), Some(text));
    assert!(core.element(users).is_some(), "the user's goal stays");
    assert_eq!(statement(core, users), None);
}

/// The accept undone and another goal made in the Strategy's place, one
/// built on the accepted proposal does not change it; the accepted one
/// opened again makes its own goal, and the one built on it changes that.
#[test]
fn issue_1782_built_on_an_undone_accept_it_changes_the_goal_that_one_makes() {
    let mut core = opened("prechecks");
    let strategy = done(core.add(Some("G3"), ElementKind::Strategy, core.revision()))[0].clone();
    let (first, made) = propose(&mut core, &goal(&strategy, "The first's."), None);
    let (second, _) = propose(&mut core, &says(&made, "Reworded."), Some(&first));
    accept_undone(&mut core, &strategy, &first, &made);
    assert_eq!(not_made(&mut core, &second).0, "AF-REVIEW-014");
    reviewed(core.reopen_proposal(&first));
    assert_eq!(of(&core, &second).state, ProposalState::Current);
    changes_its_own(&mut core, &[&first, &second], &made, "Reworded.");
}

/// So does one built on it through another, whether that one needs the
/// first's goal or would stand without it.
#[test]
fn issue_1782_built_on_it_through_another_it_changes_that_goal_too() {
    for needs_it in [true, false] {
        let mut core = opened("prechecks");
        let strategy =
            done(core.add(Some("G3"), ElementKind::Strategy, core.revision()))[0].clone();
        let (first, made) = propose(&mut core, &goal(&strategy, "The first's."), None);
        let commands = if needs_it {
            goal(&made, "Under it.")
        } else {
            says("G1", "Elsewhere.")
        };
        let (second, _) = propose(&mut core, &commands, Some(&first));
        let (third, _) = propose(&mut core, &says(&made, "Reworded."), Some(&second));
        accept_undone(&mut core, &strategy, &first, &made);
        // The one it is built on is said first, where that is outdated too.
        let code = if needs_it {
            "AF-REVIEW-033"
        } else {
            "AF-REVIEW-014"
        };
        assert_eq!(not_made(&mut core, &third).0, code, "{needs_it}");
        reviewed(core.reopen_proposal(&first));
        assert_eq!(
            of(&core, &second).state,
            ProposalState::Current,
            "{needs_it}"
        );
        assert_eq!(
            of(&core, &third).state,
            ProposalState::Current,
            "{needs_it}"
        );
        changes_its_own(&mut core, &[&first, &second, &third], &made, "Reworded.");
    }
}

/// And one outdated when the first was accepted, once it is made again.
#[test]
fn issue_1782_outdated_at_the_accept_it_changes_that_goal_once_made_again() {
    let mut core = opened("prechecks");
    let strategy = done(core.add(Some("G3"), ElementKind::Strategy, core.revision()))[0].clone();
    let (first, made) = propose(&mut core, &goal(&strategy, "The first's."), None);
    let mut commands = says("G2", "The agent's.");
    if let (Some(all), Some(more)) = (commands.as_array_mut(), says(&made, "Reworded.").as_array())
    {
        all.extend(more.iter().cloned());
    }
    let (second, _) = propose(&mut core, &commands, Some(&first));
    done(core.set_text("G2", TextField::Statement, "The user's."));
    assert_eq!(of(&core, &second).state, ProposalState::Stale, "setup");
    accept_undone(&mut core, &strategy, &first, &made);
    assert_eq!(not_made(&mut core, &second).0, "AF-REVIEW-014");
    reviewed(core.reopen_proposal(&first));
    assert_eq!(of(&core, &second).state, ProposalState::Stale);
    made_again(&mut core, &second);
    changes_its_own(&mut core, &[&first, &second], &made, "Reworded.");
}

/// Undo and a fresh Add in the proposal can leave the very same commands.
/// The agent filed its change against the first goal, never the second.
#[test]
fn issue_1782_a_child_of_an_open_proposal_cannot_edit_a_replacement_goal() {
    for strategy in [true, false] {
        let mut core = opened("prechecks");
        let first = started(&mut core);
        let parent = if strategy {
            done(core.add(Some("G3"), ElementKind::Strategy, core.revision()))[0].clone()
        } else {
            "G3".to_owned()
        };
        let original = another(&mut core, &parent);
        let (second, _) = propose(
            &mut core,
            &says(&original, "For the original."),
            Some(&first),
        );
        done(core.undo());
        let replacement = another(&mut core, &parent);
        done(core.close_proposal(AT));
        assert_eq!(original, replacement, "under a strategy: {strategy}");
        assert_eq!(held(&core, &second).0, "AF-REVIEW-014");
        assert_eq!(not_made(&mut core, &second).0, "AF-REVIEW-014");
    }
}

/// Accepted at once, without Make again first, it is refused too, alone and
/// with the one it is built on: each on a history of its own.
#[test]
fn issue_1782_nor_is_a_child_of_an_open_proposal_accepted_at_once() {
    for chain in [false, true] {
        let mut core = opened("prechecks");
        let first = started(&mut core);
        let original = another(&mut core, "G3");
        let (second, _) = propose(
            &mut core,
            &says(&original, "For the original."),
            Some(&first),
        );
        done(core.undo());
        assert_eq!(another(&mut core, "G3"), original, "setup");
        done(core.close_proposal(AT));
        if !chain {
            done(core.accept_chain(std::slice::from_ref(&first), &[None], None, AT));
        }
        let ids = if chain {
            vec![first, second]
        } else {
            vec![second]
        };
        let accepted = core.accept_chain(&ids, &vec![None; ids.len()], None, AT);
        assert!(
            matches!(accepted, EditResult::Refused { .. }),
            "{chain}: {accepted:?}"
        );
        assert_eq!(core.element(&original).is_some(), !chain);
        assert_eq!(statement(&core, &original), None, "{chain}");
    }
}

/// The known limit of PP6: the replacement retires what named the first
/// goal for good, though the replacement is taken back and the first goal
/// is made again by a redo of the case. Nothing is changed by it, and the
/// agent can file it again.
#[test]
fn issue_1782_taking_the_replacement_back_does_not_bring_the_child_back() {
    let mut core = opened("prechecks");
    let parent = done(core.add(Some("G3"), ElementKind::Strategy, core.revision()))[0].clone();
    let original = another(&mut core, &parent);
    let (first, _) = propose(&mut core, &says("G3", "The first's."), None);
    let text = says(&original, "For the original.");
    let (second, _) = propose(&mut core, &text, Some(&first));
    done(core.undo());
    assert!(matches!(
        core.open_proposal(&first),
        EditResult::Shown { .. }
    ));
    assert_eq!(another(&mut core, &parent), original, "setup");
    done(core.undo());
    done(core.close_proposal(AT));
    done(core.redo());
    assert!(core.element(&original).is_some(), "the first goal is back");
    assert_eq!(of(&core, &first).state, ProposalState::Current);
    assert_eq!(not_made(&mut core, &second).0, "AF-REVIEW-014");
    assert_eq!(statement(&core, &original), None);
    let (again, _) = propose(&mut core, &text, Some(&first));
    done(core.accept_chain(&[first, again], &[None, None], None, AT));
    assert_eq!(
        statement(&core, &original).as_deref(),
        Some("For the original.")
    );
}

/// The Strategy and its first Goal both taken back and made again: what is
/// built on the new Goal names it, also once the review is read again.
#[test]
fn issue_1782_a_strategy_and_its_goal_made_again_keep_their_ids_when_read_again() {
    for again in [
        Again::No,
        Again::Report,
        Again::Recovered,
        Again::RecoveredOpen,
    ] {
        let mut core = opened("prechecks");
        let first = started(&mut core);
        let parent = done(core.add(Some("G3"), ElementKind::Strategy, core.revision()))[0].clone();
        let original = another(&mut core, &parent);
        let (second, _) = propose(
            &mut core,
            &says(&original, "For the original."),
            Some(&first),
        );
        done(core.undo());
        done(core.undo());
        let strategy =
            done(core.add(Some("G3"), ElementKind::Strategy, core.revision()))[0].clone();
        assert_eq!(strategy, parent, "{again:?}");
        let next = another(&mut core, &parent);
        assert_eq!(next, original, "{again:?}");
        let (third, _) = propose(&mut core, &says(&next, "For the new goal."), Some(&first));
        if again != Again::RecoveredOpen {
            done(core.close_proposal(AT));
        }
        let mut core = read_again(core, "prechecks", again);
        assert_eq!(not_made(&mut core, &second).0, "AF-REVIEW-014", "{again:?}");
        done(core.accept_chain(&[first, third], &[None, None], None, AT));
        assert_eq!(
            statement(&core, &next).as_deref(),
            Some("For the new goal."),
            "{again:?}"
        );
    }
}

#[test]
fn issue_1782_redo_keeps_the_goal_a_child_of_the_open_proposal_names() {
    let mut core = opened("prechecks");
    let first = started(&mut core);
    let parent = done(core.add(Some("G3"), ElementKind::Strategy, core.revision()))[0].clone();
    let original = another(&mut core, &parent);
    let (second, _) = propose(
        &mut core,
        &says(&original, "For the original."),
        Some(&first),
    );
    done(core.undo());
    done(core.redo());
    done(core.close_proposal(AT));
    done(core.accept_chain(&[first, second], &[None, None], None, AT));
    assert_eq!(
        statement(&core, &original).as_deref(),
        Some("For the original.")
    );
}

/// An agent answered between Undo and Redo: the case is in the proposal's
/// place meanwhile, and the ids Redo brings back are still the proposal's.
#[test]
fn issue_1782_redo_keeps_the_goal_when_an_agent_files_in_between() {
    let mut core = opened("prechecks");
    let first = started(&mut core);
    let parent = done(core.add(Some("G3"), ElementKind::Strategy, core.revision()))[0].clone();
    let original = another(&mut core, &parent);
    let (second, _) = propose(
        &mut core,
        &says(&original, "For the original."),
        Some(&first),
    );
    done(core.undo());
    assert_eq!(core.element(&original), None, "undone");
    let packet = match core.answer(
        Request::ReviewPacket(af_agent::PacketRequest {
            node: "G3".to_owned(),
            pass: None,
            intent: None,
            passes_only: None,
        }),
        context(),
    ) {
        Ok(Answer::Packet(packet)) => packet.packet_ref,
        other => panic!("{other:?}"),
    };
    let ((pass, guidelines), _) = claim_passes();
    let filed = core.answer(
        Request::FileFinding(af_agent::FileFinding {
            packet,
            guideline: guidelines[0].clone(),
            pass: Some(pass),
            problem: "Vague.".to_owned(),
            repair: None,
            reviewer: None,
            doubt: None,
        }),
        context(),
    );
    assert!(matches!(filed, Ok(Answer::Filed(_))), "{filed:?}");
    done(core.redo());
    assert!(core.element(&original).is_some(), "brought back");
    done(core.close_proposal(AT));
    done(core.accept_chain(&[first, second], &[None, None], None, AT));
    assert_eq!(
        statement(&core, &original).as_deref(),
        Some("For the original.")
    );
}

#[test]
fn issue_1782_only_the_earlier_child_loses_the_replaced_goal_even_after_reopening() {
    for again in [
        Again::No,
        Again::Report,
        Again::Recovered,
        Again::RecoveredOpen,
    ] {
        let mut core = opened("prechecks");
        let first = started(&mut core);
        let parent = done(core.add(Some("G3"), ElementKind::Strategy, core.revision()))[0].clone();
        let original = another(&mut core, &parent);
        let (second, _) = propose(
            &mut core,
            &says(&original, "For the original."),
            Some(&first),
        );
        done(core.undo());
        let next = another(&mut core, &parent);
        assert_eq!(original, next);
        let (third, _) = propose(&mut core, &says(&next, "For the new goal."), Some(&first));
        if again != Again::RecoveredOpen {
            done(core.close_proposal(AT));
        }
        let mut core = read_again(core, "prechecks", again);
        not_made(&mut core, &second);
        done(core.accept_chain(&[first, third], &[None, None], None, AT));
        assert_eq!(
            statement(&core, &next).as_deref(),
            Some("For the new goal."),
            "{again:?}"
        );
    }
}

/// A further description is named by its place. Even its SACM id can
/// survive a rewrite or be given to the replacement at the same place.
#[test]
fn issue_1782_a_proposal_cannot_replace_the_users_new_description() {
    for command in [sets(3), removes(3)] {
        for undo in [true, false] {
            let mut core = described();
            let keys = core.element("G1").expect("G1").further_description_keys;
            let (id, _) = propose(&mut core, &json!([command]), None);
            if undo {
                done(core.undo());
                done(core.add_description("G1", "Replacement", "en"));
                let now = core.element("G1").expect("G1").further_description_keys;
                assert_eq!(now, keys, "the replacement has the same id");
            } else {
                done(core.set_description_text("G1", &keys[2], "Replacement", "en"));
            }
            assert_eq!(descriptions(&core)[2], "Replacement");
            assert_eq!(not_made(&mut core, &id).0, "AF-REVIEW-031");
            assert_eq!(descriptions(&core)[2], "Replacement");
        }
    }
}

#[test]
fn issue_1782_a_child_cannot_follow_a_deleted_goal_into_its_replacement() {
    let mut core = opened("prechecks");
    let parent = done(core.add(Some("G3"), ElementKind::Strategy, core.revision()))[0].clone();
    let first = started(&mut core);
    let original = another(&mut core, &parent);
    let (second, _) = propose(
        &mut core,
        &says(&original, "For the original."),
        Some(&first),
    );
    done(core.remove(&original, core.revision()));
    // Its id is kept from the next goal while the proposal names it.
    assert_ne!(another(&mut core, &parent), original);
    done(core.close_proposal(AT));
    not_made(&mut core, &second);
}

#[test]
fn issue_1782_removal_would_also_lose_a_new_translation() {
    let mut core = described();
    let keys = core.element("G1").expect("G1").further_description_keys;
    let (id, _) = propose(&mut core, &json!([removes(2)]), None);
    done(core.set_description_text("G1", &keys[1], "三つ目", "ja"));
    assert_eq!(not_made(&mut core, &id).0, "AF-REVIEW-031");
}

/// Both languages are there when the proposal is made, and only the
/// Japanese changes after: neither text is written over or removed.
#[test]
fn issue_1782_a_changed_translation_is_not_written_over_or_removed() {
    for command in [sets(2), removes(2)] {
        let mut core = described();
        let keys = core.element("G1").expect("G1").further_description_keys;
        done(core.set_description_text("G1", &keys[1], "三つ目", "ja"));
        let (id, _) = propose(&mut core, &json!([command]), None);
        let keys = core.element("G1").expect("G1").further_description_keys;
        done(core.set_description_text("G1", &keys[1], "第三", "ja"));
        assert_eq!(not_made(&mut core, &id).0, "AF-REVIEW-031");
        let element = core.element("G1").expect("G1");
        let mut texts: Vec<_> = element.further_descriptions[1]
            .values
            .iter()
            .map(|value| value.text.clone())
            .collect();
        texts.sort();
        assert_eq!(texts, ["Third", "第三"]);
    }
}
