//! The problems of the registers and the glossary (milestone 3, step 4; PL1
//! to PL3 and PL10 to PL12 of `docs/roadmap/milestone-3-problems.md`),
//! against `testdata/sacm/problems-registers.sacm.xmi`.

use af_gsn::view::view;
use af_problems::{Problem, Severity, Source, Value, problems};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};

fn read(name: &str) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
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
        Err(error) => panic!("setup: a strict read refused {name}: {error:?}"),
    }
}

fn listed(document: &Document, language: &str) -> Vec<Problem> {
    problems(&[], document, &view(document, language))
}

/// The problems of `source`, as code, elements and the text they name.
fn of(found: &[Problem], source: Source) -> Vec<(String, Vec<String>, Option<String>)> {
    found
        .iter()
        .filter(|problem| problem.source == source)
        .map(|problem| {
            let text = problem
                .arguments
                .iter()
                .find(|(name, _)| name == "text" || name == "name")
                .map(|(_, value)| match value {
                    Value::Text(text) => text.clone(),
                    Value::Count(count) => count.to_string(),
                });
            (problem.code.clone(), problem.elements.clone(), text)
        })
        .collect()
}

fn row(code: &str, elements: &[&str], text: Option<&str>) -> (String, Vec<String>, Option<String>) {
    (
        code.to_owned(),
        elements.iter().map(|id| (*id).to_owned()).collect(),
        text.map(str::to_owned),
    )
}

#[test]
fn the_sample_is_valid_sacm() {
    assert_eq!(
        sacm::validation::validate(&read("problems-registers.sacm.xmi")),
        []
    );
}

#[test]
fn the_evidence_register_reports_evidence_for_nothing_no_location_and_a_resource_cited_by_nothing()
{
    let found = listed(&read("problems-registers.sacm.xmi"), "en");
    assert_eq!(
        of(&found, Source::Evidence),
        [
            // The warning first (P6). Sn1, Sn3 and CE1 have locations.
            row("AF-REG-001", &["Sn9"], None),
            row("AF-REG-002", &["Sn2"], None),
            row("AF-REG-002", &["Sn9"], None),
            // A Resource is named by its name, when it has one.
            row("AF-REG-003", &["RES_old"], Some("Old report")),
            row("AF-REG-003", &["RES_unnamed"], None),
        ]
    );
}

/// An href into another document is a location; and a file with one is one
/// of several of a case, so what it holds may be cited unseen, and its
/// Resources are not said to be cited by nothing (#1409).
#[test]
fn evidence_in_another_document_has_a_location_and_the_file_reports_no_uncited_resource() {
    let text = String::from_utf8(
        std::fs::read(format!(
            "{}/../../testdata/sacm/problems-registers.sacm.xmi",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap_or_else(|error| panic!("setup: {error}")),
    )
    .unwrap_or_else(|error| panic!("setup: {error}"));
    let here = r#"xmi:id="Sn3" referencedArtifactElement="RES_tests">"#;
    assert!(text.contains(here), "setup");
    let linked = text.replace(
        here,
        r#"xmi:id="Sn3"><referencedArtifactElement href="supplier.sacm.xmi#report"/>"#,
    );
    assert_eq!(
        of(&listed(&parse(&linked), "en"), Source::Evidence),
        [
            row("AF-REG-001", &["Sn9"], None),
            row("AF-REG-002", &["Sn2"], None),
            row("AF-REG-002", &["Sn9"], None),
        ]
    );
}

#[test]
fn the_glossary_reports_one_text_of_several_terms_a_term_with_no_definition_and_undefined_acronyms()
{
    let found = listed(&read("problems-registers.sacm.xmi"), "en");
    assert_eq!(
        of(&found, Source::Glossary),
        [
            // Once for the text, naming both terms.
            row("AF-GLOS-001", &["term_odd", "term_odd_ja"], Some("ODD")),
            // By its label: its name, else its text. A definition in Japanese
            // only is a definition; an empty one is none.
            row("AF-GLOS-002", &["term_hara"], Some("Hazard analysis")),
            row("AF-GLOS-002", &["term_fmea"], Some("FMEA")),
            // In either language, each once; not ASIL-D, which a term
            // begins, nor the identifier G3.
            row("AF-GLOS-003", &["G2"], Some("ECU")),
            row("AF-GLOS-003", &["G2"], Some("ISO")),
            row("AF-GLOS-003", &["G2"], Some("SOTIF")),
        ]
    );
}

#[test]
fn a_goal_with_nothing_under_it_is_ev_1_s_candidate_not_the_cse_register_s() {
    // PF6 of docs/roadmap/problem-filters.md (#1329): G3, and G5, which is
    // only challenged, are SCCG's EV.1 candidates; not G4, undeveloped. The
    // CSE register raises nothing.
    let found = listed(&read("problems-registers.sacm.xmi"), "en");
    assert!(!found.iter().any(|problem| problem.code == "AF-REG-004"));
    let trace: Vec<&str> = found
        .iter()
        .filter(|problem| problem.code == af_sccg::prechecks::EVIDENCE_TRACE)
        .filter_map(|problem| problem.elements.first().map(String::as_str))
        .collect();
    assert_eq!(trace, ["G3", "G5"]);
}

#[test]
fn none_is_an_error_and_only_contradictions_are_warnings() {
    let found = listed(&read("problems-registers.sacm.xmi"), "en");
    for problem in found
        .iter()
        .filter(|problem| matches!(problem.source, Source::Evidence | Source::Glossary))
    {
        let warning = matches!(problem.code.as_str(), "AF-REG-001" | "AF-GLOS-001");
        let expected = if warning {
            Severity::Warning
        } else {
            Severity::Info
        };
        assert_eq!(problem.severity, expected, "{}", problem.code);
    }
}

#[test]
fn the_list_is_the_same_in_either_language() {
    let document = read("problems-registers.sacm.xmi");
    assert_eq!(listed(&document, "en"), listed(&document, "ja"));
}

#[test]
fn a_case_with_no_glossary_raises_no_glossary_problem() {
    // Its statements have capitals, but it keeps no glossary (PL10).
    let found = listed(&read("acps.sacm.xmi"), "en");
    assert!(of(&found, Source::Glossary).is_empty());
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

#[test]
fn evidence_whose_relationship_is_not_drawn_is_not_evidence_for_nothing() {
    // Sn1 supports a Goal in another document, and CE challenges that
    // support: the view draws neither line, but the file says both are
    // evidence for something.
    let document = parse(
        r#"<?xml version="1.0" encoding="UTF-8"?>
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
</sacm:AssuranceCasePackage>"#,
    );
    let found = listed(&document, "en");
    assert!(
        of(&found, Source::Evidence)
            .iter()
            .all(|(code, _, _)| code != "AF-REG-001"),
        "{found:?}"
    );
}

#[test]
fn a_resource_named_by_a_term_reads_as_the_term_and_a_term_with_no_label_is_named_by_its_id() {
    let document = parse(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <terminologyPackage xmi:id="tp"><name content="Glossary"/>
    <terminologyElement xmi:type="sacm:Term" xmi:id="term_rig" value="test rig">
      <name content="Rig"/>
      <description xmi:id="d_rig"><content><value lang="en" content="The bench the tests run on."/></content></description>
    </terminologyElement>
    <terminologyElement xmi:type="sacm:Term" xmi:id="term_blank" value=""><name/></terminologyElement>
  </terminologyPackage>
  <artifactPackage xmi:id="ap"><name content="Artifacts"/>
    <artifactElement xmi:type="sacm:Resource" xmi:id="RES_rig"><name xmi:type="sacm:ExpressionLangString" lang="en" expression="term_rig"/></artifactElement>
  </artifactPackage>
</sacm:AssuranceCasePackage>"#,
    );
    let found = listed(&document, "en");
    assert_eq!(
        of(&found, Source::Evidence),
        [row("AF-REG-003", &["RES_rig"], Some("test rig"))]
    );
    assert_eq!(
        of(&found, Source::Glossary),
        [row("AF-GLOS-002", &["term_blank"], Some("term_blank"))]
    );
}

#[test]
fn a_term_context_drawn_with_its_terms_definition_is_read_for_acronyms() {
    // C1 has no statement of its own: the diagram draws its term's
    // definition (T4), in which ECU is not defined.
    let document = parse(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <terminologyPackage xmi:id="tp"><name content="Glossary"/>
    <terminologyElement xmi:type="sacm:Term" xmi:id="term_unit" value="brake unit">
      <name content="Brake unit"/>
      <description xmi:id="d_unit"><content><value lang="en" content="The ECU that applies the brakes."/></content></description>
    </terminologyElement>
  </terminologyPackage>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/><description xmi:id="d_G1"><content><value lang="en" content="The brake unit is safe."/></content></description></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C1" referencedArtifactElement="term_unit"><name content=""/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="AC1" source="C1" target="G1"><name content="AC1"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#,
    );
    let found = listed(&document, "en");
    assert_eq!(
        of(&found, Source::Glossary),
        [row("AF-GLOS-003", &["C1"], Some("ECU"))]
    );
}

/// The number of a document of the case, which its artifact is named with, is
/// no acronym (#1584); a number no document has is, as is a level.
#[test]
fn issue_1584_a_documents_number_is_no_acronym_and_a_technical_term_is() {
    let case = |report: &str| {
        parse(&format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <terminologyPackage xmi:id="tp"><name content="Glossary"/>
    <terminologyElement xmi:type="sacm:Term" xmi:id="term_unit" value="brake unit">
      <name content="Brake unit"/>
      <description xmi:id="d_unit"><content><value lang="en" content="The unit that applies the brakes."/></content></description>
    </terminologyElement>
  </terminologyPackage>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/><description xmi:id="d_G1"><content><value lang="en" content="By FIT-07 and CL-4.2, SHA-256 over TLS-1.3 is SIL-2."/></content></description></argumentElement>
  </argumentPackage>
  <artifactPackage xmi:id="a"><name content="Documents"/>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="ART"><name content="{report}"/></artifactElement>
  </artifactPackage>
</sacm:AssuranceCasePackage>"#
        ))
    };
    let words = |document: &Document| -> Vec<String> {
        of(&listed(document, "en"), Source::Glossary)
            .into_iter()
            .filter(|(code, _, _)| code == "AF-GLOS-003")
            .filter_map(|(_, _, text)| text)
            .collect()
    };
    assert_eq!(
        words(&case(
            "Test report FIT-07, change log CL-4.2 and the SIL-2 plan"
        )),
        ["SHA-256", "TLS-1", "SIL-2"]
    );
    assert_eq!(
        words(&case("Test report")),
        ["FIT-07", "CL-4", "SHA-256", "TLS-1", "SIL-2"]
    );
    // A version is part of the number (#1804): a document "SIL-2.1" is not
    // the level SIL-2, nor "CL-4.3" the one named; the last point ends the
    // sentence.
    assert_eq!(
        words(&case(
            "Report SIL-2.1, change log CL-4.3, test report FIT-07.1"
        )),
        ["CL-4", "SHA-256", "TLS-1", "SIL-2"]
    );
}

/// A glossary made and still empty (W110) defines nothing, and the case is
/// asked for its acronyms from the start (#1804). A case with no glossary is
/// not (PL10), nor one where only a pattern's copy has one (TP5).
#[test]
fn issue_1804_an_empty_glossary_defines_no_acronym() {
    let case = |glossary: &str| {
        parse(&format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>{glossary}
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/><description xmi:id="d_G1"><content><value lang="en" content="The ECU is safe."/></content></description></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
        ))
    };
    let found = |glossary: &str| of(&listed(&case(glossary), "en"), Source::Glossary);
    let empty =
        r#"<terminologyPackage xmi:id="tp"><name content="Glossary"/></terminologyPackage>"#;
    assert_eq!(found(empty), [row("AF-GLOS-003", &["G1"], Some("ECU"))]);
    assert_eq!(found(""), []);
    let copy = format!(
        r#"<assuranceCasePackage xmi:id="copy" isAbstract="true"><name content="Pattern"/>{empty}</assuranceCasePackage>"#
    );
    assert_eq!(found(&copy), []);
}

/// A problem's arguments that quote a case's text, each with its `lang`.
type Languages = Vec<(String, Option<String>)>;

/// The `lang` of each argument that quotes a case's text (WCAG 3.1.2,
/// #1190): a resource's name and a term's name with theirs, an acronym with
/// the statement value's it is in, a term's text with none (LG7).
#[test]
fn issue_1190_a_quoted_text_carries_its_language() {
    let path = format!(
        "{}/../../testdata/sacm/problems-registers.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).expect("setup");
    let (resource, term) = (
        r#"<name content="Old report" />"#,
        r#"<name content="Hazard analysis" />"#,
    );
    assert!(text.contains(resource) && text.contains(term), "setup");
    let text = text
        .replacen(resource, r#"<name lang="de" content="Alter Bericht" />"#, 1)
        .replacen(term, r#"<name lang="en" content="Hazard analysis" />"#, 1);
    let document = xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .expect("setup")
    .into_document();
    let found = listed(&document, "en");
    let languages: Vec<(String, Vec<String>, Languages)> = found
        .iter()
        .filter(|problem| matches!(problem.source, Source::Evidence | Source::Glossary))
        .map(|problem| {
            (
                problem.code.clone(),
                problem.elements.clone(),
                problem.languages.clone(),
            )
        })
        .collect();
    let quoted =
        |name: &str, language: Option<&str>| vec![(name.to_owned(), language.map(str::to_owned))];
    let row = |code: &str, elements: &[&str], languages: Languages| {
        (
            code.to_owned(),
            elements
                .iter()
                .map(|id| (*id).to_owned())
                .collect::<Vec<_>>(),
            languages,
        )
    };
    assert_eq!(
        languages,
        [
            // The warnings first (P6).
            row("AF-REG-001", &["Sn9"], vec![]),
            row(
                "AF-GLOS-001",
                &["term_odd", "term_odd_ja"],
                // A term's text is in no language (LG7): "", not none, which
                // a text with no language is, read as English (#1307).
                quoted("text", Some(""))
            ),
            row("AF-REG-002", &["Sn2"], vec![]),
            row("AF-REG-002", &["Sn9"], vec![]),
            row("AF-REG-003", &["RES_old"], quoted("name", Some("de"))),
            // No name, so no text quoted.
            row("AF-REG-003", &["RES_unnamed"], vec![]),
            row("AF-GLOS-002", &["term_hara"], quoted("text", Some("en"))),
            // By its text, which is in no language.
            row("AF-GLOS-002", &["term_fmea"], quoted("text", Some(""))),
            row("AF-GLOS-003", &["G2"], quoted("text", Some("en"))),
            row("AF-GLOS-003", &["G2"], quoted("text", Some("en"))),
            row("AF-GLOS-003", &["G2"], quoted("text", Some("ja"))),
        ]
    );
}

/// A term with no name and no text is quoted by its SACM id, which is no
/// case text and is given no language (#1190).
#[test]
fn issue_1190_a_term_quoted_by_its_id_carries_no_language() {
    let path = format!(
        "{}/../../testdata/sacm/problems-registers.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).expect("setup");
    let value = r#"value="FMEA""#;
    assert!(text.contains(value), "setup");
    let document = xmi::read(
        text.replacen(value, r#"value="""#, 1).as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .expect("setup")
    .into_document();
    let found = listed(&document, "en");
    let problem = found
        .iter()
        .find(|problem| problem.code == "AF-GLOS-002" && problem.elements == ["term_fmea"])
        .expect("the term has no definition");
    assert_eq!(
        problem.arguments,
        [("text".to_owned(), Value::Text("term_fmea".to_owned()))]
    );
    assert_eq!(problem.languages, []);
}

/// #1380: an `Artifact` nothing refers to is AF-REG-005, information, named
/// by its name with the name's language, or by nothing when it has none;
/// one a piece of evidence cites, or that only a relationship names, is
/// not.
#[test]
fn issue_1380_an_artifact_cited_by_nothing_is_named_by_its_name() {
    let document = parse(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1" referencedArtifactElement="A_cited RES_cited"><name content="Sn1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1" source="Sn1" target="G1"><name content="AE1"/></argumentElement>
  </argumentPackage>
  <artifactPackage xmi:id="ap"><name content="Artifacts"/>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A_cited"><name content="Test report"/></artifactElement>
    <artifactElement xmi:type="sacm:Resource" xmi:id="RES_cited"><name content="Run"/><location><value lang="en" content="runs/1.log"/></location></artifactElement>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A_old"><name lang="de" content="Alter Bericht"/></artifactElement>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A_unnamed"><name content=""/></artifactElement>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A_from"><name content="Plan"/></artifactElement>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A_to"><name content="Review"/></artifactElement>
    <artifactElement xmi:type="sacm:ArtifactAssetRelationship" xmi:id="rel" source="A_from" target="A_to"><name content="Reviewed by"/></artifactElement>
  </artifactPackage>
</sacm:AssuranceCasePackage>"#,
    );
    let found = listed(&document, "en");
    assert_eq!(
        of(&found, Source::Evidence),
        [
            row("AF-REG-005", &["A_old"], Some("Alter Bericht")),
            row("AF-REG-005", &["A_unnamed"], None),
        ]
    );
    let old = found
        .iter()
        .find(|problem| problem.code == "AF-REG-005")
        .expect("AF-REG-005");
    assert_eq!(old.severity, Severity::Info);
    assert_eq!(old.languages, [("name".to_owned(), Some("de".to_owned()))]);
}
