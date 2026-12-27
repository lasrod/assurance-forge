//! What a menu offers closes no circle: over the samples, each place a move,
//! a connection, an away element, a module reference or an assurance claim
//! point is offered is accepted when it is chosen, and no problem of
//! AF-GSN-001, 025 or 035 comes with it (W22, W36, W48, W60, W68, W96; #1757).
//! And what a circle does not close is offered, though another module is on
//! the way.

use std::collections::BTreeSet;

use af_gsn::ElementKind;
use af_gsn::commands::{
    AddError, Line, Refusal, Target, acp_choices, add_away, add_module_reference, away_choices,
    connect_child, connect_children, connect_node_as, connect_targets, link_acp, move_node,
    move_targets, remove_line,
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
        // A circle there before may grow: only a rule that had none is asked.
        for (rule, nodes) in circles(&document) {
            if !self.before.iter().any(|(had, _)| *had == rule) {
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
            let support = choice.refusal.is_none() && !module.context_only.contains(cites);
            for context in joins(support, goal && choice.context_refusal.is_none()) {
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
            // One the editor does not take off, or whose element goes with
            // it, is not asked of here.
            if remove_line(&mut document, &shown, line).is_err() {
                continue;
            }
            let apart = view(&document, "en");
            let what = format!("{name}: {} to {}", edge.from, edge.to);
            match connect_node_as(&mut document, &apart, &edge.to, &edge.from, Some(context)) {
                Ok(_) => again += 1,
                Err(AddError::Refused(refusal)) => assert!(
                    !matches!(refusal, Refusal::UnderItself | Refusal::ConfidenceOfItself)
                        || !before.is_empty(),
                    "{what}: {refusal:?}"
                ),
                Err(error) => panic!("{what}: {error:?}"),
            }
        }
    }
    assert!(again > 10, "{again} connected again");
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

#[test]
fn a_goal_may_be_cited_as_context_where_support_would_close_a_circle() {
    // `ga` rests on B's `gb` by an away goal, and nothing refers to B:
    // `gb` may have `ga` as context.
    let original = two(
        &[
            goal("top"),
            goal("ga"),
            away("to_b", "gb"),
            line("Inference", "i", "to_b", "ga", ""),
            line("Inference", "i2", "ga", "top", ""),
        ],
        &[
            goal("gb"),
            goal("sub"),
            line("Inference", "j", "sub", "gb", ""),
        ],
    );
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
