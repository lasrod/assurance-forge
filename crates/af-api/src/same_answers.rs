//! P3's fixes of RS11 (`docs/roadmap/responsiveness.md`) each give the
//! answer the core gave before: checked on every sample and on the bench's
//! generated cases, made small, against the way each answer was found
//! before ([`crate::reference`]).

use af_layout::Style;

use crate::Core;

// The bench's generator: its plain case and each stress variant.
#[allow(dead_code)]
#[path = "../examples/common/cases.rs"]
mod cases;

/// A case to open: its name, its XMI, its review report, if it has one, and
/// the language of its text.
pub(crate) struct Case {
    pub(crate) name: String,
    pub(crate) xmi: String,
    pub(crate) review: Option<String>,
    pub(crate) language: &'static str,
}

/// Every sample in `testdata/sacm`, and the bench's plain case of about 200
/// nodes with each of its variants, a tenth of the plan's stresses.
pub(crate) fn cases() -> Vec<Case> {
    let folder = format!("{}/../../testdata/sacm", env!("CARGO_MANIFEST_DIR"));
    let mut names: Vec<String> = std::fs::read_dir(&folder)
        .unwrap_or_else(|error| panic!("setup: {folder}: {error}"))
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.ends_with(".sacm.xmi"))
        .collect();
    names.sort();
    assert!(names.len() >= 20, "setup: {names:?}");
    let mut found: Vec<Case> = names
        .into_iter()
        .map(|name| Case {
            xmi: std::fs::read_to_string(format!("{folder}/{name}"))
                .unwrap_or_else(|error| panic!("setup: {name}: {error}")),
            review: None,
            language: if name.contains("-ja") || name.contains("japanese") {
                "ja"
            } else {
                "en"
            },
            name,
        })
        .collect();
    let small = cases::Stress {
        terms: 50,
        second_parents: 20,
        proposals: 5,
        findings: 10,
        duplicates: 5,
    };
    let plain = cases::plain(200, "en").unwrap_or_else(|error| panic!("setup: plain: {error}"));
    for variant in cases::Variant::ALL {
        let made = cases::variant(&plain, 200, variant, small)
            .unwrap_or_else(|error| panic!("setup: {variant:?}: {error}"));
        found.push(Case {
            name: format!("generated {}", variant.key()),
            xmi: made.xmi,
            review: made.review,
            language: made.language,
        });
    }
    found
}

/// A core with `case` open, and its review report, if it has one; no fonts.
pub(crate) fn opened(case: &Case) -> Core {
    let mut core = Core::without_fonts(Style::default(), case.language);
    let made = cases::Made {
        xmi: case.xmi.clone(),
        review: case.review.clone(),
        language: case.language,
        made: String::new(),
        note: None,
    };
    cases::open(&mut core, &made).unwrap_or_else(|error| panic!("setup: {}: {error}", case.name));
    assert!(core.is_open(), "setup: {}", case.name);
    core
}

/// The SACM ids of every node the case draws.
pub(crate) fn nodes(core: &Core) -> Vec<String> {
    core.open
        .as_ref()
        .map(|open| open.view.nodes.iter().map(|node| node.id.clone()).collect())
        .unwrap_or_default()
}

#[test]
fn every_removal_lists_its_nodes_as_before_the_index() {
    // H4: the nodes a removal takes, each looked up, are listed as they
    // were when each was searched for.
    for case in cases() {
        let core = opened(&case);
        for id in nodes(&core) {
            let indexed = core.removal(&id);
            let searched = crate::reference::with(|| core.removal(&id));
            assert_eq!(indexed, searched, "{}: {id}", case.name);
        }
    }
}

#[test]
fn every_problem_list_has_the_repairs_it_had_before_the_index() {
    // H4: the repairs of a whole list, from what they read of the case made
    // once, are those each problem's gave alone.
    for case in cases() {
        let mut core = opened(&case);
        let indexed = core.problems();
        let open = core.open.as_ref().unwrap_or_else(|| panic!("setup"));
        let searched = crate::reference::with(|| {
            crate::reference::derive_problems(
                &open.read,
                open.session.document(),
                &open.view,
                core.revision,
                core.problem_options,
                &open.review,
            )
        });
        assert_eq!(indexed, Some(searched), "{}", case.name);
    }
}

/// The test faces in `testdata/fonts`.
fn fonts() -> af_layout::Fonts {
    let read = |name: &str| {
        let path = format!("{}/../../testdata/fonts/{name}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
    };
    af_layout::Fonts::new(
        read("IBMPlexSans-Regular.ttf"),
        read("IBMPlexSans-SemiBold.ttf"),
        read("AFTestSansJP-Regular.ttf"),
        read("AFTestSansJP-SemiBold.ttf"),
        read("IBMPlexMono-Regular.ttf"),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"))
}

#[test]
fn every_term_is_marked_as_before_the_kept_widths() {
    // H5: the marks of a diagram's terms, measured with one shaper and the
    // widths kept between diagrams, are what one shaper for each node
    // measured, on a first diagram and on the next.
    let mut engine = af_layout::Engine::new(fonts(), Style::default());
    let mut marked = 0;
    for case in cases() {
        let core = opened(&case);
        let open = core.open.as_ref().unwrap_or_else(|| panic!("setup"));
        let document = open.session.document();
        let glossary = af_terms::glossary(document, case.language);
        let matcher = af_terms::Matcher::new(&glossary);
        engine.clear_cache();
        for diagram in ["first", "next"] {
            let laid = engine.layout(&open.view);
            let statements: std::collections::HashMap<&str, &str> = open
                .view
                .nodes
                .iter()
                .filter_map(|node| Some((node.id.as_str(), node.statement.as_deref()?)))
                .collect();
            let marking: Vec<_> = laid
                .nodes
                .iter()
                .filter_map(|node| {
                    let statement = *statements.get(node.id.as_str())?;
                    let uses: Vec<(std::ops::Range<usize>, String)> = matcher
                        .find(statement)
                        .into_iter()
                        .map(|occurrence| (occurrence.start..occurrence.end, occurrence.term))
                        .collect();
                    Some((node, statement, uses))
                })
                .collect();
            let measured: Vec<_> = marking
                .iter()
                .map(|(node, statement, uses)| engine.term_marks(node, statement, uses))
                .collect();
            let mut marker = engine.term_marker();
            for ((node, statement, uses), measured) in marking.iter().zip(&measured) {
                let kept = marker.term_marks(node, statement, uses);
                assert_eq!(&kept, measured, "{} {diagram}: {}", case.name, node.id);
                marked += measured.len();
            }
        }
    }
    assert!(marked > 500, "setup: {marked} marks");
}

/// Every answer the core keeps for a revision, and the problem list, as
/// one text to compare.
fn reads(core: &mut Core) -> String {
    format!(
        "{:#?}",
        (
            core.evidence(),
            core.cse(),
            core.glossary(),
            core.term_uses(),
            core.problems(),
            core.review(),
        )
    )
}

/// An agent's request, on a file.
fn agent() -> crate::AgentContext<'static> {
    crate::AgentContext {
        answerer: "file-1",
        case: "case.sacm.xmi",
        client: Some("Test"),
        session: "s1",
        at: cases::AT,
        mode: af_agent::modes::FILE,
    }
}

/// The steps of a session [`step`] takes.
const STEPS: usize = 13;

/// One step of a session: an edit, a finding, a setting, a proposal or an
/// agent's request. Whether it was done, and what the agent was answered.
fn step(core: &mut Core, step: usize, language: &str) -> (bool, String) {
    use crate::contract::{ElementKind, NodeKind, TextField};
    let goals = cases::nodes_of(core, NodeKind::Goal);
    let goal = goals.get(1).or(goals.first()).cloned().unwrap_or_default();
    let other = if language == "ja" { "en" } else { "ja" };
    let applied = |result: crate::contract::EditResult| {
        matches!(
            result,
            crate::contract::EditResult::Applied { .. } | crate::contract::EditResult::Shown { .. }
        )
    };
    let file = |core: &mut Core, goal: &str, problem: &str| {
        let guideline = cases::claim_guideline().unwrap_or_else(|error| panic!("{error}"));
        matches!(
            core.file_finding(goal, &[guideline], problem, None, Some("Test"), cases::AT),
            crate::contract::ReviewResult::Done { .. }
        )
    };
    let done = match step {
        0 => true,
        1 => applied(core.set_text(&goal, TextField::Statement, "A statement set by the test")),
        2 => file(core, &goal, "A finding filed by the test."),
        3 => {
            core.set_cse_problems(true);
            true
        }
        4 => {
            core.set_language(other);
            true
        }
        5 => {
            core.set_language(language);
            true
        }
        6 => {
            core.set_cse_problems(false);
            true
        }
        7 => applied(core.undo()),
        8 => applied(core.redo()),
        9 => {
            let started = applied(core.start_proposal(None, Some("Test"), cases::AT));
            let revision = core.revision();
            started && applied(core.add(Some(&goal), ElementKind::Solution, revision))
        }
        10 => {
            // The case's problems, while the proposal is shown.
            let request = af_agent::Request::Problems(af_agent::ProblemsRequest::default());
            return (true, format!("{:#?}", core.answer(request, agent())));
        }
        // The review changed while the proposal is shown: only an agent
        // can, on the case (AU5).
        11 => {
            let identifier = core
                .outline()
                .and_then(|outline| outline.rows.into_iter().find(|row| row.id == goal))
                .map(|row| row.identifier)
                .unwrap_or_default();
            let packet = af_agent::Request::ReviewPacket(af_agent::PacketRequest {
                node: identifier,
                intent: None,
                pass: None,
                passes_only: None,
            });
            let Ok(af_agent::Answer::Packet(packet)) = core.answer(packet, agent()) else {
                return (false, String::new());
            };
            // The claim review's last pass, which the finding filed is not in.
            let pass = af_sccg::built_in().ok().and_then(|catalogue| {
                let profile = catalogue
                    .review_profiles
                    .iter()
                    .find(|profile| profile.id == "claim_review")?;
                Some(profile.review_passes.last()?.id.clone())
            });
            let mark = af_agent::Request::MarkNothingFound(af_agent::MarkRequest {
                packet: packet.packet_ref,
                pass,
                reviewer: None,
                challenge: None,
            });
            matches!(core.answer(mark, agent()), Ok(af_agent::Answer::Filed(_)))
        }
        12 => applied(core.close_proposal(cases::AT)),
        _ => unreachable!("no step {step}"),
    };
    (done, String::new())
}

#[test]
fn every_answer_kept_for_a_revision_is_the_one_made_again() {
    // RS11: the registers, the glossary, the term uses and the problem
    // list's own problems, kept until the document shown changes, are what
    // making them at every read gave, through edits, a finding, the
    // language, an undo, a proposal and an agent's requests while it is
    // shown, one reading the case's problems and one marking a pass.
    let mut done = [0; STEPS];
    for case in cases() {
        let mut kept = opened(&case);
        let mut made = crate::reference::with(|| opened(&case));
        for (index, count) in done.iter_mut().enumerate() {
            let did = step(&mut kept, index, case.language);
            assert_eq!(
                crate::reference::with(|| step(&mut made, index, case.language)),
                did,
                "{} step {index}",
                case.name
            );
            *count += usize::from(did.0);
            let first = reads(&mut kept);
            let again = reads(&mut kept);
            let fresh = crate::reference::with(|| reads(&mut made));
            assert_eq!(first, fresh, "{} after step {index}", case.name);
            assert_eq!(again, fresh, "{} again after step {index}", case.name);
        }
    }
    assert!(
        done.iter().all(|count| *count >= 5),
        "setup: steps done {done:?}"
    );
}
