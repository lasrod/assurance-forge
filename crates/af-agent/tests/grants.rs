//! What the user lets each agent do (milestone 5, step 2, DL6, DL7, DL10):
//! asked once, answered once, for a session or a client, refused until the
//! case is opened again, and each client's latest requests kept.

use af_agent::grants::{
    Answer, ENDED_PER_CLIENT, Grants, LOGGED, Need, Outcome, SESSIONS_PER_QUESTION,
    WAITING_PER_CLIENT,
};

fn code<T>(result: Result<T, af_agent::Refusal>) -> (String, Vec<String>) {
    let refusal = result.err().unwrap_or_else(|| panic!("allowed"));
    (refusal.code, refusal.arguments)
}

#[test]
fn reading_is_asked_once_and_once_is_for_the_session_that_asked() {
    let mut grants = Grants::new([]);
    // Asked: the ask's id, the same while it waits.
    assert_eq!(
        code(grants.check("Claude Code", "s1", Need::Read)),
        ("AF-MCP-004".to_owned(), vec!["A1".to_owned()])
    );
    assert_eq!(
        code(grants.check("Claude Code", "s1", Need::Read)).1,
        vec!["A1"]
    );
    assert_eq!(grants.waiting().count(), 1);
    assert_eq!(
        grants.outcome("A1", "Claude Code", "s1").ok(),
        Some(Outcome::Waiting)
    );
    assert!(grants.answer("A1", Answer::Once).is_ok());
    assert_eq!(
        grants.outcome("A1", "Claude Code", "s1").ok(),
        Some(Outcome::Allowed)
    );
    assert!(grants.check("Claude Code", "s1", Need::Read).is_ok());
    assert!(grants.reads("Claude Code", "s1"));
    // Another session of the client is asked again; another client too.
    assert_eq!(
        code(grants.check("Claude Code", "s2", Need::Read)).1,
        vec!["A2"]
    );
    assert_eq!(code(grants.check("Codex", "s3", Need::Read)).1, vec!["A3"]);
    // Answered once, an ask is not answered again.
    assert_eq!(
        code(grants.answer("A1", Answer::NotNow)),
        ("AF-MCP-011".to_owned(), vec!["request".to_owned()])
    );
    assert!(grants.outcome("A9", "Claude Code", "s1").is_err());
    // An ask is told only to the client and sessions it was handed to.
    assert!(grants.outcome("A1", "Codex", "s1").is_err());
    assert!(grants.outcome("A1", "Claude Code", "s9").is_err());
}

/// #1735: a session that asks while another's question waits is not let in by
/// the user's answer for that one session.
#[test]
fn for_this_session_is_for_the_one_that_asked_though_another_waits() {
    for need in [Need::Read, Need::File, Need::Save, Need::CitedFiles] {
        let mut grants = Grants::new([]);
        assert_eq!(code(grants.check("Claude Code", "s1", need)).1, ["A1"]);
        assert_eq!(code(grants.check("Claude Code", "s2", need)).1, ["A2"]);
        // Asked again, each is named its own.
        assert_eq!(code(grants.check("Claude Code", "s1", need)).1, ["A1"]);
        assert_eq!(code(grants.check("Claude Code", "s2", need)).1, ["A2"]);
        assert!(grants.outcome("A1", "Claude Code", "s2").is_err());
        let answered = grants.answer("A1", Answer::Once).unwrap_or_default();
        assert_eq!(ids(&answered), ["A1"], "{need:?}");
        assert!(grants.check("Claude Code", "s1", need).is_ok());
        assert_eq!(code(grants.check("Claude Code", "s2", need)).1, ["A2"]);
    }
}

/// An answer for the client leaves no question of its other sessions behind
/// that it has answered; one of another need or client waits on.
#[test]
fn an_answer_for_the_client_answers_its_other_sessions_questions() {
    for (answer, outcome) in [
        (Answer::WhileOpen, Outcome::Allowed),
        (Answer::NotNow, Outcome::Refused),
    ] {
        let mut grants = Grants::new([]);
        let _ = grants.check("Claude Code", "s1", Need::Read);
        let _ = grants.check("Claude Code", "s2", Need::Read);
        let _ = grants.check("Claude Code", "s2", Need::Save);
        let _ = grants.check("Codex", "s3", Need::Read);
        let answered = grants.answer("A2", answer).unwrap_or_default();
        assert_eq!(ids(&answered), ["A2", "A1"]);
        assert!(answered.iter().all(|ask| ask.outcome == outcome));
        assert_eq!(
            grants.outcome("A1", "Claude Code", "s1").ok(),
            Some(outcome)
        );
        let waiting: Vec<_> = grants.waiting().map(|ask| ask.id.as_str()).collect();
        assert_eq!(waiting, ["A3", "A4"]);
    }
}

/// Always, which only filing has, answers its other sessions' too.
#[test]
fn always_answers_the_other_sessions_question_to_file() {
    let mut grants = Grants::new([]);
    let _ = grants.check("Claude Code", "s1", Need::File);
    let _ = grants.check("Claude Code", "s2", Need::File);
    let answered = grants.answer("A1", Answer::Always).unwrap_or_default();
    assert_eq!(ids(&answered), ["A1", "A2"]);
    assert_eq!(grants.waiting().count(), 0);
    assert!(grants.check("Claude Code", "s2", Need::File).is_ok());
}

/// Not now is for the client: a session let in before is refused too.
#[test]
fn not_now_to_one_session_refuses_the_one_let_in_before() {
    let mut grants = Grants::new([]);
    let _ = grants.check("Claude Code", "s1", Need::Read);
    let _ = grants.check("Claude Code", "s2", Need::Read);
    assert!(grants.answer("A1", Answer::Once).is_ok());
    assert!(grants.check("Claude Code", "s1", Need::Read).is_ok());
    assert!(grants.answer("A2", Answer::NotNow).is_ok());
    assert_eq!(
        code(grants.check("Claude Code", "s1", Need::Read)).0,
        "AF-MCP-005"
    );
}

fn ids(asks: &[af_agent::grants::Ask]) -> Vec<&str> {
    asks.iter().map(|ask| ask.id.as_str()).collect()
}

#[test]
fn while_open_is_for_every_session_until_the_case_changes() {
    let mut grants = Grants::new([]);
    let _ = grants.check("Claude Code", "s1", Need::Read);
    assert!(grants.answer("A1", Answer::WhileOpen).is_ok());
    assert!(grants.check("Claude Code", "s2", Need::Read).is_ok());
    assert_eq!(grants.granted("Claude Code"), (true, false));
    grants.case_changed();
    assert_eq!(
        code(grants.check("Claude Code", "s2", Need::Read)).0,
        "AF-MCP-004"
    );
}

#[test]
fn not_now_refuses_until_the_case_is_opened_again() {
    let mut grants = Grants::new([]);
    let _ = grants.check("Claude Code", "s1", Need::Read);
    assert!(grants.answer("A1", Answer::NotNow).is_ok());
    assert_eq!(
        grants.outcome("A1", "Claude Code", "s1").ok(),
        Some(Outcome::Refused)
    );
    for session in ["s1", "s2"] {
        assert_eq!(
            code(grants.check("Claude Code", session, Need::Read)),
            ("AF-MCP-005".to_owned(), Vec::new())
        );
    }
    assert_eq!(grants.waiting().count(), 0, "refused, not asked again");
    // A question still waiting when the case changes is refused with it.
    let _ = grants.check("Codex", "s3", Need::Read);
    grants.case_changed();
    assert_eq!(
        grants.outcome("A2", "Codex", "s3").ok(),
        Some(Outcome::Refused)
    );
    assert_eq!(
        code(grants.check("Claude Code", "s1", Need::Read)).0,
        "AF-MCP-004"
    );
}

#[test]
fn filing_is_asked_apart_and_always_is_kept_for_the_client() {
    let mut grants = Grants::new([]);
    assert_eq!(
        code(grants.check("Claude Code", "s1", Need::File)),
        ("AF-MCP-009".to_owned(), vec!["A1".to_owned()])
    );
    assert!(grants.answer("A1", Answer::Always).is_ok());
    assert_eq!(grants.always().collect::<Vec<_>>(), vec!["Claude Code"]);
    // Always survives the case changing, and a new set of grants.
    grants.case_changed();
    assert!(grants.check("Claude Code", "s9", Need::File).is_ok());
    let mut kept = Grants::new(grants.always().map(str::to_owned));
    assert_eq!(kept.always().collect::<Vec<_>>(), vec!["Claude Code"]);
    // Shown as filing once it may read, which each filing needs too (DL10).
    assert_eq!(kept.granted("Claude Code"), (false, false));
    let _ = kept.check("Claude Code", "s1", Need::Read);
    assert!(kept.answer("A1", Answer::Once).is_ok());
    assert_eq!(kept.granted("Claude Code"), (true, true));
    // Kept for that name only.
    assert_eq!(code(kept.check("Codex", "s1", Need::File)).0, "AF-MCP-009");
}

#[test]
fn always_withdrawn_asks_every_session_again_at_its_next_filing() {
    let mut grants = Grants::new([]);
    // Reading while the case is open, filing once for s2, then always from s1.
    assert_eq!(
        code(grants.check("Claude Code", "s1", Need::Read)).1,
        vec!["A1"]
    );
    assert!(grants.answer("A1", Answer::WhileOpen).is_ok());
    assert_eq!(
        code(grants.check("Claude Code", "s2", Need::File)).1,
        vec!["A2"]
    );
    assert!(grants.answer("A2", Answer::Once).is_ok());
    assert_eq!(
        code(grants.check("Claude Code", "s1", Need::File)).1,
        vec!["A3"]
    );
    assert!(grants.answer("A3", Answer::Always).is_ok());
    assert!(grants.check("Claude Code", "s3", Need::File).is_ok());

    assert!(grants.withdraw_always("Claude Code"));
    assert!(!grants.withdraw_always("Claude Code"));
    assert_eq!(grants.always().count(), 0);
    // Reading stays; filing goes in every session, the one given once too.
    assert_eq!(grants.granted("Claude Code"), (true, false));
    assert_eq!(
        code(grants.check("Claude Code", "s1", Need::File)),
        ("AF-MCP-009".to_owned(), vec!["A4".to_owned()])
    );
    assert_eq!(
        code(grants.check("Claude Code", "s2", Need::File)).1,
        vec!["A5"]
    );
    assert_eq!(
        code(grants.check("Claude Code", "s3", Need::File)).1,
        vec!["A6"]
    );

    // A name kept from an earlier run, never seen in this one.
    let mut kept = Grants::new(["Codex".to_owned()]);
    assert!(kept.withdraw_always("Codex"));
    assert_eq!(code(kept.check("Codex", "s1", Need::File)).0, "AF-MCP-009");

    // A client allowed for its session only keeps it: there is no always to withdraw.
    let mut once = Grants::new([]);
    assert_eq!(code(once.check("Codex", "s1", Need::File)).1, vec!["A1"]);
    assert!(once.answer("A1", Answer::Once).is_ok());
    assert!(!once.withdraw_always("Codex"));
    assert!(once.check("Codex", "s1", Need::File).is_ok());
}

#[test]
fn each_clients_latest_requests_are_kept() {
    let mut grants = Grants::new([]);
    for at in 0..30 {
        grants.record("Claude Code", "review", f64::from(at), None);
    }
    grants.record("Claude Code", "file_finding", 30.0, Some("AF-MCP-009"));
    let (client, log) = grants.clients().next().unwrap_or_else(|| panic!("client"));
    assert_eq!(client, "Claude Code");
    assert_eq!(log.len(), LOGGED);
    assert_eq!(
        log.back().map(|logged| logged.code.clone()),
        Some(Some("AF-MCP-009".to_owned()))
    );
    assert_eq!(log.front().map(|logged| logged.at), Some(11.0));
}

#[test]
fn the_library_is_read_only_when_the_user_included_it_with_reading() {
    let mut grants = Grants::new([]);
    // Reading alone: the case, not the library.
    let _ = grants.check("Claude Code", "s1", Need::Read);
    assert!(grants.answer("A1", Answer::Once).is_ok());
    assert!(grants.reads("Claude Code", "s1"));
    assert!(!grants.reads_library("Claude Code", "s1"));
    assert!(!grants.shares_library("Claude Code"));
    // Included with Once: for the session that asked, as the reading is.
    let _ = grants.check("Claude Code", "s2", Need::Read);
    assert!(grants.answer_with_library("A2", Answer::Once, true).is_ok());
    assert!(grants.reads_library("Claude Code", "s2"));
    assert!(!grants.reads_library("Claude Code", "s1"));
    assert!(grants.shares_library("Claude Code"));
    // Not now gives no library, whatever was ticked.
    let _ = grants.check("Codex", "s3", Need::Read);
    assert!(
        grants
            .answer_with_library("A3", Answer::NotNow, true)
            .is_ok()
    );
    assert!(!grants.reads_library("Codex", "s3"));
    assert!(!grants.shares_library("Codex"));
    // Nor does a question to file.
    let _ = grants.check("Claude Code", "s1", Need::File);
    assert!(grants.answer_with_library("A4", Answer::Once, true).is_ok());
    assert!(!grants.reads_library("Claude Code", "s1"));
    // Stopped by the user: reading stays.
    assert!(grants.withdraw_library("Claude Code"));
    assert!(!grants.withdraw_library("Claude Code"));
    assert!(!grants.reads_library("Claude Code", "s2"));
    assert!(grants.reads("Claude Code", "s2"));
    // While this case is open: every session, until the case changes.
    let _ = grants.check("Codex", "s4", Need::Read);
    grants.case_changed();
    let _ = grants.check("Codex", "s4", Need::Read);
    let id = grants
        .waiting()
        .next()
        .map(|ask| ask.id.clone())
        .unwrap_or_default();
    assert!(
        grants
            .answer_with_library(&id, Answer::WhileOpen, true)
            .is_ok()
    );
    assert!(grants.reads_library("Codex", "s5"));
    grants.case_changed();
    assert!(!grants.reads_library("Codex", "s5"));
    assert!(!grants.shares_library("Codex"));
}

/// SG7 of the agent save plan: saving is asked apart from reading and
/// filing, for a session or while the case is open, never always, and
/// refused until the case is opened again.
#[test]
fn saving_is_asked_apart_and_never_kept_beyond_the_case() {
    let mut grants = Grants::new([]);
    let _ = grants.check("Claude Code", "s1", Need::Read);
    assert!(grants.answer("A1", Answer::WhileOpen).is_ok());
    // Reading does not allow it.
    assert_eq!(
        code(grants.check("Claude Code", "s1", Need::Save)),
        ("AF-MCP-032".to_owned(), vec!["A2".to_owned()])
    );
    assert!(!grants.saves("Claude Code"));
    // For this session.
    assert!(grants.answer("A2", Answer::Once).is_ok());
    assert!(grants.check("Claude Code", "s1", Need::Save).is_ok());
    assert!(grants.saves("Claude Code"));
    assert_eq!(
        code(grants.check("Claude Code", "s2", Need::Save)).1,
        vec!["A3"]
    );
    // Nor does it allow filing.
    assert_eq!(
        code(grants.check("Claude Code", "s1", Need::File)).0,
        "AF-MCP-009"
    );
    // An Always, which the question does not offer, is never kept.
    assert!(grants.answer("A3", Answer::Always).is_ok());
    assert_eq!(grants.always().count(), 0);
    assert!(grants.check("Claude Code", "s2", Need::Save).is_ok());
    // Gone with the case, with reading.
    grants.case_changed();
    assert!(!grants.saves("Claude Code"));
    let _ = grants.check("Claude Code", "s1", Need::Read);
    assert!(grants.answer("A5", Answer::WhileOpen).is_ok());
    assert_eq!(
        code(grants.check("Claude Code", "s1", Need::Save)).0,
        "AF-MCP-032"
    );
    // Not now: refused until the case is opened again.
    assert!(grants.answer("A6", Answer::NotNow).is_ok());
    assert_eq!(
        code(grants.check("Claude Code", "s2", Need::Save)).0,
        "AF-MCP-005"
    );
    assert!(grants.check("Claude Code", "s2", Need::Read).is_ok());
    grants.case_changed();
    let _ = grants.check("Claude Code", "s1", Need::Read);
    assert!(grants.answer("A7", Answer::WhileOpen).is_ok());
    assert_eq!(
        code(grants.check("Claude Code", "s1", Need::Save)).0,
        "AF-MCP-032"
    );
}

/// #1025: reading the files the case cites is asked apart from reading the
/// case, filing and saving, for a session or while the case is open, never
/// always, and goes with the case.
#[test]
fn reading_cited_files_is_asked_apart_and_never_kept_beyond_the_case() {
    let mut grants = Grants::new([]);
    let _ = grants.check("Claude Code", "s1", Need::Read);
    assert!(grants.answer("A1", Answer::WhileOpen).is_ok());
    // Reading the case does not allow it, nor does saving.
    assert_eq!(
        code(grants.check("Claude Code", "s1", Need::CitedFiles)),
        ("AF-MCP-036".to_owned(), vec!["A2".to_owned()])
    );
    // For this session.
    assert!(grants.answer("A2", Answer::Once).is_ok());
    assert!(grants.check("Claude Code", "s1", Need::CitedFiles).is_ok());
    assert_eq!(
        code(grants.check("Claude Code", "s3", Need::CitedFiles)).1,
        vec!["A3"]
    );
    // Nor does it allow saving or filing.
    assert_eq!(
        code(grants.check("Claude Code", "s1", Need::Save)).0,
        "AF-MCP-032"
    );
    assert_eq!(
        code(grants.check("Claude Code", "s1", Need::File)).0,
        "AF-MCP-009"
    );
    // An Always, which the question does not offer, is never kept.
    assert!(grants.answer("A3", Answer::Always).is_ok());
    assert_eq!(grants.always().count(), 0);
    assert!(grants.check("Claude Code", "s3", Need::CitedFiles).is_ok());
    // Gone with the case.
    grants.case_changed();
    let _ = grants.check("Claude Code", "s1", Need::Read);
    let reread = grants.waiting().last().map(|ask| ask.id.clone());
    assert!(
        grants
            .answer(&reread.unwrap_or_default(), Answer::WhileOpen)
            .is_ok()
    );
    let (code_now, asked) = code(grants.check("Claude Code", "s1", Need::CitedFiles));
    assert_eq!(code_now, "AF-MCP-036");
    // Not now: refused until the case is opened again, reading kept.
    assert!(grants.answer(&asked[0], Answer::NotNow).is_ok());
    assert_eq!(
        code(grants.check("Claude Code", "s2", Need::CitedFiles)).0,
        "AF-MCP-045"
    );
    assert!(grants.check("Claude Code", "s2", Need::Read).is_ok());
}

#[test]
fn a_client_is_stopped_after_a_batch_of_findings_until_the_user_lets_it_go_on() {
    let mut grants = Grants::new([]);
    grants.set_findings_cap(2);
    // Counted per client on the case: its sessions add to one count, so a
    // reconnect or a new af-mcp goes on with it (13 December 2026).
    assert!(grants.may_file_finding("Claude Code", "s1").is_ok());
    grants.filed_finding("Claude Code");
    assert!(grants.may_file_finding("Claude Code", "s2").is_ok());
    grants.filed_finding("Claude Code");
    // The third is refused, and the user asked: the ask's id and the number
    // filed, the same while it waits, and handed to each session that asks.
    assert_eq!(
        code(grants.may_file_finding("Claude Code", "s2")),
        (
            "AF-MCP-048".to_owned(),
            vec!["A1".to_owned(), "2".to_owned()]
        )
    );
    assert_eq!(
        code(grants.may_file_finding("Claude Code", "s3")).1,
        vec!["A1", "2"]
    );
    let waiting: Vec<_> = grants.waiting().collect();
    assert_eq!(waiting.len(), 1);
    assert_eq!(waiting[0].need, Need::MoreFindings);
    assert_eq!(waiting[0].filed, Some(2));
    assert_eq!(waiting[0].batch, Some(2));
    assert_eq!(waiting[0].sessions, vec!["s2", "s3"]);
    // Another client has a count of its own.
    assert!(grants.may_file_finding("Codex", "c1").is_ok());
    // Go on: one more batch of the same size, then asked again.
    assert!(grants.answer("A1", Answer::Once).is_ok());
    for session in ["s2", "s3"] {
        assert_eq!(
            grants.outcome("A1", "Claude Code", session).ok(),
            Some(Outcome::Allowed),
            "{session}"
        );
    }
    for session in ["s1", "s4"] {
        assert!(grants.may_file_finding("Claude Code", session).is_ok());
        grants.filed_finding("Claude Code");
    }
    assert_eq!(
        code(grants.may_file_finding("Claude Code", "s1")),
        (
            "AF-MCP-048".to_owned(),
            vec!["A2".to_owned(), "4".to_owned()]
        )
    );
    // Not now: refused for the client, a new session of it too, without
    // asking again.
    assert!(grants.answer("A2", Answer::NotNow).is_ok());
    for session in ["s1", "s5"] {
        assert_eq!(
            code(grants.may_file_finding("Claude Code", session)),
            ("AF-MCP-049".to_owned(), Vec::new()),
            "{session}"
        );
    }
    assert_eq!(grants.waiting().count(), 0);
    // Another client is not refused by it.
    assert!(grants.may_file_finding("Codex", "c1").is_ok());
    // A Go on grants nothing else: reading and filing are still asked.
    assert_eq!(
        code(grants.check("Claude Code", "s1", Need::File)).0,
        "AF-MCP-009"
    );
    // The batch asked is what Allow grants, the cap lowered meanwhile.
    grants.case_changed();
    grants.set_findings_cap(2);
    for _ in 0..2 {
        assert!(grants.may_file_finding("Claude Code", "s6").is_ok());
        grants.filed_finding("Claude Code");
    }
    let (_, asked) = code(grants.may_file_finding("Claude Code", "s6"));
    assert_eq!(asked[1], "2");
    grants.set_findings_cap(1);
    assert!(grants.answer(&asked[0], Answer::Once).is_ok());
    for _ in 0..2 {
        assert!(grants.may_file_finding("Claude Code", "s6").is_ok());
        grants.filed_finding("Claude Code");
    }
    assert_eq!(
        code(grants.may_file_finding("Claude Code", "s6")).0,
        "AF-MCP-048"
    );
    // The case closed or opened again: counted anew, Not now gone with it.
    grants.case_changed();
    assert!(grants.may_file_finding("Claude Code", "s1").is_ok());
}

#[test]
fn a_nodes_findings_are_let_together_or_not_at_all() {
    // #1924.
    let mut grants = Grants::new([]);
    grants.set_findings_cap(3);
    assert!(grants.may_file_findings("Codex", "s1", 2).is_ok());
    grants.filed_findings("Codex", 2);
    // Two more would pass the batch, though one would not.
    assert!(grants.may_file_findings("Codex", "s1", 1).is_ok());
    assert_eq!(
        code(grants.may_file_findings("Codex", "s1", 2)),
        (
            "AF-MCP-048".to_owned(),
            vec!["A1".to_owned(), "2".to_owned()]
        )
    );
    assert!(grants.answer("A1", Answer::Once).is_ok());
    assert!(grants.may_file_findings("Codex", "s1", 2).is_ok());
    grants.filed_findings("Codex", 2);
    // More than a whole batch at once: no answer of the user's lets it.
    assert_eq!(
        code(grants.may_file_findings("Codex", "s1", 4)),
        (
            "AF-MCP-054".to_owned(),
            vec!["4".to_owned(), "3".to_owned()]
        )
    );
    assert_eq!(grants.waiting().count(), 0);
}

#[test]
fn a_raised_cap_answers_only_what_it_holds() {
    // #1924: of findings asked for together, all of them.
    let mut grants = Grants::new([]);
    grants.set_findings_cap(4);
    grants.filed_findings("Codex", 3);
    assert_eq!(
        code(grants.may_file_findings("Codex", "s1", 4)).0,
        "AF-MCP-048"
    );
    // Asked for fewer meanwhile: the question is still of the four.
    assert_eq!(
        code(grants.may_file_findings("Codex", "s1", 2)).0,
        "AF-MCP-048"
    );
    assert!(grants.set_findings_cap(6).is_empty(), "three and four");
    assert_eq!(grants.waiting().count(), 1);
    assert_eq!(
        grants.outcome("A1", "Codex", "s1").ok(),
        Some(Outcome::Waiting)
    );
    assert_eq!(grants.set_findings_cap(7).len(), 1);
    assert_eq!(
        grants.outcome("A1", "Codex", "s1").ok(),
        Some(Outcome::Allowed)
    );
    assert!(grants.may_file_findings("Codex", "s1", 4).is_ok());
    // The most last, and from another session of the client: a count kept
    // from the first call would let the two in at six.
    let mut grants = Grants::new([]);
    grants.set_findings_cap(4);
    grants.filed_findings("Codex", 3);
    for (session, count) in [("s1", 2), ("s2", 4)] {
        let asked = code(grants.may_file_findings("Codex", session, count));
        assert_eq!(
            asked,
            (
                "AF-MCP-048".to_owned(),
                vec!["A1".to_owned(), "3".to_owned()]
            ),
            "{session}"
        );
    }
    assert!(grants.set_findings_cap(6).is_empty(), "three and four");
    assert_eq!(grants.waiting().count(), 1);
    assert_eq!(grants.set_findings_cap(7).len(), 1);
}

#[test]
fn the_cap_is_fifty_until_set_and_kept_within_its_bounds() {
    let mut grants = Grants::new([]);
    assert_eq!(grants.findings_cap(), 50);
    for _ in 0..50 {
        assert!(grants.may_file_finding("Claude Code", "s1").is_ok());
        grants.filed_finding("Claude Code");
    }
    assert_eq!(
        code(grants.may_file_finding("Claude Code", "s1")).0,
        "AF-MCP-048"
    );
    grants.set_findings_cap(0);
    assert_eq!(grants.findings_cap(), 1);
    grants.set_findings_cap(100_000);
    assert_eq!(grants.findings_cap(), 500);
}

#[test]
fn a_raised_cap_answers_a_question_waiting_below_it() {
    let mut grants = Grants::new([]);
    assert_eq!(grants.findings_cap(), 50);
    for _ in 0..50 {
        assert!(grants.may_file_finding("Claude Code", "s1").is_ok());
        grants.filed_finding("Claude Code");
    }
    assert_eq!(
        code(grants.may_file_finding("Claude Code", "s1")).1,
        vec!["A1", "50"]
    );
    // Set again, not past what it filed: still waiting.
    assert!(grants.set_findings_cap(50).is_empty());
    assert_eq!(grants.waiting().count(), 1);
    // Raised past it: the question answered so, and given back for the
    // log; Allow cannot then lower what it may file.
    let answered = grants.set_findings_cap(60);
    assert_eq!(answered.len(), 1);
    assert_eq!(answered[0].id, "A1");
    assert_eq!(grants.waiting().count(), 0);
    assert_eq!(
        grants.outcome("A1", "Claude Code", "s1").ok(),
        Some(Outcome::Allowed)
    );
    assert!(grants.answer("A1", Answer::Once).is_err());
    for _ in 50..60 {
        assert!(grants.may_file_finding("Claude Code", "s1").is_ok());
        grants.filed_finding("Claude Code");
    }
    assert_eq!(
        code(grants.may_file_finding("Claude Code", "s1")).0,
        "AF-MCP-048"
    );
    // A batch allowed is not cut short by a cap raised past it.
    assert!(grants.answer("A2", Answer::Once).is_ok());
    grants.set_findings_cap(200);
    for _ in 60..200 {
        assert!(grants.may_file_finding("Claude Code", "s1").is_ok());
        grants.filed_finding("Claude Code");
    }
    assert_eq!(
        code(grants.may_file_finding("Claude Code", "s1")).0,
        "AF-MCP-048"
    );
}

#[test]
fn a_session_that_ended_leaves_no_question_and_no_other_sessions_is_touched() {
    // #1761: its question stayed until answered, and let in nobody.
    let mut grants = Grants::new([]);
    assert_eq!(code(grants.check("claude", "s1", Need::Read)).1, ["A1"]);
    assert_eq!(code(grants.check("claude", "s2", Need::Read)).1, ["A2"]);
    assert!(grants.session_ended("s1"));
    let waiting: Vec<&str> = grants.waiting().map(|ask| ask.id.as_str()).collect();
    assert_eq!(waiting, ["A2"]);
    // The browser can guess wrong: a session that lives is told, and asks
    // again (#1815).
    assert_eq!(grants.outcome("A1", "claude", "s1"), Ok(Outcome::Refused));
    // Nothing of it is left to withdraw, and there is nothing to answer.
    assert!(!grants.session_ended("s1"));
    assert_eq!(code(grants.answer("A1", Answer::Once)).0, "AF-MCP-011");
    assert_eq!(grants.outcome("A2", "claude", "s2"), Ok(Outcome::Waiting));
    // No Not now came of it: the client is asked for again.
    assert_eq!(code(grants.check("claude", "s3", Need::Read)).1, ["A3"]);
}

#[test]
fn what_was_allowed_for_a_session_ends_with_it_and_nothing_else_does() {
    // #1815, the maintainer's decision of 27 December 2026.
    let needs = [Need::Read, Need::File, Need::Save, Need::CitedFiles];
    let mut grants = Grants::new([]);
    let allow = |grants: &mut Grants, client: &str, session: &str, need, answer| {
        let id = code(grants.check(client, session, need)).1[0].clone();
        let library = need == Need::Read;
        assert!(grants.answer_with_library(&id, answer, library).is_ok());
    };
    for need in needs {
        for session in ["s1", "s2"] {
            allow(&mut grants, "claude", session, need, Answer::Once);
        }
        allow(&mut grants, "Codex", "c1", need, Answer::WhileOpen);
        allow(&mut grants, "Gemini", "g1", need, Answer::NotNow);
    }
    assert!(grants.session_ended("s1"));
    for need in needs {
        assert!(grants.check("claude", "s2", need).is_ok(), "{need:?}");
    }
    assert!(grants.reads_library("claude", "s2"));
    assert!(!grants.reads_library("claude", "s1"));
    // The last that had it: the client is no longer shown as having it.
    assert!(grants.session_ended("s2"));
    assert_eq!(grants.granted("claude"), (false, false));
    assert!(!grants.saves("claude"));
    assert!(!grants.shares_library("claude"));
    // Were it there after all, it is asked for again.
    for (session, need) in ["s1", "s2"]
        .iter()
        .flat_map(|s| needs.map(|need| (s, need)))
    {
        assert!(code(grants.check("claude", session, need)).1[0].starts_with('A'));
    }
    // Reading allowed again without the library: the library is not.
    for session in ["s1", "s2"] {
        let id = code(grants.check("claude", session, Need::Read)).1[0].clone();
        assert!(grants.answer_with_library(&id, Answer::Once, false).is_ok());
        assert!(grants.reads("claude", session));
        assert!(!grants.reads_library("claude", session));
    }
    assert!(!grants.shares_library("claude"));
    // What is every session's, or refused, does not end with one.
    for session in ["c1", "g1"] {
        assert!(!grants.session_ended(session));
    }
    for need in needs {
        assert!(grants.check("Codex", "c2", need).is_ok(), "{need:?}");
        assert!(code(grants.check("Gemini", "g2", need)).1.is_empty());
    }
    assert!(grants.reads_library("Codex", "c2"));
}

#[test]
fn a_session_that_ends_keeps_always_and_the_batch_of_its_client() {
    // #1815: neither was allowed for the session.
    let mut grants = Grants::new([]);
    assert_eq!(code(grants.check("claude", "s1", Need::File)).1, ["A1"]);
    assert!(grants.answer("A1", Answer::Always).is_ok());
    grants.set_findings_cap(1);
    grants.filed_finding("claude");
    assert_eq!(code(grants.may_file_finding("claude", "s1")).1[0], "A2");
    assert!(grants.answer("A2", Answer::Once).is_ok());
    assert!(!grants.session_ended("s1"));
    assert_eq!(grants.always().collect::<Vec<_>>(), ["claude"]);
    assert!(grants.check("claude", "s2", Need::File).is_ok());
    // The one finding more the user allowed, and then the count of both.
    assert!(grants.may_file_finding("claude", "s2").is_ok());
    grants.filed_finding("claude");
    let (refused, arguments) = code(grants.may_file_finding("claude", "s2"));
    assert_eq!(refused, "AF-MCP-048");
    assert_eq!(arguments[1], "2");
    grants.case_changed();
    assert_eq!(grants.always().collect::<Vec<_>>(), ["claude"]);
    assert!(grants.check("claude", "s3", Need::File).is_ok());
}

#[test]
fn a_question_of_several_sessions_ends_with_the_last_of_them() {
    // #1761: the question about more findings is the client's (#1151).
    let mut grants = Grants::new([]);
    grants.set_findings_cap(1);
    grants.filed_finding("claude");
    assert_eq!(code(grants.may_file_finding("claude", "s1")).1[0], "A1");
    assert_eq!(code(grants.may_file_finding("claude", "s2")).1[0], "A1");
    assert!(grants.session_ended("s1"));
    assert_eq!(grants.outcome("A1", "claude", "s2"), Ok(Outcome::Waiting));
    assert!(grants.session_ended("s2"));
    assert_eq!(grants.waiting().count(), 0);
    // Not the user's Not now: the next session's finding asks.
    assert_eq!(
        code(grants.may_file_finding("claude", "s3")),
        (
            "AF-MCP-048".to_owned(),
            vec!["A2".to_owned(), "1".to_owned()]
        )
    );
}

#[test]
fn one_clients_waiting_questions_are_limited_and_the_oldest_goes() {
    // #1761: sessions that ended unheard do not pile up.
    let mut grants = Grants::new([]);
    assert_eq!(code(grants.check("Codex", "c1", Need::Read)).1, ["A1"]);
    for n in 0..WAITING_PER_CLIENT {
        let _ = grants.check("claude", &format!("s{n}"), Need::Read);
    }
    assert_eq!(grants.waiting().count(), WAITING_PER_CLIENT + 1);
    let _ = grants.check("claude", "one more", Need::Read);
    assert_eq!(grants.waiting().count(), WAITING_PER_CLIENT + 1);
    assert_eq!(grants.outcome("A2", "claude", "s0"), Ok(Outcome::Refused));
    assert_eq!(grants.outcome("A3", "claude", "s1"), Ok(Outcome::Waiting));
    // The question about more findings is one of them, whichever is first.
    grants.set_findings_cap(1);
    grants.filed_finding("claude");
    let more = code(grants.may_file_finding("claude", "s2")).1[0].clone();
    assert_eq!(grants.waiting().count(), WAITING_PER_CLIENT + 1);
    assert_eq!(grants.outcome("A3", "claude", "s1"), Ok(Outcome::Refused));
    for n in 0..WAITING_PER_CLIENT {
        assert_eq!(grants.outcome(&more, "claude", "s2"), Ok(Outcome::Waiting));
        let _ = grants.check("claude", &format!("later {n}"), Need::Read);
        assert_eq!(grants.waiting().count(), WAITING_PER_CLIENT + 1);
    }
    // Withdrawn and not answered: asked again at the next finding.
    assert_eq!(grants.outcome(&more, "claude", "s2"), Ok(Outcome::Refused));
    assert_eq!(
        code(grants.may_file_finding("claude", "s2")).0,
        "AF-MCP-048"
    );
    // Another client's is not counted.
    assert_eq!(grants.outcome("A1", "Codex", "c1"), Ok(Outcome::Waiting));
}

#[test]
fn how_a_question_ended_goes_with_the_last_session_that_can_ask() {
    // #1815: every question was kept while the application ran.
    let mut grants = Grants::new([]);
    let _ = grants.check("claude", "s1", Need::Read);
    let _ = grants.check("claude", "s2", Need::Read);
    grants.set_findings_cap(1);
    grants.filed_finding("claude");
    for session in ["s1", "s2"] {
        let _ = grants.may_file_finding("claude", session);
    }
    for (id, answer) in [
        ("A1", Answer::Once),
        ("A2", Answer::Once),
        ("A3", Answer::NotNow),
    ] {
        assert!(grants.answer(id, answer).is_ok(), "{id}");
    }
    let ids = |grants: &Grants| -> Vec<String> {
        grants.asks().iter().map(|ask| ask.id.clone()).collect()
    };
    assert!(grants.session_ended("s1"));
    assert_eq!(ids(&grants), ["A2", "A3"]);
    assert_eq!(grants.outcome("A3", "claude", "s2"), Ok(Outcome::Refused));
    assert!(grants.session_ended("s2"));
    assert!(grants.asks().is_empty());
    // Its ids are not given again.
    assert_eq!(code(grants.check("claude", "s3", Need::Read)).1, ["A4"]);
}

#[test]
fn the_outcomes_of_one_client_are_limited_and_the_one_that_ended_first_goes() {
    // #1815: of sessions that ended unheard.
    let mut grants = Grants::new([]);
    assert_eq!(code(grants.check("Codex", "c1", Need::Read)).1, ["A1"]);
    assert!(grants.answer("A1", Answer::Once).is_ok());
    // Asked first and answered last.
    assert_eq!(
        code(grants.check("claude", "patient", Need::Read)).1,
        ["A2"]
    );
    let once = |grants: &mut Grants, session: String| {
        let id = code(grants.check("claude", &session, Need::Read)).1[0].clone();
        assert!(grants.answer(&id, Answer::Once).is_ok());
        assert_eq!(
            grants.outcome(&id, "claude", &session),
            Ok(Outcome::Allowed)
        );
    };
    for n in 0..ENDED_PER_CLIENT + 5 {
        once(&mut grants, format!("s{n}"));
    }
    // Codex's, the one that waits, and the latest that ended.
    assert_eq!(grants.asks().len(), ENDED_PER_CLIENT + 2);
    assert_eq!(code(grants.outcome("A3", "claude", "s0")).0, "AF-MCP-011");
    assert!(grants.outcome("A8", "claude", "s5").is_ok());
    assert!(grants.answer("A2", Answer::Once).is_ok());
    assert_eq!(
        grants.outcome("A2", "claude", "patient"),
        Ok(Outcome::Allowed)
    );
    assert!(grants.outcome("A8", "claude", "s5").is_err());
    assert_eq!(grants.outcome("A1", "Codex", "c1"), Ok(Outcome::Allowed));
}

#[test]
fn a_question_that_ends_any_way_counts_among_the_outcomes_kept() {
    // #1815: the bound holds wherever one ends. Each way from as many ended
    // as are kept, looked at before another way can put it right.
    assert_eq!((ENDED_PER_CLIENT, SESSIONS_PER_QUESTION), (64, 64));
    let ask = |grants: &mut Grants, session: &str| {
        let _ = grants.check("claude", session, Need::Read);
    };
    let full = || {
        let mut grants = Grants::new([]);
        grants.set_findings_cap(1);
        for n in 1..=64 {
            ask(&mut grants, &format!("s{n}"));
            assert!(grants.answer(&format!("A{n}"), Answer::Once).is_ok());
        }
        assert_eq!(grants.asks().len(), 64);
        grants
    };
    // The oldest that waits makes room.
    let mut grants = full();
    for n in 0..WAITING_PER_CLIENT + 5 {
        ask(&mut grants, &format!("later{n}"));
    }
    assert_eq!(grants.asks().len(), 64 + WAITING_PER_CLIENT);
    grants.turned_off();
    assert_eq!(grants.asks().len(), 64);
    // The case changes.
    let mut grants = full();
    ask(&mut grants, "later");
    grants.case_changed();
    assert_eq!(grants.asks().len(), 64);
    // The cap is raised over a client that waits on it.
    let mut grants = full();
    grants.filed_finding("claude");
    let _ = grants.may_file_finding("claude", "later");
    assert_eq!(grants.set_findings_cap(5).len(), 1);
    assert_eq!(grants.asks().len(), 64);
    // Its session ends.
    let mut grants = full();
    ask(&mut grants, "later");
    assert!(grants.session_ended("later"));
    assert_eq!(grants.asks().len(), 64);
}

#[test]
fn an_outcome_that_went_with_its_session_takes_no_place() {
    // #1815: else one a session can still ask about goes for it.
    let mut grants = Grants::new([]);
    let once = |grants: &mut Grants, session: &str| {
        let id = code(grants.check("claude", session, Need::Read)).1[0].clone();
        assert!(grants.answer(&id, Answer::Once).is_ok());
    };
    once(&mut grants, "first");
    for n in 0..10 {
        once(&mut grants, &format!("gone{n}"));
        assert!(grants.session_ended(&format!("gone{n}")));
    }
    for n in 1..ENDED_PER_CLIENT {
        once(&mut grants, &format!("s{n}"));
    }
    assert_eq!(
        grants.outcome("A1", "claude", "first"),
        Ok(Outcome::Allowed)
    );
}

#[test]
fn a_question_names_the_latest_sessions_that_asked_it() {
    // #1815: those of the client whose end was not heard stayed in it.
    let mut grants = Grants::new([]);
    grants.set_findings_cap(1);
    grants.filed_finding("claude");
    for n in 0..SESSIONS_PER_QUESTION {
        let _ = grants.may_file_finding("claude", &format!("s{n}"));
    }
    // Asked again, the first is the latest.
    for session in ["s0", "one more"] {
        let _ = grants.may_file_finding("claude", session);
    }
    assert_eq!(grants.asks().len(), 1);
    assert_eq!(grants.asks()[0].sessions.len(), SESSIONS_PER_QUESTION);
    for session in ["s0", "s2", "one more"] {
        assert_eq!(
            grants.outcome("A1", "claude", session),
            Ok(Outcome::Waiting)
        );
    }
    assert!(grants.outcome("A1", "claude", "s1").is_err());
}

#[test]
fn turned_off_every_grant_goes_and_not_now_and_the_count_stay() {
    // #1761: both last until the case is closed or opened again (DL23).
    let mut grants = Grants::new(["always".to_owned()]);
    grants.set_findings_cap(1);
    for (client, answer) in [("in", Answer::WhileOpen), ("out", Answer::NotNow)] {
        for need in [Need::Read, Need::File, Need::Save, Need::CitedFiles] {
            let id = code(grants.check(client, "s1", need)).1[0].clone();
            assert!(grants.answer_with_library(&id, answer, true).is_ok());
        }
    }
    // One filed its batch and was let go on; one was not.
    for (client, answer) in [("in", Answer::Once), ("out", Answer::NotNow)] {
        grants.filed_finding(client);
        let id = code(grants.may_file_finding(client, "s1")).1[0].clone();
        assert!(grants.answer(&id, answer).is_ok());
    }
    assert!(grants.may_file_finding("in", "s1").is_ok());
    let _ = grants.check("waits", "s1", Need::Read);

    grants.turned_off();
    assert_eq!(grants.waiting().count(), 0);
    assert_eq!(grants.granted("in"), (false, false));
    assert!(!grants.saves("in") && !grants.shares_library("in"));
    for (need, asked, refused) in [
        (Need::Read, "AF-MCP-004", "AF-MCP-005"),
        (Need::File, "AF-MCP-009", "AF-MCP-005"),
        (Need::Save, "AF-MCP-032", "AF-MCP-005"),
        (Need::CitedFiles, "AF-MCP-036", "AF-MCP-045"),
    ] {
        assert_eq!(code(grants.check("in", "s1", need)).0, asked, "{need:?}");
        assert_eq!(code(grants.check("out", "s1", need)).0, refused, "{need:?}");
    }
    // The batch let go on was granted; what it filed is counted still.
    assert_eq!(
        code(grants.may_file_finding("in", "s1")).0,
        "AF-MCP-048",
        "asked again"
    );
    assert_eq!(code(grants.may_file_finding("out", "s1")).0, "AF-MCP-049");
    assert!(grants.check("always", "s1", Need::File).is_ok());
    // Let in again without the library, it is not shared again.
    let id = code(grants.check("in", "s2", Need::Read)).1[0].clone();
    assert!(grants.answer(&id, Answer::WhileOpen).is_ok());
    assert!(!grants.reads_library("in", "s2") && !grants.shares_library("in"));

    // Opened again: all of it anew.
    grants.case_changed();
    assert_eq!(code(grants.check("out", "s1", Need::Read)).0, "AF-MCP-004");
    assert!(grants.may_file_finding("out", "s1").is_ok());
}

#[test]
fn a_client_taken_out_of_the_always_list_is_asked_at_its_next_filing() {
    // #1761: as `withdraw_always` takes its grants to file with it.
    let mut grants = Grants::new(["Codex".to_owned()]);
    let id = code(grants.check("claude", "s1", Need::File)).1[0].clone();
    assert!(grants.answer(&id, Answer::Always).is_ok());
    assert!(grants.check("claude", "s2", Need::File).is_ok());
    assert_eq!(grants.set_always(["Codex".to_owned()]), ["claude"]);
    assert_eq!(
        code(grants.check("claude", "s1", Need::File)).0,
        "AF-MCP-009"
    );
    assert_eq!(
        code(grants.check("claude", "s2", Need::File)).0,
        "AF-MCP-009"
    );
    assert!(grants.check("Codex", "s1", Need::File).is_ok());
    // One allowed for its session, never always, is not one taken out.
    let id = code(grants.check("other", "s1", Need::File)).1[0].clone();
    assert!(grants.answer(&id, Answer::Once).is_ok());
    assert!(grants.set_always(["Codex".to_owned()]).is_empty());
    assert!(grants.check("other", "s1", Need::File).is_ok());
}

#[test]
fn a_client_is_listed_while_it_may_do_anything_called_or_not() {
    // DL10: whatever it was allowed, in whichever session; refused, it may
    // do nothing.
    let mut grants = Grants::new(["always".to_owned()]);
    let names = |grants: &Grants| -> Vec<String> {
        let clients = grants.clients();
        clients.map(|(client, _)| client.to_owned()).collect()
    };
    grants.record("called", "review", 1.0, None);
    for (client, answer) in [("yes", Answer::Once), ("no", Answer::NotNow)] {
        let id = code(grants.check(client, "s1", Need::Read)).1[0].clone();
        assert!(grants.answer(&id, answer).is_ok());
    }
    assert_eq!(names(&grants), ["called", "yes"]);
    assert!(!grants.reads_cited("yes"));
    let id = code(grants.check("yes", "s1", Need::CitedFiles)).1[0].clone();
    assert!(grants.answer(&id, Answer::Once).is_ok());
    assert!(grants.reads_cited("yes"));
    assert!(grants.session_ended("s1"));
    assert_eq!(names(&grants), ["called"]);
}

#[test]
fn a_client_refused_reading_is_shown_as_able_to_do_nothing() {
    // DL10: every call that does something asks to read first, and a Not now
    // is for each of the client's sessions, one allowed before among them.
    let needs = [Need::Read, Need::File, Need::Save, Need::CitedFiles];
    for filing in [Answer::Once, Answer::Always] {
        let mut grants = Grants::new([]);
        let _ = grants.check("c", "s1", Need::Read);
        let _ = grants.check("c", "s2", Need::Read);
        assert!(grants.answer("A1", Answer::Once).is_ok());
        for need in &needs[1..] {
            let id = code(grants.check("c", "s1", *need)).1[0].clone();
            let answer = if *need == Need::File {
                filing
            } else {
                Answer::Once
            };
            assert!(grants.answer(&id, answer).is_ok());
        }
        assert_eq!(grants.granted("c"), (true, true));
        assert!(grants.saves("c") && grants.reads_cited("c"));
        assert_eq!(grants.clients().count(), 1);
        assert!(grants.answer("A2", Answer::NotNow).is_ok());
        assert_eq!(grants.granted("c"), (false, false), "{filing:?}");
        assert!(!grants.saves("c"));
        assert!(!grants.reads_cited("c"));
        assert_eq!(grants.clients().count(), 0, "{filing:?}");
    }
}
