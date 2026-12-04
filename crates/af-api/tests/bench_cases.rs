//! The native bench's generated cases (`examples/bench.rs`, P1 of the
//! responsiveness plan), made small: each variant is made by the same code
//! the bench runs, and opens without an error, so the bench cannot rot
//! unseen between the runs that record its tables.

// The bench reads what each case was made with; this test does not.
#[allow(dead_code)]
#[path = "../examples/common/cases.rs"]
mod cases;

use af_api::Core;
use af_api::contract::{NodeKind, OpenResult};
use af_layout::Style;
use cases::{Stress, Variant};

/// A tenth of the plan's stresses, on a case of about 200 nodes.
const SMALL: Stress = Stress {
    terms: 50,
    second_parents: 20,
    proposals: 5,
    findings: 10,
    duplicates: 5,
};

const NODES: usize = 200;

#[test]
fn each_generated_case_opens_without_an_error_and_holds_what_its_variant_adds() {
    let plain = cases::plain(NODES, "en").unwrap_or_else(|error| panic!("plain: {error}"));
    for variant in Variant::ALL {
        let made = cases::variant(&plain, NODES, variant, SMALL)
            .unwrap_or_else(|error| panic!("{variant:?}: {error}"));
        let mut core = Core::without_fonts(Style::default(), made.language);
        let (nodes, edges, errors) = match core.open(made.xmi.as_bytes()) {
            OpenResult::Opened {
                nodes,
                edges,
                diagnostics,
                ..
            } => (nodes, edges, diagnostics.errors),
            OpenResult::Refused(refusal) => panic!("{variant:?} refused: {refusal:?}"),
        };
        // No error but the duplicate identifiers the variant is made with,
        // each an error of the problem list (AF-GSN-009).
        let duplicated = if variant == Variant::FindingsAndDuplicates {
            SMALL.duplicates
        } else {
            0
        };
        assert_eq!(
            usize::try_from(errors).unwrap_or(usize::MAX),
            duplicated,
            "{variant:?}: {:?}",
            core.problems()
        );
        cases::open(&mut core, &made).unwrap_or_else(|error| panic!("{variant:?}: {error}"));
        // About the size asked for: the tree is a tree, but for the
        // second parents' lines.
        let nodes = usize::try_from(nodes).unwrap_or(usize::MAX);
        assert!(
            (NODES - 10..=NODES + 10).contains(&nodes),
            "{variant:?}: {nodes} nodes"
        );
        let second = if variant == Variant::SecondParents {
            SMALL.second_parents
        } else {
            0
        };
        assert_eq!(
            usize::try_from(edges).unwrap_or(usize::MAX),
            nodes - 1 + second,
            "{variant:?}"
        );
        assert!(!cases::nodes_of(&core, NodeKind::Solution).is_empty());
        let review = core
            .review()
            .unwrap_or_else(|| panic!("{variant:?}: no review"));
        let problems = core
            .problems()
            .unwrap_or_else(|| panic!("{variant:?}: no list"));
        let duplicates = problems
            .problems
            .iter()
            .filter(|problem| problem.code == "AF-GSN-009")
            .count();
        match variant {
            Variant::Glossary => {
                let glossary = core.glossary().unwrap_or_else(|| panic!("no glossary"));
                let terms: usize = glossary.packages.iter().map(|p| p.terms.len()).sum();
                assert_eq!(terms, SMALL.terms);
                // Used throughout: each statement names two of the 500
                // phrases, so the 50 terms here are in about a fifth of
                // the statements, and the plan's 500 in every one.
                let uses = core.term_uses().unwrap_or_else(|| panic!("no uses"));
                assert!(uses.nodes.len() > nodes / 10, "{} nodes", uses.nodes.len());
            }
            Variant::Proposals => {
                assert_eq!(review.proposals.len(), SMALL.proposals);
            }
            Variant::FindingsAndDuplicates => {
                assert_eq!(review.findings.len(), SMALL.findings);
                assert_eq!(duplicates, SMALL.duplicates, "{:?}", problems.problems);
            }
            Variant::Japanese => {
                let statement = core
                    .outline()
                    .and_then(|outline| outline.rows.into_iter().find_map(|row| row.statement));
                assert!(
                    statement.is_some_and(|text| text
                        .chars()
                        .any(|c| ('\u{3040}'..='\u{30ff}').contains(&c))),
                    "Japanese text"
                );
            }
            Variant::Plain | Variant::SecondParents => {
                assert!(review.findings.is_empty() && review.proposals.is_empty());
                // No two statements alike, as in a real case: the layout
                // measures a text once, and repeats would time less.
                let rows = core
                    .outline()
                    .map(|outline| outline.rows)
                    .unwrap_or_default();
                let statements: std::collections::HashSet<_> = rows
                    .iter()
                    .filter(|row| !row.reference)
                    .filter_map(|row| row.statement.as_deref())
                    .collect();
                assert_eq!(statements.len(), nodes, "{variant:?}");
            }
        }
        if variant != Variant::FindingsAndDuplicates {
            assert_eq!(duplicates, 0, "{variant:?}");
        }
    }
}
