//! A search of the open case (#1918), by `af-find`: of its document, and of
//! the review and the problem list, which are not in its file.

use std::sync::Arc;

use crate::contract::{
    FindConnected, FindConnectedTo, FindConnection, FindConnections, FindDrawn, FindExcerpt,
    FindField, FindFilters, FindGroup, FindGroupCount, FindGroupKind, FindHit, FindHow,
    FindItemKind, FindKind, FindKindOffered, FindLanguageOffered, FindLists, FindLooked,
    FindModuleOffered, FindNode, FindNotSearched, FindPart, FindPiece, FindPoint, FindProblem,
    FindProblems, FindRelation, FindStanding, FindState, FindStateOffered, FindThings, FindThrough,
    FindUnderOffered, FindingStatus, Found, ProblemSeverity, ProposalState, ProposalStatus, Review,
};
use crate::{Core, convert, count};
use af_find::{Field, Item, Kind};

/// The texts of a search, and what they were made of beside the document.
pub(crate) struct Kept {
    /// Those of the document alone.
    case: Arc<af_find::Texts>,
    review: u32,
    problems: Option<u32>,
    made: Arc<Made>,
}

struct Made {
    texts: af_find::Texts,
    /// The problem list is among them.
    has_problems: bool,
    /// How each item handed in stands, by its place among them.
    standings: Vec<FindStanding>,
}

/// The problem list as it was last handed in.
#[derive(Default)]
pub(crate) struct Problems {
    handed: Option<FindProblems>,
    /// Goes up with every list that says something else.
    stamp: u32,
}

impl Core {
    /// Takes the problem list in words, for a search to look through: kept
    /// until another is handed in, and used at its revision alone.
    pub fn find_in_problems(&mut self, problems: FindProblems) {
        let Some(open) = self.open.as_mut() else {
            return;
        };
        let last = &mut open.find_problems;
        if last.handed.as_ref() != Some(&problems) {
            last.handed = Some(problems);
            last.stamp = last.stamp.wrapping_add(1);
        }
    }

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
        self.find_in(typed, limit, filters, near, true)
    }

    /// [`Core::find`], in the problem list handed in only when `has_problems`.
    pub(crate) fn find_in(
        &self,
        typed: &str,
        limit: u32,
        filters: &FindFilters,
        near: Option<&str>,
        has_problems: bool,
    ) -> Option<Found> {
        let open = self.open.as_ref()?;
        // Nothing is read for what is refused.
        if af_find::is_too_long(typed) {
            return Some(self.found(None, af_find::Found::default()));
        }
        let made = self.find_made(has_problems)?;
        let limit = usize::try_from(limit).unwrap_or(usize::MAX);
        let filters = af_find::Filters {
            kinds: filters.kinds.iter().copied().map(kind_of).collect(),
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
        let found = af_find::find(&made.texts, typed, search).ok()?;
        Some(self.found(Some(&made), found))
    }

    /// What the element `id` is connected to, one step away: nothing of what
    /// is no element, or is there no more. `None` when nothing is open.
    pub fn connections(&self, id: &str) -> Option<Vec<FindConnections>> {
        let made = self.find_made(true)?;
        let reads = &self.open.as_ref()?.reads;
        let all = af_find::connections(&made.texts, id, reads).into_iter();
        let all = all.map(|each| FindConnections {
            relation: relation(each.relation),
            to: each.to.into_iter().map(connection).collect(),
        });
        Some(all.collect())
    }

    /// The texts of the case and the review as they are now, and of the
    /// problems when `has_problems` and they were handed in.
    fn find_made(&self, has_problems: bool) -> Option<Arc<Made>> {
        let open = self.open.as_ref()?;
        let review = open.review.revision();
        let handed = open.find_problems.handed.as_ref();
        let handed = handed.filter(|handed| has_problems && handed.revision == self.revision);
        let problems = handed.map(|_| open.find_problems.stamp);
        let is_now = |kept: &&Kept| kept.review == review && kept.problems == problems;
        if let Some(kept) = open.kept.find.borrow().as_ref().filter(is_now) {
            return Some(Arc::clone(&kept.made));
        }
        let (items, standings) = self
            .review()
            .iter()
            .flat_map(reviewed)
            .chain(
                handed
                    .iter()
                    .flat_map(|handed| &handed.problems)
                    .map(problem),
            )
            .unzip::<Item, FindStanding, Vec<_>, Vec<_>>();
        let case = match open.kept.find.borrow().as_ref() {
            Some(kept) => Arc::clone(&kept.case),
            None => {
                let document = open.session.document();
                Arc::new(af_find::Texts::new(document, &open.view, &open.reads))
            }
        };
        let texts = case.and(&items);
        let made = Arc::new(Made {
            texts,
            has_problems: handed.is_some(),
            standings,
        });
        open.kept.find.replace(Some(Kept {
            case,
            review,
            problems,
            made: Arc::clone(&made),
        }));
        Some(made)
    }

    /// The answer, of the texts `made`: of none when too much was typed.
    fn found(&self, made: Option<&Arc<Made>>, found: af_find::Found) -> Found {
        let open = self.open.as_ref();
        let looked = made.map(|made| made.texts.looked()).unwrap_or_default();
        let standings = made
            .map(|made| made.standings.as_slice())
            .unwrap_or_default();
        let has_problems = made.is_some_and(|made| made.has_problems);
        let not_searched = af_find::NOT_SEARCHED
            .into_iter()
            .chain((!has_problems).then_some(af_find::NotSearched::Problems));
        Found {
            revision: self.revision,
            review_revision: open.map_or(0, |open| open.review.revision()),
            too_long: made.is_none(),
            longest: count(af_find::LONGEST),
            groups: found
                .groups
                .into_iter()
                .map(|each| group(each, standings))
                .collect(),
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
            drawn: FindDrawn {
                whole: found.drawn.whole.into_iter().collect(),
                part: found.drawn.part.into_iter().collect(),
            },
            looked: looked
                .iter()
                .map(|&(what, many)| FindLooked {
                    what: things(what),
                    count: count(many),
                })
                .collect(),
            not_searched: not_searched
                .filter(|_| made.is_some())
                .map(self::not_searched)
                .collect(),
        }
    }
}

/// In no language known: what a person or an agent wrote of a case, and a
/// problem's words, which are in the interface's.
const NO_LANGUAGE: Option<&str> = Some("");

/// The findings and the proposals of `review`, settled or not, in its order.
fn reviewed(review: &Review) -> Vec<(Item, FindStanding)> {
    let findings = review.findings.iter().map(|finding| {
        let mut item = Item::new(Kind::Finding, &finding.id, &finding.id)
            .with(Field::Statement, Some(&finding.problem), NO_LANGUAGE)
            .with(Field::Description, finding.repair.as_deref(), NO_LANGUAGE);
        if let Some(said) = &finding.no_longer_applies {
            item = item.with(Field::Description, Some(&said.reason), NO_LANGUAGE);
        }
        item.on = vec![finding.node.id.clone()];
        let standing = match &finding.status {
            FindingStatus::Open => FindStanding::Open,
            FindingStatus::Withdrawn { .. } => FindStanding::Withdrawn,
            // A challenge recorded whose counter goal is gone is open again
            // (CR7), as the review shows it, and how it was settled is no
            // longer so.
            FindingStatus::Resolved { .. } if finding.recorded_gone == Some(true) => {
                FindStanding::Open
            }
            FindingStatus::Resolved { note, .. } => {
                item = item.with(Field::Description, note.as_deref(), NO_LANGUAGE);
                FindStanding::Resolved
            }
        };
        (item, standing)
    });
    let proposals = review.proposals.iter().map(|proposal| {
        let mut item = Item::new(Kind::Proposal, &proposal.id, &proposal.id).with(
            Field::Statement,
            proposal.why.as_deref(),
            NO_LANGUAGE,
        );
        if let Some(pattern) = &proposal.pattern {
            let language = pattern.name_language.as_deref().or(NO_LANGUAGE);
            item = item.with(Field::Description, pattern.name.as_deref(), language);
            let language = pattern.intent_language.as_deref().or(NO_LANGUAGE);
            item = item.with(Field::Description, pattern.intent.as_deref(), language);
        }
        for change in &proposal.changes {
            for (at, text) in change.texts.iter().enumerate() {
                let language = change.text_languages.get(at).and_then(Option::as_deref);
                let language = language.or(NO_LANGUAGE);
                item = item.with(Field::Description, Some(text), language);
            }
            for element in &change.elements {
                if !item.on.contains(&element.id) {
                    item.on.push(element.id.clone());
                }
            }
        }
        let standing = match (&proposal.status, proposal.state) {
            (ProposalStatus::Accepted { .. }, _) => FindStanding::Accepted,
            (ProposalStatus::Rejected { note, .. }, _) => {
                item = item.with(Field::Description, note.as_deref(), NO_LANGUAGE);
                FindStanding::Rejected
            }
            (ProposalStatus::Open, ProposalState::Current) => FindStanding::Open,
            (ProposalStatus::Open, ProposalState::Stale) => FindStanding::Stale,
        };
        (item, standing)
    });
    findings.chain(proposals).collect()
}

fn problem(problem: &FindProblem) -> (Item, FindStanding) {
    let id = problem.place.to_string();
    let mut item = Item::new(Kind::Problem, &id, &problem.code).with(
        Field::Statement,
        Some(&problem.text),
        NO_LANGUAGE,
    );
    item.on.clone_from(&problem.elements);
    let standing = match problem.severity {
        ProblemSeverity::Error => FindStanding::Error,
        ProblemSeverity::Warning => FindStanding::Warning,
        ProblemSeverity::Info => FindStanding::Info,
    };
    (item, standing)
}

fn kind_of(kind: FindKind) -> Kind {
    match kind {
        FindKind::Element(kind) => Kind::Element(convert::view_kind(kind)),
        FindKind::Item(FindItemKind::Term) => Kind::Term,
        FindKind::Item(FindItemKind::CaseModule) => Kind::Module,
        FindKind::Item(FindItemKind::Line) => Kind::Line,
        FindKind::Item(FindItemKind::ClaimPoint) => Kind::ClaimPoint,
        FindKind::Item(FindItemKind::PatternPackage) => Kind::Pattern,
        FindKind::Item(FindItemKind::Finding) => Kind::Finding,
        FindKind::Item(FindItemKind::Proposal) => Kind::Proposal,
        FindKind::Item(FindItemKind::Problem) => Kind::Problem,
    }
}

fn found_kind(kind: Kind) -> FindKind {
    FindKind::Item(match kind {
        Kind::Element(kind) => return FindKind::Element(convert::node_kind(kind)),
        Kind::Term => FindItemKind::Term,
        Kind::Module => FindItemKind::CaseModule,
        Kind::Line => FindItemKind::Line,
        Kind::ClaimPoint => FindItemKind::ClaimPoint,
        Kind::Pattern => FindItemKind::PatternPackage,
        Kind::Finding => FindItemKind::Finding,
        Kind::Proposal => FindItemKind::Proposal,
        Kind::Problem => FindItemKind::Problem,
    })
}

fn things(what: af_find::Looked) -> FindThings {
    use af_find::Looked as L;
    match what {
        L::Elements => FindThings::Elements,
        L::Terms => FindThings::Terms,
        L::Modules => FindThings::Modules,
        L::Lines => FindThings::Lines,
        L::ClaimPoints => FindThings::ClaimPoints,
        L::Patterns => FindThings::Patterns,
        L::Findings => FindThings::Findings,
        L::Proposals => FindThings::Proposals,
        L::Problems => FindThings::Problems,
    }
}

fn group(group: af_find::Group, standings: &[FindStanding]) -> FindGroup {
    FindGroup {
        kind: group_kind(group.kind),
        count: count(group.count),
        hits: group
            .hits
            .into_iter()
            .map(|each| hit(each, standings))
            .collect(),
    }
}

fn group_kind(kind: af_find::GroupKind) -> FindGroupKind {
    match kind {
        af_find::GroupKind::Identifier => FindGroupKind::Identifier,
        af_find::GroupKind::Cites => FindGroupKind::Cites,
        af_find::GroupKind::AllWords => FindGroupKind::AllWords,
        af_find::GroupKind::SomeWords => FindGroupKind::SomeWords,
        af_find::GroupKind::Similar => FindGroupKind::Similar,
        af_find::GroupKind::Patterns => FindGroupKind::Patterns,
        af_find::GroupKind::Filtered => FindGroupKind::Filtered,
    }
}

fn lists(lists: af_find::Lists) -> FindLists {
    let kinds = lists.kinds.into_iter().map(|(kind, many)| FindKindOffered {
        kind: found_kind(kind),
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

fn hit(hit: af_find::Hit, standings: &[FindStanding]) -> FindHit {
    FindHit {
        id: hit.id,
        kind: found_kind(hit.kind),
        identifier: hit.identifier,
        name: hit.name,
        name_language: hit.name_language,
        module: hit.module.map(node),
        pattern: hit.pattern.map(node),
        on: hit.on.into_iter().map(node).collect(),
        within: hit.within,
        point: hit.point.map(|point| FindPoint {
            line: point.line,
            is_description: point.is_description,
        }),
        standing: match hit.item {
            Some(place) => standings.get(place).copied(),
            None => {
                (hit.states.contains(&af_find::State::Defeated)).then_some(FindStanding::Defeated)
            }
        },
        states: hit.states.iter().copied().map(found_state).collect(),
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
                    part: piece.part.map(|part| match part {
                        af_find::Part::Version => FindPart::Version,
                        af_find::Part::Date => FindPart::Date,
                    }),
                })
                .collect(),
        }),
        lacks: hit.lacks,
        through: hit
            .through
            .into_iter()
            .map(|through| FindThrough {
                how: match through.how {
                    af_find::How::Form => FindHow::Form,
                    af_find::How::Glossary => FindHow::Glossary,
                    af_find::How::Similar => FindHow::Similar,
                },
                typed: through.typed,
                found: through.found,
            })
            .collect(),
        connected: hit
            .connected
            .into_iter()
            .map(|(each, many)| FindConnected {
                relation: relation(each),
                count: count(many),
            })
            .collect(),
    }
}

fn relation(relation: af_find::Relation) -> FindRelation {
    use af_find::Relation as R;
    match relation {
        R::ChallengedBy => FindRelation::ChallengedBy,
        R::Challenges => FindRelation::Challenges,
        R::Supports => FindRelation::Supports,
        R::SupportedBy => FindRelation::SupportedBy,
        R::Context => FindRelation::Context,
        R::InContextOf => FindRelation::InContextOf,
        R::Cites => FindRelation::Cites,
        R::CitedBy => FindRelation::CitedBy,
        R::SameDocument => FindRelation::SameDocument,
    }
}

fn connection(connection: af_find::Connection) -> FindConnection {
    FindConnection {
        to: match connection.to {
            af_find::To::Element {
                id,
                kind,
                identifier,
                name,
                name_language,
                statement,
                module,
                pattern,
            } => {
                let (statement, statement_language) = statement.unzip();
                FindConnectedTo::Element {
                    id,
                    kind: found_kind(kind),
                    identifier,
                    name,
                    name_language,
                    statement,
                    statement_language: statement_language.flatten(),
                    module: module.map(node),
                    pattern,
                }
            }
            af_find::To::Module { id, identifier } => FindConnectedTo::Module { id, identifier },
            af_find::To::Document {
                name,
                language,
                version,
                date,
            } => FindConnectedTo::Document {
                name,
                language,
                version,
                date,
            },
            af_find::To::Location { address } => FindConnectedTo::Location { address },
        },
        line: connection.line,
        is_defeated: connection.is_defeated,
        is_line_defeated: connection.is_line_defeated,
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
        N::Assessments => FindNotSearched::Assessments,
        N::Problems => FindNotSearched::Problems,
        N::NotDrawn => FindNotSearched::NotDrawn,
        N::TheCase => FindNotSearched::TheCase,
    }
}
