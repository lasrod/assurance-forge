//! SCCG's deterministic pre-checks (milestone 3, step 5, G4; SG6, SG7; V15
//! to V19, V36 and V39 of the mapping record), as SCCG reads them: those of
//! [`IMPLEMENTED`]. A pre-check a later catalogue has and this does not
//! run is reported `not_run`, never clear. Each result is a candidate, not a
//! finding: the catalogue's `interpretation` goes with it. Each check answers
//! its `fires_when`, on the data the mapping record gives a carrier for, and
//! reads every language's value of a text, so the result is the same in any
//! interface language.

use std::collections::{HashMap, HashSet};

use af_gsn::evidence::{OWNER_KEY, STATUS_KEY, tag_text};
use af_gsn::view::{EdgeKind, Node, NodeKind, View};
use sacm::model::{Document, ElementKind as SacmKind, ReferenceEnd};

use crate::catalogue::Catalogue;
use crate::roles::{Role, roles};

/// The pre-checks, by the catalogue's ids.
pub const EXPLICIT_STRATEGY: &str = "check-explicit-strategy";
pub const EVIDENCE_TRACE: &str = "check-evidence-trace";
pub const CITATION_PRECISION: &str = "check-evidence-citation-precision";
pub const CONTROL_ATTRIBUTES: &str = "check-evidence-control-attributes";
pub const STATE_FIXED: &str = "check-evidence-state-fixed";
pub const RESTATED: &str = "check-evidence-restated";
pub const CLAIM_REQUIREMENT: &str = "check-claim-requirement-phrasing";
pub const CHALLENGE_REQUIREMENT: &str = "check-challenge-requirement-phrasing";

/// The pre-checks [`prechecks`] runs. One of the catalogue's that is not
/// here has not run, and a packet says so (`not_run`), never `clear`.
pub const IMPLEMENTED: [&str; 8] = [
    EXPLICIT_STRATEGY,
    EVIDENCE_TRACE,
    CITATION_PRECISION,
    CONTROL_ATTRIBUTES,
    STATE_FIXED,
    RESTATED,
    CLAIM_REQUIREMENT,
    CHALLENGE_REQUIREMENT,
];

/// The fields EV.7 names, in its order.
pub const CONTROL_FIELDS: [&str; 5] = ["owner", "version", "status", "date", "location"];

/// A pre-check that fired: its id, the guideline it relates to, the node,
/// for EV.7, the fields it names as missing, and, for EV.8, the location
/// on a branch that made it fire, when one did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub check: &'static str,
    pub guideline: String,
    pub element: String,
    pub missing: Vec<&'static str>,
    pub moving: Option<Moving>,
}

/// A location on a branch of a hosted repository (V19, issue #998): the
/// location as given, and the branch its URL names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moving {
    pub location: String,
    pub branch: String,
}

/// The candidates of `document`, whose view is `view`, for each node in the
/// view's order: a claim's (AR.2, EV.1, CL.1), a challenge's (CL.1), then a
/// piece of evidence's (EV.4, EV.7, EV.8, EV.10).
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
    let requirement = markers("CL.1", "requirement_phrasing");
    let restated = Restated::of(catalogue);

    let mut found = Vec::new();
    let mut candidate =
        |check: &'static str, element: &str, missing: Vec<&'static str>, moving: Option<Moving>| {
            found.push(Candidate {
                check,
                guideline: related(check),
                element: element.to_owned(),
                missing,
                moving,
            });
        };
    let reaching = reaching_evidence(document, view);
    // Read once for the whole case: each node's own reading of every line
    // would be the square of it.
    let roles = roles(view);
    let above_claims = supported_by_claims(view, &roles);
    for node in &view.nodes {
        match roles.get(node.id.as_str()) {
            Some(Role::Claim) => {
                if above_claims.contains(node.id.as_str()) {
                    candidate(EXPLICIT_STRATEGY, &node.id, Vec::new(), None);
                }
                // A goal left without support on purpose, undeveloped or to
                // be supported by contract (MX18), is no candidate.
                if !node.needs_support() && !reaching.contains(node.id.as_str()) {
                    candidate(EVIDENCE_TRACE, &node.id, Vec::new(), None);
                }
                if states_requirement(document, node, &requirement) {
                    candidate(CLAIM_REQUIREMENT, &node.id, Vec::new(), None);
                }
            }
            Some(Role::Challenge) => {
                if states_requirement(document, node, &requirement) {
                    candidate(CHALLENGE_REQUIREMENT, &node.id, Vec::new(), None);
                }
            }
            Some(Role::Evidence) => {
                let item = EvidenceItem::read(document, node);
                let says = |terms: &[String]| item.says(terms);
                // EV.4: no text of it, its location included, says where in
                // the artifact, and neither a file path in its text nor
                // every location it cites names a file that is itself the
                // supporting portion (V17). Evidence citing nothing is
                // taken to name an artifact, and is a candidate too.
                if !says(&precision) && !item.names_portion_in_text() && !item.located_within() {
                    candidate(CITATION_PRECISION, &node.id, Vec::new(), None);
                }
                // EV.7: its item carries none of the five, read or stated.
                // Evidence citing nothing has an item with none of them.
                let has_location = !item.locations.is_empty();
                if !has_location && !item.attributed() && !says(&control) {
                    candidate(CONTROL_ATTRIBUTES, &node.id, CONTROL_FIELDS.to_vec(), None);
                }
                // EV.8: a location on a branch, which moves whatever else
                // is said of it (issue #998); else a mutable source, and
                // nothing that fixes it, a location on a tag or a commit
                // included.
                // A path's or URL's query key or fragment is not read for
                // a mutable source: `report.pdf#page=12` cites a page of a
                // file, not a live page (issue #1000).
                if let Some(moving) = item.moving() {
                    candidate(STATE_FIXED, &node.id, Vec::new(), Some(moving));
                } else if item.says_in(&mutable, Parts::Named)
                    && !says(&fixing)
                    && !item.version
                    && !item.date
                    && !item.pinned()
                {
                    candidate(STATE_FIXED, &node.id, Vec::new(), None);
                }
                // EV.10: its text holds enough of the three signals.
                if restated.is_some_and(|restated| item.restates(restated)) {
                    candidate(RESTATED, &node.id, Vec::new(), None);
                }
            }
            _ => {}
        }
    }
    found
}

/// CL.1 (V39): whether the text of `node`, in any of its languages, holds
/// one of the `requirement_phrasing` terms.
fn states_requirement(document: &Document, node: &Node, terms: &[String]) -> bool {
    written(document, &node.id)
        .iter()
        .any(|text| requirement_phrasing(text, terms))
}

/// The text a selected element's package sends, as written, one for each
/// language: its statement, or its name when it has none (V20).
fn written(document: &Document, id: &str) -> Vec<String> {
    let Some(element) = document.get(id) else {
        return Vec::new();
    };
    let statements: Vec<String> = element
        .descriptions()
        .next()
        .and_then(|description| description.content())
        .map(|content| {
            content
                .values()
                .iter()
                .filter_map(|value| af_terms::text::value_text(document, value))
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    if statements.is_empty() {
        element
            .name()
            .and_then(|name| af_terms::text::value_text(document, name))
            .map(str::to_owned)
            .into_iter()
            .collect()
    } else {
        statements
    }
}

/// SCCG 0.16.0's rule for CL.1's `requirement_phrasing` terms (lower
/// case): whole words or phrases, whatever the case and the spaces
/// between; text in quotation marks is not read, but where nothing else
/// holds a letter or a number, or the marks do not pair, all of it is.
fn requirement_phrasing(text: &str, terms: &[String]) -> bool {
    let read = outside_quotes(text)
        .filter(|outside| outside.chars().any(char::is_alphanumeric))
        .unwrap_or_else(|| text.to_owned());
    // An underscore is a part of a word here, as a letter is.
    let read = read
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let in_word = |c: char| c.is_alphanumeric() || c == '_';
    terms.iter().filter(|term| !term.is_empty()).any(|term| {
        read.match_indices(term.as_str()).any(|(at, _)| {
            !read[..at].chars().next_back().is_some_and(in_word)
                && !read[at + term.len()..].chars().next().is_some_and(in_word)
        })
    })
}

/// `text` with each quotation (`"…"`, `“…”`, `「…」`) made one `|`, so no
/// phrase is joined across it; `None` when a mark has no pair, pairs with
/// another kind, or is inside another quotation.
fn outside_quotes(text: &str) -> Option<String> {
    let mut outside = String::with_capacity(text.len());
    let mut closes: Option<char> = None;
    for c in text.chars() {
        match (closes, c) {
            (Some(end), _) if c == end => {
                closes = None;
                outside.push('|');
            }
            (None, '"') => closes = Some('"'),
            (None, '“') => closes = Some('”'),
            (None, '「') => closes = Some('」'),
            (_, '"' | '“' | '”' | '「' | '」') => return None,
            (Some(_), _) => {}
            (None, _) => outside.push(c),
        }
    }
    closes.is_none().then_some(outside)
}

/// AR.2 (V15): the nodes from which a `SupportedBy` line reaches a sub-claim,
/// with no Strategy between, `roles` those of `view`. A sub-claim is a child whose role is a claim,
/// or an away goal, which repeats one; a counter goal linked by
/// supported-by is not one, and is left to the review (SCCG 0.12.0). A
/// claim supported directly by evidence does not fire.
fn supported_by_claims<'v>(view: &'v View, roles: &HashMap<&str, Role>) -> HashSet<&'v str> {
    let sub_claims: HashSet<&str> = view
        .nodes
        .iter()
        .filter(|child| {
            child.kind == NodeKind::Goal
                && (child.away.is_some() || roles.get(child.id.as_str()) == Some(&Role::Claim))
        })
        .map(|child| child.id.as_str())
        .collect();
    view.edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::SupportedBy && sub_claims.contains(edge.to.as_str()))
        .map(|edge| edge.from.as_str())
        .collect()
}

/// EV.1 (V16): the nodes from which a Solution is reached by `SupportedBy`
/// lines, through Strategies and claims at any depth, in one walk back up
/// from every Solution. A node drawn neutral counts as reached: its kind is
/// not known, so it may be evidence, and "no evidence" cannot be said.
/// Challenges are not support, nor is a defeated line (DF4: drawn as
/// support with the cross, it no longer carries what it says, as when it
/// was drawn neutral before the challenges plan's G5). An away goal is reached when the goal it
/// cites is, in its own module, read through interface citations (R20,
/// MX9): the trace follows the citation (V16, decided by the user on 5
/// December 2026). A module reference is reached when one of the goals it
/// stands for is (`referenced_goals`: those its module's interface
/// publishes, or its top goals; decided by the user on 6 December 2026). A
/// contract reference is reached when one of its contract module's top
/// goals is, the away goals that no node of the contract module supports,
/// reached in turn through the away goals below them and the goals those
/// cite in the participant modules (decided by the user on 6 December
/// 2026, with the contracts plan's K2). Where the trace needs an element of
/// a module the case does not hold, an away goal of this file whose cited
/// element is not drawn or a reference to a module that is not
/// (AF-VIEW-022), it cannot
/// be completed, and what it is below counts as reached: the claim is not a
/// candidate (SCCG 0.12.0; D5 of the SCCG 0.12 plan, replacing part of
/// V16's decision of 6 December 2026). An away goal read through to a
/// linked file is not followed into it (the pre-checks have this file's
/// view alone) and reaches nothing, as before; one into a file not read is
/// drawn neutral and reached. Each node is walked once, so a cycle
/// of support, of citations or of references ends.
fn reaching_evidence<'v>(document: &Document, view: &'v View) -> HashSet<&'v str> {
    let mut parents: HashMap<&str, Vec<&str>> = HashMap::new();
    for edge in view
        .edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::SupportedBy && !edge.defeated)
    {
        parents
            .entry(edge.to.as_str())
            .or_default()
            .push(edge.from.as_str());
    }
    for node in view.nodes.iter().filter(|node| node.kind == NodeKind::Goal) {
        if let Some(away) = &node.away {
            parents
                .entry(away.cites.as_str())
                .or_default()
                .push(node.id.as_str());
        }
    }
    for node in view.nodes.iter().filter(|node| node.kind.is_reference()) {
        if let Some(reference) = &node.reference {
            for goal in af_gsn::view::referenced_goals(document, view, &reference.names) {
                parents.entry(goal).or_default().push(node.id.as_str());
            }
        }
    }
    let mut reached: HashSet<&str> = HashSet::new();
    let drawn: HashSet<&str> = view.nodes.iter().map(|node| node.id.as_str()).collect();
    let unavailable = |node: &Node| match (&node.away, &node.reference) {
        // In this file, its cited element kept out of the view. One read
        // through to a linked file cites `part#id`, never a node of this
        // view: the trace cannot follow it there, so it reaches nothing,
        // as before SCCG 0.12.0 (a file not read is drawn neutral).
        (Some(away), _) => {
            node.kind == NodeKind::Goal
                && away.file.is_none()
                && !drawn.contains(away.cites.as_str())
        }
        (None, Some(reference)) => node.kind.is_reference() && !reference.opens,
        (None, None) => false,
    };
    let mut stack: Vec<&str> = view
        .nodes
        .iter()
        .filter(|node| {
            matches!(node.kind, NodeKind::Solution | NodeKind::Neutral) || unavailable(node)
        })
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
/// its `href`s), and a cited `Artifact`'s version, date, owner and status,
/// the first given of each.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cited {
    pub locations: Vec<String>,
    pub version: Option<String>,
    pub date: Option<String>,
    pub owner: Option<String>,
    pub status: Option<String>,
}

/// What `node`, a piece of evidence of `document`, cites (V4, V18, V38).
pub fn cited(document: &Document, node: &Node) -> Cited {
    let item = EvidenceItem::read(document, node);
    Cited {
        locations: item.locations,
        version: item.version_text,
        date: item.date_text,
        owner: item.owner,
        status: item.status,
    }
}

/// What a piece of evidence says of what it cites (V17 to V19): every
/// language's name and statement, its locations and other documents; and
/// whether a cited Artifact gives a version,
/// a date, an owner or a status.
struct EvidenceItem {
    /// Its name and statement, in lower case, each language's apart.
    text: String,
    /// The text SELECTED_EVIDENCE sends, as written, one for each language:
    /// its statement, or its name when it has none (V20, V36). EV.10 reads
    /// it alone, as SCCG's pre-check does, so a name is not read beside a
    /// statement, and a statement given in two languages does not count its
    /// numbers twice.
    written: Vec<String>,
    locations: Vec<String>,
    /// Each cited `Resource` that has a location: its values. An `href`
    /// is not here: its fragment names an element, not a part of one.
    resources: Vec<Vec<String>>,
    version: bool,
    date: bool,
    version_text: Option<String>,
    date_text: Option<String>,
    owner: Option<String>,
    status: Option<String>,
}

impl EvidenceItem {
    /// Whether a cited `Artifact` gives one of its version, date, owner and
    /// status (V18).
    fn attributed(&self) -> bool {
        self.version || self.date || self.owner.is_some() || self.status.is_some()
    }

    fn read(document: &Document, node: &Node) -> Self {
        let mut texts: Vec<String> = Vec::new();
        let mut locations: Vec<String> = Vec::new();
        let mut resources: Vec<Vec<String>> = Vec::new();
        let (mut version, mut date) = (false, false);
        let (mut version_text, mut date_text): (Option<String>, Option<String>) = (None, None);
        let (mut owner, mut status): (Option<String>, Option<String>) = (None, None);
        if let Some(element) = document.get(&node.id) {
            let named = element
                .name()
                .and_then(|name| af_terms::text::value_text(document, name));
            // Its name, when it is not its identifier again: an identifier's
            // parts are no words of the reference ("Sn_Current").
            if let Some(name) = named.filter(|name| *name != node.identifier) {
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
            locations.extend(hrefs.iter().map(|href| href.as_str().to_owned()));
            for id in cited.iter() {
                let Some(target) = document.get(id.as_str()) else {
                    continue;
                };
                match target.kind() {
                    SacmKind::Resource => {
                        if let Some(values) = target.location() {
                            let given: Vec<String> = values
                                .values()
                                .iter()
                                .filter_map(|value| af_terms::text::value_text(document, value))
                                .filter(|text| !text.trim().is_empty())
                                .map(str::to_owned)
                                .collect();
                            if !given.is_empty() {
                                locations.extend(given.iter().cloned());
                                resources.push(given);
                            }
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
                        owner = owner.or_else(|| tag_text(document, target, OWNER_KEY));
                        status = status.or_else(|| tag_text(document, target, STATUS_KEY));
                    }
                    _ => {}
                }
            }
        }
        Self {
            text: texts.join("\n").to_lowercase(),
            written: written(document, &node.id),
            locations,
            resources,
            version,
            date,
            version_text,
            date_text,
            owner,
            status,
        }
    }
}

impl EvidenceItem {
    /// Whether it cites at least one located `Resource`, and each, in any
    /// of its languages, points within what it locates by a fragment
    /// (`points_within`: Forge's carrier of SCCG's `cited_section`, which
    /// it has no other, so `https://wiki.example.org/hazards#HZ-3`) or
    /// names a file that is itself the supporting portion (V17,
    /// `names_portion`). A document's path with no fragment does neither.
    fn located_within(&self) -> bool {
        !self.resources.is_empty()
            && self.resources.iter().all(|values| {
                values
                    .iter()
                    .any(|value| points_within(value) || names_portion(value))
            })
    }

    /// Whether a file path in its text, as EV.10 defines one (a token with
    /// a separator, `text_paths`), names a file that is itself the
    /// supporting portion (`portion`).
    fn names_portion_in_text(&self) -> bool {
        text_paths(&self.text).any(portion)
    }

    /// Whether one of its texts as written holds at least `signal_count`
    /// of EV.10's three signals (V36, `restated`).
    fn restates(&self, thresholds: Restated) -> bool {
        self.written.iter().any(|text| restated(text, thresholds))
    }

    /// Its first location on a branch of a hosted repository, as the URL
    /// that names the branch (V19).
    fn moving(&self) -> Option<Moving> {
        self.locations.iter().find_map(|location| {
            references(location).find_map(|(address, reference)| match reference {
                Reference::Branch(branch) => Some(Moving {
                    location: address.to_owned(),
                    branch: branch.to_owned(),
                }),
                Reference::Tag(_) | Reference::Commit(_) => None,
            })
        })
    }

    /// Whether every location of it is on a tag or a commit of a hosted
    /// repository: EV.8's fixing markers `tag` and `commit`, said by the
    /// URL (V19). One that is not, a wiki page or a file's path, is not
    /// fixed by another's tag.
    fn pinned(&self) -> bool {
        !self.locations.is_empty()
            && self.locations.iter().all(|location| {
                let mut found = references(location).peekable();
                found.peek().is_some()
                    && found.all(|(_, reference)| {
                        matches!(reference, Reference::Tag(_) | Reference::Commit(_))
                    })
            })
    }

    /// Whether any of its texts holds one of `terms` (lower case): its name
    /// or statement as a word or words, a location as `location_says`
    /// reads it, every part of a path or URL in it (V17).
    fn says(&self, terms: &[String]) -> bool {
        self.says_in(terms, Parts::All)
    }

    /// `says`, reading only `parts` of a path or URL in a location.
    fn says_in(&self, terms: &[String], parts: Parts) -> bool {
        any(&self.text, terms)
            || self
                .locations
                .iter()
                .any(|location| location_says(&location.to_lowercase(), terms, parts))
    }
}

/// A PDF viewer's open parameters: how a file is shown, not which part of
/// it (`#zoom=100`, `#view=FitH`); and `top`, its start.
const VIEWER_PARAMETERS: [&str; 10] = [
    "zoom",
    "view",
    "viewrect",
    "toolbar",
    "navpanes",
    "pagemode",
    "scrollbar",
    "statusbar",
    "messages",
    "top",
];

/// Whether a location names a part of what it locates by a fragment
/// (RFC 3986, 3.5): after the last `#`, something with no space, which is
/// not only how a viewer shows the file; before it, a path or URL (a
/// separator, a scheme or an extension), not a label in prose such as
/// `Report#5`. As `tests/core.rs#L217`, `report.html#sec-6` or
/// `vr-04.pdf#page=12`.
fn points_within(location: &str) -> bool {
    let Some((before, fragment)) = location.trim().rsplit_once('#') else {
        return false;
    };
    let path = before.contains(['/', '\\', ':'])
        || before.rsplit_once('.').is_some_and(|(name, extension)| {
            !name.is_empty()
                && !extension.is_empty()
                && extension.chars().all(|c| c.is_ascii_alphanumeric())
        });
    let viewing = fragment.split('&').all(|parameter| {
        let key = parameter.split('=').next().unwrap_or_default();
        VIEWER_PARAMETERS.contains(&key.to_ascii_lowercase().as_str())
    });
    path && !fragment.is_empty() && !fragment.contains(char::is_whitespace) && !viewing
}

/// The extensions of a document (SCCG 0.12.0's EV.4): a path to one cites
/// the whole of it, unless a fragment after a `#` says where in it.
const DOCUMENTS: [&str; 11] = [
    "pdf", "doc", "docx", "odt", "rtf", "md", "txt", "html", "htm", "ppt", "pptx",
];

/// The extension of a file path's last part, as EV.10 defines a file path:
/// after the last `/` or `\`, before any fragment after a `#`, a full stop
/// followed by a letter and up to four further letters or digits. A URL's
/// host is no file (SCCG 0.12.2): in a path holding `//`, the host up to
/// the next `/` or `\` is no part of it (`https://www.iso.org`); nor is a
/// name with no separator that is one (`host_name`:
/// `intranet.example.com`).
fn extension(path: &str) -> Option<&str> {
    let before = path.split('#').next().unwrap_or_default();
    let before = match before.split_once("//") {
        Some((_, after)) => after.find(HOST_ENDS).map_or("", |end| &after[end..]),
        None => before,
    };
    let last = before.rsplit(['/', '\\']).next().unwrap_or_default();
    if !before.contains(['/', '\\']) && host_name(last) {
        return None;
    }
    let (_, extension) = last.rsplit_once('.')?;
    let mut chars = extension.chars();
    let first = chars.next()?;
    (first.is_ascii_alphabetic()
        && extension.len() <= 5
        && chars.all(|c| c.is_ascii_alphanumeric()))
    .then_some(extension)
}

/// The top-level domains a host's name ends in that no file's extension
/// is taken to be: SCCG 0.12.2's list, exactly.
const DOMAINS: [&str; 7] = ["com", "org", "net", "edu", "gov", "int", "mil"];

/// Whether a name with no separator is a host's, not a file's (SCCG
/// 0.12.2): of its full-stop-separated parts, the first is `www` or the
/// last is a generic top-level domain (`DOMAINS`). A country's domain is
/// not read as one: `.rs`, `.py` and `.md` are files' too.
fn host_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.starts_with("www.")
        || lower
            .rsplit_once('.')
            .is_some_and(|(_, domain)| DOMAINS.contains(&domain))
}

/// Whether a file path names a file that is itself the supporting portion
/// (SCCG 0.12.0's EV.4): any file but a document, such as a test, a source
/// file or a dataset; or a document whose fragment after a `#` says where
/// in it (`points_within`). So `crates/sacm/tests/serde.rs`, `fuzz.rs`,
/// `data/runs.csv` and `report.html#sec-6`; not `reports/vr-04.pdf` or a
/// folder.
fn portion(path: &str) -> bool {
    portion_at(path, path)
}

/// `portion` of `path`, a document's fragment read from `location`, which
/// `path` is the path of.
fn portion_at(path: &str, location: &str) -> bool {
    extension(path).is_some_and(|found| {
        !DOCUMENTS.contains(&found.to_ascii_lowercase().as_str()) || points_within(location)
    })
}

/// The file paths of a text (`path_spans`), each as it is in `text`.
fn text_paths(text: &str) -> impl Iterator<Item = &str> {
    path_spans(text).into_iter().map(|span| &text[span])
}

/// What ends a token besides a space (`path_spans`): full-width brackets
/// and ideographic punctuation, which Japanese writes around a path where
/// English writes spaces. Every other character stays inside a token.
const TOKEN_ENDS: [char; 21] = [
    '（', '）', '「', '」', '『', '』', '【', '】', '〔', '〕', '〈', '〉', '《', '》', '。', '、',
    '，', '；', '：', '！', '？',
];

/// The ASCII brackets, quotes, backticks and punctuation EV.10 removes
/// from a token's edges.
const TOKEN_EDGES: [char; 14] = [
    '(', ')', '[', ']', '{', '}', '<', '>', '"', '\'', '`', ',', ';', ':',
];

/// Where the file paths of a text are, as byte ranges of it: EV.10's
/// tokens, runs between spaces with the brackets, quotes, backticks,
/// commas, semicolons and colons around them and a final full stop
/// removed, that hold a `/` or a `\` and end in a file's extension
/// (`extension`), each whole, as SCCG reads them (D5). Only a token that
/// is no path so is then split at a full-width bracket or ideographic
/// punctuation (`TOKEN_ENDS`), and each piece read the same way, so
/// `試験（tests/edit.rs）` and `、tests/edit.rs。` hold a path while
/// `資料/安全分析【第2版】.xlsx` stays one. So no path SCCG's reading finds
/// is ever lost. Prose run into a path with no space
/// (`試験はtests/edit.rsで確認`, `試験(tests/edit.rs)で確認`) makes the
/// token no path: a known limit, raised with SCCG (issue #60 there).
fn path_spans(text: &str) -> Vec<std::ops::Range<usize>> {
    let mut spans = Vec::new();
    for (from, token) in pieces(text, char::is_whitespace) {
        if let Some(span) = token_path(token) {
            spans.push(from + span.start..from + span.end);
            continue;
        }
        for (within, piece) in pieces(token, |c| TOKEN_ENDS.contains(&c)) {
            if let Some(span) = token_path(piece) {
                spans.push(from + within + span.start..from + within + span.end);
            }
        }
    }
    spans
}

/// The runs of `text` between characters that `ends`, each with its byte
/// offset in `text`.
fn pieces(text: &str, ends: fn(char) -> bool) -> impl Iterator<Item = (usize, &str)> {
    text.split(ends)
        .map(move |piece| (piece.as_ptr() as usize - text.as_ptr() as usize, piece))
}

/// The file path a token is, as EV.10 reads one (`path_spans`): the token
/// without the punctuation at its edges, as a byte range of it.
fn token_path(token: &str) -> Option<std::ops::Range<usize>> {
    let lead = token.len() - token.trim_start_matches(TOKEN_EDGES).len();
    let trimmed = token.trim_matches(TOKEN_EDGES);
    let trimmed = trimmed.strip_suffix('.').unwrap_or(trimmed);
    let trimmed = trimmed.trim_end_matches(TOKEN_EDGES);
    (trimmed.contains(['/', '\\']) && extension(trimmed).is_some())
        .then_some(lead..lead + trimmed.len())
}

/// EV.10's thresholds (`tool.thresholds`), which `check-evidence-restated`
/// reads (V36).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Restated {
    /// `requirement_identifier_count`: distinct identifiers that are one
    /// signal.
    identifiers: usize,
    /// `number_count`: numbers that are one signal.
    numbers: usize,
    /// `signal_count`: signals that make a candidate.
    signals: usize,
}

impl Restated {
    /// EV.10's thresholds in `catalogue`; none when one is not published,
    /// and the check then finds nothing.
    fn of(catalogue: &Catalogue) -> Option<Self> {
        let guideline = catalogue.guideline("EV.10")?;
        let value = |id: &str| {
            guideline
                .tool
                .thresholds
                .iter()
                .find(|threshold| threshold.id == id)
                .and_then(|threshold| usize::try_from(threshold.value).ok())
        };
        Some(Self {
            identifiers: value("requirement_identifier_count")?,
            numbers: value("number_count")?,
            signals: value("signal_count")?,
        })
    }
}

/// Whether `text`, an evidence element's text as written, holds at least
/// `signal_count` of EV.10's three signals (V36): at least
/// `requirement_identifier_count` distinct requirement-style identifiers
/// (`identifiers`), a file path (`text_paths`), and at least `number_count`
/// numbers (`numbers`). An identifier is read outside the file paths, and a
/// number outside both.
fn restated(text: &str, thresholds: Restated) -> bool {
    // Only each path's span is blanked, never the prose around it.
    let spans = path_spans(text);
    let path = !spans.is_empty();
    let mut rest = String::with_capacity(text.len());
    let mut at = 0;
    for span in &spans {
        rest.push_str(&text[at..span.start]);
        rest.push(' ');
        at = span.end;
    }
    rest.push_str(&text[at..]);
    let found: Vec<String> = identifiers(&rest).into_iter().map(str::to_owned).collect();
    for identifier in &found {
        rest = without_identifier(&rest, identifier);
    }
    let signals = [
        found.len() >= thresholds.identifiers,
        path,
        numbers(&rest) >= thresholds.numbers,
    ];
    signals.iter().filter(|signal| **signal).count() >= thresholds.signals
}

/// Whether a character joins an identifier or a number to what is beside
/// it (EV.10): a letter, a digit or a hyphen. Letters are ASCII's, as
/// SCCG's own oracle reads them (`tests/oracle.py`), so a digit beside a
/// Japanese word is not joined to it.
fn joining(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '-'
}

/// The runs of `text` of joining characters, each a whole: an identifier
/// or a number is not joined to a further letter, digit or hyphen.
fn runs(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !joining(c))
        .filter(|run| !run.is_empty())
}

/// The distinct requirement-style identifiers of `text` (EV.10), in the
/// order first found: a run that is an upper-case letter followed by
/// upper-case letters or digits, then one or more hyphen-joined parts of
/// upper-case letters or digits of which the last is all digits (`ABC-12`,
/// `LIB-SEC-006`; not `Sn-1`, `ABC-12A` or `ABC-12-`).
fn identifiers(text: &str) -> Vec<&str> {
    let mut found: Vec<&str> = Vec::new();
    for run in runs(text) {
        let parts: Vec<&str> = run.split('-').collect();
        let upper = |part: &str| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        };
        let identifier = parts.len() >= 2
            && run.starts_with(|c: char| c.is_ascii_uppercase())
            && parts.iter().all(|part| upper(part))
            && parts
                .last()
                .is_some_and(|last| last.chars().all(|c| c.is_ascii_digit()));
        if identifier && !found.contains(&run) {
            found.push(run);
        }
    }
    found
}

/// `text` with each whole run that is `identifier` made a space.
fn without_identifier(text: &str, identifier: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut run = String::new();
    let flush = |run: &mut String, out: &mut String| {
        if run == identifier {
            out.push(' ');
        } else {
            out.push_str(run);
        }
        run.clear();
    };
    for c in text.chars() {
        if joining(c) {
            run.push(c);
        } else {
            flush(&mut run, &mut out);
            out.push(c);
        }
    }
    flush(&mut run, &mut out);
    out
}

/// How many numbers `text` holds (EV.10): runs of digits, with a comma or a
/// full stop allowed between digits, not joined to a letter, digit or
/// hyphen before or after (`joining`). So `1,017` and `1.0` are one number
/// each, `1.0.` is one, the digits of `W3C`, `G6` or `x86-64` are none, and
/// of `v1.2` only the `2` after the full stop is one, as SCCG's pattern
/// finds them.
fn numbers(text: &str) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let digit = |at: usize| chars.get(at).is_some_and(char::is_ascii_digit);
    let digits_from = |mut at: usize| {
        while digit(at) {
            at += 1;
        }
        at
    };
    let mut count = 0;
    let mut at = 0;
    while at < chars.len() {
        let free = at == 0 || !joining(chars[at - 1]);
        if !(digit(at) && free) {
            at += 1;
            continue;
        }
        // Every place the number could end: after its first digits, then
        // after each further `,` or `.` and digits. It ends at the last of
        // them that no letter, digit or hyphen follows.
        let mut ends = vec![digits_from(at)];
        while let Some(&end) = ends.last()
            && matches!(chars.get(end), Some(',' | '.'))
            && digit(end + 1)
        {
            ends.push(digits_from(end + 1));
        }
        match ends
            .iter()
            .rev()
            .find(|end| !chars.get(**end).is_some_and(|c| joining(*c)))
        {
            Some(&end) => {
                count += 1;
                at = end;
            }
            None => at += 1,
        }
    }
    count
}

/// Whether a cited location names a file that is itself the supporting
/// portion (V17; SCCG 0.12.0's EV.4, which reads the location as a path
/// whether or not it has a separator): the path, without the prose
/// punctuation around it and its query (a URL's after its host), is one
/// file's (`portion`). A space is allowed only inside a folder's name of a
/// path that starts as one (issue #1073, `one_spaced_path`), so
/// `C:\My Cases\tests\core.rs` is one file and
/// `./reports/vr-04.pdf, tests/core.rs` is not.
fn names_portion(location: &str) -> bool {
    let location = unpunctuated(location.trim());
    let (path, _) = split_address(location, location.contains("://"));
    let whole = path;
    let path = match path.split_once("://") {
        Some((_, after)) => host_and_rest(after).1,
        None => path,
    };
    if path.contains(char::is_whitespace) && !one_spaced_path(whole, path) {
        return false;
    }
    portion_at(path, location)
}

/// Whether a path with a space in it (`path`, of the address `whole`, its
/// query and fragment taken off) is still one path (issue #1073): `whole`
/// starts as a file's path (a drive, a root or `./`; not a URL, which holds
/// no space, so what follows one is prose or another address), nothing in
/// it lists (`,` or `;`), the file's name at its end has no space, and each
/// space is inside a folder's name, between two words of it: none at a
/// name's start or end (`reports/ tests`), and no word that is a file's
/// name, a drive, another address or the start of one (`vr-04.pdf and
/// tests`, `cases /srv`, `cases ./srv`, `cases ~/srv`). So
/// `C:\My Cases\tests\core.rs`.
fn one_spaced_path(whole: &str, path: &str) -> bool {
    if !starts_as_address(whole) || whole.contains("://") || path.contains([',', ';']) {
        return false;
    }
    let Some((folders, name)) = path.rsplit_once(['/', '\\']) else {
        return false;
    };
    !name.contains(char::is_whitespace)
        && folders.split(['/', '\\']).all(|folder| {
            !folder.contains(char::is_whitespace)
                || (folder.trim() == folder
                    && folder.split_whitespace().all(|word| {
                        !matches!(word, "." | ".." | "~")
                            && !word.ends_with(':')
                            && !word.contains("://")
                            && !file_name(word)
                    }))
        })
}

/// Whether a location (lower case) holds one of `terms` (V17, issue #925).
/// Its prose is read as a statement is. A path, a URL or an identifier in
/// it names a file, a page or a test, and only a whole part of it counts:
/// a label of a URL's host, a segment between separators, a query's key or
/// value, or the fragment (`wiki.example.org`, `…/wiki/spaces/…`,
/// `?revision=7`). A word inside a part does not: `tests/page.rs` names no
/// live page, nor `commands.rs#no_command_takes_a_path_from_the_page`, and
/// `contract_table.rs` cites no table. A location that starts as a path or
/// URL is one whole, its folders' names with their spaces each a part; in
/// any other, each part between spaces is one when it looks like one
/// (`is_address`), and keeps the words on either side of it apart. Of a
/// path or URL, only `parts` are read.
fn location_says(location: &str, terms: &[String], parts: Parts) -> bool {
    let location = location.trim();
    if starts_as_address(location) {
        return parts_say(location, terms, parts);
    }
    let mut prose = String::new();
    let mut found = false;
    for piece in location.split_inclusive(char::is_whitespace) {
        let word = piece.trim_end();
        if is_address(word) {
            found |= parts_say(unpunctuated(word), terms, parts);
            prose.push('\n');
            prose.push_str(&piece[word.len()..]);
        } else {
            prose.push_str(piece);
        }
    }
    found || any(&prose, terms)
}

/// Whether a location starts as a path or a URL: a scheme (`https://`), a
/// drive (`c:\`), or a root or relative start (`/`, `\\`, `./`, `../`,
/// `~/`).
fn starts_as_address(location: &str) -> bool {
    let scheme = location.split_once("://").is_some_and(|(scheme, _)| {
        scheme.starts_with(|c: char| c.is_ascii_alphabetic())
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
    });
    let mut chars = location.chars();
    let drive = matches!(
        (chars.next(), chars.next(), chars.next()),
        (Some(letter), Some(':'), Some('/' | '\\')) if letter.is_ascii_alphabetic()
    );
    scheme
        || drive
        || ["/", "\\", "./", "../", ".\\", "..\\", "~/"]
            .iter()
            .any(|start| location.starts_with(start))
}

/// A part of a location without the punctuation of the prose around it.
fn unpunctuated(part: &str) -> &str {
    part.trim_start_matches(['(', '[', '"', '\''])
        .trim_end_matches([',', ';', ':', '.', ')', ']', '"', '\''])
}

/// Whether a part of a location with no space in it is a path, a URL or an
/// identifier, not a word of prose: it starts as an address, holds `_` or
/// `\`, two `/` or one at its end, a parameter (a `?` or `#` and a
/// `key=`), or ends in a file's name (a stem and an extension of two to five
/// letters or digits, one a letter), before any query or fragment. So
/// `tests/page.rs`, `report.pdf#page=3`, `list.html?page=2`,
/// `reports/list?page=2` and `run_tests` are; `Wiki/Confluence`, `Table#5`,
/// `Rev.3` and `Rev.B` are not.
fn is_address(part: &str) -> bool {
    let part = unpunctuated(part);
    let (path, _) = split_address(part, part.contains("://"));
    let last = path.rsplit(['/', '\\']).next().unwrap_or_default();
    let parameter = part.match_indices(['?', '#']).any(|(at, _)| {
        part[at + 1..].split_once('=').is_some_and(|(key, _)| {
            !key.is_empty()
                && key
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        })
    });
    starts_as_address(part)
        || part.contains(['_', '\\'])
        || path.matches('/').count() >= 2
        || path.ends_with('/')
        || parameter
        || file_name(last)
}

/// Whether a part with no separator in it is a file's name: a stem and an
/// extension of two to five letters or digits, one a letter (`page.rs`;
/// not `Rev.3`).
fn file_name(part: &str) -> bool {
    part.rsplit_once('.').is_some_and(|(stem, extension)| {
        !stem.is_empty()
            && (2..=5).contains(&extension.len())
            && extension.chars().all(|c| c.is_ascii_alphanumeric())
            && extension.chars().any(|c| c.is_ascii_alphabetic())
    })
}

/// Which whole parts of a path or URL are read for a marker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Parts {
    /// Every one: a label of a URL's host, a segment, a query's key or
    /// value, and the fragment (V17).
    All,
    /// Those that name what is located or the state of it: a label of a
    /// URL's host, a segment and a query's value (`/latest/`,
    /// `?version=latest`); not a query's key or the fragment, which select a
    /// part or a view of it (`?page=2`, `#page=12`) or say where in it (V19,
    /// issue #1000).
    Named,
}

/// Whether a whole part of a path or URL (lower case), of those `parts`
/// reads, is one of `terms`: a label of a URL's host, a segment between `/`
/// or `\`, a query's key or value, or the fragment.
fn parts_say(address: &str, terms: &[String], parts: Parts) -> bool {
    let (host, rest) = match address.split_once("://") {
        Some((_, after)) => host_and_rest(after),
        None => ("", address),
    };
    let is = |part: &str| terms.iter().any(|term| term == part.trim());
    const SEPARATORS: [char; 7] = ['/', '\\', '?', '&', '=', '#', ';'];
    host.split(['.', ':']).any(is)
        || match parts {
            Parts::All => rest.split(SEPARATORS).any(is),
            Parts::Named => named_parts(rest, address.contains("://"))
                .split(SEPARATORS)
                .any(is),
        }
}

/// A path or URL, or what follows a URL's host, with no query key and no
/// fragment: each query's values in its place as segments. Read a word at
/// a time, between spaces, so that a query or a fragment ends at a space
/// and a second address after it is read too; the first word is a URL's
/// when `url` is, and so is one that holds `://`.
fn named_parts(address: &str, url: bool) -> String {
    let mut named = String::new();
    for (index, piece) in address.split_inclusive(char::is_whitespace).enumerate() {
        let word = piece.trim_end();
        let (path, query) = split_address(word, (url && index == 0) || word.contains("://"));
        named.push_str(path);
        for parameter in query.unwrap_or_default().split(['&', ';']) {
            if let Some((_, value)) = parameter.split_once('=') {
                named.push('/');
                named.push_str(value);
            }
        }
        named.push_str(&piece[word.len()..]);
    }
    named
}

/// A path or URL with no space in it, as its path and its query (without
/// its `?`), with no fragment. A URL's fragment starts at its first `#` and
/// its query at the first `?` before it (RFC 3986, 3). A file's path may
/// hold either in a name: its fragment is after its last `#`, as V17 reads
/// it, when that is not empty and holds no separator (`vr-04.pdf#page=12`;
/// not the folder of `docs/C#/report.pdf`), and its query after the first
/// `?` before it.
fn split_address(address: &str, url: bool) -> (&str, Option<&str>) {
    let before = if url {
        address.split('#').next().unwrap_or_default()
    } else {
        match address.rsplit_once('#') {
            Some((before, fragment)) if !fragment.is_empty() && !fragment.contains(['/', '\\']) => {
                before
            }
            _ => address,
        }
    };
    match before.split_once('?') {
        Some((path, query)) => (path, Some(query)),
        None => (before, None),
    }
}

/// Where a host ends, after the `//` before it (SCCG 0.12.2): at the next
/// `/` or `\`. One rule for EV.4 and EV.10's paths (`extension`) and for
/// a URL's parts (`host_and_rest`), which also ends it at a query or a
/// fragment, as a URL needs.
const HOST_ENDS: [char; 2] = ['/', '\\'];

/// A URL's host, with its port, and what follows it, from what follows its
/// `scheme://`: the host ends as `HOST_ENDS` says, or at a `?` or `#`.
fn host_and_rest(after: &str) -> (&str, &str) {
    let end = after
        .find(|c: char| HOST_ENDS.contains(&c) || matches!(c, '?' | '#'))
        .unwrap_or(after.len());
    let authority = &after[..end];
    let host = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    (host, &after[end..])
}

/// What a hosted repository's URL names a file or a folder at (V19, issue
/// #998).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reference<'a> {
    Branch(&'a str),
    Tag(&'a str),
    Commit(&'a str),
}

/// The references the URLs of a location name, each with its URL, read as
/// `location_says` finds its addresses: the whole location when it starts
/// as one, else each part between spaces that starts with a scheme.
fn references(location: &str) -> impl Iterator<Item = (&str, Reference<'_>)> {
    let location = location.trim();
    let addresses: Vec<&str> = if starts_as_address(location) {
        vec![location]
    } else {
        location
            .split_whitespace()
            .map(unpunctuated)
            .filter(|part| starts_as_address(part))
            .collect()
    };
    addresses
        .into_iter()
        .filter_map(|address| reference(address).map(|found| (address, found)))
}

/// The reference an `http` or `https` URL names, where it has a hosted
/// repository's form: `<owner>/<repo>/blob|tree|raw|blame/<ref>` (GitHub,
/// and GitLab's older form), `…/-/blob|tree|raw|blame/<ref>` (GitLab),
/// `<owner>/<repo>/src|raw/branch|tag|commit/<ref>` (Gitea, Forgejo, which
/// say which), `raw.githubusercontent.com/<owner>/<repo>/<ref>` and
/// `bitbucket.org/<owner>/<repo>/src/<ref>`. A `<ref>` of `refs/heads/<name>`
/// or `refs/tags/<name>` says which; any other is read by `named`.
fn reference(address: &str) -> Option<Reference<'_>> {
    let (scheme, after) = address.split_once("://")?;
    if !(scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https")) {
        return None;
    }
    let (host, rest) = host_and_rest(after);
    let host = host.split(':').next().unwrap_or_default();
    let path = rest.split(['?', '#']).next().unwrap_or_default();
    let segments: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
    let at = |index: usize| segments.get(index).copied();
    let is = |index: usize, names: &[&str]| {
        at(index).is_some_and(|part| names.iter().any(|name| part.eq_ignore_ascii_case(name)))
    };
    const VIEWS: [&str; 4] = ["blob", "tree", "raw", "blame"];
    let start = if host.eq_ignore_ascii_case("raw.githubusercontent.com") {
        2
    } else if host.eq_ignore_ascii_case("bitbucket.org") && is(2, &["src"]) {
        3
    } else if is(2, &["src", "raw"]) && is(3, &["branch", "tag", "commit"]) {
        let name = at(4)?;
        return Some(match segments[3].to_ascii_lowercase().as_str() {
            "branch" => Reference::Branch(name),
            "tag" => Reference::Tag(name),
            _ => Reference::Commit(name),
        });
    } else if is(2, &VIEWS) {
        3
    } else {
        // GitLab's `/-/`, after the group, its subgroups and the project.
        (2..segments.len()).find(|&index| segments[index] == "-" && is(index + 1, &VIEWS))? + 2
    };
    let first = at(start)?;
    if first == "refs" {
        let name = at(start + 2)?;
        return match at(start + 1)? {
            "heads" => Some(Reference::Branch(name)),
            "tags" => Some(Reference::Tag(name)),
            _ => None,
        };
    }
    Some(named(first))
}

/// What a reference named in a URL is taken as (V19): a commit when it is 7
/// to 40 hexadecimal digits, or 64; a tag when it holds a version number, a
/// digit, a dot and a digit (`v0.7.0`, `0.7.0`, `release-1.2`); else a
/// branch (`main`, `develop`, `HEAD`). A URL cannot tell a tag from a branch:
/// a branch named as a version is taken as a tag, and a tag with no version
/// number as a branch.
fn named(reference: &str) -> Reference<'_> {
    let hex = reference.chars().all(|c| c.is_ascii_hexdigit());
    if hex && ((7..=40).contains(&reference.len()) || reference.len() == 64) {
        return Reference::Commit(reference);
    }
    let version = reference
        .as_bytes()
        .windows(3)
        .any(|three| three[0].is_ascii_digit() && three[1] == b'.' && three[2].is_ascii_digit());
    if version {
        Reference::Tag(reference)
    } else {
        Reference::Branch(reference)
    }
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
    use super::{
        Parts, Reference, TOKEN_EDGES, contains_word, extension, identifiers, location_says,
        numbers, path_spans, points_within, references, requirement_phrasing, text_paths,
    };

    /// What SCCG's own cases for CL.1 leave out of the rule's words.
    #[test]
    fn requirement_phrasing_is_whole_words_outside_quotations() {
        let terms = ["shall", "must", "is required to", "needs to"].map(str::to_owned);
        for (text, expected) in [
            ("The pump is\n  Required   to stop.", true),
            ("The pump is required.", false),
            ("The shallow must_have mustard marshall.", false),
            ("(MUST) stop", true),
            // Not joined across a quotation.
            ("The pump is \"always\" required to stop.", false),
            ("It obeys \"a\" and \"it shall stop\".", false),
            // Nothing but punctuation outside: the quotation is read.
            ("\"It shall stop\" - \"now\".", true),
            // An apostrophe quotes nothing.
            ("The rule 'it shall stop' holds.", true),
            // One mark left over: all of it is read.
            ("It obeys \"it shall stop\" and \" more.", true),
            ("It obeys “it shall 「stop」”.", true),
            ("", false),
        ] {
            assert_eq!(requirement_phrasing(text, &terms), expected, "{text}");
        }
    }

    /// The file paths of each text, as `path_spans` finds them: whole
    /// tokens, a full-width bracket or ideographic punctuation ending one.
    #[test]
    fn a_path_in_text_is_a_whole_token() {
        for (text, expected) in [
            // Works: full-width marks around the path.
            ("試験（tests/edit.rs）", vec!["tests/edit.rs"]),
            ("試験は「tests/brake.rs」を参照", vec!["tests/brake.rs"]),
            ("試験は、tests/edit.rs。", vec!["tests/edit.rs"]),
            (
                "「tests/ブレーキ.rs」と「data/données.csv」",
                vec!["tests/ブレーキ.rs", "data/données.csv"],
            ),
            ("（docs/設計・仕様.md）", vec!["docs/設計・仕様.md"]),
            // A whole token SCCG reads as a path is never split.
            (
                "資料/安全分析【第2版】.xlsx",
                vec!["資料/安全分析【第2版】.xlsx"],
            ),
            ("docs/（案）設計.md", vec!["docs/（案）設計.md"]),
            // A whole token, as SCCG reads it: what is run into it is its.
            ("SR-12とSR-14の資料/a.rs", vec!["SR-12とSR-14の資料/a.rs"]),
            // The known limit: prose run into the path with no space.
            ("試験はtests/edit.rsで確認", vec![]),
            ("試験(tests/edit.rs)で確認", vec![]),
            // No separator: no path.
            ("安全分析_1.0版.xlsx", vec![]),
            ("intranet.example.comの資料", vec![]),
            ("tests/a.rs-old", vec![]),
        ] {
            let found: Vec<&str> = path_spans(text)
                .into_iter()
                .map(|span| &text[span])
                .collect();
            assert_eq!(found, expected, "{text}");
            assert!(keeps_sccgs_paths(text), "{text}");
        }
    }

    /// SCCG's reading of a text's paths: its whitespace tokens, trimmed,
    /// that hold a separator and end in an extension.
    fn sccgs_paths(text: &str) -> Vec<&str> {
        text.split_whitespace()
            .map(|token| {
                let token = token.trim_matches(TOKEN_EDGES);
                let token = token.strip_suffix('.').unwrap_or(token);
                token.trim_matches(TOKEN_EDGES)
            })
            .filter(|token| token.contains(['/', '\\']) && extension(token).is_some())
            .collect()
    }

    /// Whether every path SCCG's reading finds in `text` is found.
    fn keeps_sccgs_paths(text: &str) -> bool {
        let found: Vec<&str> = text_paths(text).collect();
        sccgs_paths(text).iter().all(|path| found.contains(path))
    }

    /// In ASCII text a path is a whole token between spaces, as EV.10
    /// defines one: the tokens that hold a separator and end in a file's
    /// extension.
    #[test]
    fn in_ascii_text_the_paths_are_evs_tokens() {
        let text = "W3C tests: every case (crates/sacm/tests/w3c.rs), see a/b.rs#L4; \
             c\\d.py. https://www.iso.org x/y.rs-old \"docs/HA-01.pdf\" [r/s.md] \
             index.html#/req/SR-12, spec.html#/req/x.";
        let tokens = sccgs_paths(text);
        assert_eq!(
            tokens,
            [
                "crates/sacm/tests/w3c.rs",
                "a/b.rs#L4",
                "c\\d.py",
                "docs/HA-01.pdf",
                "r/s.md",
                "index.html#/req/SR-12",
                "spec.html#/req/x"
            ]
        );
        assert_eq!(text_paths(text).collect::<Vec<_>>(), tokens);
    }

    /// EV.10's numbers as SCCG's own oracle finds them (`tests/oracle.py`,
    /// its `_NUMBER` pattern), each count checked against it.
    #[test]
    fn ev10_numbers_are_found_as_sccgs_pattern_finds_them() {
        for (text, count) in [
            ("v1.2", 1),
            ("12.5a", 1),
            ("1,017 and 1.0.", 2),
            ("x86-64 W3C G6", 0),
            ("3台のリグで120回", 2),
            ("1..2", 2),
            ("1,,2", 2),
            ("a-1 1-a 7", 1),
            ("2024-01-05", 0),
            ("1.2.3.4", 1),
            ("5.x 6", 2),
        ] {
            assert_eq!(numbers(text), count, "{text}");
        }
    }

    #[test]
    fn ev10_identifiers_are_whole_runs_each_once() {
        assert_eq!(
            identifiers("LIB-SEC-006, (SR-12) SR-12 X-1 Y2-3 HA-2024-01"),
            ["LIB-SEC-006", "SR-12", "X-1", "Y2-3", "HA-2024-01"]
        );
        assert_eq!(
            identifiers("Sn-1 ABC-12A ABC-12- -AB-1 ABC 2AB-1 AB-C"),
            Vec::<&str>::new()
        );
    }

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
    fn a_location_is_read_as_prose_and_a_path_by_its_whole_parts() {
        let words = |location: &str| {
            let terms: Vec<String> = [
                "page",
                "table",
                "wiki",
                "confluence",
                "section",
                "main branch",
                "rev",
                "revision",
            ]
            .map(str::to_owned)
            .to_vec();
            terms
                .iter()
                .filter(|term| {
                    location_says(
                        &location.to_lowercase(),
                        std::slice::from_ref(term),
                        Parts::All,
                    )
                })
                .cloned()
                .collect::<Vec<_>>()
        };
        let none: [&str; 0] = [];
        // Issue #925: no word inside a segment, a file's name, a fragment
        // or an identifier.
        assert_eq!(
            words("crates/af-desktop/tests/commands.rs#no_command_takes_a_path_from_the_page"),
            none
        );
        assert_eq!(words("crates/af-export/tests/page.rs"), none);
        assert_eq!(words("crates/x/tests/contract_table.rs"), none);
        assert_eq!(words("crates/x/tests/contract-table.rs"), none);
        assert_eq!(words("table.pdf"), none);
        assert_eq!(words("https://example.org/docs/page.html#section-2"), none);
        assert_eq!(
            words(r"S:\Safety Case\Braking Table Results\vr-04.pdf"),
            none
        );
        assert_eq!(words("See tests/page.rs, line 4."), none);
        assert_eq!(words("Rev_B"), none);
        // A whole part: a host's label, a segment, a query's key.
        assert_eq!(
            words("https://user@wiki.example.org:8443/braking"),
            ["wiki"]
        );
        assert_eq!(
            words("https://acme.atlassian.net/wiki/spaces/SAF/pages/123/Braking"),
            ["wiki"]
        );
        assert_eq!(
            words("https://wiki.example.org/pages/viewpage.action?pageId=12&revision=7"),
            ["wiki", "revision"]
        );
        assert_eq!(words(r"C:\reports\page\vr-04.pdf"), ["page"]);
        // Prose, and prose beside a path.
        assert_eq!(
            words("Validation report VR-04, section 6.3, table 12"),
            ["table", "section"]
        );
        assert_eq!(words("My reports/vr-04.pdf page 3"), ["page"]);
        assert_eq!(words("Team Wiki/Confluence space"), ["wiki", "confluence"]);
        assert_eq!(words("Braking results, Table#5"), ["table"]);
        assert_eq!(
            words("Confluence page Rev.3"),
            ["page", "confluence", "rev"]
        );
        // A path left out, or a line break, keeps words apart.
        assert_eq!(words("main reports/x.pdf branch"), none);
        assert_eq!(words("main https://branch.example.org/ head"), none);
        assert_eq!(words("Built from main\nbranch head"), none);
    }

    #[test]
    fn a_query_or_a_fragment_names_no_mutable_source() {
        // Issue #1000 (V19): EV.8 reads a path or URL for a mutable source
        // by its host, its segments and its query's values. A query's key
        // or a fragment selects a part or a view of what it locates.
        let page = ["page".to_owned()];
        let says = |location: &str, term: &str| {
            location_says(&location.to_lowercase(), &[term.to_owned()], Parts::Named)
        };
        let mutable = |location: &str| says(location, "page");
        assert!(!mutable("reports/vr-04.pdf#page=12"));
        assert!(!mutable("report.pdf#page=12"));
        assert!(!mutable("https://example.org/reports/braking.pdf#page=3"));
        assert!(!mutable(
            "https://example.org/reports/braking.pdf#page=3&zoom=100"
        ));
        assert!(!mutable("https://example.org/reports?page=2"));
        assert!(!mutable(r"C:\reports\vr-04.pdf#page=3"));
        assert!(!mutable("See reports/vr-04.pdf#page=12."));
        assert!(!mutable("docs/list.html?page=2"));
        // A query or a fragment ends at a space; a path with a parameter
        // and no file's name is a path; a `#` in a folder's name is no
        // fragment.
        assert!(!mutable(r"C:\reports\vr-04.pdf#page=3 (signed copy)"));
        assert!(!mutable("./reports/vr-04.pdf#page=12 annex B"));
        assert!(!mutable("example.org/reports?page=2"));
        assert!(!mutable("See reports/list?page=2 and report#page=3."));
        assert!(!mutable("docs/C#/vr-04.pdf#page=12"));
        // A host's label, a segment and a query's value are still read, a
        // second address after a fragment too, and the prose around a path.
        assert!(mutable("https://page.example.org/braking"));
        assert!(mutable("https://example.org/page/braking.pdf#sec-2"));
        assert!(mutable(r"C:\reports\page\vr-04.pdf#page=3"));
        assert!(mutable("./docs/C# notes/page/report.pdf"));
        assert!(mutable("My reports/vr-04.pdf#page=3, page 3"));
        assert!(mutable("Page 3 of the latest report"));
        assert!(says("https://docs.example.org/latest/manual.pdf", "latest"));
        assert!(says("https://ci.example.org/report?build=latest", "latest"));
        assert!(says(
            "https://example.org/r.pdf#page=3 https://example.org/wiki/b",
            "wiki"
        ));
        assert!(says("./r.pdf#page=12 ./wiki/braking.md", "wiki"));
        // Every part is read for the other markers (V17): EV.4's `page`.
        assert!(location_says(
            "reports/vr-04.pdf#page=12",
            &page,
            Parts::All
        ));
        assert!(location_says(
            "https://example.org/reports?page=2",
            &page,
            Parts::All
        ));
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
        assert!(!points_within("Report#5"));
        assert!(!points_within("Safety plan#3"));
        assert!(!points_within("VR-04#2"));
        assert!(!points_within("report.pdf#see the summary"));
        assert!(points_within("docs/C# notes/report.pdf#sec-2"));
        assert!(points_within("My reports/vr-04.pdf#page=3&zoom=100"));
        assert!(points_within(r"C:\reports\vr-04.pdf#page=3"));
        assert!(!points_within("reports/vr-04.pdf#zoom=100"));
        assert!(!points_within("reports/vr-04.pdf#view=FitH&toolbar=0"));
        assert!(!points_within("index.html#top"));
    }

    #[test]
    fn a_repository_url_names_a_branch_a_tag_or_a_commit() {
        use Reference::{Branch, Commit, Tag};
        fn first(location: &str) -> Option<Reference<'_>> {
            references(location).next().map(|(_, reference)| reference)
        }
        // Issue #998: a branch, which moves.
        assert_eq!(
            first("https://github.com/o/r/blob/main/src/lib.rs#L12"),
            Some(Branch("main"))
        );
        assert_eq!(
            first("https://github.com/o/r/tree/develop/tests"),
            Some(Branch("develop"))
        );
        assert_eq!(
            first("https://gitlab.com/group/sub/project/-/blob/master/README.md"),
            Some(Branch("master"))
        );
        assert_eq!(
            first("https://raw.githubusercontent.com/o/r/main/x.rs"),
            Some(Branch("main"))
        );
        assert_eq!(
            first("https://github.com/o/r/blob/refs/heads/v1.2/x.rs"),
            Some(Branch("v1.2"))
        );
        assert_eq!(
            first("https://codeberg.org/o/r/src/branch/main/x.rs"),
            Some(Branch("main"))
        );
        assert_eq!(
            first("https://bitbucket.org/o/r/src/trunk/x.rs"),
            Some(Branch("trunk"))
        );
        assert_eq!(
            first("See https://github.com/o/r/blob/HEAD/x.rs, line 4."),
            Some(Branch("HEAD"))
        );
        assert_eq!(first("https://github.com/o/r/tree/v1"), Some(Branch("v1")));
        // A `-` in a GitHub path is no GitLab form.
        assert_eq!(
            first("https://github.com/o/r/blob/main/docs/-/notes.md"),
            Some(Branch("main"))
        );
        // In prose, the URL is what names it.
        assert_eq!(
            references("Tests: https://github.com/o/r/blob/main/x.rs, and the plan.")
                .map(|(address, _)| address)
                .collect::<Vec<_>>(),
            ["https://github.com/o/r/blob/main/x.rs"]
        );
        // A commit or a tag, which does not.
        assert_eq!(
            first("https://github.com/o/r/blob/0123abc/x.rs"),
            Some(Commit("0123abc"))
        );
        assert_eq!(
            first("https://github.com/o/r/blob/0123456789abcdef0123456789abcdef01234567/x.rs"),
            Some(Commit("0123456789abcdef0123456789abcdef01234567"))
        );
        assert_eq!(
            first("https://github.com/o/r/blob/v0.7.0/x.rs"),
            Some(Tag("v0.7.0"))
        );
        assert_eq!(
            first("https://github.com/o/r/tree/0.7.0"),
            Some(Tag("0.7.0"))
        );
        assert_eq!(
            first("https://gitlab.example.org/g/p/-/tree/release-1.2/docs"),
            Some(Tag("release-1.2"))
        );
        assert_eq!(
            first("https://github.com/o/r/blob/refs/tags/stable/x.rs"),
            Some(Tag("stable"))
        );
        assert_eq!(
            first("https://codeberg.org/o/r/src/tag/stable/x.rs"),
            Some(Tag("stable"))
        );
        // No repository's form, or no URL: nothing.
        for location in [
            "crates/af-api/tests/blob/main.rs",
            "blob/main/x.rs",
            "https://example.org/docs/tree/main",
            "https://example.org/reports/vr-04.pdf",
            "https://github.com/o/r",
            "https://github.com/o/r/commit/0123abc",
            "https://github.com/o/r/releases/tag/v0.7.0",
            "ftp://github.com/o/r/blob/main/x.rs",
            "https://github.com/o/r/blob/",
        ] {
            assert_eq!(first(location), None, "{location}");
        }
    }
}
