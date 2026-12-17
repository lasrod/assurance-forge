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
    // challenged: the line's connect is planned before the challenge, which
    // names it.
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
    assert!(at("line i1 G1>G2") < at("node CG1"));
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
