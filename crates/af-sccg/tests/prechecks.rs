//! SCCG 0.12.2's pre-checks (SG6, SG7; V15 to V19 and V36 of the mapping record)
//! against `testdata/sacm/prechecks.sacm.xmi`: each fires where its
//! `fires_when` says, and stays silent where it does not.

use af_gsn::view::view;
use af_sccg::built_in;
use af_sccg::prechecks::{Candidate, EVIDENCE_TRACE, RESTATED, prechecks};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};

fn sample() -> Document {
    let path = format!(
        "{}/../../testdata/sacm/prechecks.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    match xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => {
            assert!(
                output.diagnostics().is_empty(),
                "{:?}",
                output.diagnostics()
            );
            output.into_document()
        }
        Err(error) => panic!("setup: {error:?}"),
    }
}

fn found(language: &str) -> Vec<Candidate> {
    let document = sample();
    let catalogue = built_in().unwrap_or_else(|error| panic!("{error:?}"));
    prechecks(&document, &view(&document, language), catalogue)
}

/// The candidates as check, node and the guideline it relates to, sorted.
fn summary(found: &[Candidate]) -> Vec<(String, String, String)> {
    let mut rows: Vec<(String, String, String)> = found
        .iter()
        .map(|candidate| {
            (
                candidate.check.to_owned(),
                candidate.element.clone(),
                candidate.guideline.clone(),
            )
        })
        .collect();
    rows.sort();
    rows
}

fn row(check: &str, element: &str, guideline: &str) -> (String, String, String) {
    (check.to_owned(), element.to_owned(), guideline.to_owned())
}

#[test]
fn the_sample_is_valid_sacm() {
    assert_eq!(sacm::validation::validate(&sample()), []);
}

#[test]
fn each_check_fires_where_it_says_and_nowhere_else() {
    assert_eq!(
        summary(&found("en")),
        [
            // Sn2: a whole report, nothing controlled.
            row("check-evidence-citation-precision", "Sn2", "EV.4"),
            // Sn5: "Engineering judgement", citing nothing. SCCG 0.12.0
            // takes it to name an artifact, with nothing precise and
            // nothing controlled.
            row("check-evidence-citation-precision", "Sn5", "EV.4"),
            row("check-evidence-control-attributes", "Sn2", "EV.7"),
            row("check-evidence-control-attributes", "Sn5", "EV.7"),
            // Sn3: a live wiki page.
            row("check-evidence-state-fixed", "Sn3", "EV.8"),
            // G3: nothing below it, not undeveloped.
            row("check-evidence-trace", "G3", "EV.1"),
            // G2: supported directly by the claim G4.
            row("check-explicit-strategy", "G2", "AR.2"),
        ]
    );
}

#[test]
fn ev7_names_every_field_missing() {
    let found = found("en");
    let ev7 = found
        .iter()
        .find(|candidate| candidate.check == "check-evidence-control-attributes");
    assert_eq!(
        ev7.map(|candidate| candidate.missing.clone()),
        Some(vec!["owner", "version", "status", "date", "location"])
    );
}

#[test]
fn the_result_is_the_same_in_either_language() {
    assert_eq!(found("en"), found("ja"));
}

fn parse(text: &str) -> Document {
    match xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    }
}

fn candidates(document: &Document) -> Vec<(String, String)> {
    let catalogue = built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let mut rows: Vec<(String, String)> = prechecks(document, &view(document, "en"), catalogue)
        .into_iter()
        .map(|candidate| (candidate.check.to_owned(), candidate.element))
        .collect();
    rows.sort();
    rows
}

#[test]
fn a_claim_supported_by_a_node_drawn_neutral_is_no_ev1_candidate() {
    // G2 is cited (drawn neutral): its kind is not known, so G1 may have
    // evidence below it. G3, supported by nothing, has none.
    let document = parse(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2" assertionDeclaration="asCited"><name content="G2"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G3"><name content="G3"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2" target="G1"><name content="I1"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#,
    );
    let found = candidates(&document);
    assert!(
        !found.contains(&("check-evidence-trace".to_owned(), "G1".to_owned())),
        "{found:?}"
    );
    assert!(
        found.contains(&("check-evidence-trace".to_owned(), "G3".to_owned())),
        "{found:?}"
    );
}

#[test]
fn a_claim_whose_evidence_line_is_defeated_is_an_ev1_candidate() {
    // G1's evidence line is defeated (DF4): drawn as support with the
    // cross, it reaches no evidence. G2's is live.
    let document = parse(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1"><name content="Sn1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn2"><name content="Sn2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E1" source="Sn1" target="G1" assertionDeclaration="defeated"><name content="E1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E2" source="Sn2" target="G2"><name content="E2"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#,
    );
    let found = candidates(&document);
    assert!(
        found.contains(&("check-evidence-trace".to_owned(), "G1".to_owned())),
        "{found:?}"
    );
    assert!(
        !found.contains(&("check-evidence-trace".to_owned(), "G2".to_owned())),
        "{found:?}"
    );
}

#[test]
fn a_name_that_is_the_identifier_is_not_read_for_markers() {
    // "Current" in the identifier is no mutable source: read, it would
    // fire EV.8, which nothing else here does (precise, located, no
    // mutable source in its statement).
    let document = parse(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn_Current_Results" referencedArtifactElement="R1">
      <name content="Sn_Current_Results"/>
      <description xmi:id="d"><content><value lang="en" content="See test report TR-3, table 4."/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1" source="Sn_Current_Results" target="G1"><name content="AE1"/></argumentElement>
  </argumentPackage>
  <artifactPackage xmi:id="ap"><name content="Artifacts"/>
    <artifactElement xmi:type="sacm:Resource" xmi:id="R1"><name content="Report file"/><location xmi:id="l"><value lang="en" content="reports/tr-3.pdf"/></location></artifactElement>
  </artifactPackage>
</sacm:AssuranceCasePackage>"#,
    );
    assert_eq!(candidates(&document), []);
}

#[test]
fn evidence_beside_a_sub_claim_does_not_silence_ar2() {
    // SCCG 0.11.0 (V15): G1 is supported by the sub-claims G2 and G3 and by
    // the Solution Sn1 directly, with no strategy between, so AR.2 fires on
    // it. G2, supported by evidence alone, does not fire.
    let document = parse(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G3"><name content="G3"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1"><name content="Sn1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn2"><name content="Sn2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2" target="G1"><name content="I1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E1" source="Sn1" target="G1"><name content="E1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E2" source="Sn2" target="G2"><name content="E2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I2" source="G3" target="G1"><name content="I2"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#,
    );
    let found: Vec<(String, String)> = candidates(&document)
        .into_iter()
        .filter(|(check, _)| check == "check-explicit-strategy")
        .collect();
    assert!(
        found.contains(&("check-explicit-strategy".to_owned(), "G1".to_owned())),
        "{found:?}"
    );
    assert!(
        !found.contains(&("check-explicit-strategy".to_owned(), "G2".to_owned())),
        "{found:?}"
    );
}

/// One Solution per location, its statement holding no marker, under one
/// claim; and the Solutions EV.4 fires on.
fn ev4_on(locations: &[&str]) -> Vec<String> {
    on("check-evidence-citation-precision", locations)
}

/// The Solutions of `ev4_on` that `wanted` fires on.
fn on(wanted: &str, locations: &[&str]) -> Vec<String> {
    let mut nodes = String::new();
    let mut resources = String::new();
    let mut sources = Vec::new();
    for (at, location) in locations.iter().enumerate() {
        let n = at + 1;
        nodes.push_str(&format!(
            r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn{n}" referencedArtifactElement="R{n}"><name content="Sn{n}"/><description xmi:id="d{n}"><content><value lang="en" content="Malformed input is refused."/></content></description></argumentElement>
"#
        ));
        resources.push_str(&format!(
            r#"<artifactElement xmi:type="sacm:Resource" xmi:id="R{n}"><name content="Work product"/><location xmi:id="l{n}"><value lang="en" content="{location}"/></location></artifactElement>
"#
        ));
        sources.push(format!("Sn{n}"));
    }
    let document = parse(&format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    {nodes}
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1" source="{}" target="G1"><name content="AE1"/></argumentElement>
  </argumentPackage>
  <artifactPackage xmi:id="ap"><name content="Artifacts"/>
    {resources}
  </artifactPackage>
</sacm:AssuranceCasePackage>"#,
        sources.join(" ")
    ));
    candidates(&document)
        .into_iter()
        .filter(|(check, _)| check == wanted)
        .map(|(_, element)| element)
        .collect()
}

#[test]
fn a_source_test_or_data_file_in_a_folder_is_precise_for_ev4() {
    // V17, issue #1033: a test, a source file or a dataset, located by its
    // path inside a folder or a repository, is the portion of it that
    // supports the claim (EV.4's "artifact portion"), so its statement
    // need not say more. Each of these is silent.
    let precise = [
        "crates/sacm/tests/w3c_xml_conformance.rs",
        "https://github.com/lasrod/libSACM/blob/v0.9.0/crates/sacm/tests/serde.rs",
        "data/runs/braking-2026-11.csv",
        "C:\\cases\\tests\\core.c",
        "./xtask/tests/workflows.rs?plain=1",
        "src/brake/Main.java",
        "(crates/sacm/tests/serde.rs).",
        // SCCG 0.12.0 reads the location as a path with or without a
        // separator: a bare file name is a file too.
        "w3c_xml_conformance.rs",
        "./w3c_xml_conformance.rs",
        "~/w3c_xml_conformance.rs",
    ];
    assert_eq!(ev4_on(&precise), Vec::<String>::new());
}

/// Each location's Solution is a candidate.
fn all_fire(locations: &[&str]) {
    let mut each: Vec<String> = (1..=locations.len()).map(|n| format!("Sn{n}")).collect();
    each.sort();
    assert_eq!(ev4_on(locations), each, "{locations:?}");
}

#[test]
fn a_file_that_is_not_a_document_is_precise_for_ev4() {
    // SCCG 0.12.0 (V17, D5 of the SCCG 0.12 plan, replacing #1033's list of
    // portions): any file is the supporting portion but a document, one of
    // the eleven extensions EV.4 names. A page a server makes, an office
    // file of another format, an archive and a repository are files, so
    // each is silent.
    let precise = [
        "intranet/reports/braking.aspx",
        "wiki/pages/view.php",
        "app/results/run.jsp",
        "docs/index.shtml",
        "results/runs.xlsm",
        "docs/plan.docm",
        "docs/architecture.vsdx",
        "docs/report.xps",
        "archive/page.mht",
        "slides/review.key",
        "results/runs.xlsx",
        "https://github.com/x/y.git",
        "releases/v1/evidence-bundle.zip",
        "releases/v1/evidence.tar.gz",
    ];
    assert_eq!(ev4_on(&precise), Vec::<String>::new());
}

#[test]
fn a_name_with_no_files_extension_is_no_file_for_ev4() {
    // SCCG 0.12.0 (V17): a file's extension, as EV.10 defines a path, is a
    // letter and up to four further letters or digits. Longer or starting
    // with a digit, the name is no file's, so it cites nothing precise.
    all_fire(&[
        "releases/v1/evidence.7z",
        "features/braking.feature",
        "data/runs/2026-11.parquet",
    ]);
}

#[test]
fn an_address_with_a_space_in_its_path_is_no_one_file_for_ev4() {
    // V17, issue #1033: a location that starts as an address and goes on
    // in prose names more than one file, or none alone.
    all_fire(&[
        "./reports/vr-04.pdf, tests/core.rs",
        "https://example.org/reports/vr-04.pdf and tests/core.rs",
        "C:\\cases\\vr-04.pdf; C:\\cases\\tests\\core.rs",
        "C:\\cases\\report.pdf see tests\\core.rs",
        "./reports/ tests/core.rs",
        "/home/me/cases /srv/tests/core.rs",
        "/home/me/cases ./srv/tests/core.rs",
        "/home/me/cases ../srv/tests/core.rs",
        "/home/me/cases ~/srv/tests/core.rs",
        "./a/x\n./b/core.rs",
        // A URL holds no space: what follows one is prose or another path.
        "https://example.org/reports and tests/core.rs",
        "My Cases\\tests\\core.rs",
        "C:\\My Cases\\tests\\core.rs and the fuzz targets",
    ]);
}

#[test]
fn a_path_with_a_space_in_a_folder_name_is_one_file_for_ev4() {
    // V17, issue #1073: a path that starts as one (a drive, a root or
    // `./`) and has a space only inside a folder's name still names one
    // source, test or data file. Each is silent.
    let precise = [
        "C:\\My Cases\\tests\\core.rs",
        "/home/me/My Cases/tests/core.rs",
        "./Braking Runs/2026-11/runs.csv",
        "(C:\\My Cases\\tests\\core.rs).",
    ];
    assert_eq!(ev4_on(&precise), Vec::<String>::new());
}

#[test]
fn a_document_or_a_folder_is_a_whole_for_ev4() {
    // SCCG 0.12.0 (V17): a document's path alone cites the whole of it; a
    // folder, a page with no file name and a path in prose name no one
    // file. Each fires.
    let whole = [
        "reports/vr-04.pdf",
        "docs/threat-model.md",
        "docs/security/report.HTML",
        "crates/sacm/tests/",
        "https://wiki.example.org/braking",
        "the fuzz targets and crates/sacm/tests/serde.rs",
    ];
    all_fire(&whole);
}

#[test]
fn a_location_with_a_fragment_is_precise_for_ev4() {
    // V17: Sn1 cites a line of a file, which says where in it; Sn2 a whole
    // report, which does not. Neither text holds a marker.
    let document = parse(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1" referencedArtifactElement="R1">
      <name content="Sn1"/>
      <description xmi:id="d1"><content><value lang="en" content="Deeply nested files are refused, rev B."/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn2" referencedArtifactElement="R2">
      <name content="Sn2"/>
      <description xmi:id="d2"><content><value lang="en" content="Deeply nested files are refused, rev B."/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1" source="Sn1 Sn2" target="G1"><name content="AE1"/></argumentElement>
  </argumentPackage>
  <artifactPackage xmi:id="ap"><name content="Artifacts"/>
    <artifactElement xmi:type="sacm:Resource" xmi:id="R1"><name content="Test"/><location xmi:id="l1"><value lang="en" content="crates/af-api/tests/core.rs#L217"/></location></artifactElement>
    <artifactElement xmi:type="sacm:Resource" xmi:id="R2"><name content="Tests"/><location xmi:id="l2"><value lang="en" content="reports/core-tests.pdf"/></location></artifactElement>
  </artifactPackage>
</sacm:AssuranceCasePackage>"#,
    );
    let found: Vec<(String, String)> = candidates(&document)
        .into_iter()
        .filter(|(check, _)| check == "check-evidence-citation-precision")
        .collect();
    assert_eq!(
        found,
        [(
            "check-evidence-citation-precision".to_owned(),
            "Sn2".to_owned()
        )]
    );
}

#[test]
fn an_href_fragment_or_one_precise_location_of_two_is_not_precise_for_ev4() {
    // V17: Sn1 cites an element of another file, whose fragment names the
    // element, not a part of it. Sn2 cites a line of one file and the whole
    // of another. Sn3 cites an Artifact and its Resource at a line: the
    // Artifact has no location to be precise or not.
    let document = parse(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1">
      <name content="Sn1"/>
      <description xmi:id="d1"><content><value lang="en" content="Supplier report, rev B."/></content></description>
      <referencedArtifactElement href="supplier.sacm.xmi#report"/>
    </argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn2" referencedArtifactElement="R1 R2">
      <name content="Sn2"/>
      <description xmi:id="d2"><content><value lang="en" content="Nested files are refused, rev B."/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn3" referencedArtifactElement="A1 R1">
      <name content="Sn3"/>
      <description xmi:id="d3"><content><value lang="en" content="Nested files are refused."/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1" source="Sn1 Sn2 Sn3" target="G1"><name content="AE1"/></argumentElement>
  </argumentPackage>
  <artifactPackage xmi:id="ap"><name content="Artifacts"/>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A1" version="B"><name content="Core tests"/></artifactElement>
    <artifactElement xmi:type="sacm:Resource" xmi:id="R1"><name content="Test"/><location xmi:id="l1"><value lang="en" content="crates/af-api/tests/core.rs#L217"/></location></artifactElement>
    <artifactElement xmi:type="sacm:Resource" xmi:id="R2"><name content="Report"/><location xmi:id="l2"><value lang="en" content="reports/vr-04.pdf"/></location></artifactElement>
  </artifactPackage>
</sacm:AssuranceCasePackage>"#,
    );
    let found: Vec<String> = candidates(&document)
        .into_iter()
        .filter(|(check, _)| check == "check-evidence-citation-precision")
        .map(|(_, element)| element)
        .collect();
    assert_eq!(found, ["Sn1", "Sn2"]);
}

#[test]
fn a_marker_inside_a_locations_path_is_no_word_of_it() {
    // Issue #925 (V17): Sn1's test is named after a page, and Sn2's file is
    // page.rs; neither cites a live page, so no EV.8. Sn3's report is named
    // after a table, and says nowhere where in it: EV.4. Sn4 cites a wiki
    // by its host, a whole part of the URL, which is read: EV.8. Sn5 cites
    // the same wiki at a revision, in the URL's query: no EV.8. None of
    // their statements holds a marker.
    let document = parse(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1" referencedArtifactElement="R1">
      <name content="Sn1"/>
      <description xmi:id="d1"><content><value lang="en" content="The test that reads every Tauri command and the types of its parameters, and refuses a path among them."/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn2" referencedArtifactElement="R2">
      <name content="Sn2"/>
      <description xmi:id="d2"><content><value lang="en" content="The export tests."/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn3" referencedArtifactElement="R3">
      <name content="Sn3"/>
      <description xmi:id="d3"><content><value lang="en" content="The contract tests."/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn4" referencedArtifactElement="R4">
      <name content="Sn4"/>
      <description xmi:id="d4"><content><value lang="en" content="The braking verification, section 2."/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn5" referencedArtifactElement="R5">
      <name content="Sn5"/>
      <description xmi:id="d5"><content><value lang="en" content="The braking verification, section 2."/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1" source="Sn1 Sn2 Sn3 Sn4 Sn5" target="G1"><name content="AE1"/></argumentElement>
  </argumentPackage>
  <artifactPackage xmi:id="ap"><name content="Artifacts"/>
    <artifactElement xmi:type="sacm:Resource" xmi:id="R1"><name content="Test"/><location xmi:id="l1"><value lang="en" content="crates/af-desktop/tests/commands.rs#no_command_takes_a_path_from_the_page"/></location></artifactElement>
    <artifactElement xmi:type="sacm:Resource" xmi:id="R2"><name content="Tests"/><location xmi:id="l2"><value lang="en" content="crates/af-export/tests/page.rs#L12"/></location></artifactElement>
    <artifactElement xmi:type="sacm:Resource" xmi:id="R3"><name content="Tests"/><location xmi:id="l3"><value lang="en" content="crates/x/docs/contract_table.pdf"/></location></artifactElement>
    <artifactElement xmi:type="sacm:Resource" xmi:id="R4"><name content="Plan"/><location xmi:id="l4"><value lang="en" content="https://wiki.example.org/braking"/></location></artifactElement>
    <artifactElement xmi:type="sacm:Resource" xmi:id="R5"><name content="Plan"/><location xmi:id="l5"><value lang="en" content="https://wiki.example.org/pages/viewpage.action?pageId=12&amp;revision=7"/></location></artifactElement>
  </artifactPackage>
</sacm:AssuranceCasePackage>"#,
    );
    assert_eq!(
        candidates(&document),
        [
            (
                "check-evidence-citation-precision".to_owned(),
                "Sn3".to_owned()
            ),
            ("check-evidence-state-fixed".to_owned(), "Sn4".to_owned()),
        ]
    );
}

/// SCCG 0.18.0's Japanese terms are read in a location as the English ones
/// are (V17, V19): in its prose as in a statement, in a path or URL only as a
/// whole part, and for a mutable source in no fragment and no query's key.
#[test]
fn issue_2006_a_japanese_term_in_a_location_is_read_as_an_english_one() {
    let ev4 = [
        ("reports/dataset-description.pdf", true),
        ("reports/データセット説明書.pdf", true),
        ("reports/dataset/v.pdf", false),
        ("reports/データセット/v.pdf", false),
        ("試験報告書 第4節", false),
        ("試験報告書 表A", false),
        ("試験報告書", true),
    ];
    let ev8 = [
        ("reports/spec-v.pdf#current", false),
        ("reports/spec-v.pdf#最新", false),
        ("reports/最新/spec-v.pdf", true),
        ("https://example.org/spec?state=最新", true),
        ("https://example.org/spec?最新=1", false),
        ("reports/list?最新=1", false),
        // A sound mark written as a character of its own.
        ("reports/list?か\u{3099}最新=1", false),
        ("reports/list?state=最新", true),
        ("reports/最新版一覧.pdf", false),
        ("最新の仕様書", true),
    ];
    for (check, cases) in [
        ("check-evidence-citation-precision", &ev4[..]),
        ("check-evidence-state-fixed", &ev8[..]),
    ] {
        for &(location, fires) in cases {
            assert_eq!(
                !on(check, &[location]).is_empty(),
                fires,
                "{check}: {location}"
            );
        }
    }
}

#[test]
fn mx20_no_pre_check_runs_at_an_away_element_but_the_cited_module_is_checked() {
    // An away element has no role (MX20), so no pre-check: what it cites is
    // checked where it is.
    let path = format!(
        "{}/../../testdata/sacm/modular.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let document = xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("setup: {error:?}"))
        .into_document();
    let shown = view(&document, "en");
    let away: Vec<&str> = shown
        .nodes
        .iter()
        .filter(|node| node.away.is_some())
        .map(|node| node.id.as_str())
        .collect();
    assert_eq!(away.len(), 10, "setup");
    let catalogue = built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let found = prechecks(&document, &shown, catalogue);
    for candidate in &found {
        assert!(!away.contains(&candidate.element.as_str()), "{candidate:?}");
    }
    // The braking module's goal, supported directly by a sub-claim: AR.2.
    // The checks ran over this case and found something, only not at an
    // away element.
    assert!(
        found.iter().any(|candidate| candidate.element == "BG1"),
        "{found:?}"
    );
}

/// Two modules: `a` holds a goal `top` supported by an away goal citing
/// `g` of module `b`, which holds `b`.
fn citing(a: &str, b: &str) -> Document {
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="a"><name content="A"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="top"><name content="top"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="away" isCitation="true" citedElement="g" assertionDeclaration="asCited"><name content=""/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="into" source="away" target="top"><name content="into"/></argumentElement>
    {a}
  </argumentPackage>
  <argumentPackage xmi:id="b"><name content="B"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g"><name content="g"/></argumentElement>
    {b}
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"))
    .into_document()
}

fn traced(document: &Document) -> Vec<String> {
    let shown = view(document, "en");
    let away = shown
        .nodes
        .iter()
        .find(|node| node.id == "away")
        .expect("away");
    assert!(away.away.is_some(), "setup: an away goal");
    let catalogue = built_in().unwrap_or_else(|error| panic!("{error:?}"));
    prechecks(document, &shown, catalogue)
        .into_iter()
        .filter(|candidate| candidate.check == EVIDENCE_TRACE)
        .map(|candidate| candidate.element)
        .collect()
}

#[test]
fn v16_ev_1_follows_an_away_goal_to_the_goal_it_cites() {
    // Decided by the user on 5 December 2026: the trace goes on from the
    // cited goal, in its own module.
    let evidenced = citing(
        "",
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="sn"><name content="sn"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="ev" source="sn" target="g"><name content="ev"/></argumentElement>"#,
    );
    assert_eq!(traced(&evidenced), Vec::<String>::new());
    // The cited goal reaches no Solution either: both fire, the away goal
    // having no role of its own (MX20).
    assert_eq!(traced(&citing("", "")), ["top", "g"]);
}

#[test]
fn v16_ev_1_ends_on_a_cycle_of_citations() {
    // `g` is supported by an away goal citing `top`, which is supported by
    // one citing `g`: no Solution, and the walk ends.
    let document = citing(
        "",
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="back" isCitation="true" citedElement="top" assertionDeclaration="asCited"><name content=""/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="up" source="back" target="g"><name content="up"/></argumentElement>"#,
    );
    assert_eq!(traced(&document), ["top", "g"]);
}

const REFERENCES: &str = include_str!("../../../testdata/sacm/modular-references.sacm.xmi");

/// `testdata/sacm/modular-references.sacm.xmi` with each `(from, to)`
/// replaced, and the claims EV.1 flags in it, sorted.
fn referenced(edits: &[(&str, &str)]) -> Vec<String> {
    let mut text = REFERENCES.to_owned();
    for (from, to) in edits {
        assert!(text.contains(from), "setup: {from}");
        text = text.replace(from, to);
    }
    let mut flagged: Vec<String> = candidates(&parse(&text))
        .into_iter()
        .filter(|(check, _)| check == EVIDENCE_TRACE)
        .map(|(_, element)| element)
        .collect();
    flagged.sort();
    flagged
}

/// `ref_contract`, in support of G3, made a module reference to the braking
/// module, so that G1, G2 and G3 all rest on that module.
const ON_BRAKING: (&str, &str) = (
    r#"xmi:id="ref_contract" referencedArtifactElement="contract_brakes""#,
    r#"xmi:id="ref_contract" referencedArtifactElement="pkg_braking""#,
);

/// The braking module's test report no longer supports BG1.
const UNEVIDENCED: (&str, &str) = (
    r#"<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="ev_brake_test" source="BSn1" target="BG1">
      <name content="ev_brake_test" />
    </argumentElement>"#,
    "",
);

#[test]
fn v16_ev_1_follows_a_module_reference_into_the_module() {
    // Decided by the user on 6 December 2026: a goal supported by a module
    // reference has evidence when the module's top goals trace to it.
    assert_eq!(referenced(&[ON_BRAKING]), ["SG1"]);
    assert_eq!(
        referenced(&[ON_BRAKING, UNEVIDENCED]),
        ["BG1", "G1", "G2", "G3", "SG1"]
    );
}

#[test]
fn v16_ev_1_a_contract_reference_to_an_empty_contract_module_reaches_nothing() {
    // The contract module holds no goal: the reference stands for none, and
    // G3 and G2, which rest on it alone, have no evidence. The module is
    // drawn, so the trace is complete: unlike one the case does not hold
    // (`ev_1_a_trace_the_case_cannot_complete_makes_no_candidate`).
    assert_eq!(referenced(&[]), ["G2", "G3", "SG1"]);
}

const CONTRACT: &str = include_str!("../../../testdata/sacm/contract.sacm.xmi");

/// `testdata/sacm/contract.sacm.xmi` with each `(from, to)` replaced, and
/// the claims EV.1 flags in it, sorted.
fn contracted(edits: &[(&str, &str)]) -> Vec<String> {
    let mut text = CONTRACT.to_owned();
    for (from, to) in edits {
        assert!(text.contains(from), "setup: {from}");
        text = text.replace(from, to);
    }
    let mut flagged: Vec<String> = candidates(&parse(&text))
        .into_iter()
        .filter(|(check, _)| check == EVIDENCE_TRACE)
        .map(|(_, element)| element)
        .collect();
    flagged.sort();
    flagged
}

/// The braking module's test report no longer supports BG1.
const BRAKING_UNEVIDENCED: (&str, &str) = (
    r#"<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="ev_brake_test" source="BSn1" target="BG1">"#,
    r#"<argumentElement xmi:type="sacm:AssertedContext" xmi:id="ev_brake_test" source="BSn1" target="BG1">"#,
);

#[test]
fn v16_ev_1_follows_a_contract_reference_into_its_contract_module() {
    // Decided by the user on 6 December 2026, with the contracts plan's
    // K2: G2 rests on a contract reference, whose contract module's top
    // goal (the away goal of G2) is supported by an away goal citing BG1,
    // which has its test report. So G2, and G1 above it, have evidence.
    assert_eq!(contracted(&[]), Vec::<String>::new());
    // Without it, BG1, and G2 and G1 through the contract, have none.
    assert_eq!(contracted(&[BRAKING_UNEVIDENCED]), ["BG1", "G1", "G2"]);
}

#[test]
fn v16_ev_1_ends_on_a_cycle_through_a_contract_module() {
    // BG1 rests on a contract reference to the contract module whose
    // lower away goal cites BG1: no Solution, and the walk ends.
    let back = (
        r#"<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="ev_brake_test" source="BSn1" target="BG1">"#,
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="ref_back" referencedArtifactElement="contract_braking"><name content="" /></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="ev_brake_test" source="ref_back" target="BG1">"#,
    );
    assert_eq!(contracted(&[back]), ["BG1", "G1", "G2"]);
}

#[test]
fn v16_ev_1_follows_a_module_reference_to_the_goals_an_interface_publishes() {
    // A second top goal in the braking module, with no evidence.
    let second = (
        r#"<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="ev_brake_test""#,
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="BG2"><name content="BG2" /></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="ev_brake_test""#,
    );
    let publishing = |goal: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_braking" implements="pkg_braking">
      <name content="BrakingInterface" />
      <argumentElement xmi:type="sacm:Claim" xmi:id="api_goal" isCitation="true" citedElement="{goal}" assertionDeclaration="asCited"><name content="" /></argumentElement>
    </argumentElement>
  </argumentPackage>
  <argumentPackage xmi:id="pkg_steering">"#
        )
    };
    let interface = |goal: &str| {
        (
            "</argumentPackage>\n  <argumentPackage xmi:id=\"pkg_steering\">",
            publishing(goal),
        )
    };
    // With no interface, either top goal is followed, and BG1 has evidence.
    assert_eq!(referenced(&[ON_BRAKING, second]), ["BG2", "SG1"]);
    let (from, to) = interface("BG2");
    assert_eq!(
        referenced(&[ON_BRAKING, second, (from, &to)]),
        ["BG2", "G1", "G2", "G3", "SG1"]
    );
    let (from, to) = interface("BG1");
    assert_eq!(
        referenced(&[ON_BRAKING, second, (from, &to)]),
        ["BG2", "SG1"]
    );
}

#[test]
fn v16_ev_1_ends_on_a_cycle_of_module_references() {
    // BG1 rests on a reference back to the vehicle module, whose top goal
    // G1 rests on the braking module: no Solution, and the walk ends.
    let back = (
        r#"source="BSn1" target="BG1""#,
        r#"source="ref_back" target="BG1""#,
    );
    let reference = (
        r#"<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="ev_brake_test""#,
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="ref_back" referencedArtifactElement="pkg_vehicle"><name content="" /></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="ev_brake_test""#,
    );
    assert_eq!(
        referenced(&[ON_BRAKING, reference, back]),
        ["BG1", "G1", "G2", "G3", "SG1"]
    );
}

#[test]
fn mx18_ev_1_treats_a_goal_to_be_supported_by_contract_as_it_treats_an_undeveloped_one() {
    // G2 and G4 are to be supported by contract, G3 undeveloped: each is
    // left without support on purpose, so none is an EV.1 candidate. G1,
    // above them, reaches no evidence, as above an undeveloped goal alone.
    let path = format!(
        "{}/../../testdata/sacm/modular-contract.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    let traced: Vec<String> = candidates(&parse(&text))
        .into_iter()
        .filter(|(check, _)| check == EVIDENCE_TRACE)
        .map(|(_, element)| element)
        .collect();
    assert_eq!(traced, ["G1"]);
}

#[test]
fn a_location_on_a_branch_is_an_ev8_candidate_and_one_on_a_tag_or_a_commit_is_not() {
    // Issue #998 (V19): a location on a branch of a hosted repository moves
    // with the branch. Sn1 and Sn2 cite one (blob/main, tree/develop), and
    // Sn8 too, though its statement and its Artifact give a version: they
    // fix what it claims, not where it points. Sn3 to Sn5 are on a commit or
    // a tag; Sn6 is no repository's URL, Sn7 a file's path. Sn9 says
    // "latest", EV.8's marker, but its location is on a tag, which fixes it.
    // Sn10 says it too, and cites the tag and a wiki page, which the tag
    // does not fix.
    let solution = |id: &str, statement: &str, cites: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="{id}" referencedArtifactElement="{cites}"><name content="{id}"/><description xmi:id="d{id}"><content><value lang="en" content="{statement}"/></content></description></argumentElement>"#
        )
    };
    let resource = |id: &str, location: &str| {
        format!(
            r#"<artifactElement xmi:type="sacm:Resource" xmi:id="{id}"><name content="Tests"/><location xmi:id="l{id}"><value lang="en" content="{location}"/></location></artifactElement>"#
        )
    };
    let solutions = [
        solution("Sn1", "The braking tests.", "R1"),
        solution("Sn2", "The braking tests.", "R2"),
        solution("Sn3", "The braking tests.", "R3"),
        solution("Sn4", "The braking tests.", "R4"),
        solution("Sn5", "The braking tests.", "R5"),
        solution("Sn6", "The braking tests.", "R6"),
        solution("Sn7", "The braking tests.", "R7"),
        solution("Sn8", "The braking tests of version 0.7.0.", "R1 A1"),
        solution("Sn9", "The latest braking tests.", "R4"),
        solution("Sn10", "The latest braking plan.", "R4 R8"),
    ]
    .join("\n    ");
    let resources = [
        resource("R1", "https://github.com/o/r/blob/main/tests/braking.rs#L12"),
        resource("R2", "https://github.com/o/r/tree/develop/tests"),
        resource(
            "R3",
            "https://github.com/o/r/blob/0123456789abcdef0123456789abcdef01234567/tests/braking.rs#L12",
        ),
        resource("R4", "https://github.com/o/r/blob/v0.7.0/tests/braking.rs#L12"),
        resource("R5", "https://github.com/o/r/blob/0.7.0/tests/braking.rs#L12"),
        resource("R6", "https://example.org/reports/braking.pdf#sec-3"),
        resource("R7", "crates/af-api/tests/braking.rs#L12"),
        resource("R8", "https://wiki.example.org/braking#sec-2"),
    ]
    .join("\n    ");
    let document = parse(&format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    {solutions}
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1" source="Sn1 Sn2 Sn3 Sn4 Sn5 Sn6 Sn7 Sn8 Sn9 Sn10" target="G1"><name content="AE1"/></argumentElement>
  </argumentPackage>
  <artifactPackage xmi:id="ap"><name content="Artifacts"/>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A1" version="0.7.0"><name content="Braking tests"/></artifactElement>
    {resources}
  </artifactPackage>
</sacm:AssuranceCasePackage>"#
    ));
    let catalogue = built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let found: Vec<(String, Option<(String, String)>)> =
        prechecks(&document, &view(&document, "en"), catalogue)
            .into_iter()
            .filter(|candidate| candidate.check == "check-evidence-state-fixed")
            .map(|candidate| {
                (
                    candidate.element,
                    candidate
                        .moving
                        .map(|moving| (moving.branch, moving.location)),
                )
            })
            .collect();
    let on = |element: &str, branch: &str, location: &str| {
        (
            element.to_owned(),
            Some((branch.to_owned(), location.to_owned())),
        )
    };
    assert_eq!(
        found,
        [
            on(
                "Sn1",
                "main",
                "https://github.com/o/r/blob/main/tests/braking.rs#L12"
            ),
            on(
                "Sn2",
                "develop",
                "https://github.com/o/r/tree/develop/tests"
            ),
            on(
                "Sn8",
                "main",
                "https://github.com/o/r/blob/main/tests/braking.rs#L12"
            ),
            ("Sn10".to_owned(), None),
        ]
    );
}

#[test]
fn a_query_or_a_fragment_is_no_ev8_marker_and_prose_still_is() {
    // Issue #1000 (V19): `#page=12` is a PDF's open parameter (RFC 8118),
    // and `?page=2` a query's: neither names a live page, so Sn1 to Sn4 are
    // no EV.8 candidates. Sn5 and Sn6 name a mutable source in their own
    // prose, Sn5's statement ("latest") and Sn6's location beside its path
    // ("team page", which SCCG 0.12.0 gives in place of "page"): EV.8's
    // markers, read as SCCG gives them. Sn7 says it with a revision, which fixes it. Sn8 cites
    // a wiki by its host, which the fragment beside it does not change. Sn9
    // asks for the latest build by a query's value, which is read.
    let solution = |id: &str, statement: &str, cites: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="{id}" referencedArtifactElement="{cites}"><name content="{id}"/><description xmi:id="d{id}"><content><value lang="en" content="{statement}"/></content></description></argumentElement>"#
        )
    };
    let resource = |id: &str, location: &str| {
        format!(
            r#"<artifactElement xmi:type="sacm:Resource" xmi:id="{id}"><name content="Report"/><location xmi:id="l{id}"><value lang="en" content="{location}"/></location></artifactElement>"#
        )
    };
    let solutions = [
        solution("Sn1", "The braking verification report.", "R1"),
        solution("Sn2", "The braking verification report.", "R2"),
        solution("Sn3", "The braking verification results.", "R3"),
        solution("Sn4", "The braking verification report.", "R4"),
        solution("Sn5", "Page 3 of the latest braking report.", "R5"),
        solution("Sn6", "The braking verification report.", "R6"),
        solution("Sn7", "Page 3 of the braking report, rev C.", "R5"),
        solution("Sn8", "The braking verification plan.", "R7"),
        solution("Sn9", "The braking verification report.", "R8"),
    ]
    .join("\n    ");
    let resources = [
        resource("R1", "reports/vr-04.pdf#page=12"),
        resource("R2", "https://example.org/reports/braking.pdf#page=3"),
        resource("R3", "https://example.org/results?page=2"),
        resource("R4", r"C:\reports\vr-04.pdf#page=3&amp;zoom=100"),
        resource("R5", "reports/vr-04.pdf"),
        resource("R6", "reports/vr-04.pdf, team page 3"),
        resource("R7", "https://wiki.example.org/braking#page=2"),
        resource("R8", "https://ci.example.org/braking/report?build=latest"),
    ]
    .join("\n    ");
    let document = parse(&format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    {solutions}
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1" source="Sn1 Sn2 Sn3 Sn4 Sn5 Sn6 Sn7 Sn8 Sn9" target="G1"><name content="AE1"/></argumentElement>
  </argumentPackage>
  <artifactPackage xmi:id="ap"><name content="Artifacts"/>
    {resources}
  </artifactPackage>
</sacm:AssuranceCasePackage>"#
    ));
    let found: Vec<String> = candidates(&document)
        .into_iter()
        .filter(|(check, _)| check == "check-evidence-state-fixed")
        .map(|(_, element)| element)
        .collect();
    assert_eq!(found, ["Sn5", "Sn6", "Sn8", "Sn9"]);
}

#[test]
fn ev_1_a_trace_the_case_cannot_complete_makes_no_candidate() {
    // SCCG 0.12.0 (V16; D5 of the SCCG 0.12 plan): G is supported by a
    // contract reference whose contract module the view does not draw
    // (R15 keeps a binding in an assurance case package's binding out,
    // AF-VIEW-022). The trace needs a module the case does not hold, so it
    // cannot be completed, and G is no candidate.
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="a"><name content="A"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g"><name content="g"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="h"><name content="h"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="ref" referencedArtifactElement="hidden"><name content=""/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="ev" source="ref" target="g"><name content=""/></argumentElement>
  </argumentPackage>
  <assuranceCasePackage xmi:id="other"><name content="Other"/></assuranceCasePackage>
  <assuranceCasePackage xmi:type="sacm:AssuranceCasePackageBinding" xmi:id="acb" participantPackage="case other"><name content="ACB"/>
    <argumentPackage xmi:type="sacm:ArgumentPackageBinding" xmi:id="hidden" participantPackage="a a"><name content="Hidden"/>
      <argumentElement xmi:type="sacm:Claim" xmi:id="inside" isCitation="true" citedElement="h" assertionDeclaration="asCited"><name content=""/></argumentElement>
    </argumentPackage>
  </assuranceCasePackage>
</sacm:AssuranceCasePackage>"#;
    let document = xmi::read(text.as_bytes(), &ReadOptions::default())
        .unwrap_or_else(|error| panic!("setup: {error:?}"))
        .into_document();
    let shown = view(&document, "en");
    let reference = shown
        .nodes
        .iter()
        .find(|node| node.id == "ref")
        .unwrap_or_else(|| panic!("setup: ref"));
    assert!(
        reference
            .reference
            .as_ref()
            .is_some_and(|named| !named.opens),
        "setup: a contract reference that does not open"
    );
    let traced: Vec<String> = candidates(&document)
        .into_iter()
        .filter(|(check, _)| check == EVIDENCE_TRACE)
        .map(|(_, element)| element)
        .collect();
    // h, below nothing, is still one.
    assert_eq!(traced, ["h"]);
}

#[test]
fn ev_8_a_date_in_the_item_fixes_a_live_page() {
    // SCCG 0.12.0 (V19): a version or a date in the evidence item fixes the
    // reference as a fixing marker in its text does. Sn1's wiki page has a
    // dated Artifact; Sn2's has none.
    let document = parse(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1" referencedArtifactElement="R1 A1">
      <name content="Sn1"/>
      <description xmi:id="d1"><content><value lang="en" content="Brake requirements on the team wiki"/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn2" referencedArtifactElement="R1">
      <name content="Sn2"/>
      <description xmi:id="d2"><content><value lang="en" content="Brake requirements on the team wiki"/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1" source="Sn1 Sn2" target="G1"><name content="AE1"/></argumentElement>
  </argumentPackage>
  <artifactPackage xmi:id="ap"><name content="Artifacts"/>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A1" date="2026-03-01"><name content="Requirements"/></artifactElement>
    <artifactElement xmi:type="sacm:Resource" xmi:id="R1"><name content="Page"/><location xmi:id="l1"><value lang="en" content="https://wiki.example.com/brake/requirements"/></location></artifactElement>
  </artifactPackage>
</sacm:AssuranceCasePackage>"#,
    );
    let fixed: Vec<String> = candidates(&document)
        .into_iter()
        .filter(|(check, _)| check == "check-evidence-state-fixed")
        .map(|(_, element)| element)
        .collect();
    assert_eq!(fixed, ["Sn2"]);
}

#[test]
fn a_fragment_on_a_location_that_is_no_file_is_precise_for_ev4() {
    // V17: SCCG 0.12.0 names a document's fragment and says nothing of a
    // location with no file's extension; Forge has no carrier for
    // `cited_section` but the fragment, so one that points within a page
    // still says where the support is. Each is silent; the page alone and
    // a viewer's parameter fire.
    assert_eq!(
        ev4_on(&[
            "https://wiki.example.org/hazards#HZ-3",
            "https://github.com/x/y/blob/v1/README#install",
            "docs/hazards#HZ-3",
        ]),
        Vec::<String>::new()
    );
    all_fire(&[
        "https://wiki.example.org/hazards",
        "https://wiki.example.org/hazards.pdf#zoom=100",
    ]);
}

#[test]
fn a_host_is_no_file_for_ev4() {
    // V17: a URL's host and a name with no separator that is a host's end
    // in a top-level domain, not a file's extension. Each cites a whole
    // site, so each fires, in the location and in the text.
    all_fire(&[
        "https://www.iso.org",
        "https://www.iso.org/",
        "intranet.example.com",
        "www.example.se",
        "https://intranet.example.com?lang=en",
    ]);
    let texts = [
        "Braking standard at https://www.iso.org",
        "Braking standard on https://intranet.example.com/.",
    ];
    let nodes: String = texts
        .iter()
        .enumerate()
        .map(|(at, text)| {
            let n = at + 1;
            format!(
                r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn{n}"><name content="Sn{n}"/><description xmi:id="d{n}"><content><value lang="en" content="{text}"/></content></description></argumentElement>
"#
            )
        })
        .collect();
    let document = parse(&format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    {nodes}
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1" source="Sn1 Sn2" target="G1"><name content="AE1"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
    ));
    let fired: Vec<String> = candidates(&document)
        .into_iter()
        .filter(|(check, _)| check == "check-evidence-citation-precision")
        .map(|(_, element)| element)
        .collect();
    assert_eq!(fired, ["Sn1", "Sn2"]);
}

#[test]
fn a_host_is_read_as_sccg_0_12_2_says_for_ev4() {
    // SCCG 0.12.2 (V17): in a path holding `//`, scheme or not, the host up
    // to the next slash is no part of it; a location with no separator is
    // a host when its first part is `www` or its last one of seven
    // domains, so a bare `.com` is one too.
    all_fire(&["//www.iso.org", "x//intranet.example.org", ".com"]);
    // SCCG's list of domains, exactly: `info` and `biz` are not on it, so
    // such a name is read as a file, which is not a document.
    assert_eq!(
        ev4_on(&["intranet.example.info", "shop.example.biz"]),
        Vec::<String>::new()
    );
    // A file after the host is still a file, a backslash ending the host
    // as a slash does, in a URL as in any token (one rule; #1422).
    assert_eq!(
        ev4_on(&[
            "//example.com/tests/brake_test.py",
            "https://share\\tests\\brake_test.py",
            "//share\\tests\\brake_test.py",
        ]),
        Vec::<String>::new()
    );
}

#[test]
fn ev_1_an_away_goal_into_a_linked_file_reaches_nothing() {
    // V16: G0 is supported by an away goal citing X of a linked file that
    // was read. The pre-checks have this file's view alone and cannot
    // follow the citation into it, so the away goal reaches nothing, as
    // before SCCG 0.12.0: G0 is a candidate, however X is supported there.
    // (A file not read is drawn neutral and reached: no candidate.)
    let case = parse(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G0"><name content="G0"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="away_X" isCitation="true" assertionDeclaration="asCited"><name content="X"/>
      <citedElement href="other.sacm.xmi#X"/>
    </argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="AI1" source="away_X" target="G0"><name content="AI1"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#,
    );
    let other = parse(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="other">
  <name content="Other"/>
  <argumentPackage xmi:id="q"><name content="Q"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="X"><name content="X"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#,
    );
    let catalogue = built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let traced = |shown: &af_gsn::view::View| -> Vec<String> {
        prechecks(&case, shown, catalogue)
            .into_iter()
            .filter(|candidate| candidate.check == EVIDENCE_TRACE)
            .map(|candidate| candidate.element)
            .collect()
    };
    let other_view = view(&other, "en");
    let mut linked = af_gsn::view::Linked::default();
    linked.read("other.sacm.xmi", &other, &other_view);
    let read = af_gsn::view::view_linked(&case, "en", &linked);
    let away = read
        .nodes
        .iter()
        .find(|node| node.id == "away_X")
        .and_then(|node| node.away.as_ref())
        .unwrap_or_else(|| panic!("setup: away_X read through"));
    assert_eq!(away.file.as_deref(), Some("other.sacm.xmi"), "setup");
    assert_eq!(traced(&read), ["G0"]);
    // Not read: drawn neutral, so the trace cannot be completed.
    assert_eq!(traced(&view(&case, "en")), Vec::<String>::new());
}

/// One Solution per statement, given in each language with its value, and
/// a claim with the first statement; the Solutions EV.10 fires on (V36).
fn ev10_on(statements: &[&[(&str, &str)]]) -> Vec<String> {
    fired_on(RESTATED, statements)
}

/// `ev10_on`'s case, citing nothing; the Solutions `check` fires on.
fn fired_on(check: &str, statements: &[&[(&str, &str)]]) -> Vec<String> {
    let escaped = |text: &str| {
        text.replace('&', "&amp;")
            .replace('"', "&quot;")
            .replace('<', "&lt;")
    };
    let mut nodes = String::new();
    let mut sources = Vec::new();
    for (at, values) in statements.iter().enumerate() {
        let n = at + 1;
        let values: String = values
            .iter()
            .map(|(lang, text)| format!(r#"<value lang="{lang}" content="{}"/>"#, escaped(text)))
            .collect();
        nodes.push_str(&format!(
            r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn{n}"><name content="Sn{n}"/><description xmi:id="d{n}"><content>{values}</content></description></argumentElement>
"#
        ));
        sources.push(format!("Sn{n}"));
    }
    let claim = statements
        .first()
        .and_then(|values| values.first())
        .map(|(_, text)| escaped(text))
        .unwrap_or_default();
    let document = parse(&format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/><description xmi:id="dG1"><content><value lang="en" content="{claim}"/></content></description></argumentElement>
    {nodes}
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1" source="{}" target="G1"><name content="AE1"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#,
        sources.join(" ")
    ));
    candidates(&document)
        .into_iter()
        .filter(|(fired, _)| fired == check)
        .map(|(_, element)| element)
        .collect()
}

fn en(text: &str) -> [(&str, &str); 1] {
    [("en", text)]
}

#[test]
fn ev10_fires_on_two_of_its_three_signals_and_not_on_one() {
    // V36: two distinct identifiers and a path; four numbers and two
    // identifiers; a path and four numbers. Each is a candidate.
    assert_eq!(
        ev10_on(&[
            &en("Tests of LIB-EDIT-002 and LIB-EDIT-003 (crates/sacm/tests/edit.rs)"),
            &en("SR-12 and SR-14 verified on 3 rigs over 120 runs with 2 faults and 0 failures"),
            &en("1,017 cases of XML 1.0, 484 excluded, 309 earlier (tests/w3c.rs)."),
        ]),
        ["Sn1", "Sn2", "Sn3"]
    );
    // One signal each, or none: a path; one identifier and a path; one
    // identifier named twice; three numbers; identifiers in a path and
    // digits in words.
    assert_eq!(
        ev10_on(&[
            &en("W3C XML conformance tests (crates/sacm/tests/w3c_xml_conformance.rs)."),
            &en("Tests of LIB-EDIT-002 (crates/sacm/tests/edit.rs)"),
            &en("Tests of LIB-EDIT-002, the LIB-EDIT-002 regression (crates/sacm/tests/edit.rs)"),
            &en("Rows 12, 14 and 15 of the hazard log, W3C cases for G6"),
            &en("Tests of docs/HA-01.pdf and docs/HA-02.pdf, x86-64 and v2 builds"),
        ]),
        Vec::<String>::new()
    );
}

/// SCCG's ev10-overlapping-paths (#1788). Exercise the two CAE examples
/// as Solutions too, since the GSN conformance reader leaves out CAE.
#[test]
fn ev10_excludes_the_whole_reference_in_either_order() {
    assert_eq!(
        ev10_on(&[
            &en("docs/report.pdf docs/report.pdf#REQ-1,REQ-2"),
            &en("docs/report.pdf#REQ-1,REQ-2 docs/report.pdf"),
            &en("(docs/report.pdf), docs/report.pdf#REQ-1,REQ-2 REQ-3 and REQ-4."),
            &en("(docs/report.pdf), docs/report.pdf#REQ-1,REQ-2 REQ-3."),
        ]),
        ["Sn3"]
    );
}

#[test]
fn ev10_reads_identifiers_and_numbers_as_sccg_defines_them() {
    // An identifier: upper case, hyphen-joined, its last part all digits,
    // not joined to a further letter, digit or hyphen. `Sn-1` (lower case),
    // `ABC-12A` and `ABC-12-` (joined) and `ABC` (no part) are none, so two
    // of them beside a path are one signal.
    assert_eq!(
        ev10_on(&[
            &en("Sn-1 and ABC-12A, ABC-12- and ABC (tests/a.rs)"),
            &en("X-1 and Y2-3 (tests/a.rs)"),
        ]),
        ["Sn2"]
    );
    // A number: digits with `,` or `.` between them count once, so
    // `1,017.5` is one; a full stop ends a sentence after one. Four of them
    // and a path fire; three and a path do not.
    assert_eq!(
        ev10_on(&[
            &en("1,017.5 and 2.0 and 3 and 4. See tests/a.rs."),
            &en("1,017.5 and 2.0 and 3. See tests/a.rs."),
        ]),
        ["Sn1"]
    );
}

#[test]
fn ev10_reads_evidence_only_and_each_language_on_its_own() {
    // The claim G1 holds the same text as Sn1 and is left to the review.
    let restated = "SR-12 and SR-14 verified on 3 rigs over 120 runs with 2 faults and 0 failures";
    assert_eq!(ev10_on(&[&en(restated)]), ["Sn1"]);
    // A statement in two languages: its numbers are counted in each
    // language's text, not twice, so two numbers in each and a path are
    // one signal; either language alone holding two signals fires.
    assert_eq!(
        ev10_on(&[
            &[
                ("en", "3 rigs, 120 runs (tests/rigs.rs)"),
                ("ja", "3 台のリグで 120 回 (tests/rigs.rs)"),
            ],
            &[
                ("en", "Rig tests (tests/rigs.rs)"),
                (
                    "ja",
                    "3 台のリグで 120 回、2 件の故障と 0 件の失敗 (tests/rigs.rs)"
                ),
            ],
        ]),
        ["Sn2"]
    );
}

#[test]
fn a_path_in_japanese_text_is_read_between_full_width_marks() {
    // A full-width bracket or an ideographic comma or full stop ends a
    // token as a space does: the path is a whole token (V36).
    assert_eq!(
        ev10_on(&[
            &[("ja", "SR-12とSR-14の試験（tests/edit.rs）")],
            &[("ja", "SR-12とSR-14の試験は、tests/edit.rs。")],
            &[("ja", "SR-12とSR-14の試験「tests/edit.rs」、")],
            // One identifier and the path: one signal.
            &[("ja", "SR-12の試験（tests/edit.rs）")],
            // A name in another script is part of its path.
            &[("ja", "SR-12とSR-14の試験（tests/ブレーキ.rs）")],
            &[("en", "SR-12 and SR-14 (data/données.csv)")],
            // A known limit, as SCCG reads a token (V36): prose run into
            // a path with no space makes the token no path, so these hold
            // one signal.
            &[("ja", "SR-12とSR-14の試験はtests/edit.rsで確認")],
            &[("ja", "SR-12とSR-14の試験(tests/edit.rs)で確認")],
        ]),
        ["Sn1", "Sn2", "Sn3", "Sn5", "Sn6"]
    );
    // EV.4: a test file named in 「」 is the portion cited; the same text
    // naming no file cites a whole artifact, as does run-in prose (the
    // known limit).
    assert_eq!(
        fired_on(
            "check-evidence-citation-precision",
            &[
                &[("ja", "ブレーキの試験結果は「tests/brake.rs」を参照。")],
                &[("ja", "ブレーキの試験結果を参照。")],
                &[("ja", "試験は「tests/ブレーキ.rs」を参照。")],
                &[("en", "Runs in data/données.csv.")],
                &[("ja", "試験はtests/edit.rsを参照")],
            ]
        ),
        ["Sn2", "Sn5"]
    );
}

/// A Solution with a name and, when given, a statement in English.
fn named_solution(name: &str, statement: Option<&str>) -> Vec<String> {
    let description = statement
        .map(|text| {
            format!(r#"<description xmi:id="d1"><content><value lang="en" content="{text}"/></content></description>"#)
        })
        .unwrap_or_default();
    let document = parse(&format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1"><name content="{name}"/>{description}</argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1" source="Sn1" target="G1"><name content="AE1"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
    ));
    candidates(&document)
        .into_iter()
        .filter(|(check, _)| check == RESTATED)
        .map(|(_, element)| element)
        .collect()
}

#[test]
fn ev10_reads_the_statement_alone_or_the_name_when_there_is_none() {
    // V36: SELECTED_EVIDENCE's text is the statement (V20). The name's
    // numbers are not added to the statement's: two numbers and a path
    // are one signal.
    assert_eq!(
        named_solution(
            "Rig tests: 3 rigs, 120 runs",
            Some("3 rigs, 120 runs (tests/rigs.rs)")
        ),
        Vec::<String>::new()
    );
    // The statement alone holds two signals.
    assert_eq!(
        named_solution(
            "Rig tests",
            Some("3 rigs, 120 runs, 2 faults, 0 failures (tests/rigs.rs)")
        ),
        ["Sn1"]
    );
    // No statement: the name is the text.
    assert_eq!(
        named_solution(
            "3 rigs, 120 runs, 2 faults, 0 failures (tests/rigs.rs)",
            None
        ),
        ["Sn1"]
    );
}

#[test]
fn ev7_is_silent_once_the_artifact_cited_gives_any_one_attribute() {
    // Issue #1416: an owner or a status carries as a version or a date does.
    let case = |attributes: &str, tags: &str| {
        parse(&format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1" referencedArtifactElement="A1"><name content="Sn1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E1" source="Sn1" target="G1"><name content="E1"/></argumentElement>
  </argumentPackage>
  <artifactPackage xmi:id="e"><name content="E"/>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A1"{attributes}><name content="Report"/>{tags}</artifactElement>
  </artifactPackage>
</sacm:AssuranceCasePackage>"#
        ))
    };
    let tag = |key: &str, text: &str| {
        format!(
            r#"<taggedValue xmi:id="t1"><key><value content="{key}"/></key><content><value content="{text}"/></content></taggedValue>"#
        )
    };
    let fires = |document: &Document| {
        candidates(document)
            .iter()
            .any(|(check, _)| check == "check-evidence-control-attributes")
    };
    assert!(fires(&case("", "")));
    assert!(!fires(&case(r#" version="2""#, "")));
    assert!(!fires(&case(r#" date="2026-12-03""#, "")));
    assert!(!fires(&case(
        "",
        &tag("assuranceForge.evidence.owner", "Test team")
    )));
    assert!(!fires(&case(
        "",
        &tag("assuranceForge.evidence.status", "Draft")
    )));
    // Spaces alone say nothing, nor does a label Forge does not read.
    assert!(fires(&case("", &tag("assuranceForge.evidence.owner", " "))));
    assert!(fires(&case("", &tag("vendor.owner", "Test team"))));
}
