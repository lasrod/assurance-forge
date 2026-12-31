//! The pattern library through the contract (pattern templates plan, T6;
//! TP9): a pattern file's summary read from its bytes, as the Patterns panel
//! lists it, and the pattern shipped with the application, "argument over
//! each item", which reads strictly, has nothing wrong with it and is used
//! on a Goal of a case with a list.

use af_api::Core;
use af_api::contract::{
    EditResult, OpenResult, PatternBall, PatternFormResult, PatternSummary, PatternSummaryResult,
    PatternUseAsk, PatternValue, Problem, ProblemSeverity, ProblemSource, WriteResult,
};
use af_layout::Style;

/// The pattern the interface's build ships (`ui/src/patterns/`).
const SHIPPED: &str = include_str!("../../../ui/src/patterns/argument-over-each-item.sacm");

fn testdata(name: &str) -> String {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn summary(core: &Core, text: &str) -> PatternSummary {
    match core.pattern_summary(text) {
        PatternSummaryResult::Summary { summary } => *summary,
        PatternSummaryResult::Refused { code } => panic!("a summary, not {code}"),
    }
}

/// The codes of its errors and warnings: what the library marks it for.
/// SCCG's pre-checks are information, and whether they are quiet in a
/// pattern is an open question of the plan.
fn codes(summary: &PatternSummary) -> Vec<&str> {
    summary
        .problems
        .iter()
        .filter(|problem| problem.severity != ProblemSeverity::Info)
        .map(|problem| problem.code.as_str())
        .collect()
}

/// Whether every piece of information is one of SCCG's pre-checks.
fn only_prechecks(problems: &[Problem]) -> bool {
    problems
        .iter()
        .filter(|problem| problem.severity == ProblemSeverity::Info)
        // Its texts carry no language, which it is offered to tag (#1307).
        .filter(|problem| problem.code != "AF-LANG-001")
        .all(|problem| problem.source == ProblemSource::Guidelines)
}

fn value(token: &str, value: &str) -> PatternValue {
    PatternValue {
        token: token.to_owned(),
        value: value.to_owned(),
    }
}

/// #1190 (WCAG 3.1.2): the summary says the language of the name and of the
/// intent read, none for a name in none.
#[test]
fn issue_1190_a_summary_says_the_language_of_its_name_and_intent() {
    let core = Core::without_fonts(Style::default(), "ja");
    let shipped = summary(&core, SHIPPED);
    assert_eq!(shipped.name_language, None);
    assert_eq!(shipped.intent_language.as_deref(), Some("ja"));
    assert_eq!(shipped.applicability_language.as_deref(), Some("ja"));
    assert_eq!(shipped.consequences_language.as_deref(), Some("ja"));
    let name = r#"<name content="Argument over each item" />"#;
    assert!(SHIPPED.contains(name), "setup: the file's name");
    let german = SHIPPED.replacen(name, r#"<name lang="de" content="Je Element" />"#, 1);
    assert_eq!(summary(&core, &german).name_language.as_deref(), Some("de"));
    // Each topic says its own language, not another's (#1973).
    let own = "<value lang=\"ja\" content=\"各項目の主張を展開し";
    assert!(SHIPPED.contains(own), "setup: the file's consequences");
    let english = SHIPPED.replacen(own, &own.replace("ja", "fr"), 1);
    let read = summary(&core, &english);
    assert_eq!(read.applicability_language.as_deref(), Some("ja"));
    assert_eq!(read.consequences_language.as_deref(), Some("en"));
}

#[test]
fn the_shipped_pattern_reads_strictly_and_has_nothing_wrong_with_it() {
    let mut core = Core::without_fonts(Style::default(), "en");
    let OpenResult::Opened {
        view_codes,
        pattern,
        ..
    } = core.open(SHIPPED.as_bytes())
    else {
        panic!("it opens");
    };
    assert_eq!(view_codes, 0, "everything drawn");
    assert!(pattern.is_some(), "it opens as a pattern");
    // What libSACM reported reading it is in the list too: nothing.
    let problems = core.problems().expect("open");
    assert_eq!(
        (problems.counts.errors, problems.counts.warnings),
        (0, 0),
        "read strictly, and its own checks say nothing: {:?}",
        problems.problems
    );
    assert!(only_prechecks(&problems.problems));

    let shipped = summary(&core, SHIPPED);
    assert_eq!(shipped.name.as_deref(), Some("Argument over each item"));
    assert_eq!(
        shipped.identifier.as_deref(),
        Some("argument-over-each-item")
    );
    assert_eq!(shipped.version.as_deref(), Some("1.0"));
    assert_eq!(
        shipped.intent.as_deref(),
        Some("Argue that a claim holds for every item of a list, with one branch for each item.")
    );
    // When it can be used and what it leaves open (#1973).
    assert_eq!(
        shipped.applicability.as_deref(),
        Some(
            "A claim about every item of a set that one list names in full, such as commands, hazards or requirements."
        )
    );
    assert_eq!(
        shipped.consequences.as_deref(),
        Some(
            "Each item's claim is to be developed, and the claim that the list is complete is to be supported."
        )
    );
    assert_eq!(codes(&shipped), Vec::<&str>::new());
    assert_eq!((shipped.counts.errors, shipped.counts.warnings), (0, 0));
    // The same list the pattern has open.
    assert_eq!(shipped.problems, problems.problems);
    assert_eq!(shipped.unusable, None);
    assert!(shipped.content.starts_with("sha256:"));

    // Written by the checked write and read back, it is the same pattern.
    let WriteResult::Written { xmi, .. } = core.write() else {
        panic!("written");
    };
    assert_eq!(summary(&core, &xmi).content, shipped.content);

    // Its intent in Japanese, as a statement is read.
    let japanese = Core::without_fonts(Style::default(), "ja");
    assert_eq!(
        summary(&japanese, SHIPPED).intent.as_deref(),
        Some("一覧のすべての項目について主張が成り立つことを、項目ごとに 1 つの枝で論証する。")
    );
}

#[test]
fn the_shipped_pattern_is_used_on_a_goal_with_a_list() {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(matches!(
        core.new_case("Shell case", "Main argument"),
        OpenResult::Opened { .. }
    ));
    let goal = core.outline().expect("open").rows[0].id.clone();

    let PatternFormResult::Form { form } = core.pattern_form(SHIPPED) else {
        panic!("a form");
    };
    let asked: Vec<&str> = form
        .parameters
        .iter()
        .map(|each| each.token.as_str())
        .collect();
    assert_eq!(asked, ["{list}", "{property}"]);
    assert_eq!(form.balls.len(), 1);
    assert_eq!(form.balls[0].element, "G2");
    let columns: Vec<&str> = form.balls[0]
        .parameters
        .iter()
        .map(|each| each.token.as_str())
        .collect();
    assert_eq!(columns, ["{item}"]);
    assert_eq!(
        form.balls[0].label.as_deref(),
        Some("one per item that {list} names")
    );

    let ask = PatternUseAsk {
        goal: Some(goal.clone()),
        values: vec![
            value("{list}", "the command table"),
            value("{property}", "is acceptably secure"),
        ],
        balls: vec![PatternBall::Many {
            element: "G2".to_owned(),
            within: Vec::new(),
            instances: ["open_case", "save_case", "close_case"]
                .into_iter()
                .map(|command| vec![value("{item}", command)])
                .collect(),
        }],
        choices: Vec::new(),
        take_statement: true,
        instantiate: false,
    };
    let revision = core.revision();
    let EditResult::Applied { element, .. } = core.use_pattern(SHIPPED, &ask, revision) else {
        panic!("applied");
    };
    assert_eq!(element.as_deref(), Some(goal.as_str()));
    let rows = core.outline().expect("open").rows;
    let statements: Vec<&str> = rows
        .iter()
        .filter_map(|row| row.statement.as_deref())
        .collect();
    for wanted in [
        "Every item that the command table names is acceptably secure.",
        "Argument over each item that the command table names.",
        "The items the command table names.",
        "open_case is acceptably secure.",
        "save_case is acceptably secure.",
        "close_case is acceptably secure.",
        "the command table names every item that the claim is about.",
    ] {
        assert!(statements.contains(&wanted), "{wanted} in {statements:?}");
    }
    // The Goal, the Strategy, the Context, three items and the list's completeness.
    assert_eq!(rows.len(), 7);
    // No token is left in the case (AF-GSN-033).
    assert!(
        core.problems()
            .expect("open")
            .problems
            .iter()
            .all(|problem| problem.code != "AF-GSN-033")
    );
}

#[test]
fn what_is_not_a_pattern_file_has_no_summary() {
    let core = Core::without_fonts(Style::default(), "en");
    for text in [
        testdata("sacm_example_core_argument.sacm.xmi"),
        "not SACM".to_owned(),
        String::new(),
    ] {
        assert_eq!(
            core.pattern_summary(&text),
            PatternSummaryResult::Refused {
                code: "AF-EDIT-094".to_owned()
            }
        );
    }
}

#[test]
fn the_summary_says_what_is_wrong_with_a_pattern_and_why_it_cannot_be_used() {
    let core = Core::without_fonts(Style::default(), "en");
    // No version: the check says so, and Use pattern… refuses it.
    let unversioned = SHIPPED.replace(
        r#"<taggedValue xmi:id="tv_pattern_version"><key><value content="assuranceForge.pattern.version" /></key><content><value content="1.0" /></content></taggedValue>"#,
        "",
    );
    assert_ne!(unversioned, SHIPPED, "setup");
    let read = summary(&core, &unversioned);
    assert_eq!(read.version, None);
    assert_eq!(codes(&read), ["AF-GSN-031"]);
    assert_eq!(read.counts.warnings, 1);
    assert_eq!(read.unusable.as_deref(), Some("AF-EDIT-095"));

    // A token no parameter declares: a problem, and the pattern still usable.
    let undeclared = SHIPPED.replace("{item} {property}.", "{item} {property} in {mode}.");
    assert_ne!(undeclared, SHIPPED, "setup");
    let read = summary(&core, &undeclared);
    assert_eq!(codes(&read), ["AF-GSN-027"]);
    assert_eq!(read.unusable, None);
}

#[test]
fn the_content_is_the_same_however_ids_are_written_and_not_when_a_text_differs() {
    let core = Core::without_fonts(Style::default(), "en");
    let shipped = summary(&core, SHIPPED).content;
    // Another id for an element that a line names, and a gid added.
    let renamed = SHIPPED
        .replace(r#"xmi:id="C1""#, r#"xmi:id="ListContext""#)
        .replace(r#"source="C1""#, r#"source="ListContext""#)
        .replace(
            r#"xmi:id="G3" isAbstract="true""#,
            r#"xmi:id="G3" gid="complete" isAbstract="true""#,
        );
    assert_ne!(renamed, SHIPPED, "setup");
    assert_eq!(summary(&core, &renamed).content, shipped);
    // The label names its constraint by id: another id for both is the same.
    let relabelled = SHIPPED.replace("ic_G2_label", "ic_label");
    assert_eq!(summary(&core, &relabelled).content, shipped);

    // Another statement is another pattern.
    let changed = SHIPPED.replace("The items {list} names.", "The items {list} lists.");
    assert_ne!(changed, SHIPPED, "setup");
    assert_ne!(summary(&core, &changed).content, shipped);
    // So is another line: G3 under the Strategy no longer.
    let unlinked = SHIPPED.replace(r#"source="G2 G3""#, r#"source="G2""#);
    assert_ne!(unlinked, SHIPPED, "setup");
    assert_ne!(summary(&core, &unlinked).content, shipped);
}
