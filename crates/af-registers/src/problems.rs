//! The registers' problems (milestone 3, step 4; PL1 to PL3 and PL11 of
//! `docs/roadmap/milestone-3-problems.md`): AF-REG-001 to 003 of the
//! evidence register, and AF-REG-004 of the CSE register.
//!
//! Each finding names the SACM ids it is about; `af-problems` makes it a
//! problem. None of them reads a text in a language (PL12).

use std::collections::HashSet;

use af_gsn::view::{EdgeKind, NodeKind, View};
use sacm::model::{Document, ElementKind as SacmKind, ReferenceEnd};

use crate::evidence::evidence as evidence_rows;

/// A rule of the registers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// AF-REG-001: a node drawn as a Solution supports and challenges
    /// nothing, and is the source of no relationship in the file, drawn or
    /// not, itself or through an away solution that cites it (MX20).
    EvidenceForNothing,
    /// AF-REG-002: a piece of evidence has no location: it cites no
    /// `Resource` with one, and no other document.
    NoLocation,
    /// AF-REG-003: a `Resource` nothing in the file refers to.
    ResourceUncited,
    /// AF-REG-004: a node drawn as a Goal has no `SupportedBy` line from it
    /// and is not marked undeveloped.
    ClaimWithNoEvidence,
}

impl Rule {
    pub const fn code(self) -> &'static str {
        match self {
            Self::EvidenceForNothing => "AF-REG-001",
            Self::NoLocation => "AF-REG-002",
            Self::ResourceUncited => "AF-REG-003",
            Self::ClaimWithNoEvidence => "AF-REG-004",
        }
    }

    /// A warning, else information (PL3): none is an error.
    pub const fn is_warning(self) -> bool {
        matches!(self, Self::EvidenceForNothing)
    }
}

/// One finding: the rule, and the SACM id of the element it is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub rule: Rule,
    pub element: String,
}

/// The evidence register's findings (AF-REG-001 to 003): for each piece of
/// evidence in document order, whether it is evidence for nothing, then
/// whether it has no location; then each `Resource` nothing refers to, in
/// document order.
pub fn evidence(document: &Document, view: &View) -> Vec<Finding> {
    // The language reads no location's presence: T3 falls back to any value.
    let mut found: Vec<Finding> = Vec::new();
    // A relationship the view does not draw (AF-VIEW-008, 009) still makes
    // a node evidence for something.
    let source = |id: &str| {
        document
            .referrers(id)
            .iter()
            .any(|referrer| referrer.end() == ReferenceEnd::Source)
    };
    // MX20: evidence an away solution cites is evidence for what the away
    // solution supports or challenges, as the CSE register pairs it.
    let through_away: HashSet<&str> = view
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKind::Solution && source(&node.id))
        .filter_map(|node| node.away.as_ref())
        .map(|away| away.cites.as_str())
        .collect();
    for row in evidence_rows(document, view, "en") {
        if row.supports.is_empty()
            && row.challenges.is_empty()
            && !source(&row.id)
            && !through_away.contains(row.id.as_str())
        {
            found.push(Finding {
                rule: Rule::EvidenceForNothing,
                element: row.id.clone(),
            });
        }
        if row.locations.is_empty() && row.hrefs.is_empty() {
            found.push(Finding {
                rule: Rule::NoLocation,
                element: row.id,
            });
        }
    }
    found.extend(
        document
            .elements()
            .filter(|element| element.kind() == SacmKind::Resource)
            .filter(|element| document.referrers(element.id().as_str()).is_empty())
            .map(|element| Finding {
                rule: Rule::ResourceUncited,
                element: element.id().as_str().to_owned(),
            }),
    );
    found
}

/// The CSE register's findings (AF-REG-004): each Goal, in the view's
/// order, that no `SupportedBy` line leaves and that is not marked
/// undeveloped or to be supported by contract (R29, MX18). A challenge and context are not support. A node of another
/// package drawn in this one is not reported, nor is an away goal: it is
/// supported in the module it cites, and nothing goes under it here
/// (§1:4.3.2, AF-GSN-014; MX20, "reviewed where it belongs").
pub fn cse(view: &View) -> Vec<Finding> {
    // A defeated line (DF4) supports nothing, as when it was drawn neutral
    // before the challenges plan's G5.
    let supported: HashSet<&str> = view
        .edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::SupportedBy && !edge.defeated)
        .map(|edge| edge.from.as_str())
        .collect();
    view.nodes
        .iter()
        .filter(|node| {
            node.kind == NodeKind::Goal
                && !node.needs_support()
                && node.elsewhere.is_none()
                && node.away.is_none()
        })
        .filter(|node| !supported.contains(node.id.as_str()))
        .map(|node| Finding {
            rule: Rule::ClaimWithNoEvidence,
            element: node.id.clone(),
        })
        .collect()
}
