//! The limit on a case's lines (FL2 of `docs/security/threat-model.md`,
//! #1681): a file of more is refused before anything is drawn, and no
//! pattern is read, or brings a case, over it.

use std::fmt::Write as _;

use af_api::Core;
use af_api::contract::{
    ArgumentValue, EditResult, OpenResult, PatternFormResult, PatternSummaryResult, PatternUseAsk,
};
use af_gsn::lines::LINES_MAX;
use af_layout::Style;

/// `goals` goals, each under every one before it, `named` times over in the
/// relationship: n (n - 1) / 2 lines, however often they are named.
fn dense(goals: usize, named: usize, pattern: bool) -> String {
    let kind = if pattern { " isAbstract=\"true\"" } else { "" };
    let tag = |key: &str, value: &str| {
        format!(
            "<taggedValue xmi:id=\"tv_{key}\"><key><value content=\"assuranceForge.pattern.{key}\"/></key><content><value content=\"{value}\"/></content></taggedValue>"
        )
    };
    let tags = if pattern {
        tag("identifier", "dense") + &tag("version", "1.0")
    } else {
        String::new()
    };
    let mut xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<sacm:AssuranceCasePackage xmlns:sacm=\"http://www.omg.org/spec/SACM/20220301\" xmlns:xmi=\"http://www.omg.org/spec/XMI/20131001\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" xmi:id=\"case\"{kind}><name content=\"Dense\"/>{tags}<argumentPackage xmi:id=\"arg\"{kind}><name content=\"Argument\"/>"
    );
    for at in 0..goals {
        let _ = write!(
            xml,
            "<argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"c{at}\"{kind}><name lang=\"en\" content=\"G{at}\"/><description xmi:id=\"d{at}\"><content><value lang=\"en\" content=\"The part is safe.\"/></content></description></argumentElement>"
        );
    }
    for at in 0..goals.saturating_sub(1) {
        let sources: Vec<String> = (0..named)
            .flat_map(|_| at + 1..goals)
            .map(|source| format!("c{source}"))
            .collect();
        let _ = write!(
            xml,
            "<argumentElement xmi:type=\"sacm:AssertedInference\" xmi:id=\"i{at}\"{kind} source=\"{}\" target=\"c{at}\"><name content=\"I{at}\"/></argumentElement>",
            sources.join(" ")
        );
    }
    xml.push_str("</argumentPackage></sacm:AssuranceCasePackage>");
    xml
}

fn core() -> Core {
    Core::without_fonts(Style::default(), "en")
}

#[test]
fn a_file_of_more_lines_than_the_limit_is_refused_and_nothing_is_open() {
    let mut core = core();
    // 632 goals have 199,396 lines, 633 have 200,028.
    let read = core.open(dense(632, 1, false).as_bytes());
    assert!(
        matches!(read, OpenResult::Opened { edges: 199_396, .. }),
        "{read:?}"
    );
    let OpenResult::Refused(refusal) = core.open(dense(633, 1, false).as_bytes()) else {
        panic!("a file over the limit was opened");
    };
    assert_eq!(refusal.code, "AF-OPEN-008");
    let counts: Vec<(&str, &ArgumentValue)> = refusal
        .arguments
        .iter()
        .map(|argument| (argument.name.as_str(), &argument.value))
        .collect();
    assert_eq!(
        counts,
        [
            ("lines", &ArgumentValue::Count(200_028)),
            ("max", &ArgumentValue::Count(LINES_MAX as u64)),
        ]
    );
    assert!(!core.is_open(), "nothing open after it");
}

#[test]
fn an_element_named_twice_in_a_relationship_is_one_line() {
    // 100 goals have 4,950 lines, here each named fifty times: 247,500.
    let read = core().open(dense(100, 50, false).as_bytes());
    assert!(
        matches!(read, OpenResult::Opened { edges: 4_950, .. }),
        "{read:?}"
    );
}

/// A use of a pattern with nothing answered, on its own or under `goal`.
fn ask() -> PatternUseAsk {
    PatternUseAsk {
        goal: None,
        values: Vec::new(),
        balls: Vec::new(),
        choices: Vec::new(),
        take_statement: false,
        instantiate: false,
    }
}

#[test]
fn a_pattern_of_more_lines_than_the_limit_is_not_read() {
    let mut core = core();
    let text = dense(633, 1, true);
    let refused = "AF-EDIT-146".to_owned();
    assert_eq!(
        core.pattern_form(&text),
        PatternFormResult::Refused {
            code: refused.clone(),
            line: None,
        }
    );
    assert_eq!(
        core.pattern_summary(&text),
        PatternSummaryResult::Refused {
            code: refused.clone()
        }
    );
    assert!(matches!(
        core.new_case("Shell case", "Main argument"),
        OpenResult::Opened { .. }
    ));
    let revision = core.revision();
    assert_eq!(
        core.use_pattern(&text, &ask(), revision),
        EditResult::Refused { code: refused }
    );
    assert_eq!(core.revision(), revision, "nothing changed");
}

#[test]
fn a_pattern_that_would_leave_the_case_with_too_many_lines_changes_nothing() {
    let mut core = core();
    let read = core.open(dense(600, 1, false).as_bytes());
    assert!(
        matches!(read, OpenResult::Opened { edges: 179_700, .. }),
        "setup: {read:?}"
    );
    let (revision, outline) = (core.revision(), core.outline());
    // 150 goals have 11,175 lines, and a use leaves them twice, as the copy
    // and as the instance: 202,050.
    let used = core.use_pattern(&dense(150, 1, true), &ask(), revision);
    assert_eq!(
        used,
        EditResult::Refused {
            code: "AF-EDIT-146".to_owned()
        }
    );
    assert_eq!(core.revision(), revision);
    assert_eq!(core.outline(), outline, "nothing changed");
    // One that leaves it under the limit is used.
    let used = core.use_pattern(&dense(20, 1, true), &ask(), revision);
    assert!(matches!(used, EditResult::Applied { .. }), "{used:?}");
}
