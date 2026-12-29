//! The limit on a case's lines (FL2 of `docs/security/threat-model.md`,
//! #1681): a file of more is refused before anything is drawn, and no
//! pattern is read, or brings a case, over it.

use std::fmt::Write as _;

use af_api::Core;
use af_api::contract::{
    ArgumentValue, EditResult, LINKED_TOO_MUCH, LinkResult, OpenResult, PatternBall,
    PatternFormResult, PatternSummaryResult, PatternUseAsk, PatternValue,
};
use af_gsn::lines::{LINES_MAX, REPEATED_MAX};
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

/// A case of `elements`, in an argument package.
fn case(elements: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<sacm:AssuranceCasePackage xmlns:sacm=\"http://www.omg.org/spec/SACM/20220301\" xmlns:xmi=\"http://www.omg.org/spec/XMI/20131001\" xmi:id=\"case\"><name content=\"Case\"/><argumentPackage xmi:id=\"arg\"><name content=\"Argument\"/>{elements}</argumentPackage></sacm:AssuranceCasePackage>"
    )
}

fn goal(id: &str, text: &str) -> String {
    format!(
        "<argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"{id}\"><name content=\"N{id}\"/><description xmi:id=\"d{id}\"><content><value lang=\"en\" content=\"{text}\"/></content></description></argumentElement>"
    )
}

fn refused_with(core: &mut Core, xml: &str) -> String {
    match core.open(xml.as_bytes()) {
        OpenResult::Refused(refusal) => refusal.code,
        opened @ OpenResult::Opened { .. } => panic!("opened: {opened:?}"),
    }
}

#[test]
fn assurance_claim_points_count_as_lines() {
    // 450 lines, each with a point to every one of 450 goals: 202,950.
    let mut elements: String = (0..=450)
        .map(|at| goal(&format!("c{at}"), "Safe."))
        .collect();
    let named: Vec<String> = (1..=450).map(|at| format!("c{at}")).collect();
    let named = named.join(" ");
    for at in 1..=450 {
        let _ = write!(
            elements,
            "<argumentElement xmi:type=\"sacm:AssertedInference\" xmi:id=\"i{at}\" source=\"c{at}\" target=\"c0\" metaClaim=\"{named}\"/>"
        );
    }
    assert_eq!(refused_with(&mut core(), &case(&elements)), "AF-OPEN-008");
}

#[test]
fn a_long_id_repeated_at_each_line_is_refused() {
    // 1,000 lines of one relationship whose id is 70,000 bytes.
    let mut elements: String = (0..=1_000)
        .map(|at| goal(&format!("c{at}"), "Safe."))
        .collect();
    let sources: Vec<String> = (1..=1_000).map(|at| format!("c{at}")).collect();
    let _ = write!(
        elements,
        "<argumentElement xmi:type=\"sacm:AssertedInference\" xmi:id=\"{}\" source=\"{}\" target=\"c0\"/>",
        "i".repeat(70_000),
        sources.join(" ")
    );
    let OpenResult::Refused(refusal) = core().open(case(&elements).as_bytes()) else {
        panic!("opened");
    };
    assert_eq!(refusal.code, "AF-OPEN-009");
    assert_eq!(refusal.arguments[0].name, "size");
    assert_eq!(
        refusal.arguments[1].value,
        ArgumentValue::Count(REPEATED_MAX as u64)
    );
}

/// `count` elements that each cite `cited`, an attribute or an `href`.
fn citing(count: usize, cited: &str) -> String {
    (0..count)
        .map(|at| {
            let (attribute, child) = if cited.contains('#') {
                (String::new(), format!("<citedElement href=\"{cited}\"/>"))
            } else {
                (format!(" citedElement=\"{cited}\""), String::new())
            };
            format!(
                "<argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"a{at}\" isCitation=\"true\" assertionDeclaration=\"asCited\"{attribute}><name content=\"A{at}\"/>{child}</argumentElement>"
            )
        })
        .collect()
}

#[test]
fn a_long_text_cited_many_times_is_refused() {
    // 700 citations of a text of 100,000 bytes in another module.
    let elements = format!(
        "{}</argumentPackage><argumentPackage xmi:id=\"other\"><name content=\"Other\"/>{}",
        citing(700, "big"),
        goal("big", &"b".repeat(100_000))
    );
    assert_eq!(refused_with(&mut core(), &case(&elements)), "AF-OPEN-009");
}

#[test]
fn a_linked_file_is_held_to_the_same_limits_and_the_case_stays_open() {
    let mut core = core();
    let opened = core.open(case(&citing(700, "other.sacm#c0")).as_bytes());
    assert!(matches!(opened, OpenResult::Opened { .. }), "{opened:?}");
    let refused = LinkResult::Refused {
        code: LINKED_TOO_MUCH.to_owned(),
        cause: None,
    };
    // Too many lines in it; and a text of it that the case repeats too much.
    let long = case(&goal("c0", &"b".repeat(100_000)));
    for file in [dense(633, 1, false), long] {
        assert_eq!(core.link_file("other.sacm", file.as_bytes()), refused);
        assert!(core.is_open());
    }
    let short = case(&goal("c0", "The part is safe."));
    let read = core.link_file("other.sacm", short.as_bytes());
    assert!(matches!(read, LinkResult::Read { .. }), "{read:?}");
}

#[test]
fn more_instances_than_a_case_could_hold_are_refused_before_they_are_made() {
    let path = format!(
        "{}/../../testdata/sacm/pattern-use.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(path).expect("setup");
    let mut core = core();
    assert!(matches!(
        core.new_case("Shell case", "Main argument"),
        OpenResult::Opened { .. }
    ));
    let mut asked = ask();
    asked.values = vec![PatternValue {
        token: "{list}".to_owned(),
        value: "the list".to_owned(),
    }];
    asked.balls = vec![
        PatternBall::Optional {
            element: "A1".to_owned(),
            within: Vec::new(),
            included: false,
        },
        PatternBall::Many {
            element: "G2".to_owned(),
            within: Vec::new(),
            instances: vec![
                vec![PatternValue {
                    token: "{command}".to_owned(),
                    value: "open".to_owned(),
                }];
                1_000_000
            ],
        },
    ];
    let revision = core.revision();
    assert_eq!(
        core.use_pattern(&text, &asked, revision),
        EditResult::Refused {
            code: "AF-EDIT-146".to_owned()
        }
    );
}

#[test]
fn a_long_text_shared_by_many_goals_is_refused() {
    // Goals that share one context, which is drawn and listed under each.
    let sharing = |long: usize| {
        let mut elements: String = (0..200)
            .map(|at| goal(&format!("c{at}"), "Safe."))
            .collect();
        let _ = write!(
            elements,
            "<argumentElement xmi:type=\"sacm:ArtifactReference\" xmi:id=\"ctx\"><name content=\"C1\"/><description xmi:id=\"dctx\"><content><value lang=\"en\" content=\"{}\"/></content></description></argumentElement>",
            "b ".repeat(long / 2)
        );
        for at in 0..200 {
            let _ = write!(
                elements,
                "<argumentElement xmi:type=\"sacm:AssertedContext\" xmi:id=\"x{at}\" source=\"ctx\" target=\"c{at}\"/>"
            );
        }
        case(&elements)
    };
    let mut core = core();
    let opened = core.open(sharing(100_000).as_bytes());
    assert!(matches!(opened, OpenResult::Opened { .. }), "{opened:?}");
    assert_eq!(refused_with(&mut core, &sharing(400_000)), "AF-OPEN-009");
}
