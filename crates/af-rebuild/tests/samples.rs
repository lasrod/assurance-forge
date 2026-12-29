//! The core rebuild over the samples (step 1 of
//! `docs/roadmap/rebuild-testing.md`): the cases the editor made itself
//! rebuild with no gap (RB8), and each sample's constructs not made are
//! those `testdata/rebuild/gaps.toml` lists, no more and no fewer (RB6).

use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn gaps() -> Vec<af_rebuild::gaps::Gap> {
    let path = root().join("testdata/rebuild/gaps.toml");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("setup: {}: {error}", path.display()));
    af_rebuild::gaps::read(&text).unwrap_or_else(|problems| panic!("{}", problems.join("\n")))
}

#[test]
fn rb8_a_case_the_editor_made_rebuilds_with_no_gap() {
    for (name, document) in af_rebuild::editor_made::cases() {
        let report = af_rebuild::rebuild(&document);
        assert!(
            report.issues.is_empty() && report.blocked.is_empty(),
            "{}",
            af_rebuild::markdown(name, &report, &[])
        );
        assert_eq!(report.made, report.nodes, "{name}");
        assert_eq!(report.ran, report.steps, "{name}");
    }
}

#[test]
fn rb6_each_sample_holds_the_gaps_listed_and_no_other() {
    let gaps = gaps();
    let mut problems = Vec::new();
    for sample in af_rebuild::SAMPLES {
        let path = root().join("testdata/sacm").join(sample);
        let bytes = std::fs::read(&path)
            .unwrap_or_else(|error| panic!("setup: {}: {error}", path.display()));
        let document = af_rebuild::read(&bytes).unwrap_or_else(|error| panic!("{sample}: {error}"));
        let report = af_rebuild::rebuild(&document);
        problems.extend(af_rebuild::gaps::check(sample, &report, &gaps));
    }
    // Printed with `--nocapture`, and by `cargo xtask rebuild`.
    let unruled = af_rebuild::gaps::unruled(&gaps, af_rebuild::SAMPLES);
    println!("Not ruled yet ({}):\n{}", unruled.len(), unruled.join("\n"));
    for gap in &gaps {
        if !af_rebuild::SAMPLES.contains(&gap.sample.as_str()) {
            problems.push(format!("{}: listed, and not a sample rebuilt", gap.sample));
        }
    }
    assert!(
        problems.is_empty(),
        "{}\n\n`cargo xtask rebuild` prints each sample's report",
        problems.join("\n")
    );
}

/// The ids of the away elements of `document` that cite an interface's
/// citation, not the element itself (R20).
fn away_through_an_interface(document: &sacm::model::Document) -> Vec<String> {
    af_gsn::view::view(document, "en")
        .nodes
        .iter()
        .filter(|node| {
            node.away
                .as_ref()
                .is_some_and(|away| away.module != away.package)
        })
        .map(|node| node.id.clone())
        .collect()
}

#[test]
fn rb5_an_away_element_citing_an_interfaces_citation_means_what_one_citing_the_element_means() {
    // A sample's away elements citing interfaces' citations are rebuilt
    // citing the element itself, as Add Away does in a module (W60), with no
    // difference: the two forms are one meaning (R20, decided on
    // 17 December 2026).
    let mut through = 0;
    for sample in [
        "architecture.sacm.xmi",
        "modular-large.sacm.xmi",
        "contract-table.sacm.xmi",
    ] {
        let path = root().join("testdata/sacm").join(sample);
        let bytes = std::fs::read(&path)
            .unwrap_or_else(|error| panic!("setup: {}: {error}", path.display()));
        let document = af_rebuild::read(&bytes).unwrap_or_else(|error| panic!("{sample}: {error}"));
        let away = away_through_an_interface(&document);
        through += away.len();
        let report = af_rebuild::rebuild(&document);
        let named: Vec<String> = report
            .issues
            .iter()
            .filter(|issue| {
                issue.construct.starts_with("away ")
                    && away
                        .iter()
                        .any(|id| issue.construct.split_whitespace().last() == Some(id))
            })
            .map(|issue| format!("{} {}: {}", issue.construct, issue.code, issue.detail))
            .collect();
        assert!(named.is_empty(), "{sample}: {}", named.join("\n"));
    }
    assert!(
        through >= 8,
        "setup: {through} away elements citing an interface's citation"
    );
}

#[test]
fn rb4_a_line_whose_arrow_points_at_another_line_is_found_again() {
    // A challenge of a challenge's line, and that line marked defeated:
    // each step names a line pointing at a line, which must be found in
    // the case rebuilt, not left blocked with its difference unseen.
    let document = af_rebuild::editor_made::challenges();
    let report = af_rebuild::rebuild(&document);
    assert!(
        report.issues.is_empty() && report.blocked.is_empty(),
        "{}",
        af_rebuild::markdown("challenges", &report, &[])
    );
    assert_eq!(report.ran, report.steps);
}

fn sample_text(name: &str) -> String {
    let path = root().join("testdata/sacm").join(name);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("setup: {}: {error}", path.display()))
}

#[test]
fn rb4_a_statement_is_the_first_description_as_the_view_reads_it() {
    // G3's first description empty, its second holding a text: the view
    // shows the first (T3), so the statement is empty and both count.
    let text = sample_text("terms.sacm.xmi");
    let original = r#"<description xmi:id="d_G3"><content><value xmi:type="sacm:ExpressionLangString" lang="en" expression="term_odd" /></content></description>"#;
    assert!(text.contains(original), "setup: G3's description moved");
    let text = text.replace(
        original,
        r#"<description xmi:id="d_G3" /><description xmi:id="d_G3b"><content><value lang="en" content="Second." /></content></description>"#,
    );
    let document = af_rebuild::read(text.as_bytes()).unwrap_or_else(|error| panic!("{error}"));
    let g3 = document.get("G3").unwrap_or_else(|| panic!("setup: no G3"));
    assert!(af_rebuild::texts::statement(g3).is_empty());
    assert_eq!(af_rebuild::texts::descriptions(g3), 2);
}

#[test]
fn rb4_a_text_that_is_a_term_is_reported_not_read_as_empty() {
    // L8: a statement and a location that are an ExpressionLangString.
    for (sample, construct) in [
        ("terms.sacm.xmi", "term text G3"),
        ("evidence.sacm.xmi", "RES_rig"),
    ] {
        let document = af_rebuild::read(sample_text(sample).as_bytes())
            .unwrap_or_else(|error| panic!("{sample}: {error}"));
        let plan = af_rebuild::plan(&document);
        assert!(
            plan.unplanned.iter().any(|unplanned| {
                unplanned.construct.starts_with("term ") && unplanned.construct.ends_with(construct)
            }),
            "{sample}: {:?}",
            plan.unplanned
        );
    }
}

#[test]
fn rb4_an_away_elements_uninstantiated_mark_is_its_own() {
    // R13, R19: VG_sensors, an away goal, marked uninstantiated itself.
    let text = sample_text("architecture.sacm.xmi");
    let original = r#"xmi:id="VG_sensors" isCitation="true""#;
    assert!(text.contains(original), "setup: VG_sensors moved");
    let text = text.replace(
        original,
        r#"xmi:id="VG_sensors" isAbstract="true" isCitation="true""#,
    );
    let document = af_rebuild::read(text.as_bytes()).unwrap_or_else(|error| panic!("{error}"));
    let report = af_rebuild::rebuild(&document);
    let marks: Vec<&str> = report
        .issues
        .iter()
        .filter(|issue| issue.construct.starts_with("uninstantiated "))
        .map(|issue| issue.construct.as_str())
        .collect();
    // Planned, as the user would set it, and named by the away element.
    assert_eq!(marks, ["uninstantiated VG_sensors"], "{:?}", report.issues);
    assert!(
        report
            .issues
            .iter()
            .any(|issue| issue.construct == "uninstantiated VG_sensors"
                && issue.code == "AF-EDIT-069"),
        "{:?}",
        report.issues
    );
}

/// A case of one file, `body` its argument packages.
fn case(body: &str) -> sacm::model::Document {
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case_1">
  <name content="Case" />
{body}
</sacm:AssuranceCasePackage>
"#
    );
    af_rebuild::read(text.as_bytes()).unwrap_or_else(|error| panic!("setup: {error}"))
}

/// A node of `kind` (`Claim` or `ArtifactReference`) with its statement.
fn element(kind: &str, id: &str) -> String {
    format!(
        r#"    <argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"><description xmi:id="d_{id}"><content><value lang="en" content="Statement of {id}." /></content></description></argumentElement>"#
    )
}

#[test]
fn rb3_what_a_counter_goal_of_a_line_supports_is_added_under_it() {
    // CG1 challenges the line G1>Sn1 and has Sn2 under it: Sn2 is added
    // under CG1 once CG1 is, never alone as a cycle's start.
    let document = case(&format!(
        r#"  <argumentPackage xmi:id="pkg_1">
    <name content="Main" />
{}
{}
{}
{}
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="e1" source="Sn1" target="G1" />
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="k1" source="CG1" target="e1" isCounter="true" />
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="e2" source="Sn2" target="CG1" />
  </argumentPackage>"#,
        element("Claim", "G1"),
        element("ArtifactReference", "Sn1"),
        element("Claim", "CG1"),
        element("ArtifactReference", "Sn2"),
    ));
    let report = af_rebuild::rebuild(&document);
    assert!(
        report.issues.is_empty() && report.blocked.is_empty(),
        "{}",
        af_rebuild::markdown("counter goal of a line", &report, &[])
    );
}

#[test]
fn rb3_a_line_between_modules_is_drawn_before_its_challenge() {
    // G1 of one module supported by G2, the top of another, and that line
    // challenged: the child moves to its module before the challenge, which
    // names the line.
    let document = case(&format!(
        r#"  <argumentPackage xmi:id="pkg_1">
    <name content="One" />
{}
{}
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i1" source="G2" target="G1" />
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="k1" source="CG1" target="i1" isCounter="true" />
  </argumentPackage>
  <argumentPackage xmi:id="pkg_2">
    <name content="Two" />
{}
  </argumentPackage>"#,
        element("Claim", "G1"),
        element("Claim", "CG1"),
        element("Claim", "G2"),
    ));
    let plan = af_rebuild::plan(&document);
    let at = |construct: &str| {
        plan.steps
            .iter()
            .position(|step| step.construct == construct)
            .unwrap_or_else(|| panic!("no step {construct}: {:#?}", plan.steps))
    };
    let report = af_rebuild::rebuild(&document);
    assert!(
        report.issues.is_empty() && report.blocked.is_empty(),
        "{}",
        af_rebuild::markdown("a challenged line between modules", &report, &[])
    );
    assert!(at("module G2") < at("node CG1"));
}

#[test]
fn rb3_a_goal_in_an_earlier_module_and_a_justification_shared_with_it() {
    // The source is in the first module. It cannot take the new case's
    // Goal and then connect across modules. J1 stays one node throughout.
    let document = case(&format!(
        r#"  <argumentPackage xmi:id="pkg_1">
    <name content="One" />
{}
{}
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i1" source="G2" target="G1" />
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="c1" source="J1" target="G2" />
  </argumentPackage>
  <argumentPackage xmi:id="pkg_2">
    <name content="Two" />
{}
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="c2" source="J1" target="G1" />
  </argumentPackage>"#,
        element("Claim", "G2"),
        element("Claim", "J1").replace(
            "xmi:id=\"J1\"",
            "xmi:id=\"J1\" assertionDeclaration=\"axiomatic\""
        ),
        element("Claim", "G1"),
    ));
    let report = af_rebuild::rebuild(&document);
    assert!(
        report.issues.is_empty() && report.blocked.is_empty(),
        "{}",
        af_rebuild::markdown("a shared justification", &report, &[])
    );
}

#[test]
fn rb3_a_public_node_under_a_counter_goal_of_a_line_is_made_public_once_made() {
    // G3, under CG1, which challenges the line G1>Sn1, is public: it is
    // made with the challenges, and made public after it is made.
    let document = case(&format!(
        r#"  <argumentPackage xmi:id="pkg_1">
    <name content="One" />
{}
{}
{}
{}
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="e1" source="Sn1" target="G1" />
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="k1" source="CG1" target="e1" isCounter="true" />
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i3" source="G3" target="CG1" />
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_1" implements="pkg_1">
      <argumentElement xmi:type="sacm:Claim" xmi:id="api_G3" isCitation="true" citedElement="G3" assertionDeclaration="asCited" />
    </argumentElement>
  </argumentPackage>
  <argumentPackage xmi:id="pkg_2">
    <name content="Two" />
{}
  </argumentPackage>"#,
        element("Claim", "G1"),
        element("ArtifactReference", "Sn1"),
        element("Claim", "CG1"),
        element("Claim", "G3"),
        element("Claim", "G2"),
    ));
    let report = af_rebuild::rebuild(&document);
    assert!(
        report.issues.is_empty() && report.blocked.is_empty(),
        "{}",
        af_rebuild::markdown("public under a counter goal", &report, &[])
    );
}

#[test]
fn rb4_english_texts_tagged_otherwise_or_not_at_all_are_read_alike() {
    // T3, RB5, #1307: `en-GB`, `EN` and no tag are one language. The
    // interface writes each English text in the case's English tag (LG7),
    // so each comes back tagged `en-GB`, with the same meaning.
    let document = case(
        r#"  <argumentPackage xmi:id="pkg_1">
    <name content="One" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name lang="EN" content="Top" /><description xmi:id="d_G1"><content><value lang="en-GB" content="The colour is safe." /></content></description></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><description xmi:id="d_G2"><content><value content="The paint is safe." /></content></description></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i1" source="G2" target="G1" />
  </argumentPackage>"#,
    );
    let report = af_rebuild::rebuild(&document);
    assert!(
        report.issues.is_empty() && report.blocked.is_empty(),
        "{}",
        af_rebuild::markdown("English tagged otherwise", &report, &[])
    );
}

#[test]
fn rb3_what_is_below_an_element_not_made_is_reported_there() {
    // The contract module holds a Goal of its own, OG (R31), which no
    // command makes, and the Solution Sn9 under it. Sn9 is not made for
    // want of OG, and said so at OG, not as a node no line reaches.
    let document = case(&format!(
        r#"  <argumentPackage xmi:id="pkg_1">
    <name content="One" />
{}
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_1" implements="pkg_1">
      <argumentElement xmi:type="sacm:Claim" xmi:id="api_G1" isCitation="true" citedElement="G1" assertionDeclaration="asCited" />
    </argumentElement>
  </argumentPackage>
  <argumentPackage xmi:id="pkg_2">
    <name content="Two" />
{}
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_2" implements="pkg_2">
      <argumentElement xmi:type="sacm:Claim" xmi:id="api_G2" isCitation="true" citedElement="G2" assertionDeclaration="asCited" />
    </argumentElement>
  </argumentPackage>
  <argumentPackage xmi:type="sacm:ArgumentPackageBinding" xmi:id="cm" participantPackage="api_1 api_2">
    <name content="Contract" />
{}
{}
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="e9" source="Sn9" target="OG" />
  </argumentPackage>"#,
        element("Claim", "G1"),
        element("Claim", "G2"),
        element("Claim", "OG"),
        element("ArtifactReference", "Sn9"),
    ));
    let plan = af_rebuild::plan(&document);
    assert!(
        plan.unplanned
            .iter()
            .any(|unplanned| unplanned.construct == "node OG"),
        "{:?}",
        plan.unplanned
    );
    assert!(
        !plan
            .unplanned
            .iter()
            .any(|unplanned| unplanned.construct == "node Sn9"),
        "{:?}",
        plan.unplanned
    );
    assert!(
        plan.consequences
            .contains(&("Sn9".to_owned(), "node OG".to_owned())),
        "{:?}",
        plan.consequences
    );
    let report = af_rebuild::rebuild(&document);
    let named: Vec<&str> = report
        .issues
        .iter()
        .map(|issue| issue.construct.as_str())
        .filter(|construct| construct.contains("Sn9"))
        .collect();
    assert!(named.is_empty(), "{:?}", report.issues);
}

#[test]
fn rb4_each_artifact_and_resource_of_a_piece_of_evidence_is_its_own_construct() {
    // Sn1 cites A1 (version 3), A2 (no version) and R1; Sn2 cites A1 and
    // R1 too (EV8). Each is named by the Artifact or the Resource. Sn2 cites
    // A1 and R1 as Sn1 made them (W101, #1380), so the one thing no command
    // makes is Sn1's second Artifact.
    let document = case(&format!(
        r#"  <argumentPackage xmi:id="pkg_1">
    <name content="One" />
{}
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1" referencedArtifactElement="A1 A2 R1"><description xmi:id="d_Sn1"><content><value lang="en" content="Report one." /></content></description></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn2" referencedArtifactElement="A1 R1"><description xmi:id="d_Sn2"><content><value lang="en" content="Report two." /></content></description></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="e1" source="Sn1 Sn2" target="G1" />
  </argumentPackage>
  <artifactPackage xmi:id="art_1">
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A1" version="3" />
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A2" />
    <artifactElement xmi:type="sacm:Resource" xmi:id="R1"><location xmi:id="l_R1"><value lang="en" content="reports/one.pdf" /></location></artifactElement>
  </artifactPackage>"#,
        element("Claim", "G1"),
    ));
    let report = af_rebuild::rebuild(&document);
    let mut constructs: Vec<&str> = report
        .issues
        .iter()
        .map(|issue| issue.construct.as_str())
        .collect();
    constructs.sort_unstable();
    assert_eq!(constructs, ["artifact Sn1 A2"], "{:?}", report.issues);
}

#[test]
fn rb4_a_piece_citing_a_shared_element_first_makes_its_own_before_citing() {
    // Sn2 cites R1 and A1, which Sn1 made, before its own R2 and A2. Its
    // own are set with none named, so they are made first and the shared
    // ones cited after: cited first, R2's location would set R1 (W45) and
    // A2 would be reported as a second Artifact (W53) (#1404 review).
    let document = case(&format!(
        r#"  <argumentPackage xmi:id="pkg_1">
    <name content="One" />
{}
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1" referencedArtifactElement="R1 A1"><description xmi:id="d_Sn1"><content><value lang="en" content="Report one." /></content></description></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn2" referencedArtifactElement="R1 R2 A1 A2"><description xmi:id="d_Sn2"><content><value lang="en" content="Report two." /></content></description></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="e1" source="Sn1 Sn2" target="G1" />
  </argumentPackage>
  <artifactPackage xmi:id="art_1">
    <artifactElement xmi:type="sacm:Resource" xmi:id="R1"><location xmi:id="l_R1"><value lang="en" content="reports/one.pdf" /></location></artifactElement>
    <artifactElement xmi:type="sacm:Resource" xmi:id="R2"><location xmi:id="l_R2"><value lang="en" content="reports/two.pdf" /></location></artifactElement>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A1" version="1" />
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A2" version="2" />
  </artifactPackage>"#,
        element("Claim", "G1"),
    ));
    let report = af_rebuild::rebuild(&document);
    assert!(report.issues.is_empty(), "{:?}", report.issues);
}

#[test]
fn rb4_a_shared_resource_no_step_makes_is_reported_for_each_citer_not_cited() {
    // R1's location is a term (L8): Sn1's location set makes nothing, so
    // Sn2 has nothing to cite, and says so rather than a citation the
    // rebuilt file refuses (AF-EVID-011) (#1404 review).
    let document = case(&format!(
        r#"  <terminologyPackage xmi:id="tp_1">
    <name content="Terms" />
    <terminologyElement xmi:type="sacm:Term" xmi:id="term_rig" value="rigs/hil-04"><name content="HIL rig" /></terminologyElement>
  </terminologyPackage>
  <argumentPackage xmi:id="pkg_1">
    <name content="One" />
{}
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1" referencedArtifactElement="R1"><description xmi:id="d_Sn1"><content><value lang="en" content="Report one." /></content></description></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn2" referencedArtifactElement="R1"><description xmi:id="d_Sn2"><content><value lang="en" content="Report two." /></content></description></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="e1" source="Sn1 Sn2" target="G1" />
  </argumentPackage>
  <artifactPackage xmi:id="art_1">
    <artifactElement xmi:type="sacm:Resource" xmi:id="R1"><location xmi:id="l_R1"><value xmi:type="sacm:ExpressionLangString" lang="en" expression="term_rig" /></location></artifactElement>
  </artifactPackage>"#,
        element("Claim", "G1"),
    ));
    let plan = af_rebuild::plan(&document);
    assert!(
        plan.steps
            .iter()
            .all(|step| !step.construct.starts_with("cite ")),
        "{:?}",
        plan.steps
            .iter()
            .map(|step| &step.construct)
            .collect::<Vec<_>>()
    );
    let report = af_rebuild::rebuild(&document);
    let mut issues: Vec<(&str, af_rebuild::Kind)> = report
        .issues
        .iter()
        .map(|issue| (issue.construct.as_str(), issue.kind))
        .filter(|(construct, _)| construct.contains("R1"))
        .collect();
    issues.sort_unstable_by_key(|(construct, _)| *construct);
    assert_eq!(
        issues,
        [
            ("location Sn2 R1", af_rebuild::Kind::NoCommand),
            // Sn1's location, a term, is reported once, as that.
            ("term location Sn1 R1", af_rebuild::Kind::NoCommand),
        ],
        "{:?}",
        report.issues
    );
}

#[test]
fn rb4_a_modules_and_the_cases_second_description_is_reported() {
    // The module's first description empty, its second holding a text; the
    // case with two descriptions. The first of each is made as Element
    // Properties writes it (W102, #1358), and none is reported; the
    // descriptions after the first are constructs of their own, which no
    // command makes for a package (#1364).
    let document = case(&format!(
        r#"  <description xmi:id="d_case"><content><value lang="en" content="The case." /><value lang="ja" content="ケース。" /></content></description>
  <description xmi:id="d_case2"><content><value lang="en" content="More of the case." /></content></description>
  <argumentPackage xmi:id="pkg_1">
    <name content="One" />
    <description xmi:id="d_pkg" />
    <description xmi:id="d_pkg2"><content><value lang="en" content="Second." /></content></description>
{}
  </argumentPackage>"#,
        element("Claim", "G1"),
    ));
    let plan = af_rebuild::plan(&document);
    let made: Vec<String> = plan
        .steps
        .iter()
        .filter(|step| af_rebuild::command_kind(&step.command) == "setPackageDescription")
        .map(|step| step.construct.clone())
        .collect();
    assert_eq!(made, ["description@en case_1", "description@ja case_1"]);
    let report = af_rebuild::rebuild(&document);
    let constructs: Vec<&str> = report
        .issues
        .iter()
        .map(|issue| issue.construct.as_str())
        .collect();
    for (construct, count) in [
        ("description pkg_1", 0),
        ("descriptions pkg_1", 1),
        ("description case_1", 0),
        ("descriptions case_1", 1),
    ] {
        assert_eq!(
            constructs.iter().filter(|c| **c == construct).count(),
            count,
            "{construct}: {:?}",
            report.issues
        );
    }
    // Reported where no command makes them, not as a difference found.
    assert!(
        report
            .issues
            .iter()
            .filter(|issue| issue.construct.starts_with("description"))
            .all(|issue| issue.kind == af_rebuild::Kind::NoCommand),
        "{:?}",
        report.issues
    );
}

#[test]
fn rb4_a_nodes_further_descriptions_are_made_in_order_and_language() {
    // #1364: G1's two descriptions after its statement, the first in
    // Japanese and English, the second in English alone, are each added and
    // their other language set, as Element Properties makes them, in the
    // file's order: the case rebuilds with no issue.
    let body = r#"  <argumentPackage xmi:id="pkg_1">
    <name content="One" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1">
      <description xmi:id="d_G1"><content><value lang="en" content="Statement of G1." /><value lang="ja" content="G1の主張。" /></content></description>
      <description xmi:id="d_G1b"><content><value lang="ja" content="二つ目の説明" /><value lang="en" content="Second description" /></content></description>
      <description xmi:id="d_G1c"><content><value lang="en" content="Third description" /></content></description>
    </argumentElement>
  </argumentPackage>"#;
    let document = case(body);
    // A changed translation or two swapped English values must be noticed
    // even when the statement and all other nodes stay the same.
    for changed in [
        body.replace("二つ目の説明", "変更した説明"),
        body.replace("Third description", "Second description")
            .replacen("Second description", "Third description", 1),
    ] {
        let found = af_rebuild::meaning::compare(&document, &case(&changed), &itself(&document));
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].construct, "descriptions G1");
    }
    let plan = af_rebuild::plan(&document);
    let made: Vec<String> = plan
        .steps
        .iter()
        .map(|step| af_rebuild::command_kind(&step.command))
        .filter(|kind| kind.contains("Description"))
        .collect();
    assert_eq!(
        made,
        ["addDescription", "setDescriptionText", "addDescription"],
        "{:?}",
        plan.steps
    );
    assert!(
        plan.unplanned
            .iter()
            .all(|unplanned| !unplanned.construct.starts_with("descriptions")),
        "{:?}",
        plan.unplanned
    );
    let report = af_rebuild::rebuild(&document);
    assert!(report.issues.is_empty(), "{:?}", report.issues);
}

#[test]
fn rb4_a_further_description_no_edit_writes_takes_no_place() {
    // Review of #1376: G1's statement is in English; its second
    // description is in German alone, a third language here (Japanese is
    // the second: G1's name and D3 hold it); its third in English
    // and Japanese. D2 cannot be made, so it is reported where no command
    // makes it and takes no place: D3 is added, then its Japanese set at
    // place 1, never at 2.
    let document = case(
        r#"  <argumentPackage xmi:id="pkg_1">
    <name lang="ja" content="一" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1">
      <name lang="ja" content="目標" />
      <description xmi:id="d_G1"><content><value lang="en" content="S" /></content></description>
      <description xmi:id="d_G1b"><content><value lang="de" content="Nur Deutsch" /></content></description>
      <description xmi:id="d_G1c"><content><value lang="en" content="Third" /><value lang="ja" content="三つ目" /></content></description>
    </argumentElement>
  </argumentPackage>"#,
    );
    let plan = af_rebuild::plan(&document);
    assert_eq!(plan.second.as_deref(), Some("ja"));
    let made: Vec<&af_session::Command> = plan
        .steps
        .iter()
        .map(|step| &step.command)
        .filter(|command| af_rebuild::command_kind(command).contains("Description"))
        .collect();
    assert!(
        matches!(
            made.as_slice(),
            [
                af_session::Command::AddDescription { text: added, .. },
                af_session::Command::SetDescriptionText { index: 1, text: set, .. },
            ] if added == "Third" && set == "三つ目"
        ),
        "{made:?}"
    );
    let descriptions: Vec<&str> = plan
        .unplanned
        .iter()
        .filter(|unplanned| unplanned.construct == "descriptions G1")
        .map(|unplanned| unplanned.detail.as_str())
        .collect();
    assert_eq!(descriptions.len(), 1, "{:?}", plan.unplanned);
    // Run, nothing about the descriptions is refused.
    let report = af_rebuild::rebuild(&document);
    assert!(
        report
            .issues
            .iter()
            .all(|issue| issue.kind != af_rebuild::Kind::Refused),
        "{:?}",
        report.issues
    );

    // With the statement in German alone, none is made: the first added
    // would be the statement (AF-EDIT-137), and each is reported instead.
    let document = case(
        r#"  <argumentPackage xmi:id="pkg_1">
    <name lang="ja" content="一" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1">
      <name lang="ja" content="目標" />
      <description xmi:id="d_G1"><content><value lang="de" content="Nur Deutsch" /></content></description>
      <description xmi:id="d_G1c"><content><value lang="en" content="Third" /><value lang="ja" content="三つ目" /></content></description>
    </argumentElement>
  </argumentPackage>"#,
    );
    let plan = af_rebuild::plan(&document);
    assert!(
        plan.steps
            .iter()
            .all(|step| !af_rebuild::command_kind(&step.command).contains("Description")),
        "{:?}",
        plan.steps
    );
    assert_eq!(
        plan.unplanned
            .iter()
            .filter(|unplanned| unplanned.construct == "descriptions G1")
            .count(),
        1,
        "{:?}",
        plan.unplanned
    );
    let report = af_rebuild::rebuild(&document);
    assert!(
        report
            .issues
            .iter()
            .all(|issue| issue.code != "AF-EDIT-137"),
        "{:?}",
        report.issues
    );
}

#[test]
fn rb3_what_a_challenge_made_is_public_before_an_away_element_cites_it() {
    // CG1 challenges the line G1>Sn1 and is supported by G7, which One
    // publishes with G8, its interface made by G8's mark; CG5 of Two challenges G5>Sn5 and is supported by AW, an
    // away goal citing G7. G7 is made in the challenges' pass: it is
    // public before AW is added (AF-EDIT-073), not after every away
    // element.
    let document = case(&format!(
        r#"  <argumentPackage xmi:id="pkg_1">
    <name content="One" />
{}
{}
{}
{}
{}
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="e1" source="Sn1" target="G1" />
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="k1" source="CG1" target="e1" isCounter="true" />
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i1" source="G7" target="CG1" />
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_1" implements="pkg_1">
      <argumentElement xmi:type="sacm:Claim" xmi:id="api_G8" isCitation="true" citedElement="G8" assertionDeclaration="asCited" />
      <argumentElement xmi:type="sacm:Claim" xmi:id="api_G7" isCitation="true" citedElement="G7" assertionDeclaration="asCited" />
    </argumentElement>
  </argumentPackage>
  <argumentPackage xmi:id="pkg_2">
    <name content="Two" />
{}
{}
{}
    <argumentElement xmi:type="sacm:Claim" xmi:id="AW" isCitation="true" citedElement="api_G7" assertionDeclaration="asCited" />
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="e5" source="Sn5" target="G5" />
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="k5" source="CG5" target="e5" isCounter="true" />
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i5" source="AW" target="CG5" />
  </argumentPackage>"#,
        element("Claim", "G1"),
        element("ArtifactReference", "Sn1"),
        element("Claim", "CG1"),
        element("Claim", "G7"),
        element("Claim", "G8"),
        element("Claim", "G5"),
        element("ArtifactReference", "Sn5"),
        element("Claim", "CG5"),
    ));
    let report = af_rebuild::rebuild(&document);
    assert!(report.issues.is_empty(), "{:?}", report.issues);
}

#[test]
fn rb3_a_contract_module_waits_for_an_interface_a_challenge_made() {
    // One publishes only G7, under the counter goal CG1, made in the
    // challenges' pass: the contract module relating One and Two is added
    // once G7's public mark has made One's interface (AF-EDIT-083).
    let document = case(&format!(
        r#"  <argumentPackage xmi:id="pkg_1">
    <name content="One" />
{}
{}
{}
{}
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="e1" source="Sn1" target="G1" />
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="k1" source="CG1" target="e1" isCounter="true" />
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i1" source="G7" target="CG1" />
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_1" implements="pkg_1">
      <argumentElement xmi:type="sacm:Claim" xmi:id="api_G7" isCitation="true" citedElement="G7" assertionDeclaration="asCited" />
    </argumentElement>
  </argumentPackage>
  <argumentPackage xmi:id="pkg_2">
    <name content="Two" />
{}
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_2" implements="pkg_2">
      <argumentElement xmi:type="sacm:Claim" xmi:id="api_G2" isCitation="true" citedElement="G2" assertionDeclaration="asCited" />
    </argumentElement>
  </argumentPackage>
  <argumentPackage xmi:type="sacm:ArgumentPackageBinding" xmi:id="contract_1" participantPackage="api_1 api_2">
    <name content="Contract" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="away_7" isCitation="true" citedElement="api_G7" assertionDeclaration="asCited" />
  </argumentPackage>"#,
        element("Claim", "G1"),
        element("ArtifactReference", "Sn1"),
        element("Claim", "CG1"),
        element("Claim", "G7"),
        element("Claim", "G2"),
    ));
    let report = af_rebuild::rebuild(&document);
    assert!(report.issues.is_empty(), "{:?}", report.issues);
}

#[test]
fn rb3_a_patterns_copy_is_reported_and_its_terms_are_its_own() {
    // TP14, T4: a pattern's copy is not rebuilt yet and is reported, never
    // lost unseen; the term in it is the copy's, not the glossary's. The
    // case's own category and term are made, no node naming them.
    let document = case(&format!(
        r#"  <terminologyPackage xmi:id="tp_1">
    <name content="Glossary" />
    <terminologyElement xmi:type="sacm:Category" xmi:id="cat_1"><name content="Scope" /></terminologyElement>
    <terminologyElement xmi:type="sacm:Term" xmi:id="term_1" value="ODD" category="cat_1" />
  </terminologyPackage>
  <argumentPackage xmi:id="pkg_1">
    <name content="One" />
{}
  </argumentPackage>
  <assuranceCasePackage xmi:id="pat_1" isAbstract="true">
    <name content="Copy" />
    <terminologyPackage xmi:id="tp_2">
      <terminologyElement xmi:type="sacm:Term" xmi:id="term_2" value="Hazard" />
    </terminologyPackage>
  </assuranceCasePackage>"#,
        element("Claim", "G1"),
    ));
    let report = af_rebuild::rebuild(&document);
    let constructs: Vec<&str> = report
        .issues
        .iter()
        .map(|issue| issue.construct.as_str())
        .collect();
    assert_eq!(constructs, ["pattern pat_1"], "{:?}", report.issues);
}

#[test]
fn every_sample_is_rebuilt_or_left_out_with_a_reason() {
    let mut problems = Vec::new();
    let mut files = Vec::new();
    let folder = root().join("testdata/sacm");
    for entry in std::fs::read_dir(&folder).unwrap_or_else(|error| panic!("setup: {error}")) {
        let name = entry
            .unwrap_or_else(|error| panic!("setup: {error}"))
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.ends_with(".sacm.xmi") {
            files.push(name);
        }
    }
    for name in &files {
        let rebuilt = af_rebuild::SAMPLES.contains(&name.as_str());
        let left_out = af_rebuild::LEFT_OUT.iter().any(|(out, _)| out == name);
        if rebuilt == left_out {
            problems.push(format!(
                "{name}: in SAMPLES {rebuilt}, in LEFT_OUT {left_out}: it is in one of them"
            ));
        }
    }
    for name in af_rebuild::SAMPLES
        .iter()
        .chain(af_rebuild::LEFT_OUT.iter().map(|(name, _)| name))
    {
        if !files.iter().any(|file| file == name) {
            problems.push(format!("{name}: no such sample"));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// Each element of `document` mapped to itself, as a rebuild that made all
/// of it would map it.
fn itself(document: &sacm::model::Document) -> std::collections::HashMap<String, String> {
    document
        .elements()
        .map(|element| {
            let id = element.id().as_str().to_owned();
            (id.clone(), id)
        })
        .collect()
}

#[test]
fn rb4_further_descriptions_glossary_patterns_choices_and_report_coverage_are_compared() {
    // One text of a sample changed: the comparison names that, and nothing
    // else. A comparison that read none of these would rebuild with no gap
    // unseen.
    let terms = "terms.sacm.xmi";
    let pattern = "pattern-use.sacm.xmi";
    let ball = "pattern-choice-ball.sacm.xmi";
    let braking = "assurance-forge-braking-example.sacm.xmi";
    for (sample, from, to, construct) in [
        (
            "sample.sacm.xmi",
            "Top-level safety claim",
            "Changed further description",
            "descriptions G1",
        ),
        (
            terms,
            r#"value="ODD""#,
            r#"value="ODDs""#,
            "term text term_odd",
        ),
        (
            terms,
            r#"<name content="Operational design domain" />"#,
            r#"<name content="Domain" />"#,
            "term name term_odd",
        ),
        (
            terms,
            "危害の潜在的な源。",
            "危害の源。",
            "definition term_hazard",
        ),
        (terms, "ISO 34503:2023", "ISO 34503", "term source term_odd"),
        (
            terms,
            r#"value="hazard" category="cat_risk""#,
            r#"value="hazard" category="cat_scope""#,
            "term categories term_hazard",
        ),
        (
            terms,
            r#"<name content="Scope" />"#,
            r#"<name content="Extent" />"#,
            "category name cat_scope",
        ),
        (
            terms,
            r#"<name content="CoreTerms" />"#,
            r#"<name content="Core" />"#,
            "glossary name tp_core",
        ),
        (
            terms,
            r#"referencedArtifactElement="term_hazard""#,
            r#"referencedArtifactElement="term_odd""#,
            "term context C1",
        ),
        (
            ball,
            r#"value="{hazard}" isAbstract="true""#,
            r#"value="{hazard}""#,
            "parameter term_hazard",
        ),
        (
            ball,
            r#"content="hazards-each-by-choice""#,
            r#"content="hazards""#,
            "pattern Identifier@en",
        ),
        (
            ball,
            "ハザードごとに 1 つ",
            "ハザードごと",
            "multiplicity label Ch1",
        ),
        (
            ball,
            r#"<content><value content="1" /></content>"#,
            r#"<content><value content="2" /></content>"#,
            "choice bound Ch1",
        ),
        (ball, "1 of 2", "2 of 2", "statement@en Ch1"),
        (
            braking,
            r#"source="ART_FMEA" target="IN_PEDAL""#,
            r#"source="ART_FMEA" target="IN_OC""#,
            "covers ART_FMEA",
        ),
    ] {
        let text = sample_text(sample);
        // The header comments quote some of these texts too.
        let body = text.rfind(from).unwrap_or_else(|| panic!("setup: {from}"));
        let changed = format!("{}{to}{}", &text[..body], &text[body + from.len()..]);
        let read = |text: &str| {
            af_rebuild::read(text.as_bytes()).unwrap_or_else(|error| panic!("{sample}: {error}"))
        };
        let (a, b) = (read(&text), read(&changed));
        assert!(af_rebuild::meaning::compare(&a, &a, &itself(&a)).is_empty());
        let found: Vec<String> = af_rebuild::meaning::compare(&a, &b, &itself(&a))
            .into_iter()
            .map(|difference| difference.construct)
            .collect();
        assert_eq!(found, [construct.to_owned()], "{sample}: {from}");
    }
    // A topic and an element's participant text, in one language of two.
    let text = sample_text(pattern);
    let document = af_rebuild::read(text.as_bytes()).unwrap_or_else(|error| panic!("{error}"));
    let plan = af_rebuild::plan(&document);
    for prefix in ["participant@ja ", "pattern Applicability@ja"] {
        assert!(
            plan.steps
                .iter()
                .any(|step| step.construct.starts_with(prefix)),
            "{prefix}"
        );
        let mut without = plan.clone();
        without
            .steps
            .retain(|step| !step.construct.starts_with(prefix));
        let report = af_rebuild::rebuild_by(&document, &without);
        assert!(
            report.issues.iter().any(|issue| {
                issue
                    .construct
                    .starts_with(prefix.trim_end().trim_end_matches("@ja"))
            }),
            "{prefix}: {:?}",
            report.issues
        );
    }
}

/// `sample` with each text of `changes` replaced, its last occurrence.
fn changed(sample: &str, changes: &[(&str, &str)]) -> sacm::model::Document {
    let mut text = sample_text(sample);
    for (from, to) in changes {
        let at = text.rfind(from).unwrap_or_else(|| panic!("setup: {from}"));
        text.replace_range(at..at + from.len(), to);
    }
    af_rebuild::read(text.as_bytes()).unwrap_or_else(|error| panic!("setup: {error}"))
}

fn constructs(report: &af_rebuild::Report) -> Vec<&str> {
    report
        .issues
        .iter()
        .map(|issue| issue.construct.as_str())
        .collect()
}

const BALL: &str = "pattern-choice-ball.sacm.xmi";
const AWAY_G3: &str = r#"xmi:id="G3" isCitation="true" citedElement="BG1" assertionDeclaration="asCited"><taggedValue xmi:id="tv_p"><key><value content="assuranceForge.pattern.participant" /></key><content><value lang="en" content="The other means." /></content></taggedValue></argumentElement><argumentElement xmi:type="sacm:Claim" xmi:id="G3x" isAbstract="true">"#;
const OTHER_MODULE: &str = r#"</argumentPackage>
  <argumentPackage xmi:id="pkg_b"><name content="B" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="BG1"><name content="BG1" /></argumentElement>
    <argumentPackage xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_b" implements="pkg_b">
      <argumentElement xmi:type="sacm:Claim" xmi:id="api_BG1" isCitation="true" citedElement="BG1" assertionDeclaration="asCited" />
    </argumentPackage>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;

#[test]
fn rb3_a_choice_with_an_away_alternative_is_said_to_be_the_harnesss_limit() {
    let document = changed(
        BALL,
        &[
            (r#"xmi:id="G3" isAbstract="true">"#, AWAY_G3),
            (
                "</argumentPackage>\n</sacm:AssuranceCasePackage>",
                OTHER_MODULE,
            ),
        ],
    );
    let report = af_rebuild::rebuild(&document);
    let choice = report
        .issues
        .iter()
        .find(|issue| issue.construct == "node Ch1");
    assert_eq!(
        choice.map(|issue| issue.kind),
        Some(af_rebuild::Kind::NotPlanned),
        "{:?}",
        report.issues
    );
    assert!(
        !report
            .issues
            .iter()
            .any(|issue| issue.kind == af_rebuild::Kind::Refused),
        "{:?}",
        report.issues
    );
}

#[test]
fn rb4_an_away_elements_participant_text_is_its_own() {
    // W78: on the away goal, not on what it cites.
    let document = changed(
        BALL,
        &[
            (r#"xmi:id="G3" isAbstract="true">"#, AWAY_G3),
            (
                "</argumentPackage>\n</sacm:AssuranceCasePackage>",
                OTHER_MODULE,
            ),
            (
                r#"source="G2 G3" target="G1" reasoning="Ch1""#,
                r#"source="G2 G3" target="G1""#,
            ),
        ],
    );
    let plan = af_rebuild::plan(&document);
    let at = |step: &af_rebuild::plan::Step| step.construct == "participant@en G3";
    assert!(plan.steps.iter().any(at), "{:?}", plan.steps);
    let whole = af_rebuild::rebuild(&document);
    assert!(
        !constructs(&whole)
            .iter()
            .any(|c| c.starts_with("participant")),
        "{:?}",
        whole.issues
    );
    let mut without = plan.clone();
    without.steps.retain(|step| !at(step));
    let report = af_rebuild::rebuild_by(&document, &without);
    assert!(
        constructs(&report).contains(&"participant G3"),
        "{:?}",
        report.issues
    );
}

#[test]
fn rb4_a_patterns_text_that_is_a_term_is_reported_not_read_as_empty() {
    // L8, in the texts a pattern has: a topic and a ball's label.
    let term = r#"<value xmi:type="sacm:ExpressionLangString" expression="term_hazard" />"#;
    let document = changed(
        BALL,
        &[
            (r#"<value content="1.0" />"#, term),
            (r#"<value lang="en" content="one per hazard" />"#, term),
        ],
    );
    let report = af_rebuild::rebuild(&document);
    for construct in ["term pattern Version", "term multiplicity label Ch1"] {
        assert!(
            constructs(&report).contains(&construct),
            "{construct}: {:?}",
            report.issues
        );
    }
}

#[test]
fn rb4_the_version_of_an_artifact_named_by_a_term_is_compared() {
    let document = changed(
        "evidence.sacm.xmi",
        &[(r#"xmi:id="ART_rig""#, r#"xmi:id="ART_rig" version="7""#)],
    );
    let plan = af_rebuild::plan(&document);
    let mut without = plan.clone();
    without
        .steps
        .iter_mut()
        .filter(|step| step.construct == "artifact version CE2 ART_rig")
        .for_each(|step| {
            if let af_session::Command::SetEvidenceArtifact { text, .. } = &mut step.command {
                "8".clone_into(text);
            }
        });
    let differs = |plan| {
        constructs(&af_rebuild::rebuild_by(&document, plan)).contains(&"artifact CE2 ART_rig")
    };
    assert!(!differs(&plan));
    assert!(differs(&without));
}

#[test]
fn rb4_a_line_drawn_rightly_is_not_taken_by_one_of_another_kind() {
    // G1 has G2 as support and as context; only the context is rebuilt.
    let with = |lines: &str| {
        case(&format!(
            "  <argumentPackage xmi:id=\"pkg_1\">\n{}\n{}\n{lines}\n  </argumentPackage>",
            element("Claim", "G1"),
            element("Claim", "G2"),
        ))
    };
    let context = r#"<argumentElement xmi:type="sacm:AssertedContext" xmi:id="X1" source="G2" target="G1" />"#;
    let support = r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2" target="G1" />"#;
    let sample = with(&format!("{support}{context}"));
    let found: Vec<String> =
        af_rebuild::meaning::compare(&sample, &with(context), &itself(&sample))
            .into_iter()
            .map(|difference| difference.construct)
            .filter(|construct| construct.contains("line "))
            .collect();
    assert_eq!(found, ["line I1 G1>G2"]);
}

#[test]
fn rb4_an_artifact_that_is_evidence_and_covered_stays_one() {
    // The braking example's FMEA, cited as evidence, made an input that the
    // test report covers: SetCovers makes an input of its own.
    let sample = "assurance-forge-braking-example.sacm.xmi";
    let document = changed(
        sample,
        &[
            (
                r#"source="ART_TT" target="IN_PEDAL""#,
                r#"source="ART_TT" target="ART_FMEA""#,
            ),
            (
                r#"<artifactElement xmi:type="sacm:ArtifactAssetRelationship" xmi:id="COV_FMEA_PEDAL""#,
                r#"<artifactElement xmi:type="sacm:ArtifactAssetRelationship" xmi:id="COV_FAR" source="ART_FMEA"><target href="other.xmi#IN" /><taggedValue xmi:id="tv_far"><key><value content="assuranceForge.dependsOn" /></key><content><value content="true" /></content></taggedValue></artifactElement>
    <artifactElement xmi:type="sacm:ArtifactAssetRelationship" xmi:id="COV_FMEA_PEDAL""#,
            ),
        ],
    );
    let id = "ART_FMEA";
    let fmea = document.get(id).unwrap_or_else(|| panic!("setup: {id}"));
    assert!(fmea.version().is_some(), "setup: the FMEA has a version");
    let keyed = xmi_with_key(&document, id);
    let report = af_rebuild::rebuild(&keyed);
    for construct in ["covers ART_TT evidence ART_FMEA", "covers ART_FMEA unread"] {
        assert!(
            constructs(&report).contains(&construct),
            "{construct}: {:?}",
            report.issues
        );
    }
}

/// `document` with the Artifact `id` an input, by the key it is named by.
fn xmi_with_key(document: &sacm::model::Document, id: &str) -> sacm::model::Document {
    let text = sacm::xmi::write(document, &sacm::xmi::WriteOptions::default())
        .unwrap_or_else(|error| panic!("setup: {error}"));
    let open = text
        .find(&format!("xmi:id=\"{id}\""))
        .and_then(|at| text[at..].find("</artifactElement>").map(|end| at + end))
        .unwrap_or_else(|| panic!("setup: {id}"));
    let key = r#"<taggedValue xmi:id="tv_key"><key><value content="assuranceForge.input" /></key><content><value content="fmea" /></content></taggedValue>"#;
    let text = format!("{}{key}{}", &text[..open], &text[open..]);
    af_rebuild::read(text.as_bytes()).unwrap_or_else(|error| panic!("setup: {error}"))
}

#[test]
fn rb4_a_resource_another_piece_makes_is_cited_not_reported() {
    // Sn1 cites R1 and R2, and a location makes one Resource (W45): Sn1
    // makes R2, which no other cites, and R1 is Sn2's, which Sn1 cites
    // after. Sn3's R4 is made by nobody, for Sn3 makes R3.
    let resource = |id: &str| {
        format!(
            r#"    <artifactElement xmi:type="sacm:Resource" xmi:id="{id}"><location xmi:id="l_{id}"><value lang="en" content="reports/{id}.pdf" /></location></artifactElement>"#
        )
    };
    let solution = |id: &str, cites: &str| {
        format!(
            r#"    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="{id}" referencedArtifactElement="{cites}"><description xmi:id="d_{id}"><content><value lang="en" content="Report {id}." /></content></description></argumentElement>"#
        )
    };
    let document = case(&format!(
        r#"  <argumentPackage xmi:id="pkg_1">
    <name content="One" />
{}
{}
{}
{}
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="e1" source="Sn1 Sn2 Sn3" target="G1" />
  </argumentPackage>
  <artifactPackage xmi:id="art_1">
{}
{}
{}
{}
  </artifactPackage>"#,
        element("Claim", "G1"),
        solution("Sn1", "R1 R2"),
        solution("Sn2", "R1"),
        solution("Sn3", "R3 R4"),
        resource("R1"),
        resource("R2"),
        resource("R3"),
        resource("R4"),
    ));
    let report = af_rebuild::rebuild(&document);
    let issues: Vec<(&str, af_rebuild::Kind)> = report
        .issues
        .iter()
        .map(|issue| (issue.construct.as_str(), issue.kind))
        .collect();
    assert_eq!(
        issues,
        [("location Sn3 R4", af_rebuild::Kind::NoCommand)],
        "{:?}",
        report.issues
    );
}

#[test]
fn issue_1362_an_artifact_holding_only_a_name_is_rebuilt_and_its_name_compared() {
    // A1 holds a Japanese name and a version, A2 a name with no language
    // and nothing else, A3 an English name and a date: each is made by its
    // name, version and date set (W53), so nothing is left but A4, a second
    // Artifact Sn1 cites, which no command makes: with none named, a set
    // would change A1.
    let artifacts = r#"  <artifactPackage xmi:id="art_1">
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A1" version="3"><name lang="ja" content="独立評価13" /></artifactElement>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A2"><name content="ART_002" /></artifactElement>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A3" date="2026-12-01"><name lang="en" content="Test plan" /></artifactElement>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A4"><name lang="en" content="Second" /></artifactElement>
  </artifactPackage>"#;
    let body = |artifacts: &str| {
        format!(
            r#"  <argumentPackage xmi:id="pkg_1">
    <name content="One" />
{}
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1" referencedArtifactElement="A1 A4"><description xmi:id="d_Sn1"><content><value lang="en" content="Report one." /></content></description></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn2" referencedArtifactElement="A3"><description xmi:id="d_Sn2"><content><value lang="en" content="Report two." /></content></description></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn3" referencedArtifactElement="A2"><description xmi:id="d_Sn3"><content><value lang="en" content="Report three." /></content></description></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="e1" source="Sn1 Sn2 Sn3" target="G1" />
  </argumentPackage>
{artifacts}"#,
            element("Claim", "G1"),
        )
    };
    let document = case(&body(artifacts));
    let report = af_rebuild::rebuild(&document);
    let issues: Vec<(&str, af_rebuild::Kind)> = report
        .issues
        .iter()
        .map(|issue| (issue.construct.as_str(), issue.kind))
        .collect();
    assert_eq!(
        issues,
        [("artifact Sn1 A4", af_rebuild::Kind::NoCommand)],
        "{:?}",
        report.issues
    );

    // The comparison reads the name, in its language: a name changed, or
    // the same text in another language, is a difference of its own.
    let map: std::collections::HashMap<String, String> = document
        .elements()
        .map(|element| {
            let id = element.id().as_str().to_owned();
            (id.clone(), id)
        })
        .collect();
    for (changed, construct) in [
        (artifacts.replace("ART_002", "ART_003"), "artifact Sn3 A2"),
        (
            artifacts.replace(r#"lang="ja""#, r#"lang="en""#),
            "artifact Sn1 A1",
        ),
    ] {
        let rebuilt = case(&body(&changed));
        let found: Vec<String> = af_rebuild::meaning::compare(&document, &rebuilt, &map)
            .into_iter()
            .map(|difference| difference.construct)
            .collect();
        assert_eq!(found, [construct.to_owned()], "{changed}");
    }
    assert!(af_rebuild::meaning::compare(&document, &document, &map).is_empty());
}

/// #1362 review: a name of spaces alone is no name to set, as the edit
/// trims what it is given: the Artifact is made by its version, and the
/// name set after it names it, not a Name step that made nothing.
#[test]
fn issue_1362_an_artifact_name_of_spaces_alone_is_no_step() {
    let document = case(&format!(
        r#"  <argumentPackage xmi:id="pkg_1">
    <name content="One" />
{}
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1" referencedArtifactElement="A1"><description xmi:id="d_Sn1"><content><value lang="en" content="Report one." /></content></description></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="e1" source="Sn1" target="G1" />
  </argumentPackage>
  <artifactPackage xmi:id="art_1">
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A1" version=" 3 " date="2026-12-01"><name lang="en" content="   " /></artifactElement>
  </artifactPackage>"#,
        element("Claim", "G1"),
    ));
    let report = af_rebuild::rebuild(&document);
    let refused: Vec<&af_rebuild::Issue> = report
        .issues
        .iter()
        .filter(|issue| issue.kind != af_rebuild::Kind::Different)
        .collect();
    assert!(refused.is_empty(), "{:?}", report.issues);
    assert_eq!(report.ran, report.steps, "{:?}", report.blocked);
    let plan = af_rebuild::plan::plan(&document);
    let steps: Vec<&str> = plan
        .steps
        .iter()
        .filter(|step| step.construct.starts_with("artifact "))
        .map(|step| step.construct.as_str())
        .collect();
    assert_eq!(steps, ["artifact version Sn1 A1", "artifact date Sn1 A1"]);
}

#[test]
fn rb4_a_modules_plain_description_is_made_beside_a_term() {
    // pkg_1: a plain first description, a term in its second. The first is
    // made, and only the second is reported, as a further description.
    // pkg_2: a first description with English plain and a term beside it.
    // The English is made, the term reported, as a node's statement is.
    let document = case(&format!(
        r#"  <argumentPackage xmi:id="pkg_1">
    <name content="One" />
    <description xmi:id="d_one"><content><value lang="en" content="One plain." /></content></description>
    <description xmi:id="d_one2"><content><value xmi:type="sacm:ExpressionLangString" lang="en" expression="term_odd" /></content></description>
{}
  </argumentPackage>
  <argumentPackage xmi:id="pkg_2">
    <name content="Two" />
    <description xmi:id="d_two"><content><value lang="en" content="Two plain." /><value xmi:type="sacm:ExpressionLangString" lang="ja" expression="term_odd" /></content></description>
{}
  </argumentPackage>"#,
        element("Claim", "G1"),
        element("Claim", "G2"),
    ));
    let plan = af_rebuild::plan(&document);
    let made: Vec<String> = plan
        .steps
        .iter()
        .filter(|step| af_rebuild::command_kind(&step.command) == "setPackageDescription")
        .map(|step| step.construct.clone())
        .collect();
    assert_eq!(made, ["description@en pkg_1", "description@en pkg_2"]);
    let report = af_rebuild::rebuild(&document);
    let constructs: Vec<&str> = report
        .issues
        .iter()
        .map(|issue| issue.construct.as_str())
        .collect();
    for (construct, count) in [
        ("description pkg_1", 0),
        ("descriptions pkg_1", 1),
        ("description pkg_2", 1),
    ] {
        assert_eq!(
            constructs.iter().filter(|c| **c == construct).count(),
            count,
            "{construct}: {constructs:?}"
        );
    }
}

/// #1602: a term added to another glossary than the sample's is found.
#[test]
fn rb4_a_term_in_another_glossary_is_different() {
    let text = sample_text("terms.sacm.xmi");
    let document = af_rebuild::read(text.as_bytes()).unwrap_or_else(|error| panic!("{error}"));
    let mut plan = af_rebuild::plan(&document);
    let mut moved = String::new();
    for step in &mut plan.steps {
        if let af_session::Command::AddTerm { package, .. } = &mut step.command
            && package.as_deref() == Some("tp_core")
            && moved.is_empty()
        {
            *package = Some("tp_standards".to_owned());
            moved = step.construct.replacen("term ", "term glossary ", 1);
        }
    }
    let found = af_rebuild::rebuild_by(&document, &plan).keys();
    assert!(
        found.contains(&(moved.clone(), "REBUILD-GLOSSARY".to_owned())),
        "{moved}: {found:?}"
    );
}

/// What the browser harness is given (step 2, `ui/e2e/rebuild.spec.ts`):
/// the steps with the ids they make, refused ones said to be, and a
/// comparison that finds a case the same as itself and tells one that is not.
#[test]
fn step_2_the_script_of_a_sample_and_the_comparison_of_what_it_saves() {
    use af_rebuild::gestures::{ScriptOutcome, differences, script};

    let sample = af_rebuild::read(sample_text("evidence.sacm.xmi").as_bytes())
        .unwrap_or_else(|error| panic!("{error}"));
    let script = script(&sample).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(script.second.as_deref(), Some("ja"));
    let ran = |is: fn(&ScriptOutcome) -> bool| {
        script.steps.iter().filter(|step| is(&step.outcome)).count()
    };
    assert!(ran(|outcome| matches!(outcome, ScriptOutcome::Refused { .. })) > 0);
    assert!(ran(|outcome| matches!(outcome, ScriptOutcome::Blocked { .. })) > 0);
    assert!(ran(|outcome| matches!(outcome, ScriptOutcome::Ran { changed: true })) > 0);

    let read =
        |text: &str| af_rebuild::read(text.as_bytes()).unwrap_or_else(|error| panic!("{error}"));
    let rebuilt = read(&script.rebuilt);
    // What a step says it made is in the case made.
    for made in script.steps.iter().filter_map(|step| step.made.as_ref()) {
        assert!(rebuilt.get(made).is_some(), "{made} is not in the case");
    }
    assert_eq!(differences(&rebuilt, &rebuilt), Vec::<String>::new());
    let reworded = script
        .rebuilt
        .replace("Loss of braking is mitigated.", "Loss of braking is rare.");
    assert_eq!(differences(&rebuilt, &read(&reworded)).len(), 1);
    assert!(!differences(&rebuilt, &read(&script.started)).is_empty());
}

/// The plan as a user makes it by hand, a second top goal of a module moved
/// there and a pattern's parameters declared last, makes the case the plan of step 1 makes: the same gaps, and no
/// other.
#[test]
fn step_2_what_is_made_by_hand_has_the_gaps_of_step_1() {
    use af_rebuild::gestures::by_hand;

    let (mut moved, mut declared) = (0, 0);
    for sample in af_rebuild::SAMPLES {
        let document = af_rebuild::read(sample_text(sample).as_bytes())
            .unwrap_or_else(|error| panic!("{sample}: {error}"));
        let plan = af_rebuild::plan(&document);
        let hand = by_hand(plan.clone());
        if hand.steps == plan.steps {
            continue;
        }
        if plan.pattern {
            declared += 1;
        } else {
            moved += 1;
        }
        let named = |report: af_rebuild::Report| -> Vec<(String, String)> {
            report
                .issues
                .into_iter()
                .map(|issue| (issue.construct, issue.code))
                .collect()
        };
        assert_eq!(
            named(af_rebuild::rebuild_by(&document, &hand)),
            named(af_rebuild::rebuild_by(&document, &plan)),
            "{sample}"
        );
    }
    assert!(moved > 0, "no sample has a second top goal");
    assert!(declared > 0, "no pattern file has a parameter");
}

/// #1772: a case written in English whose own name and glossary's are in
/// Japanese holds no second language (LG4); the user who names them so has
/// chosen Japanese for the session, and so does the rebuild.
#[test]
fn issue_1772_packages_named_in_another_language_are_rebuilt() {
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case_1">
  <name lang="ja" content="事例" />
  <argumentPackage xmi:id="pkg_1">
    <name content="One" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1">
      <name content="G1" />
      <description xmi:id="d_G1"><content><value lang="en" content="S" /></content></description>
    </argumentElement>
  </argumentPackage>
  <terminologyPackage xmi:id="tp">
    <name lang="ja" content="用語集" />
  </terminologyPackage>
</sacm:AssuranceCasePackage>
"#;
    let document =
        af_rebuild::read(text.as_bytes()).unwrap_or_else(|error| panic!("setup: {error}"));
    let report = af_rebuild::rebuild(&document);
    assert!(report.issues.is_empty(), "{:?}", report.issues);
}
