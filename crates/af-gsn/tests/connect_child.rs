//! Connecting a child from its parent (W96 of
//! `docs/standards/sacm-gsn-mapping.md`, #1324), a node joined to nothing
//! connected (W47 as changed for #1324), and the warning on an away element
//! joined to nothing (AF-GSN-036). A node of the parent's module gets the
//! line `connect_node` gives it (W49); an element of another module, which
//! the whole case draws, is cited by an away element of the parent's module
//! (W60, W66): the one there that cites it and is joined to nothing, else a
//! new one. Each write reads back strictly with no diagnostic; each refusal
//! leaves the document as it was.

use af_gsn::commands::{
    AddError, Line, Refusal, Repair, Target, connect_child, connect_children, connect_node,
    connect_node_as, connect_targets, move_node, move_targets, remove, remove_line, repairs,
};
use af_gsn::view::{EdgeKind, View, view};
use af_gsn::wellformed::{Rule, check};
use sacm::model::{AssertionDeclaration, Document, ReferenceEnd};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

fn strict(bytes: &[u8]) -> sacm::xmi::ReadOutput {
    xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("a strict read refused it: {error:?}"))
}

fn sample(name: &str) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    strict(&bytes).document().clone()
}

fn bytes(document: &Document) -> String {
    xmi::write(document, &WriteOptions::default()).expect("written")
}

/// Written and read back strictly: no diagnostic, the same document, and
/// the same bytes written again.
fn reads_back(document: &Document) {
    let written = bytes(document);
    let read = strict(written.as_bytes());
    assert!(read.diagnostics().is_empty(), "{:?}", read.diagnostics());
    assert_eq!(read.document(), document, "reads back as written");
    assert_eq!(bytes(read.document()), written);
}

fn element(kind: &str, id: &str, attributes: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"{attributes}><name content="{id}"/></argumentElement>"#
    )
}

/// One module: `g` supported by `a`, which has the evidence `sn`; `g2` with
/// nothing under it; `top`, a Goal joined to nothing; `free`, an Assumption
/// joined to nothing; `c`, context of `g`.
fn one_module() -> Document {
    let body = [
        element("Claim", "g", ""),
        element("Claim", "g2", ""),
        element("Claim", "a", ""),
        element("Claim", "top", ""),
        element("Claim", "free", r#" assertionDeclaration="assumed""#),
        element("ArtifactReference", "sn", ""),
        element("ArtifactReference", "c", ""),
        element("AssertedInference", "i1", r#" source="a" target="g""#),
        element("AssertedEvidence", "e1", r#" source="sn" target="a""#),
        element("AssertedContext", "x1", r#" source="c" target="g""#),
    ]
    .concat();
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    {body}
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    strict(text.as_bytes()).document().clone()
}

fn has_line(view: &View, from: &str, to: &str, kind: EdgeKind) -> bool {
    view.edges
        .iter()
        .any(|edge| edge.from == from && edge.to == to && edge.kind == kind)
}

fn refused<T: std::fmt::Debug>(result: Result<T, AddError>) -> Refusal {
    match result {
        Err(AddError::Refused(refusal)) => refusal,
        other => panic!("not refused: {other:?}"),
    }
}

fn target<'t>(
    targets: &'t af_gsn::commands::ConnectTargets,
    id: &str,
) -> &'t af_gsn::commands::ConnectTarget {
    targets
        .nodes
        .iter()
        .find(|target| target.node == id)
        .unwrap_or_else(|| panic!("{id} is listed"))
}

fn unjoined(document: &Document) -> Vec<String> {
    let shown = view(document, "en");
    check(document, &shown)
        .into_iter()
        .filter(|finding| finding.rule == Rule::AwayUnjoined)
        .flat_map(|finding| finding.nodes)
        .collect()
}

#[test]
fn w96_a_child_of_the_module_gets_the_line_connect_gives_it() {
    // From the parent, the same change as from the child (W49): `sn`, a
    // Solution under `a`, becomes evidence of `g2` too, and `c`, context
    // of `g`, context of `g2` too.
    let original = one_module();
    let shown = view(&original, "en");
    let children = connect_children(&original, &shown, "g2").expect("g2 takes children");
    for (id, support, context) in [
        ("sn", true, false),
        ("c", false, true),
        ("top", true, false),
    ] {
        let child = target(&children, id);
        assert_eq!(child.refusal, None, "{id}");
        assert_eq!((child.support, child.context), (support, context), "{id}");
        assert!(child.reuses.is_none() && !child.cites, "{id}");
    }
    // `g2` itself, and what it is under: nothing; `g` is above nothing of
    // `g2`'s, so it may go under it.
    assert_eq!(target(&children, "g2").refusal, Some(Refusal::UnderItself));
    for (id, kind) in [("sn", EdgeKind::SupportedBy), ("c", EdgeKind::InContextOf)] {
        let mut from_parent = original.clone();
        let made = connect_child(&mut from_parent, &shown, "g2", id, None)
            .unwrap_or_else(|error| panic!("{id}: {error}"));
        assert_eq!(made.element, id);
        assert_eq!(made.as_context, None, "{id}: its kind said its line");
        let mut from_child = original.clone();
        connect_node(&mut from_child, &shown, id, "g2").unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(from_parent, from_child, "{id}: the same change");
        let after = view(&from_parent, "en");
        assert!(has_line(&after, "g2", id, kind), "{id}");
        reads_back(&from_parent);
    }
    // The parent is not its own child.
    let mut document = original.clone();
    assert_eq!(
        refused(connect_child(&mut document, &shown, "g", "g", None)),
        Refusal::UnderItself
    );
    assert_eq!(document, original);
}

#[test]
fn w47_a_node_joined_to_nothing_gets_the_line_its_kind_takes() {
    // #1324: AF-EDIT-049 no longer refuses it. A Goal joined to nothing is
    // supported, an Assumption joined to nothing is context, as a move
    // joins them (W22); one is still not connected under what is under it.
    let original = one_module();
    let shown = view(&original, "en");
    assert!(connect_targets(&original, &shown, "top").is_ok());
    let mut document = original.clone();
    let made = connect_node(&mut document, &shown, "top", "g2").expect("connected");
    assert_eq!(made.as_context, None);
    let after = view(&document, "en");
    assert!(has_line(&after, "g2", "top", EdgeKind::SupportedBy));
    reads_back(&document);
    let mut document = original.clone();
    connect_node(&mut document, &shown, "free", "g2").expect("connected");
    assert!(has_line(
        &view(&document, "en"),
        "g2",
        "free",
        EdgeKind::InContextOf
    ));
    reads_back(&document);
    // `g` is joined to nothing, and `a` is under it.
    let mut document = original.clone();
    assert_eq!(
        refused(connect_node(&mut document, &shown, "g", "a")),
        Refusal::UnderItself
    );
    assert_eq!(document, original);
    // A join asked for is not read where the kind says it.
    let mut document = original.clone();
    let made = connect_node_as(&mut document, &shown, "top", "g2", Some(true)).expect("connected");
    assert_eq!(made.as_context, None);
    assert!(has_line(
        &view(&document, "en"),
        "g2",
        "top",
        EdgeKind::SupportedBy
    ));
}

#[test]
fn w96_an_element_of_another_module_is_cited_by_a_new_away_element() {
    // Whole case: G1 in Vehicle; SG1 a goal of Steering (no interface),
    // SSn1 its evidence; BC1 a context Braking's interface does not
    // publish; BG1 a goal Braking publishes. The away goal citing SG1
    // under G1 removed first, so nothing cites SG1 there.
    let mut original = sample("modular-public.sacm.xmi");
    let first = view(&original, "en");
    remove(&mut original, &first, "away_steering").expect("setup: removed");
    let shown = view(&original, "en");
    let children = connect_children(&original, &shown, "G1").expect("G1 takes children");
    let sg1 = target(&children, "SG1");
    assert_eq!(sg1.refusal, None);
    assert!(sg1.cites && sg1.reuses.is_none());
    assert!(
        sg1.support && sg1.context,
        "an away goal takes either: asked"
    );
    let ssn1 = target(&children, "SSn1");
    assert!(ssn1.cites && ssn1.support && !ssn1.context);
    assert_eq!(
        target(&children, "BC1").refusal,
        Some(Refusal::AwayNotPublished)
    );
    // Nor a goal it does not publish.
    assert_eq!(
        target(&children, "BG2").refusal,
        Some(Refusal::AwayNotPublished)
    );

    // An away goal's line is asked: none given, nothing changes.
    let mut document = original.clone();
    assert_eq!(
        refused(connect_child(&mut document, &shown, "G1", "SG1", None)),
        Refusal::JoinUnsaid
    );
    assert_eq!(document, original);

    // As context: a Claim of Vehicle citing SG1, declared asCited.
    let mut document = original.clone();
    let made = connect_child(&mut document, &shown, "G1", "SG1", Some(true)).expect("connected");
    assert_eq!(made.as_context, Some(true));
    let away = document.get(&made.element).expect("made");
    assert!(away.is_citation());
    assert_eq!(
        away.references(ReferenceEnd::CitedElement)
            .iter()
            .map(|id| id.as_str())
            .collect::<Vec<_>>(),
        ["SG1"]
    );
    assert_eq!(
        away.assertion_declaration(),
        Some(AssertionDeclaration::AsCited)
    );
    assert_eq!(
        away.parent()
            .map(|package| package.id().as_str().to_owned()),
        Some("pkg_vehicle".to_owned())
    );
    let after = view(&document, "en");
    assert!(has_line(&after, "G1", &made.element, EdgeKind::InContextOf));
    reads_back(&document);
    assert!(unjoined(&document).is_empty());

    // Evidence of another module: an away solution, with no question.
    let mut document = original.clone();
    let made = connect_child(&mut document, &shown, "G1", "SSn1", None).expect("connected");
    assert_eq!(made.as_context, None);
    assert!(has_line(
        &view(&document, "en"),
        "G1",
        &made.element,
        EdgeKind::SupportedBy
    ));
    reads_back(&document);

    // What its module does not publish is refused, as Add Away refuses it.
    let mut document = original.clone();
    assert_eq!(
        refused(connect_child(&mut document, &shown, "G1", "BC1", None)),
        Refusal::AwayNotPublished
    );
    assert_eq!(document, original);
}

#[test]
fn w96_an_away_element_joined_to_nothing_is_reused_and_warned_of() {
    // The last line to away_steering removed: it stays, and AF-GSN-036
    // says it is joined to nothing.
    let original = sample("modular-public.sacm.xmi");
    assert!(unjoined(&original).is_empty(), "setup: none at first");
    let mut document = original.clone();
    let shown = view(&document, "en");
    remove_line(
        &mut document,
        &shown,
        Line {
            relationship: "inf_vehicle",
            from: "G1",
            to: "away_steering",
        },
    )
    .expect("the line removed");
    assert!(
        document.get("away_steering").is_some(),
        "the away element stays"
    );
    assert_eq!(unjoined(&document), ["away_steering"]);
    let removed = document.clone();
    let shown = view(&removed, "en");

    // Its repair removes it, as a node is removed.
    let finding = check(&removed, &shown)
        .into_iter()
        .find(|finding| finding.rule == Rule::AwayUnjoined)
        .expect("reported");
    let offered = repairs(&removed, &shown, &finding);
    assert_eq!(
        offered,
        [Repair::RemoveAway {
            element: "away_steering".to_owned(),
            refusal: None
        }]
    );
    let mut repaired = removed.clone();
    remove(&mut repaired, &shown, "away_steering").expect("removed");
    assert!(unjoined(&repaired).is_empty());

    // Connecting SG1 under G1 again reuses it: no second away element.
    let children = connect_children(&removed, &shown, "G1").expect("G1 takes children");
    let sg1 = target(&children, "SG1");
    assert_eq!(sg1.reuses.as_deref(), Some("away_steering"));
    assert!(!sg1.cites && sg1.support && sg1.context);
    let mut document = removed.clone();
    let made = connect_child(&mut document, &shown, "G1", "SG1", Some(false)).expect("connected");
    assert_eq!(made.element, "away_steering");
    assert_eq!(made.as_context, Some(false));
    assert!(
        made.mutation.created_ids().iter().all(|id| document
            .get(id.as_str())
            .is_some_and(|created| !created.is_citation())),
        "nothing cited anew"
    );
    let after = view(&document, "en");
    assert!(has_line(
        &after,
        "G1",
        "away_steering",
        EdgeKind::SupportedBy
    ));
    assert!(unjoined(&document).is_empty(), "the warning is gone");
    reads_back(&document);

    // From the away element itself, Connect to Parent… asks its line too.
    let mut document = removed.clone();
    assert_eq!(
        refused(connect_node(&mut document, &shown, "away_steering", "G1")),
        Refusal::JoinUnsaid
    );
    assert_eq!(document, removed);
    let places = connect_targets(&removed, &shown, "away_steering").expect("connectable");
    let g1 = target(&places, "G1");
    assert!(g1.refusal.is_none() && g1.support && g1.context);
    let made = connect_node_as(&mut document, &shown, "away_steering", "G1", Some(true))
        .expect("connected");
    assert_eq!(made.as_context, Some(true));
    assert!(has_line(
        &view(&document, "en"),
        "G1",
        "away_steering",
        EdgeKind::InContextOf
    ));
    reads_back(&document);
}

#[test]
fn w96_nothing_is_connected_under_a_leaf_an_away_element_or_a_strategy_s_own_kind() {
    let original = sample("modular-public.sacm.xmi");
    let shown = view(&original, "en");
    assert_eq!(
        connect_children(&original, &shown, "SSn1").err(),
        Some(Refusal::Leaf)
    );
    assert_eq!(
        connect_children(&original, &shown, "away_published").err(),
        Some(Refusal::UnderAway)
    );
    assert_eq!(
        connect_children(&original, &shown, "nothing").err(),
        Some(Refusal::NotANode)
    );
    let mut document = original.clone();
    assert_eq!(
        refused(connect_child(
            &mut document,
            &shown,
            "SSn1",
            "SG1",
            Some(false)
        )),
        Refusal::Leaf
    );
    assert_eq!(document, original);
}

#[test]
fn w96_what_is_offered_from_the_parent_is_what_is_made() {
    // On the modular samples, whole case: every child offered under every
    // Goal and Strategy is connected by each line offered, and reads back;
    // one refused is refused by the command too, with the same code.
    let mut made = 0;
    let mut cited = 0;
    for name in [
        "modular-public.sacm.xmi",
        "modular.sacm.xmi",
        "modular-references.sacm.xmi",
        "modular-contract.sacm.xmi",
        "nested-modules.sacm.xmi",
        "cross-module-checks.sacm.xmi",
    ] {
        let original = sample(name);
        let shown = view(&original, "en");
        for parent in &shown.nodes {
            let Ok(children) = connect_children(&original, &shown, &parent.id) else {
                continue;
            };
            for child in &children.nodes {
                let what = format!("{name}: {} under {}", child.node, parent.id);
                if let Some(refusal) = child.refusal {
                    for join in [Some(false), Some(true)] {
                        let mut document = original.clone();
                        match connect_child(&mut document, &shown, &parent.id, &child.node, join) {
                            Err(AddError::Refused(_)) => {}
                            other => panic!("{what}: offered as {refusal:?}, made {other:?}"),
                        }
                        assert_eq!(document, original, "{what}");
                    }
                    let mut document = original.clone();
                    let join = Some(!child.support && child.context);
                    assert_eq!(
                        refused(connect_child(
                            &mut document,
                            &shown,
                            &parent.id,
                            &child.node,
                            join
                        )),
                        refusal,
                        "{what}"
                    );
                    continue;
                }
                for (allowed, as_context, kind) in [
                    (child.support, false, EdgeKind::SupportedBy),
                    (child.context, true, EdgeKind::InContextOf),
                ] {
                    if !allowed {
                        continue;
                    }
                    let mut document = original.clone();
                    let connected = connect_child(
                        &mut document,
                        &shown,
                        &parent.id,
                        &child.node,
                        Some(as_context),
                    )
                    .unwrap_or_else(|error| panic!("{what}: {error}"));
                    if child.cites {
                        cited += 1;
                        assert_ne!(connected.element, child.node, "{what}");
                    } else if let Some(reused) = &child.reuses {
                        assert_eq!(&connected.element, reused, "{what}");
                    }
                    let after = view(&document, "en");
                    assert!(
                        has_line(&after, &parent.id, &connected.element, kind),
                        "{what}: {kind:?}"
                    );
                    reads_back(&document);
                    made += 1;
                }
            }
        }
    }
    assert!(made > 20 && cited > 5, "made {made}, cited {cited}");
}

/// Two modules with no interface: `ag1` of A is supported by `away_b`,
/// which cites B's `bg1`; `bg2` is under `bg1`; `bg3` is a goal of B joined
/// to nothing. With `unjoined`, B also holds `u`, an away goal citing `ag1`
/// and joined to nothing.
fn two_modules(unjoined: bool) -> Document {
    let a = [
        element("Claim", "ag1", ""),
        element(
            "Claim",
            "away_b",
            r#" isCitation="true" citedElement="bg1" assertionDeclaration="asCited""#,
        ),
        element(
            "AssertedInference",
            "inf_a",
            r#" source="away_b" target="ag1""#,
        ),
    ]
    .concat();
    let mut b = vec![
        element("Claim", "bg1", ""),
        element("Claim", "bg2", ""),
        element("Claim", "bg3", ""),
        element(
            "AssertedInference",
            "inf_b",
            r#" source="bg2" target="bg1""#,
        ),
    ];
    if unjoined {
        b.push(element(
            "Claim",
            "u",
            r#" isCitation="true" citedElement="ag1" assertionDeclaration="asCited""#,
        ));
    }
    let b = b.concat();
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="pa"><name content="A"/>
    {a}
  </argumentPackage>
  <argumentPackage xmi:id="pb"><name content="B"/>
    {b}
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    strict(text.as_bytes()).document().clone()
}

#[test]
fn w96_reusing_an_away_element_refuses_a_circle_as_add_away_does() {
    // `bg2` is under `ag1` through `away_b`. Citing `ag1` under `bg2` would
    // put `ag1` under itself: refused with a new away element (W60) and
    // with the one of B joined to nothing alike, from the parent and from
    // the away element.
    let fresh = two_modules(false);
    let shown = view(&fresh, "en");
    let children = connect_children(&fresh, &shown, "bg2").expect("bg2 takes children");
    let ag1 = target(&children, "ag1");
    assert_eq!(ag1.refusal, Some(Refusal::UnderItself), "a new away goal");
    assert!(ag1.reuses.is_none());

    let original = two_modules(true);
    assert_eq!(unjoined(&original), ["u"], "setup");
    let shown = view(&original, "en");
    for parent in ["bg1", "bg2"] {
        let children = connect_children(&original, &shown, parent).expect("takes children");
        let ag1 = target(&children, "ag1");
        assert_eq!(ag1.reuses.as_deref(), Some("u"), "{parent}");
        assert_eq!(ag1.refusal, Some(Refusal::UnderItself), "{parent}");
        let mut document = original.clone();
        assert_eq!(
            refused(connect_child(
                &mut document,
                &shown,
                parent,
                "ag1",
                Some(false)
            )),
            Refusal::UnderItself,
            "{parent}"
        );
        assert_eq!(document, original, "{parent}");
    }
    // From `u` itself: under `bg1` or `bg2` is refused; under `bg3`,
    // which `ag1` is not above, it is not.
    let places = connect_targets(&original, &shown, "u").expect("u is joined to nothing");
    for parent in ["bg1", "bg2"] {
        assert_eq!(
            target(&places, parent).refusal,
            Some(Refusal::UnderItself),
            "{parent}"
        );
        let mut document = original.clone();
        assert_eq!(
            refused(connect_node_as(
                &mut document,
                &shown,
                "u",
                parent,
                Some(false)
            )),
            Refusal::UnderItself,
            "{parent}"
        );
        assert_eq!(document, original, "{parent}");
    }
    assert_eq!(target(&places, "bg3").refusal, None);
    let children = connect_children(&original, &shown, "bg3").expect("bg3 takes children");
    assert_eq!(target(&children, "ag1").refusal, None);
    let mut document = original.clone();
    let made = connect_child(&mut document, &shown, "bg3", "ag1", Some(false)).expect("connected");
    assert_eq!(made.element, "u", "reused");
    assert!(has_line(
        &view(&document, "en"),
        "bg3",
        "u",
        EdgeKind::SupportedBy
    ));
    reads_back(&document);
}

/// Module A: `ag1` supported by `away_b`, which cites B's `bg1`; `ag2`, a
/// goal joined to nothing; `t` and `k`, away goals citing `bg1`. With
/// `challenges`, the counter goal `cg` challenges `t`, and `k` is itself a
/// counter goal challenging `ag1` (W32); without, both are joined to
/// nothing.
fn challenged_away(challenges: bool) -> Document {
    let cites_bg1 = r#" isCitation="true" citedElement="bg1" assertionDeclaration="asCited""#;
    let mut a = vec![
        element("Claim", "ag1", ""),
        element("Claim", "ag2", ""),
        element("Claim", "away_b", cites_bg1),
        element("Claim", "t", cites_bg1),
        element("Claim", "k", cites_bg1),
        element(
            "AssertedInference",
            "inf_a",
            r#" source="away_b" target="ag1""#,
        ),
    ];
    if challenges {
        a.extend([
            element("Claim", "cg", ""),
            element(
                "AssertedInference",
                "ch_t",
                r#" source="cg" target="t" isCounter="true""#,
            ),
            element(
                "AssertedInference",
                "ch_k",
                r#" source="k" target="ag1" isCounter="true""#,
            ),
        ]);
    }
    let a = a.concat();
    let b = element("Claim", "bg1", "");
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="pa"><name content="A"/>
    {a}
  </argumentPackage>
  <argumentPackage xmi:id="pb"><name content="B"/>
    {b}
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    strict(text.as_bytes()).document().clone()
}

#[test]
fn w96_a_challenge_joins_an_away_element() {
    // Setup: with no challenge, `t` and `k` are joined to nothing, warned
    // of, and one of them is reused for `bg1`.
    let open = challenged_away(false);
    let mut warned = unjoined(&open);
    warned.sort();
    assert_eq!(warned, ["k", "t"], "setup");
    let shown = view(&open, "en");
    let children = connect_children(&open, &shown, "ag2").expect("ag2 takes children");
    assert!(target(&children, "bg1").reuses.is_some(), "setup");

    // Challenged, or a counter goal itself: joined, so neither warned of
    // nor reused; `bg1` under `ag2` is cited by a new away goal.
    let original = challenged_away(true);
    assert!(unjoined(&original).is_empty(), "{:?}", unjoined(&original));
    let shown = view(&original, "en");
    let children = connect_children(&original, &shown, "ag2").expect("ag2 takes children");
    let bg1 = target(&children, "bg1");
    assert_eq!(bg1.refusal, None);
    assert!(bg1.cites && bg1.reuses.is_none(), "{:?}", bg1.reuses);
    let mut document = original.clone();
    let made = connect_child(&mut document, &shown, "ag2", "bg1", Some(false)).expect("connected");
    assert!(!["t", "k", "away_b"].contains(&made.element.as_str()));
    let after = view(&document, "en");
    assert!(has_line(
        &after,
        "ag2",
        &made.element,
        EdgeKind::SupportedBy
    ));
    assert!(
        has_line(&after, "cg", "t", EdgeKind::Challenge),
        "the challenge stays"
    );
    assert!(unjoined(&document).is_empty());
    reads_back(&document);
}

/// Module A: `ag1`, a Goal; `s1`, a Strategy that is the reasoning of no
/// inference; `dg`, a defeated Goal with nothing under it; `mr`, a module
/// reference to B joined to nothing. Module B: `bg1`, a Goal.
fn one_line_places() -> Document {
    let a = [
        element("Claim", "ag1", ""),
        element("ArgumentReasoning", "s1", ""),
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="dg" assertionDeclaration="defeated"><name content="dg"/><taggedValue xmi:id="tv_dg"><key><value content="assuranceForge.gsn.declaration"/></key><content><value content="needsSupport"/></content></taggedValue></argumentElement>"#.to_owned(),
        element(
            "ArtifactReference",
            "mr",
            r#" referencedArtifactElement="pb""#,
        ),
    ]
    .concat();
    let b = element("Claim", "bg1", "");
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="pa"><name content="A"/>
    {a}
  </argumentPackage>
  <argumentPackage xmi:id="pb"><name content="B"/>
    {b}
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    strict(text.as_bytes()).document().clone()
}

#[test]
fn w47_w96_either_line_where_one_may_go_takes_that_one() {
    // Where only context may go, an away goal or a module reference joined
    // to nothing is joined as context unasked; asked only where both may.
    let original = one_line_places();
    let shown = view(&original, "en");

    // A module reference under a Strategy with no single inference: context.
    let places = connect_targets(&original, &shown, "mr").expect("mr is connectable");
    let s1 = target(&places, "s1");
    assert_eq!((s1.refusal, s1.support, s1.context), (None, false, true));
    let mut document = original.clone();
    let made = connect_node(&mut document, &shown, "mr", "s1").expect("connected unasked");
    assert_eq!(made.as_context, Some(true));
    assert!(has_line(
        &view(&document, "en"),
        "s1",
        "mr",
        EdgeKind::InContextOf
    ));
    reads_back(&document);
    // Under a Goal it takes either: asked.
    let ag1 = target(&places, "ag1");
    assert!(ag1.support && ag1.context);
    let mut document = original.clone();
    assert_eq!(
        refused(connect_node(&mut document, &shown, "mr", "ag1")),
        Refusal::JoinUnsaid
    );
    assert_eq!(document, original);

    // Another module's Goal under the Strategy, and under the defeated
    // Goal, which nothing may develop (DF8): cited by an away goal as
    // context, unasked.
    for parent in ["s1", "dg"] {
        let children = connect_children(&original, &shown, parent).expect("takes children");
        let bg1 = target(&children, "bg1");
        assert_eq!(
            (bg1.refusal, bg1.support, bg1.context),
            (None, false, true),
            "{parent}"
        );
        let mut document = original.clone();
        let made = connect_child(&mut document, &shown, parent, "bg1", None)
            .unwrap_or_else(|error| panic!("{parent}: {error}"));
        assert_eq!(made.as_context, Some(true), "{parent}");
        assert!(
            has_line(
                &view(&document, "en"),
                parent,
                &made.element,
                EdgeKind::InContextOf
            ),
            "{parent}"
        );
        reads_back(&document);
    }
    // Under the Goal, either: asked.
    let mut document = original.clone();
    assert_eq!(
        refused(connect_child(&mut document, &shown, "ag1", "bg1", None)),
        Refusal::JoinUnsaid
    );
    assert_eq!(document, original);
}

#[test]
fn w96_an_away_goal_an_acp_names_is_joined_and_not_reused() {
    // `away_steering` is no premise of G1 here, but the confidence Claim of
    // an ACP on G1's context line: the ACP joins it, so AF-GSN-036 does not
    // offer to remove it, and Connect Child… does not reuse it.
    let path = format!(
        "{}/../../testdata/sacm/modular-public.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {error}"));
    let premise = r#"source="away_published away_unpublished away_steering" target="G1""#;
    let context = r#"xmi:id="ctx_vehicle" source="away_through" target="G1""#;
    assert!(text.contains(premise) && text.contains(context), "setup");
    let text = text
        .replace(
            premise,
            r#"source="away_published away_unpublished" target="G1""#,
        )
        .replace(
            context,
            r#"xmi:id="ctx_vehicle" source="away_through" target="G1" metaClaim="away_steering""#,
        );
    let document = strict(text.as_bytes()).document().clone();
    let shown = view(&document, "en");
    assert!(
        shown.acps.iter().any(|acp| acp.claim == "away_steering"),
        "setup: the ACP names it"
    );
    assert!(unjoined(&document).is_empty());
    let children = connect_children(&document, &shown, "G1").expect("G1 takes children");
    assert_eq!(target(&children, "SG1").reuses, None);
}

#[test]
fn w96_an_element_an_away_element_under_the_parent_cites_is_already_there() {
    // `away_steering`, under G1, cites SG1: a second is refused, as a node
    // of G1's module under it already is (AF-EDIT-019).
    let original = sample("modular-public.sacm.xmi");
    let shown = view(&original, "en");
    assert!(
        has_line(&shown, "G1", "away_steering", EdgeKind::SupportedBy),
        "setup"
    );
    let children = connect_children(&original, &shown, "G1").expect("G1 takes children");
    assert_eq!(
        target(&children, "SG1").refusal,
        Some(Refusal::AlreadyThere)
    );
    let mut document = original.clone();
    assert_eq!(
        refused(connect_child(
            &mut document,
            &shown,
            "G1",
            "SG1",
            Some(true)
        )),
        Refusal::AlreadyThere
    );
    assert_eq!(document, original);
}

#[test]
fn w96_an_unjoined_away_element_is_not_reused_where_one_under_the_parent_cites_it() {
    // A second away goal citing SG1, joined to nothing, beside away_steering
    // under G1: SG1 is there already, so it is not reused under G1 either.
    let path = format!(
        "{}/../../testdata/sacm/modular-public.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {error}"));
    let first = r#"<argumentElement xmi:type="sacm:Claim" xmi:id="away_steering" isCitation="true" citedElement="SG1" assertionDeclaration="asCited">"#;
    assert!(text.contains(first), "setup");
    let text = text.replacen(
        first,
        &format!(
            "{}\n{first}",
            r#"<argumentElement xmi:type="sacm:Claim" xmi:id="away_again" isCitation="true" citedElement="SG1" assertionDeclaration="asCited"><name content="" /></argumentElement>"#
        ),
        1,
    );
    let original = strict(text.as_bytes()).document().clone();
    let shown = view(&original, "en");
    assert_eq!(unjoined(&original), ["away_again"], "setup");
    let children = connect_children(&original, &shown, "G1").expect("G1 takes children");
    let sg1 = target(&children, "SG1");
    assert_eq!(sg1.refusal, Some(Refusal::AlreadyThere));
    assert_eq!(sg1.reuses, None);
    let mut document = original.clone();
    assert_eq!(
        refused(connect_child(
            &mut document,
            &shown,
            "G1",
            "SG1",
            Some(false)
        )),
        Refusal::AlreadyThere
    );
    assert_eq!(document, original);
}

#[test]
fn w96_reusing_an_away_element_refuses_what_its_module_does_not_publish() {
    // An away element of Vehicle citing BC1, joined to nothing: BC1 is not
    // published by Braking's interface, so it is refused as Add Away
    // refuses it (MX6), reused or not.
    let path = format!(
        "{}/../../testdata/sacm/modular-public.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {error}"));
    let first = r#"<argumentElement xmi:type="sacm:Claim" xmi:id="away_steering" isCitation="true" citedElement="SG1" assertionDeclaration="asCited">"#;
    assert!(text.contains(first), "setup");
    let text = text.replacen(
        first,
        &format!(
            "{}\n{first}",
            r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="away_bc1" isCitation="true" citedElement="BC1"><name content="" /></argumentElement>"#
        ),
        1,
    );
    let original = strict(text.as_bytes()).document().clone();
    let shown = view(&original, "en");
    assert_eq!(unjoined(&original), ["away_bc1"], "setup");
    let children = connect_children(&original, &shown, "G1").expect("G1 takes children");
    let bc1 = target(&children, "BC1");
    assert_eq!(bc1.refusal, Some(Refusal::AwayNotPublished));
    assert_eq!(bc1.reuses.as_deref(), Some("away_bc1"));
    let mut document = original.clone();
    assert_eq!(
        refused(connect_child(&mut document, &shown, "G1", "BC1", None)),
        Refusal::AwayNotPublished
    );
    assert_eq!(document, original);
}

#[test]
fn w96_an_away_element_citing_what_one_under_the_parent_cites_is_refused_there() {
    // away_again, of Vehicle and joined to nothing, cites SG1 as
    // away_steering under G1 does: connected under G1 itself, from the
    // parent or from it, it is refused as there already (AF-EDIT-019).
    let path = format!(
        "{}/../../testdata/sacm/modular-public.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {error}"));
    let first = r#"<argumentElement xmi:type="sacm:Claim" xmi:id="away_steering" isCitation="true" citedElement="SG1" assertionDeclaration="asCited">"#;
    assert!(text.contains(first), "setup");
    let text = text.replacen(
        first,
        &format!(
            "{}\n{first}",
            r#"<argumentElement xmi:type="sacm:Claim" xmi:id="away_again" isCitation="true" citedElement="SG1" assertionDeclaration="asCited"><name content="" /></argumentElement>"#
        ),
        1,
    );
    let original = strict(text.as_bytes()).document().clone();
    let shown = view(&original, "en");
    let children = connect_children(&original, &shown, "G1").expect("G1 takes children");
    assert_eq!(
        target(&children, "away_again").refusal,
        Some(Refusal::AlreadyThere)
    );
    let parents = connect_targets(&original, &shown, "away_again").expect("it connects");
    assert_eq!(target(&parents, "G1").refusal, Some(Refusal::AlreadyThere));
    let mut document = original.clone();
    assert_eq!(
        refused(connect_child(
            &mut document,
            &shown,
            "G1",
            "away_again",
            Some(false)
        )),
        Refusal::AlreadyThere
    );
    assert_eq!(
        refused(connect_node_as(
            &mut document,
            &shown,
            "away_again",
            "G1",
            Some(false)
        )),
        Refusal::AlreadyThere
    );
    assert_eq!(document, original);
}

/// Two modules. In `a`: `g`, supported by `branch`, supported by `away`, an
/// away goal citing `h` of `b`; and `free`, an away goal citing `h`, joined
/// to nothing. In `b`: `h`, supported by `under`; `other`, a goal of its
/// own; and `back`, joined to `other`, an away goal citing `g`.
fn through_modules() -> Document {
    let away = |id: &str, cites: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:Claim" xmi:id="{id}" isCitation="true" citedElement="{cites}" assertionDeclaration="asCited"><name content=""/></argumentElement>"#
        )
    };
    let a = [
        element("Claim", "g", ""),
        element("Claim", "branch", ""),
        away("away", "h"),
        away("free", "h"),
        element("AssertedInference", "a1", r#" source="branch" target="g""#),
        element(
            "AssertedInference",
            "a2",
            r#" source="away" target="branch""#,
        ),
    ]
    .concat();
    let b = [
        element("Claim", "h", ""),
        element("Claim", "under", ""),
        element("Claim", "other", ""),
        away("back", "g"),
        element("AssertedInference", "b1", r#" source="under" target="h""#),
        element(
            "AssertedInference",
            "b2",
            r#" source="back" target="other""#,
        ),
    ]
    .concat();
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="a"><name content="A"/>{a}</argumentPackage>
  <argumentPackage xmi:id="b"><name content="B"/>{b}</argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    strict(text.as_bytes()).document().clone()
}

/// Whether AF-GSN-025, a circle of support through another module, is
/// reported.
fn circles(document: &Document) -> bool {
    check(document, &view(document, "en"))
        .iter()
        .any(|finding| finding.rule == Rule::CycleAcrossModules)
}

#[test]
fn issue_1757_a_circle_through_another_module_is_refused_by_move_and_connect() {
    // `other` rests on `g`, by `back`; `g` rests on `h`, by `away`, which is
    // two below it. `other` put under `h`, or under `under`, would rest on
    // itself: `h`, `other`, `g`, `branch`, `h`.
    let original = through_modules();
    assert!(!circles(&original), "setup");
    let shown = view(&original, "en");
    for to in ["h", "under"] {
        let moves = move_targets(&original, &shown, "other").expect("movable");
        let place = moves.nodes.iter().find(|place| place.node == to);
        assert_eq!(
            place.and_then(|place| place.refusal),
            Some(Refusal::UnderItself),
            "{to}"
        );
        let mut document = original.clone();
        assert_eq!(
            refused(move_node(&mut document, &shown, "other", Target::Node(to))),
            Refusal::UnderItself,
            "{to}"
        );
        let connects = connect_targets(&original, &shown, "other").expect("connectable");
        assert_eq!(
            target(&connects, to).refusal,
            Some(Refusal::UnderItself),
            "{to}"
        );
        assert_eq!(
            refused(connect_node(&mut document, &shown, "other", to)),
            Refusal::UnderItself,
            "{to}"
        );
        // From the parent's side, the same.
        let children = connect_children(&original, &shown, to).expect("takes children");
        assert_eq!(
            target(&children, "other").refusal,
            Some(Refusal::UnderItself),
            "{to}"
        );
        assert_eq!(
            refused(connect_child(&mut document, &shown, to, "other", None)),
            Refusal::UnderItself,
            "{to}"
        );
        assert_eq!(document, original, "{to}");
    }
    // `back` itself, moved from `other` to `h`, would close it too.
    let mut document = original.clone();
    assert_eq!(
        refused(move_node(
            &mut document,
            &shown,
            "back",
            Target::Node("under")
        )),
        Refusal::UnderItself
    );
    // The other way round is no circle: `h`, on which `g` rests, under
    // `other`, which rests on `g`.
    move_node(&mut document, &shown, "h", Target::Node("other")).expect("moved");
    assert!(!circles(&document));
    reads_back(&document);
}

#[test]
fn issue_1757_a_move_does_not_choose_the_line_of_an_away_goal_joined_to_nothing() {
    let original = through_modules();
    let shown = view(&original, "en");
    assert_eq!(
        move_targets(&original, &shown, "free").err(),
        Some(Refusal::JoinUnsaid)
    );
    let mut document = original.clone();
    assert_eq!(
        refused(move_node(&mut document, &shown, "free", Target::Node("g"))),
        Refusal::JoinUnsaid
    );
    assert_eq!(document, original);
    // Joined, its line says which, and a move keeps it.
    connect_node_as(&mut document, &shown, "free", "g", Some(true)).expect("connected");
    let shown = view(&document, "en");
    move_node(&mut document, &shown, "free", Target::Node("branch")).expect("moved");
    assert!(has_line(
        &view(&document, "en"),
        "branch",
        "free",
        EdgeKind::InContextOf
    ));
}
