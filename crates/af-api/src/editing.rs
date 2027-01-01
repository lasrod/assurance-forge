//! The changes of the argument's nodes and lines, each one command.

use crate::contract::{self, AcpKind, EditResult, ElementKind, History, ViewCode};
use crate::refusals::{
    ARCHITECTURE_READ_ONLY, NOTHING_OPEN, NOTHING_TO_DO, OUT_OF_DATE, not_made, refused,
};
use crate::{Core, convert, gsn_metamodel};
use af_gsn::commands::{self, Challenged, Target};
use af_gsn::view::{self, View};

pub(crate) fn target(parent: Option<&str>) -> Target<'_> {
    parent.map_or(Target::Canvas, Target::Node)
}

/// The node `at`, or with `line` the line from one node to another of the
/// relationship `at`.
pub(crate) fn challenged<'a>(at: &'a str, line: Option<(&'a str, &'a str)>) -> Challenged<'a> {
    match line {
        Some((from, to)) => Challenged::Line {
            relationship: at,
            from,
            to,
        },
        None => Challenged::Node(at),
    }
}

/// The view's codes about one element or relationship.
pub(crate) fn codes(view: &View, id: &str) -> Vec<ViewCode> {
    view.findings
        .iter()
        .filter(|finding| finding.element == id)
        .map(|finding| ViewCode {
            code: finding.code.as_str().to_owned(),
            end: finding.end.clone(),
        })
        .collect()
}

impl Core {
    /// Adds an element of `kind` under the node `parent`, or at the top level
    /// when `None`. `revision` is the one the add menu was made for: an add
    /// chosen from a menu of another revision is refused (AF-EDIT-009), since
    /// the choices it offered may no longer hold. At the top level, it is
    /// refused while the architecture view is shown (AF-EDIT-088).
    pub fn add(&mut self, parent: Option<&str>, kind: ElementKind, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        // Nothing is added in the architecture view (CA13), which holds no
        // argument to add to.
        if open.architecture && parent.is_none() {
            return refused(ARCHITECTURE_READ_ONLY);
        }
        let kind = convert::gsn_element_kind(kind);
        // A top-level Goal goes into the package shown (W9).
        let home = open.package.clone();
        match open
            .session
            .add_in(&open.view, target(parent), kind, home.as_deref())
        {
            Ok((added, record)) => self.changed(&record, Some(added.element)),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            // libSACM refused an operation the rules made: a bug in them, not
            // a mapping decision. The document is unchanged.
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Marks `at` defeated, or clears its defeat (W87, W88), as asked at
    /// `revision`: asked at another, it is refused (AF-EDIT-009).
    /// `Unchanged` when it was that already.
    pub fn set_defeated(
        &mut self,
        at: &str,
        line: Option<(&str, &str)>,
        defeated: bool,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open
            .session
            .set_defeated(&open.view, challenged(at, line), defeated)
        {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Sets the declaration of the relationship `relationship`, a line's,
    /// back to `asserted` (W89, #940), as asked at `revision`: asked at
    /// another, it is refused (AF-EDIT-009). `Unchanged` when it was that
    /// already. Its properties say whether it can be (`clearRefusal`).
    pub fn clear_declaration(&mut self, relationship: &str, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.clear_declaration(&open.view, relationship) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Sets the ball of the line from `from` to `to` of `relationship` to
    /// `kind`, or removes it for `None` (W55), as the menu of `revision`
    /// offered: one asked for at another revision is refused (AF-EDIT-009).
    /// `Unchanged` when it was that already.
    pub fn set_multiplicity(
        &mut self,
        relationship: &str,
        from: &str,
        to: &str,
        kind: Option<contract::MultiplicityKind>,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        let line = commands::Line {
            relationship,
            from,
            to,
        };
        let kind = kind.map(|kind| match kind {
            contract::MultiplicityKind::Many => view::MultiplicityKind::Many,
            contract::MultiplicityKind::Optional => view::MultiplicityKind::Optional,
        });
        match open.session.set_multiplicity(&open.view, line, kind) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Adds an ACP of `kind` to the line from `from` to `to` of
    /// `relationship` (W34), as the menu of `revision` offered: one asked
    /// for at another revision is refused (AF-EDIT-009). A confidence
    /// argument's package is named `package_name`. The confidence Claim is
    /// the element answered.
    pub fn add_acp(
        &mut self,
        relationship: &str,
        from: &str,
        to: &str,
        kind: AcpKind,
        package_name: &str,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        let line = commands::Line {
            relationship,
            from,
            to,
        };
        let kind = match kind {
            AcpKind::Description => commands::AcpKind::Description,
            AcpKind::LocalGoal => commands::AcpKind::LocalGoal,
            AcpKind::Argument => commands::AcpKind::Argument,
        };
        match open.session.add_acp(&open.view, line, kind, package_name) {
            Ok((added, record)) => self.changed(&record, Some(added.element)),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Names the goal `claim`, the top goal of an argument package, as an
    /// ACP of the line from `from` to `to` of `relationship` (W36), as
    /// the menu of `revision` offered: one asked for at another revision is
    /// refused (AF-EDIT-009). Nothing is selected: the goal stays where it
    /// is.
    pub fn link_acp(
        &mut self,
        relationship: &str,
        from: &str,
        to: &str,
        claim: &str,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        let line = commands::Line {
            relationship,
            from,
            to,
        };
        match open.session.link_acp(&open.view, line, claim) {
            Ok(record) => self.changed(&record, None),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Challenges `at`, a node or with `line` a line, with a new element of
    /// `kind` (W29 to W31), as the menu of `revision` offered: one asked for
    /// at another revision is refused (AF-EDIT-009). The new challenger is
    /// the element answered.
    pub fn challenge(
        &mut self,
        at: &str,
        line: Option<(&str, &str)>,
        kind: ElementKind,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        let kind = convert::gsn_element_kind(kind);
        match open
            .session
            .challenge(&open.view, challenged(at, line), kind)
        {
            Ok((added, record)) => self.changed(&record, Some(added.element)),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Adds an away element of `kind` under the node `parent`, citing the
    /// element `cites` of another module (W60 to W62, W66): an away goal
    /// joined by support, or as context when `as_context`; a solution as
    /// evidence; a context, an assumption or a justification as context.
    /// `as_context` is read for an away goal alone. `revision` is the one the add menu was
    /// made for: another is refused (AF-EDIT-009). The away element is the
    /// element answered. In a contract module, `module` is the one whose
    /// interface it cites through, as the user chose it (W72, #1771).
    pub fn add_away(
        &mut self,
        parent: &str,
        kind: ElementKind,
        cites: &str,
        as_context: bool,
        module: Option<&str>,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        let kind = convert::gsn_element_kind(kind);
        // An element of a linked file read is cited by `href` (SF4).
        let linked = open.linked.linked();
        match open
            .session
            .add_away_linked(&open.view, &linked, parent, kind, cites, as_context, module)
        {
            Ok((added, record)) => self.changed(&record, Some(added.element)),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Moves the node with SACM id `id`, with what is under it, under the
    /// node `to`, or to the top level when `None`, as [`Core::move_targets`]
    /// said at `revision`: a move asked for at another revision is refused
    /// (AF-EDIT-009).
    pub fn move_node(&mut self, id: &str, to: Option<&str>, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.move_node(&open.view, id, target(to)) {
            Ok((_, record)) => self.changed(&record, Some(id.to_owned())),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Moves the node with SACM id `id`, with what is under it only through
    /// it, into the module `module` (W105, #1359), as
    /// [`Core::module_targets`] said at `revision`: one asked for at
    /// another revision is refused (AF-EDIT-009). The node stays selected.
    pub fn move_to_module(&mut self, id: &str, module: &str, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.move_to_module(&open.view, id, module) {
            Ok((_, record)) => self.changed(&record, Some(id.to_owned())),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Gives the node with SACM id `id` another parent, or its first, the
    /// node `to`, as [`Core::connect_targets`] said at `revision`: one asked
    /// for at another revision is refused (AF-EDIT-009). `as_context` says
    /// the line where the node takes either (an away goal or a module
    /// reference joined to nothing): true for context, false for support;
    /// read there alone. The node connected is selected.
    pub fn connect_node(
        &mut self,
        id: &str,
        to: &str,
        as_context: Option<bool>,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.connect_node_as(&open.view, id, to, as_context) {
            Ok((_, record)) => self.changed(&record, Some(id.to_owned())),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Connects the node `child` under the node `parent`, from the parent
    /// (W96), as [`Core::connect_children`] said at `revision`: one asked for
    /// at another revision is refused (AF-EDIT-009). An element of another
    /// module is connected by an away element of the parent's module citing
    /// it, the one there joined to nothing or a new one. `as_context` says
    /// the line where the child takes either. The node connected, the child
    /// or its away element, is selected.
    pub fn connect_child(
        &mut self,
        parent: &str,
        child: &str,
        as_context: Option<bool>,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open
            .session
            .connect_child(&open.view, parent, child, as_context)
        {
            Ok((connected, record)) => self.changed(&record, Some(connected.element)),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Moves the challenge the node `id` makes onto the line from `from` to
    /// `to` of `relationship` (W32), as [`Core::move_targets`] said at
    /// `revision`: one asked for at another revision is refused
    /// (AF-EDIT-009).
    pub fn move_to_line(
        &mut self,
        id: &str,
        relationship: &str,
        from: &str,
        to: &str,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open
            .session
            .move_to_line(&open.view, id, relationship, from, to)
        {
            Ok((_, record)) => self.changed(&record, Some(id.to_owned())),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Removes the node with SACM id `id` and what goes with it, as
    /// [`Core::removal`] said at `revision`: a removal asked for at another
    /// revision is refused (AF-EDIT-009), since what it deletes may differ.
    pub fn remove(&mut self, id: &str, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.remove(&open.view, id) {
            Ok((removed, record)) => self.changed(&record, removed.parent),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Removes the ACP that `relationship` carries for the Claim `claim`,
    /// with its description, and with its confidence argument when
    /// `with_argument` (W35), as [`Core::acp_removal`] said at `revision`:
    /// one asked for at another revision is refused (AF-EDIT-009).
    pub fn remove_acp(
        &mut self,
        relationship: &str,
        claim: &str,
        with_argument: bool,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open
            .session
            .remove_acp(&open.view, relationship, claim, with_argument)
        {
            Ok(record) => self.changed(&record, None),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Removes the line from `from` to `to` of `relationship`, the nodes at
    /// its ends staying (W37), as [`Core::line_removal`] said at `revision`:
    /// one asked for at another revision is refused (AF-EDIT-009). The
    /// line's upper end is the element answered, to select.
    pub fn remove_line(
        &mut self,
        relationship: &str,
        from: &str,
        to: &str,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        let line = commands::Line {
            relationship,
            from,
            to,
        };
        match open.session.remove_line(&open.view, line) {
            Ok(record) => self.changed(&record, Some(from.to_owned())),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Renumbers the nodes `elements`, which share one identifier, the
    /// first keeping it (W38), as their problem at `revision` offered: one
    /// asked for at another revision is refused (AF-EDIT-009). The first
    /// node renumbered is the element answered, to select.
    pub fn renumber(&mut self, elements: &[String], revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.renumber(&open.view, elements) {
            Ok(record) => self.changed(&record, elements.get(1).cloned()),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Adds a choice below the Goal with SACM id `id`, over its support
    /// lines (W83), as asked at `revision`; the choice is shown selected.
    pub fn add_choice(&mut self, id: &str, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.add_choice(&open.view, id) {
            Ok((choice, record)) => self.changed(&record, Some(choice)),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Removes the choice with SACM id `id` (W85), as asked at `revision`:
    /// its alternatives stay, under the Goal.
    pub fn remove_choice(&mut self, id: &str, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.remove_choice(&open.view, id) {
            Ok(record) => self.changed(&record, None),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Makes the Strategy `id` the reasoning of the one relationship above
    /// it (W39), as its problem at `revision` offered: one asked for at
    /// another revision is refused (AF-EDIT-009). The Strategy is the
    /// element answered, to select.
    pub fn fold_strategy(&mut self, id: &str, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.fold_strategy(&open.view, id) {
            Ok(record) => self.changed(&record, Some(id.to_owned())),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Marks the Goal or Strategy with SACM id `id` undeveloped, or clears
    /// the mark (W26, W113), as asked at `revision`: asked at another, it is refused
    /// (AF-EDIT-009). `Unchanged` when it was that already.
    pub fn set_undeveloped(&mut self, id: &str, undeveloped: bool, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.set_undeveloped(&open.view, id, undeveloped) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Marks the node with SACM id `id` uninstantiated, or clears the mark
    /// (W54), as asked at `revision`: asked at another, it is refused
    /// (AF-EDIT-009). `Unchanged` when it was that already.
    pub fn set_uninstantiated(
        &mut self,
        id: &str,
        uninstantiated: bool,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open
            .session
            .set_uninstantiated(&open.view, id, uninstantiated)
        {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Makes the node with SACM id `id` public, or clears the mark (W67;
    /// modular plan MX16), as asked at `revision`: asked at another, it is
    /// refused (AF-EDIT-009). `module` names the module to do so in, one of
    /// the node's `publicIn` (W107); its own with none. `Unchanged` when it
    /// was that already.
    pub fn set_public(
        &mut self,
        id: &str,
        public: bool,
        module: Option<&str>,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.set_public(&open.view, id, public, module) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Marks the Goal with SACM id `id` to be supported by contract, or
    /// clears the mark (W70; modular plan MX18), as asked at `revision`:
    /// asked at another, it is refused (AF-EDIT-009). `Unchanged` when it
    /// was that already.
    pub fn set_supported_by_contract(
        &mut self,
        id: &str,
        supported_by_contract: bool,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open
            .session
            .set_supported_by_contract(&open.view, id, supported_by_contract)
        {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Joins the node `id` by context in place of the support line that
    /// `relationship` draws (W27), as the problem list of `revision` offered:
    /// a repair asked for at another revision is refused (AF-EDIT-009).
    pub fn repair_join(&mut self, id: &str, relationship: &str, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.repair_join(&open.view, id, relationship) {
            Ok((_, record)) => self.changed(&record, Some(id.to_owned())),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Takes back the last command: of the case alone, where it is an accept.
    /// [`Core::undo_asked`] is Edit ▸ Undo.
    pub fn undo(&mut self) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open.session.undo() {
            Some(record) => self.changed(&record, None),
            None => refused(NOTHING_TO_DO),
        }
    }

    /// Edit ▸ Undo (#1949): takes back the last command, and, where it is an
    /// accept, opens the proposals it accepted again with it, in one call,
    /// so that nothing comes between; not where Redo has edits to make
    /// again, which opening them would lose. With `asked`, only where the
    /// case is still at that revision, the one Undo was asked at: moved
    /// since, as by an Undo asked just before or an edit just after, nothing
    /// is taken back.
    pub fn undo_asked(&mut self, asked: Option<u32>) -> EditResult {
        if asked.is_some_and(|asked| self.open.is_some() && asked != self.revision) {
            return EditResult::Unchanged;
        }
        let accepted = self
            .open
            .as_ref()
            .map_or_else(Vec::new, crate::Open::undoes_accept);
        let mut result = self.undo();
        if !matches!(result, EditResult::Applied { .. }) {
            return result;
        }
        if let Some(first) = accepted.first()
            && let contract::ReviewResult::Done { unmarked: also, .. } = self.reopen_proposal(first)
            && let EditResult::Applied {
                unmarked, reopened, ..
            } = &mut result
        {
            unmarked.extend(also);
            *reopened = accepted;
        }
        result
    }

    /// Makes again the last command undo took back.
    pub fn redo(&mut self) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open.session.redo() {
            Some(record) => self.changed(&record, None),
            None => refused(NOTHING_TO_DO),
        }
    }

    /// What Edit ▸ Undo and Redo would do. Both false when nothing is open.
    pub fn history(&self) -> History {
        let Some(open) = self.open.as_ref() else {
            return History {
                revision: self.revision,
                ..History::default()
            };
        };
        History {
            revision: self.revision,
            can_undo: open.session.can_undo().is_some(),
            can_redo: open.session.can_redo().is_some(),
            undoes: open.session.can_undo(),
            modified: open.case().is_modified(),
            proposal: open.proposed.as_ref().map(|proposed| proposed.id.clone()),
            takes_back: (open.review.takes_back(open.session.can_undo())).map(str::to_owned),
            takes_back_at: (open.review.takes_back_at(open.session.can_undo()))
                .and_then(|at| u32::try_from(at).ok()),
            review_modified: open.review_modified(),
            review_revision: open.review.revision(),
            pattern: af_gsn::pattern::pattern(open.session.document(), &open.reads).map(|file| {
                convert::pattern_file(file, open.session.document(), &open.view, &open.reads)
            }),
            rebasing: u32::try_from(open.review.waiting()).unwrap_or(u32::MAX),
            read_only: open.read_only.then(|| gsn_metamodel::READ_ONLY.to_owned()),
        }
    }
}
