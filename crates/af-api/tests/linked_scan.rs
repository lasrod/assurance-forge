//! Whether the file names anything by an href (`af_registers::edit::hrefs`)
//! reads every element, so the problems list asks it at most once, and not
//! at all in a file with no Artifact or Resource nothing cites (#1407). Alone in its
//! test binary: the count is shared by every test that runs beside it.

use std::sync::atomic::Ordering;

use af_api::Core;
use af_api::contract::OpenResult;
use af_layout::Style;
use af_registers::edit::SCANS;

/// A case of `artifacts` Artifacts, the first cited and the rest by nothing.
fn case(artifacts: usize) -> String {
    let held: String = (0..artifacts)
        .map(|at| {
            format!(r#"<artifactElement xmi:type="sacm:Artifact" xmi:id="A{at}"><name content="Report {at}"/></artifactElement>"#)
        })
        .collect();
    let cited = if artifacts > 0 {
        r#" referencedArtifactElement="A0""#
    } else {
        ""
    };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1"{cited}><name content="Sn1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1" source="Sn1" target="G1"><name content="AE1"/></argumentElement>
  </argumentPackage>
  <artifactPackage xmi:id="a"><name content="A"/>{held}</artifactPackage>
</sacm:AssuranceCasePackage>"#
    )
}

/// The reads one problem list makes of `text`, and its AF-REG-005 count.
fn scans(text: &str) -> (usize, usize) {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(matches!(
        core.open(text.as_bytes()),
        OpenResult::Opened { .. }
    ));
    let before = SCANS.load(Ordering::Relaxed);
    let list = core.problems().unwrap_or_else(|| panic!("problems"));
    let uncited = list
        .problems
        .iter()
        .filter(|problem| problem.code == "AF-REG-005")
        .count();
    (SCANS.load(Ordering::Relaxed) - before, uncited)
}

#[test]
fn the_problems_list_reads_whether_the_file_names_anything_by_href_at_most_once() {
    // Fifty Artifacts nothing cites, each with its problem and its repair:
    // one read for the whole list, not one each.
    assert_eq!(scans(&case(51)), (1, 50));
    // All cited, or none held: not read at all.
    assert_eq!(scans(&case(1)), (0, 0));
    assert_eq!(scans(&case(0)), (0, 0));
}
