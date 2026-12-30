//! The limit on a case's lines (FL2 of `docs/security/threat-model.md`,
//! #1681): a file of more is refused before anything is drawn, and no
//! pattern is read, or brings a case, over it.

use std::fmt::Write as _;

use af_api::Core;
use af_api::contract::{
    ArgumentValue, EditResult, LINKED_TOO_MUCH, LinkResult, OpenResult, PatternBall,
    PatternFormResult, PatternSummaryResult, PatternUseAsk, PatternValue,
};
use af_gsn::lines::{IDS_MAX, LINES_MAX, REPEATED_MAX, ids, ids_by_path};
use af_layout::Style;
use sacm::xmi::{self, ReadOptions};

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
    assert!(ids(xml.as_bytes()) <= IDS_MAX, "refused before it is read");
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

/// A goal of one XML element, so that a file with a long id is refused for
/// what its view would repeat, and not for its ids before it is read.
fn bare(at: usize) -> String {
    format!("<argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"c{at}\"/>")
}

#[test]
fn a_long_id_repeated_at_each_line_is_refused() {
    // 1,000 lines of one relationship whose id is 70,000 bytes.
    let mut elements: String = (0..=1_000).map(bare).collect();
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

/// 1,000 elements in a package whose id is `long` bytes.
fn in_a_long_package(long: usize) -> String {
    let goals: String = (0..1_000).map(bare).collect();
    case(&goals).replace("\"arg\"", &format!("\"{}\"", "p".repeat(long)))
}

#[test]
fn a_long_package_id_repeated_at_each_element_is_refused() {
    let mut core = core();
    let opened = core.open(in_a_long_package(1_000).as_bytes());
    assert!(matches!(opened, OpenResult::Opened { .. }), "{opened:?}");
    assert_eq!(
        refused_with(&mut core, &in_a_long_package(70_000)),
        "AF-OPEN-009"
    );
}

#[test]
fn claim_points_whose_argument_is_large_are_refused() {
    // `points` lines, each with a point on the top of one chain of 2,000
    // goals: each goal of it is told of every point.
    let chain = |points: usize| {
        let mut elements: String = (0..=2_000)
            .map(|at| goal(&format!("c{at}"), "Safe."))
            .collect();
        for at in 1..2_000 {
            let _ = write!(
                elements,
                "<argumentElement xmi:type=\"sacm:AssertedInference\" xmi:id=\"i{at}\" source=\"c{}\" target=\"c{at}\"/>",
                at + 1
            );
        }
        for at in 0..points {
            let _ = write!(
                elements,
                "<argumentElement xmi:type=\"sacm:AssertedInference\" xmi:id=\"p{at}\" source=\"c2000\" target=\"c0\" metaClaim=\"c1\"/>"
            );
        }
        case(&elements)
    };
    let mut core = core();
    let opened = core.open(chain(100).as_bytes());
    assert!(matches!(opened, OpenResult::Opened { .. }), "{opened:?}");
    // Their ids come to some 30 MiB for the first of these: what each entry
    // takes beside them counts too.
    for points in [1_000, 5_000] {
        assert_eq!(refused_with(&mut core, &chain(points)), "AF-OPEN-009");
    }
}

#[test]
fn a_long_text_read_through_a_term_or_a_strategy_is_refused() {
    let long = "b".repeat(100_000);
    // 700 contexts that name one term.
    let contexts: String = (0..700)
        .map(|at| {
            format!(
                "<argumentElement xmi:type=\"sacm:ArtifactReference\" xmi:id=\"x{at}\" referencedArtifactElement=\"term\"/>"
            )
        })
        .collect();
    let terms = format!(
        "</argumentPackage><terminologyPackage xmi:id=\"terms\"><name content=\"T\"/><terminologyElement xmi:type=\"sacm:Term\" xmi:id=\"term\" value=\"{long}\"><name content=\"t\"/></terminologyElement></terminologyPackage><argumentPackage xmi:id=\"last\"><name content=\"L\"/>"
    );
    let named = case(&format!("{contexts}{terms}"));
    assert_eq!(refused_with(&mut core(), &named), "AF-OPEN-009");
    // 700 citations of one context that names it: the citations repeat what
    // the context reads, not what it says.
    let through = case(&format!(
        "{}{terms}<argumentElement xmi:type=\"sacm:ArtifactReference\" xmi:id=\"ctx\" referencedArtifactElement=\"term\"/>",
        citing(700, "ctx")
            .replace("sacm:Claim", "sacm:ArtifactReference")
            .replace(" assertionDeclaration=\"asCited\"", "")
    ));
    assert_eq!(refused_with(&mut core(), &through), "AF-OPEN-009");
    // 700 inferences by one Strategy.
    let mut elements: String = (0..=700)
        .map(|at| goal(&format!("c{at}"), "Safe."))
        .collect();
    let _ = write!(
        elements,
        "<argumentElement xmi:type=\"sacm:ArgumentReasoning\" xmi:id=\"s\"><name content=\"S1\"/><description xmi:id=\"ds\"><content><value content=\"{long}\"/></content></description></argumentElement>"
    );
    for at in 1..=700 {
        let _ = write!(
            elements,
            "<argumentElement xmi:type=\"sacm:AssertedInference\" xmi:id=\"i{at}\" source=\"c{at}\" target=\"c0\" reasoning=\"s\"/>"
        );
    }
    assert_eq!(refused_with(&mut core(), &case(&elements)), "AF-OPEN-009");
}

#[test]
fn a_long_identifier_cited_many_times_is_refused() {
    let elements = format!(
        "{}</argumentPackage><argumentPackage xmi:id=\"other\"><name content=\"Other\"/><argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"big\"><name content=\"B\"/><taggedValue xmi:id=\"t\"><key><value content=\"assuranceForge.gsn.identifier\"/></key><content><value content=\"{}\"/></content></taggedValue></argumentElement>",
        citing(700, "big"),
        "b".repeat(100_000)
    );
    assert_eq!(refused_with(&mut core(), &case(&elements)), "AF-OPEN-009");
}

/// A case of `elements`, then an artifact package of `artifacts`.
fn with_artifacts(elements: &str, artifacts: &str) -> String {
    case(&format!(
        "{elements}</argumentPackage><artifactPackage xmi:id=\"artifacts\"><name content=\"A\"/>{artifacts}</artifactPackage><argumentPackage xmi:id=\"last\"><name content=\"L\"/>"
    ))
}

fn solution(id: &str, cited: &str, inner: &str) -> String {
    format!(
        "<argumentElement xmi:type=\"sacm:ArtifactReference\" xmi:id=\"{id}\" referencedArtifactElement=\"{cited}\">{inner}</argumentElement>"
    )
}

/// The evidence `s0` to `s{count - 1}`, of `goal`, in one relationship.
fn supported(goal: &str, count: usize) -> String {
    let named: Vec<String> = (0..count).map(|at| format!("s{at}")).collect();
    format!(
        "<argumentElement xmi:type=\"sacm:AssertedEvidence\" xmi:id=\"e\" source=\"{}\" target=\"{goal}\"/>",
        named.join(" ")
    )
}

fn solutions(count: usize) -> String {
    (0..count)
        .map(|at| {
            solution(&format!("s{at}"), "", "").replace(" referencedArtifactElement=\"\"", "")
        })
        .collect()
}

/// Opened with `few`, refused with `many`.
fn refused_past(made: impl Fn(usize) -> String, few: usize, many: usize) {
    let mut core = core();
    let opened = core.open(made(few).as_bytes());
    assert!(matches!(opened, OpenResult::Opened { .. }), "{opened:?}");
    assert_eq!(refused_with(&mut core, &made(many)), "AF-OPEN-009");
}

const IDENTIFIER: &str = "assuranceForge.gsn.identifier";

fn tagged(key: &str, long: usize) -> String {
    format!(
        "<taggedValue xmi:id=\"t\"><key><value content=\"{key}\"/></key><content><value content=\"{}\"/></content></taggedValue>",
        "s".repeat(long)
    )
}

/// The registers name a goal, and say what it says, at each piece of evidence
/// of one relationship, which names it once.
#[test]
fn a_goal_of_much_evidence_in_one_relationship_counts_at_each() {
    for inner in [
        tagged(IDENTIFIER, 100_000),
        format!(
            "<description xmi:id=\"d\"><content><value content=\"{}\"/></content></description>",
            "b".repeat(100_000)
        ),
    ] {
        let made = |count: usize| {
            case(&format!(
                "<argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"g\">{inner}</argumentElement>{}{}",
                solutions(count),
                supported("g", count)
            ))
        };
        refused_past(made, 10, 700);
    }
}

#[test]
fn a_long_identifier_of_one_solution_that_cites_much_is_refused() {
    let made = |count: usize| {
        let named: Vec<String> = (0..count).map(|at| format!("r{at}")).collect();
        let resources: String = (0..count)
            .map(|at| format!("<artifactElement xmi:type=\"sacm:Resource\" xmi:id=\"r{at}\"/>"))
            .collect();
        with_artifacts(
            &solution("s0", &named.join(" "), &tagged(IDENTIFIER, 100_000)),
            &resources,
        )
    };
    refused_past(made, 10, 700);
}

#[test]
fn claim_points_at_much_evidence_of_one_relationship_are_refused() {
    let made = |count: usize| {
        let claims: String = (0..count).map(bare).collect();
        let points: Vec<String> = (0..count).map(|at| format!("c{at}")).collect();
        let evidence = supported("g", count).replace(
            " target=",
            &format!(" metaClaim=\"{}\" target=", points.join(" ")),
        );
        case(&format!(
            "{}{claims}{}{evidence}",
            goal("g", "Safe."),
            solutions(count)
        ))
    };
    refused_past(made, 200, 1_000);
}

#[test]
fn many_challenges_of_one_relationship_of_many_lines_are_refused() {
    let made = |count: usize| {
        let mut elements = format!(
            "{}{}{}",
            goal("g", "Safe."),
            solutions(count),
            supported("g", count)
        );
        for at in 0..count {
            let _ = write!(
                elements,
                "<argumentElement xmi:type=\"sacm:ArtifactReference\" xmi:id=\"k{at}\"/><argumentElement xmi:type=\"sacm:AssertedEvidence\" xmi:id=\"n{at}\" isCounter=\"true\" source=\"k{at}\" target=\"e\"/>"
            );
        }
        case(&elements)
    };
    refused_past(made, 200, 1_000);
}

/// Each challenge of a line names both its ends, and a challenge of that
/// challenge the ends of both.
#[test]
fn a_long_identifier_at_the_end_of_a_challenged_line_is_refused() {
    for through in [false, true] {
        let made = |count: usize| {
            let mut elements = format!(
                "<argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"g\">{}</argumentElement>{}{}",
                tagged(IDENTIFIER, 100_000),
                solutions(1),
                supported("g", 1)
            );
            let counter = |at: &str, of: &str| {
                format!(
                    "<argumentElement xmi:type=\"sacm:ArtifactReference\" xmi:id=\"k{at}\"/><argumentElement xmi:type=\"sacm:AssertedEvidence\" xmi:id=\"n{at}\" isCounter=\"true\" source=\"k{at}\" target=\"{of}\"/>"
                )
            };
            elements += &counter("first", "e");
            let of = if through { "nfirst" } else { "e" };
            for at in 0..count {
                elements += &counter(&at.to_string(), of);
            }
            case(&elements)
        };
        refused_past(made, 10, 700);
    }
}

/// An away solution's text stands at each claim it supports, not only once.
#[test]
fn a_long_text_cited_once_and_used_many_times_is_refused() {
    let made = |count: usize| {
        let mut elements = String::from(
            "<argumentElement xmi:type=\"sacm:ArtifactReference\" xmi:id=\"away\" isCitation=\"true\" citedElement=\"far\"/>",
        );
        for at in 0..count {
            let _ = write!(
                elements,
                "{}<argumentElement xmi:type=\"sacm:AssertedEvidence\" xmi:id=\"e{at}\" source=\"away\" target=\"c{at}\"/>",
                bare(at)
            );
        }
        case(&format!(
            "{elements}</argumentPackage><argumentPackage xmi:id=\"other\"><name content=\"O\"/>{}",
            goal("far", &"b".repeat(100_000)).replace("sacm:Claim", "sacm:ArtifactReference")
        ))
    };
    refused_past(made, 10, 700);
}

/// The case's own text and that of a file it cites are held together.
#[test]
fn what_a_case_repeats_is_counted_with_a_linked_file() {
    let repeating = |long: usize| {
        format!(
            "{}{}</argumentPackage><argumentPackage xmi:id=\"other\"><name content=\"O\"/>{}",
            citing(200, "big"),
            goal("c0", "Safe."),
            goal("big", &"b".repeat(long))
        )
    };
    let main = |long: usize| {
        case(&format!(
            "{}{}",
            citing(1, "other.sacm#c0").replace("\"a0\"", "\"link\""),
            repeating(long)
        ))
    };
    let file = case(&repeating(100_000));
    let mut core = core();
    for (long, fits) in [(1_000, true), (100_000, false)] {
        let opened = core.open(main(long).as_bytes());
        assert!(matches!(opened, OpenResult::Opened { .. }), "{opened:?}");
        let read = core.link_file("other.sacm", file.as_bytes());
        assert_eq!(matches!(read, LinkResult::Read { .. }), fits, "{read:?}");
    }
}

#[test]
fn a_resource_cited_again_and_again_by_one_solution_is_refused() {
    // The register lists it as often as it is named.
    let cited = |times: usize| {
        with_artifacts(
            &solution("sn", &vec!["r"; times].join(" "), ""),
            &format!(
                "<artifactElement xmi:type=\"sacm:Resource\" xmi:id=\"r\"><name content=\"{}\"/></artifactElement>",
                "r".repeat(100_000)
            ),
        )
    };
    let mut core = core();
    let opened = core.open(cited(10).as_bytes());
    assert!(matches!(opened, OpenResult::Opened { .. }), "{opened:?}");
    assert_eq!(refused_with(&mut core, &cited(700)), "AF-OPEN-009");
}

#[test]
fn a_long_identifier_among_those_that_share_a_resource_is_refused() {
    let sharing = |count: usize| {
        let long = format!(
            "<taggedValue xmi:id=\"t\"><key><value content=\"assuranceForge.gsn.identifier\"/></key><content><value content=\"{}\"/></content></taggedValue>",
            "s".repeat(100_000)
        );
        let solutions: String = (0..count)
            .map(|at| solution(&format!("s{at}"), "r", if at == 0 { &long } else { "" }))
            .collect::<String>()
            + &goal("g", "Safe.")
            + &supported("g", count);
        with_artifacts(
            &solutions,
            "<artifactElement xmi:type=\"sacm:Resource\" xmi:id=\"r\"><location xmi:id=\"l\"><value content=\"r.pdf\"/></location></artifactElement>",
        )
    };
    let mut core = core();
    let opened = core.open(sharing(10).as_bytes());
    assert!(matches!(opened, OpenResult::Opened { .. }), "{opened:?}");
    let register = core.evidence().expect("open");
    let sharers = register.rows.iter().filter(|row| {
        row.locations.iter().any(|location| {
            let mut names = location.shared_with.iter();
            names.any(|name| name.len() == 100_000)
        })
    });
    assert_eq!(sharers.count(), 9, "each of the others holds it");
    assert_eq!(refused_with(&mut core, &sharing(700)), "AF-OPEN-009");
}

#[test]
fn a_report_that_covers_much_and_is_cited_by_many_is_refused() {
    let covering = |count: usize| {
        let solutions: String = (0..count)
            .map(|at| solution(&format!("s{at}"), "r", ""))
            .collect();
        let inputs: String = (0..count)
            .map(|at| format!("<artifactElement xmi:type=\"sacm:Artifact\" xmi:id=\"in{at}\"/>"))
            .collect();
        let named: Vec<String> = (0..count).map(|at| format!("in{at}")).collect();
        with_artifacts(
            &solutions,
            &format!(
                "<artifactElement xmi:type=\"sacm:Artifact\" xmi:id=\"r\"/>{inputs}<artifactElement xmi:type=\"sacm:ArtifactAssetRelationship\" xmi:id=\"covers\" source=\"r\" target=\"{}\"><taggedValue xmi:id=\"on\"><key><value content=\"assuranceForge.dependsOn\"/></key><content><value content=\"true\"/></content></taggedValue></artifactElement>",
                named.join(" ")
            ),
        )
    };
    let mut core = core();
    let opened = core.open(covering(300).as_bytes());
    assert!(matches!(opened, OpenResult::Opened { .. }), "{opened:?}");
    assert_eq!(refused_with(&mut core, &covering(1_000)), "AF-OPEN-009");
}

#[test]
fn many_justifications_of_a_strategy_argued_by_many_are_refused() {
    let justified = |count: usize| {
        let mut elements =
            String::from("<argumentElement xmi:type=\"sacm:ArgumentReasoning\" xmi:id=\"s\"/>");
        for at in 0..count {
            let _ = write!(
                elements,
                "<argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"g{at}\"/><argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"h{at}\"/><argumentElement xmi:type=\"sacm:AssertedInference\" xmi:id=\"i{at}\" source=\"h{at}\" target=\"g{at}\" reasoning=\"s\"/><argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"j{at}\" assertionDeclaration=\"axiomatic\"/>"
            );
        }
        let named: Vec<String> = (0..count).map(|at| format!("j{at}")).collect();
        let _ = write!(
            elements,
            "<argumentElement xmi:type=\"sacm:AssertedContext\" xmi:id=\"x\" source=\"{}\" target=\"s\"/>",
            named.join(" ")
        );
        case(&elements)
    };
    let mut core = core();
    let opened = core.open(justified(100).as_bytes());
    assert!(matches!(opened, OpenResult::Opened { .. }), "{opened:?}");
    assert_eq!(refused_with(&mut core, &justified(1_000)), "AF-OPEN-009");
}

/// Each file is within the limit on its ids and repeats little: one goal with
/// a long id and very many parts. Together they are over it.
#[test]
fn the_ids_of_linked_files_are_held_to_the_limit_together() {
    let notes: String = (0..500)
        .map(|at| {
            format!("<note xmi:id=\"n{at}\"><content><value content=\"n\"/></content></note>")
        })
        .collect();
    let long = "c".repeat(100_000);
    let file = case(&format!(
        "<argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"{long}\">{notes}</argumentElement>{}",
        goal("c0", "Safe.")
    ));
    let kept = ids(file.as_bytes());
    assert!(kept <= IDS_MAX && kept * 2 > IDS_MAX, "setup: {kept}");
    let citations = format!(
        "{}{}",
        citing(1, "one.sacm#c0"),
        citing(1, "two.sacm#c0").replace("\"a0\"", "\"a1\"")
    );
    let mut core = core();
    let opened = core.open(case(&citations).as_bytes());
    assert!(matches!(opened, OpenResult::Opened { .. }), "{opened:?}");
    let read = core.link_file("one.sacm", file.as_bytes());
    assert!(matches!(read, LinkResult::Read { .. }), "{read:?}");
    assert_eq!(
        core.link_file("two.sacm", file.as_bytes()),
        LinkResult::Refused {
            code: LINKED_TOO_MUCH.to_owned(),
            cause: None,
        }
    );
}

/// An interface's name stands at each citation through it.
#[test]
fn a_long_name_of_a_linked_interface_cited_many_times_is_refused() {
    let file = |long: usize| {
        case(&format!(
            "{}<argumentElement xmi:type=\"sacm:ArgumentPackageInterface\" xmi:id=\"face\" implements=\"arg\"><name content=\"{}\"/>{}</argumentElement>",
            goal("c0", "Safe."),
            "f".repeat(long),
            citing(1, "c0").replace("\"a0\"", "\"p0\"")
        ))
    };
    let mut core = core();
    let opened = core.open(case(&citing(700, "other.sacm#p0")).as_bytes());
    assert!(matches!(opened, OpenResult::Opened { .. }), "{opened:?}");
    let read = core.link_file("other.sacm", file(100).as_bytes());
    assert!(matches!(read, LinkResult::Read { .. }), "{read:?}");
    assert_eq!(
        core.link_file("other.sacm", file(100_000).as_bytes()),
        LinkResult::Refused {
            code: LINKED_TOO_MUCH.to_owned(),
            cause: None,
        }
    );
}

/// One file under many spellings is as many files, and together they may
/// hold no more than one file does.
#[test]
fn linked_files_are_held_to_the_limits_together() {
    let spelled: Vec<String> = (0..5)
        .map(|at| format!("{}other.sacm", "./".repeat(at)))
        .collect();
    let citations: String = spelled
        .iter()
        .enumerate()
        .map(|(at, part)| citing(1, &format!("{part}#c0")).replace("\"a0\"", &format!("\"a{at}\"")))
        .collect();
    let mut core = core();
    let opened = core.open(case(&citations).as_bytes());
    assert!(matches!(opened, OpenResult::Opened { .. }), "{opened:?}");
    // 400 goals have 79,800 lines: two such files are read, not a third.
    let file = dense(400, 1, false);
    let read = |core: &mut Core, at: usize| {
        matches!(
            core.link_file(&spelled[at], file.as_bytes()),
            LinkResult::Read { .. }
        )
    };
    assert!(read(&mut core, 0));
    assert!(read(&mut core, 1));
    let too_much = LinkResult::Refused {
        code: LINKED_TOO_MUCH.to_owned(),
        cause: None,
    };
    let third = core.link_file(&spelled[2], file.as_bytes());
    assert_eq!(third, too_much, "a third is over the limit");
    // One read again takes the place of what it was.
    assert!(read(&mut core, 1));
    // Bytes count, read as SACM or not: 40 MB twice.
    let junk = vec![b'x'; 40 * 1024 * 1024];
    for at in [3, 4] {
        let LinkResult::Refused { code, .. } = core.link_file(&spelled[at], &junk) else {
            panic!("junk was read");
        };
        assert_eq!(code == LINKED_TOO_MUCH, at == 4, "{at}: {code}");
    }
}

#[test]
fn a_long_value_at_very_many_tokens_is_refused_before_it_is_put_there() {
    let text = dense(2, 1, true).replace("The part is safe.", &"{a} ".repeat(10_000));
    let mut core = core();
    assert!(matches!(
        core.new_case("Shell case", "Main argument"),
        OpenResult::Opened { .. }
    ));
    let mut asked = ask();
    let revision = core.revision();
    asked.values = vec![PatternValue {
        token: "{a}".to_owned(),
        value: "a".repeat(10_000),
    }];
    assert_eq!(
        core.use_pattern(&text, &asked, revision),
        EditResult::Refused {
            code: "AF-EDIT-146".to_owned()
        }
    );
    asked.values[0].value = "the part".to_owned();
    let used = core.use_pattern(&text, &asked, revision);
    assert!(matches!(used, EditResult::Applied { .. }), "{used:?}");
}

/// A citation read through `through` interfaces, each citing in the next.
fn promoted(through: usize) -> String {
    let mut interfaces = String::new();
    for at in 0..through {
        let cited = if at + 1 == through {
            "g".to_owned()
        } else {
            format!("n{}", at + 1)
        };
        let _ = write!(
            interfaces,
            "<argumentPackage xmi:type=\"sacm:ArgumentPackageInterface\" xmi:id=\"f{at}\" implements=\"m\"><name content=\"F{at}\"/><argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"n{at}\" isCitation=\"true\" assertionDeclaration=\"asCited\" citedElement=\"{cited}\"><name content=\"N\"/></argumentElement></argumentPackage>"
        );
    }
    case(&format!(
        "{}</argumentPackage>{interfaces}<argumentPackage xmi:id=\"m\"><name content=\"M\"/>{}",
        citing(1, "n0"),
        goal("g", "The part is safe.")
    ))
}

#[test]
fn a_citation_is_read_through_a_hundred_interfaces_and_no_more() {
    let shown = |through: usize| {
        let document = xmi::read(promoted(through).as_bytes(), &ReadOptions::default())
            .expect("setup")
            .into_document();
        let view = af_gsn::view::view(&document, "en");
        let citation = view.nodes.iter().find(|node| node.id == "a0");
        citation.expect("the citation is drawn").away.is_some()
    };
    assert!(shown(1));
    assert!(shown(100));
    assert!(!shown(101));
}

/// 5,000 citations in interfaces, or modules in one pattern, whose container
/// has an id of `long` bytes.
fn held_by_a_long_id(pattern: bool, long: usize) -> String {
    let id = "p".repeat(long);
    let mut held = String::new();
    for at in 0..5_000 {
        let _ = if pattern {
            write!(
                held,
                "<argumentPackage xmi:id=\"m{at}\" isAbstract=\"true\"><name content=\"M{at}\"/><argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"c{at}\" isAbstract=\"true\"/></argumentPackage>"
            )
        } else {
            write!(
                held,
                "<argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"n{at}\" isCitation=\"true\" assertionDeclaration=\"asCited\" citedElement=\"top\"/>"
            )
        };
    }
    let elements = if pattern {
        format!(
            "</argumentPackage><assuranceCasePackage xmi:id=\"{id}\" isAbstract=\"true\"><name content=\"P\"/>{held}</assuranceCasePackage><argumentPackage xmi:id=\"last\"><name content=\"L\"/>"
        )
    } else {
        format!(
            "{}</argumentPackage><argumentPackage xmi:type=\"sacm:ArgumentPackageInterface\" xmi:id=\"{id}\" implements=\"arg\"><name content=\"I\"/>{held}</argumentPackage><argumentPackage xmi:id=\"last\"><name content=\"L\"/>",
            goal("top", "Safe.")
        )
    };
    case(&elements)
}

#[test]
fn a_long_id_of_an_interface_or_a_pattern_is_refused_at_many_elements() {
    for pattern in [false, true] {
        let mut core = core();
        let opened = core.open(held_by_a_long_id(pattern, 1_000).as_bytes());
        assert!(matches!(opened, OpenResult::Opened { .. }), "{opened:?}");
        assert_eq!(
            refused_with(&mut core, &held_by_a_long_id(pattern, 15_000)),
            "AF-OPEN-009",
            "pattern: {pattern}"
        );
    }
}

#[test]
fn the_uses_of_a_term_with_a_long_id_are_bounded() {
    // One term of a 10,000-byte id, used 20,000 times: 200 MB of ids.
    let id = "t".repeat(10_000);
    let elements = format!(
        "{}</argumentPackage><terminologyPackage xmi:id=\"terms\"><name content=\"T\"/><terminologyElement xmi:type=\"sacm:Term\" xmi:id=\"{id}\" value=\"brake\"><name content=\"brake\"/></terminologyElement></terminologyPackage><argumentPackage xmi:id=\"last\"><name content=\"L\"/>",
        goal("top", &"brake ".repeat(20_000))
    );
    let mut core = core();
    let opened = core.open(case(&elements).as_bytes());
    assert!(matches!(opened, OpenResult::Opened { .. }), "{opened:?}");
    let said = serde_json::to_string(&core.term_uses().expect("a case is open"))
        .expect("the uses as JSON")
        .len();
    assert!((1_000_000..40_000_000).contains(&said), "{said} bytes");
}

#[test]
fn the_ids_a_read_would_keep_are_counted_from_the_text() {
    let counted = |text: &str| ids(text.as_bytes());
    // The longest id for each element, end tags and what is no tag left out.
    assert_eq!(counted("<a xmi:id=\"12345\"><b x:id = '123'/><c/></a>"), 15);
    assert_eq!(
        counted("<!-- <x id=\"123456789\"> --><a id=\"12\"/><![CDATA[<b id=\"1234567\">]]>"),
        2
    );
    // An id within another attribute's text is none, and a `>` in one ends
    // no tag.
    assert_eq!(counted("<a t=\"id='1234' > \" id='12'/>"), 2);
    assert_eq!(counted("<a name=\"a long text, no id\"/>"), 0);
    assert_eq!(counted("no tag"), 0);
    // UTF-16 with its mark, either way round, as libSACM reads it.
    let units = || "\u{feff}<a id=\"123\"/>".encode_utf16();
    let little: Vec<u8> = units().flat_map(u16::to_le_bytes).collect();
    let big: Vec<u8> = units().flat_map(u16::to_be_bytes).collect();
    assert_eq!((ids(&little), ids(&big)), (3, 3));
    // Cut off anywhere, it still ends.
    let whole = "<!-- c --><?p?><a xmi:id=\"12\"><![CDATA[x]]></a>";
    for end in 0..whole.len() {
        let _ = counted(&whole[..end]);
        let _ = ids_by_path(&whole.as_bytes()[..end]);
    }
}

#[test]
fn a_file_whose_ids_a_read_would_keep_too_much_of_is_refused_before_it_is_read() {
    // 5,000 modules in a pattern whose id is of 60,000 bytes, each with a goal.
    let xml = held_by_a_long_id(true, 60_000);
    let OpenResult::Refused(refusal) = core().open(xml.as_bytes()) else {
        panic!("opened");
    };
    assert_eq!(refusal.code, "AF-OPEN-009");
    // The limit it names is that of the ids, not of the view's text.
    assert_eq!(
        refusal.arguments[1].value,
        ArgumentValue::Count(IDS_MAX as u64)
    );
    assert_eq!(
        core().pattern_summary(&xml),
        PatternSummaryResult::Refused {
            code: "AF-EDIT-146".to_owned()
        }
    );
}

#[test]
fn a_metamodel_file_with_very_many_paths_to_a_long_id_is_refused_before_it_is_read() {
    // `path` in a reference leads to the root element, whose id is of 60,000
    // bytes, 10,000 times over: 600 MB from a file of a hundred kilobytes.
    let file = |path: &str, times: usize| {
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><sacm:AssuranceCasePackage xmi:version=\"2.0\" xmlns:xmi=\"http://www.omg.org/XMI\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" xmlns:sacm=\"http://www.omg.org/spec/SACM/20220301\" xmlns:gsn_=\"http://scsc.acwg.gsn/2.0\" xmi:id=\"{}\"><name content=\"Case\"/><argumentPackage xsi:type=\"gsn_:Module\" xmi:id=\"pkg\"><name content=\"A\"/><argumentElement xsi:type=\"gsn_:Goal\" xmi:id=\"g\"><name content=\"G1\"/></argumentElement><argumentElement xsi:type=\"sacm:AssertedInference\" xmi:id=\"i\" source=\"{}\" target=\"g\"/></argumentPackage></sacm:AssuranceCasePackage>",
            "r".repeat(60_000),
            path.repeat(times)
        )
    };
    for path in ["/ ", "&#47;&#32;"] {
        let OpenResult::Refused(refusal) = core().open(file(path, 10_000).as_bytes()) else {
            panic!("opened: {path}");
        };
        assert_eq!(refusal.code, "AF-OPEN-009");
        assert_eq!(
            refusal.arguments[1].value,
            ArgumentValue::Count(IDS_MAX as u64)
        );
    }
    // Read strictly, no path is followed; and a statement's words are none.
    let few = file("/ ", 3);
    assert_eq!(ids(few.as_bytes()), 60_000 * 7);
    assert_eq!(ids_by_path(few.as_bytes()), 60_000 * 10);
    let said = few.replace("G1", &"The brake holds. ".repeat(1_000));
    assert_eq!(ids_by_path(said.as_bytes()), 60_000 * 10);
}
