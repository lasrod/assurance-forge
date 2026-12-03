//! SCCG 0.11.0's deterministic pre-checks (milestone 3, step 5, G4; SG6,
//! SG7; V15 to V19 of the mapping record). Each result is a candidate, not a
//! finding: the catalogue's `interpretation` goes with it. Each check answers
//! its `fires_when`, on the data the mapping record gives a carrier for, and
//! reads every language's value of a text, so the result is the same in any
//! interface language.

use std::collections::{HashMap, HashSet};

use af_gsn::view::{EdgeKind, Node, NodeKind, View};
use sacm::model::{Document, ElementKind as SacmKind, ReferenceEnd};

use crate::catalogue::Catalogue;
use crate::roles::{Role, role};

/// The pre-checks, by the catalogue's ids.
pub const EXPLICIT_STRATEGY: &str = "check-explicit-strategy";
pub const EVIDENCE_TRACE: &str = "check-evidence-trace";
pub const CITATION_PRECISION: &str = "check-evidence-citation-precision";
pub const CONTROL_ATTRIBUTES: &str = "check-evidence-control-attributes";
pub const STATE_FIXED: &str = "check-evidence-state-fixed";

/// The fields EV.7 names, in its order.
pub const CONTROL_FIELDS: [&str; 5] = ["owner", "version", "status", "date", "location"];

/// A pre-check that fired: its id, the guideline it relates to, the node,
/// and, for EV.7, the fields it names as missing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub check: &'static str,
    pub guideline: String,
    pub element: String,
    pub missing: Vec<&'static str>,
}

/// The candidates of `document`, whose view is `view`, for each node in the
/// view's order: a claim's (AR.2, EV.1), then a piece of evidence's (EV.4,
/// EV.7, EV.8).
pub fn prechecks(document: &Document, view: &View, catalogue: &Catalogue) -> Vec<Candidate> {
    let related = |check: &str| {
        catalogue
            .prechecks
            .iter()
            .find(|precheck| precheck.id == check)
            .and_then(|precheck| precheck.related_guideline_ids.first().cloned())
            .unwrap_or_default()
    };
    let markers = |guideline: &str, kind: &str| -> Vec<String> {
        catalogue
            .guideline(guideline)
            .map(|found| {
                found
                    .tool
                    .markers
                    .iter()
                    .filter(|marker| marker.kind == kind)
                    .flat_map(|marker| marker.terms.iter().map(|term| term.to_lowercase()))
                    .collect()
            })
            .unwrap_or_default()
    };
    let precision = markers("EV.4", "citation_precision_marker");
    let control = markers("EV.7", "control_attribute_marker");
    let mutable = markers("EV.8", "mutable_source_marker");
    let fixing = markers("EV.8", "fixing_marker");

    let mut found = Vec::new();
    let mut candidate = |check: &'static str, element: &str, missing: Vec<&'static str>| {
        found.push(Candidate {
            check,
            guideline: related(check),
            element: element.to_owned(),
            missing,
        });
    };
    let reaching = reaching_evidence(view);
    for node in &view.nodes {
        match role(view, node) {
            Some(Role::Claim) => {
                if supported_by_claim(view, node) {
                    candidate(EXPLICIT_STRATEGY, &node.id, Vec::new());
                }
                if !node.undeveloped && !reaching.contains(node.id.as_str()) {
                    candidate(EVIDENCE_TRACE, &node.id, Vec::new());
                }
            }
            Some(Role::Evidence) => {
                let item = EvidenceItem::read(document, node);
                let text = item.text.to_lowercase();
                // EV.4: it names an artifact, and no text of it, its
                // location included, says where in the artifact; a
                // location's fragment does (V17).
                if item.cites
                    && !any(&text, &precision)
                    && !item
                        .locations
                        .iter()
                        .any(|location| points_within(location))
                {
                    candidate(CITATION_PRECISION, &node.id, Vec::new());
                }
                // EV.7: it cites an item, which carries none of the five,
                // read or stated. Evidence citing nothing has no item.
                let has_location = !item.locations.is_empty();
                if item.cites
                    && !has_location
                    && !item.version
                    && !item.date
                    && !any(&text, &control)
                {
                    candidate(CONTROL_ATTRIBUTES, &node.id, CONTROL_FIELDS.to_vec());
                }
                // EV.8: a mutable source, and nothing that fixes it.
                if any(&text, &mutable) && !any(&text, &fixing) && !item.version {
                    candidate(STATE_FIXED, &node.id, Vec::new());
                }
            }
            _ => {}
        }
    }
    found
}

/// AR.2 (V15): a `SupportedBy` line from the claim reaches a claim, with no
/// Strategy between. A claim supported directly by evidence does not
/// fire, as SCCG 0.11.0's `fires_when` says.
fn supported_by_claim(view: &View, node: &Node) -> bool {
    view.edges.iter().any(|edge| {
        edge.kind == EdgeKind::SupportedBy
            && edge.from == node.id
            && view
                .nodes
                .iter()
                .find(|child| child.id == edge.to)
                .is_some_and(|child| child.kind == NodeKind::Goal)
    })
}

/// EV.1 (V16): the nodes from which a Solution is reached by `SupportedBy`
/// lines, through Strategies and claims at any depth, in one walk back up
/// from every Solution. A node drawn neutral counts as reached: its kind is
/// not known, so it may be evidence, and "no evidence" cannot be said.
/// Challenges are not support.
fn reaching_evidence(view: &View) -> HashSet<&str> {
    let mut parents: HashMap<&str, Vec<&str>> = HashMap::new();
    for edge in view
        .edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::SupportedBy)
    {
        parents
            .entry(edge.to.as_str())
            .or_default()
            .push(edge.from.as_str());
    }
    let mut reached: HashSet<&str> = HashSet::new();
    let mut stack: Vec<&str> = view
        .nodes
        .iter()
        .filter(|node| matches!(node.kind, NodeKind::Solution | NodeKind::Neutral))
        .map(|node| node.id.as_str())
        .collect();
    while let Some(at) = stack.pop() {
        for parent in parents.get(at).into_iter().flatten() {
            if reached.insert(parent) {
                stack.push(parent);
            }
        }
    }
    reached
}

/// What a piece of evidence gives of what it cites, as a review packet's
/// `EVIDENCE_ITEM` sends it (PK2): its locations (a cited `Resource`'s, and
/// its `href`s), and a cited `Artifact`'s version and date, the first given.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cited {
    pub locations: Vec<String>,
    pub version: Option<String>,
    pub date: Option<String>,
}

/// What `node`, a piece of evidence of `document`, cites (V4, V18).
pub fn cited(document: &Document, node: &Node) -> Cited {
    let item = EvidenceItem::read(document, node);
    Cited {
        locations: item.locations,
        version: item.version_text,
        date: item.date_text,
    }
}

/// What a piece of evidence says of what it cites (V17 to V19): every
/// language's name and statement, its locations and other documents; and
/// whether it cites anything, and whether a cited Artifact gives a version
/// or a date.
struct EvidenceItem {
    text: String,
    cites: bool,
    locations: Vec<String>,
    version: bool,
    date: bool,
    version_text: Option<String>,
    date_text: Option<String>,
}

impl EvidenceItem {
    fn read(document: &Document, node: &Node) -> Self {
        let mut texts: Vec<String> = Vec::new();
        let mut locations: Vec<String> = Vec::new();
        let (mut version, mut date, mut cites) = (false, false, false);
        let (mut version_text, mut date_text): (Option<String>, Option<String>) = (None, None);
        if let Some(element) = document.get(&node.id) {
            // Its name, when it is not its identifier again: an identifier's
            // parts are no words of the reference ("Sn_Current").
            if let Some(name) = element
                .name()
                .and_then(|name| af_terms::text::value_text(document, name))
                .filter(|name| *name != node.identifier)
            {
                texts.push(name.to_owned());
            }
            if let Some(content) = element
                .descriptions()
                .next()
                .and_then(|description| description.content())
            {
                texts.extend(
                    content
                        .values()
                        .iter()
                        .filter_map(|value| af_terms::text::value_text(document, value))
                        .map(str::to_owned),
                );
            }
            let hrefs = element.hrefs(ReferenceEnd::ReferencedArtifactElement);
            let cited = element.references(ReferenceEnd::ReferencedArtifactElement);
            cites = !hrefs.is_empty() || !cited.is_empty();
            locations.extend(hrefs.iter().map(|href| href.as_str().to_owned()));
            for id in cited.iter() {
                let Some(target) = document.get(id.as_str()) else {
                    continue;
                };
                match target.kind() {
                    SacmKind::Resource => {
                        if let Some(values) = target.location() {
                            locations.extend(
                                values
                                    .values()
                                    .iter()
                                    .filter_map(|value| af_terms::text::value_text(document, value))
                                    .filter(|text| !text.trim().is_empty())
                                    .map(str::to_owned),
                            );
                        }
                    }
                    SacmKind::Artifact => {
                        let given = |text: Option<&str>| {
                            text.filter(|text| !text.trim().is_empty())
                                .map(str::to_owned)
                        };
                        if let Some(text) = given(target.version()) {
                            version = true;
                            version_text.get_or_insert(text);
                        }
                        if let Some(text) = given(target.date()) {
                            date = true;
                            date_text.get_or_insert(text);
                        }
                    }
                    _ => {}
                }
            }
        }
        texts.extend(locations.iter().cloned());
        Self {
            text: texts.join("\n"),
            cites,
            locations,
            version,
            date,
            version_text,
            date_text,
        }
    }
}

/// Whether a location names a part of what it locates by a fragment
/// (RFC 3986, 3.5): a `#` that ends a path or URL, not a number in prose,
/// and something after it, as `tests/core.rs#L217` or `report.html#sec-6`.
fn points_within(location: &str) -> bool {
    let location = location.trim();
    location.split_once('#').is_some_and(|(before, fragment)| {
        !before.is_empty()
            && !before.ends_with(char::is_whitespace)
            && !fragment.is_empty()
            && !fragment.contains(char::is_whitespace)
    })
}

/// Whether `text` (lower case) holds any of `terms` as a word or words: not
/// inside a longer word.
fn any(text: &str, terms: &[String]) -> bool {
    terms.iter().any(|term| contains_word(text, term))
}

fn contains_word(text: &str, term: &str) -> bool {
    if term.is_empty() {
        return false;
    }
    text.match_indices(term).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + term.len()..].chars().next();
        !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
    })
}

#[cfg(test)]
mod tests {
    use super::{contains_word, points_within};

    #[test]
    fn a_marker_is_found_as_a_word_not_inside_one() {
        assert!(contains_word("see the wiki page", "wiki"));
        assert!(contains_word("main branch head", "main branch"));
        assert!(contains_word("rev. d", "rev"));
        assert!(!contains_word("the review record", "rev"));
        assert!(!contains_word("currently", "current"));
        assert!(contains_word("section 6.3", "section"));
    }

    #[test]
    fn a_fragment_points_within_what_it_locates() {
        assert!(points_within("crates/af-api/tests/core.rs#L217"));
        assert!(points_within("https://example.org/report.html#sec-6.3"));
        assert!(points_within(" reports/vr-04.pdf#page=12 "));
        assert!(!points_within("reports/vr-04.pdf"));
        assert!(!points_within("reports/vr-04.pdf#"));
        assert!(!points_within("#L217"));
        assert!(!points_within("Report #5"));
        assert!(!points_within("report.pdf#see the summary"));
    }
}
