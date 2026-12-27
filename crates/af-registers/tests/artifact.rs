//! Giving evidence an Artifact's name, version, date, owner and status,
//! against `testdata/sacm/evidence.sacm.xmi`: W53 and W112 of
//! `docs/standards/sacm-gsn-mapping.md` (issues #671, #1362 and #1416). Each change is checked
//! to write strictly, read back as made and leave the file valid, and the
//! register to read it back.

use af_gsn::view::view;
use af_registers::edit::{
    ArtifactField, ArtifactPlace, Dated, LocationError, Refusal, set_artifact,
};
use af_registers::evidence::{ArtifactDates, OWNER_KEY, STATUS_KEY, evidence};
use sacm::edit::{self, AddReference};
use sacm::model::{Document, ElementKind, ReferenceEnd};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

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

fn sample() -> Document {
    let path = format!(
        "{}/../../testdata/sacm/evidence.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    read(&bytes)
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

fn set(
    document: &mut Document,
    evidence: &str,
    artifact: Option<&str>,
    field: ArtifactField,
    text: &str,
) -> Result<Option<Dated>, LocationError> {
    named(document, evidence, artifact, field, text, None)
}

/// [`set`], with the language a name is written in (LG6).
fn named(
    document: &mut Document,
    evidence: &str,
    artifact: Option<&str>,
    field: ArtifactField,
    text: &str,
    language: Option<&str>,
) -> Result<Option<Dated>, LocationError> {
    let drawn = view(document, "en");
    let place = ArtifactPlace {
        artifact,
        new_package_name: "Evidence",
        new_package_language: None,
    };
    set_artifact(document, &drawn, evidence, place, field, text, language)
}

fn made(result: Result<Option<Dated>, LocationError>) -> Dated {
    match result {
        Ok(Some(dated)) => dated,
        other => panic!("expected a change, got {other:?}"),
    }
}

fn refusal(result: Result<Option<Dated>, LocationError>) -> Refusal {
    match result {
        Err(LocationError::Refused(refusal)) => refusal,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

/// The Artifacts the row of `id` lists, with their names, versions and
/// dates.
fn cited(document: &Document, id: &str) -> Vec<ArtifactDates> {
    let drawn = view(document, "en");
    evidence(document, &drawn, "en")
        .into_iter()
        .find(|row| row.id == id)
        .unwrap_or_else(|| panic!("no row {id}"))
        .artifacts
}

/// [`cited`], with their versions and dates alone.
fn dates(document: &Document, id: &str) -> Vec<ArtifactDates> {
    cited(document, id)
        .into_iter()
        .map(|artifact| ArtifactDates {
            name: None,
            name_language: None,
            ..artifact
        })
        .collect()
}

/// The names the row of `id` reads, each with its language (`None` for
/// none).
fn names(document: &Document, id: &str) -> Vec<(Option<String>, Option<String>)> {
    cited(document, id)
        .into_iter()
        .map(|artifact| (artifact.name, artifact.name_language))
        .collect()
}

fn dated(artifact: &str, version: Option<&str>, date: Option<&str>) -> ArtifactDates {
    ArtifactDates {
        artifact: artifact.to_owned(),
        name: None,
        name_language: None,
        version: version.map(str::to_owned),
        date: date.map(str::to_owned),
        owner: None,
        status: None,
        covers: Vec::new(),
    }
}

/// The name an element holds: its text and its `lang`.
fn held_name(document: &Document, id: &str) -> (Option<String>, Option<String>) {
    let name = document.get(id).and_then(|element| element.name().cloned());
    (
        name.as_ref()
            .and_then(|name| name.content())
            .map(str::to_owned),
        name.as_ref()
            .and_then(|name| name.lang())
            .map(str::to_owned),
    )
}

/// What the reference `id` cites, in order.
fn cites(document: &Document, id: &str) -> Vec<String> {
    document
        .get(id)
        .map(|reference| {
            reference
                .references(ReferenceEnd::ReferencedArtifactElement)
                .iter()
                .map(|id| id.as_str().to_owned())
                .collect()
        })
        .unwrap_or_default()
}

fn some(text: &str) -> Option<String> {
    Some(text.to_owned())
}

#[test]
fn w53_the_artifact_cited_is_given_a_version_and_a_date_each_cleared_alone() {
    let mut document = sample();
    assert_eq!(dates(&document, "Sn1"), [dated("ART_report", None, None)]);
    // With none named, the one cited; the text without the space around it.
    let set_version = made(set(
        &mut document,
        "Sn1",
        None,
        ArtifactField::Version,
        "  issue 3 (abc1234)  ",
    ));
    assert_eq!(set_version.artifact, "ART_report");
    assert!(set_version.mutation.created_ids().is_empty());
    made(set(
        &mut document,
        "Sn1",
        Some("ART_report"),
        ArtifactField::Date,
        "2026-12-03",
    ));
    let both = dated("ART_report", Some("issue 3 (abc1234)"), Some("2026-12-03"));
    assert_eq!(dates(&document, "Sn1"), [both]);
    strict(&document);
    // The same again changes nothing.
    assert!(matches!(
        set(
            &mut document,
            "Sn1",
            None,
            ArtifactField::Date,
            "2026-12-03"
        ),
        Ok(None)
    ));

    // Cleared, one at a time; the Artifact stays, cited (EV9).
    made(set(&mut document, "Sn1", None, ArtifactField::Version, " "));
    assert_eq!(
        dates(&document, "Sn1"),
        [dated("ART_report", None, Some("2026-12-03"))]
    );
    made(set(&mut document, "Sn1", None, ArtifactField::Date, ""));
    assert_eq!(dates(&document, "Sn1"), [dated("ART_report", None, None)]);
    assert!(document.contains("ART_report"));
    // Nothing left to clear: no change.
    assert!(matches!(
        set(&mut document, "Sn1", None, ArtifactField::Date, ""),
        Ok(None)
    ));
    strict(&document);
}

#[test]
fn w53_a_date_is_held_as_typed() {
    // SACM 2.3 gives a date no form, and libSACM types it a string.
    let mut document = sample();
    made(set(
        &mut document,
        "Sn1",
        None,
        ArtifactField::Date,
        "spring 2026",
    ));
    assert_eq!(
        document
            .get("ART_report")
            .and_then(|artifact| artifact.date()),
        Some("spring 2026")
    );
    strict(&document);
}

#[test]
fn w53_a_first_version_is_a_new_artifact_beside_the_resource_cited() {
    let mut document = sample();
    // Sn2 cites only RES_relative, in arp_evidence.
    let first = made(set(
        &mut document,
        "Sn2",
        None,
        ArtifactField::Version,
        "rev C",
    ));
    let artifact = first.artifact.clone();
    let element = document
        .get(&artifact)
        .unwrap_or_else(|| panic!("no {artifact}"));
    assert_eq!(element.kind(), ElementKind::Artifact);
    assert_eq!(
        element
            .parent()
            .map(|parent| parent.id().as_str().to_owned()),
        Some("arp_evidence".to_owned())
    );
    // No name (W12); the reference cites it after what it cited.
    assert_eq!(
        element.name().and_then(|name| name.content()),
        None,
        "{:?}",
        element.name()
    );
    let cites: Vec<String> = document
        .get("Sn2")
        .map(|reference| {
            reference
                .references(ReferenceEnd::ReferencedArtifactElement)
                .iter()
                .map(|id| id.as_str().to_owned())
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(cites, ["RES_relative".to_owned(), artifact.clone()]);
    assert_eq!(
        dates(&document, "Sn2"),
        [dated(&artifact, Some("rev C"), None)]
    );
    // The date then goes to it: the only one cited.
    let second = made(set(
        &mut document,
        "Sn2",
        None,
        ArtifactField::Date,
        "2026-11-30",
    ));
    assert_eq!(second.artifact, artifact);
    // Both cleared: it stays, cited, with neither (EV9).
    made(set(&mut document, "Sn2", None, ArtifactField::Version, ""));
    made(set(&mut document, "Sn2", None, ArtifactField::Date, ""));
    assert_eq!(dates(&document, "Sn2"), [dated(&artifact, None, None)]);
    strict(&document);
}

#[test]
fn w53_nothing_to_clear_on_evidence_citing_no_artifact_changes_nothing() {
    let mut document = sample();
    let before = document.clone();
    assert!(matches!(
        set(&mut document, "Sn2", None, ArtifactField::Version, "  "),
        Ok(None)
    ));
    assert!(document == before);
}

#[test]
fn w53_a_file_with_no_artifact_package_gets_one_named_as_the_interface_says() {
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="Safe"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1"><name content="Tests"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1" source="Sn1" target="G1"><name content="AE1"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let mut document = read(text.as_bytes());
    let first = made(set(
        &mut document,
        "Sn1",
        None,
        ArtifactField::Date,
        "2026-12-03",
    ));
    let package = document
        .get(&first.artifact)
        .and_then(|artifact| artifact.parent())
        .unwrap_or_else(|| panic!("no package"));
    assert_eq!(package.kind(), ElementKind::ArtifactPackage);
    assert_eq!(
        package.name().and_then(|name| name.content()),
        Some("Evidence")
    );
    assert_eq!(
        package.parent().map(|case| case.id().as_str().to_owned()),
        Some("case".to_owned())
    );
    strict(&document);
}

#[test]
fn af_evid_001_only_a_solution_has_a_version() {
    let mut document = sample();
    assert_eq!(
        refusal(set(&mut document, "G1", None, ArtifactField::Version, "1")),
        Refusal::NotEvidence
    );
}

#[test]
fn af_evid_008_an_artifact_the_evidence_does_not_cite_is_not_changed() {
    let mut document = sample();
    let before = document.clone();
    // ART_audit is cited by CE1, not Sn1; RES_report is no Artifact.
    for other in ["ART_audit", "RES_report", "nothing"] {
        assert_eq!(
            refusal(set(
                &mut document,
                "Sn1",
                Some(other),
                ArtifactField::Version,
                "1"
            )),
            Refusal::ArtifactNotCited,
            "{other}"
        );
    }
    assert_eq!(Refusal::ArtifactNotCited.code(), "AF-EVID-008");
    assert!(document == before, "the document changed");
}

#[test]
fn af_evid_009_with_several_artifacts_cited_one_is_named() {
    let mut document = sample();
    let cited = edit::apply(
        &mut document,
        AddReference::new("Sn1", ReferenceEnd::ReferencedArtifactElement, "ART_audit"),
    );
    assert!(cited.is_ok(), "setup: {cited:?}");
    let before = document.clone();
    assert_eq!(
        refusal(set(&mut document, "Sn1", None, ArtifactField::Version, "1")),
        Refusal::ChooseArtifact
    );
    assert_eq!(Refusal::ChooseArtifact.code(), "AF-EVID-009");
    assert!(document == before, "the document changed");
    // Named, the one named alone changes.
    made(set(
        &mut document,
        "Sn1",
        Some("ART_audit"),
        ArtifactField::Version,
        "2",
    ));
    assert_eq!(
        dates(&document, "Sn1"),
        [
            dated("ART_report", None, None),
            dated("ART_audit", Some("2"), None)
        ]
    );
}

#[test]
fn a_character_a_file_cannot_hold_is_refused_and_changes_nothing() {
    let mut document = sample();
    let before = document.clone();
    let result = set(&mut document, "Sn1", None, ArtifactField::Version, "v\u{1}");
    assert!(matches!(result, Err(LocationError::Edit(_))), "{result:?}");
    assert!(document == before, "the document changed");
}

#[test]
fn issue_1362_a_name_makes_the_artifact_holding_it_alone_in_the_language_chosen() {
    let mut document = sample();
    // Sn2, named "HilResults", cites only RES_relative, in arp_evidence.
    let first = made(named(
        &mut document,
        "Sn2",
        None,
        ArtifactField::Name,
        "  独立評価13  ",
        Some("ja"),
    ));
    let artifact = first.artifact.clone();
    let element = document
        .get(&artifact)
        .unwrap_or_else(|| panic!("no {artifact}"));
    assert_eq!(element.kind(), ElementKind::Artifact);
    assert_eq!(
        element
            .parent()
            .map(|parent| parent.id().as_str().to_owned()),
        Some("arp_evidence".to_owned())
    );
    // The name typed, in the language chosen, never the Solution's, and
    // nothing else: no version, no date, no description.
    assert_eq!(
        held_name(&document, &artifact),
        (some("独立評価13"), some("ja"))
    );
    assert_eq!(element.version(), None);
    assert_eq!(element.date(), None);
    assert_eq!(element.descriptions().count(), 0);
    assert_eq!(
        cites(&document, "Sn2"),
        ["RES_relative".to_owned(), artifact.clone()]
    );
    assert_eq!(names(&document, "Sn2"), [(some("独立評価13"), some("ja"))]);
    assert_eq!(dates(&document, "Sn2"), [dated(&artifact, None, None)]);
    strict(&document);
    // A version then goes to it: the only one cited.
    let version = made(set(
        &mut document,
        "Sn2",
        None,
        ArtifactField::Version,
        "2.1",
    ));
    assert_eq!(version.artifact, artifact);
    assert_eq!(names(&document, "Sn2"), [(some("独立評価13"), some("ja"))]);
    strict(&document);
}

#[test]
fn issue_1362_a_name_is_written_as_a_nodes_is() {
    // A name written where there was none takes the language chosen.
    for (language, lang) in [(Some("en"), some("en")), (Some("ja"), some("ja"))] {
        let mut document = sample();
        let first = made(named(
            &mut document,
            "Sn2",
            None,
            ArtifactField::Name,
            "Independent Assessment 13",
            language,
        ));
        assert_eq!(
            held_name(&document, &first.artifact),
            (some("Independent Assessment 13"), lang.clone()),
            "{language:?}"
        );
        strict(&document);
    }
}

/// #1362 review: with no language chosen, a name written where there was
/// none would be tagged English whatever it is written in, so it is
/// refused (AF-EVID-010), on a new Artifact and on one whose name has no
/// text; a version needs none.
#[test]
fn issue_1362_a_name_written_where_there_was_none_needs_its_language() {
    let mut document = sample();
    let before = document.clone();
    let refused = refusal(set(
        &mut document,
        "Sn2",
        None,
        ArtifactField::Name,
        "独立評価13",
    ));
    assert_eq!(refused, Refusal::NameLanguage);
    assert_eq!(refused.code(), "AF-EVID-010");
    // An empty language is none: the name would have no language at all.
    assert_eq!(
        refusal(named(
            &mut document,
            "Sn2",
            None,
            ArtifactField::Name,
            "独立評価13",
            Some(""),
        )),
        Refusal::NameLanguage
    );
    assert_eq!(document, before);
    let version = made(set(&mut document, "Sn2", None, ArtifactField::Version, "1"));
    assert_eq!(
        refusal(set(
            &mut document,
            "Sn2",
            Some(&version.artifact),
            ArtifactField::Name,
            "独立評価13",
        )),
        Refusal::NameLanguage
    );
    // A name cleared keeps its language with no text: written again with
    // none named, or an empty one, it would be tagged as the cleared one
    // was, whatever it is in, so it is refused too.
    made(named(
        &mut document,
        "Sn2",
        Some(&version.artifact),
        ArtifactField::Name,
        "Assessment 13",
        Some("en"),
    ));
    made(set(
        &mut document,
        "Sn2",
        Some(&version.artifact),
        ArtifactField::Name,
        "",
    ));
    assert_eq!(held_name(&document, &version.artifact).1, some("en"));
    assert!(
        held_name(&document, &version.artifact)
            .0
            .unwrap_or_default()
            .is_empty()
    );
    for language in [None, Some("")] {
        assert_eq!(
            refusal(named(
                &mut document,
                "Sn2",
                Some(&version.artifact),
                ArtifactField::Name,
                "独立評価13",
                language,
            )),
            Refusal::NameLanguage,
            "{language:?}"
        );
    }
    made(named(
        &mut document,
        "Sn2",
        Some(&version.artifact),
        ArtifactField::Name,
        "独立評価13",
        Some("ja"),
    ));
    assert_eq!(names(&document, "Sn2"), [(some("独立評価13"), some("ja"))]);
    strict(&document);
}

#[test]
fn issue_1362_the_name_is_changed_and_cleared_and_the_artifact_stays() {
    let mut document = sample();
    // ART_report holds a name with no language.
    assert_eq!(
        held_name(&document, "ART_report"),
        (some("Brake test report, issue 3"), None)
    );
    // With none chosen, its own is kept (W16).
    made(set(
        &mut document,
        "Sn1",
        None,
        ArtifactField::Name,
        "Brake test report, issue 4",
    ));
    assert_eq!(
        held_name(&document, "ART_report"),
        (some("Brake test report, issue 4"), None)
    );
    // In a language chosen the name takes it; the same text and language
    // again change nothing, another re-tags it (LG6).
    let id = made(named(
        &mut document,
        "Sn1",
        Some("ART_report"),
        ArtifactField::Name,
        "Brake test report, issue 4",
        Some("en"),
    ));
    assert_eq!(id.artifact, "ART_report");
    assert!(id.mutation.created_ids().is_empty());
    assert_eq!(
        held_name(&document, "ART_report"),
        (some("Brake test report, issue 4"), some("en"))
    );
    assert!(matches!(
        named(
            &mut document,
            "Sn1",
            None,
            ArtifactField::Name,
            "Brake test report, issue 4",
            Some("en-GB")
        ),
        Ok(None)
    ));
    // Cleared: the Artifact stays, cited, with an empty name and its
    // version (EV9).
    made(set(&mut document, "Sn1", None, ArtifactField::Version, "4"));
    made(named(
        &mut document,
        "Sn1",
        None,
        ArtifactField::Name,
        " ",
        Some("en"),
    ));
    assert!(document.contains("ART_report"));
    assert_eq!(
        cites(&document, "Sn1"),
        ["ART_report".to_owned(), "RES_report".to_owned()]
    );
    assert_eq!(names(&document, "Sn1"), [(None, None)]);
    assert_eq!(
        held_name(&document, "ART_report")
            .0
            .as_deref()
            .unwrap_or_default(),
        ""
    );
    assert_eq!(
        dates(&document, "Sn1"),
        [dated("ART_report", Some("4"), None)]
    );
    // Nothing left to clear: no change.
    assert!(matches!(
        named(
            &mut document,
            "Sn1",
            None,
            ArtifactField::Name,
            "",
            Some("en")
        ),
        Ok(None)
    ));
    strict(&document);
}

#[test]
fn issue_1362_a_shared_artifact_is_renamed_for_all_that_cite_it() {
    let mut document = sample();
    let cited = edit::apply(
        &mut document,
        AddReference::new("Sn2", ReferenceEnd::ReferencedArtifactElement, "ART_report"),
    );
    assert!(cited.is_ok(), "setup: {cited:?}");
    made(named(
        &mut document,
        "Sn2",
        None,
        ArtifactField::Name,
        "Shared report",
        Some("en"),
    ));
    for row in ["Sn1", "Sn2"] {
        assert_eq!(
            names(&document, row),
            [(some("Shared report"), some("en"))],
            "{row}"
        );
    }
    strict(&document);
}

#[test]
fn issue_1362_nothing_typed_makes_no_artifact() {
    let mut document = sample();
    let before = document.clone();
    for language in [None, Some("en")] {
        assert!(matches!(
            named(
                &mut document,
                "Sn2",
                None,
                ArtifactField::Name,
                "  ",
                language
            ),
            Ok(None)
        ));
    }
    assert!(document == before);
}

#[test]
fn af_evid_003_a_name_that_is_a_term_is_not_changed() {
    // ART_rig's name is an ExpressionLangString: its text is the term's (L8).
    let mut document = sample();
    let before = document.clone();
    assert_eq!(
        refusal(named(
            &mut document,
            "CE2",
            None,
            ArtifactField::Name,
            "Rig",
            Some("en")
        )),
        Refusal::IsExpression
    );
    assert!(document == before, "the document changed");
}

#[test]
fn a_name_the_evidence_cannot_set_is_refused_as_a_version_is() {
    let mut document = sample();
    let before = document.clone();
    assert_eq!(
        refusal(named(
            &mut document,
            "G1",
            None,
            ArtifactField::Name,
            "A",
            Some("en")
        )),
        Refusal::NotEvidence
    );
    assert_eq!(
        refusal(named(
            &mut document,
            "Sn1",
            Some("ART_audit"),
            ArtifactField::Name,
            "A",
            Some("en")
        )),
        Refusal::ArtifactNotCited
    );
    let result = named(
        &mut document,
        "Sn1",
        None,
        ArtifactField::Name,
        "v\u{1}",
        Some("en"),
    );
    assert!(matches!(result, Err(LocationError::Edit(_))), "{result:?}");
    assert!(document == before, "the document changed");
}

/// The owner and the status the row of `id` reads, of its first Artifact.
fn control(document: &Document, id: &str) -> (Option<String>, Option<String>) {
    let artifact = cited(document, id).swap_remove(0);
    (artifact.owner, artifact.status)
}

/// A case whose one Solution cites `A1`, which holds `tags`.
fn tagged(tags: &str) -> Document {
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1" referencedArtifactElement="A1"><name content="Sn1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E1" source="Sn1" target="G1"><name content="E1"/></argumentElement>
  </argumentPackage>
  <artifactPackage xmi:id="e"><name content="E"/>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A1"><name content="Report"/>{tags}</artifactElement>
  </artifactPackage>
  <terminologyPackage xmi:id="t"><name content="T"/>
    <terminologyElement xmi:type="sacm:Term" xmi:id="T1" value="Brake team"><name content="Brake team"/></terminologyElement>
  </terminologyPackage>
</sacm:AssuranceCasePackage>"#
    );
    read(text.as_bytes())
}

fn tag(id: &str, key: &str, values: &str) -> String {
    format!(
        r#"<taggedValue xmi:id="{id}"><key><value content="{key}"/></key><content>{values}</content></taggedValue>"#
    )
}

#[test]
fn w112_an_owner_and_a_status_are_labels_of_the_artifact_each_cleared_alone() {
    let mut document = sample();
    let before = document.clone();
    assert_eq!(control(&document, "Sn1"), (None, None));
    let set_owner = made(set(
        &mut document,
        "Sn1",
        None,
        ArtifactField::Owner,
        "  Brake test team ",
    ));
    assert_eq!(set_owner.artifact, "ART_report");
    made(set(
        &mut document,
        "Sn1",
        None,
        ArtifactField::Status,
        "Approved",
    ));
    assert_eq!(
        control(&document, "Sn1"),
        (some("Brake test team"), some("Approved"))
    );
    // The key the C++ application wrote an owner under, so its files read.
    assert_eq!(OWNER_KEY, "assuranceForge.evidence.owner");
    strict(&document);
    // The same again changes nothing; another replaces it, in one label.
    assert!(matches!(
        set(
            &mut document,
            "Sn1",
            None,
            ArtifactField::Status,
            "Approved"
        ),
        Ok(None)
    ));
    made(set(
        &mut document,
        "Sn1",
        None,
        ArtifactField::Status,
        "Released",
    ));
    let labels = document
        .get("ART_report")
        .map(|artifact| artifact.tagged_values().count());
    assert_eq!(labels, Some(2));
    // Cleared, the label goes, and with both gone nothing is left of them.
    made(set(&mut document, "Sn1", None, ArtifactField::Owner, " "));
    assert_eq!(control(&document, "Sn1"), (None, some("Released")));
    made(set(&mut document, "Sn1", None, ArtifactField::Status, ""));
    assert!(matches!(
        set(&mut document, "Sn1", None, ArtifactField::Status, ""),
        Ok(None)
    ));
    assert!(document == before, "something was left behind");
}

#[test]
fn w112_a_first_owner_is_a_new_artifact_holding_it_alone() {
    let mut document = sample();
    let first = made(set(
        &mut document,
        "Sn2",
        None,
        ArtifactField::Owner,
        "Brake test team",
    ));
    let artifact = cited(&document, "Sn2").swap_remove(0);
    assert_eq!(artifact.artifact, first.artifact);
    assert_eq!(
        (artifact.name, artifact.version, artifact.date),
        (None, None, None)
    );
    assert_eq!(
        (artifact.owner, artifact.status),
        (some("Brake test team"), None)
    );
    strict(&document);
}

#[test]
fn w112_the_value_read_is_the_one_changed_and_other_languages_stay() {
    let values =
        r#"<value lang="en" content="Brake team"/><value lang="ja" content="ブレーキ班"/>"#;
    let mut document = tagged(&tag("t1", OWNER_KEY, values));
    assert_eq!(control(&document, "Sn1"), (some("Brake team"), None));
    made(set(
        &mut document,
        "Sn1",
        None,
        ArtifactField::Owner,
        "Test team",
    ));
    let held: Vec<(Option<String>, Option<String>)> = document
        .get("t1")
        .and_then(|tag| tag.content())
        .into_iter()
        .flat_map(|content| content.values())
        .map(|value| {
            (
                value.lang().map(str::to_owned),
                value.content().map(str::to_owned),
            )
        })
        .collect();
    assert_eq!(
        held,
        [
            (some("en"), some("Test team")),
            (some("ja"), some("ブレーキ班"))
        ]
    );
    strict(&document);
}

#[test]
fn w112_spaces_alone_are_no_status_and_a_clear_leaves_none_to_be_read() {
    let blank = tagged(&tag("t1", STATUS_KEY, r#"<value content="  "/>"#));
    assert_eq!(control(&blank, "Sn1"), (None, None));
    // Two labels with one key: the first is read, and a clear takes both.
    let mut document = tagged(&format!(
        "{}{}",
        tag("t1", STATUS_KEY, r#"<value content="Draft"/>"#),
        tag("t2", STATUS_KEY, r#"<value content="Approved"/>"#)
    ));
    assert_eq!(control(&document, "Sn1"), (None, some("Draft")));
    made(set(&mut document, "Sn1", None, ArtifactField::Status, ""));
    assert_eq!(control(&document, "Sn1"), (None, None));
    assert!(!document.contains("t1") && !document.contains("t2"));
}

#[test]
fn w112_an_owner_that_is_a_term_is_read_and_not_changed_as_text() {
    let value = r#"<value xmi:type="sacm:ExpressionLangString" expression="T1"/>"#;
    let mut document = tagged(&tag("t1", OWNER_KEY, value));
    assert_eq!(control(&document, "Sn1"), (some("Brake team"), None));
    let before = document.clone();
    for text in ["Test team", ""] {
        assert_eq!(
            refusal(set(&mut document, "Sn1", None, ArtifactField::Owner, text)),
            Refusal::IsExpression,
            "{text:?}"
        );
        assert!(document == before, "the document changed");
    }
    // Nor is a term cleared with the text read before it.
    let beside = format!(r#"<value lang="en" content="Test team"/>{value}"#);
    let mut document = tagged(&tag("t1", OWNER_KEY, &beside));
    assert_eq!(
        refusal(set(&mut document, "Sn1", None, ArtifactField::Owner, "")),
        Refusal::IsExpression
    );
}

/// W106, WC3 (#1772): `ART_report`, which evidence cites, is also what
/// `ART_audit` is said to have covered, as another tool's file may have it.
/// Its version is then what the other report examined, and is not changed
/// under it: AF-EVID-024. All else of it still is.
#[test]
fn w106_the_version_another_report_covered_is_not_changed() {
    let mut document = sample();
    let link = edit::apply(
        &mut document,
        sacm::edit::CreateArtifactAssetRelationship::new(
            "arp_evidence",
            sacm::model::LangString::new("Covers"),
            ["ART_audit"],
            ["ART_report"],
        ),
    )
    .unwrap_or_else(|error| panic!("setup: {error}"))
    .created_ids()[0]
        .clone();
    made(set(
        &mut document,
        "Sn1",
        Some("ART_report"),
        ArtifactField::Version,
        "3",
    ));
    // Untagged, it says nothing of what is covered (WC3).
    let mut other = document.clone();
    made(set(
        &mut other,
        "Sn1",
        Some("ART_report"),
        ArtifactField::Version,
        "9.9",
    ));
    edit::apply(
        &mut document,
        sacm::edit::SetTaggedValue::new(link, af_registers::covers::DEPENDS_ON_KEY, "true"),
    )
    .unwrap_or_else(|error| panic!("setup: {error}"));
    let before = document.clone();
    for text in ["9.9", ""] {
        assert_eq!(
            refusal(set(
                &mut document,
                "Sn1",
                Some("ART_report"),
                ArtifactField::Version,
                text,
            ))
            .code(),
            "AF-EVID-024"
        );
        assert!(document == before, "a refusal changed the document");
    }
    // The version it has already changes nothing.
    assert!(matches!(
        set(
            &mut document,
            "Sn1",
            Some("ART_report"),
            ArtifactField::Version,
            "3",
        ),
        Ok(None)
    ));
    made(set(
        &mut document,
        "Sn1",
        Some("ART_report"),
        ArtifactField::Date,
        "2026-12-26",
    ));
}

/// The sample, where `ART_audit` is said to cover the target written `target`.
fn covering(target: &str) -> Document {
    let path = format!(
        "{}/../../testdata/sacm/evidence.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {error}"));
    let end = "</artifactPackage>";
    assert_eq!(text.matches(end).count(), 1, "setup: one package");
    let link = format!(
        r#"<artifactElement xmi:type="sacm:ArtifactAssetRelationship" xmi:id="AR1"><name content="Covers"/><taggedValue xmi:id="TV1"><key><value content="{}"/></key><content><value content="true"/></content></taggedValue><source xmi:idref="ART_audit"/>{target}</artifactElement>"#,
        af_registers::covers::DEPENDS_ON_KEY
    );
    read(text.replace(end, &format!("{link}{end}")).as_bytes())
}

fn version(document: &mut Document, text: &str) -> Result<Option<Dated>, LocationError> {
    set(document, "Sn1", None, ArtifactField::Version, text)
}

/// A target held as an `href` is in no index of libSACM: one into this file
/// is a report's all the same, and one of a form not read may be (#1772).
#[test]
fn w106_a_covered_artifact_named_by_an_href_keeps_its_version() {
    let href = |value: &str| format!(r#"<target href="{value}"/>"#);
    for (target, refused) in [
        (r#"<target xmi:idref="ART_report"/>"#.to_owned(), true),
        (href("#xpointer(id('ART_report'))"), true),
        (href("#xpointer(id(&quot;ART_report&quot;))"), true),
        (href("#xpointer(//*[@xmi:id='ART_report'])"), true),
        (href("#xpointer(id('ART_rig'))"), false),
        (href("parts.sacm.xmi#ART_report"), false),
    ] {
        let mut document = covering(&target);
        let before = document.clone();
        // It has no version: a first one is refused too, as it would say
        // which one the audit examined (W106).
        let set = version(&mut document, "3");
        if refused {
            assert_eq!(refusal(set), Refusal::VersionCovered, "{target}");
            assert!(document == before, "a refusal changed the document");
        } else {
            made(set);
        }
    }
}

/// What AF-EVID-024 tells the user and the agent to do gives the evidence a
/// new artifact, and changes no artifact it cites (#1772).
#[test]
fn w106_the_way_to_a_new_version_changes_no_artifact_cited() {
    for others in [vec![], vec!["ART_rig"]] {
        let mut document = covering(r#"<target xmi:idref="ART_report"/>"#);
        let held = |document: &Document| {
            ["ART_report", "ART_rig"].map(|id| {
                let artifact = document.get(id).unwrap_or_else(|| panic!("{id} went"));
                (
                    artifact.version().map(str::to_owned),
                    artifact.name().cloned(),
                )
            })
        };
        let drawn = view(&document, "en");
        for other in &others {
            af_registers::edit::cite(&mut document, &drawn, "Sn1", other)
                .unwrap_or_else(|error| panic!("setup: {error}"));
        }
        let before = held(&document);
        assert_eq!(
            refusal(set(
                &mut document,
                "Sn1",
                Some("ART_report"),
                ArtifactField::Version,
                "4",
            )),
            Refusal::VersionCovered
        );
        // With another cited, each is no longer cited first: the version
        // would else be that one's.
        for each in ["ART_report"].iter().chain(&others) {
            af_registers::edit::stop_citing(&mut document, &drawn, "Sn1", each)
                .unwrap_or_else(|error| panic!("{each}: {error}"));
        }
        let new = made(version(&mut document, "4")).artifact;
        for other in &others {
            af_registers::edit::cite(&mut document, &drawn, "Sn1", other)
                .unwrap_or_else(|error| panic!("{other}: {error}"));
        }
        assert_eq!(held(&document), before);
        assert!(cites(&document, "Sn1").contains(&new));
        assert!(!cites(&document, "Sn1").contains(&"ART_report".to_owned()));
        strict(&document);
    }
}
