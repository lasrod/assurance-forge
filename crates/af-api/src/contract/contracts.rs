//! A contract module's participants and its table.

use crate::contract::details::NodeKind;
use serde::Serialize;
#[cfg(feature = "typescript")]
use ts_rs::TS;

/// A module the New Contract Module dialog offers as a participant (W71;
/// contracts plan CA2, CA8).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ContractParticipant {
    /// The argument package's SACM id, which the command names.
    pub id: String,
    /// Its module identifier (MX5).
    pub identifier: String,
    /// Why it cannot take part, or null: `AF-EDIT-083` when it has no
    /// interface, `AF-EDIT-071` when it has several.
    pub refusal: Option<String>,
}

/// The modules a new contract module may relate, at `revision`, in
/// document order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ContractParticipants {
    pub revision: u32,
    pub modules: Vec<ContractParticipant>,
}

/// The contract table of a contract module (GSN v3 Table 2:9-1; contracts
/// plan CA14): derived, read-only, nothing stored. Each part is read as the mapping
/// record's "The contract table" says.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ContractTable {
    /// The document's revision it was read at.
    pub revision: u32,
    /// The SACM id of the contract module (an `ArgumentPackageBinding`).
    pub contract: String,
    /// Its contract identifier (R28).
    pub identifier: String,
    /// "Participant Modules", in the file's order.
    pub participants: Vec<ContractTableParticipant>,
    /// "Goals Matched Between Participant Modules" (§2:9.4.2 step 1).
    pub matched: Vec<ContractTableMatch>,
    /// "Context and Solutions held to be consistent" (step 2).
    pub consistent: Vec<ContractTableHeld>,
    /// "Resolved Away element references between participant modules"
    /// (step 3).
    pub references: Vec<ContractTableReference>,
}

/// A module the contract table names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ContractTableModule {
    /// The SACM id of the argument package.
    pub id: String,
    /// Its module identifier (MX5).
    pub identifier: String,
}

/// A participant of a contract module: an interface and its module.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ContractTableParticipant {
    /// The SACM id the binding names.
    pub id: String,
    /// Its identifier (MX5).
    pub identifier: String,
    /// It is an interface, as SACM 2.3 asks; else an argument package.
    pub interface: bool,
    /// The module it is the interface of, or the package itself; null when
    /// it implements none.
    pub module: Option<ContractTableModule>,
}

/// An element of a participant module that an away element repeats.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ContractTableElement {
    /// The SACM id of the away element, which the diagram draws.
    pub away: String,
    /// The SACM id of the module whose diagram draws the away element: the
    /// contract module, or the participant module referring.
    pub held: Option<String>,
    /// The SACM id of the element it repeats (R20).
    pub element: String,
    pub kind: NodeKind,
    pub identifier: String,
    pub name: Option<String>,
    pub statement: Option<String>,
    /// The `lang` of each, which the table's text takes (#1190). Null for
    /// one in no language.
    pub name_language: Option<String>,
    pub statement_language: Option<String>,
    /// The participant module it is cited through, or else the one that
    /// declares it: what a goal is required or addressed by.
    pub module: ContractTableModule,
    /// The module that declares it: the participant module holding it, or
    /// else the argument package holding it.
    pub declared: ContractTableModule,
}

/// A goal requiring support, and a goal addressing it, or none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ContractTableMatch {
    pub required: ContractTableElement,
    /// Null when nothing in the contract addresses a goal at its top.
    pub addressed: Option<ContractTableElement>,
}

/// A context, assumption, justification or solution held to be consistent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ContractTableHeld {
    pub element: ContractTableElement,
    /// The goals it is context of or evidence for, as the away goals of the
    /// contract module repeat them.
    pub of: Vec<ContractTableElement>,
}

/// An away element of one participant module citing an element of another.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ContractTableReference {
    /// The element cited, and the module declaring it (its owner).
    pub element: ContractTableElement,
    /// The participant module referring to it.
    pub referenced_from: ContractTableModule,
    /// Resolved against the published interface (step 3): a participant
    /// interface publishes it. When no interface of its module publishes
    /// it, AF-GSN-016 also reports the away element in the problem list.
    pub published: bool,
}
