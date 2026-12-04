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
            crate::derive_problems(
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
