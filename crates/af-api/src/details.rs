//! What the core says of one element, one relationship, and the packages.

use crate::contract::{
    self, ElementDetails, ModuleLine, ModuleLineEnd, Package, RelationshipDetails, RelationshipEnd,
};
use crate::editing::codes;
use crate::exporting::copy_view;
use crate::texts::citers;
use crate::{Core, convert, count, gsn_metamodel};
use af_gsn::{commands, view};
use sacm::model::{AbstractClass, Document};

impl Core {
    /// What the details panel shows for the node with SACM id `id`: a node
    /// of the case's view, or of a pattern's copy, read from the pattern's
    /// view and read only (TP14), every edit of it refused with
    /// `AF-EDIT-103` and no review offered.
    pub fn element(&self, id: &str) -> Option<ElementDetails> {
        let mut details = self.element_details(id)?;
        // GF-1 (GM5): a GSN Metamodel file is opened read only, so every
        // edit of every element is refused with AF-EDIT-126, as each
        // command is.
        if self.open.as_ref().is_some_and(|open| open.read_only) {
            let code = || Some(gsn_metamodel::EDIT_READ_ONLY.to_owned());
            details.undeveloped_refusal = code();
            details.uninstantiated_refusal = code();
            details.multiplicity_label_refusal = code();
            details.choice_refusal = code();
            details.choice_removal_refusal = code();
            details.choice_label_refusal = code();
            details.participant_refusal = code();
            details.descriptions_refusal = code();
            details.edit_refusal = code();
            details.term_context_refusal = code();
            details.supported_by_contract_refusal = code();
            details.public_refusal = code();
        }
        Some(details)
    }

    fn element_details(&self, id: &str) -> Option<ElementDetails> {
        let open = self.open.as_ref()?;
        let copy_view = copy_view(open.session.document(), id, &open.reads);
        let read_only = copy_view.is_some();
        let view = copy_view.as_ref().unwrap_or(&open.view);
        // What refuses each edit: for a node of the copy, that it is the
        // copy's (AF-EDIT-103), whatever else would.
        let refused = |refusal: Option<commands::Refusal>| {
            if read_only {
                Some(commands::Refusal::InPatternPackage)
            } else {
                refusal
            }
        };
        // A node, or a confidence Claim an ACP shows (R17).
        let described = view.descriptions.iter().find(|node| node.id == id);
        let node = view.nodes.iter().find(|node| node.id == id).or(described)?;
        // The ball on the line into it (R18).
        let ball = view
            .edges
            .iter()
            .find_map(|edge| edge.multiplicity.as_ref().filter(|_| edge.to == id));
        // W67: why its public mark cannot be changed. An ACP's description
        // is no node, so not published.
        let public_refusal = refused(if described.is_some() {
            Some(commands::Refusal::NotANode)
        } else {
            commands::public_change(open.session.document(), view, id, !node.public).err()
        });
        // A11: the ACPs whose confidence argument it is part of, labelled
        // as the whole case draws them.
        let confidence_for = view
            .confidence
            .iter()
            .find(|entry| entry.id == id)
            .map(|entry| {
                entry
                    .acps
                    .iter()
                    .filter_map(|(relationship, claim)| {
                        view.acps
                            .iter()
                            .find(|acp| &acp.relationship == relationship && &acp.claim == claim)
                            .map(|acp| acp.label.clone())
                    })
                    .collect()
            })
            .unwrap_or_default();
        let texts_of = node.away.as_ref().map_or(id, |away| away.cites.as_str());
        Some(ElementDetails {
            package: view::argument_package_of(open.session.document(), id),
            acp_description: described.is_some(),
            confidence_for,
            id: node.id.clone(),
            kind: convert::node_kind(node.kind),
            undeveloped: node.undeveloped,
            undeveloped_refusal: refused(
                commands::undeveloped_change(open.session.document(), view, id, !node.undeveloped)
                    .err(),
            )
            .map(|refusal| refusal.code().to_owned()),
            supported_by_contract: node.supported_by_contract,
            supported_by_contract_refusal: refused(if described.is_some() {
                Some(commands::Refusal::NotANode)
            } else {
                commands::supported_by_contract_change(
                    open.session.document(),
                    view,
                    id,
                    !node.supported_by_contract,
                )
                .err()
            })
            .map(|refusal| refusal.code().to_owned()),
            uninstantiated: node.uninstantiated,
            // W91, decision 3 of #1188: a choice's mark is its ball's; its
            // own menu never offers it, which the command allows only as
            // AF-GSN-012's repair of a ball on a choice not marked.
            uninstantiated_refusal: refused(if node.kind == view::NodeKind::Choice {
                Some(commands::Refusal::AtChoice)
            } else {
                commands::uninstantiated_change(
                    open.session.document(),
                    view,
                    id,
                    !node.uninstantiated,
                )
                .err()
            })
            .map(|refusal| refusal.code().to_owned()),
            multiplicity: ball.map(|ball| convert::multiplicity_kind(ball.kind)),
            multiplicity_label: ball.and_then(|ball| ball.label.clone()),
            multiplicity_label_refusal: refused(
                commands::label_settable(open.session.document(), view, id).err(),
            )
            .map(|refusal| refusal.code().to_owned()),
            choice_refusal: refused(if described.is_some() {
                Some(commands::Refusal::NotANode)
            } else {
                commands::choice_addable(open.session.document(), view, id).err()
            })
            .map(|refusal| refusal.code().to_owned()),
            choice_removal_refusal: (node.kind == view::NodeKind::Choice)
                .then(|| {
                    refused(commands::choice_removable(open.session.document(), view, id).err())
                })
                .flatten()
                .map(|refusal| refusal.code().to_owned()),
            choice_bound: (node.kind == view::NodeKind::Choice)
                .then(|| {
                    let element = open.session.document().get(id)?;
                    let values = view::choice_label_values(element);
                    view::choice_label_bound(values.iter().map(String::as_str))
                })
                .flatten(),
            choice_label_refusal: (node.kind == view::NodeKind::Choice)
                .then(|| {
                    refused(
                        (!af_gsn::pattern::is_pattern(open.session.document()))
                            .then_some(commands::Refusal::PatternOnly),
                    )
                })
                .flatten()
                .map(|refusal| refusal.code().to_owned()),
            participant: af_gsn::pattern::participant(open.session.document(), id, &open.reads),
            instance: af_gsn::pattern::instance_of(open.session.document(), id, &open.reads).map(
                |instance| contract::ElementInstance {
                    package: instance.package,
                    name: instance.name,
                    identifier: instance.identifier,
                    version: instance.version,
                    element: instance.element,
                    element_identifier: instance.element_identifier,
                },
            ),
            participant_refusal: refused(if described.is_some() {
                Some(commands::Refusal::NotANode)
            } else if node.kind == view::NodeKind::Choice {
                // A choice takes its label alone (W84).
                Some(commands::Refusal::AtChoice)
            } else {
                commands::description_refusal(open.session.document())
            })
            .map(|refusal| refusal.code().to_owned()),
            edit_refusal: refused(None).map(|refusal| refusal.code().to_owned()),
            supported: view
                .edges
                .iter()
                .any(|edge| edge.kind == view::EdgeKind::SupportedBy && edge.from == id),
            identifier: node.identifier.clone(),
            name: node
                .name
                .clone()
                .filter(|_| !node.term.as_ref().is_some_and(|term| term.name)),
            statement: node
                .statement
                .clone()
                .filter(|_| !node.term.as_ref().is_some_and(|term| term.statement)),
            // An away element's texts are the cited element's (W62).
            name_language: convert::name_language(open.session.document().get(texts_of)),
            statement_texts: convert::lang_text(
                open.session.document(),
                &commands::text_values(
                    open.session.document(),
                    texts_of,
                    commands::TextField::Statement,
                ),
                &open.reads,
            ),
            // An away element's are the cited element's (W62), shown read
            // only (#1364).
            further_descriptions: commands::further_descriptions(open.session.document(), texts_of)
                .iter()
                .map(|values| convert::lang_text(open.session.document(), values, &open.reads))
                .collect(),
            further_description_keys: commands::further_description_ids(
                open.session.document(),
                texts_of,
            ),
            descriptions_refusal: refused(commands::descriptions_refusal(
                open.session.document(),
                view,
                id,
            ))
            .map(|refusal| refusal.code().to_owned()),
            participant_texts: convert::lang_text(
                open.session.document(),
                &commands::text_values(
                    open.session.document(),
                    id,
                    commands::TextField::Participant,
                ),
                &open.reads,
            ),
            multiplicity_label_texts: convert::lang_text(
                open.session.document(),
                &commands::text_values(
                    open.session.document(),
                    id,
                    commands::TextField::MultiplicityLabel,
                ),
                &open.reads,
            ),
            codes: codes(view, id),
            term: node.term.as_ref().and_then(|of| {
                let document = open.session.document();
                let term = af_terms::term(document, document.get(&of.term)?, &open.reads)?;
                Some(contract::ElementTerm {
                    definition_texts: convert::lang_text(
                        document,
                        &convert::description_values(document.get(&of.term)),
                        &open.reads,
                    ),
                    name: term.label().to_owned(),
                    // Its label is its name's, or, with none, its text's,
                    // which is in no language (L8, #1307).
                    name_language: if term
                        .name
                        .as_deref()
                        .is_none_or(|name| name.trim().is_empty())
                    {
                        Some(af_terms::text::NO_LANGUAGE.to_owned())
                    } else {
                        convert::name_language(document.get(&term.id))
                    },
                    id: term.id,
                    definition: term.definition,
                })
            }),
            term_context_refusal: refused(commands::term_context_refusal(
                open.session.document(),
                view,
                id,
            ))
            .map(|refusal| refusal.code().to_owned()),
            term_contexts: commands::term_contexts(view, id)
                .into_iter()
                .filter_map(|context| {
                    Some(contract::TermContextOf {
                        term: context.term.as_ref()?.term.clone(),
                        context: context.id.clone(),
                        identifier: context.identifier.clone(),
                    })
                })
                .collect(),
            // Its role, an ACP's description's too (V14), and the profile the catalogue gives it (SG3, SG5). A node of a
            // pattern's copy is not reviewed: the copy is read only (TP14).
            sccg: af_review::reviewed(view, id)
                .filter(|_| !read_only)
                .and_then(|drawn| af_sccg::role(view, drawn))
                .map(|role| contract::ElementSccg {
                    role: role.as_str().to_owned(),
                    profile: af_sccg::built_in()
                        .ok()
                        .and_then(|catalogue| af_sccg::profile_of(catalogue, role))
                        .map(|profile| profile.id.clone()),
                }),
            counter: view
                .edges
                .iter()
                .any(|edge| edge.kind == view::EdgeKind::Challenge && edge.from == id),
            away: node.away.as_ref().map(|away| contract::ElementAway {
                cites: away.cites.clone(),
                module: away.module_name.clone(),
                package: away.package.clone(),
                file: away.file.clone(),
            }),
            reference: node
                .reference
                .as_ref()
                .map(|reference| contract::ElementReference {
                    names: reference.names.clone(),
                    identifier: reference.identifier.clone(),
                    opens: reference.opens,
                    goals: view::referenced_goals(open.session.document(), view, &reference.names)
                        .into_iter()
                        .map(str::to_owned)
                        .collect(),
                }),
            public: node.public,
            public_refusal: public_refusal.map(|refusal| refusal.code().to_owned()),
            public_cited_by: if public_refusal == Some(commands::Refusal::PublicCitedByAway) {
                citers(
                    open.session.document(),
                    view,
                    &commands::public_citers(open.session.document(), view, id),
                )
            } else {
                Vec::new()
            },
            // MX16: what changing the mark does to its module, worked out
            // only when it can change.
            public_narrowing: if public_refusal.is_some() || node.public {
                None
            } else {
                let document = open.session.document();
                commands::public_narrowing(document, view, id).map(|narrowing| {
                    contract::PublicNarrowing {
                        module: view::module_identifier(document, &narrowing.package)
                            .unwrap_or(narrowing.package),
                        affected: citers(document, view, &narrowing.affected),
                        references: citers(document, view, &narrowing.references),
                    }
                })
            },
            public_widening: if public_refusal.is_some() || !node.public {
                None
            } else {
                // The element's own module, whose interface goes when an
                // outer module's promotion goes too.
                let document = open.session.document();
                let own = view::argument_package_of(document, id);
                let modules: Vec<String> = commands::public_widening(document, view, id)
                    .iter()
                    .filter_map(|interface| document.get(interface.as_str())?.implements())
                    .map(|package| package.as_str().to_owned())
                    .collect();
                modules
                    .iter()
                    .find(|package| Some(*package) == own.as_ref())
                    .or_else(|| modules.first())
                    .map(|package| {
                        view::module_identifier(document, package)
                            .unwrap_or_else(|| package.clone())
                    })
            },
            public_in: if described.is_some() {
                Vec::new()
            } else {
                public_in(open.session.document(), view, id, read_only)
            },
        })
    }

    /// What the details panel shows for the relationship with SACM id `id`,
    /// or `None` when the diagram draws no edge for it.
    pub fn relationship(&self, id: &str) -> Option<RelationshipDetails> {
        let open = self.open.as_ref()?;
        // A line of a pattern's copy is drawn in the pattern's view (TP14).
        let copy_view = copy_view(open.session.document(), id, &open.reads);
        let view = copy_view.as_ref().unwrap_or(&open.view);
        let edge = view.edges.iter().find(|edge| edge.relationship == id)?;
        let document = open.session.document();
        let element = document
            .elements()
            .find(|element| element.id().as_str() == id)?;
        // #940: shown in its properties, where it is cleared (W89).
        let declared = commands::line_declaration(document, id);
        let end = |id: &str| {
            let node = view.nodes.iter().find(|node| node.id == id);
            RelationshipEnd {
                id: id.to_owned(),
                identifier: node.map(view::Node::shown_identifier),
                node: node.map(|node| convert::node_kind(node.kind)),
                relationship: view.edges.iter().any(|edge| edge.relationship == id),
            }
        };
        // A source named twice is one end, as it is one edge.
        let mut sources: Vec<RelationshipEnd> = Vec::new();
        for source in element.sources() {
            if !sources.iter().any(|known| known.id == source.as_str()) {
                sources.push(end(source.as_str()));
            }
        }
        let mut target = element.target().map(|target| end(target.as_str()));
        let mut other_targets = Vec::new();
        // GF-1: a GSN Metamodel line left as read runs from the conclusion
        // to the premise, so its ends are told the other way round: each
        // source a conclusion, told as a target, and the target the premise.
        if af_gsn::metamodel::in_gsn_direction(document, element) {
            let premise = target.take();
            let mut conclusions = std::mem::take(&mut sources).into_iter();
            target = conclusions.next();
            other_targets = conclusions.collect();
            sources.extend(premise);
        }
        Some(RelationshipDetails {
            id: id.to_owned(),
            class: element.kind().name().to_owned(),
            kind: convert::edge_kind(edge.kind),
            name: element
                .name()
                .and_then(|name| name.content())
                .map(str::to_owned),
            target,
            other_targets,
            sources,
            reasoning: element.reasoning().map(|reasoning| end(reasoning.as_str())),
            codes: codes(view, id),
            declaration: declared.and_then(|(declared, _)| convert::declaration(declared)),
            replaced: declared
                .and_then(|(_, replaced)| replaced)
                .and_then(convert::declaration),
            is_abstract: element.is_abstract(),
            cited: element.is_citation(),
            description_texts: convert::lang_text(
                document,
                &commands::text_values(document, id, commands::TextField::Statement),
                &open.reads,
            ),
            // Written on the case's view, as its declaration is cleared.
            description_refusal: if open.read_only {
                Some(gsn_metamodel::EDIT_READ_ONLY.to_owned())
            } else {
                (!commands::draws_line(&open.view, id))
                    .then(|| commands::Refusal::NotANode.code().to_owned())
            },
            // Cleared on the case's view: a line of a pattern's copy is not;
            // nor any line of a file open read-only (GF-1).
            clear_refusal: if open.read_only {
                Some(gsn_metamodel::EDIT_READ_ONLY.to_owned())
            } else {
                commands::declaration_change(document, &open.view, id)
                    .err()
                    .map(|refusal| refusal.code().to_owned())
            },
        })
    }

    /// What the details panel shows for the line `id` of the architecture
    /// view shown (#1684): the two modules, what runs each way (CA10) and
    /// the interfaces it goes through (CA11), derived as the view is.
    /// `None` for any other id, and while an argument view is shown.
    pub fn module_line(&self, id: &str) -> Option<ModuleLine> {
        let open = self.open.as_ref().filter(|open| open.architecture)?;
        let shown = af_gsn::architecture::architecture(
            open.session.document(),
            &open.view,
            open.package.as_deref(),
            &self.language,
        )?;
        let link = shown.links.iter().find(|link| link.id == id)?;
        let end = |id: &str, connectors: &[af_gsn::architecture::Connector]| {
            let symbol = shown.symbols.iter().find(|symbol| symbol.id == id)?;
            Some(ModuleLineEnd {
                id: id.to_owned(),
                identifier: symbol.identifier.clone(),
                interfaces: connectors
                    .iter()
                    .map(|connector| connector.identifier.clone())
                    .collect(),
            })
        };
        Some(ModuleLine {
            id: link.id.clone(),
            from: end(&link.from, &link.at_from)?,
            to: end(&link.to, &link.at_to)?,
            forward: convert::module_relation(link.forward)?,
            backward: convert::module_relation(link.backward),
        })
    }

    /// The packages of the open file, depth first in document order, for the
    /// Case Explorer. Empty when nothing is open.
    pub fn packages(&self) -> Vec<Package> {
        let Some(open) = self.open.as_ref() else {
            return Vec::new();
        };
        let mut packages = Vec::new();
        // A11: derived from the ACPs of the whole case.
        let confidence: std::collections::HashSet<String> =
            view::confidence_modules(open.session.document(), &open.view)
                .into_iter()
                .collect();
        // CA9: the modules the whole case's architecture view draws (#1304).
        let case_modules: std::collections::HashSet<String> =
            af_gsn::architecture::case_modules(open.session.document())
                .into_iter()
                .collect();
        let mut stack: Vec<(sacm::model::SacmElement<'_>, u32)> = open
            .session
            .document()
            .roots()
            .filter(|root| root.kind().is_package())
            .map(|root| (root, 1))
            .collect();
        stack.reverse();
        while let Some((element, level)) = stack.pop() {
            let held = element
                .children()
                .filter(|child| !child.kind().is_a(AbstractClass::UtilityElement))
                .count();
            // TP14: a pattern package and what it holds are read only; the
            // pattern package itself opens the pattern's diagram.
            let holder = af_terms::scope::pattern_package_of(open.session.document(), element);
            let pattern = holder.is_some();
            let copy = holder.is_some_and(|holder| holder.id() == element.id());
            // A file open read-only (GF-1): no package of it is changed.
            let read_only = || {
                if open.read_only {
                    Some(gsn_metamodel::EDIT_READ_ONLY.to_owned())
                } else {
                    pattern.then(|| commands::Refusal::InPatternPackage.code().to_owned())
                }
            };
            packages.push(Package {
                id: element.id().as_str().to_owned(),
                level,
                kind: element.kind().name().to_owned(),
                name: element
                    .name()
                    .and_then(|name| name.content())
                    .map(str::to_owned),
                name_language: convert::name_language(Some(element)),
                elements: count(held),
                removal_refusal: if copy {
                    // W82: the copy is removed whole, while no instance
                    // names it (T5).
                    commands::pattern_removal(open.session.document(), element.id().as_str())
                        .err()
                        .map(|refusal| refusal.code().to_owned())
                } else {
                    (element.kind() == sacm::model::ElementKind::ArgumentPackage
                        || view::is_contract_module(element))
                    .then(|| {
                        read_only().or_else(|| {
                            commands::module_removal(open.session.document(), element.id().as_str())
                                .err()
                                .map(|refusal| refusal.code().to_owned())
                        })
                    })
                    .flatten()
                },
                // MX21 (a): a module of modules opens its argument view
                // only when it has an argument; its architecture view
                // otherwise (CA9).
                opens: copy
                    || (!pattern
                        && (view::has_argument_view(element) || view::is_contract_module(element))),
                architecture: !pattern
                    && af_gsn::architecture::has_view(
                        open.session.document(),
                        element.id().as_str(),
                    ),
                holds_modules: view::holds_modules(element),
                confidence: confidence.contains(element.id().as_str()),
                inside_refusal: (element.kind() == sacm::model::ElementKind::ArgumentPackage)
                    .then(|| {
                        read_only().or_else(|| {
                            view::holds_argument(element)
                                .then(|| commands::Refusal::HoldsArgument.code().to_owned())
                        })
                    })
                    .flatten(),
                pattern,
                pattern_version: copy
                    .then(|| {
                        af_gsn::pattern::root_text(
                            open.session.document(),
                            element,
                            af_gsn::pattern::PatternTopic::Version,
                            &open.reads,
                        )
                    })
                    .flatten(),
                the_case: commands::is_the_case(element),
                // W102 (#1358): a module's, a contract module's or the
                // case's description, in each language it holds.
                description: commands::describable(open.session.document(), element).then(|| {
                    convert::lang_text(
                        open.session.document(),
                        &commands::package_description_values(
                            open.session.document(),
                            element.id().as_str(),
                        ),
                        &open.reads,
                    )
                }),
                case_module: case_modules.contains(element.id().as_str()),
                // #1309: an interface's row shows its module, its public
                // elements marked: a module with an argument view of the
                // case's own, no pattern's (TP14).
                implements: (!pattern
                    && element.kind() == sacm::model::ElementKind::ArgumentPackageInterface)
                    .then(|| element.implements())
                    .flatten()
                    .filter(|id| {
                        open.session
                            .document()
                            .get(id.as_str())
                            .is_some_and(view::has_argument_view)
                    })
                    .map(|id| id.as_str().to_owned()),
                publishes: if pattern {
                    Vec::new()
                } else {
                    af_gsn::interfaces::publishes(open.session.document(), element.id().as_str())
                },
            });
            let inner: Vec<_> = element
                .children()
                .filter(|child| child.kind().is_package())
                .collect();
            stack.extend(inner.into_iter().rev().map(|child| (child, level + 1)));
        }
        packages
    }
}

/// The modules the node `id` may be public in, when its own is held in
/// another (W107), each with what changing it there does. In a pattern's
/// copy (`read_only`) none can be changed (AF-EDIT-103).
fn public_in(
    document: &Document,
    view: &view::View,
    id: &str,
    read_only: bool,
) -> Vec<contract::PublicModule> {
    let modules = commands::public_modules(document, id);
    if modules.len() < 2 {
        return Vec::new();
    }
    let named = |package: &str| {
        view::module_identifier(document, package).unwrap_or_else(|| package.to_owned())
    };
    modules
        .iter()
        .map(|module| {
            let module = module.as_str();
            let public = commands::is_public_in(document, id, module);
            let plan = if read_only {
                Err(commands::Refusal::InPatternPackage)
            } else {
                commands::public_plan(document, view, id, !public, Some(module))
            };
            let refusal = plan.as_ref().err().copied();
            let plan = plan.ok().flatten();
            contract::PublicModule {
                module: module.to_owned(),
                identifier: named(module),
                public,
                refusal: refusal.map(|refusal| refusal.code().to_owned()),
                cited_by: if refusal == Some(commands::Refusal::PublicCitedByAway) {
                    citers(
                        document,
                        view,
                        &commands::public_citers_in(document, view, id, Some(module)),
                    )
                } else {
                    Vec::new()
                },
                narrowing: plan
                    .iter()
                    .flat_map(|plan| plan.narrowings(document, view))
                    .map(|narrowing| contract::PublicNarrowing {
                        module: named(&narrowing.package),
                        affected: citers(document, view, &narrowing.affected),
                        references: citers(document, view, &narrowing.references),
                    })
                    .collect(),
                widening: plan
                    .iter()
                    .flat_map(|plan| plan.emptied(document))
                    .filter_map(|interface| {
                        Some(named(
                            document.get(interface.as_str())?.implements()?.as_str(),
                        ))
                    })
                    .collect(),
                unpublished: plan
                    .iter()
                    .flat_map(|plan| citers(document, view, &plan.unpublishes(document, view)))
                    .collect(),
                with: plan
                    .iter()
                    .flat_map(|plan| &plan.with)
                    .filter_map(|with| view.nodes.iter().find(|node| node.id == *with))
                    .map(|node| node.identifier.clone())
                    .collect(),
            }
        })
        .collect()
}
