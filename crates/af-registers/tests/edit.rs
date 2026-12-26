//! Giving evidence a location, against `testdata/sacm/evidence.sacm.xmi`:
//! W45 and W46 of `docs/standards/sacm-gsn-mapping.md`, and EV7 to EV9 of
//! `docs/roadmap/milestone-3-evidence.md`. Each change is checked to write
//! strictly, read back as made and leave the file valid, and the register
//! to read it back (V4).

use af_gsn::view::view;
use af_registers::edit::{Located, LocationError, Place, Refusal, set_location};
use af_registers::evidence::{Evidence, evidence};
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

/// The document written strictly and read back, checked valid.
fn strict(document: &Document) -> Document {
    let written = xmi::write(document, &WriteOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("a strict write refused it: {error:?}"));
    let back = read(written.as_bytes());
    assert_eq!(sacm::validation::validate(&back), []);
    back
}

/// Sets the location of `evidence`, in `language`, of the `Resource` named.
fn set(
    document: &mut Document,
    evidence: &str,
    resource: Option<&str>,
    text: &str,
    language: &str,
) -> Result<Option<Located>, LocationError> {
    let drawn = view(document, language);
    let place = Place {
        resource,
        new_package_name: "Evidence",
        new_package_language: None,
    };
    set_location(document, &drawn, evidence, place, text, language)
}

fn made(result: Result<Option<Located>, LocationError>) -> Located {
    match result {
        Ok(Some(located)) => located,
        other => panic!("expected a change, got {other:?}"),
    }
}

fn refusal(result: Result<Option<Located>, LocationError>) -> Refusal {
    match result {
        Err(LocationError::Refused(refusal)) => refusal,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

fn row(document: &Document, id: &str, language: &str) -> Evidence {
    let drawn = view(document, language);
    evidence(document, &drawn, language)
        .into_iter()
        .find(|row| row.id == id)
        .unwrap_or_else(|| panic!("no row {id}"))
}

fn locations(document: &Document, id: &str, language: &str) -> Vec<String> {
    row(document, id, language)
        .locations
        .into_iter()
        .map(|location| location.text)
        .collect()
}

#[test]
fn w45_a_location_is_changed_in_its_resource_keeping_its_ids() {
    let mut document = sample();
    let located = made(set(
        &mut document,
        "Sn1",
        Some("RES_report"),
        "  https://example.org/reports/brake-0413.pdf ",
        "en",
    ));
    assert_eq!(located.resource, "RES_report");
    // One element changed, nothing made or removed.
    assert_eq!(located.mutation.changed_ids(), ["RES_report"]);
    assert!(located.mutation.created_ids().is_empty() && located.mutation.deleted_ids().is_empty());
    let back = strict(&document);
    // Held without the space around it; the value keeps its id.
    assert_eq!(
        locations(&back, "Sn1", "en"),
        ["https://example.org/reports/brake-0413.pdf"]
    );
    let resource = back.get("RES_report").expect("kept");
    assert_eq!(
        resource.location_id().map(|id| id.as_str()),
        Some("l_report")
    );
    assert_eq!(
        resource.location_value_ids(),
        [Some(sacm::model::ElementId::from("l_report_en"))]
    );
    // The same again changes nothing.
    assert!(
        set(
            &mut document,
            "Sn1",
            Some("RES_report"),
            "https://example.org/reports/brake-0413.pdf",
            "en"
        )
        .expect("not refused")
        .is_none()
    );
}

#[test]
fn w45_a_location_in_two_languages_changes_in_the_one_shown() {
    let mut document = sample();
    made(set(
        &mut document,
        "Sn3",
        Some("RES_bilingual"),
        "manuals/ja/esc-controller-v2.pdf",
        "ja",
    ));
    let back = strict(&document);
    assert_eq!(
        locations(&back, "Sn3", "ja"),
        ["manuals/ja/esc-controller-v2.pdf"]
    );
    assert_eq!(
        locations(&back, "Sn3", "en"),
        ["manuals/en/esc-controller.pdf"]
    );
}

#[test]
fn ev8_a_shared_resource_changes_for_every_piece_of_evidence_citing_it() {
    let mut document = sample();
    made(set(
        &mut document,
        "Sn4",
        Some("RES_shared"),
        "field/2027/braking-events.csv",
        "en",
    ));
    let back = strict(&document);
    assert_eq!(
        locations(&back, "Sn4", "en"),
        ["field/2027/braking-events.csv"]
    );
    assert_eq!(
        locations(&back, "Sn5", "en"),
        ["field/2027/braking-events.csv"]
    );
}

#[test]
fn w46_clearing_removes_the_value_shown_and_never_the_resource() {
    let mut document = sample();
    // Two languages: the Japanese goes, the English stays.
    made(set(&mut document, "Sn3", Some("RES_bilingual"), "", "ja"));
    // One: the location goes; the Resource stays, cited, with its name.
    let located = made(set(&mut document, "Sn2", Some("RES_relative"), " ", "en"));
    assert!(located.mutation.deleted_ids().is_empty());
    let back = strict(&document);
    let bilingual = back.get("RES_bilingual").expect("kept");
    let values: Vec<_> = bilingual
        .location()
        .expect("kept")
        .values()
        .iter()
        .map(|value| (value.lang(), value.content()))
        .collect();
    assert_eq!(
        values,
        [(Some("en"), Some("manuals/en/esc-controller.pdf"))]
    );
    let relative = back.get("RES_relative").expect("the Resource stays");
    assert_eq!(relative.location(), None);
    assert!(
        back.get("Sn2")
            .expect("kept")
            .references(ReferenceEnd::ReferencedArtifactElement)
            .iter()
            .any(|id| id.as_str() == "RES_relative")
    );
    assert!(locations(&back, "Sn2", "en").is_empty());
    // Nothing left to clear: nothing changes.
    assert!(
        set(&mut document, "Sn2", Some("RES_relative"), "", "en")
            .expect("not refused")
            .is_none()
    );
}

#[test]
fn w45_a_first_location_is_a_new_resource_the_evidence_cites() {
    let mut document = sample();
    let located = made(set(
        &mut document,
        "Sn7",
        None,
        " reviews/judgement.md ",
        "en",
    ));
    let back = strict(&document);
    let resource = back.get(located.resource.as_str()).expect("made");
    assert_eq!(resource.kind(), ElementKind::Resource);
    // No name (W12), in the file's one ArtifactPackage, the text tagged as a
    // text first written.
    assert!(
        resource
            .name()
            .and_then(|name| name.content())
            .unwrap_or_default()
            .is_empty()
    );
    assert_eq!(
        resource
            .parent()
            .map(|parent| parent.id().as_str().to_owned()),
        Some("arp_evidence".to_owned())
    );
    let value = &resource.location().expect("given").values()[0];
    assert_eq!(
        (value.lang(), value.content()),
        (Some("en"), Some("reviews/judgement.md"))
    );
    // The register reads it back.
    assert_eq!(locations(&back, "Sn7", "en"), ["reviews/judgement.md"]);
    let sn7 = row(&back, "Sn7", "en");
    assert_eq!(sn7.cites.len(), 1);
    assert_eq!(sn7.cites[0].class, Some("Resource"));
    // An empty first location makes nothing.
    assert!(
        set(&mut document, "Sn9", None, "  ", "en")
            .expect("not refused")
            .is_none()
    );
}

#[test]
fn w45_a_first_location_keeps_what_the_evidence_cites_already() {
    let mut document = sample();
    // CE1 cites an Artifact and no Resource: the Resource is cited after it.
    let located = made(set(&mut document, "CE1", None, "audits/2026-03.pdf", "en"));
    let back = strict(&document);
    let cited: Vec<String> = back
        .get("CE1")
        .expect("kept")
        .references(ReferenceEnd::ReferencedArtifactElement)
        .iter()
        .map(|id| id.as_str().to_owned())
        .collect();
    assert_eq!(cited, ["ART_audit".to_owned(), located.resource]);
    assert_eq!(locations(&back, "CE1", "en"), ["audits/2026-03.pdf"]);
}

const TWO_PACKAGES: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="Safe"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1" referencedArtifactElement="ART"><name content="Tests"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1" source="Sn1" target="G1"><name content="AE1"/></argumentElement>
  </argumentPackage>
  <artifactPackage xmi:id="first"><name content="First"/></artifactPackage>
  <artifactPackage xmi:id="second"><name content="Second"/>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="ART"><name content="Test report"/></artifactElement>
  </artifactPackage>
</sacm:AssuranceCasePackage>"#;

#[test]
fn w45_a_new_resource_goes_beside_the_first_artifact_cited() {
    let mut document = read(TWO_PACKAGES.as_bytes());
    let located = made(set(&mut document, "Sn1", None, "tests/run.log", "en"));
    let back = strict(&document);
    let parent = back
        .get(located.resource.as_str())
        .and_then(|resource| resource.parent())
        .map(|parent| parent.id().as_str().to_owned());
    assert_eq!(parent.as_deref(), Some("second"));
}

#[test]
fn w45_a_file_with_no_artifact_package_gets_one_named_as_the_interface_says() {
    let text = TWO_PACKAGES
        .replace(r#"referencedArtifactElement="ART""#, "")
        .replace(
            r#"  <artifactPackage xmi:id="first"><name content="First"/></artifactPackage>
"#,
            "",
        )
        .replace(
            r#"  <artifactPackage xmi:id="second"><name content="Second"/>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="ART"><name content="Test report"/></artifactElement>
  </artifactPackage>
"#,
            "",
        );
    let mut document = read(text.as_bytes());
    assert!(
        document
            .elements()
            .all(|element| element.kind() != ElementKind::ArtifactPackage),
        "setup"
    );
    let located = made(set(&mut document, "Sn1", None, "tests/run.log", "en"));
    let back = strict(&document);
    let package = back
        .get(located.resource.as_str())
        .and_then(|resource| resource.parent())
        .expect("in a package");
    assert_eq!(package.kind(), ElementKind::ArtifactPackage);
    assert_eq!(
        package.name().and_then(|name| name.content()),
        Some("Evidence")
    );
    assert_eq!(
        package
            .parent()
            .map(|case| case.id().as_str().to_owned())
            .as_deref(),
        Some("case")
    );
    assert_eq!(locations(&back, "Sn1", "en"), ["tests/run.log"]);
}

#[test]
fn af_evid_001_only_a_solution_has_a_location() {
    let mut document = sample();
    // A Goal, a Context, a term context, a reference linked to nothing (R11),
    // an Artifact and an id of nothing.
    for id in ["G1", "C1", "C2", "X1", "ART_report", "nothing"] {
        assert_eq!(
            refusal(set(&mut document, id, None, "a.pdf", "en")),
            Refusal::NotEvidence,
            "{id}"
        );
    }
}

#[test]
fn af_evid_002_a_resource_the_evidence_does_not_cite_is_not_changed() {
    let mut document = sample();
    assert_eq!(
        refusal(set(&mut document, "Sn1", Some("RES_shared"), "a.pdf", "en")),
        Refusal::NotCited
    );
    // Cited, but not a Resource.
    assert_eq!(
        refusal(set(&mut document, "Sn1", Some("ART_report"), "a.pdf", "en")),
        Refusal::NotCited
    );
}

#[test]
fn af_evid_003_a_location_that_is_a_term_is_not_changed_as_text() {
    let mut document = sample();
    assert_eq!(
        refusal(set(
            &mut document,
            "Sn8",
            Some("RES_rig"),
            "rigs/hil-05",
            "en"
        )),
        Refusal::IsExpression
    );
    assert_eq!(
        refusal(set(&mut document, "Sn8", Some("RES_rig"), "", "en")),
        Refusal::IsExpression
    );
}

#[test]
fn af_evid_004_with_several_resources_cited_one_is_named() {
    let mut document = sample();
    assert_eq!(
        refusal(set(&mut document, "Sn6", None, "a.pdf", "en")),
        Refusal::ChooseResource
    );
}

#[test]
fn w45_with_none_named_the_one_resource_cited_is_the_one_changed() {
    let mut document = sample();
    // Cleared, RES_relative is cited still, with no location: a location
    // given with none named goes back into it, and nothing is made.
    made(set(&mut document, "Sn2", Some("RES_relative"), "", "en"));
    let located = made(set(
        &mut document,
        "Sn2",
        None,
        "reports/hil/run-0413.pdf",
        "en",
    ));
    assert_eq!(located.resource, "RES_relative");
    assert!(located.mutation.created_ids().is_empty());
    let back = strict(&document);
    assert_eq!(locations(&back, "Sn2", "en"), ["reports/hil/run-0413.pdf"]);
}

/// A Solution citing one Resource whose location is `values`.
fn located(values: &str) -> Document {
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="Safe"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1" referencedArtifactElement="R"><name content="Tests"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1" source="Sn1" target="G1"><name content="AE1"/></argumentElement>
  </argumentPackage>
  <artifactPackage xmi:id="a"><name content="A"/>
    <artifactElement xmi:type="sacm:Resource" xmi:id="R"><name content="Run"/><location xmi:id="l">{values}</location></artifactElement>
  </artifactPackage>
</sacm:AssuranceCasePackage>"#
    );
    read(text.as_bytes())
}

fn values(document: &Document) -> Vec<(Option<String>, String, Option<String>)> {
    let resource = document.get("R").expect("kept");
    let ids = resource.location_value_ids().to_vec();
    resource
        .location()
        .map(|location| location.values().to_vec())
        .unwrap_or_default()
        .into_iter()
        .zip(ids)
        .map(|(value, id)| {
            (
                value.lang().map(str::to_owned),
                value.content().unwrap_or_default().to_owned(),
                id.map(|id| id.as_str().to_owned()),
            )
        })
        .collect()
}

#[test]
fn w46_a_clear_that_would_move_an_id_empties_the_value_where_it_is() {
    // libSACM keeps a location's value ids by position: removing the first
    // value would give its id to the second.
    let mut document = located(
        r#"<value xmi:id="v_en" lang="en" content="runs/en.log"/><value xmi:id="v_ja" lang="ja" content="runs/ja.log"/>"#,
    );
    made(set(&mut document, "Sn1", Some("R"), "", "en"));
    let back = strict(&document);
    let some = |text: &str| Some(text.to_owned());
    assert_eq!(
        values(&back),
        [
            (some("en"), String::new(), some("v_en")),
            (some("ja"), "runs/ja.log".to_owned(), some("v_ja")),
        ]
    );
    // What is shown in English is now the Japanese value (T3), but a clear
    // in English clears only the English (LG1): nothing is left to clear.
    assert_eq!(locations(&back, "Sn1", "en"), ["runs/ja.log"]);
    assert!(
        set(&mut document, "Sn1", Some("R"), "", "en")
            .expect("not refused")
            .is_none()
    );
    // Cleared in Japanese, nothing reads, so the location goes.
    made(set(&mut document, "Sn1", Some("R"), "", "ja"));
    assert_eq!(strict(&document).get("R").and_then(|r| r.location()), None);
    // Nothing left to clear.
    assert!(
        set(&mut document, "Sn1", Some("R"), "", "ja")
            .expect("not refused")
            .is_none()
    );
}

/// LG1 for a location, a `MultiLangString` (SACM 2.3 §12.10): written in
/// a language it does not hold, a value is added and the English kept; a
/// new location is tagged with the language it is written in.
#[test]
fn lg1_a_location_in_a_language_it_does_not_hold_is_added_beside() {
    let mut document = located(r#"<value lang="en" content="runs/en.log"/>"#);
    made(set(&mut document, "Sn1", Some("R"), "runs/ja.log", "ja"));
    let back = strict(&document);
    assert_eq!(
        values(&back),
        [
            (Some("en".to_owned()), "runs/en.log".to_owned(), None),
            (Some("ja".to_owned()), "runs/ja.log".to_owned(), None),
        ]
    );
    assert_eq!(locations(&back, "Sn1", "en"), ["runs/en.log"]);
    assert_eq!(locations(&back, "Sn1", "ja"), ["runs/ja.log"]);
}

#[test]
fn w46_a_clear_that_moves_no_id_removes_the_value() {
    let mut document = located(
        r#"<value lang="en" content="runs/en.log"/><value lang="ja" content="runs/ja.log"/>"#,
    );
    made(set(&mut document, "Sn1", Some("R"), "", "en"));
    let back = strict(&document);
    assert_eq!(
        values(&back),
        [(Some("ja".to_owned()), "runs/ja.log".to_owned(), None)]
    );
}

#[test]
fn w46_a_clear_leaving_no_value_that_reads_removes_the_location() {
    let mut document =
        located(r#"<value lang="en" content="runs/en.log"/><value lang="ja" content=""/>"#);
    made(set(&mut document, "Sn1", Some("R"), "", "en"));
    let back = strict(&document);
    assert_eq!(back.get("R").and_then(|resource| resource.location()), None);
}

#[test]
fn a_refused_location_changes_nothing_and_a_character_a_file_cannot_hold_is_refused() {
    let mut document = sample();
    let before = document.clone();
    let result = set(&mut document, "Sn1", Some("RES_report"), "a\u{FFFF}b", "en");
    match result {
        Err(LocationError::Edit(error)) => assert!(
            matches!(
                error.error(),
                sacm::edit::EditError::UnrepresentableCharacter { .. }
            ),
            "{error:?}"
        ),
        other => panic!("expected libSACM's refusal, got {other:?}"),
    }
    let result = set(&mut document, "Sn7", None, "a\u{FFFF}b", "en");
    assert!(matches!(result, Err(LocationError::Edit(_))), "{result:?}");
    assert!(document == before, "the document changed");
}

#[test]
fn af_evid_005_a_value_something_refers_to_is_not_removed() {
    // Another reference cites the value itself: removing the location would
    // free an id the file names, which libSACM refuses.
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="Safe"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1" referencedArtifactElement="R"><name content="Tests"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1" source="Sn1" target="G1"><name content="AE1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Other" referencedArtifactElement="v_en"><name content="Other"/></argumentElement>
  </argumentPackage>
  <artifactPackage xmi:id="a"><name content="A"/>
    <artifactElement xmi:type="sacm:Resource" xmi:id="R"><name content="Run"/><location xmi:id="l"><value xmi:id="v_en" lang="en" content="runs/en.log"/></location></artifactElement>
  </artifactPackage>
</sacm:AssuranceCasePackage>"#;
    let document = match xmi::read(text.as_bytes(), &ReadOptions::default()) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    let mut document = document;
    let before = document.clone();
    assert_eq!(
        refusal(set(&mut document, "Sn1", Some("R"), "", "en")),
        Refusal::Referred
    );
    assert!(document == before, "the document changed");
}

/// A reference naming one `Resource` twice cites one (#1772).
#[test]
fn w45_a_resource_named_twice_is_the_only_one_cited() {
    let path = format!(
        "{}/../../testdata/sacm/evidence.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {error}"));
    let at = text.find(r#"xmi:id="Sn1""#).expect("setup: Sn1");
    let from = at + text[at..].find("RES_report").expect("setup: its Resource");
    let text = format!("{}RES_report {}", &text[..from], &text[from..]);
    let mut document = xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"))
    .into_document();
    let located = made(set(&mut document, "Sn1", None, "b.pdf", "en"));
    assert_eq!(located.resource, "RES_report");
}

/// A location shown from `en-GB` beside an empty `en` is cleared (#1772).
#[test]
fn w46_a_location_shown_from_a_regional_tag_is_cleared() {
    let mut document = sample();
    let values: sacm::model::MultiLangString = [
        sacm::model::LangString::new("").with_lang("en"),
        sacm::model::LangString::new("a.pdf").with_lang("en-GB"),
        sacm::model::LangString::new("ja.pdf").with_lang("ja"),
    ]
    .into_iter()
    .collect();
    sacm::edit::apply(
        &mut document,
        sacm::edit::SetLocation::new("RES_report", values),
    )
    .unwrap_or_else(|error| panic!("setup: {error}"));
    assert_eq!(locations(&document, "Sn1", "en"), ["a.pdf"]);
    made(set(&mut document, "Sn1", Some("RES_report"), "", "en"));
    assert_eq!(locations(&document, "Sn1", "en"), ["ja.pdf"]);
}
