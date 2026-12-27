//! The contract table (GSN v3 §1:4.7.1, Table 2:9-1; the contracts plan's
//! CA14, `docs/roadmap/modular-contracts.md`): a contract module "in textual
//! form (e.g. as a table)", read off the contract module and its
//! participants. Its four parts are Table 2:9-1's: the participant modules,
//! the goals matched between them (§2:9.4.2 step 1), the context and
//! solutions held to be consistent (step 2), and the away element
//! references resolved between the participant modules (step 3). Step 4,
//! the sufficiency of the support, is the reader's judgement on what the
//! table shows.
//!
//! It is derived and read-only: nothing of it is stored in the document,
//! and nothing is edited in it. Each part is read as "The contract table" of
//! the mapping record (`docs/standards/sacm-gsn-mapping.md`) says.

use std::collections::{HashMap, HashSet};

use sacm::model::{Document, ElementKind as SacmKind};

use crate::view::{self, EdgeKind, Node, NodeKind, View};

/// The contract table of one contract module (Table 2:9-1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContractTable {
    /// The SACM id of the `ArgumentPackageBinding` (R30).
    pub contract: String,
    /// Its contract identifier (R28).
    pub identifier: String,
    /// "Participant Modules": each `participantPackage` of the binding, in
    /// the file's order (CA2).
    pub participants: Vec<Participant>,
    /// "Goals Matched Between Participant Modules" (§2:9.4.2 step 1): a row
    /// for each goal requiring support and each goal addressing it, in the
    /// order of the contract module's away goals; one that no away goal
    /// addresses, under which the contract gives no goal and no evidence,
    /// has a row of its own, with no goal addressing it.
    pub matched: Vec<Matched>,
    /// "Collective Context and Solutions of Participant Modules held to be
    /// consistent" (step 2): the away context, assumptions and
    /// justifications of the contract module, then its away solutions.
    pub consistent: Vec<Consistent>,
    /// "Resolved Away element references between participant modules"
    /// (step 3): each away element of one participant module citing an
    /// element of another.
    pub cross_references: Vec<CrossReference>,
}

/// A module as the table names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleAt {
    /// The SACM id of the argument package.
    pub id: String,
    /// Its module identifier (MX5).
    pub identifier: String,
}

/// A participant of the contract (CA2): "Module A {interface x}".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Participant {
    /// The SACM id the binding's `participantPackage` names: an
    /// `ArgumentPackageInterface`, as SACM 2.3 §11.5's OCL asks, or an
    /// argument package, which a file may name.
    pub id: String,
    /// Its identifier (MX5).
    pub identifier: String,
    /// Whether it is an interface; else it is an argument package.
    pub interface: bool,
    /// The module it is the interface of, or the argument package itself;
    /// `None` for an interface that implements nothing, or an id the
    /// document does not hold.
    pub module: Option<ModuleAt>,
}

/// An element of a participant module, as an away element repeats it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cited {
    /// The SACM id of the away element: of the contract module, or, in a
    /// cross reference, of the module referring.
    pub away: String,
    /// The SACM id of the module the away element is held in, whose
    /// diagram draws it: the contract module, or the module referring.
    pub held: Option<String>,
    /// The SACM id of the element it repeats, read through interface
    /// citations (R20).
    pub element: String,
    /// Its kind, identifier, name and statement, as the away element draws
    /// them (MX3).
    pub kind: NodeKind,
    pub identifier: String,
    pub name: Option<String>,
    pub statement: Option<String>,
    /// The `lang` of each, as the away element draws them (#1190): `None`
    /// for one in no language.
    pub name_language: Option<String>,
    pub statement_language: Option<String>,
    /// The module that takes part for it: the participant module whose interface
    /// it is cited through, or else the one holding it, or, when no
    /// participant holds it, the argument package holding it.
    pub module: ModuleAt,
    /// The module that declares it: the participant module holding it, or,
    /// when no participant holds it, the argument package holding it.
    pub declared: ModuleAt,
}

/// A row of the goals matched (§2:9.4.2 step 1): "Goal", "Required by",
/// "Addressed by", "Goal".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Matched {
    /// The goal requiring support: what the away goal above cites.
    pub required: Cited,
    /// The goal addressing it: what the nearest away goal under it in
    /// support cites. `None` for a goal at the top that nothing in the
    /// contract addresses.
    pub addressed: Option<Cited>,
}

/// A row of the context and solutions held to be consistent (step 2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Consistent {
    /// The context, assumption, justification or solution.
    pub element: Cited,
    /// The goals it is context of, or evidence for, as the away goals of
    /// the contract module repeat them, in the view's order.
    pub of: Vec<Cited>,
}

/// A row of the away element references between participant modules
/// (step 3): "Cross Referenced element", "Declared in (owner)",
/// "Referenced from".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrossReference {
    /// The element cited, and the module that declares it.
    pub element: Cited,
    /// The participant module the away element is held in.
    pub referenced_from: ModuleAt,
    /// Whether it is resolved against the published interface (step 3): a
    /// participant interface of the contract publishes it, as AF-GSN-024
    /// counts what may be cited in a contract (CA6). AF-GSN-016 reports one
    /// that no interface of its module publishes, not one that an interface
    /// outside the contract does.
    pub published: bool,
}

/// The contract table of the contract module `contract` (R30), read from
/// `document` as `view`, its whole GSN view, draws it. `None` when
/// `contract` is no contract module the view draws.
pub fn contract_table(document: &Document, view: &View, contract: &str) -> Option<ContractTable> {
    let binding = document
        .get(contract)
        .filter(|element| view::is_contract_module(*element))?;
    let names = view::ModuleNames::new(document);
    let module_at = |id: &str| {
        document.get(id).map(|module| ModuleAt {
            id: id.to_owned(),
            identifier: names.identifier(module),
        })
    };

    // Participant Modules (CA2).
    let participants: Vec<Participant> = binding
        .participant_packages()
        .iter()
        .map(|id| {
            let element = document.get(id.as_str());
            let interface =
                element.is_some_and(|element| element.kind() == SacmKind::ArgumentPackageInterface);
            let module = element.and_then(|element| match element.kind() {
                SacmKind::ArgumentPackageInterface => element
                    .implements()
                    .and_then(|module| module_at(module.as_str())),
                SacmKind::ArgumentPackage => module_at(id.as_str()),
                _ => None,
            });
            Participant {
                id: id.as_str().to_owned(),
                identifier: element
                    .map(|element| names.identifier(element))
                    .unwrap_or_else(|| id.as_str().to_owned()),
                interface,
                module,
            }
        })
        .collect();
    let modules: HashSet<&str> = participants
        .iter()
        .filter_map(|participant| participant.module.as_ref())
        .map(|module| module.id.as_str())
        .collect();
    // The participant module holding the element `id`, at any depth.
    let participant_of = |id: &str| -> Option<&str> {
        let mut holder = document.get(id)?.parent();
        while let Some(container) = holder {
            if let Some(module) = modules.get(container.id().as_str()) {
                return Some(module);
            }
            holder = container.parent();
        }
        None
    };
    // The participant module whose interface it is cited through: the one
    // the user chose where several publish it (W72, #1771).
    let through = |id: &str| -> Option<&str> {
        document
            .get(id)
            .filter(|module| module.kind() == SacmKind::ArgumentPackageInterface)
            .and_then(|interface| modules.get(interface.implements()?.as_str()).copied())
    };
    let cited = |node: &Node| -> Option<Cited> {
        let away = node.away.as_ref()?;
        let declared = participant_of(&away.cites)
            .and_then(module_at)
            .or_else(|| module_at(&away.package))?;
        let module = node
            .contract
            .as_ref()
            .filter(|_| document.contains(away.cites.as_str()))
            .and_then(|_| through(&away.module))
            .and_then(module_at)
            .unwrap_or_else(|| declared.clone());
        Some(Cited {
            away: node.id.clone(),
            held: node.module.clone(),
            element: away.cites.clone(),
            kind: node.kind,
            identifier: node.identifier.clone(),
            name: node.name.clone(),
            statement: node.statement.clone(),
            name_language: node.name_language.clone(),
            statement_language: node.statement_language.clone(),
            module,
            declared,
        })
    };

    let nodes: HashMap<&str, &Node> = view
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node))
        .collect();
    let held = |id: &str| {
        nodes
            .get(id)
            .is_some_and(|node| node.contract.as_deref() == Some(contract))
    };
    let own: Vec<&Node> = view
        .nodes
        .iter()
        .filter(|node| node.contract.as_deref() == Some(contract))
        .collect();
    let lines = view
        .edges
        .iter()
        .filter(|edge| !edge.to_relationship && held(&edge.from) && held(&edge.to));
    let mut support: HashMap<&str, Vec<&str>> = HashMap::new();
    let mut context_of: HashMap<&str, Vec<&str>> = HashMap::new();
    for edge in lines {
        match edge.kind {
            EdgeKind::SupportedBy => {
                support
                    .entry(edge.from.as_str())
                    .or_default()
                    .push(edge.to.as_str());
            }
            EdgeKind::InContextOf => {}
            EdgeKind::Challenge | EdgeKind::Neutral => continue,
        }
        context_of
            .entry(edge.to.as_str())
            .or_default()
            .push(edge.from.as_str());
    }
    let away_goal = |node: &Node| node.kind == NodeKind::Goal && node.away.is_some();

    // Goals Matched (step 1): under each away goal, the nearest away goals
    // in support, through what is no away goal (a Strategy, or a goal of
    // the contract module's own, which a file may hold: CA4, CA5).
    let mut under: Vec<(&Node, Vec<&Node>, bool)> = Vec::new();
    for node in own.iter().copied().filter(|node| away_goal(node)) {
        let mut found: Vec<&Node> = Vec::new();
        let mut evidenced = false;
        let mut seen: HashSet<&str> = HashSet::from([node.id.as_str()]);
        let mut stack: Vec<&str> = support
            .get(node.id.as_str())
            .map(|below| below.iter().rev().copied().collect())
            .unwrap_or_default();
        while let Some(id) = stack.pop() {
            if !seen.insert(id) {
                continue;
            }
            let Some(below) = nodes.get(id) else {
                continue;
            };
            if away_goal(below) {
                found.push(below);
            } else if below.kind == NodeKind::Solution {
                // One step 2 lists, and no other, so that a goal is never
                // missing from both tables: an away solution whose module is
                // known. A Solution of the contract module's own is no
                // evidence a participant gives: SACM 2.3 §11.5 lets a binding
                // hold only citations.
                evidenced |= cited(below).is_some();
            } else if let Some(further) = support.get(id) {
                stack.extend(further.iter().rev().copied());
            }
        }
        under.push((node, found, evidenced));
    }
    // An away goal that another addresses is that one's support, where that
    // one has a row to say so.
    let addresses: HashSet<&str> = under
        .iter()
        .filter(|(node, _, _)| cited(node).is_some())
        .flat_map(|(_, found, _)| found.iter().map(|node| node.id.as_str()))
        .collect();
    let mut matched = Vec::new();
    for (node, found, evidenced) in under {
        let Some(required) = cited(node) else {
            continue;
        };
        let addressing: Vec<Cited> = found.into_iter().filter_map(cited).collect();
        if addressing.is_empty() {
            // One that no away goal above addresses requires support: when
            // nothing here gives it, not even evidence, it is not addressed.
            // One the contract gives evidence alone is matched with no goal;
            // its evidence is held consistent below (step 2).
            if !addresses.contains(node.id.as_str()) && !evidenced {
                matched.push(Matched {
                    required,
                    addressed: None,
                });
            }
            continue;
        }
        matched.extend(addressing.into_iter().map(|addressed| Matched {
            required: required.clone(),
            addressed: Some(addressed),
        }));
    }

    // Context and Solutions held consistent (step 2).
    let contextual = |node: &&Node| {
        matches!(
            node.kind,
            NodeKind::Context | NodeKind::Assumption | NodeKind::Justification
        )
    };
    // The nearest away goals above an element, through what is no away
    // goal, as the matching reads support below one.
    let goals_above = |id: &str| -> Vec<&Node> {
        let mut found: Vec<&Node> = Vec::new();
        let mut seen: HashSet<&str> = HashSet::from([id]);
        let mut stack: Vec<&str> = context_of
            .get(id)
            .map(|above| above.iter().rev().copied().collect())
            .unwrap_or_default();
        while let Some(id) = stack.pop() {
            if !seen.insert(id) {
                continue;
            }
            let Some(above) = nodes.get(id) else {
                continue;
            };
            if away_goal(above) {
                found.push(above);
            } else if let Some(further) = context_of.get(id) {
                stack.extend(further.iter().rev().copied());
            }
        }
        found
    };
    let consistent: Vec<Consistent> = own
        .iter()
        .filter(|node| node.away.is_some() && contextual(node))
        .chain(
            own.iter()
                .filter(|node| node.away.is_some() && node.kind == NodeKind::Solution),
        )
        .filter_map(|node| {
            Some(Consistent {
                element: cited(node)?,
                of: goals_above(node.id.as_str())
                    .into_iter()
                    .filter_map(cited)
                    .collect(),
            })
        })
        .collect();

    // Away element references between participant modules (step 3).
    let may_cite = crate::wellformed::CitedInContract::new(document);
    let cross_references: Vec<CrossReference> = view
        .nodes
        .iter()
        .filter(|node| node.contract.is_none())
        .filter_map(|node| {
            let away = node.away.as_ref()?;
            let from = participant_of(&node.id)?;
            let to = participant_of(&away.cites)?;
            if from == to {
                return None;
            }
            Some(CrossReference {
                element: cited(node)?,
                referenced_from: module_at(from)?,
                published: may_cite.allows(document, away, contract),
            })
        })
        .collect();

    Some(ContractTable {
        contract: contract.to_owned(),
        identifier: names.identifier(binding),
        participants,
        matched,
        consistent,
        cross_references,
    })
}
