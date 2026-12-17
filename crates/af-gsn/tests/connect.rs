//! Giving a node another parent, against the writing rules W47 to W50 of
//! `docs/standards/sacm-gsn-mapping.md`: the node is drawn under both
//! parents, joined as it was, every line it had stays, and the file stays
//! valid. GSN v3 §1:2.2.2: "one element can have multiple parents and
//! children".

use std::collections::BTreeSet;

use af_gsn::ElementKind;
use af_gsn::commands::{AddError, Refusal, Target, add, connect_node, connect_targets};
use af_gsn::view::{Code, EdgeKind, View, view};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

const SAMPLES: [&str; 8] = [
    "assurance-forge-example.sacm.xmi",
    "sacm_example_core_argument.sacm.xmi",
    "sample.sacm.xmi",
    "open-autonomy-safety-case.updated.v2.sacm.xmi",
    "oasc-ja.sacm.xmi",
    "safety-case-sanitized-strict.sacm.xmi",
    "challenges.sacm.xmi",
    "review-packets.sacm.xmi",
];

fn read(bytes: &[u8]) -> Document {
    match xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => output.document().clone(),
        Err(error) => panic!("setup: a strict read refused the file: {error:?}"),
    }
}

fn sample(name: &str) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    read(&bytes)
}

/// An AssuranceCasePackage holding the ArgumentPackage `p` with `body`, and
/// a second, `q`, with the Goal `far`.
fn case(body: &str) -> Document {
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    {body}
  </argumentPackage>
  <argumentPackage xmi:id="q"><name content="Q"/>
    {far}
  </argumentPackage>
</sacm:AssuranceCasePackage>"#,
        far = element("Claim", "far", "")
    );
    read(text.as_bytes())
}

fn element(kind: &str, id: &str, attributes: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"{attributes}><name content="{id}"/></argumentElement>"#
    )
}

/// `g` is supported through the Strategy `s` by `a` and `b`, and has the
/// context `c`; `sn` is evidence for `a`. `g2` is supported by `d` alone
/// (`id`), and through the Strategy `u` by `only`. `todo` is an undeveloped
/// top-level Goal. `shared` supports both `b` and `d`; `k` challenges `b`.
/// `mis` is an Assumption joined to `g2` by a support line, which GSN does
/// not allow.
fn argument() -> Document {
    case(
        &[
            element("Claim", "g", ""),
            element("Claim", "g2", ""),
            element("Claim", "todo", r#" assertionDeclaration="needsSupport""#),
            element("Claim", "a", ""),
            element("Claim", "b", ""),
            element("Claim", "d", ""),
            element("Claim", "only", ""),
            element("Claim", "shared", ""),
            element("Claim", "k", ""),
            element("Claim", "mis", r#" assertionDeclaration="assumed""#),
            element("ArgumentReasoning", "s", ""),
            element("ArgumentReasoning", "u", ""),
            element("ArtifactReference", "sn", ""),
            element("ArtifactReference", "c", ""),
            element(
                "AssertedInference",
                "i1",
                r#" source="a b" target="g" reasoning="s""#,
            ),
            element("AssertedInference", "id", r#" source="d" target="g2""#),
            element(
                "AssertedInference",
                "iu",
                r#" source="only" target="g2" reasoning="u""#,
            ),
            element("AssertedInference", "is1", r#" source="shared" target="b""#),
            element("AssertedInference", "is2", r#" source="shared" target="d""#),
            element("AssertedInference", "imis", r#" source="mis" target="g2""#),
            element("AssertedEvidence", "e1", r#" source="sn" target="a""#),
            element("AssertedContext", "x1", r#" source="c" target="g""#),
            element(
                "AssertedInference",
                "ch",
                r#" source="k" target="b" isCounter="true""#,
            ),
        ]
        .concat(),
    )
}

fn ids(document: &Document) -> BTreeSet<String> {
    document
        .elements()
        .map(|element| element.id().as_str().to_owned())
        .collect()
}

/// Every edge as `from>to:kind`, without the relationship that draws it.
fn lines(view: &View) -> BTreeSet<String> {
    view.edges
        .iter()
        .map(|edge| format!("{}>{}:{:?}", edge.from, edge.to, edge.kind))
        .collect()
}

fn refusal(document: &Document, id: &str, to: &str) -> Option<Refusal> {
    let shown = view(document, "en");
    let targets =
        connect_targets(document, &shown, id).unwrap_or_else(|why| panic!("{id}: {why:?}"));
    targets
        .nodes
        .iter()
        .find(|target| target.node == to)
        .unwrap_or_else(|| panic!("no target {to}"))
        .refusal
}

/// Connects `id` under `to`, and checks that exactly the line `to>id` of
/// `kind` was added: every line before is still drawn, the file is valid and
/// the view has no finding.
fn connected(document: &mut Document, id: &str, to: &str, kind: EdgeKind) {
    let shown = view(document, "en");
    let before = lines(&shown);
    assert_eq!(refusal(document, id, to), None, "{id} to {to}");
    connect_node(document, &shown, id, to).unwrap_or_else(|error| panic!("{id} to {to}: {error}"));
    assert!(
        sacm::validation::validate(document).is_empty(),
        "{:?}",
        sacm::validation::validate(document)
    );
    let after = view(document, "en");
    assert!(after.findings.is_empty(), "{:?}", after.findings);
    assert_eq!(after.nodes.len(), shown.nodes.len());
    let added: Vec<_> = lines(&after).difference(&before).cloned().collect();
    assert_eq!(added, vec![format!("{to}>{id}:{kind:?}")], "{id} to {to}");
    assert!(
        before.is_subset(&lines(&after)),
        "{id} to {to}: a line went"
    );
}

/// What a refused connection is refused with, the document left as it was.
/// The places offered say so beforehand.
fn refused(document: &mut Document, id: &str, to: &str) -> Refusal {
    let shown = view(document, "en");
    let before = ids(document);
    let lines_before = lines(&shown);
    let offered = match connect_targets(document, &shown, id) {
        Err(refusal) => refusal,
        Ok(_) => refusal(document, id, to).unwrap_or_else(|| panic!("{id} to {to} is offered")),
    };
    let refusal = match connect_node(document, &shown, id, to) {
        Err(AddError::Refused(refusal)) => refusal,
        other => panic!("{id} to {to}: {other:?}"),
    };
    assert_eq!(offered, refusal, "{id} to {to}");
    assert_eq!(ids(document), before);
    assert_eq!(lines(&view(document, "en")), lines_before);
    refusal
}

/// The GSN problems of `view`, each by its rule and nodes: a relationship a
/// connection makes has a new id.
fn problems_of(document: &Document, view: &View) -> BTreeSet<String> {
    af_gsn::wellformed::check(document, view)
        .iter()
        .map(|finding| format!("{:?} {:?}", finding.rule, finding.nodes))
        .collect()
}

fn sources(document: &Document, relationship: &str) -> Vec<String> {
    document
        .get(relationship)
        .map(|element| {
            element
                .sources()
                .iter()
                .map(|source| source.as_str().to_owned())
                .collect()
        })
        .unwrap_or_default()
}

fn placeholders(view: &View) -> Vec<String> {
    view.unplaced
        .iter()
        .filter(|item| item.code == Code::Placeholder)
        .map(|item| item.id.clone())
        .collect()
}

#[test]
fn w47_which_nodes_are_connected() {
    let document = argument();
    let shown = view(&document, "en");
    let whole = |id: &str| connect_targets(&document, &shown, id).err();
    // A Strategy, and a counter goal.
    assert_eq!(whole("s"), Some(Refusal::NotConnectable));
    assert_eq!(whole("k"), Some(Refusal::NotConnectable));
    // Under no node: connected too since #1324 (W47), as a move would
    // join it.
    assert_eq!(whole("g"), None);
    assert_eq!(whole("todo"), None);
    // An Assumption joined by a support line is not copied.
    assert_eq!(whole("mis"), Some(Refusal::JoinNotMoved));
    // Context, a Goal (under a Goal, under a Strategy, under two), evidence.
    for id in ["c", "d", "a", "only", "shared", "sn"] {
        assert_eq!(whole(id), None, "{id}");
    }
    assert_eq!(whole("nothing"), Some(Refusal::NotANode));
}

#[test]
fn w47_a_line_gsn_does_not_allow_is_not_copied() {
    // `gc` is a Goal joined as context of `g`; `sn` is evidence that
    // supports `under`, a Goal under it; `cs` is context of `sn`. GSN allows
    // none of those lines.
    let document = case(
        &[
            element("Claim", "g", ""),
            element("Claim", "g2", ""),
            element("Claim", "gc", ""),
            element("Claim", "under", ""),
            element("ArtifactReference", "sn", ""),
            element("ArtifactReference", "cs", ""),
            element("AssertedInference", "top", r#" source="g2" target="g""#),
            element("AssertedContext", "xc", r#" source="gc" target="g""#),
            element("AssertedEvidence", "e", r#" source="sn" target="g2""#),
            element("AssertedInference", "iu", r#" source="under" target="sn""#),
            element("AssertedContext", "xs", r#" source="cs" target="sn""#),
        ]
        .concat(),
    );
    let shown = view(&document, "en");
    assert!(
        !af_gsn::wellformed::check(&document, &shown).is_empty(),
        "setup: the lines are reported"
    );
    for id in ["gc", "under", "cs"] {
        assert_eq!(
            connect_targets(&document, &shown, id).err(),
            Some(Refusal::JoinNotMoved),
            "{id}"
        );
    }
}

#[test]
fn w48_where_a_node_may_be_connected() {
    let document = argument();
    // Context goes under a Goal or a Strategy, not under a leaf, and not
    // where it is.
    assert_eq!(refusal(&document, "c", "g2"), None);
    assert_eq!(refusal(&document, "c", "s"), None);
    assert_eq!(refusal(&document, "c", "a"), None);
    assert_eq!(refusal(&document, "c", "sn"), Some(Refusal::Leaf));
    assert_eq!(refusal(&document, "c", "g"), Some(Refusal::AlreadyThere));
    assert_eq!(refusal(&document, "c", "far"), Some(Refusal::OtherPackage));
    // A Goal: not under what is under it, which would be a loop
    // (§1:2.2.2), nor under the Strategy it is under already.
    assert_eq!(
        refusal(&document, "d", "shared"),
        Some(Refusal::UnderItself)
    );
    assert_eq!(refusal(&document, "d", "d"), Some(Refusal::UnderItself));
    assert_eq!(refusal(&document, "a", "s"), Some(Refusal::AlreadyThere));
    assert_eq!(refusal(&document, "d", "s"), None);
    assert_eq!(refusal(&document, "d", "u"), None);
    // A challenger counts as under what it challenges.
    assert_eq!(refusal(&document, "b", "k"), Some(Refusal::UnderItself));
    // Evidence: under a Goal, not under a Strategy.
    assert_eq!(refusal(&document, "sn", "b"), None);
    assert_eq!(
        refusal(&document, "sn", "s"),
        Some(Refusal::NotUnderStrategy)
    );
}

#[test]
fn w49_context_gets_a_context_line_and_keeps_its_own() {
    let mut document = argument();
    connected(&mut document, "c", "g2", EdgeKind::InContextOf);
    // A context of three: under a Strategy too.
    connected(&mut document, "c", "s", EdgeKind::InContextOf);
    // Each its own relationship; the first is as it was.
    assert_eq!(sources(&document, "x1"), vec!["c"]);
}

#[test]
fn w49_a_goal_under_a_goal_gets_an_inference_and_evidence_gets_evidence() {
    let mut document = argument();
    let before = ids(&document).len();
    connected(&mut document, "d", "g", EdgeKind::SupportedBy);
    connected(&mut document, "sn", "b", EdgeKind::SupportedBy);
    // One new relationship each, and nothing else.
    assert_eq!(ids(&document).len(), before + 2);
    assert_eq!(sources(&document, "id"), vec!["d"]);
    assert_eq!(sources(&document, "e1"), vec!["sn"]);
    let kinds: BTreeSet<_> = document
        .elements()
        .filter(|element| !argument().contains(element.id().as_str()))
        .map(|element| format!("{:?}", element.kind()))
        .collect();
    assert_eq!(
        kinds,
        BTreeSet::from([
            "AssertedEvidence".to_owned(),
            "AssertedInference".to_owned()
        ])
    );
}

#[test]
fn w49_a_goal_under_a_strategy_joins_its_inference() {
    let mut document = argument();
    let before = ids(&document);
    connected(&mut document, "d", "s", EdgeKind::SupportedBy);
    assert_eq!(sources(&document, "i1"), vec!["a", "b", "d"]);
    // Its own line to g2 stays, and nothing was created.
    assert_eq!(sources(&document, "id"), vec!["d"]);
    assert_eq!(ids(&document), before);
}

#[test]
fn w49_a_goal_connected_under_a_new_strategy_takes_its_place() {
    let mut document = argument();
    let shown = view(&document, "en");
    let strategy = add(
        &mut document,
        &shown,
        Target::Node("g"),
        ElementKind::Strategy,
    )
    .unwrap_or_else(|error| panic!("{error}"))
    .element;
    assert_eq!(placeholders(&view(&document, "en")).len(), 1);
    connected(&mut document, "d", &strategy, EdgeKind::SupportedBy);
    assert!(placeholders(&view(&document, "en")).is_empty());
    assert_eq!(sources(&document, "id"), vec!["d"]);
}

#[test]
fn w11_support_connected_under_an_undeveloped_goal_develops_it() {
    let mut document = argument();
    let shown = view(&document, "en");
    let targets = connect_targets(&document, &shown, "d").unwrap_or_else(|why| panic!("{why:?}"));
    let develops = |id: &str| {
        targets
            .nodes
            .iter()
            .find(|target| target.node == id)
            .is_some_and(|target| target.develops)
    };
    assert!(develops("todo"));
    assert!(!develops("g"));
    // Context does not develop a Goal.
    let context = connect_targets(&document, &shown, "c").unwrap_or_else(|why| panic!("{why:?}"));
    assert!(context.nodes.iter().all(|target| !target.develops));

    connected(&mut document, "d", "todo", EdgeKind::SupportedBy);
    let after = view(&document, "en");
    let todo = after.nodes.iter().find(|node| node.id == "todo");
    assert_eq!(todo.map(|node| node.undeveloped), Some(false));
}

#[test]
fn w50_an_inference_something_makes_a_claim_about_gains_no_premise() {
    // `kr` challenges the inference of the Strategy `u`.
    let mut document = case(
        &[
            element("Claim", "g", ""),
            element("Claim", "g2", ""),
            element("Claim", "d", ""),
            element("Claim", "only", ""),
            element("Claim", "kr", ""),
            element("ArgumentReasoning", "u", ""),
            element("AssertedInference", "id", r#" source="d" target="g""#),
            element(
                "AssertedInference",
                "iu",
                r#" source="only" target="g2" reasoning="u""#,
            ),
            element(
                "AssertedInference",
                "ch",
                r#" source="kr" target="iu" isCounter="true""#,
            ),
        ]
        .concat(),
    );
    assert_eq!(refused(&mut document, "d", "u"), Refusal::Entangled);
    // A new relationship of its own is made beside it.
    connected(&mut document, "d", "g2", EdgeKind::SupportedBy);
}

#[test]
fn refusals_leave_the_document_as_it_was() {
    let mut document = argument();
    assert_eq!(refused(&mut document, "s", "g2"), Refusal::NotConnectable);
    // `g` is joined to nothing, and `a` is under it.
    assert_eq!(refused(&mut document, "g", "a"), Refusal::UnderItself);
    assert_eq!(refused(&mut document, "mis", "g"), Refusal::JoinNotMoved);
    assert_eq!(refused(&mut document, "d", "shared"), Refusal::UnderItself);
    assert_eq!(refused(&mut document, "c", "g"), Refusal::AlreadyThere);
    assert_eq!(refused(&mut document, "c", "far"), Refusal::OtherPackage);
    assert_eq!(refused(&mut document, "sn", "s"), Refusal::NotUnderStrategy);
    assert_eq!(refused(&mut document, "c", "sn"), Refusal::Leaf);
}

#[test]
fn a_connection_in_each_sample_keeps_the_file_valid() {
    for name in SAMPLES {
        let original = sample(name);
        let shown = view(&original, "en");
        let problems = sacm::validation::validate(&original).len();
        let gsn = problems_of(&original, &shown);
        let mut made = 0;
        for node in shown.nodes.iter().take(60) {
            let Ok(targets) = connect_targets(&original, &shown, &node.id) else {
                continue;
            };
            // Each place offered is a connection that is made (a few per node).
            for target in targets
                .nodes
                .iter()
                .filter(|target| target.refusal.is_none())
                .take(4)
            {
                let mut document = original.clone();
                if let Err(error) = connect_node(&mut document, &shown, &node.id, &target.node) {
                    panic!("{name}: {} to {} is offered: {error}", node.id, target.node);
                }
                made += 1;
                let after = view(&document, "en");
                assert!(
                    after
                        .edges
                        .iter()
                        .any(|edge| edge.from == target.node && edge.to == node.id),
                    "{name}: {} to {}",
                    node.id,
                    target.node
                );
                assert!(
                    lines(&shown).is_subset(&lines(&after)),
                    "{name}: {} to {}: a line went",
                    node.id,
                    target.node
                );
                assert_eq!(after.nodes.len(), shown.nodes.len(), "{name}: {}", node.id);
                assert_eq!(
                    after.findings.len(),
                    shown.findings.len(),
                    "{name}: {} to {}",
                    node.id,
                    target.node
                );
                // No GSN problem made: a line GSN does not allow is not
                // copied. One may go: support connected under an undeveloped
                // Goal develops it (W11).
                let made_now = problems_of(&document, &after);
                assert!(
                    made_now.is_subset(&gsn),
                    "{name}: {} to {}: {:?}",
                    node.id,
                    target.node,
                    made_now.difference(&gsn).collect::<Vec<_>>()
                );
                assert_eq!(
                    sacm::validation::validate(&document).len(),
                    problems,
                    "{name}: {} to {}",
                    node.id,
                    target.node
                );
                let written =
                    xmi::write(&document, &WriteOptions::default().with_mode(Mode::Strict));
                let bytes =
                    written.unwrap_or_else(|error| panic!("{name}: {}: {error:?}", node.id));
                // It reads back under both parents.
                let back = view(&read(bytes.as_bytes()), "en");
                assert_eq!(lines(&back), lines(&after), "{name}: {}", node.id);
            }
        }
        assert!(made > 0, "{name}: no node was connected");
    }
}
