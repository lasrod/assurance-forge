//! Move to Module… (W105 of `docs/standards/sacm-gsn-mapping.md`, #1359):
//! a node, with what is drawn under it only through it, moved into another
//! module, every id and every line kept. The line to the parent then joins
//! two modules and is held by the moved node's module (MX12 a, amended).
//! Each write reads back strictly with no diagnostic; each refusal leaves
//! the document as it was.

use std::collections::HashSet;

use af_gsn::ElementKind;
use af_gsn::commands::{AddError, Refusal, add_away, module_targets, move_to_module, set_public};
use af_gsn::view::{View, argument_package_of, of_package, view};
use sacm::model::Document;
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

/// Module `p`: `g1` supported, through the Strategy `s1`, by `g2` and
/// `g3`; `g2` has the evidence `sn`, the context `c`, and is supported by
/// `shared`, which also supports `g4`, a Goal of its own at the top; `g3`
/// is challenged by the counter goal `cg`. Module `q` holds `h1`, and
/// `extra`, more of its own in `q_more` (`q`'s body). Module `m` holds the
/// module `mm`, a module of modules.
fn case_with(q_more: &str) -> Document {
    let p = [
        element("Claim", "g1", ""),
        element("ArgumentReasoning", "s1", ""),
        element("Claim", "g2", ""),
        element("Claim", "g3", ""),
        element("Claim", "g4", ""),
        element("Claim", "shared", ""),
        element("ArtifactReference", "sn", ""),
        element("ArtifactReference", "c", ""),
        element("Claim", "cg", ""),
        element(
            "AssertedInference",
            "i1",
            r#" source="g2 g3" target="g1" reasoning="s1""#,
        ),
        element("AssertedEvidence", "e1", r#" source="sn" target="g2""#),
        element("AssertedContext", "x1", r#" source="c" target="g2""#),
        element("AssertedInference", "i2", r#" source="shared" target="g2""#),
        element("AssertedInference", "i3", r#" source="shared" target="g4""#),
        element(
            "AssertedInference",
            "k1",
            r#" source="cg" target="g3" isCounter="true""#,
        ),
    ]
    .concat();
    let q = [element("Claim", "h1", ""), q_more.to_owned()].concat();
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    {p}
  </argumentPackage>
  <argumentPackage xmi:id="q"><name content="Q"/>
    {q}
  </argumentPackage>
  <argumentPackage xmi:id="m"><name content="M"/>
    <argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="mm"><name content="MM"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    strict(text.as_bytes()).document().clone()
}

fn case() -> Document {
    case_with("")
}

fn module(document: &Document, id: &str) -> String {
    argument_package_of(document, id).unwrap_or_else(|| panic!("{id} is in no module"))
}

fn lines(view: &View) -> HashSet<(String, String, String)> {
    view.edges
        .iter()
        .map(|edge| {
            (
                edge.from.clone(),
                edge.to.clone(),
                edge.relationship.clone(),
            )
        })
        .collect()
}

fn refused(result: Result<af_gsn::commands::MovedToModule, AddError>) -> Refusal {
    match result {
        Err(AddError::Refused(refusal)) => refusal,
        Err(AddError::Edit(error)) => panic!("libSACM refused: {error:?}"),
        Ok(_) => panic!("moved"),
    }
}

#[test]
fn what_moves_is_the_node_and_what_is_under_it_only_through_it() {
    // #1359, decision 2: `shared` is also drawn under `g4`, which stays, so
    // it stays; everything else under `s1` goes, the counter goal `cg`
    // with the Goal it challenges.
    let document = case();
    let shown = view(&document, "en");
    let targets = module_targets(&document, &shown, "s1").expect("movable");
    assert_eq!(targets.from, "p");
    assert_eq!(targets.nodes[0], "s1", "the node first");
    let moving: HashSet<&str> = targets.nodes.iter().map(String::as_str).collect();
    assert_eq!(
        moving,
        HashSet::from(["s1", "g2", "g3", "sn", "c", "cg"]),
        "exactly the node and what is reached only through it"
    );
    // A leaf moves alone.
    let leaf = module_targets(&document, &shown, "c").expect("movable");
    assert_eq!(leaf.nodes, ["c"]);
    // A node under one that moves and one that stays stays: moving `g2`
    // leaves `shared`, which `g4` holds too.
    let g2 = module_targets(&document, &shown, "g2").expect("movable");
    let g2: HashSet<&str> = g2.nodes.iter().map(String::as_str).collect();
    assert_eq!(g2, HashSet::from(["g2", "sn", "c"]));
}

#[test]
fn the_dialog_lists_every_module_with_why_one_cannot_take_it() {
    let document = case();
    let shown = view(&document, "en");
    let targets = module_targets(&document, &shown, "s1").expect("movable");
    let listed: Vec<(&str, Option<&str>)> = targets
        .modules
        .iter()
        .map(|module| (module.package.as_str(), module.refusal.map(Refusal::code)))
        .collect();
    assert_eq!(
        listed,
        [
            ("p", Some("AF-EDIT-019")),
            ("q", None),
            ("m", Some("AF-EDIT-086")),
            ("mm", None),
        ]
    );
    assert_eq!(targets.modules[1].identifier, "Q");
}

#[test]
fn a_moved_strategy_takes_its_goals_and_its_line_to_the_parent() {
    // The oasc-ja form: Strategy S6 of one module under G3 of another, its
    // inference, reasoning S6, held by the Strategy's module.
    let mut document = case();
    let shown = view(&document, "en");
    let before = lines(&shown);
    let moved = move_to_module(&mut document, &shown, "s1", "q").expect("moved");
    assert_eq!(moved.nodes[0], "s1");
    for id in ["s1", "g2", "g3", "sn", "c", "cg", "i1", "e1", "x1", "k1"] {
        assert_eq!(module(&document, id), "q", "{id} moved");
    }
    for id in ["g1", "g4", "shared", "i2", "i3"] {
        assert_eq!(module(&document, id), "p", "{id} stayed");
    }
    reads_back(&document);
    // Every line is kept: the argument is the same, only its packages
    // differ.
    let after = view(&document, "en");
    assert_eq!(lines(&after), before, "every line kept");
    // The parent's diagram shows the Strategy only as another module's
    // (A6); the new module's diagram shows it as its own.
    let p = of_package(&document, &after, "p").expect("p's diagram");
    let s1 = p.nodes.iter().find(|node| node.id == "s1").expect("drawn");
    assert_eq!(
        s1.elsewhere
            .as_ref()
            .map(|elsewhere| elsewhere.package.as_str()),
        Some("q")
    );
    let q = of_package(&document, &after, "q").expect("q's diagram");
    let s1 = q.nodes.iter().find(|node| node.id == "s1").expect("drawn");
    assert!(s1.elsewhere.is_none());
    assert!(
        q.nodes
            .iter()
            .any(|node| node.id == "g1" && node.elsewhere.is_some()),
        "the parent is drawn in q's diagram as p's"
    );
}

#[test]
fn a_moved_context_takes_its_line_to_the_parent() {
    // The sanitized-strict form: a Context of one module in the context of
    // a Claim of another, the `AssertedContext` held by the child's module.
    let mut document = case();
    let shown = view(&document, "en");
    move_to_module(&mut document, &shown, "c", "q").expect("moved");
    assert_eq!(module(&document, "c"), "q");
    assert_eq!(module(&document, "x1"), "q");
    assert_eq!(module(&document, "g2"), "p");
    reads_back(&document);
}

#[test]
fn a_line_that_also_draws_a_node_that_stays_stays() {
    // `g3` alone: its line is the Strategy's inference, which also draws
    // `g2`'s and the Strategy's own, so it stays with the Strategy.
    let mut document = case();
    let shown = view(&document, "en");
    let moved = move_to_module(&mut document, &shown, "g3", "q").expect("moved");
    let moving: HashSet<&str> = moved.nodes.iter().map(String::as_str).collect();
    assert_eq!(moving, HashSet::from(["g3", "cg"]));
    assert_eq!(module(&document, "g3"), "q");
    assert_eq!(module(&document, "k1"), "q");
    assert_eq!(module(&document, "i1"), "p");
    reads_back(&document);
}

#[test]
fn a_move_is_one_batch_and_its_mutation_lists_what_moved() {
    let mut document = case();
    let shown = view(&document, "en");
    let moved = move_to_module(&mut document, &shown, "c", "q").expect("moved");
    let changed: HashSet<&str> = moved
        .mutation
        .changed_ids()
        .iter()
        .map(|id| id.as_str())
        .collect();
    assert!(
        changed.contains("c") && changed.contains("x1"),
        "{changed:?}"
    );
    assert!(moved.mutation.created_ids().is_empty());
    assert!(moved.mutation.deleted_ids().is_empty());
}

#[test]
fn a_public_node_is_refused() {
    // #1359, decision 4: its interface would publish another module's
    // element (R26).
    let mut document = case();
    let shown = view(&document, "en");
    set_public(&mut document, &shown, "g2", true).expect("made public");
    let shown = view(&document, "en");
    assert_eq!(
        module_targets(&document, &shown, "g2"),
        Err(Refusal::MovePublic)
    );
    // And one that would move with it.
    assert_eq!(
        module_targets(&document, &shown, "s1"),
        Err(Refusal::MovePublic)
    );
    let before = document.clone();
    assert_eq!(
        refused(move_to_module(&mut document, &shown, "s1", "q")),
        Refusal::MovePublic
    );
    assert_eq!(document, before);
    assert_eq!(Refusal::MovePublic.code(), "AF-EDIT-141");
}

#[test]
fn a_node_an_away_element_of_the_module_cites_is_refused_there() {
    // #1359, decision 4: the away element would cite its own module (R22).
    let mut document = case();
    let shown = view(&document, "en");
    add_away(&mut document, &shown, "h1", ElementKind::Goal, "g3", false).expect("away");
    let shown = view(&document, "en");
    let targets = module_targets(&document, &shown, "s1").expect("movable");
    let q = targets
        .modules
        .iter()
        .find(|module| module.package == "q")
        .expect("listed");
    assert_eq!(q.refusal, Some(Refusal::AwayOwnModule));
    // The reason names it: the away element repeats `g3`'s identifier.
    assert_eq!(q.away.as_deref(), Some("g3"));
    let mm = targets
        .modules
        .iter()
        .find(|module| module.package == "mm")
        .expect("listed");
    assert_eq!(mm.refusal, None, "another module takes it");
    assert_eq!(mm.away, None);
    let before = document.clone();
    assert_eq!(
        refused(move_to_module(&mut document, &shown, "s1", "q")),
        Refusal::AwayOwnModule
    );
    assert_eq!(document, before);
    assert_eq!(Refusal::AwayOwnModule.code(), "AF-EDIT-142");
}

#[test]
fn an_away_element_that_would_cite_its_own_module_is_refused() {
    // The converse: an away element under `g4` citing `h1` of `q` would
    // move into `q` with `g4`.
    let mut document = case();
    let shown = view(&document, "en");
    add_away(&mut document, &shown, "g4", ElementKind::Goal, "h1", false).expect("away");
    let shown = view(&document, "en");
    let before = document.clone();
    assert_eq!(
        refused(move_to_module(&mut document, &shown, "g4", "q")),
        Refusal::AwayOwnModule
    );
    assert_eq!(document, before);
    move_to_module(&mut document, &shown, "g4", "mm").expect("moved elsewhere");
    reads_back(&document);
}

#[test]
fn an_identifier_the_module_has_is_refused() {
    // GSN v3 §1:4.2.2: each module has its own namespace for identifiers.
    // `q_sn` of `q` is identified as `sn` (T1), the identifier of the
    // Solution that moves with `g2`.
    let mut document = case_with(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="q_sn"><name content="q_sn"/><taggedValue xmi:id="tv_q_sn"><key><value content="assuranceForge.gsn.identifier"/></key><content><value content="sn"/></content></taggedValue></argumentElement>"#,
    );
    let shown = view(&document, "en");
    let before = document.clone();
    assert_eq!(
        refused(move_to_module(&mut document, &shown, "g2", "q")),
        Refusal::ModuleIdentifierTaken
    );
    assert_eq!(document, before);
    // Moved into a module that does not have it, it goes.
    move_to_module(&mut document, &shown, "g2", "mm").expect("moved");
    assert_eq!(Refusal::ModuleIdentifierTaken.code(), "AF-EDIT-140");
}

#[test]
fn a_module_of_modules_its_own_module_and_no_module_are_refused() {
    let mut document = case();
    let shown = view(&document, "en");
    let before = document.clone();
    for (module, refusal) in [
        ("m", Refusal::HoldsModules),
        ("p", Refusal::AlreadyThere),
        ("g1", Refusal::NotAModule),
        ("nothing", Refusal::NotAModule),
    ] {
        assert_eq!(
            refused(move_to_module(&mut document, &shown, "s1", module)),
            refusal,
            "{module}"
        );
        assert_eq!(document, before);
    }
    assert_eq!(
        refused(move_to_module(&mut document, &shown, "i1", "q")),
        Refusal::NotANode
    );
}

#[test]
fn a_contract_module_neither_takes_nor_gives_a_node() {
    let mut document = sample("contract.sacm.xmi");
    let shown = view(&document, "en");
    let movable = shown
        .nodes
        .iter()
        .find(|node| {
            node.module.as_deref() == Some("pkg_vehicle")
                && module_targets(&document, &shown, &node.id).is_ok()
        })
        .expect("a node of the vehicle module that moves")
        .id
        .clone();
    let targets = module_targets(&document, &shown, &movable).expect("movable");
    let contract = targets
        .modules
        .iter()
        .find(|module| module.package == "contract_braking")
        .expect("listed");
    assert_eq!(contract.refusal, Some(Refusal::ContractOwnElement));
    let before = document.clone();
    assert_eq!(
        refused(move_to_module(
            &mut document,
            &shown,
            &movable,
            "contract_braking"
        )),
        Refusal::ContractOwnElement
    );
    assert_eq!(document, before);
    let inside = shown
        .nodes
        .iter()
        .find(|node| node.contract.is_some())
        .expect("a node of the contract module");
    assert_eq!(
        module_targets(&document, &shown, &inside.id),
        Err(Refusal::InContractModule)
    );
}

#[test]
fn a_module_of_a_patterns_copy_is_listed_and_refused() {
    let text = bytes(&case()).replace(
        "</sacm:AssuranceCasePackage>",
        r#"<assuranceCasePackage xmi:id="pattern" isAbstract="true"><name content="Pattern"/><argumentPackage xmi:id="pm"><name content="PM"/></argumentPackage></assuranceCasePackage></sacm:AssuranceCasePackage>"#,
    );
    let mut document = strict(text.as_bytes()).document().clone();
    let shown = view(&document, "en");
    let targets = module_targets(&document, &shown, "s1").expect("movable");
    let pm = targets
        .modules
        .iter()
        .find(|module| module.package == "pm")
        .expect("listed");
    assert_eq!(pm.refusal, Some(Refusal::InPatternPackage));
    assert_eq!(
        refused(move_to_module(&mut document, &shown, "s1", "pm")),
        Refusal::InPatternPackage
    );
}

/// Module `q` with a choice: `hg` supported through the choice `ch` by
/// `ha` and `hb` (PT10 b); and `gone`, a Claim drawn neutral.
fn case_with_a_choice() -> Document {
    let role = r#"<taggedValue xmi:id="role"><key><value content="assuranceForge.gsn.role"/></key><content><value content="Choice"/></content></taggedValue>"#;
    let q_more = [
        element("Claim", "hg", ""),
        element("Claim", "ha", ""),
        element("Claim", "hb", ""),
        format!(
            r#"<argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="ch"><name content="ch"/>{role}</argumentElement>"#
        ),
        element(
            "AssertedInference",
            "hi",
            r#" source="ha hb" target="hg" reasoning="ch""#,
        ),
        element("Claim", "gone", r#" assertionDeclaration="defeated""#),
    ]
    .concat();
    case_with(&q_more)
}

#[test]
fn a_choice_is_refused_as_move_refuses_it() {
    // W83: a choice stays with the Goal its alternatives support; Move
    // refuses it, and so does Move to Module… (#1359).
    let mut document = case_with_a_choice();
    let shown = view(&document, "en");
    let choice = shown
        .nodes
        .iter()
        .find(|node| node.id == "ch")
        .expect("ch drawn");
    assert_eq!(choice.kind, af_gsn::view::NodeKind::Choice);
    assert_eq!(
        module_targets(&document, &shown, "ch").err(),
        Some(Refusal::AtChoice)
    );
    let before = bytes(&document);
    assert_eq!(
        refused(move_to_module(&mut document, &shown, "ch", "p")),
        Refusal::AtChoice
    );
    assert_eq!(bytes(&document), before);
}

#[test]
fn a_node_drawn_neutral_is_refused_as_move_refuses_it() {
    // W21: a node whose kind the reading rules could not name is not
    // moved, by Move or by Move to Module… (#1359).
    let mut document = case_with_a_choice();
    let shown = view(&document, "en");
    let gone = shown
        .nodes
        .iter()
        .find(|node| node.id == "gone")
        .expect("gone drawn");
    assert_eq!(gone.kind, af_gsn::view::NodeKind::Neutral);
    assert_eq!(
        module_targets(&document, &shown, "gone").err(),
        Some(Refusal::KindUnknown)
    );
    let before = bytes(&document);
    assert_eq!(
        refused(move_to_module(&mut document, &shown, "gone", "p")),
        Refusal::KindUnknown
    );
    assert_eq!(bytes(&document), before);
}

/// Modules `p`, `q` and `r`, each with the body given, `p` holding at
/// least `g1` supported by `g2` (the inference `i`).
fn modules_with(p: &str, q: &str, r: &str) -> Document {
    let p = [
        element("Claim", "g1", ""),
        element("Claim", "g2", ""),
        element("AssertedInference", "i", r#" source="g2" target="g1""#),
        p.to_owned(),
    ]
    .concat();
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>{p}</argumentPackage>
  <argumentPackage xmi:id="q"><name content="Q"/>{q}</argumentPackage>
  <argumentPackage xmi:id="r"><name content="R"/>{r}</argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    strict(text.as_bytes()).document().clone()
}

/// A module reference `id` naming the package `names`.
fn reference(id: &str, names: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="{id}" referencedArtifactElement="{names}"><name content=""/></argumentElement>"#
    )
}

#[test]
fn an_acps_local_confidence_goal_goes_with_its_line() {
    // A9: `acpg`, a goal of `p` made as the confidence argument of an ACP
    // on the line `j` from `g3` to `g2`, with `acps` under it. `g2` moves,
    // and so does `j`: the goal, and what is under it, go too, or the ACP
    // would read as naming another module's argument.
    let acp_tag = r#"<taggedValue xmi:id="acpt"><key><value content="assuranceForge.gsn.acp"/></key><content><value content="goal"/></content></taggedValue>"#;
    let p = [
        element("Claim", "g3", ""),
        element(
            "AssertedInference",
            "j",
            r#" source="g3" target="g2" metaClaim="acpg""#,
        ),
        format!(
            r#"<argumentElement xmi:type="sacm:Claim" xmi:id="acpg"><name content="acpg"/>{acp_tag}</argumentElement>"#
        ),
        element("Claim", "acps", ""),
        element("AssertedInference", "ia", r#" source="acps" target="acpg""#),
    ]
    .concat();
    let mut document = modules_with(&p, &element("Claim", "h1", ""), "");
    let shown = view(&document, "en");
    let targets = module_targets(&document, &shown, "g2").expect("movable");
    let moving: HashSet<&str> = targets.nodes.iter().map(String::as_str).collect();
    assert_eq!(moving, HashSet::from(["g2", "g3", "acpg", "acps"]));
    move_to_module(&mut document, &shown, "g2", "q").expect("moved");
    for id in ["g2", "g3", "j", "acpg", "acps", "ia"] {
        assert_eq!(module(&document, id), "q", "{id}");
    }
    reads_back(&document);
}

#[test]
fn an_acps_confidence_goal_another_line_names_stays() {
    // The same goal also names, by an ACP, the line `i` from `g2` to `g1`,
    // which stays with `g1`: the goal stays too.
    let acp_tag = r#"<taggedValue xmi:id="acpt"><key><value content="assuranceForge.gsn.acp"/></key><content><value content="goal"/></content></taggedValue>"#;
    let p = [
        element("Claim", "g3", ""),
        element(
            "AssertedInference",
            "j",
            r#" source="g3" target="g2" metaClaim="acpg""#,
        ),
        format!(
            r#"<argumentElement xmi:type="sacm:Claim" xmi:id="acpg"><name content="acpg"/>{acp_tag}</argumentElement>"#
        ),
        element("Claim", "other", r#" metaClaim="acpg""#),
    ]
    .concat();
    let document = modules_with(&p, &element("Claim", "h1", ""), "");
    let shown = view(&document, "en");
    let targets = module_targets(&document, &shown, "g2").expect("movable");
    assert!(!targets.nodes.iter().any(|node| node == "acpg"));
}

#[test]
fn a_line_of_the_module_from_another_module_goes_with_what_it_supports() {
    // `x`, held in `p`, joins `rn` of `r` to `g2`: when `g2` goes to `q`,
    // `x` goes too, so `p` holds no line between two modules it is not.
    let p = element("AssertedInference", "x", r#" source="rn" target="g2""#);
    let mut document = modules_with(&p, &element("Claim", "h1", ""), &element("Claim", "rn", ""));
    let shown = view(&document, "en");
    let targets = module_targets(&document, &shown, "g2").expect("movable");
    assert!(!targets.nodes.iter().any(|node| node == "rn"), "rn is r's");
    move_to_module(&mut document, &shown, "g2", "q").expect("moved");
    assert_eq!(module(&document, "x"), "q");
    assert_eq!(module(&document, "rn"), "r");
    assert_eq!(module(&document, "i"), "q");
    reads_back(&document);
}

#[test]
fn a_moved_module_reference_that_would_name_its_own_argument_is_refused() {
    // `mr`, under `g2`, names `r`, whose module reference `rq` names `q`:
    // moved into `q`, `mr` would name an argument that leads back to its
    // own module (AF-GSN-019).
    let p = [
        reference("mr", "r"),
        element("AssertedEvidence", "e", r#" source="mr" target="g2""#),
    ]
    .concat();
    let r = [
        element("Claim", "r1", ""),
        reference("rq", "q"),
        element("AssertedEvidence", "er", r#" source="rq" target="r1""#),
    ]
    .concat();
    let mut document = modules_with(&p, &element("Claim", "h1", ""), &r);
    let shown = view(&document, "en");
    let targets = module_targets(&document, &shown, "g2").expect("movable");
    assert!(targets.nodes.iter().any(|node| node == "mr"));
    let q = targets
        .modules
        .iter()
        .find(|module| module.package == "q")
        .expect("listed");
    assert_eq!(q.refusal, Some(Refusal::ReferenceNotElsewhere));
    let before = bytes(&document);
    assert_eq!(
        refused(move_to_module(&mut document, &shown, "g2", "q")),
        Refusal::ReferenceNotElsewhere
    );
    assert_eq!(bytes(&document), before);
}

#[test]
fn a_move_that_changes_what_a_module_reference_stands_for_is_refused() {
    // `rq` in `r` names `q`, which has no interface: it stands for `q`'s
    // top goals, `h1`. `g2` moved into `q` would be one too, so `rq` would
    // stand for other goals: refused, naming it. `r`, which nothing names,
    // takes it.
    let r = [
        element("Claim", "r1", ""),
        reference("rq", "q"),
        element("AssertedEvidence", "er", r#" source="rq" target="r1""#),
    ]
    .concat();
    let mut document = modules_with("", &element("Claim", "h1", ""), &r);
    let shown = view(&document, "en");
    let targets = module_targets(&document, &shown, "g2").expect("movable");
    let q = targets
        .modules
        .iter()
        .find(|module| module.package == "q")
        .expect("listed");
    assert_eq!(q.refusal, Some(Refusal::ReferencedGoalsChange));
    // Named as it is drawn: by the identifier of the module it names (MX5).
    assert_eq!(q.reference.as_deref(), Some("Q"));
    let r = targets
        .modules
        .iter()
        .find(|module| module.package == "r")
        .expect("listed");
    assert_eq!(r.refusal, None);
    let before = bytes(&document);
    assert_eq!(
        refused(move_to_module(&mut document, &shown, "g2", "q")),
        Refusal::ReferencedGoalsChange
    );
    assert_eq!(bytes(&document), before);
    assert_eq!(Refusal::ReferencedGoalsChange.code(), "AF-EDIT-143");
    move_to_module(&mut document, &shown, "g2", "r").expect("r takes it");
}

#[test]
fn a_move_reads_an_acps_own_goal_as_the_reference_does() {
    // `c`, made for an ACP of `h1`'s line in `q`, is none of the goals `rq`
    // stands for (V16, #1827), before the move and after: `h3`, no top goal,
    // goes out of `q` as it did.
    let q = [
        element("Claim", "h1", ""),
        element("Claim", "h2", ""),
        element("Claim", "h3", ""),
        element("AssertedInference", "i3", r#" source="h3" target="h1""#),
        element(
            "AssertedInference",
            "ih",
            r#" source="h2" target="h1" metaClaim="c""#,
        ),
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="c"><taggedValue xmi:id="tc"><key><value content="assuranceForge.gsn.acp"/></key><content><value content="goal"/></content></taggedValue></argumentElement>"#.to_owned(),
    ]
    .concat();
    let r = [
        element("Claim", "r1", ""),
        reference("rq", "q"),
        element("AssertedEvidence", "er", r#" source="rq" target="r1""#),
    ]
    .concat();
    let document = modules_with("", &q, &r);
    let shown = view(&document, "en");
    let targets = module_targets(&document, &shown, "h3").expect("movable");
    let p = targets
        .modules
        .iter()
        .find(|module| module.package == "p")
        .expect("listed");
    assert_eq!(p.refusal, None, "{p:?}");
}

/// `c`, made in `p` for an ACP of `i`, and `r1` supported by a reference to
/// `q`, or to nothing.
fn with_acp_goal(q: &str, referenced: bool) -> Document {
    let p = r#"<argumentElement xmi:type="sacm:Claim" xmi:id="c"><name content="c"/><taggedValue xmi:id="tc"><key><value content="assuranceForge.gsn.acp"/></key><content><value content="goal"/></content></taggedValue></argumentElement>"#;
    let r = [
        element("Claim", "r1", ""),
        if referenced {
            reference("rq", "q") + &element("AssertedEvidence", "er", r#" source="rq" target="r1""#)
        } else {
            String::new()
        },
    ]
    .concat();
    let text =
        bytes(&modules_with(p, q, &r)).replace(r#"xmi:id="i" "#, r#"xmi:id="i" metaClaim="c" "#);
    let document = strict(text.as_bytes()).document().clone();
    assert_eq!(
        view(&document, "en").acps.len(),
        1,
        "setup: the ACP is read"
    );
    document
}

fn stands_for(document: &Document, module: &str) -> Vec<String> {
    af_gsn::view::referenced_goals(document, &view(document, "en"), module)
        .into_iter()
        .map(str::to_owned)
        .collect()
}

#[test]
fn a_goal_made_for_an_acp_is_its_own_only_beside_its_line() {
    // V16: "in the line's package". Alone in `q`, `c` is that module's top
    // goal, as any: a reference to `q` stands for it.
    for (q, own) in [
        (String::new(), None),
        (element("Claim", "h1", ""), Some("h1")),
    ] {
        // A reference there first: the move would change what it stands for.
        let mut document = with_acp_goal(&q, true);
        assert_eq!(stands_for(&document, "p"), ["g1"]);
        assert_eq!(stands_for(&document, "q"), Vec::from_iter(own));
        let shown = view(&document, "en");
        let before = bytes(&document);
        assert_eq!(
            refused(move_to_module(&mut document, &shown, "c", "q")),
            Refusal::ReferencedGoalsChange,
            "{own:?}"
        );
        assert_eq!(bytes(&document), before);
        // None: moved, and one made after stands for it.
        let mut document = with_acp_goal(&q, false);
        let shown = view(&document, "en");
        move_to_module(&mut document, &shown, "c", "q").expect("moved");
        assert_eq!(stands_for(&document, "p"), ["g1"]);
        let expected: Vec<&str> = own.into_iter().chain(["c"]).collect();
        assert_eq!(stands_for(&document, "q"), expected);
        reads_back(&document);
    }
}

#[test]
fn a_goal_a_file_has_moved_from_its_acps_line_already_is_the_modules() {
    // As written by a version that had no such rule: `c` in `q`, its line
    // in `p`.
    let mut document = with_acp_goal("", false);
    let shown = view(&document, "en");
    move_to_module(&mut document, &shown, "c", "q").expect("moved");
    let read = strict(bytes(&document).as_bytes()).document().clone();
    assert_eq!(stands_for(&read, "q"), ["c"]);
    // It goes back beside its line, and is the ACP's own again.
    let mut document = read;
    let shown = view(&document, "en");
    move_to_module(&mut document, &shown, "c", "p").expect("moved back");
    assert_eq!(stands_for(&document, "p"), ["g1"]);
}

#[test]
fn a_move_of_a_top_goal_of_a_referenced_module_is_refused() {
    // The source side: `rp` names `p`, whose top goal is `g1`. Moving `g1`
    // (with `g2`) takes it from `p`'s top goals.
    let r = [
        element("Claim", "r1", ""),
        reference("rp", "p"),
        element("AssertedEvidence", "er", r#" source="rp" target="r1""#),
    ]
    .concat();
    let document = modules_with(&element("Claim", "g0", ""), &element("Claim", "h1", ""), &r);
    let shown = view(&document, "en");
    let targets = module_targets(&document, &shown, "g1").expect("movable");
    let q = targets
        .modules
        .iter()
        .find(|module| module.package == "q")
        .expect("listed");
    assert_eq!(q.refusal, Some(Refusal::ReferencedGoalsChange));
    assert_eq!(q.reference.as_deref(), Some("P"));
    // `g2`, under `g1`, is no top goal: moving it changes nothing `rp` reads.
    let targets = module_targets(&document, &shown, "g2").expect("movable");
    let q = targets
        .modules
        .iter()
        .find(|module| module.package == "q")
        .expect("listed");
    assert_eq!(q.refusal, None);
}

#[test]
fn a_line_one_source_of_which_moved_before_goes_with_its_target() {
    // `j` joins `g3` and `g4` to `g2`. `g3` goes to `q` first, so `j` stays
    // for `g4`; when `g2` then follows, with `g4` under it, nothing of `j`
    // is left in `p`, so it goes too (#1771).
    let p = [
        element("Claim", "g3", ""),
        element("Claim", "g4", ""),
        element("AssertedInference", "j", r#" source="g3 g4" target="g2""#),
    ]
    .concat();
    let mut document = modules_with(&p, &element("Claim", "h1", ""), "");
    let shown = view(&document, "en");
    move_to_module(&mut document, &shown, "g3", "q").expect("moved");
    assert_eq!(module(&document, "j"), "p");
    let shown = view(&document, "en");
    move_to_module(&mut document, &shown, "g2", "q").expect("moved");
    for id in ["g2", "g3", "g4", "j"] {
        assert_eq!(module(&document, id), "q", "{id}");
    }
    reads_back(&document);
}

#[test]
fn a_line_one_source_of_which_stays_stays_when_its_target_moves() {
    // `g4` also supports `g1`, so it stays when `g2` moves: `j` still joins
    // something of `p`, and stays.
    let p = [
        element("Claim", "g3", ""),
        element("Claim", "g4", ""),
        element("AssertedInference", "j", r#" source="g3 g4" target="g2""#),
        element("AssertedInference", "k", r#" source="g4" target="g1""#),
    ]
    .concat();
    let mut document = modules_with(&p, &element("Claim", "h1", ""), "");
    for id in ["g3", "g2"] {
        let shown = view(&document, "en");
        move_to_module(&mut document, &shown, id, "q").expect("moved");
    }
    assert_eq!(module(&document, "g4"), "p");
    assert_eq!(module(&document, "j"), "p");
    reads_back(&document);
    // `g4` follows: nothing of `j` is left in `p`.
    let shown = view(&document, "en");
    move_to_module(&mut document, &shown, "g4", "q").expect("moved");
    assert_eq!(module(&document, "j"), "q");
    reads_back(&document);
}

#[test]
fn a_line_goes_with_the_last_of_its_ends_to_leave() {
    // `g3` and `g4` support `g1` too, so each moves only when it is chosen:
    // the target first, then the sources one by one.
    let p = [
        element("Claim", "g3", ""),
        element("Claim", "g4", ""),
        element("AssertedInference", "j", r#" source="g3 g4" target="g2""#),
        element("AssertedInference", "k", r#" source="g3 g4" target="g1""#),
    ]
    .concat();
    let mut document = modules_with(&p, &element("Claim", "h1", ""), "");
    for (id, held) in [("g2", "p"), ("g3", "p"), ("g4", "q")] {
        let shown = view(&document, "en");
        move_to_module(&mut document, &shown, id, "q").expect("moved");
        assert_eq!(module(&document, "j"), held, "after {id}");
        reads_back(&document);
    }
    assert_eq!(module(&document, "k"), "p", "k is still g1's");
}

#[test]
fn a_line_whose_only_source_is_in_another_file_goes_with_its_target() {
    let p = r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="j" target="g2"><name content="j"/><source href="other.sacm.xmi#o"/></argumentElement>"#;
    let mut document = modules_with(p, &element("Claim", "h1", ""), "");
    let shown = view(&document, "en");
    move_to_module(&mut document, &shown, "g2", "q").expect("moved");
    assert_eq!(module(&document, "j"), "q");
    reads_back(&document);
}

/// The away elements AF-GSN-016 reports.
fn unpublished(document: &Document) -> Vec<String> {
    af_gsn::wellformed::unpublished(document, &view(document, "en"))
}

#[test]
fn a_move_names_the_away_elements_it_leaves_citing_what_is_not_public() {
    // `r1`, in `r`, is supported by an away goal citing `g2`, of `p`, which
    // has no interface. `q` has one, which publishes `h1` alone: `g2`
    // moved there is cited by what `q` does not publish (#1771).
    let interface = r#"<argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_q" implements="q"><name content=""/><argumentElement xmi:type="sacm:Claim" xmi:id="api_h1" isCitation="true" citedElement="h1" assertionDeclaration="asCited"><name content=""/></argumentElement></argumentElement>"#;
    let q = [element("Claim", "h1", ""), interface.to_owned()].concat();
    let away = |id: &str, cites: &str| {
        element(
            "Claim",
            id,
            &format!(r#" isCitation="true" citedElement="{cites}" assertionDeclaration="asCited""#),
        )
    };
    let r = [
        element("Claim", "r1", ""),
        away("a2", "g2"),
        element("AssertedInference", "ia", r#" source="a2" target="r1""#),
    ]
    .concat();
    let mut document = modules_with("", &q, &r);
    let shown = view(&document, "en");
    assert!(unpublished(&document).is_empty(), "setup");
    let targets = module_targets(&document, &shown, "g2").expect("movable");
    let q = targets
        .modules
        .iter()
        .find(|module| module.package == "q")
        .expect("listed");
    assert_eq!((q.refusal, &q.unpublished), (None, &vec!["a2".to_owned()]));
    // What it names is what the check then reports. The core makes the
    // move: the user was asked.
    move_to_module(&mut document, &shown, "g2", "q").expect("moved");
    assert_eq!(unpublished(&document), ["a2"]);
    reads_back(&document);
}

#[test]
fn a_move_of_an_away_element_out_of_the_module_that_sees_what_it_cites_names_it() {
    // `outer` has an interface that publishes nothing of `left`; `left`,
    // in it, publishes `lg`, which `ra`, in `right` beside it, cites. Moved
    // out of `outer`, `ra` cites what is not published there (#1755).
    let package = |id: &str, body: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="{id}"><name content="{id}"/>{body}</argumentElement>"#
        )
    };
    let cites = |id: &str, cited: &str| {
        element(
            "Claim",
            id,
            &format!(r#" isCitation="true" citedElement="{cited}" assertionDeclaration="asCited""#),
        )
    };
    let publishes = |module: &str, citation: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_{module}" implements="{module}"><name content=""/>{citation}</argumentElement>"#
        )
    };
    let left = package(
        "left",
        &[
            element("Claim", "lg", ""),
            publishes("left", &cites("api_lg", "lg")),
        ]
        .concat(),
    );
    let right = package(
        "right",
        &[
            element("Claim", "rg", ""),
            cites("ra", "lg"),
            element("AssertedInference", "ir", r#" source="ra" target="rg""#),
        ]
        .concat(),
    );
    let outer = [left, right, publishes("outer", "")].concat();
    let extra = format!(
        r#"<argumentPackage xmi:id="outer"><name content="Outer"/>{outer}</argumentPackage>"#
    );
    let text = xmi::write(&modules_with("", "", ""), &WriteOptions::default())
        .expect("written")
        .replace(
            "</sacm:AssuranceCasePackage>",
            &format!("{extra}</sacm:AssuranceCasePackage>"),
        );
    let mut document = strict(text.as_bytes()).document().clone();
    let shown = view(&document, "en");
    assert!(unpublished(&document).is_empty(), "setup");
    let targets = module_targets(&document, &shown, "ra").expect("movable");
    let p = targets
        .modules
        .iter()
        .find(|module| module.package == "p")
        .expect("listed");
    assert_eq!((p.refusal, &p.unpublished), (None, &vec!["ra".to_owned()]));
    move_to_module(&mut document, &shown, "ra", "p").expect("moved");
    assert_eq!(unpublished(&document), ["ra"]);
}

#[test]
fn what_every_target_names_is_what_the_check_newly_reports_after_the_move() {
    for name in ["modular-public.sacm.xmi", "modular.sacm.xmi"] {
        let document = sample(name);
        let shown = view(&document, "en");
        let before = unpublished(&document);
        let mut named = 0;
        for node in &shown.nodes {
            let Ok(targets) = module_targets(&document, &shown, &node.id) else {
                continue;
            };
            for module in targets.modules {
                if module.refusal.is_some() {
                    assert!(module.unpublished.is_empty());
                    continue;
                }
                let mut moved = document.clone();
                move_to_module(&mut moved, &shown, &node.id, &module.package).expect("moved");
                let mut after = unpublished(&moved);
                after.retain(|id| !before.contains(id));
                named += after.len();
                assert_eq!(
                    module.unpublished, after,
                    "{name}: {} into {}",
                    node.id, module.package
                );
            }
        }
        assert!(name != "modular-public.sacm.xmi" || named > 0, "setup");
    }
}
