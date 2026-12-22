//! A change file held beside the open case (#1489, WC5 to WC7): refused
//! with its reason, followed by edits, and gone with the case.

use af_api::Core;
use af_api::contract::{ChangeState, ChangesOpened, EditResult, OpenResult};
use af_layout::Style;

fn repository(path: &str) -> Vec<u8> {
    let path = format!("{}/../../testdata/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn open(core: &mut Core) {
    let opened = core.open(&repository("sacm/assurance-forge-braking-example.sacm.xmi"));
    assert!(matches!(opened, OpenResult::Opened { .. }), "{opened:?}");
}

fn state(core: &Core, artifact: &str) -> ChangeState {
    core.change_impact()
        .unwrap_or_else(|| panic!("no change file"))
        .reports
        .into_iter()
        .find(|report| report.artifact == artifact)
        .unwrap_or_else(|| panic!("no {artifact}"))
        .state
}

#[test]
fn a_change_file_is_held_followed_by_edits_and_gone_with_the_case() {
    let file = repository("changes/braking-baseline-4.3.changes.json");
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(matches!(
        core.open_changes(&file),
        ChangesOpened::Refused { ref code, .. } if code == "AF-EDIT-007"
    ));
    open(&mut core);
    let before = core.write();
    assert_eq!(core.change_impact(), None);
    assert_eq!(core.open_changes(&file), ChangesOpened::Opened);
    let impact = core.change_impact().unwrap_or_else(|| panic!("held"));
    assert_eq!(impact.name, "Design baseline 4.3");
    assert_eq!(impact.made_at.as_deref(), Some("2027-02-09"));
    assert_eq!(state(&core, "ART_FIT"), ChangeState::LookAgain);
    // The case is as it was.
    assert_eq!(core.write(), before);

    // One refused leaves the one held.
    assert_eq!(
        core.open_changes(br#"{"format":"assurance-forge-changes","version":2}"#),
        ChangesOpened::Refused {
            code: "AF-CHANGE-004".to_owned(),
            arguments: vec!["2".to_owned()],
        }
    );
    assert_eq!(state(&core, "ART_FIT"), ChangeState::LookAgain);

    // WC10: the report made again for the new unit is affected no longer.
    let edited = core.set_covers("ART_FIT", "brake-control-unit", None, None, Some("4.3"));
    assert!(matches!(edited, EditResult::Applied { .. }), "{edited:?}");
    assert_eq!(state(&core, "ART_FIT"), ChangeState::NotAffected);
    assert_eq!(state(&core, "ART_DFA"), ChangeState::LookAgain);
    core.undo();
    assert_eq!(state(&core, "ART_FIT"), ChangeState::LookAgain);

    assert!(core.close_changes());
    assert!(!core.close_changes());
    assert_eq!(core.change_impact(), None);
    core.open_changes(&file);
    open(&mut core);
    assert_eq!(core.change_impact(), None);
}
