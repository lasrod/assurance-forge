//! The answers as the core found them before P3's fixes of RS11
//! (`docs/roadmap/responsiveness.md`), kept to check that every answer is
//! the same: within [`with`], each is found as it was.

use std::cell::Cell;

use af_gsn::view::View;

use crate::contract::RemovalNode;
use crate::convert;

thread_local! {
    static SEARCHING: Cell<bool> = const { Cell::new(false) };
}

/// Whether the answers are found as before the fixes.
pub(crate) fn searching() -> bool {
    SEARCHING.with(Cell::get)
}

/// `run`, with every answer of this crate found as before the fixes. The
/// lookups of `af-gsn` are checked in its own tests, with its own switch.
pub(crate) fn with<T>(run: impl FnOnce() -> T) -> T {
    SEARCHING.with(|searching| searching.set(true));
    let answer = run();
    SEARCHING.with(|searching| searching.set(false));
    answer
}

/// A node, or an ACP's description, as a removal listed it: searched for.
pub(crate) fn removal_node(view: &View, id: &str) -> Option<RemovalNode> {
    let node = view
        .nodes
        .iter()
        .chain(&view.descriptions)
        .find(|node| node.id == id)?;
    Some(RemovalNode {
        acp_description: view
            .descriptions
            .iter()
            .any(|described| described.id == node.id),
        id: node.id.clone(),
        kind: convert::node_kind(node.kind),
        identifier: node.identifier.clone(),
        name: node.name.clone(),
        statement: node.statement.clone(),
    })
}
