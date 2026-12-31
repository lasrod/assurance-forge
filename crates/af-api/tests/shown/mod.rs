//! A finding as it is, as the page shows it to who decides on it.

use af_api::Core;
use af_api::contract::{FindingShown, FindingStatus, ResolvedShown, WordShown};

/// What the finding `id` says now; `None` for no such finding.
pub fn shown(core: &Core, id: &str) -> Option<FindingShown> {
    let review = core.review()?;
    let now = (review.findings.into_iter()).find(|finding| finding.id == id)?;
    Some(FindingShown {
        node: now.node.id,
        guidelines: now.guidelines,
        problem: now.problem,
        repair: now.repair,
        doubt: now.doubt,
        resolved: match now.status {
            FindingStatus::Resolved {
                by, note, outcome, ..
            } => Some(ResolvedShown { by, note, outcome }),
            _ => None,
        },
        no_longer_applies: now.no_longer_applies.map(|said| WordShown {
            at: said.at,
            by: said.by,
            client: said.client,
            reason: said.reason,
            against: said.against,
        }),
    })
}
