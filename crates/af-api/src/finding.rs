//! A search of the open case (#1918), by `af-find`.

use std::sync::Arc;

use crate::contract::{
    FindExcerpt, FindField, FindFilters, FindGroup, FindGroupCount, FindGroupKind, FindHit,
    FindKindOffered, FindLanguageOffered, FindLists, FindModuleOffered, FindNode, FindNotSearched,
    FindPiece, FindState, FindStateOffered, FindUnderOffered, Found,
};
use crate::{Core, convert, count, kept};

impl Core {
    /// Looks for `typed` in the case shown, whichever module the diagram is
    /// of (FN2), among what `filters` allow, and gives at most `limit` results
    /// a group, each group with its full count. The results are counted under
    /// the element `near` too, the one selected. `None` when nothing is open.
    pub fn find(
        &self,
        typed: &str,
        limit: u32,
        filters: &FindFilters,
        near: Option<&str>,
    ) -> Option<Found> {
        let open = self.open.as_ref()?;
        // Nothing is read for what is refused.
        if af_find::is_too_long(typed) {
            return Some(self.found(true, 0, af_find::Found::default()));
        }
        let texts = kept(&open.kept.find, || {
            let texts = af_find::Texts::new(open.session.document(), &open.view);
            Some(Arc::new(texts))
        })?;
        let limit = usize::try_from(limit).unwrap_or(usize::MAX);
        let filters = af_find::Filters {
            kinds: filters
                .kinds
                .iter()
                .copied()
                .map(convert::view_kind)
                .collect(),
            states: filters.states.iter().copied().map(state_of).collect(),
            modules: filters.modules.clone(),
            languages: filters.languages.clone(),
            under: filters.under.clone(),
        };
        let search = af_find::Search {
            reads: &open.reads,
            limit,
            filters: &filters,
            near,
        };
        let found = af_find::find(&texts, typed, search).ok()?;
        Some(self.found(false, texts.len(), found))
    }

    fn found(&self, too_long: bool, elements: usize, found: af_find::Found) -> Found {
        let searched = af_find::SEARCHED.into_iter().map(field);
        let not_searched = af_find::NOT_SEARCHED.into_iter().map(not_searched);
        Found {
            revision: self.revision,
            too_long,
            longest: count(af_find::LONGEST),
            groups: found.groups.into_iter().map(group).collect(),
            nowhere: found.nowhere,
            unfiltered: found
                .unfiltered
                .into_iter()
                .map(|(kind, many)| FindGroupCount {
                    kind: group_kind(kind),
                    count: count(many),
                })
                .collect(),
            lists: lists(found.lists),
            gone: found.gone,
            elements: count(elements),
            searched: searched.filter(|_| !too_long).collect(),
            not_searched: not_searched.filter(|_| !too_long).collect(),
        }
    }
}

fn group(group: af_find::Group) -> FindGroup {
    FindGroup {
        kind: group_kind(group.kind),
        count: count(group.count),
        hits: group.hits.into_iter().map(hit).collect(),
    }
}

fn group_kind(kind: af_find::GroupKind) -> FindGroupKind {
    match kind {
        af_find::GroupKind::Identifier => FindGroupKind::Identifier,
        af_find::GroupKind::Cites => FindGroupKind::Cites,
        af_find::GroupKind::AllWords => FindGroupKind::AllWords,
        af_find::GroupKind::SomeWords => FindGroupKind::SomeWords,
        af_find::GroupKind::Filtered => FindGroupKind::Filtered,
    }
}

fn lists(lists: af_find::Lists) -> FindLists {
    let kinds = lists.kinds.into_iter().map(|(kind, many)| FindKindOffered {
        kind: convert::node_kind(kind),
        count: count(many),
    });
    let states = lists.states.into_iter();
    let states = states.map(|(state, many)| FindStateOffered {
        state: found_state(state),
        count: count(many),
    });
    let modules = lists.modules.into_iter().map(|module| FindModuleOffered {
        module: node((module.id, module.identifier)),
        holder: module.holder,
        count: count(module.count),
    });
    let languages = lists.languages.into_iter();
    let languages = languages.map(|(language, many)| FindLanguageOffered {
        language,
        count: count(many),
    });
    let under = lists.under.into_iter().map(|under| FindUnderOffered {
        element: node((under.id, under.identifier)),
        count: count(under.count),
    });
    FindLists {
        kinds: kinds.collect(),
        states: states.collect(),
        modules: modules.collect(),
        languages: languages.collect(),
        under: under.collect(),
    }
}

fn state_of(state: FindState) -> af_find::State {
    match state {
        FindState::Undeveloped => af_find::State::Undeveloped,
        FindState::SupportedByContract => af_find::State::SupportedByContract,
        FindState::Uninstantiated => af_find::State::Uninstantiated,
        FindState::Defeated => af_find::State::Defeated,
    }
}

fn found_state(state: af_find::State) -> FindState {
    match state {
        af_find::State::Undeveloped => FindState::Undeveloped,
        af_find::State::SupportedByContract => FindState::SupportedByContract,
        af_find::State::Uninstantiated => FindState::Uninstantiated,
        af_find::State::Defeated => FindState::Defeated,
    }
}

fn hit(hit: af_find::Hit) -> FindHit {
    FindHit {
        id: hit.id,
        kind: convert::node_kind(hit.kind),
        identifier: hit.identifier,
        name: hit.name,
        name_language: hit.name_language,
        module: hit.module.map(node),
        parents: hit.parents.into_iter().map(node).collect(),
        more_parents: count(hit.more_parents),
        excerpt: hit.excerpt.map(|excerpt| FindExcerpt {
            field: field(excerpt.field),
            language: excerpt.language,
            starts_late: excerpt.starts_late,
            ends_early: excerpt.ends_early,
            pieces: excerpt
                .pieces
                .into_iter()
                .map(|piece| FindPiece {
                    text: piece.text,
                    found: piece.found,
                })
                .collect(),
        }),
        lacks: hit.lacks,
    }
}

fn node((id, identifier): (String, String)) -> FindNode {
    FindNode { id, identifier }
}

fn field(field: af_find::Field) -> FindField {
    match field {
        af_find::Field::Identifier => FindField::Identifier,
        af_find::Field::Name => FindField::Name,
        af_find::Field::Statement => FindField::Statement,
        af_find::Field::Description => FindField::Description,
        af_find::Field::Cited => FindField::Cited,
        af_find::Field::Location => FindField::Location,
    }
}

fn not_searched(what: af_find::NotSearched) -> FindNotSearched {
    use af_find::NotSearched as N;
    match what {
        N::LinkedContents => FindNotSearched::LinkedContents,
        N::Uncited => FindNotSearched::Uncited,
        N::Glossary => FindNotSearched::Glossary,
        N::Modules => FindNotSearched::Modules,
        N::Relationships => FindNotSearched::Relationships,
        N::Review => FindNotSearched::Review,
        N::Problems => FindNotSearched::Problems,
        N::PatternPackages => FindNotSearched::PatternPackages,
        N::NotDrawn => FindNotSearched::NotDrawn,
    }
}
