//! Removing a node and what is under it, against the writing rules W18 to W20
//! of `docs/standards/sacm-gsn-mapping.md`: exactly what [`removal`] lists
//! goes, everything else reads back as it did, and the file stays valid.

use std::collections::BTreeSet;

use af_gsn::ElementKind;
use af_gsn::commands::{AddError, Refusal, Target, add, removal, remove};
use af_gsn::view::{Code, EdgeKind, NodeKind, View, view};
use sacm::model::{Document, ReferenceEnd};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

const SAMPLES: [&str; 7] = [
    "assurance-forge-example.sacm.xmi",
    "sacm_example_core_argument.sacm.xmi",
    "sample.sacm.xmi",
    "open-autonomy-safety-case.updated.v2.sacm.xmi",
    "oasc-ja.sacm.xmi",
    "safety-case-sanitized-strict.sacm.xmi",
    "challenges.sacm.xmi",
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

/// An AssuranceCasePackage holding one ArgumentPackage with `body`.
fn case(body: &str) -> Document {
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    {body}
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    read(text.as_bytes())
}

fn element(kind: &str, id: &str, attributes: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"{attributes}><name content="{id}"/></argumentElement>"#
    )
}

/// `g` supported through the Strategy `s` by `sub` and `other`; evidence
/// `sn` for `sub`; context `c` for `g`; `shared` supports both `sub` and
/// `top`, a second top-level goal; `k` challenges `sub`.
fn argument() -> Document {
    case(
        &[
            element("Claim", "g", ""),
            element("Claim", "top", ""),
            element("Claim", "sub", ""),
            element("Claim", "other", ""),
            element("Claim", "shared", ""),
            element("Claim", "k", ""),
            element("ArgumentReasoning", "s", ""),
            element("ArtifactReference", "sn", ""),
            element("ArtifactReference", "c", ""),
            element(
                "AssertedInference",
                "i1",
                r#" source="sub other" target="g" reasoning="s""#,
            ),
            element(
                "AssertedInference",
                "i2",
                r#" source="shared" target="sub""#,
            ),
            element(
                "AssertedInference",
                "i3",
                r#" source="shared" target="top""#,
            ),
            element("AssertedEvidence", "e1", r#" source="sn" target="sub""#),
            element("AssertedContext", "x1", r#" source="c" target="g""#),
            element(
                "AssertedInference",
                "ch",
                r#" source="k" target="sub" isCounter="true""#,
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

fn nodes(view: &View) -> BTreeSet<String> {
    view.nodes.iter().map(|node| node.id.clone()).collect()
}

fn set(list: &[&str]) -> BTreeSet<String> {
    list.iter().map(|id| (*id).to_owned()).collect()
}

fn listed(document: &Document, id: &str) -> Vec<String> {
    let shown = view(document, "en");
    removal(document, &shown, id)
        .unwrap_or_else(|refusal| panic!("{id}: {refusal:?}"))
        .nodes
}

fn removed(document: &mut Document, id: &str) -> Option<String> {
    let shown = view(document, "en");
    remove(document, &shown, id)
        .unwrap_or_else(|error| panic!("{id}: {error}"))
        .parent
}

/// The nodes drawn under nothing: no edge reaches them (a challenge is drawn
/// under what it challenges).
fn roots(view: &View) -> BTreeSet<String> {
    let under: BTreeSet<&str> = view
        .edges
        .iter()
        .map(|edge| {
            if edge.kind == EdgeKind::Challenge {
                edge.from.as_str()
            } else {
                edge.to.as_str()
            }
        })
        .collect();
    view.nodes
        .iter()
        .map(|node| node.id.clone())
        .filter(|id| !under.contains(id.as_str()))
        .collect()
}

fn placeholders(view: &View) -> Vec<String> {
    view.unplaced
        .iter()
        .filter(|item| item.code == Code::Placeholder)
        .map(|item| item.id.clone())
        .collect()
}

#[test]
fn a_leaf_goes_alone_with_its_relationship() {
    let mut document = argument();
    assert_eq!(listed(&document, "sn"), ["sn"]);
    assert_eq!(removed(&mut document, "sn").as_deref(), Some("sub"));
    assert!(!document.contains("sn") && !document.contains("e1"));
    assert!(document.contains("sub"));
    let after = view(&document, "en");
    let mut left = nodes(&view(&argument(), "en"));
    left.remove("sn");
    assert_eq!(nodes(&after), left);
}

#[test]
fn w18_what_is_under_a_node_goes_with_it_unless_it_is_also_under_one_that_stays() {
    let mut document = argument();
    // `shared` also supports `top`, which stays; `k` challenges `sub`, which goes.
    let list = listed(&document, "g");
    assert_eq!(list[0], "g");
    assert_eq!(
        list.iter().cloned().collect::<BTreeSet<_>>(),
        set(&["g", "s", "sub", "other", "sn", "c", "k"])
    );
    assert_eq!(removed(&mut document, "g"), None);
    let after = view(&document, "en");
    assert_eq!(nodes(&after), set(&["top", "shared"]));
    for gone in ["i1", "i2", "e1", "x1", "ch"] {
        assert!(!document.contains(gone), "{gone}");
    }
    // `shared` keeps its line to `top`, and nothing else changed.
    assert!(after.edges.iter().any(|edge| edge.relationship == "i3"));
    assert!(after.findings.is_empty(), "{:?}", after.findings);
    assert!(sacm::validation::validate(&document).is_empty());
}

#[test]
fn w18_one_goal_of_a_strategy_goes_and_the_others_stay() {
    let mut document = argument();
    assert_eq!(listed(&document, "other"), ["other"]);
    assert_eq!(removed(&mut document, "other").as_deref(), Some("s"));
    let sources: Vec<String> = document
        .get("i1")
        .map(|inference| {
            inference
                .sources()
                .iter()
                .map(|id| id.as_str().to_owned())
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(sources, ["sub"]);
}

#[test]
fn w20_a_strategy_that_loses_its_last_goal_holds_the_place_of_the_next() {
    let mut document = argument();
    removed(&mut document, "other");
    assert_eq!(removed(&mut document, "sub").as_deref(), Some("s"));
    let after = view(&document, "en");
    assert_eq!(nodes(&after), set(&["g", "s", "c", "top", "shared"]));
    // The Strategy is still drawn under `g`, through the inference it was
    // the reasoning of, which now holds a placeholder.
    assert!(
        after
            .edges
            .iter()
            .any(|edge| edge.from == "g" && edge.to == "s" && edge.relationship == "i1")
    );
    let held = placeholders(&after);
    assert_eq!(held.len(), 1);
    assert!(after.findings.is_empty(), "{:?}", after.findings);
    // And the next Goal takes it.
    let goal = add(&mut document, &after, Target::Node("s"), ElementKind::Goal)
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(goal.element, held[0]);
}

#[test]
fn a_strategy_added_and_removed_leaves_the_file_as_it_was() {
    let mut document = argument();
    let before = ids(&document);
    let shown = view(&document, "en");
    let added = add(
        &mut document,
        &shown,
        Target::Node("top"),
        ElementKind::Strategy,
    )
    .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(listed(&document, &added.element), [added.element.as_str()]);
    removed(&mut document, &added.element);
    assert_eq!(ids(&document), before);
}

#[test]
fn w19_a_reference_the_diagram_does_not_draw_refuses_the_removal() {
    let mut document = case(
        &[
            element("Claim", "g", ""),
            element("Claim", "about", r#" metaClaim="g""#),
        ]
        .concat(),
    );
    let before = document.clone();
    let shown = view(&document, "en");
    assert_eq!(removal(&document, &shown, "g"), Err(Refusal::Entangled));
    assert!(matches!(
        remove(&mut document, &shown, "g"),
        Err(AddError::Refused(Refusal::Entangled))
    ));
    assert!(document == before);
    assert_eq!(
        removal(&document, &shown, "nothing"),
        Err(Refusal::NotANode)
    );
}

/// Every node of a few of each kind, on every sample: what is listed goes,
/// every other node stays, nothing new is reported, and the file is still
/// valid and written.
#[test]
fn every_removal_deletes_what_it_lists_on_every_sample() {
    let mut checked = 0;
    for name in SAMPLES {
        let document = sample(name);
        let before = view(&document, "en");
        let diagnostics = sacm::validation::validate(&document).len();
        let all = nodes(&before);
        for kind in [
            NodeKind::Goal,
            NodeKind::Strategy,
            NodeKind::Solution,
            NodeKind::Context,
            NodeKind::Assumption,
            NodeKind::Justification,
            NodeKind::Neutral,
        ] {
            for node in before.nodes.iter().filter(|node| node.kind == kind).take(3) {
                let what = format!("{name} {}", node.id);
                let mut edited = document.clone();
                let Ok(plan) = removal(&document, &before, &node.id) else {
                    assert!(matches!(
                        remove(&mut edited, &before, &node.id),
                        Err(AddError::Refused(_))
                    ));
                    assert!(edited == document, "{what}");
                    continue;
                };
                remove(&mut edited, &before, &node.id)
                    .unwrap_or_else(|error| panic!("{what}: {error}"));
                let after = view(&edited, "en");
                let mut left = all.clone();
                for gone in &plan.nodes {
                    left.remove(gone);
                }
                assert_eq!(nodes(&after), left, "{what}");
                for finding in &after.findings {
                    assert!(before.findings.contains(finding), "{what}: {finding:?}");
                }
                assert!(
                    sacm::validation::validate(&edited).len() <= diagnostics,
                    "{what}: new validation diagnostics"
                );
                assert!(
                    xmi::write(&edited, &WriteOptions::default()).is_ok(),
                    "{what}: not written"
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 30, "only {checked} removals were checked");
}

/// W20 holds a place only in an inference R16 would hide it in: under a
/// challenge or an assumed inference, the placeholder would be drawn as an
/// empty Goal nobody asked for, so the inference goes instead.
#[test]
fn w20_holds_no_place_that_would_be_drawn() {
    // An assumed inference draws the Strategy under the goal, and nothing
    // else would once the inference goes, so it goes too and is listed.
    let argued = |attributes: &str| {
        case(
            &[
                element("Claim", "g", ""),
                element("Claim", "k", ""),
                element("ArgumentReasoning", "s", ""),
                element("AssertedInference", "i", attributes),
            ]
            .concat(),
        )
    };
    let mut document =
        argued(r#" source="k" target="g" reasoning="s" assertionDeclaration="assumed""#);
    let before = view(&document, "en");
    assert_eq!(listed(&document, "k"), ["k", "s"]);
    removed(&mut document, "k");
    let after = view(&document, "en");
    assert_eq!(nodes(&after), set(&["g"]));
    assert!(placeholders(&after).is_empty());
    assert_eq!(roots(&after), roots(&before));
    // A challenge does not draw its reasoning (E5), which would lose the
    // challenge unseen (W19): refused.
    refused_as_entangled(
        &argued(r#" source="k" target="g" reasoning="s" isCounter="true""#),
        "k",
    );
}

/// A node whose only line goes with its relationship goes too, and is
/// listed: under a Strategy drawn under two goals, a premise of the one
/// removed is not left joined to nothing.
#[test]
fn w18_a_premise_whose_line_goes_is_listed_and_goes() {
    let mut document = case(
        &[
            element("Claim", "g1", ""),
            element("Claim", "g2", ""),
            element("Claim", "sub", ""),
            element("Claim", "other", ""),
            element("ArgumentReasoning", "s", ""),
            element(
                "AssertedInference",
                "i1",
                r#" source="sub" target="g1" reasoning="s""#,
            ),
            element(
                "AssertedInference",
                "i2",
                r#" source="other" target="g2" reasoning="s""#,
            ),
        ]
        .concat(),
    );
    assert_eq!(listed(&document, "g1"), ["g1", "sub"]);
    removed(&mut document, "g1");
    assert_eq!(nodes(&view(&document, "en")), set(&["g2", "s", "other"]));
    // And a Strategy above a premise removed stays, listed or not.
    let document = case(
        &[
            element("Claim", "g", ""),
            element("Claim", "k", ""),
            element("ArgumentReasoning", "s", ""),
            element(
                "AssertedInference",
                "i",
                r#" source="k" target="g" reasoning="s" assertionDeclaration="assumed""#,
            ),
        ]
        .concat(),
    );
    assert_eq!(listed(&document, "g"), ["g", "s", "k"]);
}

/// `g2` and `g3` support `g1` through one inference `i`, with `attributes`
/// and holding `inner`; `extra` is added to the package.
fn two_premises(attributes: &str, inner: &str, extra: &str) -> Document {
    case(&format!(
        r#"{}{}{}<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="g2 g3" target="g1"{attributes}><name content="i"/>{inner}</argumentElement>{extra}"#,
        element("Claim", "g1", ""),
        element("Claim", "g2", ""),
        element("Claim", "g3", ""),
    ))
}

#[test]
fn w18_a_premise_is_taken_out_of_a_relationship_only_as_w37_takes_it_out() {
    // #929: removing `g3` would leave "g2 supports g1" saying what
    // "g2 and g3 support g1" said. W37 refuses that change; so does W18.
    let described = r#"<description xmi:id="d"><content><value lang="en" content="Both together"/></content></description>"#;
    let challenge = [
        element("Claim", "k", ""),
        element(
            "AssertedInference",
            "ch",
            r#" source="k" target="i" isCounter="true""#,
        ),
    ]
    .concat();
    let cases: [(&str, Document, Refusal); 7] = [
        (
            "the issue's: assumed, with a description",
            two_premises(r#" assertionDeclaration="assumed""#, described, ""),
            Refusal::Entangled,
        ),
        (
            "axiomatic",
            two_premises(r#" assertionDeclaration="axiomatic""#, "", ""),
            Refusal::Entangled,
        ),
        (
            "needsSupport",
            two_premises(r#" assertionDeclaration="needsSupport""#, "", ""),
            Refusal::Entangled,
        ),
        (
            "abstract",
            two_premises(r#" isAbstract="true""#, "", ""),
            Refusal::Entangled,
        ),
        (
            "challenged",
            two_premises("", "", &challenge),
            Refusal::PremiseLineChallenged,
        ),
        // Refused before #929 too; kept so the two paths stay together.
        (
            "a metaClaim the diagram does not draw as an ACP",
            two_premises(r#" metaClaim="m""#, "", &element("Claim", "m", "")),
            Refusal::Entangled,
        ),
        (
            "a metaClaim in another file",
            two_premises("", r#"<metaClaim href="other.xmi#g9"/>"#, ""),
            Refusal::Entangled,
        ),
    ];
    // Every case is asked, so a break check sees each one fail.
    let mut wrong: Vec<String> = Vec::new();
    for (name, document, refusal) in cases {
        let shown = view(&document, "en");
        let listed = removal(&document, &shown, "g3");
        if listed != Err(refusal) {
            wrong.push(format!("{name}: removal {listed:?}"));
        }
        let mut changed = document.clone();
        match remove(&mut changed, &shown, "g3") {
            Err(AddError::Refused(r)) if r == refusal => {}
            other => wrong.push(format!("{name}: remove {:?}", other.err())),
        }
        let sources: Vec<String> = changed
            .get("i")
            .map(|inference| {
                inference
                    .sources()
                    .iter()
                    .map(|id| id.as_str().to_owned())
                    .collect()
            })
            .unwrap_or_default();
        if sources != ["g2", "g3"] || !changed.contains("g3") {
            wrong.push(format!("{name}: changed to {sources:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    // A plain inference loses the premise, as before; so does a described
    // one, which keeps its description (W25), and the removal says so.
    // A challenge that goes with the removal, here one whose only source is
    // the premise removed, does not refuse it.
    let going_challenge = element(
        "AssertedInference",
        "ch",
        r#" source="g3" target="i" isCounter="true""#,
    );
    for (name, mut document, described) in [
        ("plain", two_premises("", "", ""), Vec::<String>::new()),
        (
            "described",
            two_premises("", described, ""),
            vec!["i".to_owned()],
        ),
        (
            "its challenge goes too",
            two_premises("", "", &going_challenge),
            Vec::new(),
        ),
    ] {
        let shown = view(&document, "en");
        let listed = removal(&document, &shown, "g3")
            .unwrap_or_else(|refusal| panic!("{name}: refused {refusal:?}"));
        assert_eq!(listed.described, described, "{name}");
        removed(&mut document, "g3");
        let sources: Vec<String> = document
            .get("i")
            .map(|inference| {
                inference
                    .sources()
                    .iter()
                    .map(|id| id.as_str().to_owned())
                    .collect()
            })
            .unwrap_or_default();
        assert_eq!(sources, ["g2"], "{name}");
        assert_eq!(
            document
                .get("i")
                .is_some_and(|inference| inference.descriptions().next().is_some()),
            !described.is_empty(),
            "{name}: the description stays"
        );
        assert!(!document.contains("ch"), "{name}");
    }
}

#[test]
fn w18_a_goal_under_a_described_inference_of_a_real_file_is_removed() {
    // #929's review: every inference of the Open Autonomy Safety Case holds
    // a description naming its premises. Removing one premise keeps it and
    // lists it, rather than refusing the removal.
    let mut document = sample("open-autonomy-safety-case.updated.v2.sacm.xmi");
    let shown = view(&document, "en");
    let listed =
        removal(&document, &shown, "G5").unwrap_or_else(|refusal| panic!("refused {refusal:?}"));
    assert_eq!(listed.described, ["AI_TopLevel"]);
    remove(&mut document, &shown, "G5").unwrap_or_else(|error| panic!("{error:?}"));
    let sources: Vec<String> = document
        .get("AI_TopLevel")
        .map(|inference| {
            inference
                .sources()
                .iter()
                .map(|id| id.as_str().to_owned())
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(sources, ["G3", "G4"]);
}

#[test]
fn w20_a_described_inference_holds_a_place_and_says_so() {
    // #929: the description of "g2 supports g1 through s" stays with the
    // inference that holds the place of the next Goal, and the removal
    // lists it.
    let document = case(
        &[
            element("Claim", "g1", ""),
            element("Claim", "g2", ""),
            element("ArgumentReasoning", "s", ""),
            r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="g2" target="g1" reasoning="s"><name content="i"/><description xmi:id="d"><content><value lang="en" content="Why"/></content></description></argumentElement>"#.to_owned(),
        ]
        .concat(),
    );
    let shown = view(&document, "en");
    let listed =
        removal(&document, &shown, "g2").unwrap_or_else(|refusal| panic!("refused {refusal:?}"));
    assert_eq!(listed.described, ["i"]);
    let mut changed = document.clone();
    remove(&mut changed, &shown, "g2").unwrap_or_else(|error| panic!("{error:?}"));
    assert!(!changed.contains("g2") && changed.contains("i"));
}

#[test]
fn w19_a_relationship_with_a_meta_claim_in_another_file_does_not_go_unseen() {
    // The view draws no ACP for it, so the removal could not list it.
    let document = case(&format!(
        r#"{}{}<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="g2" target="g1"><name content="i"/><metaClaim href="other.xmi#g9"/></argumentElement>"#,
        element("Claim", "g1", ""),
        element("Claim", "g2", ""),
    ));
    let shown = view(&document, "en");
    assert_eq!(removal(&document, &shown, "g2"), Err(Refusal::Entangled));
    let mut changed = document.clone();
    assert!(matches!(
        remove(&mut changed, &shown, "g2"),
        Err(AddError::Refused(Refusal::Entangled))
    ));
    assert!(changed == document);
}

/// `removal` and `remove` of `id` are refused as entangled, and change
/// nothing.
fn refused_as_entangled(document: &Document, id: &str) {
    let shown = view(document, "en");
    assert_eq!(
        removal(document, &shown, id),
        Err(Refusal::Entangled),
        "{id}"
    );
    let mut changed = document.clone();
    assert!(
        matches!(
            remove(&mut changed, &shown, id),
            Err(AddError::Refused(Refusal::Entangled))
        ),
        "{id}"
    );
    assert!(changed == *document, "{id}");
}

#[test]
fn w19_a_source_in_another_file_does_not_go_unseen() {
    // #1830: `i` is supported by `g2` here and by `g9` in another file.
    // Removing `g2`, or `g1` with what is under it, deleted `i` and the
    // other file's support with it.
    let inference = |reasoning: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i"{reasoning} target="g1"><name content="i"/><source xmi:idref="g2"/><source href="other.xmi#g9"/></argumentElement>"#
        )
    };
    let goals = [
        element("Claim", "g1", ""),
        element("Claim", "g2", ""),
        element("ArgumentReasoning", "s", ""),
    ]
    .concat();
    let direct = case(&format!("{goals}{}", inference("")));
    refused_as_entangled(&direct, "g2");
    refused_as_entangled(&direct, "g1");
    // Under a Strategy the inference would stay, holding the place of a
    // Goal beside the one it has in the other file (W20, as W37).
    let argued = case(&format!("{goals}{}", inference(r#" reasoning="s""#)));
    for id in ["g2", "s", "g1"] {
        refused_as_entangled(&argued, id);
    }
    // One whose reasoning is in another file.
    let elsewhere = case(&format!(
        r#"{goals}<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="g2" target="g1"><name content="i"/><reasoning href="other.xmi#s9"/></argumentElement>"#
    ));
    refused_as_entangled(&elsewhere, "g2");
    // A premise beside another of this file is taken out: the other file's
    // stays.
    let both = case(&format!(
        r#"{goals}{}<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" target="g1"><name content="i"/><source xmi:idref="g2"/><source xmi:idref="g3"/><source href="other.xmi#g9"/></argumentElement>"#,
        element("Claim", "g3", "")
    ));
    let mut changed = both.clone();
    remove(&mut changed, &view(&both, "en"), "g2").unwrap_or_else(|error| panic!("{error:?}"));
    let written = xmi::write(&changed, &WriteOptions::default())
        .unwrap_or_else(|error| panic!("written: {error:?}"));
    for document in [&changed, &read(written.as_bytes())] {
        let kept = document
            .get("i")
            .unwrap_or_else(|| panic!("the inference stays"));
        let here: Vec<&str> = kept.sources().iter().map(|id| id.as_str()).collect();
        assert_eq!(here, ["g3"]);
        let there: Vec<&str> = kept
            .hrefs(ReferenceEnd::Source)
            .iter()
            .map(|href| href.as_str())
            .collect();
        assert_eq!(there, ["other.xmi#g9"]);
        assert_eq!(kept.target().map(|id| id.as_str()), Some("g1"));
        assert!(document.get("g2").is_none());
    }
}

#[test]
fn w19_a_relationship_the_diagram_does_not_draw_does_not_lose_a_source_unseen() {
    // C5: `u` joins artifacts (E10) and stays for `sn2` when `sn1` goes; it
    // lost `sn1`, and nothing said so.
    let goals = [
        element("Claim", "g1", ""),
        element("ArtifactReference", "sn1", ""),
        element("ArtifactReference", "sn2", ""),
        element("ArtifactReference", "sn3", ""),
        element("AssertedEvidence", "e1", r#" source="sn1" target="g1""#),
        element("AssertedEvidence", "e2", r#" source="sn2" target="g1""#),
        element("AssertedEvidence", "e3", r#" source="sn3" target="g1""#),
    ]
    .concat();
    let unseen = element(
        "AssertedArtifactSupport",
        "u",
        r#" source="sn1 sn2" target="sn3""#,
    );
    let document = case(&format!("{goals}{unseen}"));
    refused_as_entangled(&document, "sn1");
    refused_as_entangled(&document, "sn2");
    assert_eq!(
        removal(&case(&goals), &view(&case(&goals), "en"), "sn1").map(|_| ()),
        Ok(())
    );
}

#[test]
fn w19_a_drawn_relationship_with_an_end_the_diagram_does_not_draw_does_not_go_unseen() {
    // R3: the line `i` draws leaves out one end it has in this file: a
    // source held in an interface, or a reasoning no line goes to.
    let goals = [
        element("Claim", "g1", ""),
        element("Claim", "g2", ""),
        element("Claim", "g3", ""),
        element("ArtifactReference", "c1", ""),
        element("ArgumentReasoning", "s", ""),
    ]
    .concat();
    let interface = r#"<argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api"><name content="api"/><argumentElement xmi:type="sacm:Claim" xmi:id="published" isCitation="true" citedElement="g3" assertionDeclaration="asCited"/></argumentElement>"#;
    for (inside, hidden, chosen) in [
        (
            format!(
                "{interface}{}",
                element(
                    "AssertedInference",
                    "i",
                    r#" source="g2 published" target="g1""#
                )
            ),
            "published",
            "g1",
        ),
        (
            element(
                "AssertedContext",
                "i",
                r#" source="c1" target="g1" reasoning="s""#,
            ),
            "s",
            "g1",
        ),
        (
            element(
                "AssertedContext",
                "i",
                r#" source="c1" target="g1" reasoning="s""#,
            ),
            "s",
            "c1",
        ),
    ] {
        let document = case(&format!("{goals}{inside}"));
        let shown = view(&document, "en");
        let drawn: Vec<_> = shown
            .edges
            .iter()
            .filter(|edge| edge.relationship == "i")
            .collect();
        assert!(!drawn.is_empty(), "setup: {inside} is drawn");
        assert!(
            drawn
                .iter()
                .all(|edge| edge.from != hidden && edge.to != hidden),
            "setup: {hidden} is not"
        );
        refused_as_entangled(&document, chosen);
    }
}

#[test]
fn w19_a_relationship_the_diagram_does_not_draw_does_not_go_unseen() {
    // #1757: the removal deleted a relationship between artifacts (E10), or
    // one with an end the diagram cannot place (E7), and listed neither.
    let goals = [
        element("Claim", "g1", ""),
        element("ArtifactReference", "sn1", ""),
        element("ArtifactReference", "sn2", ""),
        element("AssertedEvidence", "e1", r#" source="sn1" target="g1""#),
        element("AssertedEvidence", "e2", r#" source="sn2" target="g1""#),
    ]
    .concat();
    for unseen in [
        element(
            "AssertedArtifactSupport",
            "u",
            r#" source="sn2" target="sn1""#,
        ),
        element("AssertedInference", "u", r#" source="sn1" target="e2""#),
        element("AssertedInference", "u", r#" source="sn1""#),
    ] {
        let document = case(&format!("{goals}{unseen}"));
        assert!(
            view(&document, "en")
                .edges
                .iter()
                .all(|edge| edge.relationship != "u"),
            "setup: {unseen} is not drawn"
        );
        refused_as_entangled(&document, "sn1");
        refused_as_entangled(&document, "g1");
    }
    // Without it, the same removals are made.
    let document = case(&goals);
    assert_eq!(listed(&document, "sn1"), ["sn1"]);
}
