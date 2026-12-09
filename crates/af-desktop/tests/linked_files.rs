//! The desktop's way to read a file the open case cites by `href`
//! (`docs/roadmap/modular-files.md`, SF2): the path it names from the
//! case's folder, shown before the user chooses; read only once they do;
//! only a file the case itself cites, never a path the page names (TM2);
//! and a case with no folder, which the user picks the file for instead.

use af_api::contract::{LinkResult, LinkedState};
use af_desktop::{Args, Desktop};

fn samples() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/sacm")
}

#[test]
fn a_linked_file_is_read_from_the_cases_folder_once_asked() {
    let (mut desktop, _) = Desktop::start(&Args::default());
    let case = samples().join("linked-case.sacm.xmi");
    assert!(desktop.open_path(&case).is_ok(), "setup");

    // Listed with where it is, and not read yet.
    let listed = desktop.linked_files();
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0].document, "linked-steering.sacm.xmi");
    assert_eq!(listed[0].state, LinkedState::Unread);
    let expected = samples().join("linked-steering.sacm.xmi");
    assert_eq!(
        listed[0].path.as_deref(),
        Some(expected.display().to_string().as_str())
    );

    let read = desktop.read_linked_file("linked-steering.sacm.xmi");
    assert!(matches!(read, LinkResult::Read { .. }), "{read:?}");
    let missing = desktop.read_linked_file("linked-absent.sacm.xmi");
    assert_eq!(
        missing,
        LinkResult::Refused {
            code: "AF-LINKED-001".to_owned(),
            cause: None
        }
    );
    let states: Vec<LinkedState> = desktop
        .linked_files()
        .into_iter()
        .map(|file| file.state)
        .collect();
    assert_eq!(states, [LinkedState::Read, LinkedState::Failed]);
}

#[test]
fn saved_to_another_folder_its_linked_files_are_asked_for_again() {
    let (mut desktop, _) = Desktop::start(&Args::default());
    let folder = std::env::temp_dir().join(format!("af-desktop-linked-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    assert!(std::fs::create_dir_all(&folder).is_ok());
    assert!(
        desktop
            .open_path(&samples().join("linked-case.sacm.xmi"))
            .is_ok(),
        "setup"
    );
    assert!(matches!(
        desktop.read_linked_file("linked-steering.sacm.xmi"),
        LinkResult::Read { .. }
    ));
    let revision = desktop.core_mut().revision();
    let saved = desktop.save_to(&folder.join("linked-case.sacm.xmi"), revision, true);
    assert!(
        matches!(saved, af_api::contract::SaveResult::Saved { .. }),
        "{saved:?}"
    );
    let listed = desktop.linked_files();
    assert_eq!(listed[0].state, LinkedState::Unread);
    let expected = folder.join("linked-steering.sacm.xmi");
    assert_eq!(
        listed[0].path.as_deref(),
        Some(expected.display().to_string().as_str())
    );
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_path_the_case_does_not_cite_is_never_read() {
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(
        desktop
            .open_path(&samples().join("linked-case.sacm.xmi"))
            .is_ok(),
        "setup"
    );
    // A file beside the case, which it does not cite: the page cannot name
    // it (TM2).
    let refused = desktop.read_linked_file("sample.sacm.xmi");
    assert_eq!(
        refused,
        LinkResult::Refused {
            code: "AF-LINKED-005".to_owned(),
            cause: None
        }
    );
    // Nor one that is not there: the page learns nothing of the folder.
    assert_eq!(
        desktop.read_linked_file("nothing-here.sacm.xmi"),
        LinkResult::Refused {
            code: "AF-LINKED-005".to_owned(),
            cause: None
        }
    );
    assert_eq!(desktop.linked_files().len(), 2);
}

#[test]
fn a_case_with_no_folder_has_its_file_picked_instead() {
    let (mut desktop, _) = Desktop::start(&Args::default());
    let bytes = std::fs::read(samples().join("linked-case.sacm.xmi")).unwrap_or_default();
    let _ = desktop.open_unplaced_named(&bytes, Some("linked-case.sacm.xmi".to_owned()));
    let listed = desktop.linked_files();
    assert_eq!(listed.len(), 2);
    assert!(listed.iter().all(|file| file.path.is_none()));
    assert_eq!(
        desktop.read_linked_file("linked-steering.sacm.xmi"),
        LinkResult::Refused {
            code: "AF-LINKED-006".to_owned(),
            cause: None
        }
    );
}
