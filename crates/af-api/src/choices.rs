//! What can be done where, asked before it is: what may be added, joined, moved
//! or removed, and what goes with it.

use crate::contract::{
    self, AcpChoice, AcpChoices, AcpGoal, AcpKind, AcpRemoval, AddChoice, AddChoices,
    ConfidenceArgument, DefeatChoice, LineRemoval, MoveTarget, MoveTargets, Removal, RemovalNode,
};
use crate::editing::{challenged, target};
use crate::opening::shared_again;
#[cfg(test)]
use crate::reference;
use crate::reviewing::DescribedNames;
use crate::texts::citers;
use crate::{Core, Open, convert};
use af_gsn::commands;
use af_gsn::view::{self, View};

/// The nodes and the ACPs' descriptions of a view by SACM id, made once for
/// a removal's list: a node listed is looked up, where each searched them
/// all, which grew with the square of what a removal takes (H4).
struct Listed<'v> {
    /// The view, for the search the index replaced (`reference`).
    #[cfg(test)]
    view: &'v View,
    /// The first node or description with each id, as a search in that
    /// order finds it.
    by_id: std::collections::HashMap<&'v str, &'v view::Node>,
    descriptions: std::collections::HashSet<&'v str>,
}

impl<'v> Listed<'v> {
    pub(crate) fn of(view: &'v View) -> Self {
        let mut by_id = std::collections::HashMap::new();
        for node in view.nodes.iter().chain(&view.descriptions) {
            by_id.entry(node.id.as_str()).or_insert(node);
        }
        Self {
            #[cfg(test)]
            view,
            by_id,
            descriptions: view
                .descriptions
                .iter()
                .map(|node| node.id.as_str())
                .collect(),
        }
    }

    /// A node, or an ACP's description, as a removal lists it.
    pub(crate) fn node(&self, id: &str) -> Option<RemovalNode> {
        #[cfg(test)]
        if reference::searching() {
            return reference::removal_node(self.view, id);
        }
        let node = self.by_id.get(id)?;
        Some(RemovalNode {
            acp_description: self.descriptions.contains(node.id.as_str()),
            id: node.id.clone(),
            kind: convert::node_kind(node.kind),
            identifier: node.shown_identifier(),
            name: node.name.clone(),
            statement: node.statement.clone(),
        })
    }
}

impl Core {
    /// The add menu for the node with SACM id `parent`, or for the empty
    /// canvas when `None`: the six kinds, each with its refusal code when it
    /// cannot be added there. `None` when nothing is open.
    pub fn add_choices(&self, parent: Option<&str>) -> Option<AddChoices> {
        let open = self.open.as_ref()?;
        // Nothing is added in the architecture view (CA13).
        if open.architecture && parent.is_none() {
            return Some(AddChoices {
                revision: self.revision,
                choices: Vec::new(),
            });
        }
        // A Goal from the canvas goes into the package shown (W9), and none
        // into a contract module shown (W74).
        let document = open.session.document();
        let mut names = DescribedNames::default();
        let choices = commands::choices_in(
            document,
            &open.view,
            target(parent),
            open.package.as_deref(),
        )
        .into_iter()
        .filter_map(|choice| {
            Some(AddChoice {
                kind: convert::element_kind(choice.kind)?,
                refusal: choice.refusal.map(|refusal| refusal.code().to_owned()),
                develops: choice.develops,
                // A Goal under a Strategy joins its inference (#944).
                described: names.of(document, &open.view, &choice.described),
                // #940: the line a declaration refuses it for.
                held: convert::held_line(document, &open.view, choice.held),
            })
        })
        .collect();
        Some(AddChoices {
            revision: self.revision,
            choices,
        })
    }

    /// Mark Defeated or Clear Defeat for `at`: the node with that SACM id,
    /// or with `line` the line from one node to another of the
    /// relationship with that id (W87, W88). `None` when nothing is open.
    pub fn defeat_choice(&self, at: &str, line: Option<(&str, &str)>) -> Option<DefeatChoice> {
        let open = self.open.as_ref()?;
        let view = &open.view;
        let defeated = match line {
            Some((from, to)) => view.edges.iter().any(|edge| {
                edge.relationship == at && edge.from == from && edge.to == to && edge.defeated
            }),
            None => view.nodes.iter().any(|node| node.id == at && node.defeated),
        };
        let refusal = commands::defeat_change(
            open.session.document(),
            view,
            challenged(at, line),
            !defeated,
        )
        .err()
        .map(|refusal| refusal.code().to_owned());
        Some(DefeatChoice {
            revision: self.revision,
            defeated,
            refusal,
        })
    }

    /// Which challengers, a Goal and a Solution, may challenge `at`: the node
    /// with that SACM id, or with `line` the line from one node to another of
    /// the relationship with that id (W29, W30). `None` when nothing is open.
    pub fn challenge_choices(&self, at: &str, line: Option<(&str, &str)>) -> Option<AddChoices> {
        let open = self.open.as_ref()?;
        let choices =
            commands::challenge_choices(open.session.document(), &open.view, challenged(at, line))
                .into_iter()
                .filter_map(|choice| {
                    Some(AddChoice {
                        kind: convert::element_kind(choice.kind)?,
                        refusal: choice.refusal.map(|refusal| refusal.code().to_owned()),
                        develops: false,
                        // A challenge joins no premise.
                        described: Vec::new(),
                        held: None,
                    })
                })
                .collect();
        Some(AddChoices {
            revision: self.revision,
            choices,
        })
    }

    /// The ACPs the line from `from` to `to` of `relationship` may take
    /// (W33), and the identifier the next one takes. `None` when nothing is
    /// open.
    pub fn acp_choices(&self, relationship: &str, from: &str, to: &str) -> Option<AcpChoices> {
        let open = self.open.as_ref()?;
        let line = commands::Line {
            relationship,
            from,
            to,
        };
        let answer = commands::acp_choices(open.session.document(), &open.view, line);
        Some(AcpChoices {
            revision: self.revision,
            identifier: answer.identifier,
            choices: answer
                .choices
                .into_iter()
                .map(|(kind, refusal)| AcpChoice {
                    kind: match kind {
                        commands::AcpKind::Description => AcpKind::Description,
                        commands::AcpKind::LocalGoal => AcpKind::LocalGoal,
                        commands::AcpKind::Argument => AcpKind::Argument,
                    },
                    refusal: refusal.map(|refusal| refusal.code().to_owned()),
                })
                .collect(),
            goals: answer
                .goals
                .into_iter()
                .map(|goal| AcpGoal {
                    claim: goal.claim,
                    label: goal.label,
                    references: citers(open.session.document(), &open.view, &goal.references),
                    refusal: goal.refusal.map(|refusal| refusal.code().to_owned()),
                })
                .collect(),
        })
    }

    /// The balls the line from `from` to `to` of `relationship` may carry
    /// (W55): none, a solid ball and a hollow ball, each with why it cannot
    /// be chosen. `None` when nothing is open.
    pub fn multiplicity_choices(
        &self,
        relationship: &str,
        from: &str,
        to: &str,
    ) -> Option<contract::MultiplicityChoices> {
        let open = self.open.as_ref()?;
        let view = &open.view;
        let line = commands::Line {
            relationship,
            from,
            to,
        };
        let identifier = view
            .nodes
            .iter()
            .find(|node| node.id == to)
            .map_or_else(|| to.to_owned(), |node| node.identifier.clone());
        // G5-Q1: a choice is named by the Goal above it.
        let into_choice = view
            .nodes
            .iter()
            .any(|node| node.id == to && node.kind == view::NodeKind::Choice)
            .then(|| {
                view.nodes
                    .iter()
                    .find(|node| node.id == from)
                    .map_or_else(|| from.to_owned(), |node| node.identifier.clone())
            });
        let code = |refusal: commands::Refusal| refusal.code().to_owned();
        let choice = |kind: Option<view::MultiplicityKind>, refusal: Option<String>| {
            contract::MultiplicityChoice {
                kind: kind.map(convert::multiplicity_kind),
                refusal,
            }
        };
        Some(match commands::balls(open.session.document(), view, line) {
            Ok(balls) => contract::MultiplicityChoices {
                revision: self.revision,
                element: balls.element,
                identifier,
                current: balls.current.map(convert::multiplicity_kind),
                choices: balls
                    .choices
                    .into_iter()
                    .map(|(kind, refusal)| choice(kind, refusal.map(code)))
                    .collect(),
                marks: balls.marks,
                labelled: balls.labelled,
                removable: balls.removable,
                choice: into_choice,
                unmarks: balls.unmarks,
            },
            // No ball at all: each says why.
            Err(refusal) => contract::MultiplicityChoices {
                revision: self.revision,
                element: to.to_owned(),
                identifier,
                current: view
                    .edges
                    .iter()
                    .find(|edge| {
                        edge.relationship == relationship && edge.from == from && edge.to == to
                    })
                    .and_then(|edge| edge.multiplicity.as_ref())
                    .map(|ball| convert::multiplicity_kind(ball.kind)),
                choices: commands::BALLS
                    .iter()
                    .map(|kind| choice(*kind, Some(code(refusal))))
                    .collect(),
                marks: false,
                labelled: false,
                removable: false,
                choice: into_choice,
                unmarks: false,
            },
        })
    }

    /// Why the node `id` cannot take an ACP (W33): `AF-EDIT-030` for a
    /// Solution or a Context, which comes with SACM 2.4; `AF-EDIT-029` for
    /// another kind. `None` when nothing is open.
    pub fn acp_node_refusal(&self, id: &str) -> Option<String> {
        let open = self.open.as_ref()?;
        Some(commands::acp_node_refusal(&open.view, id).code().to_owned())
    }

    /// What removing the node with SACM id `id` would delete, for the
    /// interface to show before it is made. `None` when nothing is open.
    pub fn removal(&self, id: &str) -> Option<Removal> {
        let open = self.open.as_ref()?;
        let view = &open.view;
        let document = open.session.document();
        // #940: the line a declaration refuses it for.
        let (removal, held) = commands::held_by(|| commands::removal(document, view, id));
        let held = convert::held_line(document, view, held);
        // MX16: the modules whose emptied interface goes with it, which
        // then share everything again, by their identifiers (MX5).
        let shared_again: Vec<String> = removal
            .as_ref()
            .map(|removal| shared_again(document, &removal.interfaces))
            .unwrap_or_default();
        // #929: the lines that keep a description, by the node each
        // supports.
        let described: Vec<String> = removal
            .as_ref()
            .map(|removal| DescribedNames::default().of(document, view, &removal.described))
            .unwrap_or_default();
        // V16: the references that stand for a goal more (#1827).
        let references = removal
            .as_ref()
            .map(|removal| citers(document, view, &removal.references))
            .unwrap_or_default();
        let (nodes, acps, publications, refusal) = match removal {
            Ok(removal) => (
                {
                    let listed = Listed::of(view);
                    removal
                        .nodes
                        .iter()
                        .filter_map(|id| listed.node(id))
                        .collect()
                },
                // The ACPs it takes, by their labels.
                removal
                    .acps
                    .iter()
                    .filter_map(|(relationship, claim)| {
                        view.acps
                            .iter()
                            .find(|acp| acp.relationship == *relationship && acp.claim == *claim)
                    })
                    .map(|acp| acp.label.clone())
                    .collect(),
                // MX16: the citations in interfaces that go with what they
                // publish, by its identifier and the interface's (MX5).
                removal
                    .publications
                    .iter()
                    .filter_map(|(element, citation)| {
                        let interface = document.get(citation)?.parent()?;
                        Some(contract::RemovalPublication {
                            citation: citation.clone(),
                            element: element.clone(),
                            identifier: view
                                .nodes
                                .iter()
                                .find(|node| node.id == *element)
                                .map_or_else(|| element.clone(), |node| node.identifier.clone()),
                            interface: view::module_identifier(document, interface.id().as_str())
                                .unwrap_or_else(|| interface.id().as_str().to_owned()),
                        })
                    })
                    .collect(),
                None,
            ),
            Err(refusal) => (
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Some(refusal.code().to_owned()),
            ),
        };
        // W63: the away elements that refuse it, by their identifier and
        // the module they are in, which is not the cited element's.
        let cited_by = if refusal.as_deref() == Some(commands::Refusal::CitedByAway.code()) {
            citers(
                document,
                view,
                &commands::removal_citers(document, view, id),
            )
        } else {
            Vec::new()
        };
        Some(Removal {
            revision: self.revision,
            nodes,
            acps,
            refusal,
            cited_by,
            publications,
            shared_again,
            described,
            references,
            held,
        })
    }

    /// The away goal, solution, context, assumption and justification the
    /// add menu offers
    /// under the node `parent`, and the elements of other modules each may
    /// cite (W60, W61). `None` when nothing is open.
    pub fn away_choices(&self, parent: &str) -> Option<contract::AwayChoices> {
        let open = self.open.as_ref()?;
        let view = &open.view;
        let document = open.session.document();
        // With the modules of the linked files read beside this file's
        // (module files plan SF4).
        let linked = open.linked.linked();
        let choices = commands::away_choices_linked(document, view, &linked, parent);
        let code =
            |refusal: Option<commands::Refusal>| refusal.map(|refusal| refusal.code().to_owned());
        let mut names = DescribedNames::default();
        Some(contract::AwayChoices {
            revision: self.revision,
            kinds: choices
                .kinds
                .iter()
                .filter_map(|choice| {
                    Some(contract::AwayChoice {
                        kind: convert::element_kind(choice.kind)?,
                        refusal: code(choice.refusal),
                        context_refusal: code(choice.context_refusal),
                        // An away goal under a Strategy joins its inference (#944).
                        described: names.of(document, view, &choice.described),
                    })
                })
                .collect(),
            modules: choices
                .modules
                .into_iter()
                .map(|module| contract::AwayModule {
                    elements: module
                        .elements
                        .iter()
                        .filter_map(|id| {
                            // An element of a linked file as its own view
                            // draws it, by its qualified id (SF4).
                            let (nodes, local) = match linked.qualified(id) {
                                Some((_, read, local)) if module.file.is_some() => {
                                    (&read.view.nodes, local)
                                }
                                _ => (&view.nodes, id.as_str()),
                            };
                            let node = nodes.iter().find(|node| node.id == local)?;
                            Some((id, node))
                        })
                        .map(|(id, node)| contract::AwayCandidate {
                            id: id.clone(),
                            kind: convert::node_kind(node.kind),
                            identifier: node.identifier.clone(),
                            name: node.name.clone(),
                            statement: node.statement.clone(),
                            name_language: node.name_language.clone(),
                            statement_language: node.statement_language.clone(),
                            refusal: code(module.one_join.get(id).and_then(|joins| joins.refusal)),
                            context_refusal: code(
                                module
                                    .one_join
                                    .get(id)
                                    .and_then(|joins| joins.context_refusal),
                            ),
                        })
                        .collect(),
                    id: module.package,
                    identifier: module.identifier,
                    interface: module.interface,
                    reference_refusal: code(module.reference.refusal),
                    reference_context_refusal: code(module.reference.context_refusal),
                    holds_modules: module.holds_modules,
                    file: module.file,
                })
                .collect(),
            reference: contract::ReferenceChoice {
                refusal: code(choices.reference.refusal),
                context_refusal: code(choices.reference.context_refusal),
            },
        })
    }

    /// What removing the ACP that `relationship` carries for the Claim
    /// `claim` would delete (W35), for the interface to show before it is
    /// made. `None` when nothing is open.
    pub fn acp_removal(&self, relationship: &str, claim: &str) -> Option<AcpRemoval> {
        let open = self.open.as_ref()?;
        let view = &open.view;
        let document = open.session.document();
        let label = view
            .acps
            .iter()
            .find(|acp| acp.relationship == relationship && acp.claim == claim)
            .map(|acp| acp.label.clone())
            .unwrap_or_default();
        let removal = match commands::acp_removal(document, view, relationship, claim) {
            Ok(removal) => removal,
            Err(refusal) => {
                return Some(AcpRemoval {
                    revision: self.revision,
                    label,
                    description: None,
                    argument: None,
                    references: Vec::new(),
                    refusal: Some(refusal.code().to_owned()),
                });
            }
        };
        let listed = Listed::of(view);
        Some(AcpRemoval {
            revision: self.revision,
            label,
            references: citers(document, view, &removal.references),
            description: removal.description.and_then(|id| listed.node(id.as_str())),
            argument: removal.argument.map(|argument| ConfidenceArgument {
                name: argument
                    .package
                    .as_deref()
                    .and_then(|package| document.get(package))
                    .and_then(|package| package.name())
                    .and_then(|name| name.content())
                    .filter(|name| !name.trim().is_empty())
                    .map(str::to_owned),
                nodes: argument
                    .nodes
                    .iter()
                    .filter_map(|id| listed.node(id))
                    .collect(),
                held: convert::held_line(document, view, argument.held),
                refusal: argument.refusal.map(|refusal| refusal.code().to_owned()),
                package: argument.package,
            }),
            refusal: None,
        })
    }

    /// Where the node with SACM id `id` may be moved, for the interface to
    /// show while the user chooses. `None` when nothing is open.
    pub fn move_targets(&self, id: &str) -> Option<MoveTargets> {
        let open = self.open.as_ref()?;
        let document = open.session.document();
        let code = |refusal: commands::Refusal| refusal.code().to_owned();
        // Every place may name the same relationship: each is named once.
        let mut names = DescribedNames::default();
        let (refusal, canvas, canvas_ball, canvas_described, canvas_held, nodes, lines) =
            match commands::move_targets(document, &open.view, id) {
                Ok(targets) => (
                    None,
                    targets.canvas.map(code),
                    targets.canvas_ball.map(convert::ball_gone),
                    names.of(document, &open.view, &targets.canvas_described),
                    convert::held_line(document, &open.view, targets.canvas_held),
                    targets
                        .nodes
                        .into_iter()
                        .map(|target| MoveTarget {
                            described: names.of(document, &open.view, &target.described),
                            held: convert::held_line(document, &open.view, target.held),
                            id: target.node,
                            refusal: target.refusal.map(code),
                            develops: target.develops,
                        })
                        .collect(),
                    targets
                        .lines
                        .into_iter()
                        .map(|line| contract::MoveLine {
                            relationship: line.relationship,
                            from: line.from,
                            to: line.to,
                            refusal: line.refusal.map(code),
                        })
                        .collect(),
                ),
                Err(refusal) => (
                    Some(code(refusal)),
                    None,
                    None,
                    Vec::new(),
                    None,
                    Vec::new(),
                    Vec::new(),
                ),
            };
        Some(MoveTargets {
            revision: self.revision,
            id: id.to_owned(),
            refusal,
            canvas,
            canvas_ball,
            canvas_described,
            canvas_held,
            nodes,
            lines,
        })
    }

    /// Which modules the node with SACM id `id` may be moved into, with
    /// what is under it only through it (W105, #1359), for Move to
    /// Module…'s dialog. `None` when nothing is open.
    pub fn module_targets(&self, id: &str) -> Option<contract::ModuleTargets> {
        let open = self.open.as_ref()?;
        let document = open.session.document();
        let code = |refusal: commands::Refusal| refusal.code().to_owned();
        Some(match commands::module_targets(document, &open.view, id) {
            Ok(targets) => contract::ModuleTargets {
                revision: self.revision,
                id: id.to_owned(),
                refusal: None,
                from: Some(targets.from),
                nodes: targets.nodes,
                modules: targets
                    .modules
                    .into_iter()
                    .map(|module| contract::ModuleTarget {
                        package: module.package,
                        identifier: module.identifier,
                        refusal: module.refusal.map(code),
                        away: module.away,
                        reference: module.reference,
                        unpublished: citers(document, &open.view, &module.unpublished),
                    })
                    .collect(),
            },
            Err(refusal) => contract::ModuleTargets {
                revision: self.revision,
                id: id.to_owned(),
                refusal: Some(code(refusal)),
                from: None,
                nodes: Vec::new(),
                modules: Vec::new(),
            },
        })
    }

    /// Where the node with SACM id `id` may be given another parent, or its
    /// first (W47 to W50), for the interface to show while the user chooses.
    /// `None` when nothing is open.
    pub fn connect_targets(&self, id: &str) -> Option<contract::ConnectTargets> {
        let open = self.open.as_ref()?;
        let answer = commands::connect_targets(open.session.document(), &open.view, id);
        Some(self.connect_answer(open, id, answer))
    }

    /// What may be connected under the node with SACM id `parent`, from the
    /// parent (W96, #1324): every node of the view, an element of another
    /// module by an away element citing it. `None` when nothing is open.
    pub fn connect_children(&self, parent: &str) -> Option<contract::ConnectTargets> {
        let open = self.open.as_ref()?;
        let answer = commands::connect_children(open.session.document(), &open.view, parent);
        Some(self.connect_answer(open, parent, answer))
    }

    fn connect_answer(
        &self,
        open: &Open,
        id: &str,
        answer: Result<commands::ConnectTargets, commands::Refusal>,
    ) -> contract::ConnectTargets {
        let code = |refusal: commands::Refusal| refusal.code().to_owned();
        let document = open.session.document();
        let mut names = DescribedNames::default();
        // The module of each node the list offers, its identifier found
        // once per module (MX5, H4).
        let mut modules: std::collections::HashMap<String, Option<String>> =
            std::collections::HashMap::new();
        let mut module_of = |node: &str| {
            let package = af_gsn::view::argument_package_of(document, node)?;
            modules
                .entry(package)
                .or_insert_with_key(|package| af_gsn::view::module_identifier(document, package))
                .clone()
        };
        let (refusal, nodes) = match answer {
            Ok(targets) => (
                None,
                targets
                    .nodes
                    .into_iter()
                    .map(|target| contract::ConnectTarget {
                        module: if target.refusal.is_none() {
                            module_of(&target.node)
                        } else {
                            None
                        },
                        described: names.of(document, &open.view, &target.described),
                        held: convert::held_line(document, &open.view, target.held),
                        id: target.node,
                        refusal: target.refusal.map(code),
                        develops: target.develops,
                        support: target.support,
                        context: target.context,
                        reuses: target.reuses,
                        cites: target.cites,
                    })
                    .collect(),
            ),
            Err(refusal) => (Some(code(refusal)), Vec::new()),
        };
        contract::ConnectTargets {
            revision: self.revision,
            id: id.to_owned(),
            refusal,
            nodes,
        }
    }

    /// What removing the line from `from` to `to` of `relationship` would
    /// take with it, or why it cannot be removed (W37); `None` when nothing
    /// is open.
    pub fn line_removal(&self, relationship: &str, from: &str, to: &str) -> Option<LineRemoval> {
        let open = self.open.as_ref()?;
        let view = &open.view;
        let line = commands::Line {
            relationship,
            from,
            to,
        };
        // #940: the line's own declaration, when that refuses it.
        let (removal, held) =
            commands::held_by(|| commands::line_removal(open.session.document(), view, line));
        let held = convert::held_line(open.session.document(), view, held);
        let (acps, references, ball, refusal) = match removal {
            Ok(removal) => (
                removal
                    .acps
                    .iter()
                    .filter_map(|(relationship, claim)| {
                        view.acps
                            .iter()
                            .find(|acp| acp.relationship == *relationship && acp.claim == *claim)
                    })
                    .map(|acp| acp.label.clone())
                    .collect(),
                citers(open.session.document(), view, &removal.references),
                removal.ball.map(convert::ball_gone),
                None,
            ),
            Err(refusal) => (
                Vec::new(),
                Vec::new(),
                None,
                Some(refusal.code().to_owned()),
            ),
        };
        Some(LineRemoval {
            references,
            revision: self.revision,
            acps,
            refusal,
            ball,
            held,
        })
    }
}
