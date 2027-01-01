//! Move to Module… through the core (W105, #1359): the dialog's modules,
//! each with why it cannot take the node, the move asked at the revision
//! the dialog was opened at, its undo, and its refusals as codes.

use af_api::Core;
use af_api::contract::{EditResult, OpenResult};
use af_layout::Style;

/// `G1` of `vehicle` supported by `G2`, with the evidence `Sn1`; `braking`
/// holds its own `Sn1` (an identifier) and `G3`; `stack` holds a module.
const CASE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name lang="en" content="Brakes"/>
  <argumentPackage xmi:id="vehicle"><name content="Vehicle"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1"><name content="Sn1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i1" source="G2" target="G1"><name content="i1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="e1" source="Sn1" target="G2"><name content="e1"/></argumentElement>
  </argumentPackage>
  <argumentPackage xmi:id="braking"><name content="Braking"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G3"><name content="G3"/></argumentElement>
  </argumentPackage>
  <argumentPackage xmi:id="brakes_2"><name content="Brakes2"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="B_Sn1"><name content="B_Sn1"/><taggedValue xmi:id="tv_b"><key><value content="assuranceForge.gsn.identifier"/></key><content><value content="Sn1"/></content></taggedValue></argumentElement>
  </argumentPackage>
  <argumentPackage xmi:id="stack"><name content="Stack"/>
    <argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="inner"><name content="Inner"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;

fn opened() -> Core {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(CASE.as_bytes()), OpenResult::Opened { .. }),
        "setup"
    );
    core
}

fn refused(result: &EditResult, code: &str) {
    assert!(
        matches!(result, EditResult::Refused { code: given } if given == code),
        "{code}: {result:?}"
    );
}

#[test]
fn the_dialog_lists_the_modules_and_the_move_is_one_undo_step() {
    let mut core = opened();
    let targets = core.module_targets("G2").expect("open");
    assert_eq!(targets.refusal, None);
    assert_eq!(targets.from.as_deref(), Some("vehicle"));
    assert_eq!(targets.nodes, ["G2", "Sn1"]);
    let listed: Vec<(&str, &str, Option<&str>)> = targets
        .modules
        .iter()
        .map(|module| {
            (
                module.package.as_str(),
                module.identifier.as_str(),
                module.refusal.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        listed,
        [
            ("vehicle", "Vehicle", Some("AF-EDIT-019")),
            ("braking", "Braking", None),
            ("brakes_2", "Brakes2", Some("AF-EDIT-140")),
            ("stack", "Stack", Some("AF-EDIT-086")),
            ("inner", "Inner", None),
        ]
    );
    // Asked at another revision: refused, as every dialog's answer is.
    refused(
        &core.move_to_module("G2", "braking", targets.revision + 1),
        "AF-EDIT-009",
    );
    refused(
        &core.move_to_module("G2", "brakes_2", targets.revision),
        "AF-EDIT-140",
    );
    let before = core.revision();
    match core.move_to_module("G2", "braking", targets.revision) {
        EditResult::Applied { element, .. } => assert_eq!(element.as_deref(), Some("G2")),
        other => panic!("{other:?}"),
    }
    assert_eq!(core.revision(), before + 1);
    let moved = core.module_targets("G2").expect("open");
    assert_eq!(moved.from.as_deref(), Some("braking"));
    // Undone in one step: back in its module.
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    let back = core.module_targets("G2").expect("open");
    assert_eq!(back.from.as_deref(), Some("vehicle"));
}

#[test]
fn a_line_is_not_a_node_to_move() {
    let core = opened();
    let targets = core.module_targets("i1").expect("open");
    assert_eq!(targets.refusal.as_deref(), Some("AF-EDIT-011"));
    assert!(targets.modules.is_empty());
}

#[test]
fn a_target_names_the_away_elements_the_move_leaves_citing_what_is_not_public() {
    // #1771: Vehicle's away goal cites SG1 of Steering, which has no
    // interface; Braking has one, which does not publish SG1. The dialog
    // names it, and the move is made once the user has confirmed.
    let path = format!(
        "{}/../../testdata/sacm/modular-public.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(&bytes), OpenResult::Opened { .. }),
        "setup"
    );
    let targets = core.module_targets("SG1").expect("open");
    let braking = targets
        .modules
        .iter()
        .find(|module| module.package == "pkg_braking")
        .expect("listed");
    assert_eq!(braking.refusal, None);
    let named: Vec<(&str, &str)> = braking
        .unpublished
        .iter()
        .map(|citer| (citer.id.as_str(), citer.module.as_str()))
        .collect();
    assert_eq!(named, [("away_steering", "Vehicle")]);
    assert!(matches!(
        core.move_to_module("SG1", "pkg_braking", targets.revision),
        EditResult::Applied { .. }
    ));
}
