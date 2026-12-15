//! The problem list, against the plan's "Done when" 2: one list from four
//! sources, ordered by severity and source, the same on every derivation.

use af_gsn::ElementKind;
use af_gsn::commands::{self, Target};
use af_gsn::view::view;
use af_problems::{Options, Problem, Severity, Source, problems};
use sacm::xmi::{self, Mode, ReadOptions};

fn read(name: &str) -> (Vec<sacm::diagnostic::Diagnostic>, sacm::model::Document) {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    match xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => (output.diagnostics().to_vec(), output.into_document()),
        Err(error) => panic!("setup: {name}: {error:?}"),
    }
}

fn list(name: &str) -> Vec<Problem> {
    let (diagnostics, document) = read(name);
    problems(
        &diagnostics,
        &document,
        &view(&document, "en"),
        Options::default(),
    )
}

const SAMPLES: [&str; 7] = [
    "assurance-forge-example.sacm.xmi",
    "sacm_example_core_argument.sacm.xmi",
    "sample.sacm.xmi",
    "gallery-roots-and-cycle.sacm.xmi",
    "oasc-ja.sacm.xmi",
    "open-autonomy-safety-case.updated.v2.sacm.xmi",
    "safety-case-sanitized-strict.sacm.xmi",
];

#[test]
fn the_list_is_ordered_by_severity_then_source_and_the_same_each_time() {
    for name in SAMPLES {
        let first = list(name);
        assert_eq!(first, list(name), "{name}: derived twice, differs");
        let keys: Vec<(Severity, Source)> = first
            .iter()
            .map(|problem| (problem.severity, problem.source))
            .collect();
        let mut sorted = keys.clone();
        sorted.sort();
        assert_eq!(keys, sorted, "{name}");
    }
}

#[test]
fn the_core_sample_lists_its_gsn_defects_first_and_what_libsacm_found() {
    let found = list("sacm_example_core_argument.sacm.xmi");
    let gsn: Vec<(&str, Severity, &[String])> = found
        .iter()
        .filter(|problem| problem.source == Source::Gsn)
        .map(|problem| {
            (
                problem.code.as_str(),
                problem.severity,
                problem.elements.as_slice(),
            )
        })
        .collect();
    assert_eq!(
        gsn,
        [
            (
                "AF-GSN-004",
                Severity::Error,
                ["cl_sub_1".to_owned(), "cl_assumption_1".to_owned()].as_slice()
            ),
            (
                "AF-GSN-010",
                Severity::Warning,
                ["cl_sub_2".to_owned()].as_slice()
            ),
        ]
    );
    let first = &found[0];
    assert_eq!(first.code, "AF-GSN-004");
    assert_eq!(first.requirement.as_deref(), Some("GSN3-CORE-015"));
    assert_eq!(first.relationship.as_deref(), Some("inf_2"));
}

#[test]
fn what_libsacm_reports_keeps_its_code_template_arguments_ids_and_place() {
    // Validation of the large case reports SACM-MULT-001 (a Claim with two
    // descriptions), naming the Claim.
    let found = list("safety-case-sanitized-strict.sacm.xmi");
    let sacm: Vec<&Problem> = found
        .iter()
        .filter(|problem| problem.source == Source::Sacm)
        .collect();
    assert!(
        !sacm.is_empty(),
        "setup: the large case has validation findings"
    );
    for problem in sacm {
        assert!(problem.code.starts_with("SACM-"), "{problem:?}");
        // Codes and names, never libSACM's English sentences.
        for (name, _) in &problem.arguments {
            assert!(
                !["error", "message", "reason", "detail", "label"].contains(&name.as_str()),
                "{problem:?}"
            );
        }
        assert!(problem.template.is_some(), "{problem:?}");
        assert!(!problem.elements.is_empty(), "{problem:?}");
    }
}

#[test]
fn a_read_diagnostic_is_listed_with_where_it_is_in_the_file() {
    // A Claim with no xmi:id: libSACM gives it one, and says so (SACM-XMI-004,
    // information), at the element's start tag on line 5.
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim"><name content="G"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let output = match xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => output,
        Err(error) => panic!("setup: {error:?}"),
    };
    let diagnostics = output.diagnostics().to_vec();
    assert_eq!(diagnostics.len(), 1, "setup: {diagnostics:?}");
    let document = output.into_document();
    let found = problems(
        &diagnostics,
        &document,
        &view(&document, "en"),
        Options::default(),
    );
    // Its texts with no language are about the file as read too (#1307).
    let read: Vec<&Problem> = found
        .iter()
        .filter(|problem| problem.source == Source::Read && problem.code != af_problems::UNTAGGED)
        .collect();
    assert_eq!(read.len(), 1, "{found:#?}");
    let problem = read[0];
    assert_eq!(problem.code, "SACM-XMI-004");
    assert_eq!(problem.severity, Severity::Info);
    assert_eq!(problem.line, Some(5));
    assert!(problem.column.is_some());
    assert!(problem.template.is_some());
    assert_eq!(problem.elements.len(), 1);
    // Information comes after the GSN problems and libSACM's validation,
    // and before the sources after it (P6, PL1): here a pre-check's.
    let at = |source: Source| found.iter().position(|problem| problem.source == source);
    let read_at = at(Source::Read);
    assert!(
        found
            .iter()
            .enumerate()
            .filter(|(_, problem)| matches!(problem.source, Source::Gsn | Source::Sacm))
            .all(|(index, _)| Some(index) < read_at)
    );
    assert!(read_at < at(Source::Guidelines), "{found:#?}");
}

#[test]
fn the_editors_own_placeholder_is_not_a_problem_but_the_strategy_without_a_goal_is() {
    let (_, mut document) = read("sacm_example_core_argument.sacm.xmi");
    let now = view(&document, "en");
    let added = match commands::add(
        &mut document,
        &now,
        Target::Node("cl_sub_1"),
        ElementKind::Strategy,
    ) {
        Ok(added) => added,
        Err(error) => panic!("setup: {error}"),
    };
    let after = view(&document, "en");
    let found = problems(&[], &document, &after, Options::default());
    assert!(
        found.iter().all(|problem| problem.code != "AF-VIEW-014"),
        "{found:#?}"
    );
    assert!(found.iter().any(|problem| problem.code == "AF-GSN-008"
        && problem.severity == Severity::Warning
        && problem.elements == [added.element.clone()]));
}

#[test]
fn what_the_diagram_does_not_draw_is_information() {
    for name in SAMPLES {
        for problem in list(name)
            .iter()
            .filter(|problem| problem.source == Source::Diagram)
        {
            assert_eq!(problem.severity, Severity::Info, "{name}: {problem:?}");
            assert!(problem.code.starts_with("AF-VIEW-"), "{name}: {problem:?}");
            assert_eq!(problem.elements.len(), 1);
        }
    }
}

/// A GSN problem as its code, severity, requirement, elements and arguments.
type Said = (
    String,
    Severity,
    Option<String>,
    Vec<String>,
    Vec<(String, af_problems::Value)>,
);

#[test]
fn the_away_checks_name_the_requirement_of_their_kind_and_which_own_texts_differ() {
    // Modular plan M5: AF-GSN-014 at each line from the developed away goal,
    // an error under the away goal's requirement; AF-GSN-015 at the away
    // solution, a warning under the away solution's, saying which of its
    // own texts differ, the same whatever language is shown.
    let (diagnostics, document) = read("modular-checks.sacm.xmi");
    let mut said = Vec::new();
    for language in ["en", "ja"] {
        let found = problems(
            &diagnostics,
            &document,
            &view(&document, language),
            Options::default(),
        );
        let gsn: Vec<Said> = found
            .into_iter()
            .filter(|problem| problem.source == Source::Gsn)
            .map(|problem| {
                (
                    problem.code,
                    problem.severity,
                    problem.requirement,
                    problem.elements,
                    problem.arguments,
                )
            })
            .collect();
        said.push(gsn);
    }
    let row = |code: &str,
               severity,
               requirement: &str,
               elements: &[&str],
               arguments: Vec<(String, af_problems::Value)>| {
        (
            code.to_owned(),
            severity,
            Some(requirement.to_owned()),
            elements
                .iter()
                .map(|id| (*id).to_owned())
                .collect::<Vec<_>>(),
            arguments,
        )
    };
    assert_eq!(
        said[0],
        [
            row(
                "AF-GSN-014",
                Severity::Error,
                "GSN3-MOD-003",
                &["away_goal", "G2"],
                Vec::new()
            ),
            row(
                "AF-GSN-014",
                Severity::Error,
                "GSN3-MOD-003",
                &["away_goal", "C1"],
                Vec::new()
            ),
            row(
                "AF-GSN-015",
                Severity::Warning,
                "GSN3-MOD-004",
                &["away_solution"],
                vec![(
                    "differs".to_owned(),
                    af_problems::Value::Text("identifier statement".to_owned())
                )]
            ),
        ]
    );
    assert_eq!(said[0], said[1]);
}

/// A pattern used in a case (pattern templates plan, T4; TP13, TP14): the
/// copy's identifiers are counted apart from the case's, which also has a
/// G1, and its uninstantiated nodes are in place in it; the instances,
/// numbered after the case's, are found nothing.
#[test]
fn a_pattern_package_is_checked_on_its_own() {
    let (_, pattern) = read("pattern-use.sacm.xmi");
    let made = commands::new_case("Shell case", "Main argument").expect("made");
    let mut document = made.document;
    let value = |token: &str, value: &str| (token.to_owned(), value.to_owned());
    let values = vec![value("{list}", "the shell's command table")];
    let balls = vec![
        commands::BallAnswer::Optional {
            element: "A1".to_owned(),
            within: Vec::new(),
            included: true,
        },
        commands::BallAnswer::Many {
            element: "G2".to_owned(),
            within: Vec::new(),
            instances: vec![
                vec![value("{command}", "open_case")],
                vec![value("{command}", "save_case")],
            ],
        },
    ];
    let shown = view(&document, "en");
    let used = commands::use_pattern(
        &mut document,
        &shown,
        &commands::PatternUse {
            pattern: &pattern,
            goal: Some(&made.goal),
            package: None,
            values: &values,
            balls: &balls,
            choices: &[],
            take_statement: true,
            language: "en",
        },
        "en",
    )
    .expect("used");
    // The copy keeps the pattern's ids where they are free: its G1 is
    // there beside the case's.
    let copy = af_gsn::view::pattern_view(&document, &used.copy, "en").expect("the copy");
    assert!(copy.nodes.iter().any(|node| node.identifier == "G1"));
    let found = problems(&[], &document, &view(&document, "en"), Options::default());
    let codes: Vec<(&str, &[String])> = found
        .iter()
        .map(|problem| (problem.code.as_str(), problem.elements.as_slice()))
        .collect();
    assert!(
        found
            .iter()
            .all(|problem| !["AF-GSN-009", "AF-GSN-011"].contains(&problem.code.as_str())),
        "{codes:?}"
    );
    // The pattern has nothing for its checks to say, in its file or here.
    assert!(
        found.iter().all(|problem| problem
            .elements
            .iter()
            .all(|id| af_terms::scope::pattern_package_id(&document, id).is_none())),
        "{codes:?}"
    );
}

/// Two versions of a pattern used in one case each declare `{command}` and
/// `{list}`: each pattern package's terms are a scope of their own (TP5),
/// so AF-GLOS-001, terms written alike, says nothing of them, nor of the
/// case's own term written as one of them.
#[test]
fn the_terms_of_two_pattern_packages_are_each_their_own() {
    let path = format!(
        "{}/../../testdata/sacm/pattern-use.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    let later = text
        .replace(r#"<value content="1.1" />"#, r#"<value content="1.2" />"#)
        .replace(
            "acts only on the open case.",
            "acts on the open case alone.",
        );
    assert_ne!(later, text, "setup: the version");
    let strict = |text: &str| {
        xmi::read(
            text.as_bytes(),
            &ReadOptions::default().with_mode(Mode::Strict),
        )
        .unwrap_or_else(|error| panic!("{error:?}"))
        .into_document()
    };
    let made = commands::new_case("Shell case", "Main argument").expect("made");
    let mut document = made.document;
    // The case's own term, written as the patterns' parameter is.
    af_terms::edit::add_term(
        &mut document,
        af_terms::edit::Place {
            package: None,
            new_package_name: "Glossary",
        },
        "List",
        "{list}",
    )
    .expect("added");
    let value = |token: &str, value: &str| (token.to_owned(), value.to_owned());
    let values = vec![value("{list}", "the shell's command table")];
    let balls = vec![
        commands::BallAnswer::Optional {
            element: "A1".to_owned(),
            within: Vec::new(),
            included: false,
        },
        commands::BallAnswer::Many {
            element: "G2".to_owned(),
            within: Vec::new(),
            instances: vec![vec![value("{command}", "open_case")]],
        },
    ];
    for (pattern, goal) in [
        (strict(&text), Some(made.goal.as_str())),
        (strict(&later), None),
    ] {
        let shown = view(&document, "en");
        commands::use_pattern(
            &mut document,
            &shown,
            &commands::PatternUse {
                pattern: &pattern,
                goal,
                package: None,
                values: &values,
                balls: &balls,
                choices: &[],
                take_statement: false,
                language: "en",
            },
            "en",
        )
        .expect("used");
    }
    assert_eq!(af_terms::scope::pattern_packages(&document).len(), 2);
    let found = problems(&[], &document, &view(&document, "en"), Options::default());
    assert!(
        found.iter().all(|problem| problem.code != "AF-GLOS-001"),
        "{:?}",
        found
            .iter()
            .map(|problem| (&problem.code, &problem.elements))
            .collect::<Vec<_>>()
    );
}

/// A defect inside a pattern package, written there by another tool, is
/// found by the package's own checks (TP8, TP13): two of its nodes with one
/// identifier, which the case's own G2 does not clash with.
#[test]
fn a_pattern_packages_own_defect_is_found_in_it() {
    let (_, pattern) = read("pattern-use.sacm.xmi");
    let made = commands::new_case("Shell case", "Main argument").expect("made");
    let mut document = made.document;
    let value = |token: &str, value: &str| (token.to_owned(), value.to_owned());
    let values = vec![value("{list}", "the shell's command table")];
    let balls = vec![
        commands::BallAnswer::Optional {
            element: "A1".to_owned(),
            within: Vec::new(),
            included: true,
        },
        commands::BallAnswer::Many {
            element: "G2".to_owned(),
            within: Vec::new(),
            instances: vec![vec![value("{command}", "open_case")]],
        },
    ];
    let shown = view(&document, "en");
    let used = commands::use_pattern(
        &mut document,
        &shown,
        &commands::PatternUse {
            pattern: &pattern,
            goal: Some(&made.goal),
            package: None,
            values: &values,
            balls: &balls,
            choices: &[],
            take_statement: false,
            language: "en",
        },
        "en",
    )
    .expect("used");
    let copy = af_gsn::view::pattern_view(&document, &used.copy, "en").expect("the copy");
    let g3 = copy
        .nodes
        .iter()
        .find(|node| node.identifier == "G3")
        .map(|node| node.id.clone())
        .expect("the copy's G3");
    sacm::edit::apply(
        &mut document,
        sacm::edit::CreateTaggedValue::new(
            g3.as_str(),
            sacm::model::LangString::new("assuranceForge.gsn.identifier"),
            sacm::model::MultiLangString::from_iter([sacm::model::LangString::new("G2")]),
        ),
    )
    .expect("tagged");
    let found = problems(&[], &document, &view(&document, "en"), Options::default());
    let clash: Vec<&Problem> = found
        .iter()
        .filter(|problem| problem.code == "AF-GSN-009")
        .collect();
    assert_eq!(clash.len(), 1, "{found:?}");
    assert!(
        clash[0]
            .elements
            .iter()
            .all(
                |id| af_terms::scope::pattern_package_id(&document, id).as_deref()
                    == Some(used.copy.as_str())
            ),
        "{clash:?}"
    );
}

/// An AF-GSN-034 problem: its elements, its relationship, its arguments.
type Defeat = (
    Vec<String>,
    Option<String>,
    Vec<(String, af_problems::Value)>,
);

#[test]
fn a_defeat_no_challenge_targets_is_a_gsn_warning_with_its_requirement() {
    // G7 of the challenges plan (DF6): AF-GSN-034, a warning under the
    // defeated decorator's requirement; a line says it is one.
    let found: Vec<Problem> = list("defeat.sacm.xmi")
        .into_iter()
        .filter(|problem| problem.code == "AF-GSN-034")
        .collect();
    let line = || {
        vec![(
            "line".to_owned(),
            af_problems::Value::Text("true".to_owned()),
        )]
    };
    let said: Vec<Defeat> = found
        .iter()
        .map(|problem| {
            assert_eq!(problem.source, Source::Gsn);
            assert_eq!(problem.severity, Severity::Warning);
            assert_eq!(problem.requirement.as_deref(), Some("GSN3-DIA-007"));
            (
                problem.elements.clone(),
                problem.relationship.clone(),
                problem.arguments.clone(),
            )
        })
        .collect();
    let node = |id: &str| (vec![id.to_owned()], None, Vec::new());
    assert_eq!(
        said,
        vec![
            node("A1"),
            node("J1"),
            node("G3"),
            node("G4"),
            node("G5"),
            (
                vec!["G1".to_owned(), "C1".to_owned()],
                Some("X1".to_owned()),
                line()
            ),
            (
                vec!["CG3".to_owned(), "G6".to_owned()],
                Some("CH4".to_owned()),
                line()
            ),
        ]
    );
}

#[test]
fn an_ev8_candidate_for_a_location_on_a_branch_names_the_branch_and_the_location() {
    // Issue #998: the Guidelines' candidate says which branch, so the
    // frontend can say to pin it; one found by EV.8's words names none.
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1" referencedArtifactElement="R1"><name content="Sn1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn2" referencedArtifactElement="R2"><name content="Sn2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1" source="Sn1 Sn2" target="G1"><name content="AE1"/></argumentElement>
  </argumentPackage>
  <artifactPackage xmi:id="ap"><name content="Artifacts"/>
    <artifactElement xmi:type="sacm:Resource" xmi:id="R1"><name content="Tests"/><location xmi:id="l1"><value lang="en" content="https://github.com/o/r/blob/main/tests/braking.rs#L12"/></location></artifactElement>
    <artifactElement xmi:type="sacm:Resource" xmi:id="R2"><name content="Plan"/><location xmi:id="l2"><value lang="en" content="https://wiki.example.org/braking#sec-2"/></location></artifactElement>
  </artifactPackage>
</sacm:AssuranceCasePackage>"#;
    let document = xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"))
    .into_document();
    let found = problems(&[], &document, &view(&document, "en"), Options::default());
    let ev8: Vec<&Problem> = found
        .iter()
        .filter(|problem| {
            problem.source == Source::Guidelines && problem.code == "check-evidence-state-fixed"
        })
        .collect();
    let text = |value: &str| af_problems::Value::Text(value.to_owned());
    assert_eq!(ev8.len(), 2, "{found:#?}");
    assert_eq!(ev8[0].elements, ["Sn1"]);
    assert_eq!(
        ev8[0].arguments,
        [
            ("branch".to_owned(), text("main")),
            (
                "location".to_owned(),
                text("https://github.com/o/r/blob/main/tests/braking.rs#L12")
            ),
        ]
    );
    assert_eq!(ev8[1].elements, ["Sn2"]);
    assert_eq!(ev8[1].arguments, []);
}

/// The problems of a document read from `text`.
fn listed_text(text: &str) -> Vec<Problem> {
    let document = xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"))
    .into_document();
    problems(&[], &document, &view(&document, "en"), Options::default())
}

/// A case whose Goal's name and statement are `name` and `statement`, its
/// packages named with no language, as the editor names them (W34, W51).
fn case_with(name: &str, statement: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="Main"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g1">{name}<description xmi:id="d1"><content>{statement}</content></description></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
    )
}

/// #1307: a file with texts with no language says so, as information about
/// the file as read, offered the dialog that tags them; one whose texts all
/// have a language, or whose only texts with none are the packages' names,
/// which the editor itself writes so, does not.
#[test]
fn issue_1307_texts_with_no_language_are_information_about_the_file() {
    let untagged = listed_text(&case_with(
        r#"<name content="Bremsen"/>"#,
        r#"<value lang="de" content="Das Bremsen ist sicher"/>"#,
    ));
    let said: Vec<&Problem> = untagged
        .iter()
        .filter(|problem| problem.code == af_problems::UNTAGGED)
        .collect();
    assert_eq!(said.len(), 1, "{untagged:#?}");
    let problem = said[0];
    assert_eq!(problem.code, "AF-LANG-001");
    assert_eq!(problem.severity, Severity::Info);
    assert_eq!(problem.source, Source::Read);
    assert!(problem.elements.is_empty() && problem.arguments.is_empty());
    // A statement with no language says it too.
    let statement = listed_text(&case_with(
        r#"<name lang="de" content="Bremsen"/>"#,
        r#"<value content="Das Bremsen ist sicher"/>"#,
    ));
    assert!(
        statement
            .iter()
            .any(|problem| problem.code == af_problems::UNTAGGED)
    );
    // Every text tagged but the packages' names: nothing.
    let tagged = listed_text(&case_with(
        r#"<name lang="de" content="Bremsen"/>"#,
        r#"<value lang="de" content="Das Bremsen ist sicher"/>"#,
    ));
    assert!(
        !tagged
            .iter()
            .any(|problem| problem.code == af_problems::UNTAGGED),
        "{tagged:#?}"
    );
    // A Goal not yet written, as a new case's: nothing either.
    let new = listed_text(&case_with(r#"<name content=""/>"#, ""));
    assert!(
        !new.iter()
            .any(|problem| problem.code == af_problems::UNTAGGED),
        "{new:#?}"
    );
}
