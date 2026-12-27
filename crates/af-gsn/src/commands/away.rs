//! An away goal, assumption, justification, solution or context added (W60
//! to W62 and W66 in `docs/standards/sacm-gsn-mapping.md`; M3 and M4 of the
//! modular plan, `docs/roadmap/modular-extension.md`, MX2 to MX9).
//!
//! [`away_choices`] answers, for a node, which away kinds can be added under
//! it and which elements of which other modules each may cite; [`add_away`]
//! adds one, as one `sacm::edit::batch`. What is added is an element of the
//! parent's argument package with `isCitation` and `citedElement` naming the
//! element chosen, and no text or identifier of its own (MX2, MX4, MX11): a
//! `Claim` declared `asCited` (MX3) for an away goal, assumption or
//! justification, which reads back by R19; an `ArtifactReference` for an
//! away solution or context, which has no declaration and reads back by R25.
//! Each is the away element of the kind the cited element is drawn as,
//! joined to the parent as W1, W3 and W4 to W7 join that kind.

use sacm::edit::{
    self, AddReference, BatchError, CreateArtifactReference, CreateAssertedContext,
    CreateAssertedEvidence, CreateAssertedInference, CreateClaim, DeleteElement,
    SetAssertionDeclaration, SetFlag, SetReferences,
};
use sacm::model::{
    AssertionDeclaration, Document, ElementId, ElementKind as SacmKind, Flag, Href, LangString,
    ReferenceEnd, SacmElement,
};

use std::collections::{HashMap, HashSet};

use super::contract_module::is_case_module;
use super::{AddError, Added, Parent, Plan, Refusal, Target, argument_package, plan};
use crate::ElementKind;
use crate::across::{Circles, Reached};
use crate::interfaces::{Interfaced, interface_citations};
use crate::view::{
    EdgeKind, Linked, LinkedDocument, Node, NodeKind, PLACEHOLDER_KEY, View, is_contract_module,
    module_identifier,
};

/// The kinds an away element repeats (MX7), in the order the add menu
/// lists them: GSN v3 Table 1:4-1's, which is the order of the kinds it
/// adds of its own.
pub const AWAY_KINDS: [ElementKind; 5] = [
    ElementKind::Goal,
    ElementKind::Solution,
    ElementKind::Context,
    ElementKind::Assumption,
    ElementKind::Justification,
];

/// One away kind the add menu lists for a node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AwayChoice {
    pub kind: ElementKind,
    /// Why it cannot be added joined as its kind is joined (an away goal by
    /// support, an away solution as evidence, a context, an assumption or a
    /// justification as context), or `None`.
    pub refusal: Option<Refusal>,
    /// For an away goal, why it cannot be added joined as context instead
    /// (GSN v3 §1:4.3.8), or `None`; the same as `refusal` for the others,
    /// which are joined only as their kind is.
    pub context_refusal: Option<Refusal>,
    /// The relationship an away goal joined by support under a Strategy
    /// becomes one more premise of, when it keeps its description, written
    /// for the premises it had (W3, W60, W25, #944), as an add's
    /// [`super::Choice::described`]. Empty when `refusal` is not `None`.
    pub described: Vec<String>,
}

/// An argument package whose elements an away element under the node may
/// cite (MX6): another argument package of the file than the node's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AwayModule {
    /// Its SACM id.
    pub package: String,
    /// Its module identifier (MX5).
    pub identifier: String,
    /// The nodes it holds that an away element may repeat (MX7), in the
    /// order the view draws them; the kind of each is its node's. When an
    /// interface implements the package, only what an interface publishes
    /// (MX6 c).
    pub elements: Vec<String>,
    /// An interface implements the package: `elements` lists only what an
    /// interface publishes, which the dialog says (MX6 c, MX16).
    pub interface: bool,
    /// The goals of `elements` that an away goal under the node may cite by
    /// one join alone, each with why not by the other: that would close a
    /// circle through another module (AF-EDIT-018, AF-EDIT-122, #1757).
    pub one_join: HashMap<String, super::ReferenceChoice>,
    /// Why a module reference under the node may not name it (W68,
    /// §1:4.3.7), in support and as context.
    pub reference: super::ReferenceChoice,
    /// It holds modules (MX21 a): a module of modules, whose elements are
    /// its contained modules', each listed by itself. Listed for a module
    /// reference to name.
    pub holds_modules: bool,
    /// The linked file that holds it, by the `href`'s document part (module
    /// files plan SF4), or `None` for a module of this file. Then `package`
    /// and `elements` are that file's ids behind its document part and `#`,
    /// as [`crate::view::Away::cites`] qualifies them.
    pub file: Option<String>,
}

/// What the add menu offers of away elements under a node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AwayChoices {
    /// The five kinds, in [`AWAY_KINDS`] order.
    pub kinds: Vec<AwayChoice>,
    /// Every argument package other than the parent's, in document order,
    /// each with the elements any of them may cite, possibly none (MX6):
    /// the dialog lists a module with nothing of a kind and says so. None
    /// for a node nothing may go under.
    pub modules: Vec<AwayModule>,
    /// Whether a module reference can go under the node, in support and as
    /// context (W68; modular plan M8), naming a module of `modules` whose
    /// own `reference` allows that join.
    pub reference: super::ReferenceChoice,
}

/// The away kinds that can go under the node `parent`, where `view` is the
/// whole case's view of `document`, and the elements of other modules each
/// may cite: this file's, then those of each linked file read (`linked`,
/// module files plan SF4), outside a contract module.
pub fn away_choices(document: &Document, view: &View, parent: &str) -> AwayChoices {
    away_choices_linked(document, view, &Linked::default(), parent)
}

/// [`away_choices`], with the modules of the linked files read, `linked`
/// (SF4).
pub fn away_choices_linked(
    document: &Document,
    view: &View,
    linked: &Linked<'_>,
    parent: &str,
) -> AwayChoices {
    // W72: in a contract module, what its participants' interfaces publish
    // (CA6); elsewhere, what other modules hold (MX6), in this file and in
    // the linked files read (SF4).
    let circles = Circles::of(document, view);
    let contract = contract_of(document, view, parent);
    let modules: Vec<AwayModule> = match &contract {
        Some(contract) => {
            let above = Above::of(document, view, &circles, parent, contract);
            participant_modules(document, view, contract, &above)
        }
        None => match place(document, view, parent, ElementKind::Context, Join::Context) {
            Ok(plan) => {
                let above = Above::of(document, view, &circles, parent, &plan.package);
                let namer = super::module_reference::Namer::of(
                    document,
                    view,
                    &circles,
                    parent,
                    &plan.package,
                );
                let mut found = modules(document, view, &plan.package, &above, &namer);
                found.extend(linked_modules(linked, &above));
                found
            }
            Err(_) => Vec::new(),
        },
    };
    let offered = |kind: ElementKind, context: bool| {
        modules.iter().any(|module| {
            module.elements.iter().any(|id| {
                if let Some(goal) = module.one_join.get(id)
                    && if context {
                        goal.context_refusal.is_some()
                    } else {
                        goal.refusal.is_some()
                    }
                {
                    return false;
                }
                let (nodes, id) = match linked.qualified(id) {
                    Some((_, read, id)) if module.file.is_some() => (&read.view.nodes, id),
                    _ => (&view.nodes, id.as_str()),
                };
                nodes
                    .iter()
                    .any(|node| node.id == id && node.kind.element_kind() == Some(kind))
            })
        })
    };
    let kinds = AWAY_KINDS
        .iter()
        .map(|&kind| {
            let joined = |context: bool| {
                place(document, view, parent, kind, join(kind, context)).and_then(|plan| {
                    if offered(kind, context) {
                        Ok(plan)
                    } else {
                        Err(Refusal::AwayNotElsewhere)
                    }
                })
            };
            let (refusal, described) = match joined(false) {
                Ok(plan) => (None, plan.described(document)),
                Err(refusal) => (Some(refusal), Vec::new()),
            };
            AwayChoice {
                kind,
                refusal,
                context_refusal: joined(true).err(),
                described,
            }
        })
        .collect();
    let named: Vec<super::ReferenceChoice> = modules
        .iter()
        .filter(|module| module.file.is_none())
        .map(|module| module.reference)
        .collect();
    let reference = super::module_reference::choice_of(document, view, parent, &named);
    AwayChoices {
        kinds,
        modules,
        reference,
    }
}

/// Adds an away element of `kind` under the node `parent`, citing the
/// element `cites` of another module, where `view` is the whole case's view
/// of `document` as it is. An away goal is joined by support (W1, W3), or
/// as context when `as_context` (§1:4.3.8); an away solution as evidence
/// (W4); an away context, assumption or justification always as context
/// (W5 to W7). `as_context` is read for an away goal alone: no other kind
/// has a choice (Table 1:4-2). Support or evidence under an undeveloped
/// Goal develops it (W11). The away element is the element answered.
///
/// # Errors
///
/// [`AddError::Refused`] as [`away_choices`] refuses the kind there, and
/// with [`Refusal::AwayNotElsewhere`] or [`Refusal::AwayNotOfKind`] for an
/// element that may not be cited; [`AddError::Edit`] when libSACM refuses
/// an operation, which is a fault in these rules. The document is then
/// unchanged.
pub fn add_away(
    document: &mut Document,
    view: &View,
    parent: &str,
    kind: ElementKind,
    cites: &str,
    as_context: bool,
) -> Result<Added, AddError> {
    add_away_linked(
        document,
        view,
        &Linked::default(),
        parent,
        kind,
        cites,
        as_context,
        None,
    )
}

/// [`add_away`], where `view` is read through to the linked files `linked`
/// and `cites` may name an element of a linked file read, qualified as
/// `part#id` (SF4): the away element cites the element `id` of the file
/// read as `part` by the `href` `part#id`, its document part as the case
/// already writes it, relative to the open file (`AddReference::new_href`),
/// with [`Refusal::AwayNotPublished`] for one its interface does not
/// publish (MX6 c). In a contract module, `module` is the argument package
/// whose participant interface is cited, as the user chose it: two may
/// publish the same element, a module's and that of a module around it
/// (W107). `None` cites the first that does (W72). It is read there alone.
///
/// # Errors
///
/// As [`add_away`].
#[allow(clippy::too_many_arguments)]
pub fn add_away_linked(
    document: &mut Document,
    view: &View,
    linked: &Linked<'_>,
    parent: &str,
    kind: ElementKind,
    cites: &str,
    as_context: bool,
    module: Option<&str>,
) -> Result<Added, AddError> {
    add_away_with(
        document, view, linked, false, parent, kind, cites, as_context, module,
    )
}

/// [`add_away`] made again from its record (a proposal rebased, a review
/// report reopened), where `cites` may be a qualified `part#id` that
/// [`add_away_linked`] took from a linked file read when it was first
/// made: it is cited by that `href` again when the case already cites the
/// file `part` names, without reading it again (SF4). Whether `id` may be
/// cited there was checked against the file read then.
///
/// # Errors
///
/// As [`add_away`]; [`Refusal::AwayNotOfKind`] for a qualified id into a
/// file the case does not cite.
pub fn add_away_recorded(
    document: &mut Document,
    view: &View,
    parent: &str,
    kind: ElementKind,
    cites: &str,
    as_context: bool,
    module: Option<&str>,
) -> Result<Added, AddError> {
    add_away_with(
        document,
        view,
        &Linked::default(),
        true,
        parent,
        kind,
        cites,
        as_context,
        module,
    )
}

/// Whether an away element added under `parent` is one of a contract
/// module, where [`add_away_linked`] reads the module it cites through
/// (W72).
pub fn adds_in_contract(document: &Document, view: &View, parent: &str) -> bool {
    contract_of(document, view, parent).is_some()
}

/// Whether the element of a linked file `cites`, qualified as `part#id`,
/// may be cited by an away element of `kind`, from the files read
/// `linked` (SF4): what [`add_away_linked`] checks, for a command an agent
/// proposes, which is made again from its record. `None` for an id of
/// this file, which the command's own rules check.
pub fn linked_cite_refused(
    document: &Document,
    linked: &Linked<'_>,
    kind: ElementKind,
    cites: &str,
) -> Option<Refusal> {
    if document.get(cites).is_some() || !cites.contains('#') {
        return None;
    }
    let Some((part, read, id)) = linked.qualified(cites) else {
        return Some(Refusal::AwayNotOfKind);
    };
    linked_citable(read, part, id, kind).err()
}

/// The `href` a recorded qualified id `cites` names, when the case
/// already cites the file its document part names (SF4).
fn recorded_href(document: &Document, cites: &str) -> Option<Href> {
    let (part, id) = cites.split_once('#')?;
    if part.is_empty() || id.is_empty() {
        return None;
    }
    let cited = document.elements().any(|element| {
        element
            .hrefs(ReferenceEnd::CitedElement)
            .iter()
            .any(|href| href.document() == part)
    });
    cited.then(|| Href::new(cites).ok()).flatten()
}

#[allow(clippy::too_many_arguments)]
fn add_away_with(
    document: &mut Document,
    view: &View,
    linked: &Linked<'_>,
    recorded: bool,
    parent: &str,
    kind: ElementKind,
    cites: &str,
    as_context: bool,
    module: Option<&str>,
) -> Result<Added, AddError> {
    if !AWAY_KINDS.contains(&kind) {
        return Err(AddError::Refused(Refusal::AwayNotOfKind));
    }
    let join = join(kind, as_context);
    let plan = place(document, view, parent, kind, join).map_err(AddError::Refused)?;
    let contract = document
        .get(plan.package.as_str())
        .is_some_and(|package| package.kind() == SacmKind::ArgumentPackageBinding);
    // W72 (CA6): in a contract module, through the participant interface
    // that publishes it, as R20 reads one; elsewhere the element itself, of
    // this file or, by `href`, of a linked file read (SF4). An id of this
    // file is taken before a qualified one: an `href` is never needed for
    // an element the case holds.
    let cited = if contract {
        Cited::Id(
            participant_citation(document, view, &plan.package, cites, kind, module)
                .map_err(AddError::Refused)?,
        )
    } else if let (None, Some((part, read, id))) = (document.get(cites), linked.qualified(cites)) {
        Cited::Href(linked_citable(read, part, id, kind).map_err(AddError::Refused)?)
    } else if recorded && document.get(cites).is_none() && cites.contains('#') {
        Cited::Href(
            recorded_href(document, cites).ok_or(AddError::Refused(Refusal::AwayNotOfKind))?,
        )
    } else {
        citable(document, view, &plan.package, cites, kind).map_err(AddError::Refused)?;
        Cited::Id(ElementId::from(cites))
    };
    // W60: a repetition of what the parent supports would argue in a circle.
    // Nor one through another module, or a confidence argument (#1757).
    let circles = Circles::of(document, view);
    if let Some(refusal) = Above::of(document, view, &circles, parent, &plan.package).refuses(
        kind,
        join == Join::Context,
        cites,
    ) {
        return Err(AddError::Refused(refusal));
    }
    let package = plan.package.clone();
    let mut made: Option<String> = None;
    // W11, also where the away goal takes a held place.
    let developed = plan.developed(document);
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        for step in developed {
            tx.apply(step)?;
        }
        // W3: the place a Strategy holds for its first Goal becomes the
        // away goal, as it becomes a Goal added there.
        if let (
            Join::Support,
            Parent::Strategy {
                placeholder: Some((claim, tag)),
                ..
            },
        ) = (join, &plan.parent)
        {
            tx.apply(DeleteElement::new(tag.clone()))?;
            cite(tx, claim, &cited, true)?;
            made = Some(claim.as_str().to_owned());
            return Ok(());
        }
        // MX2: a Claim repeats a Claim, an ArtifactReference an
        // ArtifactReference.
        let claim = !matches!(kind, ElementKind::Solution | ElementKind::Context);
        let created = if claim {
            tx.apply(CreateClaim::new(package.clone(), LangString::default()))?
        } else {
            tx.apply(CreateArtifactReference::new(
                package.clone(),
                LangString::default(),
            ))?
        };
        let away = created.created_ids()[0].clone();
        cite(tx, &away, &cited, claim)?;
        match (&plan.parent, join) {
            // W5 to W7, and an away goal as context (§1:4.3.8).
            (Parent::Goal(node) | Parent::Strategy { node, .. }, Join::Context) => {
                tx.apply(CreateAssertedContext::new(
                    package.clone(),
                    LangString::default(),
                    [away.clone()],
                    node.clone(),
                ))?;
            }
            // W1, W4.
            (Parent::Goal(goal), Join::Support | Join::Evidence) => {
                if join == Join::Support {
                    tx.apply(CreateAssertedInference::new(
                        package.clone(),
                        LangString::default(),
                        [away.clone()],
                        goal.clone(),
                    ))?;
                } else {
                    tx.apply(CreateAssertedEvidence::new(
                        package.clone(),
                        LangString::default(),
                        [away.clone()],
                        goal.clone(),
                    ))?;
                }
            }
            // W3.
            (
                Parent::Strategy {
                    inference: Some(inference),
                    ..
                },
                Join::Support,
            ) => {
                tx.apply(AddReference::new(
                    inference.clone(),
                    ReferenceEnd::Source,
                    away.clone(),
                ))?;
            }
            // `place` refuses the rest.
            (Parent::Canvas | Parent::Strategy { .. }, _) => {}
        }
        made = Some(away.as_str().to_owned());
        Ok(())
    })
    .map_err(AddError::Edit)?;
    Ok(Added {
        element: made.unwrap_or_default(),
        mutation,
    })
}

/// What an away element names as its `citedElement`: an element of this
/// file by its id, or one of a linked file by an `href` (SF4).
pub(super) enum Cited {
    Id(ElementId),
    Href(Href),
}

impl From<&ElementId> for Cited {
    fn from(id: &ElementId) -> Self {
        Cited::Id(id.clone())
    }
}

/// W60, W66 (MX2, MX3): `away` cites `cited`; a `Claim` declared
/// `asCited`, an `ArtifactReference` with no declaration to give. An
/// element of a linked file is cited by its `href` alone (SF4).
pub(super) fn cite(
    tx: &mut edit::Batch<'_>,
    away: &ElementId,
    cited: &Cited,
    claim: bool,
) -> Result<(), BatchError> {
    tx.apply(SetFlag::new(away.clone(), Flag::IsCitation, true))?;
    match cited {
        Cited::Id(id) => {
            tx.apply(SetReferences::new(
                away.clone(),
                ReferenceEnd::CitedElement,
                [id.clone()],
            ))?;
        }
        Cited::Href(href) => {
            tx.apply(SetReferences::clear(
                away.clone(),
                ReferenceEnd::CitedElement,
            ))?;
            tx.apply(AddReference::new_href(
                away.clone(),
                ReferenceEnd::CitedElement,
                href.clone(),
            ))?;
        }
    }
    if claim {
        tx.apply(SetAssertionDeclaration::new(
            away.clone(),
            AssertionDeclaration::AsCited,
        ))?;
    }
    Ok(())
}

/// How an away element is joined to its parent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Join {
    /// By an inference, as a Goal (W1, W3).
    Support,
    /// By evidence, as a Solution (W4).
    Evidence,
    /// By context (W5 to W7, §1:4.3.8).
    Context,
}

impl Join {
    /// The kind an add of the same join is planned as.
    fn kind(self) -> ElementKind {
        match self {
            Join::Support => ElementKind::Goal,
            Join::Evidence => ElementKind::Solution,
            Join::Context => ElementKind::Context,
        }
    }
}

/// How an away element of `kind` is joined: an away goal by support, or as
/// context when `context`; an away solution by evidence; the others as
/// context.
fn join(kind: ElementKind, context: bool) -> Join {
    match kind {
        ElementKind::Goal if !context => Join::Support,
        ElementKind::Solution => Join::Evidence,
        _ => Join::Context,
    }
}

/// The contract module whose canvas `parent` is, or that holds the node
/// `parent` (R30): where an away element goes by W72.
fn contract_of(document: &Document, view: &View, parent: &str) -> Option<ElementId> {
    if let Some(binding) = document
        .get(parent)
        .filter(|element| is_contract_module(*element))
    {
        return Some(binding.id().clone());
    }
    let node = view.nodes.iter().find(|node| node.id == parent)?;
    node.contract.as_deref().map(ElementId::from)
}

/// Where an away element of `kind`, joined by `join`, goes under `parent`.
/// Outside a contract module, where an add of the join's kind goes, as the
/// add menu plans it: its refusals are an away element's too (W61). In a
/// contract module (W72; GSN v3 Table 1:4-2, "in a Contract module"):
/// an away goal on its canvas, its top away goal, joined to nothing
/// (AF-EDIT-006 for any other kind or join); under an away goal, an away
/// goal in support (away_goal-to-away_goal) and an away context, assumption
/// or justification as context (away_goal-to-away_context and the rest);
/// nothing else under an away element (AF-EDIT-066); nothing under an
/// element of its own (AF-EDIT-080, CA4). A new away element there never
/// develops its parent: an away goal's declaration is `asCited` (MX3).
fn place(
    document: &Document,
    view: &View,
    parent: &str,
    kind: ElementKind,
    join: Join,
) -> Result<Plan, Refusal> {
    if let Some(binding) = document
        .get(parent)
        .filter(|element| is_contract_module(*element))
    {
        if kind != ElementKind::Goal || join != Join::Support {
            return Err(Refusal::TopLevelGoalOnly);
        }
        return Ok(Plan {
            parent: Parent::Canvas,
            package: binding.id().clone(),
            develops: false,
        });
    }
    let node = view
        .nodes
        .iter()
        .find(|node| node.id == parent)
        .ok_or(Refusal::NotANode)?;
    let Some(contract) = &node.contract else {
        return plan(document, view, Target::Node(parent), join.kind(), None);
    };
    if node.away.is_none() {
        return Err(Refusal::ContractOwnElement);
    }
    let allowed = node.kind == NodeKind::Goal
        && matches!(
            (kind, join),
            (ElementKind::Goal, Join::Support)
                | (
                    ElementKind::Context | ElementKind::Assumption | ElementKind::Justification,
                    Join::Context
                )
        );
    if !allowed {
        return Err(Refusal::UnderAway);
    }
    let element = document.get(parent).ok_or(Refusal::NotANode)?;
    Ok(Plan {
        parent: Parent::Goal(element.id().clone()),
        package: ElementId::from(contract.as_str()),
        develops: false,
    })
}

/// W72 (CA6, GSN v3 §1:4.7.3): what an away element of `kind` in the
/// contract module `contract` writes as its `citedElement` to repeat the
/// element `cites`: the citation in a participant interface that publishes
/// it (R26), read through as R20 reads one: the interface of the module
/// `module`, or, when none is named, the first that publishes it (#1771).
///
/// # Errors
///
/// [`Refusal::AwayNotOfKind`] as [`citable`] refuses an element of another
/// kind or one no away element repeats; [`Refusal::NotAParticipant`] when no
/// participant's interface publishes it, or `module`'s does not.
fn participant_citation(
    document: &Document,
    view: &View,
    contract: &ElementId,
    cites: &str,
    kind: ElementKind,
    module: Option<&str>,
) -> Result<ElementId, Refusal> {
    let element = document.get(cites).ok_or(Refusal::AwayNotOfKind)?;
    let node = view
        .nodes
        .iter()
        .find(|node| node.id == cites)
        .ok_or(Refusal::AwayNotOfKind)?;
    if !repeatable(view, element, node) || node.kind.element_kind() != Some(kind) {
        return Err(Refusal::AwayNotOfKind);
    }
    let participants = participants(document, contract);
    interface_citations(document, cites)
        .into_iter()
        .find(|citation| {
            document
                .get(citation.as_str())
                .and_then(|citation| citation.parent())
                .is_some_and(|interface| {
                    participants.contains(interface.id())
                        && module.is_none_or(|module| {
                            interface
                                .implements()
                                .is_some_and(|implemented| implemented.as_str() == module)
                        })
                })
        })
        .ok_or(Refusal::NotAParticipant)
}

/// The participants of the contract module `contract` that are interfaces
/// (CA2), in the order it names them, each once.
fn participants(document: &Document, contract: &ElementId) -> Vec<ElementId> {
    let mut found: Vec<ElementId> = Vec::new();
    for participant in document
        .get(contract.as_str())
        .map(|binding| binding.participant_packages().to_vec())
        .unwrap_or_default()
    {
        let interface = document
            .get(participant.as_str())
            .is_some_and(|element| element.kind() == SacmKind::ArgumentPackageInterface);
        if interface && !found.contains(&participant) {
            found.push(participant);
        }
    }
    found
}

/// W72 (CA6): the modules whose interfaces take part in the contract module
/// `contract`, each with the nodes its interface publishes that an away
/// element may repeat and that are not above the parent: the module of each
/// participant interface, in the order the contract names them.
fn participant_modules(
    document: &Document,
    view: &View,
    contract: &ElementId,
    above: &Above<'_>,
) -> Vec<AwayModule> {
    participants(document, contract)
        .iter()
        .filter_map(|interface| {
            let package = document.get(interface.as_str())?.implements()?.clone();
            let elements = view
                .nodes
                .iter()
                .filter(|node| {
                    // A goal is cited there in support alone (W72).
                    above
                        .joins(node)
                        .is_some_and(|joins| joins.refusal.is_none())
                        && document
                            .get(&node.id)
                            .is_some_and(|element| repeatable(view, element, node))
                        && interface_citations(document, &node.id)
                            .iter()
                            .any(|citation| {
                                document
                                    .get(citation.as_str())
                                    .and_then(|citation| citation.parent())
                                    .is_some_and(|holder| holder.id() == interface)
                            })
                })
                .map(|node| node.id.clone())
                .collect();
            Some(AwayModule {
                identifier: module_identifier(document, package.as_str())
                    .unwrap_or_else(|| package.as_str().to_owned()),
                package: package.as_str().to_owned(),
                elements,
                one_join: HashMap::new(),
                interface: true,
                reference: NOT_NAMED,
                holds_modules: crate::view::holds_modules(document.get(package.as_str())?),
                file: None,
            })
        })
        .collect()
}

/// SF4 with MX6, MX7, MX9: the `href` an away element of `kind` writes to
/// repeat the element `id` of the linked file `read`, read as `part`: the
/// element itself, as [`citable`] allows one of this file. A linked file's
/// module is always another module than the parent's (R22), and with an
/// interface only what an interface publishes is cited (MX6 c).
fn linked_citable(
    read: &LinkedDocument<'_>,
    part: &str,
    id: &str,
    kind: ElementKind,
) -> Result<Href, Refusal> {
    let element = read.document.get(id).ok_or(Refusal::AwayNotOfKind)?;
    let in_module = argument_package(element).is_some_and(|package| {
        read.document
            .get(package.as_str())
            .is_some_and(|package| is_case_module(read.document, package))
    });
    if !in_module {
        return Err(Refusal::AwayNotElsewhere);
    }
    let node = read
        .view
        .nodes
        .iter()
        .find(|node| node.id == id)
        .ok_or(Refusal::AwayNotOfKind)?;
    if !repeatable(read.view, element, node) || node.kind.element_kind() != Some(kind) {
        return Err(Refusal::AwayNotOfKind);
    }
    if Interfaced::of(read.document)
        .withholds(read.document, id, None)
        .is_some()
    {
        return Err(Refusal::AwayNotPublished);
    }
    Href::new(&format!("{part}#{id}")).map_err(|_| Refusal::AwayNotOfKind)
}

/// MX6, MX7, MX9: whether the element `cites` may be repeated by an away
/// element of `kind` that goes into the argument package `home`.
fn citable(
    document: &Document,
    view: &View,
    home: &ElementId,
    cites: &str,
    kind: ElementKind,
) -> Result<(), Refusal> {
    let element = document.get(cites).ok_or(Refusal::AwayNotOfKind)?;
    let Some(package) = argument_package(element) else {
        return Err(Refusal::AwayNotElsewhere);
    };
    if package == *home {
        return Err(Refusal::AwayNotElsewhere);
    }
    let node = view
        .nodes
        .iter()
        .find(|node| node.id == cites)
        .ok_or(Refusal::AwayNotOfKind)?;
    if !repeatable(view, element, node) || node.kind.element_kind() != Some(kind) {
        return Err(Refusal::AwayNotOfKind);
    }
    // MX6 (c): a module with an interface is cited only by what an
    // interface publishes that the parent's module sees (GSN v3 §2:9.6.7).
    if Interfaced::of(document)
        .withholds(document, cites, Some(home.as_str()))
        .is_some()
    {
        return Err(Refusal::AwayNotPublished);
    }
    Ok(())
}

/// MX7, MX9: a node an away element may repeat, not a citation: a `Claim`
/// drawn as a Goal, an Assumption or a Justification, not a placeholder
/// (R16), which a citation would make drawn; or an `ArtifactReference`
/// drawn as a Solution or a Context (R25). Not a counter goal or counter
/// evidence, which challenges.
pub(super) fn repeatable(view: &View, element: SacmElement<'_>, node: &Node) -> bool {
    repeatable_kind(element, node)
        && !view
            .edges
            .iter()
            .any(|edge| edge.kind == EdgeKind::Challenge && edge.from == node.id)
}

/// [`repeatable`] but for the challenges, which a caller asking of many
/// nodes looks up once.
fn repeatable_kind(element: SacmElement<'_>, node: &Node) -> bool {
    let kind = match element.kind() {
        SacmKind::Claim => {
            matches!(
                node.kind,
                NodeKind::Goal | NodeKind::Assumption | NodeKind::Justification
            ) && crate::view::tagged(element, PLACEHOLDER_KEY).is_none()
        }
        SacmKind::ArtifactReference => {
            matches!(node.kind, NodeKind::Solution | NodeKind::Context)
        }
        _ => false,
    };
    kind && !element.is_citation() && node.away.is_none()
}

/// No module reference names a module of another file, or goes into a
/// contract module (W68, AF-EDIT-081).
const NOT_NAMED: super::ReferenceChoice = super::ReferenceChoice {
    refusal: Some(Refusal::ReferenceNotElsewhere),
    context_refusal: Some(Refusal::ReferenceNotElsewhere),
};

/// What an away element under one parent may not cite, or not in support.
struct Above<'v> {
    /// The parent and what it stands under (W60, [`above`]), by either join.
    standing: HashSet<&'v str>,
    /// What rests on the parent, as AF-GSN-025 and AF-GSN-035 follow it.
    parent: Reached<'v>,
    /// What rests on a module reference that would stand for a new goal at
    /// the top of the parent's module, as an away goal joined as context is
    /// (V16).
    top: Reached<'v>,
}

impl<'v> Above<'v> {
    /// `home` is the package the away element goes into.
    fn of(
        document: &Document,
        view: &'v View,
        circles: &Circles<'v>,
        parent: &'v str,
        home: &ElementId,
    ) -> Self {
        let references = circles.standing_for(document, home.as_str());
        Above {
            standing: above(view, parent),
            parent: circles.above([parent]),
            top: if references.is_empty() {
                Reached::default()
            } else {
                circles.above(references)
            },
        }
    }

    /// Why an away element of `kind` may not cite `cites`, joined as context
    /// or not: the argument would be circular (AF-EDIT-018), or a line part
    /// of its own confidence argument (AF-EDIT-122).
    fn refuses(&self, kind: ElementKind, as_context: bool, cites: &str) -> Option<Refusal> {
        let top = kind == ElementKind::Goal && as_context;
        let support = if top {
            &self.top.support
        } else {
            &self.parent.support
        };
        if self.standing.contains(cites) || support.contains(cites) {
            Some(Refusal::UnderItself)
        } else if self.parent.confidence.contains(cites)
            || top && self.top.confidence.contains(cites)
        {
            Some(Refusal::ConfidenceOfItself)
        } else {
            None
        }
    }

    /// Why the node `node` may not be cited joined as its kind is, and, for
    /// a goal, as context; `None` where it may not be cited at all.
    fn joins(&self, node: &Node) -> Option<super::ReferenceChoice> {
        let kind = node.kind.element_kind()?;
        let refusal = self.refuses(kind, false, &node.id);
        let context_refusal = if kind == ElementKind::Goal {
            self.refuses(kind, true, &node.id)
        } else {
            refusal
        };
        (refusal.is_none() || context_refusal.is_none()).then_some(super::ReferenceChoice {
            refusal,
            context_refusal,
        })
    }
}

/// The node `node` and what it is under, by support or context, where a
/// node stands also where an away element repeating it stands (R19), and an
/// away element where the element it repeats stands, as an away goal
/// developed in a contract module supports the goal it cites (W72, GSN v3
/// §2:9.4.3): what an away element under `node` may not repeat (W60), or
/// the argument would be circular, as W22 refuses a move under itself. A
/// contract module's top goals, the goals no node of it supports, stand
/// where each contract reference naming it stands, as EV.1 follows one
/// (V16); `node` may be the contract module itself, for a top away goal
/// added on its canvas (W72).
pub(super) fn above<'v>(view: &'v View, node: &'v str) -> HashSet<&'v str> {
    let standing = Standing::of(view);
    let mut seen: HashSet<&str> = HashSet::new();
    let mut stack = vec![node];
    // A contract module, for its top away goal, stands where each contract
    // reference naming it stands (W72).
    stack.extend(standing.naming.get(node).into_iter().flatten().copied());
    let mut next = Vec::new();
    while let Some(id) = stack.pop() {
        if !seen.insert(id) {
            continue;
        }
        standing.step(id, &mut next);
        stack.append(&mut next);
    }
    seen
}

/// The nodes under which an away element repeating `cites` would argue in
/// a circle (W60): every node whose [`above`] holds `cites`, found at once
/// by following [`above`]'s steps down from it (#1324), for a connection
/// of an away element, which reuses one joined to nothing.
pub(super) fn under_cited<'v>(view: &'v View, cites: &'v str) -> HashSet<&'v str> {
    let standing = Standing::of(view);
    let mut down: HashMap<&str, Vec<&str>> = HashMap::new();
    let mut next = Vec::new();
    for node in &view.nodes {
        standing.step(node.id.as_str(), &mut next);
        for up in next.drain(..) {
            down.entry(up).or_default().push(node.id.as_str());
        }
    }
    let mut seen: HashSet<&str> = HashSet::new();
    let mut stack = vec![cites];
    while let Some(id) = stack.pop() {
        if seen.insert(id) {
            stack.extend(down.get(id).into_iter().flatten().copied());
        }
    }
    seen
}

/// What [`above`] follows up from a node: the lines it is drawn under, a
/// contract module's top goals under the references naming it, and the
/// repetitions an away element makes of what it cites.
struct Standing<'v> {
    parents: HashMap<&'v str, Vec<&'v str>>,
    naming: HashMap<&'v str, Vec<&'v str>>,
    repeated: HashMap<&'v str, Vec<&'v str>>,
    repeats: HashMap<&'v str, &'v str>,
}

impl<'v> Standing<'v> {
    fn of(view: &'v View) -> Self {
        let mut parents: HashMap<&str, Vec<&str>> = HashMap::new();
        for edge in view.edges.iter().filter(|edge| {
            !edge.to_relationship
                && matches!(edge.kind, EdgeKind::SupportedBy | EdgeKind::InContextOf)
        }) {
            parents
                .entry(edge.to.as_str())
                .or_default()
                .push(edge.from.as_str());
        }
        // The contract references naming each contract module.
        let mut naming: HashMap<&str, Vec<&str>> = HashMap::new();
        for reference in &view.nodes {
            if let Some(named) = &reference.reference {
                naming
                    .entry(named.names.as_str())
                    .or_default()
                    .push(reference.id.as_str());
            }
        }
        let contract_of: HashMap<&str, &str> = view
            .nodes
            .iter()
            .filter_map(|node| Some((node.id.as_str(), node.contract.as_deref()?)))
            .collect();
        let supported_within: HashSet<&str> = view
            .edges
            .iter()
            .filter(|edge| edge.kind == EdgeKind::SupportedBy)
            .filter(|edge| {
                contract_of
                    .get(edge.from.as_str())
                    .is_some_and(|from| contract_of.get(edge.to.as_str()) == Some(from))
            })
            .map(|edge| edge.to.as_str())
            .collect();
        for top in view.nodes.iter().filter(|node| {
            node.kind == NodeKind::Goal && !supported_within.contains(node.id.as_str())
        }) {
            if let Some(references) = top.contract.as_deref().and_then(|k| naming.get(k)) {
                parents
                    .entry(top.id.as_str())
                    .or_default()
                    .extend(references.iter().copied());
            }
        }
        let mut repeated: HashMap<&str, Vec<&str>> = HashMap::new();
        let mut repeats: HashMap<&str, &str> = HashMap::new();
        for repetition in &view.nodes {
            if let Some(away) = &repetition.away {
                repeated
                    .entry(away.cites.as_str())
                    .or_default()
                    .push(repetition.id.as_str());
                repeats.insert(repetition.id.as_str(), away.cites.as_str());
            }
        }
        Standing {
            parents,
            naming,
            repeated,
            repeats,
        }
    }

    /// What `id` stands under, one step up: what it repeats, and the
    /// parents of it and of each away element repeating it.
    fn step(&self, id: &'v str, out: &mut Vec<&'v str>) {
        out.extend(self.repeats.get(id).copied());
        let stands =
            std::iter::once(id).chain(self.repeated.get(id).into_iter().flatten().copied());
        for at in stands {
            out.extend(self.parents.get(at).into_iter().flatten().copied());
        }
    }
}

/// The argument packages of the case other than `home`, none in a
/// pattern's copy (R35), each with the nodes an away element may repeat,
/// possibly none: any of its elements, or, when an interface implements it,
/// those an interface publishes (MX6 c).
fn modules(
    document: &Document,
    view: &View,
    home: &ElementId,
    above: &Above<'_>,
    namer: &super::module_reference::Namer,
) -> Vec<AwayModule> {
    let interfaced = Interfaced::of(document);
    let mut found: Vec<AwayModule> = Vec::new();
    for package in document
        .elements()
        .filter(|element| is_case_module(document, *element) && element.id() != home)
    {
        // Its own interface, or one of a module that holds it (§1:4.6.5).
        let interface = interfaced.covers(document, package.id().as_str());
        let mut elements: Vec<String> = Vec::new();
        let mut one_join = HashMap::new();
        for node in view.nodes.iter().filter(|node| {
            document.get(&node.id).is_some_and(|element| {
                argument_package(element).as_ref() == Some(package.id())
                    && repeatable(view, element, node)
                    && interfaced
                        .withholds(document, &node.id, Some(home.as_str()))
                        .is_none()
            })
        }) {
            let Some(joins) = above.joins(node) else {
                continue;
            };
            elements.push(node.id.clone());
            if joins.refusal.is_some() || joins.context_refusal.is_some() {
                one_join.insert(node.id.clone(), joins);
            }
        }
        // Listed with nothing to cite too, so the dialog can say why it
        // offers nothing from it.
        found.push(AwayModule {
            package: package.id().as_str().to_owned(),
            identifier: module_identifier(document, package.id().as_str())
                .unwrap_or_else(|| package.id().as_str().to_owned()),
            elements,
            one_join,
            interface,
            reference: namer.naming(package.id().as_str()),
            holds_modules: crate::view::holds_modules(package),
            file: None,
        });
    }
    found
}

/// SF4: the argument packages of each linked file read, in the order of
/// their document parts, each as [`modules`] lists one of this file, by
/// that file's own view: its ids qualified as `part#id`, and with an
/// interface only what an interface publishes (MX6 c). None of them is
/// the parent's, and a module reference does not name one: a module of
/// another file is reached only by an away element.
fn linked_modules(linked: &Linked<'_>, above: &Above<'_>) -> Vec<AwayModule> {
    let mut found = Vec::new();
    for (part, read) in linked.read_files() {
        let document = read.document;
        let interfaced = Interfaced::of(document);
        let qualify = |id: &str| format!("{part}#{id}");
        for package in document
            .elements()
            .filter(|element| is_case_module(document, *element))
        {
            let elements: Vec<String> = read
                .view
                .nodes
                .iter()
                .filter(|node| {
                    document.get(&node.id).is_some_and(|element| {
                        argument_package(element).as_ref() == Some(package.id())
                            && repeatable(read.view, element, node)
                            && !above.standing.contains(qualify(&node.id).as_str())
                            && interfaced.withholds(document, &node.id, None).is_none()
                    })
                })
                .map(|node| qualify(&node.id))
                .collect();
            found.push(AwayModule {
                package: qualify(package.id().as_str()),
                identifier: module_identifier(document, package.id().as_str())
                    .unwrap_or_else(|| package.id().as_str().to_owned()),
                elements,
                one_join: HashMap::new(),
                interface: interfaced.covers(document, package.id().as_str()),
                reference: NOT_NAMED,
                holds_modules: crate::view::holds_modules(package),
                file: Some(part.to_owned()),
            });
        }
    }
    found
}

/// What [`add_away`] would make under one parent, asked for many elements
/// at once (W96, #1324): an element of another module connected as a child
/// is cited by a new away element, as Add Away does. Each question is
/// answered as [`add_away`] refuses it, in its order, with what does not
/// change from one element to the next found once: where each kind and join
/// goes, and what the parent stands under (H4).
pub(super) struct AwayPlanner<'v> {
    above: Above<'v>,
    /// The counter goals and counter evidence, found once (H4): none is
    /// repeated by an away element.
    challengers: HashSet<&'v str>,
    places: Vec<(ElementKind, bool, Result<Plan, Refusal>)>,
    contract: bool,
    interfaced: Interfaced,
}

impl<'v> AwayPlanner<'v> {
    pub(super) fn new(
        document: &Document,
        view: &'v View,
        circles: &Circles<'v>,
        parent: &'v str,
    ) -> Self {
        let mut places = Vec::new();
        let mut contract = false;
        let mut home = None;
        for kind in AWAY_KINDS {
            for as_context in [false, true] {
                let plan = place(document, view, parent, kind, join(kind, as_context));
                if let Ok(plan) = &plan {
                    home.get_or_insert_with(|| plan.package.clone());
                    contract |= document
                        .get(plan.package.as_str())
                        .is_some_and(|package| package.kind() == SacmKind::ArgumentPackageBinding);
                }
                places.push((kind, as_context, plan));
            }
        }
        AwayPlanner {
            // With no place, nothing is asked of it.
            above: Above::of(
                document,
                view,
                circles,
                parent,
                &home.unwrap_or_else(|| ElementId::from("")),
            ),
            challengers: view
                .edges
                .iter()
                .filter(|edge| edge.kind == EdgeKind::Challenge)
                .map(|edge| edge.from.as_str())
                .collect(),
            places,
            contract,
            interfaced: Interfaced::of(document),
        }
    }

    /// Whether an away element of `kind` citing `cites`, joined as context
    /// when `as_context`, may be added under the parent, as [`add_away`]
    /// answers it: the plan it would be made by, or why not.
    pub(super) fn check(
        &self,
        document: &Document,
        view: &View,
        nodes: &super::Nodes<'_>,
        kind: ElementKind,
        cites: &str,
        as_context: bool,
    ) -> Result<&Plan, Refusal> {
        // `add_away` reads `as_context` for an away goal alone.
        let as_context = kind == ElementKind::Goal && as_context;
        let plan = self
            .places
            .iter()
            .find(|(k, context, _)| *k == kind && *context == as_context)
            .map(|(_, _, plan)| plan.as_ref().map_err(|refusal| *refusal))
            .ok_or(Refusal::AwayNotOfKind)??;
        if self.contract {
            participant_citation(document, view, &plan.package, cites, kind, None)?;
        } else {
            let element = document.get(cites).ok_or(Refusal::AwayNotOfKind)?;
            match argument_package(element) {
                Some(package) if package != plan.package => {}
                _ => return Err(Refusal::AwayNotElsewhere),
            }
            let node = nodes.get(cites).ok_or(Refusal::AwayNotOfKind)?;
            if !repeatable_kind(element, node)
                || self.challengers.contains(cites)
                || node.kind.element_kind() != Some(kind)
            {
                return Err(Refusal::AwayNotOfKind);
            }
            if self
                .interfaced
                .withholds(document, cites, Some(plan.package.as_str()))
                .is_some()
            {
                return Err(Refusal::AwayNotPublished);
            }
        }
        let as_context = join(kind, as_context) == Join::Context;
        if let Some(refusal) = self.above.refuses(kind, as_context, cites) {
            return Err(refusal);
        }
        Ok(plan)
    }
}

/// W96: whether a connection under `parent` of an element of another module,
/// `cites`, of `kind`, reads a join: an away goal is joined by support or
/// as context (§1:4.3.8); an away solution is evidence and the others are
/// context, whatever is asked (Table 1:4-2).
pub(super) fn away_join(kind: ElementKind, as_context: Option<bool>) -> Result<bool, Refusal> {
    match kind {
        ElementKind::Goal => as_context.ok_or(Refusal::JoinUnsaid),
        ElementKind::Solution => Ok(false),
        _ => Ok(true),
    }
}
