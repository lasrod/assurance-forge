//! What a change affects (WC6, WC7 of `docs/roadmap/change-impact.md`):
//! the braking example with design baseline 4.3, and small changes of it.

use af_changes::{ChangeFile, Compared, Impact, ReportImpact, State, impact, read};
use af_gsn::view::view;
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};

fn repository(path: &str) -> String {
    let path = format!("{}/../../testdata/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn example() -> String {
    repository("sacm/assurance-forge-braking-example.sacm.xmi")
}

/// The example with TT-12 of the hydraulic backup alone: a report of one thing.
fn of_the_backup_alone() -> String {
    let mut text = example();
    for part in ["BCU", "PEDAL", "ACT", "FMEA"] {
        let from = text
            .find(&format!(
                r#"<artifactElement xmi:type="sacm:ArtifactAssetRelationship" xmi:id="COV_TT_{part}""#
            ))
            .unwrap_or_else(|| panic!("setup: TT-12 covers {part}"));
        let end = "</artifactElement>";
        let to = text[from..]
            .find(end)
            .unwrap_or_else(|| panic!("setup: {part} ends"));
        text.replace_range(from..from + to + end.len(), "");
    }
    text
}

fn document(text: &str) -> Document {
    match xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: a strict read refused it: {error:?}"),
    }
}

fn baseline() -> ChangeFile {
    read(repository("changes/braking-baseline-4.3.changes.json").as_bytes())
        .unwrap_or_else(|error| panic!("setup: {error}"))
}

fn of(text: &str, file: &ChangeFile) -> Impact {
    let document = document(text);
    impact(&document, &view(&document, "en"), file)
}

fn report<'i>(impact: &'i Impact, artifact: &str) -> &'i ReportImpact {
    impact
        .reports
        .iter()
        .find(|report| report.artifact == artifact)
        .unwrap_or_else(|| panic!("no report {artifact}"))
}

/// `text` with `from`, which it holds once, as `to`.
fn with(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "setup: {from}");
    text.replace(from, to)
}

#[test]
fn a_new_control_unit_asks_for_five_reports_and_what_rests_on_them() {
    let impact = of(&example(), &baseline());
    let states: Vec<(&str, State)> = impact
        .reports
        .iter()
        .map(|report| (report.artifact.as_str(), report.state))
        .collect();
    let mut sorted = states.clone();
    sorted.sort_by_key(|(id, _)| *id);
    assert_eq!(
        sorted,
        [
            ("ART_CL", State::LookAgain),
            ("ART_DFA", State::LookAgain),
            ("ART_FIT", State::LookAgain),
            ("ART_FMEA", State::LookAgain),
            ("ART_FR", State::NotKnown),
            ("ART_HARA", State::NotAffected),
            ("ART_INV", State::NotKnown),
            ("ART_RR", State::NotAffected),
            ("ART_TT", State::LookAgain),
        ]
    );
    let again = || {
        impact
            .reports
            .iter()
            .filter(|report| report.state == State::LookAgain)
    };
    let solutions: usize = again().map(|report| report.evidence.len()).sum();
    assert_eq!(solutions, 11);
    let shown = document(&example());
    let shown = view(&shown, "en");
    let goals: std::collections::BTreeSet<&str> = again()
        .flat_map(|report| &report.rests)
        .filter(|id| {
            shown.nodes.iter().any(|node| {
                node.id == **id && node.kind == af_gsn::view::NodeKind::Goal && node.away.is_none()
            })
        })
        .map(String::as_str)
        .collect();
    assert_eq!(goals.len(), 14, "{goals:?}");
    assert!(goals.contains("G1"), "through the away goal: {goals:?}");
    assert!(impact.no_report.is_empty());
    assert!(impact.unused.is_empty());

    let fit = report(&impact, "ART_FIT");
    assert_eq!(fit.evidence, ["Sn1", "Sn4"]);
    let unit = &fit.inputs[0];
    assert_eq!(unit.key.as_deref(), Some("brake-control-unit"));
    assert_eq!(unit.examined, ["4.2"]);
    assert_eq!(unit.now.as_deref(), Some("4.3"));
    assert_eq!(unit.note.as_deref(), Some("New processor and its software"));
    assert_eq!(unit.compared, Compared::Changed);
    assert_eq!(fit.inputs[1].compared, Compared::Same);
}

/// Only what a report is under rests on it, with the lines between.
#[test]
fn what_rests_on_a_report_is_above_it_and_nothing_beside_it() {
    let impact = of(&example(), &baseline());
    let analysis = report(&impact, "ART_DFA");
    assert_eq!(analysis.evidence, ["Sn3"]);
    assert_eq!(analysis.rests, ["G1", "S1", "G2", "S2", "G5"]);
    // The lines alone that lead there, not those of the same relationships
    // to what is beside it.
    let mut lines: Vec<(&str, &str)> = analysis
        .lines
        .iter()
        .map(|line| (line.from.as_str(), line.to.as_str()))
        .collect();
    lines.sort_unstable();
    assert_eq!(
        lines,
        [
            ("G1", "S1"),
            ("G2", "S2"),
            ("G5", "Sn3"),
            ("S1", "G2"),
            ("S2", "G5")
        ]
    );
}

#[test]
fn what_the_file_does_not_name_is_not_known_never_the_same() {
    let mut file = baseline();
    file.inputs.retain(|input| input.key != "hydraulic-backup");
    let impact = of(&of_the_backup_alone(), &file);
    assert_eq!(report(&impact, "ART_TT").state, State::NotKnown);
    // One thing changed is enough, whatever else is not known.
    assert_eq!(report(&impact, "ART_DFA").state, State::LookAgain);
    // One thing the same is not enough while another is not known.
    file.inputs
        .retain(|input| input.key != "brake-control-unit");
    let impact = of(&example(), &file);
    let fit = report(&impact, "ART_CL");
    assert!(
        fit.inputs
            .iter()
            .any(|input| input.compared == Compared::Same)
    );
    assert_eq!(fit.state, State::NotKnown);
}

#[test]
fn an_older_version_is_a_change_too_and_a_key_nobody_covers_is_said() {
    let mut file = baseline();
    file.inputs[0].version = "4.1".to_owned();
    file.inputs[1].key = "pedal-sensor".to_owned();
    let impact = of(&example(), &file);
    assert_eq!(report(&impact, "ART_FIT").state, State::LookAgain);
    assert_eq!(impact.unused, ["pedal-sensor"]);
}

/// A thing examined with no version recorded: the file cannot be compared.
#[test]
fn a_version_the_case_does_not_say_is_not_known() {
    let text = with(
        &of_the_backup_alone(),
        r#"xmi:id="IN_HYD" version="4.2""#,
        r#"xmi:id="IN_HYD""#,
    );
    assert_eq!(
        report(&of(&text, &baseline()), "ART_TT").state,
        State::NotKnown
    );
}

/// A report that examined the version proposed beside the old one has
/// examined what is proposed.
#[test]
fn a_report_of_both_versions_is_not_affected() {
    let text = with(
        &of_the_backup_alone(),
        r#"xmi:id="COV_TT_HYD" source="ART_TT" target="IN_HYD""#,
        r#"xmi:id="COV_TT_HYD" source="ART_TT" target="IN_HYD IN_HYD2""#,
    );
    let text = with(
        &text,
        r#"<artifactElement xmi:type="sacm:Artifact" xmi:id="IN_OC""#,
        r#"<artifactElement xmi:type="sacm:Artifact" xmi:id="IN_HYD2" version="5.0"><name content="Backup"/><taggedValue xmi:id="tv_h2"><key><value content="assuranceForge.input"/></key><content><value content="hydraulic-backup"/></content></taggedValue></artifactElement><artifactElement xmi:type="sacm:Artifact" xmi:id="IN_OC""#,
    );
    let mut file = baseline();
    file.inputs[3].version = "5.0".to_owned();
    let impact = of(&text, &file);
    let track = report(&impact, "ART_TT");
    assert_eq!(track.inputs[0].examined, ["4.2", "5.0"]);
    assert_eq!(track.state, State::NotAffected);
    // The other reports on it examined 4.2 alone.
    assert_eq!(report(&impact, "ART_DFA").state, State::LookAgain);
}

/// INV-118 answers the doubt FR-118 raised of G6: G6 stands on the answer.
/// The doubt is defeated, so nothing rests on its own evidence.
#[test]
fn what_a_doubt_was_about_rests_on_its_answer() {
    let impact = of(&example(), &baseline());
    let answer = report(&impact, "ART_INV");
    assert!(answer.rests.contains(&"CG2".to_owned()), "{answer:?}");
    assert!(answer.rests.contains(&"G6".to_owned()), "{answer:?}");
    assert!(answer.rests.contains(&"G1".to_owned()), "{answer:?}");
    assert!(!answer.rests.contains(&"CG1".to_owned()), "{answer:?}");
    assert!(report(&impact, "ART_FR").rests.is_empty());
}

/// A Solution that cites no report has nothing to say what it covers.
#[test]
fn evidence_without_a_report_is_listed_as_such() {
    let text = repository("sacm/sacm_example_core_argument.sacm.xmi");
    let impact = of(&text, &baseline());
    let document = document(&text);
    let solutions = view(&document, "en")
        .nodes
        .iter()
        .filter(|node| node.kind == af_gsn::view::NodeKind::Solution)
        .count();
    let cited: usize = impact
        .reports
        .iter()
        .map(|report| report.evidence.len())
        .sum();
    assert!(solutions > 0);
    assert!(impact.no_report.len() + cited >= solutions);
    assert!(!impact.above_unknown.is_empty());
    assert!(of(&example(), &baseline()).above_unknown.is_empty());
    assert_eq!(impact.unused.len(), 6);
}

/// Through a contract: the consumer's goal in one module is supported there
/// by the provider's in another, and rests on its evidence.
#[test]
fn what_a_contract_supports_rests_on_the_providers_evidence() {
    let text = repository("sacm/contract.sacm.xmi");
    let text = with(
        &text,
        r#"xmi:type="sacm:ArtifactReference" xmi:id="BSn1""#,
        r#"xmi:type="sacm:ArtifactReference" xmi:id="BSn1" referencedArtifactElement="ART""#,
    );
    let text = with(
        &text,
        "</sacm:AssuranceCasePackage>",
        r#"<artifactPackage xmi:id="pkg_art"><name content="Documents"/><artifactElement xmi:type="sacm:Artifact" xmi:id="ART" version="1"><name content="Brake test"/></artifactElement></artifactPackage></sacm:AssuranceCasePackage>"#,
    );
    let impact = of(&text, &baseline());
    let test = report(&impact, "ART");
    assert_eq!(test.state, State::NotKnown);
    assert!(test.rests.contains(&"BG1".to_owned()), "{test:?}");
    assert!(test.rests.contains(&"G2".to_owned()), "{test:?}");
    assert!(test.rests.contains(&"G1".to_owned()), "{test:?}");
    assert!(!test.rests.contains(&"G3".to_owned()), "{test:?}");
}

// What a review of the first version found it missed: each is evidence that
// would have been shown as not affected, or not shown at all.

fn rests(impact: &Impact, artifact: &str, id: &str) -> bool {
    report(impact, artifact).rests.iter().any(|node| node == id)
}

#[test]
fn evidence_whose_challenge_is_not_drawn_is_still_evidence() {
    // Sn3 only challenges, and what it challenges is a line with no edge: the
    // challenge is not drawn, so Sn3 is neutral and joined to nothing (R9,
    // R11). The file still uses its report as evidence.
    let text = argued(
        &with(
            &example(),
            r#"source="Sn3" target="G5""#,
            r#"source="Sn3" target="nothing" isCounter="true""#,
        ),
        &package_of("G2"),
        r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="nothing" source="gone" target="nowhere"/>"#,
    );
    let shown = document(&text);
    let drawn = view(&shown, "en");
    assert!(
        drawn
            .nodes
            .iter()
            .any(|node| node.id == "Sn3" && node.kind == af_gsn::view::NodeKind::Neutral),
        "setup: Sn3 is drawn neutral"
    );
    assert!(
        !drawn
            .edges
            .iter()
            .any(|edge| edge.from == "Sn3" || edge.to == "Sn3"),
        "setup: no line of Sn3 is drawn"
    );
    let impact = of(&text, &baseline());
    let analysis = report(&impact, "ART_DFA");
    assert_eq!(analysis.evidence, ["Sn3"]);
    assert_eq!(analysis.state, State::LookAgain);
    assert_eq!(impact.unused, of(&example(), &baseline()).unused);
}

/// `text` with `more` among the elements of the argument package `package`.
fn argued(text: &str, package: &str, more: &str) -> String {
    let at = text
        .find(&format!(r#"xmi:id="{package}""#))
        .unwrap_or_else(|| panic!("setup: {package}"));
    let end = at
        + text[at..]
            .find("</argumentPackage>")
            .unwrap_or_else(|| panic!("setup: {package} ends"));
    // Before a package inside it, which would end first.
    format!("{}{more}{}", &text[..end], &text[end..])
}

/// `text` with `more` among its documents.
fn documents(text: &str, more: &str) -> String {
    with(
        text,
        r#"<artifactElement xmi:type="sacm:Artifact" xmi:id="IN_BCU""#,
        &format!(r#"{more}<artifactElement xmi:type="sacm:Artifact" xmi:id="IN_BCU""#),
    )
}

/// The SACM id of the package that holds `id` in the example.
fn package_of(id: &str) -> String {
    af_gsn::view::argument_package_of(&document(&example()), id)
        .unwrap_or_else(|| panic!("setup: {id}"))
}

#[test]
fn a_goal_a_module_reference_supports_rests_on_what_is_in_the_module() {
    let (module, here) = (package_of("FG1"), package_of("G9"));
    let text = argued(
        &example(),
        &here,
        &format!(
            r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="ref_fmea" referencedArtifactElement="{module}"><name content=""/></argumentElement><argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="ev_ref" source="ref_fmea" target="G9"/>"#
        ),
    );
    let impact = of(&text, &baseline());
    assert!(rests(&impact, "ART_FMEA", "ref_fmea"), "{impact:#?}");
    assert!(rests(&impact, "ART_FMEA", "G9"));
    assert!(!rests(&impact, "ART_DFA", "G9"));
}

#[test]
fn something_covered_in_another_file_is_not_known() {
    let text = with(
        &example(),
        r#"xmi:id="COV_HARA_OC" source="ART_HARA" target="IN_OC">"#,
        r#"xmi:id="COV_HARA_OC" source="ART_HARA"><target href="parts.sacm.xmi#unit"/><target href="\#IN_OC"/>"#,
    )
    .replace("\\#IN_OC", "#IN_OC");
    let impact = of(&text, &baseline());
    let hazards = report(&impact, "ART_HARA");
    assert!(hazards.unread, "{hazards:?}");
    assert_eq!(hazards.state, State::NotKnown);
}

#[test]
fn evidence_drawn_neutral_is_still_evidence() {
    // Context elsewhere too, so that it is neither (R11).
    let text = argued(
        &example(),
        &package_of("G2"),
        r#"<argumentElement xmi:type="sacm:AssertedContext" xmi:id="ctx_Sn3" source="Sn3" target="G2"/>"#,
    );
    let shown = document(&text);
    assert!(
        view(&shown, "en")
            .nodes
            .iter()
            .any(|node| node.id == "Sn3" && node.kind == af_gsn::view::NodeKind::Neutral),
        "setup: Sn3 is drawn neutral"
    );
    let impact = of(&text, &baseline());
    let analysis = report(&impact, "ART_DFA");
    assert_eq!(analysis.evidence, ["Sn3"]);
    assert_eq!(analysis.state, State::LookAgain);
    assert!(rests(&impact, "ART_DFA", "G5"));
}

#[test]
fn evidence_in_another_file_is_said_to_be_elsewhere() {
    // The report itself in another file, beside one that is here.
    let text = with(
        &example(),
        r#"xmi:id="HSn1" referencedArtifactElement="ART_HARA RES_HSn1">"#,
        r##"xmi:id="HSn1"><referencedArtifactElement href="#ART_HARA"/><referencedArtifactElement href="#RES_HSn1"/><referencedArtifactElement href="other.sacm.xmi#rep"/>"##,
    );
    let impact = of(&text, &baseline());
    assert_eq!(impact.elsewhere, ["HSn1"]);
    assert!(impact.no_report.is_empty());
    // What rests on it is said, as for a report: through the module to the top.
    assert_eq!(
        impact.above_unknown,
        ["G1", "S1", "away_HG1", "HG1", "HS1", "HG2"]
    );

    // An argument in another file, read or not.
    let impact = of(&repository("sacm/linked-case.sacm.xmi"), &baseline());
    assert!(!impact.elsewhere.is_empty(), "{impact:?}");
}

#[test]
fn a_report_the_file_names_by_its_own_key_is_compared_itself() {
    let text = with(
        &example(),
        r#"<name lang="en" content="Hazard analysis HARA-BRK-01" />"#,
        r#"<name lang="en" content="Hazard analysis HARA-BRK-01" /><taggedValue xmi:id="tv_hara"><key><value content="assuranceForge.input"/></key><content><value content="hara"/></content></taggedValue>"#,
    );
    let mut file = baseline();
    // Not named, it is as before.
    assert_eq!(
        report(&of(&text, &file), "ART_HARA").state,
        State::NotAffected
    );
    file.inputs[1].key = "hara".to_owned();
    file.inputs[1].version = "E".to_owned();
    let impact = of(&text, &file);
    let hazards = report(&impact, "ART_HARA");
    assert_eq!(hazards.state, State::LookAgain);
    assert_eq!(hazards.inputs[0].examined, ["D"]);
    assert!(hazards.inputs[0].itself && !hazards.inputs[1].itself);
    assert!(impact.unused.is_empty(), "{:?}", impact.unused);
}

#[test]
fn a_version_not_said_is_not_hidden_by_another_that_is() {
    let text = documents(
        &of_the_backup_alone(),
        r#"<artifactElement xmi:type="sacm:Artifact" xmi:id="IN_HYD0"><name content="Backup"/><taggedValue xmi:id="tv_h0"><key><value content="assuranceForge.input"/></key><content><value content="hydraulic-backup"/></content></taggedValue></artifactElement>"#,
    );
    let text = with(
        &text,
        r#"source="ART_TT" target="IN_HYD""#,
        r#"source="ART_TT" target="IN_HYD IN_HYD0""#,
    );
    let impact = of(&text, &baseline());
    let track = report(&impact, "ART_TT");
    assert!(track.inputs[0].unversioned);
    assert_eq!(track.state, State::NotKnown);
    // Changed all the same, if the version known is.
    let mut file = baseline();
    file.inputs[3].version = "4.3".to_owned();
    assert_eq!(report(&of(&text, &file), "ART_TT").state, State::LookAgain);
}

/// Table 1:4-1 lets an away goal stand in context in place of a
/// justification: what it is context of rests on its argument.
#[test]
fn what_an_away_goal_is_context_of_rests_on_it() {
    let shown = document(&example());
    let shown = view(&shown, "en");
    let away = shown
        .nodes
        .iter()
        .find(|node| node.away.as_ref().is_some_and(|away| away.cites == "FG1"))
        .unwrap_or_else(|| panic!("setup: an away FG1"));
    let text = argued(
        &example(),
        &package_of("G9"),
        &format!(
            r#"<argumentElement xmi:type="sacm:AssertedContext" xmi:id="ctx_away" source="{}" target="G9"/>"#,
            away.id
        ),
    );
    assert!(rests(&of(&text, &baseline()), "ART_FMEA", "G9"));
}

/// S2 is the reasoning of two inferences: a premise of the one is not one of
/// the other.
#[test]
fn a_strategy_of_two_inferences_carries_each_apart() {
    let text = example();
    let inference = text
        .find(r#"xmi:id="I3""#)
        .unwrap_or_else(|| panic!("setup: I3"));
    let from = text[inference..]
        .find(r#"reasoning="S3""#)
        .unwrap_or_else(|| panic!("setup: I3's Strategy"))
        + inference;
    let text = format!(
        r#"{}reasoning="S2"{}"#,
        &text[..from],
        &text[from + r#"reasoning="S3""#.len()..]
    );
    let impact = of(&text, &baseline());
    assert!(rests(&impact, "ART_DFA", "G2"));
    assert!(!rests(&impact, "ART_DFA", "G7"), "{impact:#?}");
    assert!(rests(&impact, "ART_TT", "G7"));
}

/// A confidence argument of a line that is defeated is of nothing.
#[test]
fn the_confidence_in_a_line_counts_while_the_line_does() {
    let link = r#"<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="ev_conf" source="Sn3" target="ACP1"/>"#;
    let here = package_of("G5");
    let text = argued(&example(), &here, link);
    assert!(rests(&of(&text, &baseline()), "ART_DFA", "G3"));
    let text = with(
        &text,
        r#"xmi:id="E1""#,
        r#"xmi:id="E1" assertionDeclaration="defeated""#,
    );
    assert!(!rests(&of(&text, &baseline()), "ART_DFA", "G3"));
}

/// `Sn3` repeated in the module of FG2.
#[test]
fn an_away_solution_that_repeats_the_evidence_is_said_to() {
    let text = argued(
        &example(),
        &package_of("FG2"),
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="away_Sn3" isCitation="true" citedElement="Sn3"><name content=""/></argumentElement><argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="ev_away" source="away_Sn3" target="FG2"/>"#,
    );
    let impact = of(&text, &baseline());
    let analysis = report(&impact, "ART_DFA");
    assert_eq!(analysis.repeats, ["away_Sn3"], "{analysis:?}");
    assert_eq!(analysis.evidence, ["Sn3"]);
    assert!(analysis.rests.iter().any(|node| node == "FG2"));
    assert!(!analysis.rests.iter().any(|node| node == "away_Sn3"));

    // Citing no report, nothing is known of it, here or there.
    let start = text.find(r#"xmi:id="Sn3""#).expect("setup: Sn3");
    let end = start + text[start..].find('>').expect("setup: Sn3's tag");
    let (before, cites) = text[start..end]
        .split_once(r#" referencedArtifactElement=""#)
        .expect("setup: Sn3 cites a report");
    let after = cites.split_once('"').expect("setup: its value").1;
    let text = format!("{}{before}{after}{}", &text[..start], &text[end..]);
    let impact = of(&text, &baseline());
    assert_eq!(impact.no_report, ["Sn3"]);
    assert_eq!(impact.unknown_repeats, ["away_Sn3"]);
    assert!(!impact.above_unknown.contains(&"away_Sn3".to_owned()));
    assert!(impact.above_unknown.contains(&"FG2".to_owned()));
}

/// GSN v3 Table 1:4-2 lets an away goal be context of a Strategy too: the
/// goal above the Strategy rests on it (WC7, #1772).
#[test]
fn what_an_away_goal_is_context_of_a_strategy_of_rests_on_it() {
    let shown = document(&example());
    let shown = view(&shown, "en");
    let away = shown
        .nodes
        .iter()
        .find(|node| node.away.as_ref().is_some_and(|away| away.cites == "FG1"))
        .unwrap_or_else(|| panic!("setup: an away FG1"));
    assert!(!rests(&of(&example(), &baseline()), "ART_FMEA", "G7"));
    let text = argued(
        &example(),
        &package_of("S3"),
        &format!(
            r#"<argumentElement xmi:type="sacm:AssertedContext" xmi:id="ctx_away" source="{}" target="S3"/>"#,
            away.id
        ),
    );
    let impact = of(&text, &baseline());
    assert!(rests(&impact, "ART_FMEA", "S3"), "{impact:#?}");
    assert!(rests(&impact, "ART_FMEA", "G7"), "{impact:#?}");
}

/// The same of a doubt about a Strategy that was answered: the goal above
/// the Strategy rests on the answer's evidence (#1772).
#[test]
fn what_an_answered_doubt_of_a_strategy_was_about_rests_on_the_answer() {
    let text = argued(
        &example(),
        &package_of("S3"),
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="DG" assertionDeclaration="defeated"><name content=""/></argumentElement><argumentElement xmi:type="sacm:Claim" xmi:id="AG"><name content=""/></argumentElement><argumentElement xmi:type="sacm:AssertedInference" xmi:id="K1" source="DG" target="S3" isCounter="true"/><argumentElement xmi:type="sacm:AssertedInference" xmi:id="K2" source="AG" target="DG" isCounter="true"/><argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="ev_answer" source="Sn3" target="AG"/>"#,
    );
    let impact = of(&text, &baseline());
    assert!(rests(&impact, "ART_DFA", "S3"), "{impact:#?}");
    assert!(rests(&impact, "ART_DFA", "G7"), "{impact:#?}");
}

/// Counter-evidence that stands on an answer is what rests on it, no repeat
/// of it: only an away Solution repeats another (#1772).
#[test]
fn counter_evidence_is_no_repeat_of_what_it_rests_on() {
    let text = argued(
        &example(),
        &package_of("G5"),
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="CSn"><name content=""/></argumentElement><argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="K0" source="CSn" target="G5" isCounter="true"/><argumentElement xmi:type="sacm:Claim" xmi:id="DG" assertionDeclaration="defeated"><name content=""/></argumentElement><argumentElement xmi:type="sacm:Claim" xmi:id="AG"><name content=""/></argumentElement><argumentElement xmi:type="sacm:AssertedInference" xmi:id="K1" source="DG" target="CSn" isCounter="true"/><argumentElement xmi:type="sacm:AssertedInference" xmi:id="K2" source="AG" target="DG" isCounter="true"/><argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="ev_answer" source="Sn3" target="AG"/>"#,
    );
    let impact = of(&text, &baseline());
    let analysis = report(&impact, "ART_DFA");
    assert_eq!(analysis.repeats, Vec::<String>::new());
    assert!(rests(&impact, "ART_DFA", "CSn"), "{analysis:?}");
}

/// An away Solution repeats the evidence it cites, and no other: of evidence
/// whose doubt was answered, it rests on the answer as that does (#1772).
#[test]
fn an_away_solution_repeats_what_it_cites_alone() {
    let text = argued(
        &example(),
        &package_of("G5"),
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="OSn"><name content=""/></argumentElement><argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="K0" source="OSn" target="G5"/><argumentElement xmi:type="sacm:Claim" xmi:id="DG" assertionDeclaration="defeated"><name content=""/></argumentElement><argumentElement xmi:type="sacm:Claim" xmi:id="AG"><name content=""/></argumentElement><argumentElement xmi:type="sacm:AssertedInference" xmi:id="K1" source="DG" target="OSn" isCounter="true"/><argumentElement xmi:type="sacm:AssertedInference" xmi:id="K2" source="AG" target="DG" isCounter="true"/><argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="ev_answer" source="Sn3" target="AG"/>"#,
    );
    let text = argued(
        &text,
        &package_of("FG2"),
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="away_OSn" isCitation="true" citedElement="OSn"><name content=""/></argumentElement><argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="ev_away" source="away_OSn" target="FG2"/>"#,
    );
    let impact = of(&text, &baseline());
    let analysis = report(&impact, "ART_DFA");
    assert_eq!(analysis.repeats, Vec::<String>::new());
    assert!(rests(&impact, "ART_DFA", "OSn"), "{analysis:?}");
    assert!(rests(&impact, "ART_DFA", "away_OSn"), "{analysis:?}");
}
