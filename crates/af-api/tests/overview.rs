//! The Assurance Overview's figures (#1488): what each counts, that nothing
//! is counted twice, and that never reviewed, partly reviewed and reviewed
//! are told apart.

use af_api::Core;
use af_api::contract::{
    AssessGuideline, EditResult, ElementKind, OpenResult, Overview, OverviewCounts,
    OverviewElement, OverviewGap, OverviewIncomplete, OverviewReview, ProblemSeverity,
    ProblemSource, ReviewOpened, ReviewResult, ReviewWrite, TextField,
};
use af_layout::Style;

const AT: f64 = 1_764_000_000_000.0;
const EXAMPLE: &str = "assurance-forge-braking-example.sacm.xmi";

fn opened(file: &str) -> Core {
    let path = format!("{}/../../testdata/sacm/{file}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(&bytes), OpenResult::Opened { .. }),
        "setup: {file}"
    );
    core
}

fn overview(core: &mut Core) -> Overview {
    core.assurance_overview().unwrap_or_else(|| panic!("open"))
}

/// The SACM id of the node `identifier`, its own row.
fn id(core: &Core, identifier: &str) -> String {
    core.outline()
        .unwrap_or_else(|| panic!("open"))
        .rows
        .into_iter()
        .find(|row| row.identifier == identifier && row.away.is_none() && !row.reference)
        .unwrap_or_else(|| panic!("no {identifier}"))
        .id
}

fn element(core: &mut Core, id: &str) -> OverviewElement {
    overview(core)
        .elements
        .into_iter()
        .find(|element| element.id == id)
        .unwrap_or_else(|| panic!("no {id}"))
}

fn done(result: ReviewResult) {
    assert!(matches!(result, ReviewResult::Done { .. }), "{result:?}");
}

fn passes(profile: &str) -> Vec<(String, String)> {
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    catalogue
        .review_profiles
        .iter()
        .find(|each| each.id == profile)
        .unwrap_or_else(|| panic!("no {profile}"))
        .review_passes
        .iter()
        .map(|pass| (pass.id.clone(), pass.guideline_ids[0].clone()))
        .collect()
}

#[test]
fn nothing_open_has_no_overview() {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert_eq!(core.assurance_overview(), None);
}

#[test]
fn the_example_has_one_decided_gap_and_no_review() {
    let mut core = opened(EXAMPLE);
    let all = overview(&mut core);
    assert_eq!(
        all.counts,
        OverviewCounts {
            elements: 54,
            never: 54,
            gaps: 1,
            ..OverviewCounts::default()
        }
    );
    let modules: Vec<_> = all
        .modules
        .iter()
        .map(|module| (module.identifier.as_str(), module.counts.elements))
        .collect();
    assert_eq!(
        modules,
        [
            ("Braking function", 28),
            ("Hazard analysis", 9),
            ("Brake FMEA", 17)
        ]
    );
    let gap = id(&core, "G9");
    let gaps: Vec<_> = all
        .elements
        .iter()
        .filter(|element| element.gap.is_some())
        .map(|element| (element.id.as_str(), element.gap))
        .collect();
    assert_eq!(gaps, [(gap.as_str(), Some(OverviewGap::Undeveloped))]);
}

#[test]
fn a_gap_nobody_decided_on_is_incomplete() {
    let mut core = opened(EXAMPLE);
    let gap = id(&core, "G9");
    let revision = core.revision();
    assert!(matches!(
        core.set_undeveloped(&gap, false, revision),
        EditResult::Applied { .. }
    ));
    let now = element(&mut core, &gap);
    assert_eq!(now.gap, None);
    assert_eq!(now.incomplete, [OverviewIncomplete::NoSupport]);
    // The goals above it are supported: they are not listed for it.
    let counts = overview(&mut core).counts;
    assert_eq!((counts.gaps, counts.incomplete), (0, 1));

    // Said in one language, it has a text.
    for (language, incomplete) in [("en", 1), ("ja", 2)] {
        assert!(matches!(
            core.set_text_in(&gap, TextField::Statement, "", language),
            EditResult::Applied { .. }
        ));
        assert_eq!(element(&mut core, &gap).incomplete.len(), incomplete);
    }
    assert_eq!(
        element(&mut core, &gap).incomplete,
        [OverviewIncomplete::NoSupport, OverviewIncomplete::NoText]
    );
    // Lacking two things, it is one element.
    assert_eq!(overview(&mut core).counts.incomplete, 1);
}

#[test]
fn an_element_is_reviewed_once_every_pass_has_filed_and_stays_so() {
    let mut core = opened(EXAMPLE);
    let node = id(&core, "G3");
    let passes = passes("claim_review");
    assert!(passes.len() > 1, "setup");
    done(core.file_finding(&node, &[passes[0].1.clone()], "Vague.", None, None, AT));
    let part = element(&mut core, &node);
    assert_eq!(part.review, Some(OverviewReview::Partly));
    assert_eq!(part.findings, 1);
    for (pass, _) in &passes[1..] {
        done(core.mark_nothing_found(&node, Some(pass), None, AT + 1.0));
    }
    assert_eq!(
        element(&mut core, &node).review,
        Some(OverviewReview::Reviewed)
    );
    let counts = overview(&mut core).counts;
    assert_eq!((counts.reviewed, counts.partly, counts.never), (1, 0, 53));
    // The review's finding is a finding, not a warning too.
    assert_eq!((counts.findings, counts.warnings), (1, 0));

    // Resolved, it is still a review; changed, it is reviewed and changed.
    done(core.resolve_finding("F1", None, None, Some("Reworded."), AT + 2.0));
    assert!(matches!(
        core.set_text(&node, TextField::Statement, "Another claim."),
        EditResult::Applied { .. }
    ));
    let after = element(&mut core, &node);
    assert_eq!(after.review, Some(OverviewReview::Reviewed));
    assert!(after.changed);
    assert_eq!(after.findings, 0);
}

#[test]
fn an_element_assessed_guideline_by_guideline_is_reviewed_unless_one_was_not_judged() {
    let mut core = opened(EXAMPLE);
    let node = id(&core, "G3");
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let ids: Vec<String> = catalogue
        .review_profiles
        .iter()
        .filter(|each| each.id == "claim_review")
        .flat_map(|each| &each.review_passes)
        .flat_map(|pass| pass.guideline_ids.clone())
        .collect();
    let asked = |guideline: &String, code: &str| AssessGuideline {
        guideline: guideline.clone(),
        code: code.to_owned(),
        package: (code == "cannot_judge").then(|| "DIRECT_CONTEXT".to_owned()),
        reason: (code == "cannot_judge").then(|| "Missing context.".to_owned()),
    };
    done(core.assess(&node, &[asked(&ids[0], "no_finding")], None, AT));
    let one = element(&mut core, &node);
    assert_eq!(one.review, Some(OverviewReview::Partly));
    assert!(!one.not_judged);
    let rest: Vec<_> = ids[1..]
        .iter()
        .map(|id| asked(id, "not_applicable"))
        .collect();
    done(core.assess(&node, &rest, None, AT));
    assert_eq!(
        element(&mut core, &node).review,
        Some(OverviewReview::Reviewed)
    );
    // One that could not be judged: never said to be reviewed.
    done(core.assess(&node, &[asked(&ids[0], "cannot_judge")], None, AT));
    let stopped = element(&mut core, &node);
    assert_eq!(stopped.review, Some(OverviewReview::Partly));
    assert!(stopped.not_judged);
    let counts = overview(&mut core).counts;
    assert_eq!(
        (counts.reviewed, counts.partly, counts.not_judged),
        (0, 1, 1)
    );
}

#[test]
fn an_open_challenge_assesses_its_guideline_where_the_rest_of_the_pass_is_assessed() {
    let mut core = opened(EXAMPLE);
    let node = id(&core, "G3");
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let ids: Vec<String> = catalogue
        .review_profiles
        .iter()
        .filter(|each| each.id == "claim_review")
        .flat_map(|each| &each.review_passes)
        .flat_map(|pass| pass.guideline_ids.clone())
        .collect();
    let doubted = ids
        .iter()
        .find(|id| id.as_str() == "SU.1")
        .unwrap_or_else(|| panic!("SU.1 in {ids:?}"));
    done(core.file_challenge(
        &node,
        &["SU.1".to_owned()],
        "It may fail in rain.",
        None,
        af_api::contract::Doubt::Rebutting,
        None,
        AT,
    ));
    let rest: Vec<_> = ids
        .iter()
        .filter(|id| *id != doubted)
        .map(|id| AssessGuideline {
            guideline: id.clone(),
            code: "no_finding".to_owned(),
            package: None,
            reason: None,
        })
        .collect();
    done(core.assess(&node, &rest, None, AT));
    assert_eq!(
        element(&mut core, &node).review,
        Some(OverviewReview::Reviewed)
    );
}

/// An assumption with an open finding for SU.1, made a justification: the
/// finding is open still, and stands for no guideline of what it is now
/// (PK10).
#[test]
fn a_finding_of_another_role_assesses_nothing_and_is_counted_as_open() {
    let path = format!(
        "{}/../../testdata/sacm/contract.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(text.matches(r#""assumed""#).count(), 1, "setup");
    let made = text.replace(r#""assumed""#, r#""axiomatic""#);
    let open = |text: &str| {
        let mut core = Core::without_fonts(Style::default(), "en");
        let opened = core.open(text.as_bytes());
        assert!(matches!(opened, OpenResult::Opened { .. }), "{opened:?}");
        core
    };
    for (now, profile, reviewed) in [
        (&text, "assumption_review", OverviewReview::Reviewed),
        (&made, "justification_review", OverviewReview::Partly),
    ] {
        let mut core = open(&text);
        let su1 = ["SU.1".to_owned()];
        done(core.file_finding("VA1", &su1, "Not when tired.", None, None, AT));
        let written = core.write_review("contract.sacm.xmi", AT);
        let ReviewWrite::Written { json, .. } = written else {
            panic!("setup: {written:?}");
        };
        let mut core = open(now);
        let read = core.open_review(json.as_bytes(), AT);
        assert!(matches!(read, ReviewOpened::Opened { .. }), "{read:?}");
        let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
        let profile = catalogue
            .review_profiles
            .iter()
            .find(|each| each.id == profile)
            .unwrap_or_else(|| panic!("no {profile}"));
        assert!(profile.review_passes.is_empty(), "setup: one pass");
        let (own, rest): (Vec<_>, Vec<_>) = (profile.guideline_ids.iter())
            .map(|id| AssessGuideline {
                guideline: id.clone(),
                code: "no_finding".to_owned(),
                package: None,
                reason: None,
            })
            .partition(|each| each.guideline == "SU.1");
        assert_eq!(own.len(), 1, "setup");
        done(core.assess("VA1", &rest, None, AT + 1.0));
        let after = element(&mut core, "VA1");
        assert_eq!((after.review, after.findings), (Some(reviewed), 1));
        if reviewed == OverviewReview::Partly {
            done(core.assess("VA1", &own, None, AT + 2.0));
            let after = element(&mut core, "VA1");
            let whole = Some(OverviewReview::Reviewed);
            assert_eq!((after.review, after.findings), (whole, 1));
        }
    }
}

#[test]
fn a_challenge_is_no_sccg_review() {
    let mut core = opened(EXAMPLE);
    let node = id(&core, "G3");
    done(core.mark_challenged(&node, None, AT));
    assert_eq!(
        element(&mut core, &node).review,
        Some(OverviewReview::Never)
    );
}

#[test]
fn a_challenge_answered_is_not_to_resolve() {
    // CG1 challenges G6; CG2 answers it, and it is marked defeated.
    let mut core = opened(EXAMPLE);
    let (challenge, answer) = (id(&core, "CG1"), id(&core, "CG2"));
    assert!(!element(&mut core, &challenge).unanswered);
    assert!(!element(&mut core, &answer).unanswered);
    // Its defeat cleared, it is answered still, by the challenge of it.
    let revision = core.revision();
    let cleared = core.set_defeated(&challenge, None, false, revision);
    assert!(matches!(cleared, EditResult::Applied { .. }), "{cleared:?}");
    assert!(!element(&mut core, &challenge).unanswered);
    let revision = core.revision();
    let removed = core.remove(&answer, revision);
    assert!(matches!(removed, EditResult::Applied { .. }), "{removed:?}");
    assert!(element(&mut core, &challenge).unanswered);
}

/// On every sample: each figure is the sum of its parts, each problem counts
/// once, and what can be reviewed is what the outline says.
#[test]
fn the_totals_agree_with_the_elements_the_problems_and_the_outline() {
    let folder = format!("{}/../../testdata/sacm", env!("CARGO_MANIFEST_DIR"));
    let mut seen = 0;
    for entry in std::fs::read_dir(&folder).unwrap_or_else(|error| panic!("{error}")) {
        let name = entry
            .unwrap_or_else(|error| panic!("{error}"))
            .file_name()
            .to_string_lossy()
            .into_owned();
        // The large ones take long in a debug build, and add no kind of node.
        if !name.ends_with(".sacm.xmi") || name.contains("large") || name.starts_with("open-") {
            continue;
        }
        let mut core = opened(&name);
        let all = overview(&mut core);
        let total = |of: fn(&OverviewElement) -> u32| all.elements.iter().map(of).sum::<u32>();
        let counts = all.counts;
        assert_eq!(
            counts.elements,
            counts.reviewed + counts.partly + counts.never,
            "{name}"
        );
        assert_eq!(
            counts.gaps,
            total(|each| u32::from(each.gap.is_some())),
            "{name}"
        );
        let modules: u32 = all.modules.iter().map(|each| each.counts.elements).sum();
        assert_eq!(counts.elements, modules, "{name}");

        let problems = core.problems().unwrap_or_else(|| panic!("open")).problems;
        let of = |severity: ProblemSeverity| {
            problems
                .iter()
                .filter(|each| each.severity == severity && each.source != ProblemSource::Review)
                .count() as u32
        };
        assert_eq!(counts.errors, of(ProblemSeverity::Error), "{name}");
        assert_eq!(counts.warnings, of(ProblemSeverity::Warning), "{name}");
        assert_eq!(
            counts.errors,
            total(|each| each.errors) + all.unplaced_errors,
            "{name}"
        );

        let outline = core.outline().unwrap_or_else(|| panic!("open"));
        let rows = outline
            .rows
            .iter()
            .filter(|row| !row.reference && row.reviewable)
            .count();
        let reviewable = (rows + outline.descriptions.len()) as u32;
        assert_eq!(counts.elements, reviewable, "{name}");
        seen += 1;
    }
    assert!(seen > 30, "{seen}");
}

fn applied(result: EditResult) {
    assert!(matches!(result, EditResult::Applied { .. }), "{result:?}");
}

/// The nodes whose challenge waits for an answer.
fn unanswered(core: &mut Core) -> Vec<String> {
    let mut ids: Vec<String> = overview(core)
        .elements
        .into_iter()
        .filter(|element| element.unanswered)
        .map(|element| element.id)
        .collect();
    ids.sort();
    ids
}

#[test]
fn an_answer_that_is_challenged_in_turn_answers_nothing() {
    let mut core = opened("challenges.sacm.xmi");
    let before = ["ce_audit", "cg_complete", "cg_sample", "cg_scope"];
    // The challenge of cg_thin is answered by cg_rebuttal.
    assert_eq!(unanswered(&mut core), before);
    let revision = core.revision();
    applied(core.challenge("cg_rebuttal", None, ElementKind::Goal, revision));
    let after = [
        "ce_audit",
        "cg_complete",
        "cg_sample",
        "cg_scope",
        "cg_thin",
    ];
    assert_eq!(unanswered(&mut core), after);

    // As when the answer is itself marked defeated.
    let mut core = opened("challenges.sacm.xmi");
    let revision = core.revision();
    applied(core.challenge("cg_rebuttal", None, ElementKind::Goal, revision));
    let revision = core.revision();
    applied(core.set_defeated("cg_rebuttal", None, true, revision));
    assert_eq!(unanswered(&mut core), after);
}

/// Two that challenge each other answer neither, and one of them answers
/// a third all the same.
#[test]
fn one_of_a_circle_answers_a_challenge_outside_it() {
    let path = format!(
        "{}/../../testdata/sacm/defeat.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{error}"));
    let counter = |id: &str, from: &str, to: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="{id}" source="{from}" target="{to}" isCounter="true"><name content="{id}"/></argumentElement>"#
        )
    };
    let circle = counter("Q1", "CG2", "CG3") + &counter("Q2", "CG3", "CG2");
    let third = counter("Q3", "CG2", "CG1");
    for (more, waits) in [(circle.clone(), true), (circle + &third, false)] {
        let text = text
            .replace(r#"source="CG1" target="G2""#, r#"source="CG1" target="G6""#)
            .replace(
                "<!-- A defeated challenge",
                &format!("{more}<!-- A defeated challenge"),
            );
        let mut core = Core::without_fonts(Style::default(), "en");
        let opened = core.open(text.as_bytes());
        assert!(matches!(opened, OpenResult::Opened { .. }), "{opened:?}");
        assert_eq!(unanswered(&mut core).contains(&"CG1".to_owned()), waits);
    }
}

#[test]
fn a_challenge_of_a_line_marked_defeated_is_settled() {
    let mut core = opened("challenges.sacm.xmi");
    let line = core
        .outline()
        .unwrap_or_else(|| panic!("open"))
        .rows
        .into_iter()
        .filter_map(|row| row.line)
        .find(|line| line.relationship == "e_trials")
        .unwrap_or_else(|| panic!("setup"));
    let revision = core.revision();
    applied(core.set_defeated("e_trials", Some((&line.from, &line.to)), true, revision));
    assert_eq!(
        unanswered(&mut core),
        ["ce_audit", "cg_complete", "cg_scope"]
    );
}

#[test]
fn a_defeated_goal_is_settled_not_unfinished() {
    // G3 is defeated, with nothing under it.
    let mut core = opened("defeat.sacm.xmi");
    let goal = element(&mut core, "G3");
    assert_eq!((goal.gap, goal.incomplete), (None, Vec::new()));
}

#[test]
fn a_goal_a_contract_supports_is_supported() {
    // The contract's top away goal cites G2; the line to the contract
    // reference in G2's own module is not what supports it.
    let mut core = opened("contract.sacm.xmi");
    let line = core
        .outline()
        .unwrap_or_else(|| panic!("open"))
        .rows
        .into_iter()
        .filter_map(|row| row.line)
        .find(|line| line.relationship == "ev_contract")
        .unwrap_or_else(|| panic!("setup"));
    let revision = core.revision();
    applied(core.remove_line(&line.relationship, &line.from, &line.to, revision));
    assert!(
        element(&mut core, "G2").incomplete.is_empty(),
        "supported by the contract"
    );
}

/// #1595: an ACP's description is counted and reviewed as a node is (V14),
/// in its line's module, and as text lacks no support.
#[test]
fn an_acps_description_is_counted_with_the_nodes() {
    let mut core = opened("acps.sacm.xmi");
    let described = element(&mut core, "ACP1");
    assert_eq!(described.review, Some(OverviewReview::Never));
    assert_eq!(described.incomplete, []);
    assert_eq!(described.gap, None);
    assert_eq!(described.module, element(&mut core, "G1").module);
    let drawn = core.outline().unwrap_or_else(|| panic!("open"));
    let nodes = drawn
        .rows
        .iter()
        .filter(|row| !row.reference && row.reviewable)
        .count();
    assert_eq!(overview(&mut core).counts.elements as usize, nodes + 1);

    done(core.file_finding(
        "ACP1",
        &["SU.3".to_owned()],
        "It rests on opinion.",
        None,
        None,
        AT,
    ));
    let described = element(&mut core, "ACP1");
    assert_eq!(described.findings, 1);
    assert_ne!(described.review, Some(OverviewReview::Never));
}
