//! The architecture view (GSN v3 §1:4.4 and §1:4.5; the contracts plan's
//! CA9 to CA11 and CA13, `docs/roadmap/modular-contracts.md`): the modules
//! and contract modules of the whole case, or of one module that holds
//! modules (MX21), and the relationships between them, summarised from the
//! relationships between their elements.
//!
//! It is derived and read-only: nothing of it is stored in the document
//! (SACM 2.3 has no class for it, gap row 11), and nothing is edited in it.
//! A module relationship is made by making the element relationships it
//! summarises (§1:4.5.1).

use std::collections::{HashMap, HashSet};

use sacm::model::{Document, ElementKind as SacmKind, SacmElement};

use crate::view::{self, Edge, EdgeKind, Node, NodeKind, Reference, View};

/// The architecture view of the whole case, or of one module of modules.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Architecture {
    /// The SACM id of the module of modules it is the view of, or `None`
    /// for the whole case.
    pub of: Option<String>,
    /// The modules and contract modules shown, in document order.
    pub symbols: Vec<Symbol>,
    /// One for each pair of symbols some relationship joins (§1:4.5.1: "only
    /// one link is shown"), in the order the first relationship of each was
    /// found.
    pub links: Vec<Link>,
}

/// A module or contract symbol (Table 1:4-3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Symbol {
    /// The SACM id of the `ArgumentPackage`, or of the
    /// `ArgumentPackageBinding` of a contract module (R30).
    pub id: String,
    /// A contract symbol, drawn in its full form (CA9).
    pub contract: bool,
    /// The module or contract identifier (MX5, R28).
    pub identifier: String,
    /// Its description in the language asked, or `None`.
    pub description: Option<String>,
    /// The `lang` of the description: of the value read, `None` for one in
    /// no language (WCAG 3.1.2, #1190).
    pub description_language: Option<String>,
    /// It holds modules (MX21, R32): a click opens its architecture view
    /// rather than its argument view (CA13).
    pub holds_modules: bool,
}

/// Which relationships run one way between two symbols (Table 1:4-4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Relation {
    /// ModuleSupportedBy.
    pub support: bool,
    /// ModuleInContextOf.
    pub context: bool,
}

impl Relation {
    /// Whether any relationship runs this way.
    pub fn any(self) -> bool {
        self.support || self.context
    }

    /// The composite relationship: both (Table 1:4-4).
    pub fn composite(self) -> bool {
        self.support && self.context
    }
}

/// The one link between two symbols: what runs from `from` to `to`, and
/// what runs back (Table 1:4-4: "the relationship may be shown with any of
/// the support, context or composite arrow at either end").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    /// An id for the link, of the view alone: `<from>-><to>`, which no SACM
    /// id can be (an XML id holds no `>`).
    pub id: String,
    pub from: String,
    pub to: String,
    /// From `from` to `to`: never none.
    pub forward: Relation,
    /// From `to` back to `from`.
    pub backward: Relation,
    /// The interfaces of `from` a relationship it summarises goes through
    /// (CA11), each once, in the order found.
    pub at_from: Vec<Connector>,
    /// The same of `to`.
    pub at_to: Vec<Connector>,
}

/// An interface connector (Table 1:4-3, CA11): an interface of the symbol
/// at that end that a relationship goes through, by an interface citation
/// (MX9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Connector {
    /// The SACM id of the `ArgumentPackageInterface`.
    pub interface: String,
    /// Its identifier (MX5).
    pub identifier: String,
}

/// Whether `element` is a module the architecture view draws: an argument
/// package R15 does not keep out, or a contract module (R30).
fn is_module(element: SacmElement<'_>) -> bool {
    (element.kind() == SacmKind::ArgumentPackage && !view::is_hidden(element))
        || view::is_contract_module(element)
}

/// Whether the element `id` has an architecture view: a module that holds
/// modules (MX21, R32), mixed or not, or an assurance case package, whose
/// view is the whole case's (CA9).
pub fn has_view(document: &Document, id: &str) -> bool {
    document.get(id).is_some_and(|element| {
        view::holds_modules(element) || element.kind() == SacmKind::AssuranceCasePackage
    })
}

/// Whether the element `element` is drawn as a symbol of the architecture
/// view of the module of modules `of`, or of the whole case for `None`
/// (CA9): a module held in it, no pattern's (TP14).
fn drawn_in(document: &Document, element: SacmElement<'_>, of: Option<&str>) -> bool {
    is_module(element)
        && holder(element).as_deref() == of
        && af_terms::scope::pattern_package_of(document, element).is_none()
}

/// The SACM ids of the modules and contract modules the whole case's
/// architecture view draws (CA9), in document order: the modules held in no
/// module. More than one, and the file's row shows that view (#1304).
pub fn case_modules(document: &Document) -> Vec<String> {
    document
        .elements()
        .filter(|element| drawn_in(document, *element, None))
        .map(|element| element.id().as_str().to_owned())
        .collect()
}

/// A module of the case, as [`modules`] lists them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaseModule {
    /// The SACM id.
    pub id: String,
    /// [`view::module_identifier`] (MX5).
    pub identifier: String,
    /// The SACM id of the module that holds it, nearest first.
    pub holder: Option<String>,
}

/// Every module and contract module of the case, whether or not it holds
/// anything, a pattern package's aside, in document order: each after the one
/// that holds it.
pub fn modules(document: &Document) -> Vec<CaseModule> {
    let names = view::ModuleNames::new(document);
    document
        .elements()
        .filter(|element| {
            is_module(*element) && af_terms::scope::pattern_package_of(document, *element).is_none()
        })
        .map(|element| CaseModule {
            id: element.id().as_str().to_owned(),
            identifier: names.identifier(element),
            holder: holder(element),
        })
        .collect()
}

/// The architecture view of the whole case (`of` `None`: the modules held
/// in no module, CA9), or of the module of modules `of` (MX21): `None` when
/// `of` names no argument package that holds modules. `view` is the
/// document's GSN view, whose relationships it summarises (CA10);
/// descriptions are read in `language` (T3).
pub fn architecture(
    document: &Document,
    view: &View,
    of: Option<&str>,
    language: &str,
) -> Option<Architecture> {
    if let Some(id) = of
        && !document.get(id).is_some_and(view::holds_modules)
    {
        return None;
    }
    let names = view::ModuleNames::new(document);
    let symbols: Vec<Symbol> = document
        .elements()
        // A pattern package's modules are the pattern's (TP14).
        .filter(|element| drawn_in(document, *element, of))
        .map(|element| {
            let description = element.descriptions().next();
            let values = description
                .and_then(|description| description.content())
                .map_or(&[][..], |content| content.values());
            let description = af_terms::text::in_language(document, values, language)
                .map(str::trim)
                .filter(|text| !text.is_empty());
            Symbol {
                id: element.id().as_str().to_owned(),
                contract: element.kind() == SacmKind::ArgumentPackageBinding,
                identifier: names.identifier(element),
                description: description.map(str::to_owned),
                description_language: description
                    .and_then(|_| af_terms::text::in_language_tag(document, values, language))
                    .map(str::to_owned),
                holds_modules: view::holds_modules(element),
            }
        })
        .collect();
    let order: HashMap<&str, usize> = symbols
        .iter()
        .enumerate()
        .map(|(at, symbol)| (symbol.id.as_str(), at))
        .collect();
    let ids: Vec<&str> = symbols.iter().map(|symbol| symbol.id.as_str()).collect();
    let level = Level {
        document,
        of,
        shown: &order,
        ids: &ids,
    };
    let nodes: HashMap<&str, &Node> = view
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node))
        .collect();
    let mut links = Links::default();

    // CA10: a SupportedBy or InContextOf line from a node of one module to
    // an away element that cites an element of another (directly or
    // through its interface), to a node of another (MX12), or to a module
    // or contract reference naming another (M8).
    for edge in &view.edges {
        let support = match edge.kind {
            EdgeKind::SupportedBy => true,
            EdgeKind::InContextOf => false,
            EdgeKind::Challenge | EdgeKind::Neutral => continue,
        };
        if edge.to_relationship {
            continue;
        }
        let Some(from) = level.of_element(&edge.from) else {
            continue;
        };
        let Some(target) = nodes.get(edge.to.as_str()) else {
            continue;
        };
        let (to, through) = if let Some(away) = &target.away {
            (level.of_element(&away.cites), Some(away.module.as_str()))
        } else if let Some(Reference { names, .. }) = &target.reference {
            (level.of_module(names), None)
        } else {
            (level.of_element(&edge.to), None)
        };
        let Some(to) = to else {
            continue;
        };
        let connector = through.and_then(|interface| level.connector(&names, interface, to));
        links.add(from, to, support, None, connector);
    }

    // CA10, through a contract: from the module of the goal its top away
    // goal cites to the contract. Its lower away goals' lines are above.
    for top in top_away_goals(view, &nodes) {
        let Some(away) = &top.away else {
            continue;
        };
        let (Some(from), Some(to)) = (level.of_element(&away.cites), level.of_element(&top.id))
        else {
            continue;
        };
        let connector = level.connector(&names, &away.module, from);
        links.add(from, to, true, connector, None);
    }

    Some(Architecture {
        of: of.map(str::to_owned),
        links: links.into_links(&symbols),
        symbols,
    })
}

/// The module holding `element`, nearest first: an argument package or a
/// contract module; `None` at the top of the case.
fn holder(element: SacmElement<'_>) -> Option<String> {
    view::package_of(element).map(|module| module.id().as_str().to_owned())
}

/// The away goals at the top of each contract module (§2:9.4.3): those no
/// node of their contract module supports.
fn top_away_goals<'v>(view: &'v View, nodes: &HashMap<&str, &'v Node>) -> Vec<&'v Node> {
    let supported: HashSet<&str> = view
        .edges
        .iter()
        .filter(|edge: &&Edge| {
            edge.kind == EdgeKind::SupportedBy
                && !edge.to_relationship
                && nodes
                    .get(edge.from.as_str())
                    .and_then(|from| from.contract.as_deref())
                    == nodes
                        .get(edge.to.as_str())
                        .and_then(|to| to.contract.as_deref())
        })
        .map(|edge| edge.to.as_str())
        .collect();
    view.nodes
        .iter()
        .filter(|node| {
            node.contract.is_some()
                && node.kind == NodeKind::Goal
                && node.away.is_some()
                && !supported.contains(node.id.as_str())
        })
        .collect()
}

/// The level shown: which symbol stands for an element or a module there.
struct Level<'a> {
    document: &'a Document,
    of: Option<&'a str>,
    /// The symbols shown, by SACM id, with their place.
    shown: &'a HashMap<&'a str, usize>,
    /// Their SACM ids, by place.
    ids: &'a [&'a str],
}

impl Level<'_> {
    /// The symbol the element `id` is in at this level: its module, or the
    /// module holding that, that the level shows (CA10: "a module that
    /// holds modules is drawn with what its contained modules relate, at
    /// the level shown"). `None` for an element outside it.
    fn of_element(&self, id: &str) -> Option<usize> {
        let element = self.document.get(id)?;
        self.up_from(view::package_of(element)?)
    }

    /// The symbol the module `id` is at this level: itself, or a module
    /// holding it.
    fn of_module(&self, id: &str) -> Option<usize> {
        self.up_from(self.document.get(id)?)
    }

    fn up_from(&self, mut module: SacmElement<'_>) -> Option<usize> {
        loop {
            let above = view::package_of(module);
            if above.map(|above| above.id().as_str()) == self.of {
                return self.shown.get(module.id().as_str()).copied();
            }
            module = above?;
        }
    }

    /// The connector of `interface` on the symbol at `at` (CA11): when it
    /// is an `ArgumentPackageInterface` that implements that symbol's
    /// module. An interface of a module the symbol holds is not drawn on
    /// it (proposed with K3).
    fn connector(
        &self,
        names: &view::ModuleNames,
        interface: &str,
        at: usize,
    ) -> Option<(usize, Connector)> {
        let element = self.document.get(interface)?;
        if element.kind() != SacmKind::ArgumentPackageInterface {
            return None;
        }
        let implemented = element.implements()?;
        (implemented.as_str() == *self.ids.get(at)?).then(|| {
            (
                at,
                Connector {
                    interface: interface.to_owned(),
                    identifier: names.identifier(element),
                },
            )
        })
    }
}

/// The links found, by the pair of symbols they join.
#[derive(Default)]
struct Links {
    /// By the pair, the lower place first: what runs from the lower to the
    /// higher, what runs back, and the connectors at each.
    found: Vec<Found>,
    index: HashMap<(usize, usize), usize>,
}

#[derive(Default)]
struct Found {
    pair: (usize, usize),
    up: Relation,
    down: Relation,
    /// The relation that was found first runs from the higher place to the
    /// lower: the link is drawn from it.
    from_high: bool,
    at_low: Vec<Connector>,
    at_high: Vec<Connector>,
}

impl Links {
    /// A relationship from the symbol at `from` to the one at `to`, support
    /// or context, with a connector at either end.
    fn add(
        &mut self,
        from: usize,
        to: usize,
        support: bool,
        at_from: Option<(usize, Connector)>,
        at_to: Option<(usize, Connector)>,
    ) {
        if from == to {
            return;
        }
        let pair = (from.min(to), from.max(to));
        let at = *self.index.entry(pair).or_insert_with(|| {
            self.found.push(Found {
                pair,
                from_high: from > to,
                ..Found::default()
            });
            self.found.len() - 1
        });
        let found = &mut self.found[at];
        let relation = if from < to {
            &mut found.up
        } else {
            &mut found.down
        };
        if support {
            relation.support = true;
        } else {
            relation.context = true;
        }
        for (place, connector) in at_from.into_iter().chain(at_to) {
            let list = if place == pair.0 {
                &mut found.at_low
            } else {
                &mut found.at_high
            };
            if !list.contains(&connector) {
                list.push(connector);
            }
        }
    }

    fn into_links(self, symbols: &[Symbol]) -> Vec<Link> {
        self.found
            .into_iter()
            .map(|found| {
                let (low, high) = (&symbols[found.pair.0].id, &symbols[found.pair.1].id);
                if found.from_high {
                    Link {
                        id: format!("{high}->{low}"),
                        from: high.clone(),
                        to: low.clone(),
                        forward: found.down,
                        backward: found.up,
                        at_from: found.at_high,
                        at_to: found.at_low,
                    }
                } else {
                    Link {
                        id: format!("{low}->{high}"),
                        from: low.clone(),
                        to: high.clone(),
                        forward: found.up,
                        backward: found.down,
                        at_from: found.at_low,
                        at_to: found.at_high,
                    }
                }
            })
            .collect()
    }
}

impl Architecture {
    /// The view as GSN nodes and edges, for what reads a view (an export's
    /// node details and outline): a [`NodeKind::Module`] or
    /// [`NodeKind::Contract`] node for each symbol, its identifier and its
    /// description as the statement, and an edge for each link, from
    /// `from` to `to`, SupportedBy when support runs that way and
    /// InContextOf otherwise.
    pub fn as_view(&self) -> View {
        View {
            nodes: self
                .symbols
                .iter()
                .map(|symbol| Node {
                    id: symbol.id.clone(),
                    kind: if symbol.contract {
                        NodeKind::Contract
                    } else {
                        NodeKind::Module
                    },
                    undeveloped: false,
                    supported_by_contract: false,
                    uninstantiated: false,
                    defeated: false,
                    identifier: symbol.identifier.clone(),
                    name: None,
                    statement: symbol.description.clone(),
                    name_language: None,
                    statement_language: symbol.description_language.clone(),
                    term: None,
                    elsewhere: None,
                    away: None,
                    public: false,
                    reference: None,
                    contract: None,
                    module: None,
                    module_shown: None,
                })
                .collect(),
            edges: self
                .links
                .iter()
                .map(|link| Edge {
                    from: link.from.clone(),
                    to: link.to.clone(),
                    to_relationship: false,
                    kind: if link.forward.support {
                        EdgeKind::SupportedBy
                    } else {
                        EdgeKind::InContextOf
                    },
                    relationship: link.id.clone(),
                    multiplicity: None,
                    defeated: false,
                })
                .collect(),
            ..View::default()
        }
    }
}
