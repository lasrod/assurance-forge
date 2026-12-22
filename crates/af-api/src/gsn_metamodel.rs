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
//!   that libSACM will not swap refuses the file with [`LINE_NOT_TURNED`],
//!   naming the line and libSACM's code of why (#1027).
//! - **Read-only** (GM4): nothing changes the document, and nothing writes
//!   it. `Core` refuses every edit with [`EDIT_READ_ONLY`] and Save with
//!   [`SAVE_READ_ONLY`].

use sacm::edit::{self, Operation, SetReferences};
use sacm::model::{Document, ElementKind, Href, ReferenceEnd};
use sacm::xmi::{self, Mode, ReadOptions};

use crate::contract;

/// AF-OPEN-005: the file is a GSN Metamodel file, opened read-only (GM1 b,
/// GM4): drawn, checked and reviewed, never saved over.
pub const READ_ONLY: &str = "AF-OPEN-005";
/// AF-EDIT-126: the file is open read-only (GM4): no edit is made on it.
pub const EDIT_READ_ONLY: &str = "AF-EDIT-126";
/// AF-SAVE-013: the file is open read-only (GM1 b): it is never saved over.
pub const SAVE_READ_ONLY: &str = "AF-SAVE-013";
/// AF-OPEN-006: the file is a GSN Metamodel file, and one of its
/// SupportedBy or InContextOf, whose ends all name elements, cannot be
/// turned round to SACM's direction: drawn as read, it would say the
/// premise supports the conclusion, so the file is not opened (#1027).
pub const LINE_NOT_TURNED: &str = "AF-OPEN-006";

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

/// A SupportedBy or InContextOf of a GSN Metamodel file, its ends all
/// elements, that libSACM will not turn round ([`LINE_NOT_TURNED`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotTurned {
    /// The line's `xmi:id`.
    pub relationship: String,
    /// libSACM's code of why, such as a multiplicity its end breaks.
    pub code: String,
}

/// `bytes` read as a GSN Metamodel file, or `Ok(None)` when they are not
/// one: no element of them is typed with a declared GSN class, or the
/// tolerant read refuses them, which the strict read then answers for.
/// Refused when a SupportedBy or InContextOf whose ends all name elements
/// cannot be turned round: drawn as read, it would say the premise supports
/// the conclusion, so the file is not opened, and the refusal says which
/// line and why (#1027), where the strict read would refuse the file for
/// its GSN classes alone.
///
/// # Errors
///
/// [`NotTurned`], the first line libSACM will not turn round.
pub fn read(bytes: &[u8]) -> Result<Option<Read>, NotTurned> {
    if !declares_gsn(bytes) {
        return Ok(None);
    }
    let Ok(output) = xmi::read(bytes, &options()) else {
        return Ok(None);
    };
    let gsn = output.document().elements().any(|element| {
        element
            .subclass()
            .is_some_and(|class| is_gsn(class.namespace()))
    });
    if !gsn {
        return Ok(None);
    }
    let diagnostics = output.diagnostics().to_vec();
    let mut document = output.into_document();
    swap_ends(&mut document)?;
    Ok(Some(Read {
        document,
        diagnostics,
    }))
}

/// Swaps the ends of each SupportedBy and InContextOf, each as one change,
/// the cross-document references (`href`) of each end with its ids. One
/// with an id that names no element of the document, such as a Context
/// kept as preserved content, is left as read, in GSN's direction, which
/// the view draws it in ([`af_gsn::metamodel::in_gsn_direction`]); the
/// first one whose ids all name elements that libSACM refuses to turn
/// round, with its code, is the error.
fn swap_ends(document: &mut Document) -> Result<(), NotTurned> {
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
        if let Err(error) = turned {
            return Err(NotTurned {
                relationship: id,
                code: error.code().as_str().to_owned(),
            });
        }
    }
    Ok(())
}

/// The problems of `document`, `read` what libSACM reported reading it and
/// `view` its view: for a file open read-only as a GSN Metamodel file
/// (`read_only`), the notes about its format the view fully accounts for
/// are Information (`af_problems::gsn_metamodel_problems`, #1023); for any
/// other file, every finding keeps its severity.
pub(crate) fn listed(
    read: &[sacm::diagnostic::Diagnostic],
    document: &Document,
    view: &af_gsn::view::View,
    read_only: bool,
) -> Vec<af_problems::Problem> {
    if read_only {
        af_problems::gsn_metamodel_problems(read, document, view)
    } else {
        af_problems::problems(read, document, view)
    }
}

/// AF-IMPORT-007: nothing to import: no file is open, or the one open is
/// no GSN Metamodel file (GF-2).
pub const IMPORT_NOTHING: &str = "AF-IMPORT-007";
/// AF-IMPORT-008: the imported case did not write, or did not read back
/// strictly as the document made (GM5); `detail` is the save's code.
pub const IMPORT_NOT_WRITTEN: &str = "AF-IMPORT-008";

/// AF-IMPORT-009: the file chosen for the imported case is the file it is
/// imported from, which the import never writes over (GM5); the desktop
/// application refuses it.
pub const IMPORT_OVER_SOURCE: &str = "AF-IMPORT-009";
/// AF-IMPORT-010: the file imported cites other files by `href`, and the
/// case would be written in another folder, from which those `href`s would
/// name other files or none; `detail` names the first. The import does not
/// rewrite them: it is written beside the file it is imported from.
pub const IMPORT_LINKED_ELSEWHERE: &str = "AF-IMPORT-010";

/// The name the imported case of the file named `source` is offered (GF-2,
/// decided by the maintainer on 13 December 2026): `<stem>.sacm`, or
/// `<stem>-imported.sacm` when that is `source` itself, which the import
/// never writes over.
#[must_use]
pub fn import_name(source: &str) -> String {
    let stem = match source.rfind('.') {
        Some(dot) if dot > 0 => &source[..dot],
        _ => source,
    };
    let name = format!("{stem}.sacm");
    if name.eq_ignore_ascii_case(source) {
        format!("{stem}-imported.sacm")
    } else {
        name
    }
}

/// What importing `document`, a GSN Metamodel file as read, shows the user
/// first (GF-2, GM5): what refuses it, and each choice and away context,
/// with its texts in `language`, carried the one way each is (PT10, MX7).
/// Contexts are each carried as W5 writes one, and not listed (decided by
/// the maintainer on 13 December 2026).
#[must_use]
pub fn questions(document: &Document, language: &str) -> contract::ImportQuestions {
    use af_gsn::metamodel::Foreign;
    let listed = af_gsn::metamodel::kept(document, language)
        .into_iter()
        .filter_map(|kept| {
            let class = match kept.class {
                Foreign::Context => return None,
                Foreign::Choice => contract::ImportClass::Choice,
                Foreign::AwayContext => contract::ImportClass::AwayContext,
            };
            Some(contract::ImportItem {
                id: kept.id.to_owned(),
                class,
                name: kept.name,
                name_language: kept.name_language,
                statement: kept.statement,
                statement_language: kept.statement_language,
                cites: kept.cites,
            })
        })
        .collect();
    contract::ImportQuestions::Asked {
        refused: af_gsn::metamodel::import::refusals(document)
            .into_iter()
            .map(refusal_out)
            .collect(),
        listed,
    }
}

/// `document`, a GSN Metamodel file as read, imported (GF-2, GM5) and
/// written as SACM 2.3 XMI by the strict save, read back strictly as the
/// document made; `document` is not changed.
#[must_use]
pub fn import(document: &Document, language: &str) -> contract::ImportResult {
    let imported = match af_gsn::metamodel::import::import(document, language) {
        Ok(imported) => imported,
        Err(refusals) => {
            return contract::ImportResult::Refused {
                refusals: refusals.into_iter().map(refusal_out).collect(),
            };
        }
    };
    // SACM alone: a save would write back what the import left of GSN's.
    let written = if imported.has_preserved_content() {
        Err(crate::refusals::SAVE_NOT_WRITTEN)
    } else {
        crate::checked_xmi(&imported)
    };
    match written {
        Ok(xmi) => contract::ImportResult::Written { xmi },
        Err(code) => contract::ImportResult::Refused {
            refusals: vec![contract::ImportRefusal {
                code: IMPORT_NOT_WRITTEN.to_owned(),
                element: String::new(),
                detail: Some(code.to_owned()),
            }],
        },
    }
}

fn refusal_out(refused: af_gsn::metamodel::import::Refused) -> contract::ImportRefusal {
    contract::ImportRefusal {
        code: refused.code.to_owned(),
        element: refused.element,
        detail: refused.detail,
    }
}

/// Whether `bytes` declare a GSN namespace, the only files that can be GSN
/// Metamodel files: its value quoted, as an `xmlns` declaration has it, not
/// a recorded type's `{namespace}Goal` (R1), so a SACM file with those tags
/// is read once, strictly, as before. Every file opened is searched so,
/// whole: by `memmem`, as a window compared at each byte took seconds over
/// a file at the cap in the browser (#1202).
fn declares_gsn(bytes: &[u8]) -> bool {
    NAMESPACES.iter().any(|namespace| {
        b"\"'".iter().any(|quote| {
            let quoted = [&[*quote][..], namespace.as_bytes(), &[*quote][..]].concat();
            memchr::memmem::find(bytes, &quoted).is_some()
        })
    })
}

#[cfg(test)]
mod tests {
    use super::{declares_gsn, listed, read};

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

    /// #1023: the notes about the format are Information only on a file
    /// open read-only as a GSN Metamodel file: the same findings, of any
    /// other file, keep libSACM's severity.
    #[test]
    fn the_format_notes_are_information_only_on_a_read_only_file() {
        let Ok(Some(gsn)) = read(&testdata("gsn-metamodel.xmi")) else {
            panic!("setup: not a GSN Metamodel file");
        };
        let view = af_gsn::view::view(&gsn.document, "en");
        let severities = |read_only: bool| {
            let mut found: Vec<(String, af_problems::Severity)> =
                listed(&gsn.diagnostics, &gsn.document, &view, read_only)
                    .into_iter()
                    .filter_map(|problem| Some((problem.template?, problem.severity)))
                    .filter(|(template, _)| {
                        [
                            "SACM-XMI-010/xsi-type",
                            "SACM-XMI-003/subclass-type-kept",
                            "SACM-XMI-003/attribute-kept",
                            "SACM-REF-003/preserved-target",
                        ]
                        .contains(&template.as_str())
                    })
                    .collect();
            found.sort();
            found
        };
        let editable = severities(false);
        let read_only = severities(true);
        assert_eq!(editable.len(), read_only.len());
        assert!(editable.len() > 10, "{editable:?}");
        assert!(
            editable
                .iter()
                .all(|(_, severity)| *severity == af_problems::Severity::Warning),
            "{editable:?}"
        );
        assert!(
            read_only
                .iter()
                .all(|(_, severity)| *severity == af_problems::Severity::Info),
            "{read_only:?}"
        );
    }
}
