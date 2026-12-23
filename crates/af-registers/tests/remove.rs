//! Removing a `Resource` nothing cites (W52 of
//! `docs/standards/sacm-gsn-mapping.md`; issue #674): it goes with what it
//! holds, the package stays, and one that anything still refers to is
//! refused. Each change is checked to write strictly, read back as made and
//! leave the file valid.

use af_gsn::view::view;
use af_registers::edit::{LocationError, Refusal, remove_resource, resource_removal};
use af_registers::problems::{Rule, evidence as evidence_problems};
use sacm::edit::{self, AddReference, CreateDescription, CreateProperty};
use sacm::model::{Document, LangString, ReferenceEnd};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

const CASE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="Safe"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1" referencedArtifactElement="R_cited"><name content="Tests"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1" source="Sn1" target="G1"><name content="AE1"/></argumentElement>
  </argumentPackage>
  <artifactPackage xmi:id="a"><name content="A"/>
    <artifactElement xmi:type="sacm:Resource" xmi:id="R_cited"><name content="Run"/><location xmi:id="l_cited"><value lang="en" content="runs/en.log"/></location></artifactElement>
    <artifactElement xmi:type="sacm:Resource" xmi:id="R_lone"><name content="Old report"/><location xmi:id="l_lone"><value xmi:id="v_lone" lang="en" content="reports/old.pdf"/></location></artifactElement>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A1"><name content="Report"/></artifactElement>
  </artifactPackage>
</sacm:AssuranceCasePackage>"#;

fn read(bytes: &[u8]) -> Document {
    match xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => {
            assert!(
                output.diagnostics().is_empty(),
                "{:?}",
                output.diagnostics()
            );
            output.into_document()
        }
        Err(error) => panic!("a strict read refused it: {error:?}"),
    }
}

/// The document written strictly and read back, checked valid and the same.
fn strict(document: &Document) -> Document {
    let written = xmi::write(document, &WriteOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("a strict write refused it: {error:?}"));
    let back = read(written.as_bytes());
    assert_eq!(sacm::validation::validate(&back), []);
    assert!(back == *document, "it did not read back as made");
    back
}

/// The case, with a description and a property written for `R_lone`.
fn case() -> Document {
    let mut document = read(CASE.as_bytes());
    let en = |text: &str| LangString::new(text).with_lang("en");
    let applied = edit::apply(
        &mut document,
        CreateDescription::new("R_lone", en("The report before the rig changed")).with_id("d_lone"),
    )
    .and_then(|_| {
        edit::apply(
            &mut document,
            CreateProperty::new("R_lone", en("Signed")).with_id("q_lone"),
        )
    });
    assert!(applied.is_ok(), "setup: {applied:?}");
    strict(&document)
}

fn uncited(document: &Document) -> Vec<String> {
    let drawn = view(document, "en");
    evidence_problems(document, &drawn)
        .into_iter()
        .filter(|finding| finding.rule == Rule::ResourceUncited)
        .map(|finding| finding.element)
        .collect()
}

fn refused(result: Result<sacm::edit::BatchMutation, LocationError>) -> Refusal {
    match result {
        Err(LocationError::Refused(refusal)) => refusal,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

#[test]
fn w52_a_resource_nothing_cites_is_removed_with_what_it_holds() {
    let mut document = case();
    assert_eq!(uncited(&document), ["R_lone"]);
    assert_eq!(resource_removal(&document, "R_lone"), None);
    let mutation = remove_resource(&mut document, "R_lone")
        .unwrap_or_else(|error| panic!("refused: {error:?}"));
    // The Resource, its description and its property; nothing else.
    let deleted: Vec<&str> = mutation
        .deleted_ids()
        .iter()
        .map(|id| id.as_str())
        .collect();
    assert_eq!(deleted, ["R_lone", "d_lone", "q_lone"]);
    assert!(mutation.created_ids().is_empty());
    for gone in ["R_lone", "d_lone", "q_lone"] {
        assert!(!document.contains(gone), "{gone} is still there");
    }
    // The package stays, with the rest of what it holds.
    for kept in ["a", "R_cited", "A1", "Sn1"] {
        assert!(document.contains(kept), "{kept} went too");
    }
    assert!(uncited(&document).is_empty());
    strict(&document);
}

#[test]
fn w52_the_last_resource_of_a_package_is_removed_and_the_package_stays() {
    // A package holding only a Resource nothing cites: it stays, empty.
    let text = CASE
        .replace(
            r#"<artifactElement xmi:type="sacm:Artifact" xmi:id="A1"><name content="Report"/></artifactElement>"#,
            "",
        )
        .replace(r#" referencedArtifactElement="R_cited""#, "")
        .replace(
            r#"<artifactElement xmi:type="sacm:Resource" xmi:id="R_lone"><name content="Old report"/><location xmi:id="l_lone"><value xmi:id="v_lone" lang="en" content="reports/old.pdf"/></location></artifactElement>"#,
            "",
        );
    let mut only = read(text.as_bytes());
    assert!(remove_resource(&mut only, "R_cited").is_ok());
    assert!(only.contains("a"), "the package went");
    assert_eq!(
        only.get("a").map(|package| package.children().count()),
        Some(0)
    );
    strict(&only);
}

#[test]
fn af_evid_007_a_resource_something_cites_is_not_removed() {
    let mut document = case();
    let before = document.clone();
    assert_eq!(
        resource_removal(&document, "R_cited"),
        Some(Refusal::ResourceCited)
    );
    assert_eq!(
        refused(remove_resource(&mut document, "R_cited")),
        Refusal::ResourceCited
    );
    assert_eq!(Refusal::ResourceCited.code(), "AF-EVID-007");
    assert!(document == before, "the document changed");
}

#[test]
fn af_evid_007_a_resource_whose_property_something_cites_is_not_removed() {
    // Nothing cites the Resource itself, so AF-REG-003 lists it; but a
    // reference cites its property, which would go with it.
    let mut document = case();
    let cited = edit::apply(
        &mut document,
        AddReference::new("Sn1", ReferenceEnd::ReferencedArtifactElement, "q_lone"),
    );
    assert!(cited.is_ok(), "setup: {cited:?}");
    let before = document.clone();
    assert_eq!(uncited(&document), ["R_lone"]);
    assert_eq!(
        resource_removal(&document, "R_lone"),
        Some(Refusal::ResourceCited)
    );
    assert_eq!(
        refused(remove_resource(&mut document, "R_lone")),
        Refusal::ResourceCited
    );
    assert!(document == before, "the document changed");
}

#[test]
fn af_evid_006_only_a_resource_is_removed_as_one() {
    let mut document = case();
    let before = document.clone();
    for id in ["A1", "Sn1", "a", "nothing"] {
        assert_eq!(resource_removal(&document, id), Some(Refusal::NotResource));
        assert_eq!(
            refused(remove_resource(&mut document, id)),
            Refusal::NotResource,
            "{id}"
        );
    }
    assert_eq!(Refusal::NotResource.code(), "AF-EVID-006");
    assert!(document == before, "the document changed");
}

#[test]
fn af_evid_007_a_resource_whose_location_value_something_names_is_not_offered() {
    // Nothing refers to the Resource, so AF-REG-003 lists it; but a
    // reference names its location's value by id, which would go with it.
    // The check says so before the removal is asked for (libSACM's
    // `PartReference`).
    let text = CASE.replace(
        r#"<argumentElement xmi:type="sacm:AssertedEvidence""#,
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Other" referencedArtifactElement="v_lone"><name content="Other"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence""#,
    );
    let mut document = match xmi::read(text.as_bytes(), &ReadOptions::default()) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    let before = document.clone();
    assert_eq!(uncited(&document), ["R_lone"]);
    assert_eq!(
        resource_removal(&document, "R_lone"),
        Some(Refusal::ResourceCited)
    );
    assert_eq!(
        refused(remove_resource(&mut document, "R_lone")),
        Refusal::ResourceCited
    );
    assert!(document == before, "the document changed");
}

#[test]
fn af_evid_007_xmi_metadata_naming_what_it_holds_refuses_the_removal() {
    // XMI metadata names the location of a Resource nothing refers to. The
    // check the problems list asks refuses it, as the removal itself does,
    // with the same code (#802).
    let text = CASE.replace(
        r#"<artifactElement xmi:type="sacm:Artifact" xmi:id="A1"><name content="Report"/>"#,
        r#"<artifactElement xmi:type="sacm:Artifact" xmi:id="A1"><name content="Report"/><xmi:Extension extender="x" xmi:idref="l_lone"/>"#,
    );
    let mut document = match xmi::read(text.as_bytes(), &ReadOptions::default()) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    let before = document.clone();
    assert_eq!(uncited(&document), ["R_lone"]);
    assert_eq!(
        resource_removal(&document, "R_lone"),
        Some(Refusal::ResourceCited)
    );
    assert_eq!(
        refused(remove_resource(&mut document, "R_lone")),
        Refusal::ResourceCited
    );
    assert!(document == before, "the document changed");
}

/// `document` written, and read back with `metadata` at the top of the
/// file, under `xmi:XMI`.
fn with_metadata(document: &Document, metadata: &str) -> Document {
    let written = xmi::write(document, &WriteOptions::default())
        .unwrap_or_else(|error| panic!("setup: not written: {error:?}"));
    let body = written
        .find("?>")
        .map_or(written.as_str(), |at| &written[at + 2..])
        .trim_start();
    let text = format!(
        r#"<xmi:XMI xmlns:xmi="http://www.omg.org/spec/XMI/20131001">{metadata}{body}</xmi:XMI>"#
    );
    let back = read(text.as_bytes());
    assert_eq!(back.element_count(), document.element_count(), "setup");
    back
}

#[test]
fn af_evid_007_the_check_refuses_what_xmi_metadata_names_as_the_removal_does() {
    // Each kind of XMI metadata that names an id, naming the Resource or
    // something it holds: its location, a value of it, a description, a
    // property. The problems list's check refuses the removal, as the
    // removal does, and the document is unchanged (#802).
    let base = case();
    for (element, attribute) in [
        ("xmi:Add", "addition"),
        ("xmi:Difference", "container"),
        ("xmi:Replace", "replacement"),
    ] {
        for named in ["R_lone", "l_lone", "v_lone", "d_lone", "q_lone"] {
            assert!(base.is_id_in_use(named), "setup: {named}");
            let mut document =
                with_metadata(&base, &format!(r#"<{element} {attribute}="{named}"/>"#));
            let before = document.clone();
            assert_eq!(uncited(&document), ["R_lone"], "{element} {named}");
            assert_eq!(
                resource_removal(&document, "R_lone"),
                Some(Refusal::ResourceCited),
                "{element} {named}: the check"
            );
            assert_eq!(
                refused(remove_resource(&mut document, "R_lone")),
                Refusal::ResourceCited,
                "{element} {named}: the removal"
            );
            assert!(document == before, "{element} {named}: changed");
        }
    }
    // Metadata naming what stays refuses nothing: the check offers the
    // removal, and it is made.
    let mut document = with_metadata(&base, r#"<xmi:Add addition="A1"/>"#);
    assert_eq!(resource_removal(&document, "R_lone"), None);
    remove_resource(&mut document, "R_lone").unwrap_or_else(|error| panic!("{error:?}"));
    assert!(!document.contains("R_lone") && document.contains("A1"));
}

#[test]
fn w52_the_check_agrees_with_the_delete_for_every_resource_in_testdata() {
    // The check is cheap enough to ask of every Resource whenever the
    // problems are rebuilt; it must still say what the delete does, for
    // each Resource of every case here.
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/sacm");
    let mut checked = 0;
    let mut cited = 0;
    let entries = std::fs::read_dir(&folder).unwrap_or_else(|error| panic!("{error}"));
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.to_string_lossy().ends_with(".sacm.xmi") {
            continue;
        }
        let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{error}"));
        let Ok(output) = xmi::read(&bytes, &ReadOptions::default()) else {
            continue;
        };
        let document = output.into_document();
        let resources: Vec<String> = document
            .elements()
            .filter(|element| element.kind() == sacm::model::ElementKind::Resource)
            .map(|element| element.id().as_str().to_owned())
            .collect();
        for resource in resources {
            let said = resource_removal(&document, &resource);
            let mut removed = document.clone();
            let done = match remove_resource(&mut removed, &resource) {
                Ok(_) => None,
                Err(LocationError::Refused(refusal)) => Some(refusal),
                Err(other) => panic!("{}: {resource}: {other:?}", path.display()),
            };
            assert_eq!(said, done, "{}: {resource}", path.display());
            checked += 1;
            cited += usize::from(said.is_some());
        }
    }
    // Both outcomes are met, so the agreement says something.
    assert!(
        checked > 10 && cited > 0 && cited < checked,
        "{checked} {cited}"
    );
}

/// `CASE` with Sn9 holding `href`, read tolerantly: libSACM holds an href
/// and never resolves it, so `Document::referrers` does not show what it
/// names (#1407, #1409).
fn with_href(href: &str) -> Document {
    let text = CASE.replace(
        r#"<argumentElement xmi:type="sacm:AssertedEvidence""#,
        &format!(
            r##"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn9"><name content="Old"/><referencedArtifactElement href="{href}"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence""##
        ),
    );
    let output = xmi::read(text.as_bytes(), &ReadOptions::default())
        .unwrap_or_else(|error| panic!("a tolerant read refused it: {error:?}"));
    output.into_document()
}

#[test]
fn af_evid_016_a_resource_an_xpointer_here_may_cite_is_neither_reported_nor_removed() {
    let mut document = with_href("#xpointer(id('R_lone'))");
    assert!(document.referrers("R_lone").is_empty(), "setup");
    let before = document.clone();
    assert_eq!(uncited(&document), Vec::<String>::new());
    assert_eq!(
        resource_removal(&document, "R_lone"),
        Some(Refusal::ResourceShared)
    );
    assert_eq!(
        refused(remove_resource(&mut document, "R_lone")),
        Refusal::ResourceShared
    );
    assert_eq!(Refusal::ResourceShared.code(), "AF-EVID-016");
    assert!(document == before, "Sn9 was left citing nothing");
    // One something here refers to says so first.
    assert_eq!(
        resource_removal(&document, "R_cited"),
        Some(Refusal::ResourceCited)
    );
}

/// #1409: a file that names another's element is one of several of a case,
/// and one of those may cite this file's Resource, which nothing here reads.
#[test]
fn issue_1409_a_resource_of_a_file_linked_with_another_is_neither_reported_nor_removed() {
    let mut document = with_href("standards.sacm.xmi#iso26262");
    let before = document.clone();
    assert_eq!(uncited(&document), Vec::<String>::new());
    assert_eq!(
        resource_removal(&document, "R_lone"),
        Some(Refusal::ResourceShared)
    );
    assert_eq!(
        refused(remove_resource(&mut document, "R_lone")),
        Refusal::ResourceShared
    );
    assert!(document == before);
}

/// #1409: a Resource an interface holds is what the module publishes, for
/// others to cite, though the file names nothing by an href.
#[test]
fn issue_1409_a_resource_a_package_interface_holds_is_neither_reported_nor_removed() {
    let text = CASE.replace(
        "<artifactPackage ",
        r#"<artifactPackage xmi:type="sacm:ArtifactPackageInterface" "#,
    );
    assert_ne!(text, CASE, "setup");
    let document = xmi::read(text.as_bytes(), &ReadOptions::default())
        .unwrap_or_else(|error| panic!("setup: {error:?}"))
        .into_document();
    assert!(!af_registers::edit::names_by_href(&document), "setup");
    assert_eq!(uncited(&document), Vec::<String>::new());
    assert_eq!(
        resource_removal(&document, "R_lone"),
        Some(Refusal::ResourceShared)
    );
}

#[test]
fn af_edit_103_a_resource_a_patterns_copy_holds_is_not_removed() {
    // A pattern's copy is changed by no edit of the case (TP14): the check
    // says so, AF-EDIT-103, as the edit does. Its problem is the pattern's,
    // still listed, which af-api offers no repair (use_pattern.rs).
    let text = CASE.replace(
        "</sacm:AssuranceCasePackage>",
        r#"  <assuranceCasePackage xmi:id="pat" isAbstract="true"><name content="Pattern"/><artifactPackage xmi:id="pa"><name content="PA"/><artifactElement xmi:type="sacm:Resource" xmi:id="R_pat"><name content="Template log"/></artifactElement></artifactPackage></assuranceCasePackage>
</sacm:AssuranceCasePackage>"#,
    );
    let mut document = read(text.as_bytes());
    assert!(
        af_registers::edit::in_pattern_copy(&document, "R_pat"),
        "setup"
    );
    assert_eq!(uncited(&document), ["R_lone", "R_pat"]);
    let before = document.clone();
    assert_eq!(
        resource_removal(&document, "R_pat"),
        Some(Refusal::InPatternPackage)
    );
    assert_eq!(
        refused(remove_resource(&mut document, "R_pat")),
        Refusal::InPatternPackage
    );
    assert!(document == before, "the document changed");
    assert_eq!(resource_removal(&document, "R_lone"), None);
}
