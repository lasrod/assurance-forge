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
//!   The swap is made on the document in memory, which is never written: a
//!   relationship libSACM will not swap, such as one with an end that names
//!   a Context it keeps as preserved content, is left as read.
//! - **Read-only** (GM4): nothing changes the document, and nothing writes
//!   it. `Core` refuses every edit with [`EDIT_READ_ONLY`] and Save with
//!   [`SAVE_READ_ONLY`].

use sacm::edit::{self, Operation, SetReferences};
use sacm::model::{Document, ElementKind, ReferenceEnd};
use sacm::xmi::{self, Mode, ReadOptions};

/// AF-OPEN-005: the file is a GSN Metamodel file, opened read-only (GM1 b,
/// GM4): drawn, checked and reviewed, never saved over.
pub const READ_ONLY: &str = "AF-OPEN-005";
/// AF-EDIT-126: the file is open read-only (GM4): no edit is made on it.
pub const EDIT_READ_ONLY: &str = "AF-EDIT-126";
/// AF-SAVE-013: the file is open read-only (GM1 b): it is never saved over.
pub const SAVE_READ_ONLY: &str = "AF-SAVE-013";

/// The three GSN namespaces (mapping record, "Namespaces").
pub const NAMESPACES: [&str; 3] = [
    "http://scsc.acwg.gsn/2.0",
    "http://acwg.org/3.0/gsn",
    "http://org.eclipse.acme/1.0/gsn",
];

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

/// The relationships whose ends GSN gives the other way round.
const SWAPPED: [&str; 2] = ["SupportedBy", "InContextOf"];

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
/// read refuses them, which the strict read then answers for.
#[must_use]
pub fn read(bytes: &[u8]) -> Option<Read> {
    // Only a file that names a GSN namespace can be one; any other is read
    // once, strictly, as before.
    if !NAMESPACES
        .iter()
        .any(|namespace| contains(bytes, namespace.as_bytes()))
    {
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
    swap_ends(&mut document);
    Some(Read {
        document,
        diagnostics,
    })
}

/// Swaps the ends of each SupportedBy and InContextOf, each as one change:
/// one libSACM refuses is left as read.
fn swap_ends(document: &mut Document) {
    let swapped: Vec<(String, Vec<String>, Vec<String>)> = document
        .elements()
        .filter(|element| {
            element
                .subclass()
                .is_some_and(|class| is_gsn(class.namespace()) && SWAPPED.contains(&class.name()))
        })
        .map(|element| {
            let ids = |ids: &[sacm::model::ElementId]| {
                ids.iter().map(|id| id.as_str().to_owned()).collect()
            };
            (
                element.id().as_str().to_owned(),
                ids(element.sources()),
                ids(element.targets()),
            )
        })
        .collect();
    for (id, sources, targets) in swapped {
        let _ = edit::apply_all(
            document,
            [
                Operation::from(SetReferences::new(
                    id.as_str(),
                    ReferenceEnd::Source,
                    targets,
                )),
                Operation::from(SetReferences::new(
                    id.as_str(),
                    ReferenceEnd::Target,
                    sources,
                )),
            ],
        );
    }
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}
