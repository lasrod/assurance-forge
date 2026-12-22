//! What a report covers, each at a version (#1489): V37 and W106 of
//! `docs/standards/sacm-gsn-mapping.md`. Each edit is checked to write
//! strictly, read back as made and leave the file valid.

use af_registers::covers::{Covering, DEPENDS_ON_KEY, INPUT_KEY, covers, inputs, set_covers};
use af_registers::edit::{LocationError, Refusal};
use sacm::edit::{
    self, AddReference, CreateArtifact, CreateArtifactAssetRelationship, CreateDescription,
    Operation, SetTaggedValue,
};
use sacm::model::{Document, ElementKind, LangString, ReferenceEnd};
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

/// `testdata/sacm/evidence.sacm.xmi`, whose reports are `ART_report` and
/// `ART_audit`, without its one citation of another file, which would keep
/// every `Artifact` in it (W103).
fn sample() -> Document {
    let bytes = String::from_utf8(sample_bytes()).unwrap_or_else(|error| panic!("setup: {error}"));
    let href = r#"<referencedArtifactElement href="standards.sacm.xmi#iso26262" />"#;
    assert!(bytes.contains(href), "setup: the sample's href");
    read(bytes.replace(href, "").as_bytes())
}

fn sample_bytes() -> Vec<u8> {
    let path = format!(
        "{}/../../testdata/sacm/evidence.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

/// Written strictly and read back, checked valid and the same.
fn strict(document: &Document) {
    let written = xmi::write(document, &WriteOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("a strict write refused it: {error:?}"));
    let back = read(written.as_bytes());
    assert_eq!(sacm::validation::validate(&back), []);
    assert!(back == *document, "it did not read back as made");
}

fn apply(document: &mut Document, operation: impl Into<Operation>) -> String {
    let made = edit::apply(document, operation).unwrap_or_else(|error| panic!("setup: {error}"));
    made.created_ids()
        .first()
        .map(|id| id.as_str().to_owned())
        .unwrap_or_default()
}

const BCU: &str = "brake-control-unit";

/// `artifact` covers the brake control unit at `version`, named when new.
fn bcu<'a>(artifact: &'a str, version: &'a str, new: bool) -> Covering<'a> {
    Covering {
        artifact,
        key: BCU,
        name: new.then_some("Brake control unit"),
        language: new.then_some("en"),
        version: Some(version),
    }
}

fn stop(artifact: &str) -> Covering<'_> {
    Covering {
        version: None,
        ..bcu(artifact, "", false)
    }
}

/// Makes the change; the input's id, `None` when the report stops covering.
fn set(document: &mut Document, covering: Covering<'_>) -> Option<String> {
    let made = set_covers(document, covering)
        .unwrap_or_else(|error| panic!("refused: {error}"))
        .unwrap_or_else(|| panic!("nothing changed"));
    strict(document);
    made.input
}

fn refusal(document: &mut Document, covering: Covering<'_>) -> Refusal {
    let before = document.clone();
    let refused = match set_covers(document, covering) {
        Err(LocationError::Refused(refusal)) => refusal,
        other => panic!("expected a refusal, got {other:?}"),
    };
    assert!(*document == before, "a refusal changed the document");
    refused
}

/// What `artifact` covers: each key and version.
fn covered(document: &Document, artifact: &str) -> Vec<(String, String)> {
    covers(document, artifact)
        .into_iter()
        .map(|each| {
            (
                each.key.unwrap_or_default(),
                each.version.unwrap_or_default(),
            )
        })
        .collect()
}

fn at(version: &str) -> Vec<(String, String)> {
    vec![(BCU.to_owned(), version.to_owned())]
}

fn relationships(document: &Document) -> Vec<String> {
    document
        .elements()
        .filter(|element| element.kind() == ElementKind::ArtifactAssetRelationship)
        .map(|element| element.id().as_str().to_owned())
        .collect()
}

#[test]
fn w106_a_new_input_is_made_beside_the_report_and_covered() {
    let mut document = sample();
    let Some(input) = set(&mut document, bcu("ART_report", " 4.2 ", true)) else {
        panic!("an input is covered");
    };
    let Some(made) = document.get(&input) else {
        panic!("the input is in the file");
    };
    let parent = |id: &str| {
        document
            .get(id)
            .and_then(|element| element.parent())
            .map(|parent| parent.id().as_str().to_owned())
    };
    assert_eq!(made.kind(), ElementKind::Artifact);
    assert_eq!(made.version(), Some("4.2"));
    assert_eq!(parent(&input), parent("ART_report"));
    // SACM 2.3 §12.14: the name says what the relationship means.
    let links = relationships(&document);
    assert_eq!(links.len(), 1);
    let Some(link) = document.get(&links[0]) else {
        panic!("the relationship is in the file");
    };
    assert_eq!(link.name().and_then(LangString::content), Some("Covers"));
    let ids = |end| -> Vec<&str> { link.references(end).iter().map(|id| id.as_str()).collect() };
    assert_eq!(ids(ReferenceEnd::ArtifactSource), ["ART_report"]);
    assert_eq!(ids(ReferenceEnd::ArtifactTarget), [input.as_str()]);
    assert!(link.tagged_value(DEPENDS_ON_KEY).is_some());

    let read = covers(&document, "ART_report");
    assert_eq!(read.len(), 1);
    assert_eq!(read[0].input, input);
    assert_eq!(read[0].key.as_deref(), Some(BCU));
    assert_eq!(read[0].name.as_deref(), Some("Brake control unit"));
    assert_eq!(read[0].version.as_deref(), Some("4.2"));
    assert_eq!(covered(&document, "ART_audit"), []);
}

#[test]
fn w106_a_second_report_covers_the_same_input() {
    let mut document = sample();
    let first = set(&mut document, bcu("ART_report", "4.2", true));
    let second = set(&mut document, bcu("ART_audit", "4.2", false));
    assert_eq!(first, second);
    assert_eq!(inputs(&document).len(), 1);
    assert_eq!(inputs(&document)[0].versions, ["4.2"]);
}

#[test]
fn w106_another_version_is_this_reports_alone() {
    let mut document = sample();
    set(&mut document, bcu("ART_report", "4.2", true));
    set(&mut document, bcu("ART_audit", "4.2", false));
    // What a person said of the dependency stays with it.
    let link = relationships(&document)[0].clone();
    apply(
        &mut document,
        CreateDescription::new(link.as_str(), "Section 4"),
    );
    set(&mut document, bcu("ART_report", "4.3", false));
    assert_eq!(covered(&document, "ART_report"), at("4.3"));
    assert_eq!(covered(&document, "ART_audit"), at("4.2"));
    let kept = document.get(&link).map(|link| link.descriptions().count());
    assert_eq!(kept, Some(1));
    // The new version has the name of the first.
    let known = inputs(&document);
    assert_eq!(known.len(), 1);
    assert_eq!(known[0].versions, ["4.2", "4.3"]);
    assert_eq!(
        covers(&document, "ART_report")[0].name.as_deref(),
        Some("Brake control unit")
    );
    // The last report leaves 4.2, which was there only to be covered.
    set(&mut document, bcu("ART_audit", "4.3", false));
    assert_eq!(inputs(&document)[0].versions, ["4.3"]);
}

#[test]
fn w106_a_report_stops_covering_an_input() {
    let mut document = sample();
    let before = document.clone();
    set(&mut document, bcu("ART_report", "4.2", true));
    assert_eq!(set(&mut document, stop("ART_report")), None);
    // Nothing is left of it.
    assert_eq!(relationships(&document), Vec::<String>::new());
    assert_eq!(document.elements().count(), before.elements().count());
}

#[test]
fn w106_an_input_that_says_more_stays() {
    let mut document = sample();
    let Some(input) = set(&mut document, bcu("ART_report", "4.2", true)) else {
        panic!("an input is covered");
    };
    apply(
        &mut document,
        CreateDescription::new(input.as_str(), "The unit on the front axle"),
    );
    set(&mut document, stop("ART_report"));
    assert!(document.get(&input).is_some());
    assert_eq!(covered(&document, "ART_report"), []);
}

#[test]
fn w106_an_input_another_file_may_cite_stays() {
    // As W103: a file that names another cannot show nothing cites it back.
    let mut document = read(&sample_bytes());
    let Some(input) = set(&mut document, bcu("ART_report", "4.2", true)) else {
        panic!("an input is covered");
    };
    set(&mut document, stop("ART_report"));
    assert!(document.get(&input).is_some());
}

#[test]
fn w106_an_input_evidence_cites_stays() {
    let mut document = sample();
    let Some(input) = set(&mut document, bcu("ART_report", "4.2", true)) else {
        panic!("an input is covered");
    };
    apply(
        &mut document,
        AddReference::new(
            "Sn2",
            ReferenceEnd::ReferencedArtifactElement,
            input.as_str(),
        ),
    );
    set(&mut document, stop("ART_report"));
    assert!(document.get(&input).is_some());
}

#[test]
fn w106_what_is_so_already_changes_nothing() {
    let mut document = sample();
    set(&mut document, bcu("ART_report", "4.2", true));
    let before = document.clone();
    for covering in [bcu("ART_report", "4.2", false), stop("ART_audit")] {
        match set_covers(&mut document, covering) {
            Ok(None) => {}
            other => panic!("expected no change, got {other:?}"),
        }
    }
    assert!(document == before);
}

#[test]
fn w106_refusals() {
    let mut document = sample();
    let empty = |covering: Covering<'static>, key| Covering { key, ..covering };
    assert_eq!(
        refusal(&mut document, bcu("G1", "4.2", true)),
        Refusal::NotReport
    );
    assert_eq!(
        refusal(&mut document, empty(bcu("ART_report", "4.2", true), " ")),
        Refusal::InputKey
    );
    assert_eq!(
        refusal(&mut document, bcu("ART_report", "4.2", false)),
        Refusal::InputName
    );
    assert_eq!(
        refusal(
            &mut document,
            Covering {
                language: None,
                ..bcu("ART_report", "4.2", true)
            }
        ),
        Refusal::NameLanguage
    );
    let Some(input) = set(&mut document, bcu("ART_report", "4.2", true)) else {
        panic!("an input is covered");
    };
    assert_eq!(
        refusal(&mut document, bcu("ART_audit", "4.2", true)),
        Refusal::InputNamed
    );
    // An input does not cover itself.
    assert_eq!(
        refusal(&mut document, bcu(&input, "4.3", false)),
        Refusal::NotReport
    );
}

/// A dependency another tool wrote: `sources` on `targets`, tagged or not.
fn link(document: &mut Document, sources: &[&str], targets: &[&str], tagged: bool) -> String {
    let package = document
        .get("ART_report")
        .and_then(|element| element.parent())
        .map(|parent| parent.id().clone())
        .unwrap_or_else(|| panic!("setup: the report's package"));
    let id = apply(
        document,
        CreateArtifactAssetRelationship::new(
            package,
            LangString::default(),
            sources.iter().copied(),
            targets.iter().copied(),
        ),
    );
    if tagged {
        apply(
            document,
            SetTaggedValue::new(id.as_str(), DEPENDS_ON_KEY, "true"),
        );
    }
    id
}

fn input(document: &mut Document, key: &str, version: &str) -> String {
    let package = document
        .get("ART_report")
        .and_then(|element| element.parent())
        .map(|parent| parent.id().clone())
        .unwrap_or_else(|| panic!("setup: the report's package"));
    let id = apply(
        document,
        CreateArtifact::new(package, LangString::new(key).with_lang("en")).with_version(version),
    );
    apply(document, SetTaggedValue::new(id.as_str(), INPUT_KEY, key));
    id
}

#[test]
fn v37_a_relationship_not_tagged_says_nothing_of_what_is_covered() {
    let mut document = sample();
    let unit = input(&mut document, BCU, "4.2");
    link(&mut document, &["ART_report"], &[&unit], false);
    assert_eq!(covered(&document, "ART_report"), []);
    // Nor does one that points the other way.
    link(&mut document, &[&unit], &["ART_report"], true);
    assert_eq!(covered(&document, "ART_report"), []);
}

#[test]
fn w106_a_dependency_on_several_inputs_keeps_the_others() {
    let mut document = sample();
    let old = input(&mut document, BCU, "4.1");
    let unit = input(&mut document, BCU, "4.2");
    let backup = input(&mut document, "hydraulic-backup", "4.2");
    let made = link(
        &mut document,
        &["ART_report"],
        &[&old, &unit, &backup],
        true,
    );
    set(&mut document, bcu("ART_report", "4.3", false));
    assert_eq!(relationships(&document), [made.as_str()]);
    let mut now = covered(&document, "ART_report");
    now.sort();
    let expected =
        [(BCU, "4.3"), ("hydraulic-backup", "4.2")].map(|(k, v)| (k.to_owned(), v.to_owned()));
    assert_eq!(now, expected);
    set(&mut document, stop("ART_report"));
    assert_eq!(covered(&document, "ART_report"), expected[1..]);
}

#[test]
fn w106_a_dependency_naming_an_input_at_two_versions_goes_whole() {
    let mut document = sample();
    let old = input(&mut document, BCU, "4.1");
    let unit = input(&mut document, BCU, "4.2");
    link(&mut document, &["ART_report"], &[&old, &unit], true);
    set(&mut document, stop("ART_report"));
    assert_eq!(relationships(&document), Vec::<String>::new());
}

#[test]
fn w106_a_dependency_of_several_reports_is_left_by_one() {
    let mut document = sample();
    let unit = input(&mut document, BCU, "4.2");
    let made = link(&mut document, &["ART_report", "ART_audit"], &[&unit], true);
    set(&mut document, bcu("ART_report", "4.3", false));
    assert_eq!(covered(&document, "ART_report"), at("4.3"));
    assert_eq!(covered(&document, "ART_audit"), at("4.2"));
    assert!(relationships(&document).contains(&made));
}

#[test]
fn w106_a_dependency_of_several_reports_on_several_inputs_is_refused() {
    let mut document = sample();
    let unit = input(&mut document, BCU, "4.2");
    let backup = input(&mut document, "hydraulic-backup", "4.2");
    link(
        &mut document,
        &["ART_report", "ART_audit"],
        &[&unit, &backup],
        true,
    );
    assert_eq!(
        refusal(&mut document, stop("ART_report")),
        Refusal::CoverShared
    );
}

#[test]
fn codes() {
    for (refusal, code) in [
        (Refusal::NotReport, "AF-EVID-019"),
        (Refusal::InputKey, "AF-EVID-020"),
        (Refusal::InputName, "AF-EVID-021"),
        (Refusal::InputNamed, "AF-EVID-022"),
        (Refusal::CoverShared, "AF-EVID-023"),
    ] {
        assert_eq!(refusal.code(), code);
    }
}
