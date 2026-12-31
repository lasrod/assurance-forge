//! What the core keeps between two reads, and what it refuses to write.

use super::*;
use crate::contract::OpenResult;
use crate::saving::reads_back_as;
use sacm::xmi::{self, Mode, ReadOptions};

fn sample() -> (String, sacm::model::Document) {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/sacm/sacm_example_core_argument.sacm.xmi"
    );
    let text = std::fs::read_to_string(path).unwrap_or_else(|error| panic!("setup: {error}"));
    let document = match xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    (text, document)
}

#[test]
fn bytes_that_read_back_as_another_document_are_not_given_out() {
    let (text, document) = sample();
    assert!(reads_back_as(&text, &document));
    // One letter of one statement different: a writer that lost or
    // changed anything would read back like this.
    let changed = text.replacen("safe", "sAfe", 1);
    assert_ne!(changed, text, "setup: the sample says `safe`");
    assert!(!reads_back_as(&changed, &document));
    // Bytes a strict read refuses are not the document either.
    assert!(!reads_back_as("<not-sacm/>", &document));
}

/// How many pattern files have been read on this thread, for the names
/// of the patterns proposed uses name or for what a new pattern says.
fn pattern_files_read() -> usize {
    convert::PATTERN_FILES_READ.with(std::cell::Cell::get)
}

/// An agent's request, on a file.
fn agent() -> AgentContext<'static> {
    AgentContext {
        answerer: "file-1",
        case: "case.sacm.xmi",
        client: Some("Test"),
        session: "s1",
        at: 1_764_000_000_000.0,
        mode: af_agent::modes::FILE,
    }
}

/// An agent's proposal that names G1 `name`, filed: its id.
fn propose_name(core: &mut Core, name: &str) -> String {
    let Ok(af_agent::Answer::Overview(overview)) =
        core.answer(af_agent::Request::CaseOverview, agent())
    else {
        panic!("overview");
    };
    let command = serde_json::json!({ "command": "setText", "element": "G1",
        "field": "Name", "text": name, "language": "en" });
    let proposed = core.answer(
        af_agent::Request::Propose(af_agent::ProposeRequest {
            commands: vec![af_agent::ProposedCommand(
                command.as_object().cloned().unwrap_or_default(),
            )],
            answers: Vec::new(),
            state: overview.of.state,
            preview: Some(false),
            reviewer: None,
            after: None,
            new_pattern: None,
            why: None,
        }),
        agent(),
    );
    match proposed {
        Ok(af_agent::Answer::Proposed(filed)) => filed.proposal.expect("filed"),
        other => panic!("{other:?}"),
    }
}

fn w62_remade() -> u32 {
    W62_REMADE.with(std::cell::Cell::get)
}

/// #1366: an accept makes a proposal's steps again to ask W62 of the
/// texts it writes only where a linked file is read; a case that reads
/// none, most of them, is not made again for it.
#[test]
fn issue_1366_a_case_with_no_linked_file_read_is_not_made_again_for_w62() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/sacm/");
    let read = |name: &str| {
        std::fs::read_to_string(format!("{folder}{name}"))
            .unwrap_or_else(|error| panic!("setup: {error}"))
    };
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(matches!(
        core.open(read("linked-case.sacm.xmi").as_bytes()),
        contract::OpenResult::Opened { .. }
    ));
    let id = propose_name(&mut core, "Renamed");
    let before = w62_remade();
    let accepted = core.accept_proposal(&id, None, None, 1_764_000_000_001.0);
    assert!(
        matches!(accepted, EditResult::Applied { .. }),
        "{accepted:?}"
    );
    assert_eq!(w62_remade(), before, "made again with no file read");
    // With the file read, it is.
    assert!(matches!(
        core.link_file(
            "linked-steering.sacm.xmi",
            read("linked-steering.sacm.xmi").as_bytes()
        ),
        contract::LinkResult::Read { .. }
    ));
    let id = propose_name(&mut core, "RenamedAgain");
    let accepted = core.accept_proposal(&id, None, None, 1_764_000_000_002.0);
    assert!(
        matches!(accepted, EditResult::Applied { .. }),
        "{accepted:?}"
    );
    assert_eq!(w62_remade(), before + 1, "asked once with the file read");
}

/// An agent proposes a use of the pattern file `pattern` on `goal`, its
/// texts read in `language`.
fn propose_use(core: &mut Core, goal: &str, pattern: &str, language: &str) {
    let Ok(af_agent::Answer::Overview(overview)) =
        core.answer(af_agent::Request::CaseOverview, agent())
    else {
        panic!("overview");
    };
    let command = serde_json::json!({
        "command": "usePattern",
        "pattern": pattern,
        "goal": goal,
        "package": null,
        "values": [{ "token": "{list}", "value": "the shell's command table" }],
        "balls": [
            { "ball": "optional", "element": "A1", "included": false },
            { "ball": "many", "element": "G2", "instances": [[{ "token": "{command}", "value": "open_case" }]] }
        ],
        "takeStatement": false,
        "language": language
    });
    let proposed = core.answer(
        af_agent::Request::Propose(af_agent::ProposeRequest {
            commands: vec![af_agent::ProposedCommand(
                command.as_object().cloned().unwrap_or_default(),
            )],
            answers: Vec::new(),
            state: overview.of.state,
            preview: Some(false),
            reviewer: None,
            after: None,
            new_pattern: None,
            why: None,
        }),
        agent(),
    );
    assert!(
        matches!(proposed, Ok(af_agent::Answer::Proposed(_))),
        "{proposed:?}"
    );
}

/// #885: a proposed use names its pattern from the pattern file, read
/// once for its text and language, not again at each conversion of
/// the review, which is after every edit, accept and reject; and the
/// names are those read at every conversion before.
#[test]
fn issue_885_a_proposed_uses_pattern_file_is_read_once_for_its_names() {
    let pattern = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/sacm/pattern-use.sacm.xmi"
    ))
    .unwrap_or_else(|error| panic!("setup: {error}"));
    let renamed = pattern.replacen(
        "<name content=\"Argument over each command\" />",
        "<name content=\"Argument over every command\" />",
        1,
    );
    assert_ne!(renamed, pattern, "setup: the pattern's name");
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(
            core.new_case("Shell case", "Main argument"),
            OpenResult::Opened { .. }
        ),
        "setup"
    );
    let goal = core
        .outline()
        .and_then(|outline| outline.rows.first().map(|row| row.id.clone()))
        .unwrap_or_else(|| panic!("setup: G1"));
    // Four uses: one pattern file twice in English and once in
    // Japanese, and another file once: three to read.
    let before = pattern_files_read();
    propose_use(&mut core, &goal, &pattern, "en");
    propose_use(&mut core, &goal, &pattern, "en");
    propose_use(&mut core, &goal, &pattern, "ja");
    propose_use(&mut core, &goal, &renamed, "en");
    let mut shown = Vec::new();
    for _ in 0..3 {
        shown.push(core.review().unwrap_or_else(|| panic!("a review")));
    }
    assert!(matches!(
        core.set_text(&goal, contract::TextField::Statement, "The shell is safe."),
        EditResult::Applied { .. }
    ));
    shown.push(core.review().unwrap_or_else(|| panic!("a review")));
    assert!(
        pattern_files_read() - before == 3,
        "read {} times",
        pattern_files_read() - before
    );
    // Each named as the file says, in the language it was asked in,
    // and the review as it was when every file was read again.
    let names = |review: &contract::Review| -> Vec<(Vec<String>, Option<String>)> {
        review
            .proposals
            .iter()
            .map(|proposal| {
                let change = &proposal.changes[0];
                assert_eq!(change.command, "usePattern");
                (change.texts.clone(), change.text_languages[0].clone())
            })
            .collect()
    };
    let read = |text: &str, language: &str| {
        let mut fresh = convert::PatternFiles::default();
        fresh.names(text, language)
    };
    let expected = vec![
        read(&pattern, "en"),
        read(&pattern, "en"),
        read(&pattern, "ja"),
        read(&renamed, "en"),
    ];
    assert_eq!(
        expected[0].0,
        [
            "Argument over each command",
            "argument-over-each-command",
            "1.1"
        ]
    );
    assert_eq!(expected[3].0[0], "Argument over every command");
    for review in &shown {
        assert_eq!(names(review), expected);
    }
    let as_before = reference::with(|| core.review());
    assert_eq!(
        format!("{:?}", shown.last()),
        format!("{as_before:?}"),
        "the review as before #885"
    );
}

/// #885: what a conversion of the review did not ask for, a pattern
/// file the review no longer holds, is not kept past it.
#[test]
fn issue_885_a_pattern_file_no_longer_asked_for_is_not_kept() {
    let (first, second) = ("<first/>", "<second/>");
    let mut names = convert::PatternFiles::default();
    let start = pattern_files_read();
    names.names(first, "en");
    names.names(first, "en");
    names.settle();
    assert_eq!(pattern_files_read() - start, 1);
    names.names(first, "en");
    names.names(second, "en");
    names.settle();
    assert_eq!(pattern_files_read() - start, 2);
    // The first not asked for in this conversion: dropped at its end.
    names.names(second, "en");
    names.settle();
    names.names(first, "en");
    assert_eq!(pattern_files_read() - start, 3);
}

/// An agent proposes the new pattern whose file text is `text`.
fn propose_new_pattern(core: &mut Core, text: &str) {
    let Ok(af_agent::Answer::Overview(overview)) =
        core.answer(af_agent::Request::CaseOverview, agent())
    else {
        panic!("overview");
    };
    let proposed = core.answer(
        af_agent::Request::Propose(af_agent::ProposeRequest {
            commands: Vec::new(),
            answers: Vec::new(),
            state: overview.of.state,
            preview: Some(false),
            reviewer: None,
            after: None,
            new_pattern: Some(text.to_owned()),
            why: None,
        }),
        agent(),
    );
    assert!(
        matches!(proposed, Ok(af_agent::Answer::Proposed(_))),
        "{proposed:?}"
    );
}

/// #1351: a new pattern proposed says what its file says of itself,
/// the file read once for its text and the interface language, not
/// again at each conversion of the review, which is after every edit,
/// accept and reject; and what is shown is what was shown when every
/// file was read at every conversion.
#[test]
fn issue_1351_a_new_patterns_file_is_read_once_per_text_and_language() {
    let pattern = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/sacm/pattern-use.sacm.xmi"
    ))
    .unwrap_or_else(|error| panic!("setup: {error}"));
    let renamed = pattern.replacen(
        "<name content=\"Argument over each command\" />",
        "<name content=\"Argument over every command\" />",
        1,
    );
    assert_ne!(renamed, pattern, "setup: the pattern's name");
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(
            core.new_case("Shell case", "Main argument"),
            OpenResult::Opened { .. }
        ),
        "setup"
    );
    let goal = core
        .outline()
        .and_then(|outline| outline.rows.first().map(|row| row.id.clone()))
        .unwrap_or_else(|| panic!("setup: G1"));
    // Three new patterns: one file twice, and another once: two to read.
    let before = pattern_files_read();
    propose_new_pattern(&mut core, &pattern);
    propose_new_pattern(&mut core, &pattern);
    propose_new_pattern(&mut core, &renamed);
    let mut shown = Vec::new();
    for _ in 0..3 {
        shown.push(core.review().unwrap_or_else(|| panic!("a review")));
    }
    assert!(matches!(
        core.set_text(&goal, contract::TextField::Statement, "The shell is safe."),
        EditResult::Applied { .. }
    ));
    shown.push(core.review().unwrap_or_else(|| panic!("a review")));
    assert!(
        pattern_files_read() - before == 2,
        "read {} times",
        pattern_files_read() - before
    );
    let said = |review: &contract::Review| -> Vec<(Option<String>, Option<String>)> {
        review
            .proposals
            .iter()
            .map(|proposal| {
                let pattern = proposal
                    .pattern
                    .as_ref()
                    .unwrap_or_else(|| panic!("a new pattern"));
                (pattern.name.clone(), pattern.intent.clone())
            })
            .collect()
    };
    let english = (
        Some("Argument over each command".to_owned()),
        Some("Argue that each command of a shell is safe by one branch per command.".to_owned()),
    );
    let renamed_english = (
        Some("Argument over every command".to_owned()),
        english.1.clone(),
    );
    for review in &shown {
        assert_eq!(
            said(review),
            [english.clone(), english.clone(), renamed_english.clone()]
        );
    }
    let as_before = reference::with(|| core.review());
    assert_eq!(
        format!("{:?}", shown.last()),
        format!("{as_before:?}"),
        "the review as before #1351"
    );
    // In another interface language each file is read once again, for
    // its texts in that language.
    core.set_language("ja");
    let before = pattern_files_read();
    let japanese = core.review().unwrap_or_else(|| panic!("a review"));
    let again = core.review().unwrap_or_else(|| panic!("a review"));
    assert!(
        pattern_files_read() - before == 2,
        "read {} times",
        pattern_files_read() - before
    );
    let intent = Some(
        "シェルの各コマンドが安全であることを、コマンドごとに 1 つの枝で論証する。".to_owned(),
    );
    assert_eq!(
        said(&japanese),
        [
            (english.0.clone(), intent.clone()),
            (english.0.clone(), intent.clone()),
            (renamed_english.0.clone(), intent),
        ]
    );
    assert_eq!(format!("{japanese:?}"), format!("{again:?}"));
    let as_before = reference::with(|| core.review());
    assert_eq!(
        format!("{:?}", Some(again)),
        format!("{as_before:?}"),
        "the review in Japanese as before #1351"
    );
}

/// #1351: what a conversion of the review did not ask for, a new
/// pattern the review no longer holds, is not kept past it; and a
/// proposal of changes reads no pattern file.
#[test]
fn issue_1351_a_new_pattern_no_longer_asked_for_is_not_kept() {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(
            core.new_case("Shell case", "Main argument"),
            OpenResult::Opened { .. }
        ),
        "setup"
    );
    propose_new_pattern(
        &mut core,
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../testdata/sacm/pattern-use.sacm.xmi"
        ))
        .unwrap_or_else(|error| panic!("setup: {error}")),
    );
    let filed = core
        .open
        .as_ref()
        .and_then(|open| open.review.proposals().first().cloned())
        .unwrap_or_else(|| panic!("setup: the proposal"));
    let holding = |text: Option<&str>| {
        let mut proposal = filed.clone();
        proposal.pattern = text.map(str::to_owned);
        proposal
    };
    let (first, second, changes) = (
        holding(Some("<first/>")),
        holding(Some("<second/>")),
        holding(None),
    );
    let mut files = convert::PatternFiles::default();
    let start = pattern_files_read();
    assert!(files.proposed(&changes, "en").is_none());
    assert_eq!(pattern_files_read() - start, 0);
    files.proposed(&first, "en");
    files.proposed(&first, "en");
    files.settle();
    assert_eq!(pattern_files_read() - start, 1);
    files.proposed(&first, "en");
    files.proposed(&second, "en");
    files.settle();
    assert_eq!(pattern_files_read() - start, 2);
    // The first not asked for in this conversion: dropped at its end.
    files.proposed(&second, "en");
    files.settle();
    files.proposed(&first, "en");
    assert_eq!(pattern_files_read() - start, 3);
}
