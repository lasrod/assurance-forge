//! `find` as an agent asks it (FN16): the interface's search, with its rows
//! in one sequence, in pages.

use std::hash::{DefaultHasher, Hash, Hasher};

use crate::agent::{refused, word};
use crate::contract::{
    FindExcerpt, FindFilters, FindGroupCount, FindGroupKind, FindHit, FindItemKind, FindKind,
    FindNode, FindState, NodeKind,
};
use crate::{Core, count};
use af_agent::{
    FindAnswer, FindRequest, FindRow, FoundCount, FoundInstead, FoundNode, FoundText, Of, Refusal,
    codes,
};
use af_terms::text::is_same_language;

/// The kinds an agent asks for, but a problem, which its `problems` lists,
/// and the symbols of a view of modules, which are no elements.
const KINDS: [(&str, FindKind); 17] = [
    ("goal", FindKind::Element(NodeKind::Goal)),
    ("strategy", FindKind::Element(NodeKind::Strategy)),
    ("solution", FindKind::Element(NodeKind::Solution)),
    ("context", FindKind::Element(NodeKind::Context)),
    ("assumption", FindKind::Element(NodeKind::Assumption)),
    ("justification", FindKind::Element(NodeKind::Justification)),
    (
        "moduleReference",
        FindKind::Element(NodeKind::ModuleReference),
    ),
    (
        "contractReference",
        FindKind::Element(NodeKind::ContractReference),
    ),
    ("choice", FindKind::Element(NodeKind::Choice)),
    ("neutral", FindKind::Element(NodeKind::Neutral)),
    ("term", FindKind::Item(FindItemKind::Term)),
    ("module", FindKind::Item(FindItemKind::CaseModule)),
    ("line", FindKind::Item(FindItemKind::Line)),
    ("claimPoint", FindKind::Item(FindItemKind::ClaimPoint)),
    ("pattern", FindKind::Item(FindItemKind::PatternPackage)),
    ("finding", FindKind::Item(FindItemKind::Finding)),
    ("proposal", FindKind::Item(FindItemKind::Proposal)),
];

const STATES: [FindState; 4] = [
    FindState::Undeveloped,
    FindState::SupportedByContract,
    FindState::Uninstantiated,
    FindState::Defeated,
];

impl Core {
    pub(crate) fn agent_find(&self, of: Of, asked: &FindRequest) -> Result<FindAnswer, Refusal> {
        let limit = af_agent::limit(asked.limit)?;
        // A list with nothing in it allows nothing, as it is put. Taken for
        // no filter, it would answer with what was meant to be left out.
        let lists = [
            ("kind", &asked.kind),
            ("state", &asked.state),
            ("module", &asked.module),
            ("language", &asked.language),
            ("under", &asked.under),
        ];
        let is_empty = |list: &Option<Vec<String>>| list.as_ref().is_some_and(Vec::is_empty);
        if let Some((name, _)) = lists.into_iter().find(|(_, list)| is_empty(list)) {
            return Err(refused(codes::ARGUMENT, vec![name.to_owned()]));
        }
        let filters = filters(asked)?;
        let typed = asked.text.as_deref().unwrap_or_default();
        // Text that holds no word, blank or not, finds nothing, or with a
        // filter all that it allows, and says neither.
        let is_nothing = match asked.text {
            Some(_) => !af_find::is_too_long(typed) && !af_find::has_words(typed),
            None => filters == FindFilters::default(),
        };
        if is_nothing {
            return Err(refused(codes::ARGUMENT, vec!["text".to_owned()]));
        }
        let state = self.find_state(&of, asked);
        let from = af_agent::read_cursor(asked.cursor.as_deref(), "find", &state)?;
        // The rows are the groups' in turn: as many of each as the page ends
        // at are enough, wherever a group ends.
        let end = from.saturating_add(limit);
        let found = self
            .find_in(typed, count(end), &filters, None, false)
            .ok_or_else(|| refused(codes::NO_CASE, Vec::new()))?;
        if found.too_long {
            return Err(refused(codes::ARGUMENT, vec!["text".to_owned()]));
        }
        // What the case does not have allows nothing, which would read as
        // nothing there.
        if let Some(gone) = found.gone.first() {
            let is_module = found.lists.modules.iter().any(|it| it.module.id == *gone);
            let argument = match filters.modules.contains(gone) && !is_module {
                true => "module",
                false => "under",
            };
            return Err(unknown(argument, gone));
        }
        let has = |tag: &&String| {
            let languages = found.lists.languages.iter();
            languages
                .into_iter()
                .any(|offered| is_same_language(&offered.language, tag))
        };
        if let Some(tag) = filters.languages.iter().find(|tag| !has(tag)) {
            return Err(unknown("language", tag));
        }

        let total: u32 = found.groups.iter().map(|group| group.count).sum();
        let groups = found.groups.iter().map(|group| FoundCount {
            name: word(&group.kind),
            count: group.count,
        });
        let groups = groups.collect();
        let is_filtered = filters != FindFilters::default();
        let without_filters = found.unfiltered.iter().filter(|_| is_filtered);
        let rows = found.groups.into_iter().flat_map(|group| {
            let kind = group.kind;
            group.hits.into_iter().map(move |hit| row(kind, hit))
        });
        Ok(FindAnswer {
            of,
            total,
            groups,
            without_filters: without_filters.map(counted).collect(),
            nowhere: found.nowhere,
            looked: found
                .looked
                .iter()
                .map(|looked| FoundCount {
                    name: word(&looked.what),
                    count: looked.count,
                })
                .collect(),
            not_searched: found.not_searched.iter().map(word).collect(),
            rows: rows.skip(from).take(limit).collect(),
            next: (count(end) < total).then(|| af_agent::cursor("find", &state, end)),
        })
    }

    /// What a cursor is of: the case and the review as they are, and what was
    /// asked, as another search has other rows.
    fn find_state(&self, of: &Of, asked: &FindRequest) -> String {
        let review = self.open.as_ref().map_or(0, |open| open.review.revision());
        let mut hasher = DefaultHasher::new();
        asked.text.hash(&mut hasher);
        for list in [
            &asked.kind,
            &asked.state,
            &asked.module,
            &asked.language,
            &asked.under,
        ] {
            list.hash(&mut hasher);
        }
        format!("{}.r{review}.{:x}", of.state, hasher.finish())
    }
}

fn filters(asked: &FindRequest) -> Result<FindFilters, Refusal> {
    let kinds = asked.kind.iter().flatten().map(|given| {
        let known = KINDS.iter().find(|(word, _)| word == given);
        known
            .map(|(_, kind)| *kind)
            .ok_or_else(|| unknown("kind", given))
    });
    let states = asked.state.iter().flatten().map(|given| {
        let known = STATES.into_iter().find(|state| word(state) == *given);
        known.ok_or_else(|| unknown("state", given))
    });
    Ok(FindFilters {
        kinds: kinds.collect::<Result<_, _>>()?,
        states: states.collect::<Result<_, _>>()?,
        modules: asked.module.clone().unwrap_or_default(),
        languages: asked.language.clone().unwrap_or_default(),
        under: asked.under.clone().unwrap_or_default(),
    })
}

fn unknown(argument: &str, given: &str) -> Refusal {
    refused(codes::ARGUMENT, vec![argument.to_owned(), given.to_owned()])
}

fn counted(group: &FindGroupCount) -> FoundCount {
    FoundCount {
        name: word(&group.kind),
        count: group.count,
    }
}

fn row(group: FindGroupKind, hit: FindHit) -> FindRow {
    let known = KINDS.iter().find(|(_, kind)| *kind == hit.kind);
    let kind = known.map_or_else(|| word(&hit.kind), |(word, _)| (*word).to_owned());
    let (line, description) = match hit.point {
        Some(point) => (Some(point.line), point.is_description),
        None => (None, false),
    };
    FindRow {
        group: word(&group),
        kind,
        id: hit.id,
        identifier: hit.identifier,
        name: hit.name,
        module: hit.module.map(node),
        pattern: hit.pattern.map(node),
        under: hit.parents.into_iter().map(node).collect(),
        more_under: (hit.more_parents > 0).then_some(hit.more_parents),
        on: hit.on.into_iter().map(node).collect(),
        glossary: hit.within,
        line,
        description,
        standing: hit.standing.as_ref().map(word),
        states: hit.states.iter().map(word).collect(),
        text: hit.excerpt.map(text),
        lacks: hit.lacks,
        instead: hit
            .through
            .into_iter()
            .map(|through| FoundInstead {
                how: word(&through.how),
                asked: through.typed,
                found: through.found,
            })
            .collect(),
    }
}

fn node(node: FindNode) -> FoundNode {
    FoundNode {
        id: node.id,
        identifier: node.identifier,
    }
}

fn text(excerpt: FindExcerpt) -> FoundText {
    FoundText {
        field: word(&excerpt.field),
        language: excerpt.language.filter(|language| !language.is_empty()),
        cut: excerpt.starts_late || excerpt.ends_early,
        text: excerpt.pieces.into_iter().map(|piece| piece.text).collect(),
    }
}
