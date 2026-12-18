//! An `Artifact` nothing cites (AF-REG-005; W103 of
//! `docs/standards/sacm-gsn-mapping.md`; issue #1380): removing a Solution
//! never removes what it cites, so the `Artifact` it leaves is a problem,
//! whose repair removes it with what it holds, the package staying, and is
//! refused while anything still refers to it. Each change is checked to
//! write strictly, read back as made and leave the file valid.

use af_gsn::view::view;
use af_registers::edit::{LocationError, Refusal, artifact_removal, remove_artifact};
use af_registers::problems::{Rule, evidence as evidence_problems};
use sacm::edit::{self, AddReference, CreateDescription, CreateProperty};
use sacm::model::{Document, LangString, ReferenceEnd};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

/// `A_cited` is cited by a piece of evidence; `A_lone` by nothing; `A_from`
/// and `A_to` only by an `ArtifactAssetRelationship` between them.
const CASE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="Safe"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1" referencedArtifactElement="A_cited"><name content="Tests"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1" source="Sn1" target="G1"><name content="AE1"/></argumentElement>
  </argumentPackage>
  <artifactPackage xmi:id="a"><name content="A"/>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A_cited" version="2"><name content="Test report"/></artifactElement>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A_lone" version="1"><name content="Old report"/></artifactElement>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A_from"><name content="Plan"/></artifactElement>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A_to"><name content="Review"/></artifactElement>
    <artifactElement xmi:type="sacm:ArtifactAssetRelationship" xmi:id="rel" source="A_from" target="A_to"><name content="Reviewed by"/></artifactElement>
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

/// The case, with a description and a property written for `A_lone`.
fn case() -> Document {
    let mut document = read(CASE.as_bytes());
    let en = |text: &str| LangString::new(text).with_lang("en");
    let applied = edit::apply(
        &mut document,
        CreateDescription::new("A_lone", en("The report before the rig changed")).with_id("d_lone"),
    )
    .and_then(|_| {
        edit::apply(
            &mut document,
            CreateProperty::new("A_lone", en("Signed")).with_id("q_lone"),
        )
    });
    assert!(applied.is_ok(), "setup: {applied:?}");
    strict(&document)
}

fn uncited(document: &Document) -> Vec<String> {
    let drawn = view(document, "en");
    evidence_problems(document, &drawn)
        .into_iter()
        .filter(|finding| finding.rule == Rule::ArtifactUncited)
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
fn af_reg_005_names_an_artifact_nothing_cites_and_no_other() {
    let document = case();
    // Neither the cited one nor the two a relationship names.
    assert_eq!(uncited(&document), ["A_lone"]);
    assert_eq!(Rule::ArtifactUncited.code(), "AF-REG-005");
    assert!(!Rule::ArtifactUncited.is_warning());
}

#[test]
fn af_reg_005_follows_a_removed_citation() {
    // The Solution that cited it gone, as a Solution's removal leaves its
    // evidence (#1380, 5 a): the Artifact it cited is now cited by nothing.
    let mut document = case();
    let gone = edit::apply(&mut document, sacm::edit::DeleteElement::new("AE1"))
        .and_then(|_| edit::apply(&mut document, sacm::edit::DeleteElement::new("Sn1")));
    assert!(gone.is_ok(), "setup: {gone:?}");
    assert_eq!(uncited(&document), ["A_cited", "A_lone"]);
}

#[test]
fn w103_an_artifact_nothing_cites_is_removed_with_what_it_holds() {
    let mut document = case();
    assert_eq!(artifact_removal(&document, "A_lone"), None);
    let mutation = remove_artifact(&mut document, "A_lone")
        .unwrap_or_else(|error| panic!("refused: {error:?}"));
    // The Artifact, its description and its property, in one batch, and
    // nothing else.
    let deleted: Vec<&str> = mutation
        .deleted_ids()
        .iter()
        .map(|id| id.as_str())
        .collect();
    assert_eq!(deleted, ["A_lone", "d_lone", "q_lone"]);
    assert!(mutation.created_ids().is_empty());
    for gone in ["A_lone", "d_lone", "q_lone"] {
        assert!(!document.contains(gone), "{gone} is still there");
    }
    for kept in ["a", "A_cited", "A_from", "A_to", "rel", "Sn1"] {
        assert!(document.contains(kept), "{kept} went too");
    }
    assert!(uncited(&document).is_empty());
    strict(&document);
}

#[test]
fn af_evid_014_an_artifact_something_refers_to_is_not_removed() {
    let mut document = case();
    let before = document.clone();
    for id in ["A_cited", "A_from", "A_to"] {
        assert_eq!(
            artifact_removal(&document, id),
            Some(Refusal::ArtifactCited),
            "{id}"
        );
        assert_eq!(
            refused(remove_artifact(&mut document, id)),
            Refusal::ArtifactCited,
            "{id}"
        );
    }
    assert_eq!(Refusal::ArtifactCited.code(), "AF-EVID-014");
    assert!(document == before, "the document changed");
}

#[test]
fn af_evid_014_an_artifact_whose_property_something_cites_is_not_removed() {
    // Nothing cites the Artifact itself, so AF-REG-005 lists it; but a
    // reference cites its property, which would go with it.
    let mut document = case();
    let cited = edit::apply(
        &mut document,
        AddReference::new("Sn1", ReferenceEnd::ReferencedArtifactElement, "q_lone"),
    );
    assert!(cited.is_ok(), "setup: {cited:?}");
    let before = document.clone();
    assert_eq!(uncited(&document), ["A_lone"]);
    assert_eq!(
        artifact_removal(&document, "A_lone"),
        Some(Refusal::ArtifactCited)
    );
    assert_eq!(
        refused(remove_artifact(&mut document, "A_lone")),
        Refusal::ArtifactCited
    );
    assert!(document == before, "the document changed");
}

#[test]
fn af_evid_014_xmi_metadata_naming_it_refuses_the_removal() {
    let base = case();
    let written = xmi::write(&base, &WriteOptions::default())
        .unwrap_or_else(|error| panic!("setup: not written: {error:?}"));
    let body = written
        .find("?>")
        .map_or(written.as_str(), |at| &written[at + 2..])
        .trim_start();
    for named in ["A_lone", "d_lone", "q_lone"] {
        let text = format!(
            r#"<xmi:XMI xmlns:xmi="http://www.omg.org/spec/XMI/20131001"><xmi:Add addition="{named}"/>{body}</xmi:XMI>"#
        );
        let mut document = read(text.as_bytes());
        let before = document.clone();
        assert_eq!(uncited(&document), ["A_lone"], "{named}");
        assert_eq!(
            artifact_removal(&document, "A_lone"),
            Some(Refusal::ArtifactCited),
            "{named}: the check"
        );
        assert_eq!(
            refused(remove_artifact(&mut document, "A_lone")),
            Refusal::ArtifactCited,
            "{named}: the removal"
        );
        assert!(document == before, "{named}: changed");
    }
}

#[test]
fn af_evid_013_only_an_artifact_is_removed_as_one() {
    let mut document = case();
    let before = document.clone();
    for id in ["rel", "Sn1", "a", "nothing"] {
        assert_eq!(
            artifact_removal(&document, id),
            Some(Refusal::NotArtifact),
            "{id}"
        );
        assert_eq!(
            refused(remove_artifact(&mut document, id)),
            Refusal::NotArtifact,
            "{id}"
        );
    }
    assert_eq!(Refusal::NotArtifact.code(), "AF-EVID-013");
    assert!(document == before, "the document changed");
}

#[test]
fn w103_the_check_agrees_with_the_delete_for_every_artifact_in_testdata() {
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
        let artifacts: Vec<String> = document
            .elements()
            .filter(|element| element.kind() == sacm::model::ElementKind::Artifact)
            .map(|element| element.id().as_str().to_owned())
            .collect();
        for artifact in artifacts {
            let said = artifact_removal(&document, &artifact);
            let mut removed = document.clone();
            let done = match remove_artifact(&mut removed, &artifact) {
                Ok(_) => None,
                Err(LocationError::Refused(refusal)) => Some(refusal),
                Err(other) => panic!("{}: {artifact}: {other:?}", path.display()),
            };
            assert_eq!(said, done, "{}: {artifact}", path.display());
            checked += 1;
            cited += usize::from(said.is_some());
        }
    }
    assert!(
        checked > 10 && cited > 0,
        "{checked} checked, {cited} cited"
    );
}

/// The case with `extra` put at the end of its artifact package.
fn with(extra: &str) -> Document {
    let text = CASE.replace(
        r#"<artifactElement xmi:type="sacm:ArtifactAssetRelationship""#,
        &format!(r#"{extra}<artifactElement xmi:type="sacm:ArtifactAssetRelationship""#),
    );
    read(text.as_bytes())
}

/// `artifact` is neither reported nor removed, with AF-EVID-015, and the
/// document is unchanged; `A_lone`, a plain one, is still reported and
/// removed (W103's positive rule, #1407).
fn only_the_plain_one(mut document: Document, artifact: &str) {
    assert!(document.contains(artifact), "setup: {artifact}");
    assert!(document.referrers(artifact).is_empty(), "setup: {artifact}");
    assert!(!af_registers::edit::hrefs(&document).any, "setup");
    assert!(!af_registers::edit::plain_artifact(&document, artifact));
    assert!(af_registers::edit::plain_artifact(&document, "A_lone"));
    assert_eq!(uncited(&document), ["A_lone"], "{artifact}");
    let before = document.clone();
    assert_eq!(
        artifact_removal(&document, artifact),
        Some(Refusal::ArtifactShared),
        "{artifact}"
    );
    assert_eq!(
        refused(remove_artifact(&mut document, artifact)),
        Refusal::ArtifactShared,
        "{artifact}"
    );
    assert_eq!(Refusal::ArtifactShared.code(), "AF-EVID-015");
    assert!(document == before, "{artifact}: the document changed");
    assert_eq!(artifact_removal(&document, "A_lone"), None);
    remove_artifact(&mut document, "A_lone").unwrap_or_else(|error| panic!("{error:?}"));
    assert!(!document.contains("A_lone") && document.contains(artifact));
}

#[test]
fn af_evid_015_an_artifact_in_an_interface_or_a_binding_is_neither_reported_nor_removed() {
    // Held, at any depth, by what publishes or joins modules.
    for (kind, id) in [
        ("ArtifactPackageInterface", "A_pub"),
        ("ArtifactPackageBinding", "A_bound"),
    ] {
        let document = with(&format!(
            r#"<artifactElement xmi:type="sacm:{kind}" xmi:id="mod"><name content="M"/><artifactElement xmi:type="sacm:ArtifactPackage" xmi:id="inner"><name content="I"/><artifactElement xmi:type="sacm:Artifact" xmi:id="{id}"><name content="Held"/></artifactElement></artifactElement></artifactElement>"#
        ));
        only_the_plain_one(document, id);
    }
}

#[test]
fn af_evid_015_a_citation_artifact_is_neither_reported_nor_removed() {
    // A citation stands for an element of another module: in a binding,
    // as a module's link is made, or in a plain package.
    let bound = with(
        r#"<artifactElement xmi:type="sacm:ArtifactPackageBinding" xmi:id="bind"><name content="B"/><artifactElement xmi:type="sacm:Artifact" xmi:id="A_cit" isCitation="true" citedElement="A_to"><name content="Cited"/></artifactElement></artifactElement>"#,
    );
    only_the_plain_one(bound, "A_cit");
    let plain = with(
        r#"<artifactElement xmi:type="sacm:Artifact" xmi:id="A_cit" isCitation="true" citedElement="A_to"><name content="Cited"/></artifactElement>"#,
    );
    only_the_plain_one(plain, "A_cit");
}

#[test]
fn af_evid_015_an_artifact_in_a_package_an_interface_or_binding_names_is_neither_reported_nor_removed()
 {
    // Package b is published by an interface that implements it, or joined
    // by a binding that names it: what it holds takes part in the link.
    for named in [
        r#"<artifactPackage xmi:type="sacm:ArtifactPackageInterface" xmi:id="api" implements="b"><name content="API"/></artifactPackage>"#,
        r#"<artifactPackage xmi:type="sacm:ArtifactPackageBinding" xmi:id="bind" participantPackage="b"><name content="B"/></artifactPackage>"#,
        // Named from inside an interface, by something it holds.
        r#"<artifactPackage xmi:type="sacm:ArtifactPackageInterface" xmi:id="api" implements="a"><name content="API"/><artifactElement xmi:type="sacm:ArtifactPackageBinding" xmi:id="bind" participantPackage="b"><name content="B"/></artifactElement></artifactPackage>"#,
    ] {
        let text = CASE.replace(
            "</sacm:AssuranceCasePackage>",
            &format!(
                r#"  <artifactPackage xmi:id="b"><name content="B"/><artifactElement xmi:type="sacm:Artifact" xmi:id="A_b"><name content="Supplier report"/></artifactElement></artifactPackage>
  {named}
</sacm:AssuranceCasePackage>"#
            ),
        );
        let document = read(text.as_bytes());
        if named.contains(r#"implements="a""#) {
            // That interface implements a, so A_lone is published too.
            assert!(!af_registers::edit::plain_artifact(&document, "A_b"));
            assert!(!af_registers::edit::plain_artifact(&document, "A_lone"));
            assert!(uncited(&document).is_empty());
            continue;
        }
        only_the_plain_one(document, "A_b");
    }
}

#[test]
fn af_evid_015_no_artifact_of_a_file_linked_with_others_is_reported_or_removed() {
    // Sn9 cites a report in another file, which may cite this one's
    // artifacts back by href: none can be shown unused from here.
    let text = CASE.replace(
        r#"<argumentElement xmi:type="sacm:AssertedEvidence""#,
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn9"><name content="Standard"/><referencedArtifactElement href="standards.sacm.xmi#iso26262"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence""#,
    );
    let mut document = read(text.as_bytes());
    let before = document.clone();
    assert!(af_registers::edit::hrefs(&document).any);
    assert_eq!(uncited(&document), Vec::<String>::new());
    assert_eq!(
        artifact_removal(&document, "A_lone"),
        Some(Refusal::ArtifactShared)
    );
    assert_eq!(
        refused(remove_artifact(&mut document, "A_lone")),
        Refusal::ArtifactShared
    );
    assert!(document == before, "the document changed");
    // One something here refers to says so first.
    assert_eq!(
        artifact_removal(&document, "A_cited"),
        Some(Refusal::ArtifactCited)
    );
    // The file alone links nothing, and offers it.
    assert!(!af_registers::edit::hrefs(&case()).any);
}

#[test]
fn w103_a_one_file_modular_case_made_public_still_reports_and_removes_its_artifact() {
    // Make Public writes an interface in the same file (W67), which names
    // no other file: every citation is in this file, which the index sees,
    // so the file links none and A_lone is reported and removed (#1407).
    let text = CASE.replace(
        r#"<argumentElement xmi:type="sacm:AssertedEvidence""#,
        r#"<argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_p" implements="p"><name content="P API"/></argumentElement>
    <argumentElement xmi:type="sacm:ArgumentPackageBinding" xmi:id="bind" participantPackage="p"><name content="B"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence""#,
    );
    let mut document = match xmi::read(text.as_bytes(), &ReadOptions::default()) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    assert!(!af_registers::edit::hrefs(&document).any);
    assert_eq!(uncited(&document), ["A_lone"]);
    assert_eq!(artifact_removal(&document, "A_lone"), None);
    remove_artifact(&mut document, "A_lone").unwrap_or_else(|error| panic!("{error:?}"));
    assert!(!document.contains("A_lone"));
}

#[test]
fn w103_modular_public_sample_links_no_other_file() {
    // The sample a user makes public in one file (W67): no href, so not
    // linked, whatever interfaces it declares.
    let path = format!(
        "{}/../../testdata/sacm/modular-public.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    let document = match xmi::read(&bytes, &ReadOptions::default()) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    assert!(
        document
            .elements()
            .any(|element| element.kind() == sacm::model::ElementKind::ArgumentPackageInterface),
        "setup: an interface"
    );
    assert!(!af_registers::edit::hrefs(&document).any);
}

/// `CASE` with Sn9, which cites `target` by an XPointer into this same
/// file, read tolerantly: libSACM holds the href and never evaluates it, so
/// `Document::referrers` does not show what it names (#1407).
fn xpointer(case: &str, target: &str) -> Document {
    let text = case.replace(
        r#"<argumentElement xmi:type="sacm:AssertedEvidence""#,
        &format!(
            r##"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn9"><name content="Old"/><referencedArtifactElement href="#xpointer(id('{target}'))"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence""##
        ),
    );
    let output = xmi::read(text.as_bytes(), &ReadOptions::default())
        .unwrap_or_else(|error| panic!("a tolerant read refused it: {error:?}"));
    output.into_document()
}

#[test]
fn af_evid_015_an_artifact_an_xpointer_here_may_cite_is_neither_reported_nor_removed() {
    let mut document = xpointer(CASE, "A_lone");
    let href = document
        .get("Sn9")
        .map(|sn9| sn9.hrefs(ReferenceEnd::ReferencedArtifactElement).to_vec())
        .unwrap_or_default();
    assert!(
        href.len() == 1 && href[0].document().is_empty() && href[0].is_xpointer(),
        "setup: {href:?}"
    );
    // The index does not see it: only the href says A_lone may be cited.
    assert!(document.referrers("A_lone").is_empty(), "setup");
    let before = document.clone();
    let hrefs = af_registers::edit::hrefs(&document);
    assert!(hrefs.any && hrefs.xpointer);
    assert_eq!(uncited(&document), Vec::<String>::new());
    assert_eq!(
        artifact_removal(&document, "A_lone"),
        Some(Refusal::ArtifactShared)
    );
    assert_eq!(
        refused(remove_artifact(&mut document, "A_lone")),
        Refusal::ArtifactShared
    );
    assert!(document == before, "Sn9 was left citing nothing");
}

#[test]
fn af_edit_103_an_artifact_a_patterns_copy_holds_is_not_removed() {
    // A pattern's copy is changed by no edit of the case (TP14): the check
    // says so, AF-EDIT-103, as the edit does. Its problem is the pattern's,
    // still listed, which af-api offers no repair (use_pattern.rs).
    let text = CASE.replace(
        "</sacm:AssuranceCasePackage>",
        r#"  <assuranceCasePackage xmi:id="pat" isAbstract="true"><name content="Pattern"/><artifactPackage xmi:id="pa"><name content="PA"/><artifactElement xmi:type="sacm:Artifact" xmi:id="A_pat"><name content="Template report"/></artifactElement></artifactPackage></assuranceCasePackage>
</sacm:AssuranceCasePackage>"#,
    );
    let mut document = read(text.as_bytes());
    assert!(
        af_registers::edit::in_pattern_copy(&document, "A_pat"),
        "setup"
    );
    assert!(!af_registers::edit::in_pattern_copy(&document, "A_lone"));
    assert_eq!(uncited(&document), ["A_lone", "A_pat"]);
    let before = document.clone();
    assert_eq!(
        artifact_removal(&document, "A_pat"),
        Some(Refusal::InPatternPackage)
    );
    assert_eq!(
        refused(remove_artifact(&mut document, "A_pat")),
        Refusal::InPatternPackage
    );
    assert_eq!(Refusal::InPatternPackage.code(), "AF-EDIT-103");
    assert!(document == before, "the document changed");
    assert_eq!(artifact_removal(&document, "A_lone"), None);
}
