//! A case made by the commands, for the tests that check an answer against
//! the way it was found before (P3 of `docs/roadmap/responsiveness.md`):
//! many nodes, of every kind, with what the samples have few of.

use sacm::model::Document;

use super::{Challenged, Target, add, challenge, connect_node, new_case};
use crate::ElementKind;
use crate::view::{EdgeKind, NodeKind, view};

fn added(document: &mut Document, parent: &str, kind: ElementKind) -> String {
    let shown = view(document, "en");
    match add(document, &shown, Target::Node(parent), kind) {
        Ok(added) => added.element,
        Err(error) => panic!("setup: {kind:?} under {parent}: {error:?}"),
    }
}

/// A tree of about `nodes` nodes: each Goal developed by a Strategy with
/// three Goals under it, breadth first, a Context beside every fourth Goal,
/// an Assumption beside every seventh and a Justification beside every
/// fifth Strategy; then, of the Goals still open, a Solution under every
/// other one, a Strategy with no Goal under every sixth, every sixth marked
/// undeveloped, and the rest left open. Then lines and nodes the tree has none of: every
/// ninth Solution also under the Goal after its own, a Context beside two
/// Goals, a Goal challenged by a counter goal, a line challenged by counter
/// evidence, and a second module's Goal at the top level.
pub(crate) fn case(nodes: usize) -> Document {
    let made = new_case("Generated", "Argument").unwrap_or_else(|error| panic!("setup: {error:?}"));
    let mut document = made.document;
    let mut open = std::collections::VecDeque::from([made.goal]);
    let mut goals: Vec<String> = Vec::new();
    let mut count = 1;
    let mut strategies = 0;
    while count + 6 < nodes {
        let Some(goal) = open.pop_front() else { break };
        goals.push(goal.clone());
        if goals.len().is_multiple_of(4) {
            added(&mut document, &goal, ElementKind::Context);
            count += 1;
        }
        if goals.len().is_multiple_of(7) {
            added(&mut document, &goal, ElementKind::Assumption);
            count += 1;
        }
        let strategy = added(&mut document, &goal, ElementKind::Strategy);
        strategies += 1;
        count += 1;
        if strategies % 5 == 0 {
            added(&mut document, &strategy, ElementKind::Justification);
            count += 1;
        }
        for _ in 0..3 {
            open.push_back(added(&mut document, &strategy, ElementKind::Goal));
            count += 1;
        }
    }
    let mut solutions = Vec::new();
    for (index, goal) in open.iter().enumerate() {
        goals.push(goal.clone());
        match index % 6 {
            0 | 2 | 4 => solutions.push(added(&mut document, goal, ElementKind::Solution)),
            // A Strategy with no Goal yet, which holds the place of one (W2).
            1 => {
                added(&mut document, goal, ElementKind::Strategy);
            }
            // Marked undeveloped (W11).
            3 => {
                let shown = view(&document, "en");
                let _ = super::set_undeveloped(&mut document, &shown, goal, true);
            }
            _ => {}
        }
    }
    for (index, solution) in solutions.iter().enumerate().step_by(9) {
        let to = &goals[(goals.len() - open.len() + index * 2 + 1).min(goals.len() - 1)];
        let shown = view(&document, "en");
        // One already there, or refused for its own reason: left as it is.
        let _ = connect_node(&mut document, &shown, solution, to);
    }
    let shown = view(&document, "en");
    if let Some(context) = shown
        .nodes
        .iter()
        .find(|node| node.kind == NodeKind::Context)
    {
        let _ = connect_node(&mut document, &shown, &context.id.clone(), &goals[1]);
    }
    let shown = view(&document, "en");
    let _ = challenge(
        &mut document,
        &shown,
        Challenged::Node(&goals[goals.len() / 2]),
        ElementKind::Goal,
    );
    let shown = view(&document, "en");
    if let Some(edge) = shown
        .edges
        .iter()
        .find(|edge| edge.kind == EdgeKind::SupportedBy && edge.from == goals[2])
    {
        let line = Challenged::Line {
            relationship: &edge.relationship.clone(),
            from: &edge.from.clone(),
            to: &edge.to.clone(),
        };
        let _ = challenge(&mut document, &shown, line, ElementKind::Solution);
    }
    let module = super::add_module(&mut document, None, "Second")
        .unwrap_or_else(|error| panic!("setup: {error:?}"))
        .element;
    let shown = view(&document, "en");
    let _ = super::add_in(
        &mut document,
        &shown,
        Target::Canvas,
        ElementKind::Goal,
        Some(&module),
    );
    // Identifiers shared, as another tool may leave a file (the commands
    // refuse to give one): pairs of Goals, three Goals, a Solution with a
    // Strategy's, and two Goals with one that ends in no number.
    let shown = view(&document, "en");
    let of = |kind: NodeKind| -> Vec<String> {
        shown
            .nodes
            .iter()
            .filter(|node| node.kind == kind)
            .map(|node| node.id.clone())
            .collect()
    };
    let (goals, strategies, solutions) = (
        of(NodeKind::Goal),
        of(NodeKind::Strategy),
        of(NodeKind::Solution),
    );
    let identifier = |id: &str| {
        shown
            .nodes
            .iter()
            .find(|node| node.id == id)
            .map(|node| node.identifier.clone())
            .unwrap_or_default()
    };
    let mut shared: Vec<(String, String)> = Vec::new();
    for at in [5, 40, 90] {
        shared.push((goals[at + 1].clone(), identifier(&goals[at])));
    }
    shared.push((goals[60].clone(), identifier(&goals[59])));
    shared.push((goals[61].clone(), identifier(&goals[59])));
    shared.push((solutions[3].clone(), identifier(&strategies[3])));
    shared.push((goals[20].clone(), "Top".to_owned()));
    shared.push((goals[21].clone(), "Top".to_owned()));
    for (id, text) in shared {
        set_identifier(&mut document, &id, &text);
    }
    // What the tests rely on the case to have.
    let shown = view(&document, "en");
    let mut parents = std::collections::HashMap::new();
    for edge in shown
        .edges
        .iter()
        .filter(|edge| edge.kind != EdgeKind::Challenge)
    {
        *parents.entry(edge.to.as_str()).or_insert(0) += 1;
    }
    assert!(
        shown
            .edges
            .iter()
            .filter(|edge| edge.kind == EdgeKind::Challenge)
            .count()
            >= 2,
        "setup: challenges"
    );
    assert!(
        parents.values().filter(|count| **count > 1).count() >= 5,
        "setup: second parents"
    );
    assert!(
        shown.nodes.iter().any(|node| node.undeveloped),
        "setup: undeveloped"
    );
    assert!(!shown.unplaced.is_empty(), "setup: placeholders");
    document
}

/// Sets the identifier of the node `id` to `text` by libSACM's own edit,
/// which takes one another node has.
fn set_identifier(document: &mut Document, id: &str, text: &str) {
    let tag = document
        .get(id)
        .and_then(|element| crate::view::tagged(element, super::GSN_IDENTIFIER_KEY))
        .map(|tag| tag.id().clone())
        .unwrap_or_else(|| panic!("setup: no identifier on {id}"));
    let values: sacm::model::MultiLangString =
        [sacm::model::LangString::new(text)].into_iter().collect();
    sacm::edit::batch(document, |batch| {
        batch.apply(sacm::edit::SetContent::new(tag, values))?;
        Ok::<(), sacm::edit::BatchError>(())
    })
    .unwrap_or_else(|error| panic!("setup: {error:?}"));
}

/// Every sample in `testdata/sacm`, read strictly, with the language of
/// its text.
pub(crate) fn samples() -> Vec<(String, Document, &'static str)> {
    let folder = format!("{}/../../testdata/sacm", env!("CARGO_MANIFEST_DIR"));
    let mut names: Vec<String> = std::fs::read_dir(&folder)
        .unwrap_or_else(|error| panic!("setup: {folder}: {error}"))
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.ends_with(".sacm.xmi"))
        .collect();
    names.sort();
    assert!(names.len() >= 20, "setup: {names:?}");
    names
        .into_iter()
        .map(|name| {
            let bytes = std::fs::read(format!("{folder}/{name}"))
                .unwrap_or_else(|error| panic!("setup: {name}: {error}"));
            let options = sacm::xmi::ReadOptions::default().with_mode(sacm::xmi::Mode::Strict);
            let document = sacm::xmi::read(&bytes, &options)
                .unwrap_or_else(|error| panic!("setup: {name}: {error:?}"))
                .into_document();
            let language = if name.contains("-ja") || name.contains("japanese") {
                "ja"
            } else {
                "en"
            };
            (name, document, language)
        })
        .collect()
}
