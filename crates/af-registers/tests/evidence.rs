//! The evidence register against `testdata/sacm/evidence.sacm.xmi`, and V1 to
//! V4 of `docs/standards/sacm-gsn-mapping.md`: a row is a node drawn as a
//! Solution, counter evidence marked; what it supports and challenges;
//! what it cites; and the location of each Resource it cites, in the
//! language shown, with the others that share it.

use af_gsn::view::view;
use af_registers::evidence::{Cited, Evidence, Location, NodeRef, Target, evidence};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};

fn sample() -> Document {
    let path = format!(
        "{}/../../testdata/sacm/evidence.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    match xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: a strict read refused the sample: {error:?}"),
    }
}

fn rows(language: &str) -> Vec<Evidence> {
    let document = sample();
    let drawn = view(&document, language);
    evidence(&document, &drawn, language)
}

fn row<'a>(rows: &'a [Evidence], id: &str) -> &'a Evidence {
    rows.iter()
        .find(|row| row.id == id)
        .unwrap_or_else(|| panic!("no row {id}"))
}

fn reference(id: &str) -> NodeRef {
    NodeRef {
        id: id.to_owned(),
        identifier: id.to_owned(),
    }
}

fn node(id: &str) -> Target {
    Target::Node(reference(id))
}

fn line(relationship: &str, from: &str, to: Target) -> Target {
    Target::Line {
        relationship: relationship.to_owned(),
        from: reference(from),
        to: Box::new(to),
    }
}

#[test]
fn v1_a_row_is_each_node_drawn_as_a_solution_counter_evidence_included() {
    let found = rows("en");
    let ids: Vec<&str> = found.iter().map(|row| row.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "Sn1", "Sn2", "Sn3", "Sn4", "Sn5", "Sn6", "Sn7", "Sn8", "CE1", "CE2", "CE3", "Sn9"
        ]
    );
    // Not evidence: a reference reached by nothing (R11), a Context, a term
    // context.
    for not in ["X1", "C1", "C2"] {
        assert!(!ids.contains(&not), "{not}");
    }
    assert!(row(&found, "CE1").counter && row(&found, "CE2").counter && row(&found, "CE3").counter);
    assert!(!row(&found, "Sn1").counter);
    let sn1 = row(&found, "Sn1");
    assert_eq!(sn1.identifier, "Sn1");
    assert_eq!(sn1.name.as_deref(), Some("BrakeTestReport"));
    assert_eq!(sn1.statement.as_deref(), Some("Brake test report"));
    assert_eq!(sn1.package.as_deref(), Some("pkg_evidence"));
}

#[test]
fn v2_what_it_supports_and_challenges() {
    let found = rows("en");
    assert_eq!(row(&found, "Sn1").supports, [node("G2")]);
    assert_eq!(row(&found, "Sn3").supports, [node("G2"), node("G3")]);
    assert!(row(&found, "Sn3").challenges.is_empty());
    let ce1 = row(&found, "CE1");
    assert!(ce1.supports.is_empty());
    assert_eq!(ce1.challenges, [node("G1")]);
    // A line: its relationship and its first line, as the arrow points.
    assert_eq!(
        row(&found, "CE2").challenges,
        [line("AE2", "G2", node("Sn2"))]
    );
    // A challenge of that line: a line whose arrow points at a line.
    assert_eq!(
        row(&found, "CE3").challenges,
        [line("K2", "CE2", line("AE2", "G2", node("Sn2")))]
    );
    // By its recorded type, linked to nothing.
    let sn9 = row(&found, "Sn9");
    assert!(sn9.supports.is_empty() && sn9.challenges.is_empty() && !sn9.counter);
}

#[test]
fn v3_what_it_cites_by_class_and_name_and_an_href_as_written() {
    let found = rows("en");
    assert_eq!(
        row(&found, "Sn1").cites,
        [
            Cited {
                id: "ART_report".to_owned(),
                class: Some("Artifact"),
                name: Some("Brake test report, issue 3".to_owned()),
                name_language: None,
            },
            Cited {
                id: "RES_report".to_owned(),
                class: Some("Resource"),
                name: Some("Report file".to_owned()),
                name_language: None,
            },
        ]
    );
    // A Resource with an empty name has none.
    assert_eq!(row(&found, "Sn2").cites[0].name, None);
    // A name that is a term reads as the term (L8).
    assert_eq!(
        row(&found, "CE2").cites[0].name.as_deref(),
        Some("rigs/hil-04")
    );
    // The term's value it reads as is in no language (SACM 2.3 §10.9: a
    // `String`), whatever `lang` the name carries (#1171): "", not none,
    // which a name with no language is, read as English (#1307).
    assert_eq!(
        row(&found, "CE2").cites[0].name_language.as_deref(),
        Some("")
    );
    let sn6 = row(&found, "Sn6");
    assert_eq!(sn6.cites.len(), 2);
    assert_eq!(sn6.hrefs, ["standards.sacm.xmi#iso26262"]);
    assert!(row(&found, "Sn7").cites.is_empty() && row(&found, "Sn7").locations.is_empty());
}

#[test]
fn v4_the_location_of_each_cited_resource_in_the_language_shown() {
    let english = rows("en");
    let location = |rows: &[Evidence], id: &str| -> Vec<String> {
        row(rows, id)
            .locations
            .iter()
            .map(|l| l.text.clone())
            .collect()
    };
    assert_eq!(
        location(&english, "Sn1"),
        ["https://example.org/reports/brake-0412.pdf"]
    );
    assert_eq!(location(&english, "Sn2"), ["reports/hil/run-0412.pdf"]);
    assert_eq!(location(&english, "Sn3"), ["manuals/en/esc-controller.pdf"]);
    assert_eq!(
        location(&rows("ja"), "Sn3"),
        ["manuals/ja/esc-controller.pdf"]
    );
    // In the order cited.
    assert_eq!(
        location(&english, "Sn6"),
        ["safety/fta/esc.fta", "reviews/fta-esc.md"]
    );
    // A location that names a term reads as the term (L8).
    assert_eq!(location(&english, "Sn8"), ["rigs/hil-04"]);
    // An Artifact has no location.
    assert_eq!(row(&english, "CE1").locations, []);
}

#[test]
fn ev8_a_shared_resource_says_which_others_cite_it() {
    let found = rows("en");
    assert_eq!(
        row(&found, "Sn4").locations,
        [Location {
            resource: "RES_shared".to_owned(),
            text: "field/2026/braking-events.csv".to_owned(),
            shared_with: vec!["Sn5".to_owned()],
        }]
    );
    assert_eq!(row(&found, "Sn5").locations[0].shared_with, ["Sn4"]);
    assert!(row(&found, "Sn1").locations[0].shared_with.is_empty());
}

#[test]
fn the_sample_is_valid_sacm() {
    let document = sample();
    let found = sacm::validation::validate(&document);
    let codes: Vec<String> = found
        .iter()
        .map(|d| format!("{} {}", d.code().as_str(), d.template()))
        .collect();
    assert!(codes.is_empty(), "{codes:#?}");
}

#[test]
fn counter_evidence_is_counter_by_the_file_when_its_challenge_is_not_drawn() {
    // CE challenges evidence for a claim in another document: that
    // relationship has no line, so neither has the challenge of it.
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="Safe"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1"><name content="Tests"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1" source="Sn1"><name content="AE1"/><target href="other.sacm.xmi#G9"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="CE">
      <name content="Doubt"/>
      <taggedValue xmi:id="tv"><key><value content="sacm.import.extensionType"/></key><content><value content="{http://acwg.org/3.0/gsn}Solution"/></content></taggedValue>
    </argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="K" source="CE" target="AE1" isCounter="true"><name content="K"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let document = match xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    let drawn = view(&document, "en");
    let found = evidence(&document, &drawn, "en");
    let ce = row(&found, "CE");
    assert!(ce.challenges.is_empty(), "{ce:?}");
    assert!(ce.counter);
}

#[test]
fn a_resource_cited_twice_is_cited_twice_and_has_its_location_once() {
    // libSACM keeps a repeated reference, and validation calls it a defect
    // (SACM-MULT-001), so it is not in the sample.
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="Safe"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1" referencedArtifactElement="R R"><name content="Tests"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1" source="Sn1" target="G1"><name content="AE1"/></argumentElement>
  </argumentPackage>
  <artifactPackage xmi:id="a"><name content="A"/>
    <artifactElement xmi:type="sacm:Resource" xmi:id="R"><name content="Run"/><location xmi:id="l"><value lang="en" content="runs/1.log"/></location></artifactElement>
  </artifactPackage>
</sacm:AssuranceCasePackage>"#;
    let document = match xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    let drawn = view(&document, "en");
    let found = evidence(&document, &drawn, "en");
    let sn1 = row(&found, "Sn1");
    assert_eq!(sn1.cites.len(), 2);
    assert_eq!(sn1.locations.len(), 1, "{:?}", sn1.locations);
    assert!(sn1.locations[0].shared_with.is_empty());
}

#[test]
fn a_resource_cited_by_many_names_the_first_twenty_others() {
    let mut elements = String::from(
        "<argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"G1\"><name content=\"G1\"/></argumentElement>",
    );
    for at in 1..=30 {
        elements.push_str(&format!(
            "<argumentElement xmi:type=\"sacm:ArtifactReference\" xmi:id=\"Sn{at}\" referencedArtifactElement=\"r\"><name content=\"Sn{at}\"/></argumentElement><argumentElement xmi:type=\"sacm:AssertedEvidence\" xmi:id=\"e{at}\" source=\"Sn{at}\" target=\"G1\"/>"
        ));
    }
    let text = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><sacm:AssuranceCasePackage xmlns:sacm=\"http://www.omg.org/spec/SACM/20220301\" xmlns:xmi=\"http://www.omg.org/spec/XMI/20131001\" xmi:id=\"case\"><name content=\"C\"/><argumentPackage xmi:id=\"arg\"><name content=\"A\"/>{elements}</argumentPackage><artifactPackage xmi:id=\"art\"><name content=\"R\"/><artifactElement xmi:type=\"sacm:Resource\" xmi:id=\"r\"><name content=\"R\"/><location><value content=\"r.pdf\"/></location></artifactElement></artifactPackage></sacm:AssuranceCasePackage>"
    );
    let document = xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .expect("the case reads")
    .into_document();
    let drawn = view(&document, "en");
    let found = evidence(&document, &drawn, "en");
    let others: Vec<String> = (2..=21).map(|at| format!("Sn{at}")).collect();
    assert_eq!(row(&found, "Sn1").locations[0].shared_with, others);
}
