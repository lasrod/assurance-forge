//! A new pattern an agent proposes (pattern templates plan, T8; TP18 b):
//! its file text filed as a proposal that changes nothing in the case,
//! accepted apart from the proposals of commands, then opened as a new
//! pattern, not saved; kept in the review report and its recovery copy.

use af_agent::{Answer, ProposeRequest, Request};
use af_api::contract::{
    EditResult, OpenResult, RecoveryCopy, ReviewOpened, ReviewResult, ReviewWrite,
};
use af_api::{AgentContext, Core};
use af_layout::Style;

fn testdata(name: &str) -> String {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn context() -> AgentContext<'static> {
    AgentContext {
        answerer: "file-1",
        case: "prechecks.sacm.xmi",
        client: Some("Claude Code"),
        session: "s1",
        at: 1_764_000_000_000.0,
        mode: af_agent::modes::FILE,
    }
}

fn opened() -> Core {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(
            core.open(testdata("prechecks.sacm.xmi").as_bytes()),
            OpenResult::Opened { pattern: None, .. }
        ),
        "setup"
    );
    core
}

fn state(core: &mut Core) -> String {
    let Ok(Answer::Overview(overview)) = core.answer(Request::CaseOverview, context()) else {
        panic!("overview");
    };
    overview.of.state
}

fn new_pattern(core: &mut Core, text: &str, preview: bool) -> Result<Answer, af_agent::Refusal> {
    let state = state(core);
    core.answer(
        Request::Propose(ProposeRequest {
            commands: Vec::new(),
            answers: None,
            state,
            preview: Some(preview),
            reviewer: None,
            after: None,
            new_pattern: Some(text.to_owned()),
            why: None,
        }),
        context(),
    )
}

/// The proposal of `pattern-use.sacm.xmi` filed, by its id.
fn filed(core: &mut Core) -> String {
    match new_pattern(core, &testdata("pattern-use.sacm.xmi"), false) {
        Ok(Answer::Proposed(proposed)) => proposed.proposal.expect("filed"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_new_pattern_is_filed_named_by_what_its_file_says_and_changes_nothing() {
    let mut core = opened();
    let revision = core.revision();
    // Previewed: what the file says of itself, and nothing filed.
    let Ok(Answer::Proposed(preview)) =
        new_pattern(&mut core, &testdata("pattern-use.sacm.xmi"), true)
    else {
        panic!("preview");
    };
    assert!(preview.proposal.is_none());
    assert_eq!(
        preview.pattern.and_then(|pattern| pattern.identifier),
        Some("argument-over-each-command".to_owned())
    );
    assert!(
        core.review()
            .is_none_or(|review| review.proposals.is_empty())
    );
    let id = filed(&mut core);
    assert_eq!(core.revision(), revision);
    let review = core.review().expect("a review");
    let proposal = &review.proposals[0];
    assert_eq!(proposal.id, id);
    assert!(proposal.changes.is_empty());
    let pattern = proposal.pattern.clone().expect("a new pattern");
    assert_eq!(pattern.name.as_deref(), Some("Argument over each command"));
    assert_eq!(
        pattern.identifier.as_deref(),
        Some("argument-over-each-command")
    );
    assert_eq!(pattern.version.as_deref(), Some("1.1"));
    assert!(
        pattern
            .intent
            .is_some_and(|intent| intent.contains("each command"))
    );
    // Never stale: it changes nothing an edit of the case can touch.
    assert!(matches!(
        core.set_text("G1", af_api::contract::TextField::Statement, "Edited."),
        EditResult::Applied { .. }
    ));
    let review = core.review().expect("a review");
    assert_eq!(
        serde_json::to_value(review.proposals[0].state).ok(),
        Some(serde_json::json!("current"))
    );
    // A case is no new pattern, and commands are not carried beside one.
    let refused = new_pattern(&mut core, &testdata("prechecks.sacm.xmi"), false);
    assert!(
        matches!(&refused, Err(refusal) if refusal.code == "AF-EDIT-094"),
        "{refused:?}"
    );
}

#[test]
fn accepted_apart_it_opens_as_a_new_pattern_not_saved() {
    let mut core = opened();
    let id = filed(&mut core);
    // Not a proposal of commands: neither opened as one nor accepted as one,
    // and not opened as a pattern before it is accepted.
    assert!(matches!(
        core.accept_proposal(&id, None, None, 1_764_000_000_001.0),
        EditResult::Refused { code } if code == "AF-REVIEW-041"
    ));
    let revision = core.revision();
    assert!(matches!(
        core.accept_pattern_proposal(&id, None, Some("Ann"), 1_764_000_000_002.0),
        ReviewResult::Done { .. }
    ));
    // The case is as it was; the proposal is accepted, at no revision.
    assert_eq!(core.revision(), revision);
    let review = core.review().expect("a review");
    assert!(
        matches!(
            &review.proposals[0].status,
            af_api::contract::ProposalStatus::Accepted { by: Some(by), revision: None, .. } if by == "Ann"
        ),
        "{:?}",
        review.proposals[0].status
    );
    // Accepted once.
    assert!(matches!(
        core.accept_pattern_proposal(&id, None, None, 1_764_000_000_003.0),
        ReviewResult::Refused { .. }
    ));
    // Opened: the pattern, in place of the case, with no file, its changes
    // not saved.
    let OpenResult::Opened {
        pattern: Some(pattern),
        ..
    } = core.open_proposed_pattern(&id)
    else {
        panic!("not opened as a pattern");
    };
    assert_eq!(
        pattern.identifier.as_deref(),
        Some("argument-over-each-command")
    );
    let history = core.history();
    assert!(history.modified);
    assert!(history.pattern.is_some());
    assert!(core.is_pattern());
    assert!(
        core.review()
            .is_none_or(|review| review.proposals.is_empty())
    );
}

#[test]
fn a_pattern_proposal_not_accepted_or_no_such_proposal_opens_nothing() {
    let mut core = opened();
    let id = filed(&mut core);
    let OpenResult::Refused(refusal) = core.open_proposed_pattern(&id) else {
        panic!("opened before it was accepted");
    };
    assert_eq!(refusal.code, "AF-REVIEW-041");
    // The case is left open, with its review.
    let revision = core.revision();
    assert!(!core.is_pattern());
    assert_eq!(core.review().map(|review| review.proposals.len()), Some(1));
    let OpenResult::Refused(refusal) = core.open_proposed_pattern("P9") else {
        panic!("opened");
    };
    assert_eq!(refusal.code, "AF-REVIEW-041");
    assert_eq!(core.revision(), revision);
    assert!(core.review().is_some());
}

#[test]
fn a_new_pattern_is_made_of_the_case_the_agent_read() {
    let mut core = opened();
    for state in ["", "other.1", "file-1.999"] {
        let refused = core.answer(
            Request::Propose(ProposeRequest {
                commands: Vec::new(),
                answers: None,
                state: state.to_owned(),
                preview: Some(false),
                reviewer: None,
                after: None,
                new_pattern: Some(testdata("pattern-use.sacm.xmi")),
                why: None,
            }),
            context(),
        );
        assert!(
            matches!(&refused, Err(refusal) if refusal.code == "AF-MCP-006"),
            "{state}: {refused:?}"
        );
    }
    assert!(
        core.review()
            .is_none_or(|review| review.proposals.is_empty())
    );
}

#[test]
fn nothing_is_built_on_a_new_pattern() {
    let mut core = opened();
    let id = filed(&mut core);
    let state = state(&mut core);
    let built_on = core.answer(
        Request::Propose(ProposeRequest {
            commands: vec![af_agent::ProposedCommand(
                serde_json::json!({ "command": "setText", "element": "G1", "field": "Statement", "text": "Proposed.", "language": "en" })
                .as_object()
                .cloned()
                .unwrap_or_default(),
            )],
            answers: None,
            state,
            preview: Some(false),
            reviewer: None,
            after: Some(id),
            new_pattern: None,
            why: None,
        }),
        context(),
    );
    assert!(
        matches!(&built_on, Err(refusal) if refusal.code == "AF-REVIEW-041"),
        "{built_on:?}"
    );
}

/// The review as the shell writes it beside the case, as JSON.
fn written(core: &Core) -> serde_json::Value {
    let ReviewWrite::Written { json, .. } =
        core.write_review("prechecks.sacm.xmi", 1_764_000_000_009.0)
    else {
        panic!("not written");
    };
    serde_json::from_str(&json).unwrap_or_else(|error| panic!("{error}"))
}

#[test]
fn the_report_keeps_a_new_pattern_in_version_6_and_an_older_report_is_not_read_with_one() {
    let mut core = opened();
    // With no new pattern, the report is as before: version 5.
    let state = state(&mut core);
    let filed_text = core.answer(
        Request::Propose(ProposeRequest {
            commands: vec![af_agent::ProposedCommand(
                serde_json::json!({ "command": "setText", "element": "G1", "field": "Statement", "text": "Proposed.", "language": "en" })
                .as_object()
                .cloned()
                .unwrap_or_default(),
            )],
            answers: None,
            state,
            preview: Some(false),
            reviewer: None,
            after: None,
            new_pattern: None,
            why: None,
        }),
        context(),
    );
    assert!(filed_text.is_ok(), "{filed_text:?}");
    assert_eq!(written(&core)["version"], 5);
    let id = filed(&mut core);
    let report = written(&core);
    assert_eq!(report["version"], 6);
    let text = testdata("pattern-use.sacm.xmi");
    let kept = report["proposals"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|proposal| proposal["id"] == id.as_str())
        .cloned()
        .unwrap_or_else(|| panic!("{report}"));
    assert_eq!(kept["pattern"].as_str(), Some(text.as_str()));
    // Read back: the same proposal, its text whole.
    let mut again = opened();
    let bytes = serde_json::to_vec(&report).unwrap_or_default();
    assert!(matches!(
        again.open_review(&bytes, 1.0),
        ReviewOpened::Opened { .. }
    ));
    let review = again.review().expect("a review");
    let proposal = review
        .proposals
        .iter()
        .find(|proposal| proposal.id == id)
        .unwrap_or_else(|| panic!("{id}"));
    assert_eq!(
        proposal
            .pattern
            .as_ref()
            .and_then(|pattern| pattern.version.clone()),
        Some("1.1".to_owned())
    );
    // A version 5 report knows no new pattern: refused, not read without it.
    let mut older = report.clone();
    older["version"] = serde_json::json!(5);
    let mut again = opened();
    let bytes = serde_json::to_vec(&older).unwrap_or_default();
    assert!(
        !matches!(again.open_review(&bytes, 1.0), ReviewOpened::Opened { .. }),
        "a version 5 report read with a new pattern"
    );
    // A new pattern with commands, or built on another, is malformed.
    for (field, value) in [
        (
            "commands",
            serde_json::json!([{ "command": "setUndeveloped" }]),
        ),
        ("after", serde_json::json!("P1")),
        ("pattern", serde_json::json!(7)),
    ] {
        let mut malformed = report.clone();
        if let Some(proposals) = malformed["proposals"].as_array_mut() {
            for proposal in proposals
                .iter_mut()
                .filter(|proposal| proposal["id"] == id.as_str())
            {
                proposal[field] = value.clone();
            }
        }
        let mut again = opened();
        let bytes = serde_json::to_vec(&malformed).unwrap_or_default();
        assert!(
            !matches!(again.open_review(&bytes, 1.0), ReviewOpened::Opened { .. }),
            "{field}: read"
        );
    }
}

#[test]
fn the_recovery_copy_keeps_a_new_pattern_in_version_9() {
    let mut core = opened();
    let id = filed(&mut core);
    let RecoveryCopy::Keep { copy, .. } = core.recovery_copy("prechecks.sacm.xmi", 1.0) else {
        panic!("no copy");
    };
    let envelope: serde_json::Value =
        serde_json::from_str(&copy).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(envelope["version"], 9, "{envelope}");
    // A copy of an older version holds no new pattern: not restored, as
    // version 3, of proposals, would be without it.
    let mut older = envelope.clone();
    older["version"] = serde_json::json!(3);
    let mut again = opened();
    assert!(!matches!(
        again.restore(older.to_string().as_bytes()),
        EditResult::Applied { .. } | EditResult::Reviewed { .. }
    ));
    let mut again = opened();
    assert!(matches!(
        again.restore(copy.as_bytes()),
        EditResult::Reviewed { .. }
    ));
    let review = again.review().expect("a review");
    assert!(
        review
            .proposals
            .iter()
            .any(|proposal| proposal.id == id && proposal.pattern.is_some())
    );
}

/// A use of `pattern-use.sacm.xmi` as `propose` takes it: by its text, or
/// by its copy in the case, `copy` and `pattern` left as `with` gives them.
fn a_use(with: serde_json::Value) -> af_agent::ProposedCommand {
    let mut command = serde_json::json!({
        "command": "usePattern", "goal": null, "package": null,
        "values": [{ "token": "{list}", "value": "the shell's command table" }],
        "balls": [
            { "ball": "optional", "element": "A1", "included": true },
            { "ball": "many", "element": "G2",
              "instances": [[{ "token": "{command}", "value": "open_case" }]] }
        ],
        "takeStatement": true, "language": "en"
    });
    for (key, value) in with.as_object().into_iter().flatten() {
        command[key] = value.clone();
    }
    af_agent::ProposedCommand(command.as_object().cloned().unwrap_or_default())
}

fn propose(
    core: &mut Core,
    command: af_agent::ProposedCommand,
) -> Result<Answer, af_agent::Refusal> {
    let state = state(core);
    core.answer(
        Request::Propose(ProposeRequest {
            commands: vec![command],
            answers: None,
            state,
            preview: Some(false),
            reviewer: None,
            after: None,
            new_pattern: None,
            why: None,
        }),
        context(),
    )
}

#[test]
fn a_use_by_copy_is_kept_in_version_6_and_an_older_report_is_not_read_with_one() {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(matches!(
        core.new_case("Shell case", "Main argument"),
        OpenResult::Opened { .. }
    ));
    // A use by text: version 5 still.
    let Ok(Answer::Proposed(first)) = propose(
        &mut core,
        a_use(serde_json::json!({ "pattern": testdata("pattern-use.sacm.xmi") })),
    ) else {
        panic!("a use by text");
    };
    let first = first.proposal.expect("filed");
    assert_eq!(written(&core)["version"], 5);
    assert!(matches!(
        core.accept_proposal(&first, None, None, 1_764_000_000_001.0),
        EditResult::Applied { .. }
    ));
    let Ok(Answer::Patterns(patterns)) = core.answer(Request::Patterns, context()) else {
        panic!("patterns");
    };
    let copy = patterns.in_case[0].copy.clone().expect("a copy");
    // Named as nothing, the other is the same use: by its copy, `pattern`
    // empty; by its text, `copy` null.
    let by_copy = propose(
        &mut core,
        a_use(serde_json::json!({ "copy": copy, "pattern": "" })),
    );
    assert!(matches!(&by_copy, Ok(Answer::Proposed(_))), "{by_copy:?}");
    let by_text = propose(
        &mut core,
        a_use(serde_json::json!({ "pattern": testdata("pattern-use.sacm.xmi"), "copy": null })),
    );
    assert!(matches!(&by_text, Ok(Answer::Proposed(_))), "{by_text:?}");
    // A use by copy is what a build before T8 cannot read: version 6.
    let report = written(&core);
    assert_eq!(report["version"], 6, "{report}");
    let commands: Vec<&serde_json::Value> = report["proposals"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|proposal| proposal["commands"].as_array())
        .flatten()
        .collect();
    assert_eq!(
        commands
            .iter()
            .filter(|command| command.get("copy").is_some())
            .count(),
        1
    );
    // Read back whole; and refused as version 5.
    let bytes = serde_json::to_vec(&report).unwrap_or_default();
    let mut older = report.clone();
    older["version"] = serde_json::json!(5);
    let older = serde_json::to_vec(&older).unwrap_or_default();
    // The report is of the case with the use accepted: read against it.
    let ReviewOpened::Opened { .. } = core.open_review(&bytes, 2.0) else {
        panic!("not read back");
    };
    assert!(
        !matches!(core.open_review(&older, 3.0), ReviewOpened::Opened { .. }),
        "a version 5 report read with a use by copy"
    );
}
