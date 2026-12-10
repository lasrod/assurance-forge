//! GSN Metamodel files, opened read-only (GSN Metamodel files plan, GF-1;
//! GM2 to GM4): a file whose elements are typed with the GSN Metamodel's
//! classes (`xsi:type="gsn_:Goal"`), whose supertypes are SACM classes.
//!
//! - **The read** (GM2) is libSACM's tolerant read, which reads EMF's XMI
//!   dialect, with each class of the GSN Metamodel declared a subclass of
//!   the SACM 2.3 class the mapping record's table gives it, in each of the
//!   three GSN namespaces (`docs/standards/sacm-gsn-mapping.md`, "Mapping
//!   table" and "Namespaces"). Context, Choice and AwayContext have no SACM
//!   class and are not declared: libSACM keeps each as preserved content,
//!   with its SACM-XMI-003.
//! - **The ends of SupportedBy and InContextOf are swapped** as read, as the
//!   mapping table says: GSN's run from the conclusion to the premise (v2.2
//!   §2.1.1), SACM's from the premise to the conclusion (SACM 2.3 §11.14).
//!   The swap is made on the document in memory, which is never written,
//!   with each end's cross-document references (`href`). A relationship
//!   with an end that names no element, such as a Context libSACM keeps as
//!   preserved content, is left as read, and the view draws it in GSN's
//!   direction (`af_gsn::metamodel`); one whose ends all name elements and
//!   that libSACM will not swap keeps the file from being read as GSN.
//! - **Read-only** (GM4): nothing changes the document, and nothing writes
//!   it. `Core` refuses every edit with [`EDIT_READ_ONLY`] and Save with
//!   [`SAVE_READ_ONLY`].

use sacm::edit::{self, Operation, SetReferences};
use sacm::model::{Document, ElementKind, Href, ReferenceEnd};
use sacm::xmi::{self, Mode, ReadOptions};

/// AF-OPEN-005: the file is a GSN Metamodel file, opened read-only (GM1 b,
/// GM4): drawn, checked and reviewed, never saved over.
pub const READ_ONLY: &str = "AF-OPEN-005";
/// AF-EDIT-126: the file is open read-only (GM4): no edit is made on it.
pub const EDIT_READ_ONLY: &str = "AF-EDIT-126";
/// AF-SAVE-013: the file is open read-only (GM1 b): it is never saved over.
pub const SAVE_READ_ONLY: &str = "AF-SAVE-013";

/// The three GSN namespaces (mapping record, "Namespaces").
pub const NAMESPACES: [&str; 3] = af_gsn::metamodel::NAMESPACES;

/// Each class of the GSN Metamodel that has a SACM 2.3 class, and that
/// class: the mapping record's table, its `[M]` rows. Context, Choice and
/// AwayContext have none (`[N]`, `[G]`) and are not declared (GM2).
const CLASSES: [(&str, ElementKind); 15] = [
    ("Goal", ElementKind::Claim),
    ("Strategy", ElementKind::ArgumentReasoning),
    ("Solution", ElementKind::ArtifactReference),
    ("Assumption", ElementKind::Claim),
    ("Justification", ElementKind::Claim),
    ("Module", ElementKind::ArgumentPackage),
    ("ContractModule", ElementKind::ArgumentPackageBinding),
    ("ModuleReference", ElementKind::ArtifactReference),
    ("ContractModuleReference", ElementKind::ArtifactReference),
    ("AwayGoal", ElementKind::Claim),
    ("AwayAssumption", ElementKind::Claim),
    ("AwayJustification", ElementKind::Claim),
    ("AwaySolution", ElementKind::ArtifactReference),
    ("SupportedBy", ElementKind::AssertedInference),
    ("InContextOf", ElementKind::AssertedContext),
];

/// libSACM's tolerant read with every declaration of [`CLASSES`], in each
/// namespace (GM2).
#[must_use]
pub fn options() -> ReadOptions {
    let mut options = ReadOptions::default().with_mode(Mode::Tolerant);
    for namespace in NAMESPACES {
        for (name, kind) in CLASSES {
            options = options.with_subclass(namespace, name, kind);
        }
    }
    options
}

/// Whether `namespace` is one of the GSN namespaces.
#[must_use]
pub fn is_gsn(namespace: &str) -> bool {
    NAMESPACES.contains(&namespace)
}

/// A GSN Metamodel file as read: the document, its ends swapped, and what
/// libSACM reported reading it.
pub struct Read {
    pub document: Document,
    pub diagnostics: Vec<sacm::diagnostic::Diagnostic>,
}

/// `bytes` read as a GSN Metamodel file, or `None` when they are not one:
/// no element of them is typed with a declared GSN class, or the tolerant
/// read refuses them, which the strict read then answers for. `None` too
/// when a SupportedBy or InContextOf whose ends all name elements cannot
/// be turned round: drawn as read, it would say the premise supports the
/// conclusion, so the file is not opened as GSN, and the strict read
/// refuses it.
#[must_use]
pub fn read(bytes: &[u8]) -> Option<Read> {
    if !declares_gsn(bytes) {
        return None;
    }
    let output = xmi::read(bytes, &options()).ok()?;
    let gsn = output.document().elements().any(|element| {
        element
            .subclass()
            .is_some_and(|class| is_gsn(class.namespace()))
    });
    if !gsn {
        return None;
    }
    let diagnostics = output.diagnostics().to_vec();
    let mut document = output.into_document();
    if !swap_ends(&mut document) {
        return None;
    }
    Some(Read {
        document,
        diagnostics,
    })
}

/// Swaps the ends of each SupportedBy and InContextOf, each as one change,
/// the cross-document references (`href`) of each end with its ids. One
/// with an id that names no element of the document, such as a Context
/// kept as preserved content, is left as read, in GSN's direction, which
/// the view draws it in ([`af_gsn::metamodel::in_gsn_direction`]); `false`
/// when libSACM refuses to turn round one whose ids all name elements.
fn swap_ends(document: &mut Document) -> bool {
    type Ends = (Vec<String>, Vec<Href>);
    let swapped: Vec<(String, Ends, Ends)> = document
        .elements()
        .filter(|element| {
            af_gsn::metamodel::is_gsn_line(*element)
                && !af_gsn::metamodel::in_gsn_direction(document, *element)
        })
        .map(|element| {
            let ids = |ids: &[sacm::model::ElementId]| {
                ids.iter().map(|id| id.as_str().to_owned()).collect()
            };
            (
                element.id().as_str().to_owned(),
                (
                    ids(element.sources()),
                    element.hrefs(ReferenceEnd::Source).to_vec(),
                ),
                (
                    ids(element.targets()),
                    element.hrefs(ReferenceEnd::Target).to_vec(),
                ),
            )
        })
        .collect();
    for (id, (sources, source_hrefs), (targets, target_hrefs)) in swapped {
        let turned = edit::apply_all(
            document,
            [
                Operation::from(
                    SetReferences::new(id.as_str(), ReferenceEnd::Source, targets)
                        .with_hrefs(target_hrefs),
                ),
                Operation::from(
                    SetReferences::new(id.as_str(), ReferenceEnd::Target, sources)
                        .with_hrefs(source_hrefs),
                ),
            ],
        );
        if turned.is_err() {
            return false;
        }
    }
    true
}

/// Whether `bytes` declare a GSN namespace, the only files that can be GSN
/// Metamodel files: its value quoted, as an `xmlns` declaration has it, not
/// a recorded type's `{namespace}Goal` (R1), so a SACM file with those tags
/// is read once, strictly, as before.
fn declares_gsn(bytes: &[u8]) -> bool {
    NAMESPACES.iter().any(|namespace| {
        b"\"'".iter().any(|quote| {
            let quoted = [&[*quote][..], namespace.as_bytes(), &[*quote][..]].concat();
            contains(bytes, &quoted)
        })
    })
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

#[cfg(test)]
mod tests {
    use super::declares_gsn;

    fn testdata(name: &str) -> Vec<u8> {
        let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
    }

    #[test]
    fn only_a_declared_gsn_namespace_makes_a_candidate() {
        assert!(declares_gsn(&testdata("gsn-metamodel.xmi")));
        assert!(declares_gsn(br#"<a xmlns:gsn='http://acwg.org/3.0/gsn'/>"#));
        // A recorded GSN type (R1) names the namespace in braces only.
        let cse = testdata("cse.sacm.xmi");
        assert!(String::from_utf8_lossy(&cse).contains("{http://acwg.org/3.0/gsn}"));
        assert!(!declares_gsn(&cse));
    }
}
