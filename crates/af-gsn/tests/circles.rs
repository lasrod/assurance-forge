//! What a menu offers closes no circle: over the samples, each place a move,
//! a connection, an away element, a module reference or an assurance claim
//! point is offered is accepted when it is chosen, and no problem of
//! AF-GSN-001, 025 or 035 comes with it (W22, W36, W48, W60, W68, W96; #1757).
//! And what a circle does not close is offered, though another module is on
//! the way.

use std::collections::BTreeSet;

use af_gsn::ElementKind;
use af_gsn::commands::{
    AddError, Line, ReferenceChoice, Refusal, Target, acp_choices, add_away, add_module_reference,
    away_choices, connect_child, connect_children, connect_node_as, connect_targets, link_acp,
    move_node, move_targets, remove_line,
};
use af_gsn::view::{EdgeKind, View, view};
use af_gsn::wellformed::{Rule, check};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};

fn read(name: &str, bytes: &[u8]) -> Document {
    xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("setup: {name}: {error:?}"))
        .into_document()
}

fn sample(name: &str) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    read(name, &bytes)
}

/// The circles the checks report, by rule.
fn circles(document: &Document) -> BTreeSet<(&'static str, Vec<String>)> {
    check(document, &view(document, "en"))
        .into_iter()
        .filter(|finding| {
            matches!(
                finding.rule,
                Rule::Cycle | Rule::CycleAcrossModules | Rule::CircularConfidence
            )
        })
        .map(|finding| (finding.rule.code(), finding.nodes))
        .collect()
}

/// What each offer made, tried on a copy of `original`.
struct Tried<'d> {
    name: String,
    original: &'d Document,
    before: BTreeSet<(&'static str, Vec<String>)>,
    count: usize,
    wrong: Vec<String>,
}

impl<'d> Tried<'d> {
    fn of(name: String, original: &'d Document) -> Self {
        Tried {
            name,
            original,
            before: circles(original),
            count: 0,
            wrong: Vec::new(),
        }
    }

    fn offer<T>(&mut self, what: String, make: impl FnOnce(&mut Document) -> Result<T, AddError>) {
        self.count += 1;
        let mut document = self.original.clone();
        if let Err(error) = make(&mut document) {
            self.wrong
                .push(format!("{}: {what}: refused, {error:?}", self.name));
            return;
        }
        // One there before may lose nodes; a circle anywhere else, or of
        // more nodes, came with the offer.
        for (rule, nodes) in circles(&document) {
            if !self
                .before
                .iter()
                .any(|(had, there)| *had == rule && nodes.iter().all(|node| there.contains(node)))
            {
                self.wrong
                    .push(format!("{}: {what}: {rule} {nodes:?}", self.name));
            }
        }
    }
}

/// Every offer made of `original`, tried.
fn every_offer(name: &str, original: &Document) -> (usize, Vec<String>) {
    let shown = view(original, "en");
    let mut tried = Tried::of(name.to_owned(), original);
    for node in &shown.nodes {
        let id = node.id.as_str();
        moves(&mut tried, &shown, id);
        connections(&mut tried, &shown, id);
        additions(&mut tried, &shown, id);
    }
    for edge in &shown.edges {
        let line = Line {
            relationship: &edge.relationship,
            from: &edge.from,
            to: &edge.to,
        };
        for goal in acp_choices(original, &shown, line).goals {
            if goal.refusal.is_none() {
                tried.offer(
                    format!("ACP {} on {}", goal.claim, line.relationship),
                    |document| link_acp(document, &shown, line, &goal.claim),
                );
            }
        }
    }
    (tried.count, tried.wrong)
}

fn moves(tried: &mut Tried<'_>, shown: &View, id: &str) {
    let Ok(targets) = move_targets(tried.original, shown, id) else {
        return;
    };
    for place in targets.nodes.iter().filter(|place| place.refusal.is_none()) {
        tried.offer(format!("move {id} under {}", place.node), |document| {
            move_node(document, shown, id, Target::Node(&place.node))
        });
    }
    if targets.canvas.is_none() {
        tried.offer(format!("move {id} to the top"), |document| {
            move_node(document, shown, id, Target::Canvas)
        });
    }
}

fn connections(tried: &mut Tried<'_>, shown: &View, id: &str) {
    if let Ok(targets) = connect_targets(tried.original, shown, id) {
        for place in targets.nodes.iter().filter(|place| place.refusal.is_none()) {
            for context in joins(place.support, place.context) {
                tried.offer(
                    format!("connect {id} to {}, context {context}", place.node),
                    |document| connect_node_as(document, shown, id, &place.node, Some(context)),
                );
            }
        }
    }
    if let Ok(children) = connect_children(tried.original, shown, id) {
        for child in children
            .nodes
            .iter()
            .filter(|child| child.refusal.is_none())
        {
            for context in joins(child.support, child.context) {
                tried.offer(
                    format!("connect child {} to {id}, context {context}", child.node),
                    |document| connect_child(document, shown, id, &child.node, Some(context)),
                );
            }
        }
    }
}

fn joins(support: bool, context: bool) -> impl Iterator<Item = bool> {
    [(support, false), (context, true)]
        .into_iter()
        .filter_map(|(offered, join)| offered.then_some(join))
}

fn additions(tried: &mut Tried<'_>, shown: &View, id: &str) {
    let choices = away_choices(tried.original, shown, id);
    for module in &choices.modules {
        for cites in &module.elements {
            let Some(kind) = shown
                .nodes
                .iter()
                .find(|node| node.id == *cites)
                .and_then(|node| node.kind.element_kind())
            else {
                panic!("{cites} is offered and not drawn");
            };
            let choice = choices.kinds.iter().find(|choice| choice.kind == kind);
            let choice = choice.unwrap_or_else(|| panic!("{kind:?} is not listed"));
            let goal = kind == ElementKind::Goal;
            let own = module.one_join.get(cites);
            let own = |of: fn(&ReferenceChoice) -> Option<Refusal>| own.and_then(of).is_none();
            for context in joins(
                choice.refusal.is_none() && own(|joins| joins.refusal),
                goal && choice.context_refusal.is_none() && own(|joins| joins.context_refusal),
            ) {
                tried.offer(
                    format!("away {cites} under {id}, context {context}"),
                    |document| add_away(document, shown, id, kind, cites, context),
                );
            }
        }
        let offered = |of: Option<Refusal>, there: Option<Refusal>| of.is_none() && there.is_none();
        for context in joins(
            offered(module.reference.refusal, choices.reference.refusal),
            offered(
                module.reference.context_refusal,
                choices.reference.context_refusal,
            ),
        ) {
            tried.offer(
                format!("reference {} under {id}, context {context}", module.package),
                |document| add_module_reference(document, shown, id, &module.package, context),
            );
        }
    }
}

#[test]
fn every_offer_over_the_samples_is_accepted_and_closes_no_circle() {
    let folder = format!("{}/../../testdata/sacm", env!("CARGO_MANIFEST_DIR"));
    let mut names: Vec<String> = std::fs::read_dir(&folder)
        .unwrap_or_else(|error| panic!("setup: {folder}: {error}"))
        .map(|entry| entry.unwrap_or_else(|error| panic!("setup: {folder}: {error}")))
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".sacm.xmi"))
        .collect();
    names.sort();
    let mut wrong = Vec::new();
    let mut count = 0;
    for name in &names {
        let original = sample(name);
        let shown = view(&original, "en");
        // Only a case of several modules, or with an ACP, holds the circles
        // asked of here; the largest say nothing more, and take minutes.
        let crossing = shown
            .nodes
            .iter()
            .any(|node| node.away.is_some() || node.kind.is_reference());
        if !(crossing || !shown.acps.is_empty()) || shown.nodes.len() > 60 {
            continue;
        }
        let (tried, found) = every_offer(name, &original);
        count += tried;
        wrong.extend(found);
        eprintln!("{name}: {tried}");
    }
    assert!(count > 1000, "{count} offers tried");
    assert!(wrong.is_empty(), "{} of {count}: {wrong:#?}", wrong.len());
}

#[test]
fn every_line_of_the_contract_samples_can_be_taken_off_and_connected_again() {
    // A contract reference stands for the top away goals of its contract,
    // and they support the goals they cite, which it may support in turn
    // (GSN v3 §2:9.4.3): no circle.
    let mut again = 0;
    let mut not = Vec::new();
    for name in [
        "architecture.sacm.xmi",
        "contract-checks.sacm.xmi",
        "contract-table.sacm.xmi",
        "contract.sacm.xmi",
        "modular-contract-checks.sacm.xmi",
        "modular-contract.sacm.xmi",
    ] {
        let original = sample(name);
        let shown = view(&original, "en");
        let before = circles(&original);
        for edge in &shown.edges {
            let context = match edge.kind {
                EdgeKind::SupportedBy => false,
                EdgeKind::InContextOf => true,
                _ => continue,
            };
            let mut document = original.clone();
            let line = Line {
                relationship: &edge.relationship,
                from: &edge.from,
                to: &edge.to,
            };
            let what = format!("{name}: {} to {}", edge.from, edge.to);
            if let Some(refusal) = refusal(remove_line(&mut document, &shown, line)) {
                not.push(format!("{what}: kept, {}", refusal.code()));
                continue;
            }
            let apart = view(&document, "en");
            let connected =
                connect_node_as(&mut document, &apart, &edge.to, &edge.from, Some(context));
            if let Some(refusal) = refusal(connected) {
                not.push(format!("{what}: {}", refusal.code()));
                continue;
            }
            again += 1;
            let joined = view(&document, "en");
            assert!(
                joined.edges.iter().any(|made| {
                    (&made.from, &made.to, made.kind) == (&edge.from, &edge.to, edge.kind)
                }),
                "{what}"
            );
            assert_eq!(circles(&document), before, "{what}");
        }
    }
    // AF-EDIT-036: a Strategy's own line; 037: a Solution or a Context its
    // one line makes; 066: under an away element of a contract; 077: a goal
    // a contract supports.
    assert_eq!(
        not,
        [
            "architecture.sacm.xmi: SG1 to EC1: kept, AF-EDIT-037",
            "architecture.sacm.xmi: BG1 to BC1: kept, AF-EDIT-037",
            "architecture.sacm.xmi: CC1 to CSn1: kept, AF-EDIT-037",
            "contract-checks.sacm.xmi: BG1 to BSn1: kept, AF-EDIT-037",
            "contract-checks.sacm.xmi: away_provided to away_unpublished: AF-EDIT-066",
            "contract-table.sacm.xmi: s_G1 to s_Sn1: kept, AF-EDIT-037",
            "contract-table.sacm.xmi: v_G1 to v_S1: kept, AF-EDIT-036",
            "contract-table.sacm.xmi: v_G1 to v_C1: kept, AF-EDIT-037",
            "contract-table.sacm.xmi: b_G1 to b_Sn1: kept, AF-EDIT-037",
            "contract-table.sacm.xmi: b_G1 to b_C1: kept, AF-EDIT-037",
            "contract-table.sacm.xmi: away_b_G1 to away_b_Sn1: AF-EDIT-066",
            "contract.sacm.xmi: G1 to S1: kept, AF-EDIT-036",
            "contract.sacm.xmi: BG1 to BSn1: kept, AF-EDIT-037",
            "contract.sacm.xmi: BG1 to BC1: kept, AF-EDIT-037",
            "modular-contract-checks.sacm.xmi: G1 to G2: AF-EDIT-077",
            "modular-contract.sacm.xmi: G1 to S1: kept, AF-EDIT-036",
            "modular-contract.sacm.xmi: BG1 to BSn1: kept, AF-EDIT-037",
        ]
    );
    assert_eq!(again, 36);
    let mut document = sample("contract.sacm.xmi");
    let shown = view(&document, "en");
    let edge = shown.edges.iter().find(|edge| edge.to == "ref_contract");
    let edge = edge.expect("setup: joined");
    let line = Line {
        relationship: &edge.relationship,
        from: &edge.from,
        to: &edge.to,
    };
    remove_line(&mut document, &shown, line).expect("setup: taken off");
    let shown = view(&document, "en");
    connect_node_as(&mut document, &shown, "ref_contract", &edge.from, None).expect("connected");
}

fn element(kind: &str, id: &str, attributes: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"{attributes}><name content="{id}"/></argumentElement>"#
    )
}

fn goal(id: &str) -> String {
    element("Claim", id, "")
}

fn away(id: &str, cites: &str) -> String {
    element(
        "Claim",
        id,
        &format!(r#" isCitation="true" citedElement="{cites}" assertionDeclaration="asCited""#),
    )
}

fn reference(id: &str, module: &str) -> String {
    element(
        "ArtifactReference",
        id,
        &format!(r#" referencedArtifactElement="{module}""#),
    )
}

/// The relationship `id` of `kind` from `source` to `target`.
fn line(kind: &str, id: &str, source: &str, target: &str, more: &str) -> String {
    element(
        &format!("Asserted{kind}"),
        id,
        &format!(r#" source="{source}" target="{target}"{more}"#),
    )
}

/// A case of the modules `a` and `b`.
fn two(a: &[String], b: &[String]) -> Document {
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="a"><name content="A"/>{}</argumentPackage>
  <argumentPackage xmi:id="b"><name content="B"/>{}</argumentPackage>
</sacm:AssuranceCasePackage>"#,
        a.concat(),
        b.concat()
    );
    read("two modules", text.as_bytes())
}

fn refusal<T>(made: Result<T, AddError>) -> Option<Refusal> {
    match made {
        Ok(_) => None,
        Err(AddError::Refused(refusal)) => Some(refusal),
        Err(error) => panic!("{error:?}"),
    }
}

fn sound(name: &str, document: &Document) {
    let (count, wrong) = every_offer(name, document);
    assert!(count > 0 && wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_context_line_between_modules_closes_no_circle_of_support() {
    // `ga` has module B as context: B's `gb` may rest on `ga`.
    let original = two(
        &[
            goal("ga"),
            goal("free"),
            reference("r", "b"),
            line("Context", "x", "r", "ga", ""),
        ],
        &[
            goal("gb"),
            goal("sub"),
            line("Inference", "i", "sub", "gb", ""),
        ],
    );
    let shown = view(&original, "en");
    for context in [false, true] {
        let mut document = original.clone();
        connect_child(&mut document, &shown, "gb", "ga", Some(context)).expect("connected");
        assert_eq!(circles(&document), BTreeSet::new());
    }
    sound("context between modules", &original);

    // The other way round: `gb` rests on `ga`, which takes a reference to B
    // as context and not in support.
    let original = two(
        &[goal("ga")],
        &[
            goal("gb"),
            away("to_a", "ga"),
            line("Inference", "i", "to_a", "gb", ""),
        ],
    );
    let shown = view(&original, "en");
    let choices = away_choices(&original, &shown, "ga");
    let named = choices.modules.iter().find(|module| module.package == "b");
    let named = named.expect("listed").reference;
    assert_eq!(
        (named.refusal, named.context_refusal),
        (Some(Refusal::UnderItself), None)
    );
    let mut document = original.clone();
    assert_eq!(
        refusal(add_module_reference(
            &mut document,
            &shown,
            "ga",
            "b",
            false
        )),
        Some(Refusal::UnderItself)
    );
    assert_eq!(document, original);
    add_module_reference(&mut document, &shown, "ga", "b", true).expect("added as context");
    assert_eq!(circles(&document), BTreeSet::new());
    // B alone could be named, and may not be: the menu does not offer it.
    assert_eq!(choices.reference.refusal, Some(Refusal::UnderItself));
    assert_eq!(choices.reference.context_refusal, None);
    sound("a module that rests on the parent", &original);
}

/// `package` has an interface that publishes `goal`.
fn publishing(package: &str, goal: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api" implements="{package}"><name content="api"/>{}</argumentElement>"#,
        away("published", goal)
    )
}

/// Why each join of an away goal under `parent` citing `cites` is refused,
/// as the menu lists it, or `None` where it is not listed.
fn offered(document: &Document, parent: &str, cites: &str) -> Option<[Option<Refusal>; 2]> {
    let shown = view(document, "en");
    let choices = away_choices(document, &shown, parent);
    let module = choices
        .modules
        .iter()
        .find(|module| module.elements.iter().any(|id| id == cites))?;
    Some(
        module
            .one_join
            .get(cites)
            .map_or([None, None], |joins| [joins.refusal, joins.context_refusal]),
    )
}

/// The menu and the command answer an away goal under `parent` citing `ga`
/// as `expected`, in support and as context; one added is joined so, and
/// closes no circle.
fn answered(original: &Document, parent: &str, expected: [Option<Refusal>; 2]) {
    assert_eq!(offered(original, parent, "ga"), Some(expected), "{parent}");
    let shown = view(original, "en");
    for (context, expected) in [false, true].into_iter().zip(expected) {
        let mut document = original.clone();
        let made = add_away(
            &mut document,
            &shown,
            parent,
            ElementKind::Goal,
            "ga",
            context,
        );
        let added = made.as_ref().map(|added| added.element.clone()).ok();
        assert_eq!(refusal(made), expected, "{parent}, context {context}");
        let Some(added) = added else {
            assert_eq!(document, *original);
            continue;
        };
        let kind = if context {
            EdgeKind::InContextOf
        } else {
            EdgeKind::SupportedBy
        };
        assert!(
            view(&document, "en")
                .edges
                .iter()
                .any(|edge| edge.from == parent && edge.to == added && edge.kind == kind)
        );
        assert_eq!(circles(&document), circles(original));
    }
}

#[test]
fn a_goal_may_be_cited_as_context_where_support_would_close_a_circle() {
    // `ga` rests on a reference to B, which stands for `gb`, the goal B's
    // interface publishes, and so for no away goal added: `sub`, which
    // supports `gb`, may have `ga` as context.
    let original = two(
        &[
            goal("ga"),
            reference("r", "b"),
            line("Evidence", "e", "r", "ga", ""),
        ],
        &[
            goal("gb"),
            goal("sub"),
            line("Inference", "j", "sub", "gb", ""),
            publishing("b", "gb"),
        ],
    );
    answered(&original, "sub", [Some(Refusal::UnderItself), None]);
    sound("cited as context", &original);
    // And where a reference stands for B's top goals, one joined as context
    // is one of them (V16): both joins close the circle.
    let original = two(
        &[
            goal("ga"),
            reference("r", "b"),
            line("Evidence", "e", "r", "ga", ""),
        ],
        &[
            goal("gb"),
            goal("sub"),
            line("Inference", "j", "sub", "gb", ""),
        ],
    );
    let shown = view(&original, "en");
    for (parent, context) in [("gb", false), ("gb", true), ("sub", false), ("sub", true)] {
        let mut document = original.clone();
        assert_eq!(
            refusal(add_away(
                &mut document,
                &shown,
                parent,
                ElementKind::Goal,
                "ga",
                context
            )),
            Some(Refusal::UnderItself),
            "{parent}, context {context}"
        );
    }
    sound("cited under a referenced module", &original);
}

#[test]
fn a_reference_to_a_module_whose_unjoined_away_goal_cites_the_parent_is_refused() {
    let original = two(&[goal("ga")], &[goal("gb"), away("loose", "ga")]);
    let shown = view(&original, "en");
    let mut document = original.clone();
    assert_eq!(
        refusal(add_module_reference(
            &mut document,
            &shown,
            "ga",
            "b",
            false
        )),
        Some(Refusal::UnderItself)
    );
    assert_eq!(document, original);
    sound("an unjoined away goal", &original);
}

#[test]
fn an_addition_that_closes_a_circle_through_a_claim_point_is_refused() {
    // `ga` is the confidence argument of the line under `gb`: resting on
    // `gb`, by any addition, the line would be part of its own.
    let original = two(
        &[goal("ga")],
        &[
            goal("gb"),
            goal("sub"),
            line("Inference", "j", "sub", "gb", r#" metaClaim="ga""#),
        ],
    );
    let shown = view(&original, "en");
    assert_eq!(shown.acps.len(), 1, "setup");
    for context in [false, true] {
        let mut document = original.clone();
        for made in [
            refusal(add_module_reference(
                &mut document,
                &shown,
                "ga",
                "b",
                context,
            )),
            refusal(add_away(
                &mut document,
                &shown,
                "ga",
                ElementKind::Goal,
                "gb",
                context,
            )),
            refusal(connect_child(
                &mut document,
                &shown,
                "ga",
                "gb",
                Some(context),
            )),
        ] {
            assert_eq!(made, Some(Refusal::ConfidenceOfItself), "context {context}");
        }
        assert_eq!(document, original);
    }
    sound("a claim point", &original);
}

#[test]
fn a_goal_may_be_cited_in_support_where_context_would_close_a_circle() {
    // The reference stands for `h`, the top goal of B; not for `k`, which
    // challenges it, nor for `p` under `k`. In support of `p`, the away goal
    // is no top goal of B; as its context it is one (V16).
    let original = two(
        &[
            goal("ga"),
            reference("r", "b"),
            line("Evidence", "e", "r", "ga", ""),
        ],
        &[
            goal("h"),
            goal("k"),
            goal("p"),
            line("Inference", "c", "k", "h", r#" isCounter="true""#),
            line("Inference", "j", "p", "k", ""),
        ],
    );
    answered(&original, "p", [None, Some(Refusal::UnderItself)]);
    sound("cited in support", &original);
}

#[test]
fn a_reference_that_refers_back_closes_no_circle() {
    // A and B refer to each other, which AF-GSN-019 reports: neither
    // reference is followed, by the check or by an edit.
    let original = two(
        &[
            goal("ga"),
            reference("r", "b"),
            line("Evidence", "e", "r", "ga", ""),
        ],
        &[
            goal("gb"),
            reference("back", "a"),
            line("Evidence", "f", "back", "gb", ""),
        ],
    );
    answered(&original, "gb", [None, None]);
}

#[test]
fn a_contracts_top_away_goal_connected_turns_its_support() {
    // `v`, a top goal of the contract, supports the `y` it cites; under `u`,
    // `y` supports it. `y` rests on `x`, through a reference to A, and `x`
    // on `u`: that would be a circle.
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="a"><name content="A"/>{}</argumentPackage>
  <argumentPackage xmi:id="b"><name content="B"/>{}</argumentPackage>
  <argumentPackage xmi:type="sacm:ArgumentPackageBinding" xmi:id="contract" participantPackage="a b"><name content="Contract"/>{}</argumentPackage>
</sacm:AssuranceCasePackage>"#,
        goal("x"),
        [
            goal("y"),
            reference("r", "a"),
            line("Evidence", "e", "r", "y", "")
        ]
        .concat(),
        [away("u", "x"), away("v", "y")].concat(),
    );
    let original = xmi::read(text.as_bytes(), &ReadOptions::default())
        .unwrap_or_else(|error| panic!("setup: {error:?}"))
        .into_document();
    let shown = view(&original, "en");
    assert_eq!(circles(&original), BTreeSet::new(), "setup");
    let targets = connect_targets(&original, &shown, "v").expect("asked");
    let under = targets.nodes.iter().find(|place| place.node == "u");
    assert_eq!(
        under.expect("listed").refusal,
        Some(Refusal::UnderItself),
        "the menu"
    );
    let mut document = original.clone();
    assert_eq!(
        refusal(connect_node_as(
            &mut document,
            &shown,
            "v",
            "u",
            Some(false)
        )),
        Some(Refusal::UnderItself)
    );
    assert_eq!(document, original);
    // The other way round no circle closes: `x` rests on nothing else.
    connect_node_as(&mut document, &shown, "u", "v", Some(false)).expect("connected");
    assert_eq!(circles(&document), BTreeSet::new());
}

#[test]
fn a_circle_there_before_hides_no_other() {
    let circle = |a: &str, b: &str| {
        [
            goal(a),
            goal(b),
            line("Inference", &format!("{a}{b}"), a, b, ""),
            line("Inference", &format!("{b}{a}"), b, a, ""),
        ]
    };
    let original = two(&circle("g1", "g2"), &[]);
    let more = two(&circle("g1", "g2"), &circle("g3", "g4"));
    let mut tried = Tried::of("one circle".to_owned(), &original);
    tried.offer("nothing".to_owned(), |_| Ok(()));
    assert_eq!(tried.wrong, Vec::<String>::new());
    tried.offer("another".to_owned(), |document| {
        *document = more;
        Ok(())
    });
    assert_eq!(tried.wrong.len(), 1, "{:?}", tried.wrong);
}
