//! Adding an assurance claim point (ACP) to a line, as a description, as a
//! goal in the line's own module, or as a confidence argument in a new
//! argument package (W33 and W34 in `docs/standards/sacm-gsn-mapping.md`; A1
//! to A4 and A9 of `docs/roadmap/milestone-2-acps.md`).
//!
//! An ACP is one `sacm::edit::batch`: the confidence `Claim`, numbered `ACP1`,
//! `ACP2`…, made as an add makes a Goal (W9, W10), in the line's argument
//! package or in a new one beside it; and the relationship's `metaClaim`
//! gains it, which E11 reads back as the ACP.
//!
//! An ACP may also name a goal that exists: the top goal of an argument
//! package, such as a confidence argument kept when its ACP was removed
//! (W36; A8, A9). Then only the relationship's `metaClaim` changes.

use std::collections::{HashMap, HashSet};

use sacm::edit::{
    self, AddReference, BatchError, BatchMutation, CreateArgumentPackage, CreateTaggedValue,
    DeleteElement,
};
use sacm::model::{Document, ElementId, ElementKind as SacmKind, LangString, ReferenceEnd};

use super::{AddError, Added, Identifiers, Line, Refusal, argument_package, new_node, package_of};
use crate::ElementKind;
use crate::view::{ACP_DESCRIPTION, ACP_GOAL, ACP_KEY, EdgeKind, NodeKind, View, acp_label};

/// The prefix of a confidence Claim's identifier (A4).
pub const ACP_PREFIX: &str = "ACP";

/// What an ACP's argument is (A3).
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
pub enum AcpKind {
    /// A `Claim` in the line's package holding the text, drawn only as the
    /// ACP (R17): GSN v3 §1:5.2.3's "paragraph of accompanying text".
    Description,
    /// A `Claim` in the line's package, a top goal beside the argument the
    /// line is in (A9): §1:5.2.3's "goal in the local argument".
    LocalGoal,
    /// A new argument package whose top goal is the `Claim`: §1:5.2.3's "goal
    /// in a separate module".
    Argument,
}

/// The three kinds, in the menu's order, which is §1:5.2.3's.
pub const ACP_KINDS: [AcpKind; 3] = [AcpKind::Description, AcpKind::LocalGoal, AcpKind::Argument];

/// What the line's menu offers: the identifier the next ACP takes, each
/// kind with why it cannot be added, or `None`, and the goals that exist an
/// ACP of it may name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AcpChoices {
    pub identifier: String,
    pub choices: Vec<(AcpKind, Option<Refusal>)>,
    pub goals: Vec<AcpGoal>,
}

/// A goal that exists, which an ACP of the line may name (W36): the top
/// goal of an argument package, the line's own among them (A9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AcpGoal {
    /// The SACM id of its `Claim`.
    pub claim: String,
    /// The label the ACP would have, as E11 draws it: `ACP1[Confidence ACP1]`.
    pub label: String,
    /// Why the line's ACP cannot name it, or `None`.
    pub refusal: Option<Refusal>,
}

/// AF-EDIT-079 as an add of an element of its own says it in a contract
/// module: AF-EDIT-080 (CA4, W74).
fn own(refusal: Refusal) -> Refusal {
    match refusal {
        Refusal::InContractModule => Refusal::ContractOwnElement,
        other => other,
    }
}

/// W33 and W36: the ACPs the line may take. Where the line refuses an ACP,
/// every new kind and every goal carry that reason; otherwise each kind may
/// still be refused where it would go (MX21 a): a description or a local
/// goal in a package that holds modules, a confidence argument's package
/// beside a module that holds an argument.
pub fn acp_choices(document: &Document, view: &View, line: Line<'_>) -> AcpChoices {
    let planned = plan(document, view, line);
    let refusal = planned.as_ref().err().copied();
    AcpChoices {
        identifier: Identifiers::of(document, view).next_prefixed(ACP_PREFIX),
        // A new ACP's Claim is an element of its own, which a contract
        // module does not hold (CA4, W74).
        choices: ACP_KINDS
            .iter()
            .map(|kind| {
                let refusal = match &planned {
                    Ok(plan) => holder_refusal(document, plan, *kind),
                    Err(refusal) => Some(own(*refusal)),
                };
                (*kind, refusal)
            })
            .collect(),
        goals: acp_goals(document, view, line, refusal),
    }
}

/// W36: the top goals of the argument packages, the line's own among them
/// (A9), in document order, with why the line's ACP cannot name one: what
/// refuses the line (`refusal`), the goal already being an ACP of it
/// (AF-EDIT-033), or the line being part of the goal's own argument
/// (AF-EDIT-034), which would make that argument its own confidence
/// argument. The top goal of the argument the line is in is that, and so is
/// the top goal of an argument holding a line whose confidence argument
/// holds this line, through any chain of ACPs (#949) or another module
/// (#1757).
///
/// A top goal is a Goal the view draws that no `SupportedBy`, `InContextOf`
/// or neutral line reaches, that challenges nothing, and that is not a
/// citation. `view` is the whole case.
fn acp_goals(
    document: &Document,
    view: &View,
    line: Line<'_>,
    refusal: Option<Refusal>,
) -> Vec<AcpGoal> {
    let Some(relationship) = document.get(line.relationship) else {
        return Vec::new();
    };
    let named: HashSet<&str> = relationship
        .meta_claims()
        .iter()
        .map(ElementId::as_str)
        .collect();
    // Reached by a line: not a top goal. A challenger is a counter argument.
    let reached: HashSet<&str> = view
        .edges
        .iter()
        .filter(|edge| edge.kind != EdgeKind::Challenge)
        .map(|edge| edge.to.as_str())
        .collect();
    let challengers: HashSet<&str> = view
        .edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::Challenge)
        .map(|edge| edge.from.as_str())
        .collect();
    let above = above(document, view, line.from);
    view.nodes
        .iter()
        .filter(|node| {
            node.kind == NodeKind::Goal
                && !reached.contains(node.id.as_str())
                && !challengers.contains(node.id.as_str())
        })
        .filter_map(|node| {
            let claim = document
                .get(node.id.as_str())
                .filter(|claim| claim.kind() == SacmKind::Claim && !claim.is_citation())?;
            // In an argument package: not one an interface or a contract
            // module holds.
            argument_package(claim)?;
            let refusal = refusal.or_else(|| {
                if named.contains(node.id.as_str()) {
                    Some(Refusal::AlreadyAnAcp)
                } else if above.contains(node.id.as_str()) {
                    Some(Refusal::AcpOfItself)
                } else {
                    None
                }
            });
            Some(AcpGoal {
                claim: node.id.clone(),
                label: acp_label(document, line.relationship, node.id.as_str())?,
                refusal,
            })
        })
        .collect()
}

/// The node `id` and every node above it by `SupportedBy`, `InContextOf` or
/// neutral lines: the argument it is part of. A confidence argument's top
/// goal reaches up through each ACP naming it to the upper end of the line
/// that ACP sits on (#949): that line's argument holds the confidence
/// argument too, so naming one of its goals would make it its own, through a
/// chain of ACPs as directly. So does the argument of an away element that
/// cites one of them, or of a reference that stands for one (V16), as
/// AF-GSN-025 follows them (#1757).
fn above<'v>(document: &Document, view: &'v View, id: &'v str) -> HashSet<&'v str> {
    reach(document, view, id, Toward::Up)
}

/// The node `id` and every node whose argument it holds, as [`above`]
/// reads it the other way (#954): every node below it by `SupportedBy`,
/// `InContextOf` or neutral lines, and the confidence argument of each line
/// that hangs from one of them, the Claim of each ACP E11 draws on it and
/// what is below that, through any chain of ACPs. A line from a node of it
/// to `id` would make each such line part of its own confidence argument
/// where an ACP is on the way, as [`above`] refuses a link (AF-EDIT-034).
pub(crate) fn within<'v>(document: &Document, view: &'v View, id: &'v str) -> HashSet<&'v str> {
    reach(document, view, id, Toward::Down)
}

/// The nodes whose argument holds the node `id`, [`within`] each of them,
/// found once for all of them (W96, #1324): `id` and every node reached
/// from it upward by lines other than challenges, by ACPs and through other
/// modules.
pub(crate) fn holding<'v>(document: &Document, view: &'v View, id: &'v str) -> HashSet<&'v str> {
    reach(document, view, id, Toward::Up)
}

/// Which way [`reach`] follows lines and ACPs.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Toward {
    /// From a line's lower end to its upper end, and from an ACP's Claim to
    /// the upper end of its line.
    Up,
    /// From a line's upper end to its lower end, and from the upper end of
    /// an ACP's line to its Claim.
    Down,
}

/// The node `id` and every node reached from it by lines other than
/// challenges, by ACPs and by the citations and references that support it
/// from another module, `toward` up or down. Each step is looked up, not
/// searched for: a search of every line for each node grew with the square
/// of the case (H4).
fn reach<'v>(document: &Document, view: &'v View, id: &'v str, toward: Toward) -> HashSet<&'v str> {
    let mut next: HashMap<&str, Vec<&str>> = HashMap::new();
    let lines = view
        .edges
        .iter()
        .filter(|edge| edge.kind != EdgeKind::Challenge)
        .map(|edge| (edge.from.as_str(), edge.to.as_str()));
    let acps = view
        .acps
        .iter()
        .map(|acp| (acp.from.as_str(), acp.claim.as_str()));
    let across = crate::wellformed::support_across_modules(document, view);
    for (upper, lower) in lines.chain(acps).chain(across) {
        let (at, to) = match toward {
            Toward::Up => (lower, upper),
            Toward::Down => (upper, lower),
        };
        next.entry(at).or_default().push(to);
    }
    let mut found: HashSet<&str> = HashSet::from([id]);
    let mut todo = vec![id];
    while let Some(at) = todo.pop() {
        for &to in next.get(at).into_iter().flatten() {
            if found.insert(to) {
                todo.push(to);
            }
        }
    }
    found
}

/// W33: why a node cannot take an ACP. A Solution or a Context can in GSN v3
/// (Table 1:5-2), but not in SACM 2.3 (gap row 7): it comes with SACM 2.4
/// (AF-EDIT-030). Any other kind has none in GSN v3 (AF-EDIT-029).
pub fn acp_node_refusal(view: &View, id: &str) -> Refusal {
    match view
        .nodes
        .iter()
        .find(|node| node.id == id)
        .map(|node| node.kind)
    {
        Some(NodeKind::Solution | NodeKind::Context) => Refusal::AcpNeedsSacm24,
        Some(_) => Refusal::NotAnAcpPlace,
        None => Refusal::NotANode,
    }
}

/// Where an ACP of `line` goes: the relationship, and its argument package.
struct Plan {
    relationship: ElementId,
    package: ElementId,
}

/// W33: a `SupportedBy` or `InContextOf` line (GSN v3 Table 1:5-1), the
/// first of its relationship (§1:5.3.3), in an argument package.
fn plan(document: &Document, view: &View, line: Line<'_>) -> Result<Plan, Refusal> {
    let mut drawn = view
        .edges
        .iter()
        .filter(|edge| edge.relationship == line.relationship);
    let first = drawn.next().ok_or(Refusal::NotANode)?;
    let edge = std::iter::once(first)
        .chain(drawn)
        .find(|edge| edge.from == line.from && edge.to == line.to)
        .ok_or(Refusal::NotANode)?;
    match edge.kind {
        EdgeKind::SupportedBy | EdgeKind::InContextOf => {}
        // GSN puts none on a challenge, nor on a line drawn as none of its
        // relationships (a cited one, E9). A defeated line is drawn as its
        // relationship (DF4) and takes an ACP as any.
        EdgeKind::Neutral | EdgeKind::Challenge => return Err(Refusal::NotAnAcpPlace),
    }
    if !std::ptr::eq(edge, first) {
        return Err(Refusal::NotTheFirstLine);
    }
    let relationship = document.get(line.relationship).ok_or(Refusal::NotANode)?;
    Ok(Plan {
        relationship: relationship.id().clone(),
        package: package_of(relationship)?,
    })
}

/// MX21 (a): why a new ACP of `kind` cannot go where `plan` puts it: a
/// description's or a local goal's Claim into the line's package when that
/// holds modules too (AF-EDIT-086); a confidence argument's package beside
/// it, into a package that holds an argument (AF-EDIT-087).
fn holder_refusal(document: &Document, plan: &Plan, kind: AcpKind) -> Option<Refusal> {
    match kind {
        AcpKind::Description | AcpKind::LocalGoal => {
            super::takes_nodes(document, &plan.package).err()
        }
        AcpKind::Argument => {
            let holder = document
                .get(plan.package.as_str())
                .and_then(|package| package.parent())
                .map(|parent| parent.id().clone());
            super::takes_modules(document, holder.as_ref()).err()
        }
    }
}

/// W34, W57: the name of the module made for the ACP `identifier`: `name`,
/// or [`Refusal::ModuleNameTaken`] when another module has it. One whose
/// last word is an ACP's number ("Confidence ACP1") is the interface's own,
/// which no one chose: a module kept from an ACP since removed or renamed,
/// or a proposal accepted before this one, may have it. It then ends in
/// `identifier`, or in that and `-2`, `-3` …, as W108 names one: the first
/// that is free (#1771).
fn module_name_for(document: &Document, name: &str, identifier: &str) -> Result<String, Refusal> {
    let checked = |name: &str| super::module::checked_name(document, None, name).map(str::to_owned);
    let refusal = match checked(name) {
        Err(refusal @ Refusal::ModuleNameTaken) => refusal,
        decided => return decided,
    };
    let numbered = |word: &str| {
        word.strip_prefix(ACP_PREFIX).is_some_and(|number| {
            !number.is_empty() && number.bytes().all(|digit| digit.is_ascii_digit())
        })
    };
    let Some((words, _)) = name
        .trim()
        .rsplit_once(' ')
        .filter(|(_, last)| numbered(last))
    else {
        return Err(refusal);
    };
    let own = format!("{words} {identifier}");
    std::iter::once(own.clone())
        .chain((2..).map(|n: u32| format!("{own}-{n}")))
        .find_map(|name| checked(&name).ok())
        .ok_or(refusal)
}

/// W34: adds an ACP of `kind` to `line`, as one batch. The confidence
/// `Claim` is the element answered. A confidence argument's package is named
/// `package_name`, which the interface words, or, when another module has
/// that name and it ends in an ACP's number, the next free one
/// ([`module_name_for`]); a description and a local goal make none.
///
/// # Errors
///
/// What [`acp_choices`] refuses, and for a confidence argument
/// [`Refusal::ModuleNameEmpty`] and [`Refusal::ModuleNameTaken`] for its
/// module's name (W57), as [`AddError::Refused`]; [`AddError::Edit`]
/// when libSACM refused an operation, which is a fault in these rules. The
/// document is then unchanged.
pub fn add_acp(
    document: &mut Document,
    view: &View,
    line: Line<'_>,
    kind: AcpKind,
    package_name: &str,
) -> Result<Added, AddError> {
    let plan = plan(document, view, line).map_err(|refusal| AddError::Refused(own(refusal)))?;
    if let Some(refusal) = holder_refusal(document, &plan, kind) {
        return Err(AddError::Refused(refusal));
    }
    let identifier = Identifiers::of(document, view).next_prefixed(ACP_PREFIX);
    // W57: the name of a module made here is checked as any other's.
    let package_name = match kind {
        AcpKind::Argument => {
            module_name_for(document, package_name, &identifier).map_err(AddError::Refused)?
        }
        AcpKind::Description | AcpKind::LocalGoal => String::new(),
    };
    // A confidence argument's package goes beside the line's, under what
    // holds it, or at the top of the file.
    let holder = document
        .get(plan.package.as_str())
        .and_then(|package| package.parent())
        .map(|parent| parent.id().clone());
    let mut made: Option<String> = None;
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        let package = match kind {
            AcpKind::Description | AcpKind::LocalGoal => plan.package.clone(),
            AcpKind::Argument => {
                let name = LangString::new(&package_name);
                let created = tx.apply(match holder.clone() {
                    Some(parent) => CreateArgumentPackage::new(parent, name),
                    None => CreateArgumentPackage::root(name),
                })?;
                created.created_ids()[0].clone()
            }
        };
        let claim = new_node(tx, &package, ElementKind::Goal, identifier.clone())?;
        // R17: a description, marked so, which the view shows as the ACP.
        // A9: a local goal, marked as made for its ACP, which removing the
        // ACP may delete with it (A10); a goal linked to it is not.
        let mark = match kind {
            AcpKind::Description => Some(ACP_DESCRIPTION),
            AcpKind::LocalGoal => Some(ACP_GOAL),
            AcpKind::Argument => None,
        };
        if let Some(mark) = mark {
            tx.apply(CreateTaggedValue::new(
                claim.clone(),
                LangString::new(ACP_KEY),
                LangString::new(mark),
            ))?;
        }
        // Added, not set: the others it names stay, one of another file too,
        // which is no id of this one (#1771).
        tx.apply(AddReference::new(
            plan.relationship.clone(),
            ReferenceEnd::MetaClaim,
            claim.clone(),
        ))?;
        made = Some(claim.as_str().to_owned());
        Ok(())
    })
    .map_err(AddError::Edit)?;
    let element = made.ok_or(AddError::Refused(Refusal::NotANode))?;
    debug_assert!(
        document
            .get(element.as_str())
            .is_some_and(|claim| claim.kind() == SacmKind::Claim)
    );
    Ok(Added { element, mutation })
}

/// W36: names the goal `claim`, the top goal of an argument package, as an
/// ACP of `line`: the relationship's `metaClaim` gains it, after any it
/// names. A goal W34 made in its line's package loses the mark that says so
/// (A10): it is now linked, and stays when an ACP of it is removed. Nothing
/// else changes.
///
/// # Errors
///
/// What [`acp_choices`] refuses for the goal, and AF-EDIT-035 for a `claim`
/// it does not list, as [`AddError::Refused`]; [`AddError::Edit`] when
/// libSACM refused the operation, which is a fault in these rules. The
/// document is then unchanged.
pub fn link_acp(
    document: &mut Document,
    view: &View,
    line: Line<'_>,
    claim: &str,
) -> Result<BatchMutation, AddError> {
    let plan = plan(document, view, line).map_err(AddError::Refused)?;
    let goal = acp_goals(document, view, line, None)
        .into_iter()
        .find(|goal| goal.claim == claim)
        .ok_or(AddError::Refused(Refusal::NotATopGoal))?;
    if let Some(refusal) = goal.refusal {
        return Err(AddError::Refused(refusal));
    }
    let named = document
        .get(claim)
        .map(|element| element.id().clone())
        .ok_or(AddError::Refused(Refusal::NotATopGoal))?;
    // Each tag that marks it as made for an ACP: a file may hold two.
    let marks: Vec<ElementId> = document
        .get(claim)
        .map(|goal| {
            goal.tagged_values()
                .filter(|tag| {
                    first_content(tag.key()) == Some(ACP_KEY)
                        && first_content(tag.content()) == Some(ACP_GOAL)
                })
                .map(|tag| tag.id().clone())
                .collect()
        })
        .unwrap_or_default();
    edit::batch(document, |tx| -> Result<(), BatchError> {
        tx.apply(AddReference::new(
            plan.relationship.clone(),
            ReferenceEnd::MetaClaim,
            named.clone(),
        ))?;
        for mark in &marks {
            tx.apply(DeleteElement::new(mark.clone()))?;
        }
        Ok(())
    })
    .map_err(AddError::Edit)
}

/// The first value's content of a tagged value's key or content.
fn first_content(text: Option<&sacm::model::MultiLangString>) -> Option<&str> {
    text?.values().first()?.content()
}
