//! What the user lets each agent do (milestone 5, step 2, DL6, DL7, DL10):
//! asked once, answered once, for a session or a client, refused until the
//! case is opened again, and each client's latest requests kept.

use af_agent::grants::{Answer, Grants, LOGGED, Need, Outcome};

fn code(result: Result<(), af_agent::Refusal>) -> (String, Vec<String>) {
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
    let kept = Grants::new(grants.always().map(str::to_owned));
    assert_eq!(kept.granted("Claude Code"), (false, true));
    // Kept for that name only.
    let mut kept = kept;
    assert_eq!(code(kept.check("Codex", "s1", Need::File)).0, "AF-MCP-009");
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
fn a_question_waiting_is_handed_to_each_session_and_once_is_for_them_all() {
    let mut grants = Grants::new([]);
    assert_eq!(
        code(grants.check("Claude Code", "s1", Need::Read)).1,
        vec!["A1"]
    );
    // Another session asks while A1 waits: the same question, handed to it.
    assert_eq!(
        code(grants.check("Claude Code", "s2", Need::Read)).1,
        vec!["A1"]
    );
    assert_eq!(grants.waiting().count(), 1);
    assert_eq!(
        grants.outcome("A1", "Claude Code", "s2").ok(),
        Some(Outcome::Waiting)
    );
    assert!(grants.answer("A1", Answer::Once).is_ok());
    // Told allowed, each is.
    for session in ["s1", "s2"] {
        assert_eq!(
            grants.outcome("A1", "Claude Code", session).ok(),
            Some(Outcome::Allowed)
        );
        assert!(grants.check("Claude Code", session, Need::Read).is_ok());
    }
    // One not handed it is asked.
    assert_eq!(
        code(grants.check("Claude Code", "s3", Need::Read)).0,
        "AF-MCP-004"
    );
}
