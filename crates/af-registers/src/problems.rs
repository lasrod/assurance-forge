//! The registers' problems (milestone 3, step 4; PL1 to PL3 and PL11 of
//! `docs/roadmap/milestone-3-problems.md`): AF-REG-001 to 003 and 005 of
//! the evidence register. The CSE register's AF-REG-004, a Goal with nothing
//! under it, is gone (PF6 of `docs/roadmap/problem-filters.md`, #1329):
//! SCCG's EV.1 pre-check reports a claim so, and GSN's AF-GSN-037 a counter
//! goal.
//!
//! Each finding names the SACM ids it is about; `af-problems` makes it a
//! problem. None of them reads a text in a language (PL12).

use std::collections::HashSet;

use af_gsn::view::{NodeKind, View};
use sacm::model::{Document, ElementKind as SacmKind, ReferenceEnd, SacmElement};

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
    /// AF-REG-003: a `Resource` nothing in the file refers to, in a file
    /// that names nothing by an `XPointer` into itself, which libSACM never
    /// evaluates (`edit::Hrefs::xpointer`, #1407). What another file may
    /// cite is #1409.
    ResourceUncited,
    /// AF-REG-005: an `Artifact` nothing in the file refers to: no
    /// evidence cites it, and no relationship or other element names it
    /// (#1380); and that takes no part in how modules link and no other
    /// file may cite unseen: only an `edit::plain_artifact`, and none in a
    /// file that names anything by an `href` (`edit::Hrefs::any`):
    /// another file (SF5), or an `XPointer` into this one, which libSACM
    /// never evaluates. Removing a Solution never removes what it cited, so this is
    /// what it leaves. AF-REG-004, retired (#1329), is not reused.
    ArtifactUncited,
}

impl Rule {
    pub const fn code(self) -> &'static str {
        match self {
            Self::EvidenceForNothing => "AF-REG-001",
            Self::NoLocation => "AF-REG-002",
            Self::ResourceUncited => "AF-REG-003",
            Self::ArtifactUncited => "AF-REG-005",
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

/// The evidence register's findings (AF-REG-001 to 003 and 005): for each
/// piece of evidence in document order, whether it is evidence for nothing,
/// then whether it has no location; then each `Resource` and each
/// `Artifact` nothing refers to, in document order.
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
    let uncited: Vec<(SacmElement<'_>, Rule)> = document
        .elements()
        .filter_map(|element| match element.kind() {
            SacmKind::Resource => Some((element, Rule::ResourceUncited)),
            SacmKind::Artifact => Some((element, Rule::ArtifactUncited)),
            _ => None,
        })
        // W106: a report's own record of what it covers cites nothing.
        .filter(|(element, _)| {
            let referrers = document.referrers(element.id().as_str());
            referrers.is_empty() || {
                let own = crate::covers::own(document, element.id().as_str());
                referrers
                    .iter()
                    .all(|referrer| own.contains(referrer.holder().id()))
            }
        })
        // W103: only an Artifact that takes no part in how modules link,
        // the same predicate its removal asks.
        .filter(|(element, rule)| {
            *rule != Rule::ArtifactUncited
                || crate::edit::plain_artifact(document, element.id().as_str())
        })
        .collect();
    // W103: nor one in a file that names something by an href, which this
    // file cannot show cites nothing: into another file (SF5) or an
    // XPointer into this one. W52: nor a Resource in a file with such an
    // XPointer. That reads every element, so it is asked once, and only
    // when something here is cited by nothing.
    let hrefs = if uncited.is_empty() {
        crate::edit::Hrefs::default()
    } else {
        crate::edit::hrefs(document)
    };
    found.extend(
        uncited
            .into_iter()
            .filter(|(_, rule)| match rule {
                Rule::ArtifactUncited => !hrefs.any,
                _ => !hrefs.xpointer,
            })
            .map(|(element, rule)| Finding {
                rule,
                element: element.id().as_str().to_owned(),
            }),
    );
    found
}
