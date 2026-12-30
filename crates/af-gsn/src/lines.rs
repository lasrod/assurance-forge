//! How much a document would have drawn, counted before anything is made of
//! it (FL2 of `docs/security/threat-model.md`): a view and its layout hold an
//! entry for each line and each assurance claim point, with the ids it names,
//! and an element's text again wherever another names it. A file of a few
//! megabytes can ask for gigabytes of either.
//!
//! The text is counted by one rule for every kind of reference, not by what
//! each part of the view repeats today: an element's whole text is charged
//! for every reference to it after the first. It comes to more than is held.

use sacm::model::{
    AbstractClass, Document, ElementId, ElementKind, LangString, ReferenceEnd, SacmElement,
};
use std::collections::{HashMap, HashSet};

use crate::view::{Linked, cited_through, package_of};

/// The most lines and assurance claim points a file is opened with, and a
/// pattern may bring a case to. Goals with a name and a statement, one line
/// each, are over the size a file may have before they have as many.
pub const LINES_MAX: usize = 200_000;

/// The most text, in bytes, that a view may hold again ([`repeated`]). Twice
/// the size a file may have.
pub const REPEATED_MAX: usize = 64 * 1024 * 1024;

/// How many times [`LINES_MAX`] and [`REPEATED_MAX`] the instances of a
/// pattern may come to by the count made before they are, which takes every
/// line of the pattern for one in each instance. What they come to is
/// counted once they are made.
const BEFORE_BUILDING: usize = 5;

/// The names in `ids`, each once.
fn distinct(ids: &[ElementId]) -> HashSet<&str> {
    ids.iter().map(ElementId::as_str).collect()
}

/// How many names there are in `ids`, each counted once.
fn count(ids: &[ElementId]) -> usize {
    // Most hold one: no set is made for it.
    if ids.len() < 2 {
        ids.len()
    } else {
        distinct(ids).len()
    }
}

/// The lines and assurance claim points of `document`: for each relationship,
/// one for each element it names as a source, and one for each it names as a
/// meta-claim, named twice or not, drawn or not.
pub fn lines(document: &Document) -> usize {
    document
        .elements()
        .map(|element| count(element.sources()) + count(element.meta_claims()))
        .sum()
}

/// The bytes of `value` and of its language.
fn long(value: &LangString) -> usize {
    value.content().map_or(0, str::len) + value.lang().map_or(0, str::len)
}

/// The bytes of what `element` itself says: its id, name and every other text
/// it holds.
fn said(element: SacmElement<'_>) -> usize {
    let texts = [element.content(), element.key(), element.location()];
    let strings = [
        element.gid(),
        element.version(),
        element.date(),
        element.start_time(),
        element.end_time(),
        element.value(),
        element.external_reference(),
        element.uuid(),
        element.label(),
    ];
    element.id().as_str().len()
        + element.name().map_or(0, long)
        + strings.into_iter().flatten().map(str::len).sum::<usize>()
        + texts
            .into_iter()
            .flatten()
            .flat_map(|text| text.values())
            .map(long)
            .sum::<usize>()
}

/// Whether `element` is part of what another says: a description, a note, a
/// tagged value or an implementation constraint.
fn is_part(element: SacmElement<'_>) -> bool {
    element.kind().is_a(AbstractClass::UtilityElement)
}

/// The texts of the elements of one document, each worked out once.
struct Texts<'d> {
    document: &'d Document,
    own: HashMap<&'d str, usize>,
    names: HashMap<&'d str, usize>,
}

impl<'d> Texts<'d> {
    fn of(document: &'d Document) -> Self {
        Self {
            document,
            own: HashMap::new(),
            names: HashMap::new(),
        }
    }

    /// The bytes of what `element` says and its descriptions, notes, tagged
    /// values and constraints do, with what those read of the terms and
    /// elements they name: an expression is read as its term's value (L8),
    /// and a term context as its term (T4).
    fn own(&mut self, element: SacmElement<'d>) -> usize {
        let id = element.id().as_str();
        if let Some(own) = self.own.get(id) {
            return *own;
        }
        let mut own = 0_usize;
        let mut todo = vec![element];
        while let Some(part) = todo.pop() {
            own = own.saturating_add(said(part));
            for end in [
                ReferenceEnd::Expression,
                ReferenceEnd::ReferencedArtifactElement,
            ] {
                for read in distinct(part.references(end)) {
                    if let Some(read) = self.document.get(read) {
                        let parts = read.children().filter(|child| is_part(*child));
                        own = parts.fold(own.saturating_add(said(read)), |sum, part| {
                            sum.saturating_add(said(part))
                        });
                    }
                }
            }
            todo.extend(part.children().filter(|child| is_part(*child)));
        }
        self.own.insert(id, own);
        own
    }

    /// The bytes that name the argument package `element` is in, which stand
    /// at each element of it: its id, its name and its tags.
    fn package(&mut self, element: SacmElement<'d>) -> usize {
        let Some(package) = package_of(element) else {
            return 0;
        };
        self.naming(package)
    }

    /// The bytes that name `package`, an argument package or an interface:
    /// its id, its name and its tags.
    fn naming(&mut self, package: SacmElement<'d>) -> usize {
        let id = package.id().as_str();
        if let Some(named) = self.names.get(id) {
            return *named;
        }
        let tags = package.children().filter(|child| child.key().is_some());
        let named = tags.map(said).fold(said(package), usize::saturating_add);
        self.names.insert(id, named);
        named
    }
}

/// The bytes `element` is shown by: its id, its name and its tags, a GSN
/// identifier among them.
fn shown(element: SacmElement<'_>) -> usize {
    let tags = element.children().filter(|child| child.key().is_some());
    tags.map(said).fold(
        element.id().as_str().len() + element.name().map_or(0, long),
        usize::saturating_add,
    )
}

/// What a reference is counted as beside the text it repeats: the entry that
/// holds it.
const A_REFERENCE: usize = 100;

/// The bytes of the longest id in `document`, or name of a package or an
/// interface: what an element has of another besides its text, such as the
/// interface it is cited through or the pattern it is in, comes to no more
/// than a few of these.
fn longest(document: &Document) -> usize {
    document
        .elements()
        .map(|element| {
            let id = element.id().as_str().len();
            // A package or an interface: what holds more than its own texts.
            let holds = element.children().any(|child| !is_part(child));
            let name = element.name().filter(|_| holds).map_or(0, long);
            id.max(name)
        })
        .max()
        .unwrap_or(0)
}

/// The bytes of `id`.
fn length(id: Option<&ElementId>) -> usize {
    id.map_or(0, |id| id.as_str().len())
}

/// The text, in bytes, that the view of `document` would hold again, of the
/// document alone ([`REPEATED_MAX`]): each element's text for every reference
/// to it after the first and for every element that cites it, read through;
/// the ids of a relationship, its target and its reasoning at each of its
/// lines and points; the name of each element's package at it; and the ids of
/// each claim point at every line of the argument below it. And at every
/// element, the longest name one may have of another ([`longest`]), whatever
/// for.
pub fn repeated(document: &Document) -> usize {
    let mut texts = Texts::of(document);
    let mut total = 0_usize;
    let mut named: HashMap<&str, usize> = HashMap::new();
    let nothing = Linked::default();
    let longest = longest(document);
    for element in document.elements() {
        for end in ReferenceEnd::ALL {
            let ids = element.references(*end);
            match ids {
                [] => {}
                [id] => *named.entry(id.as_str()).or_default() += 1,
                // A line is drawn once for an element named twice.
                ids if matches!(end, ReferenceEnd::Source | ReferenceEnd::MetaClaim) => {
                    for id in distinct(ids) {
                        *named.entry(id).or_default() += 1;
                    }
                }
                // Evidence lists what it cites as often as it names it.
                ids => {
                    for id in ids {
                        *named.entry(id.as_str()).or_default() += 1;
                    }
                }
            }
        }
        if is_part(element) {
            continue;
        }
        total = total
            .saturating_add(texts.package(element))
            .saturating_add(longest);
        let at_each = count(element.sources()) + count(element.meta_claims());
        if at_each > 0 {
            let ids = length(Some(element.id()))
                + length(element.target())
                + length(element.reasoning())
                + length(element.sources().first());
            total = total.saturating_add(ids.saturating_mul(at_each));
        }
        if element.is_citation()
            && element.hrefs(ReferenceEnd::CitedElement).is_empty()
            && let Ok(through) = cited_through(document, &nothing, element)
        {
            let cited = texts
                .own(through.cited)
                .saturating_add(texts.package(through.cited));
            total = total.saturating_add(cited);
        }
    }
    for (id, times) in named {
        if times > 1
            && let Some(element) = document.get(id)
        {
            let again = texts
                .own(element)
                .saturating_add(texts.package(element))
                .saturating_add(A_REFERENCE)
                .saturating_mul(times - 1);
            total = total.saturating_add(again);
        }
    }
    total
        .saturating_add(confidence(document))
        .saturating_add(evidence(document))
        .saturating_add(justified(document, &mut texts))
}

/// How many of the evidence that cites a resource each piece of it names
/// (EV8): what the evidence register makes, and what is counted here.
pub const SHARED_WITH_MAX: usize = 20;

/// The text, in bytes, that the evidence register holds again beside what is
/// cited: at each piece of evidence, the others that cite its resource, and
/// all that a report it cites covers.
fn evidence(document: &Document) -> usize {
    // What the relationships of each artifact name as targets.
    let mut covered: HashMap<&str, usize> = HashMap::new();
    for element in document.elements() {
        let sources = element.references(ReferenceEnd::ArtifactSource);
        if sources.is_empty() {
            continue;
        }
        let targets = distinct(element.references(ReferenceEnd::ArtifactTarget))
            .into_iter()
            .filter_map(|id| document.get(id))
            .map(|target| shown(target) + target.version().map_or(0, str::len) + A_REFERENCE)
            .fold(0, usize::saturating_add);
        for source in distinct(sources) {
            let covers = covered.entry(source).or_default();
            *covers = covers.saturating_add(targets);
        }
    }
    let mut total = 0_usize;
    // How many cite each resource, and the most one of them is shown by.
    let mut citing: HashMap<&str, (usize, usize)> = HashMap::new();
    for element in document.elements() {
        for cited in distinct(element.references(ReferenceEnd::ReferencedArtifactElement)) {
            total = total.saturating_add(covered.get(cited).copied().unwrap_or(0));
            let (count, most) = citing.entry(cited).or_default();
            *count += 1;
            *most = shown(element).max(*most);
        }
    }
    for (cited, (count, most)) in citing {
        if document
            .get(cited)
            .is_some_and(|cited| cited.kind() == ElementKind::Resource)
        {
            let others = count.saturating_sub(1).min(SHARED_WITH_MAX);
            total = total.saturating_add(most.saturating_mul(others).saturating_mul(count));
        }
    }
    total
}

/// The text, in bytes, of what is in the context of a Strategy, at each
/// relationship argued by it: the register of claims gives the Strategy's
/// Justifications at every claim (CA-3).
fn justified<'d>(document: &'d Document, texts: &mut Texts<'d>) -> usize {
    let mut context: HashMap<&str, usize> = HashMap::new();
    let mut argued: HashMap<&str, usize> = HashMap::new();
    for element in document.elements() {
        if let Some(reasoning) = element.reasoning() {
            *argued.entry(reasoning.as_str()).or_default() += 1;
        }
        let (ElementKind::AssertedContext, Some(target)) = (element.kind(), element.target())
        else {
            continue;
        };
        let said = distinct(element.sources())
            .into_iter()
            .filter_map(|id| document.get(id))
            .map(|source| texts.own(source).saturating_add(A_REFERENCE))
            .fold(0, usize::saturating_add);
        let at = context.entry(target.as_str()).or_default();
        *at = at.saturating_add(said);
    }
    argued
        .into_iter()
        .filter(|(_, times)| *times > 1)
        .map(|(id, times)| {
            let said = context.get(id).copied().unwrap_or(0);
            said.saturating_mul(times)
        })
        .fold(0, usize::saturating_add)
}

/// The most bytes the ids a read keeps may come to ([`ids`]); the read takes
/// about three times as much on its way.
pub const IDS_MAX: usize = 256 * 1024 * 1024;

/// The most bytes the ids libSACM keeps of the file `bytes` can come to, told
/// from its text before it is read: each element keeps the id of the one it is
/// in, so at most the longest id for each element. A file of three megabytes
/// can come to many gigabytes, which [`repeated`] would refuse too late.
pub fn ids(bytes: &[u8]) -> usize {
    ids_in(bytes, false)
}

/// [`ids`] for a file read tolerantly, as a GSN Metamodel file is: libSACM
/// then takes a word such as `/` in a reference for a path, and puts the id of
/// the element it leads to in its place, so each path in an attribute may keep
/// one too.
pub fn ids_by_path(bytes: &[u8]) -> usize {
    ids_in(bytes, true)
}

fn ids_in(bytes: &[u8], by_path: bool) -> usize {
    let utf16 = |read: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| read(*pair))
            .collect();
        String::from_utf16_lossy(&units).into_bytes()
    };
    match bytes {
        [0xFF, 0xFE, ..] => ids_of(&utf16(u16::from_le_bytes), by_path),
        [0xFE, 0xFF, ..] => ids_of(&utf16(u16::from_be_bytes), by_path),
        _ => ids_of(bytes, by_path),
    }
}

/// How many paths `value` has, at most: words that start as one does. A
/// character reference may stand for that start, or for the space before it.
fn paths(value: &[u8]) -> usize {
    let apart = value
        .split(u8::is_ascii_whitespace)
        .filter(|word| matches!(word.first(), Some(b'/' | b'#')))
        .count();
    apart + value.iter().filter(|byte| **byte == b'&').count()
}

fn ids_of(text: &[u8], by_path: bool) -> usize {
    // Where `end` ends in `text` after `from`, or the end of it all.
    let after = |from: usize, end: &[u8]| {
        text.get(from..)
            .and_then(|rest| rest.windows(end.len()).position(|each| each == end))
            .map_or(text.len(), |at| from + at + end.len())
    };
    let (mut at, mut keeping, mut longest) = (0_usize, 0_usize, 0_usize);
    loop {
        at = after(at, b"<");
        let Some(rest) = text.get(at..).filter(|rest| !rest.is_empty()) else {
            return longest.saturating_mul(keeping);
        };
        if rest.starts_with(b"!--") {
            at = after(at + 3, b"-->");
            continue;
        } else if rest.starts_with(b"![CDATA[") {
            at = after(at, b"]]>");
            continue;
        } else if rest.starts_with(b"?") {
            at = after(at, b"?>");
            continue;
        } else if rest.starts_with(b"/") {
            continue;
        }
        keeping += 1;
        // The attributes of the start tag: a name, and a value in quotes.
        let mut name = at;
        while let Some(&byte) = text.get(at) {
            at += 1;
            match byte {
                b'>' => break,
                b'"' | b'\'' => {
                    let before = text[name..at - 1].trim_ascii_end();
                    let before = before.strip_suffix(b"=").unwrap_or(before);
                    let end = after(at, &[byte]);
                    // A file may end within a value.
                    let value = &text[at..(end - 1).max(at)];
                    if by_path {
                        keeping += paths(value);
                    }
                    if before.trim_ascii_end().ends_with(b"id") {
                        longest = longest.max(value.len());
                    }
                    (at, name) = (end, end);
                }
                _ => {}
            }
        }
    }
}

/// The bytes of the ids of each claim point, at every line of the argument
/// below the claim it names (A11): counted no further than past
/// [`REPEATED_MAX`], as each step of the walk adds to it.
fn confidence(document: &Document) -> usize {
    let points = || {
        document.elements().flat_map(|element| {
            distinct(element.meta_claims())
                .into_iter()
                .map(move |claim| (element, claim))
        })
    };
    if points().next().is_none() {
        return 0;
    }
    // The lines down from each element, as the view runs them.
    let mut down: HashMap<&str, Vec<&str>> = HashMap::new();
    for element in document.elements() {
        if element.is_counter() || element.sources().is_empty() {
            continue;
        }
        let Some(target) = element.target().map(ElementId::as_str) else {
            continue;
        };
        if crate::metamodel::in_gsn_direction(document, element) {
            for source in distinct(element.sources()) {
                down.entry(source).or_default().push(target);
            }
            continue;
        }
        let from = match element.reasoning().map(ElementId::as_str) {
            Some(reasoning) => {
                down.entry(target).or_default().push(reasoning);
                reasoning
            }
            None => target,
        };
        down.entry(from)
            .or_default()
            .extend(distinct(element.sources()));
    }
    let mut total = 0_usize;
    for (relationship, claim) in points() {
        let ids = relationship.id().as_str().len() + claim.len();
        let mut seen: HashSet<&str> = HashSet::from([claim]);
        let mut todo = vec![claim];
        while let Some(at) = todo.pop() {
            let lines = down.get(at).map_or(&[][..], Vec::as_slice);
            let entry = ids.saturating_mul(1 + lines.len()) + A_REFERENCE;
            total = total.saturating_add(entry);
            if total > REPEATED_MAX {
                return total;
            }
            todo.extend(lines.iter().filter(|to| seen.insert(to)));
        }
    }
    total
}

/// The text, in bytes, that the view of `document` would hold again of the
/// files `linked` it cites into: the text of each element cited, at each
/// element that cites it.
pub fn repeated_of_linked(document: &Document, linked: &Linked<'_>) -> usize {
    let mut files: HashMap<&str, Texts<'_>> = HashMap::new();
    let mut total = 0_usize;
    for element in document.elements() {
        if element.hrefs(ReferenceEnd::CitedElement).is_empty() || !element.is_citation() {
            continue;
        }
        let Ok(through) = cited_through(document, linked, element) else {
            continue;
        };
        let Some((part, file)) = through.file else {
            continue;
        };
        let texts = files
            .entry(part)
            .or_insert_with(|| Texts::of(file.document));
        total = total
            .saturating_add(texts.own(through.cited))
            .saturating_add(texts.package(through.cited))
            .saturating_add(through.interface.map_or(0, |each| texts.naming(each)))
            .saturating_add(A_REFERENCE);
    }
    total
}

/// Whether `document`, on its own, is over [`LINES_MAX`] or [`REPEATED_MAX`].
pub fn too_many(document: &Document) -> bool {
    lines(document) > LINES_MAX || repeated(document) > REPEATED_MAX
}

/// Whether `rows` instances of `pattern`, whose longest value given is of
/// `longest` bytes, are too many to make, to count what they come to after.
pub(crate) fn too_many_instances(pattern: &Document, rows: usize, longest: usize) -> bool {
    let (mut text, mut tokens) = (0_usize, 0_usize);
    for element in pattern.elements() {
        text = text.saturating_add(said(element));
        let texts = element.content().into_iter().chain(element.key());
        tokens += texts
            .flat_map(|text| text.values())
            .chain(element.name())
            .filter_map(LangString::content)
            .map(|text| af_terms::tokens::tokens(text).len())
            .sum::<usize>();
    }
    lines(pattern).saturating_mul(rows) > BEFORE_BUILDING * LINES_MAX
        || text.saturating_mul(rows) > BEFORE_BUILDING * REPEATED_MAX
        // A value stands at each token in each instance, and once more where
        // the pattern asks it once.
        || tokens.saturating_mul(longest).saturating_mul(rows + 1) > REPEATED_MAX
}
