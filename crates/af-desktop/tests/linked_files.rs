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

/// A folder of its own for one test, emptied first, with the case and both
/// files it cites copied into `src`: `linked-absent.sacm.xmi` is there too,
/// so that every reference names a file.
fn scratch(name: &str) -> std::path::PathBuf {
    let folder =
        std::env::temp_dir().join(format!("af-desktop-linked-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let src = folder.join("src");
    assert!(std::fs::create_dir_all(&src).is_ok(), "setup");
    for (from, to) in [
        ("linked-case.sacm.xmi", "linked-case.sacm.xmi"),
        ("linked-steering.sacm.xmi", "linked-steering.sacm.xmi"),
        ("linked-steering.sacm.xmi", "linked-absent.sacm.xmi"),
    ] {
        assert!(
            std::fs::copy(samples().join(from), src.join(to)).is_ok(),
            "setup"
        );
    }
    folder
}

/// Every `href` document part of the file at `path`, as written.
fn hrefs_in(path: &std::path::Path) -> Vec<String> {
    af_api::href_documents(&std::fs::read_to_string(path).unwrap_or_default())
}

#[test]
fn sf8_saved_to_another_folder_each_reference_names_the_same_file() {
    use af_api::contract::{Relinked, SaveResult};
    let folder = scratch("moved");
    let src = folder.join("src");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(
        desktop.open_path(&src.join("linked-case.sacm.xmi")).is_ok(),
        "setup"
    );
    assert!(matches!(
        desktop.read_linked_file("linked-steering.sacm.xmi"),
        LinkResult::Read { .. }
    ));
    // A proposal made with it, citing one of its elements (SF6).
    {
        use af_api::contract::{EditResult, ElementKind};
        let core = desktop.core_mut();
        assert!(matches!(
            core.start_proposal(None, None, 1.0),
            EditResult::Shown { .. }
        ));
        let revision = core.revision();
        assert!(matches!(
            core.add_away(
                "G1",
                ElementKind::Goal,
                "linked-steering.sacm.xmi#SG2",
                false,
                revision
            ),
            EditResult::Applied { .. }
        ));
        assert!(matches!(core.close_proposal(2.0), EditResult::Shown { .. }));
    }
    let elsewhere = folder.join("dst").join("deeper");
    assert!(std::fs::create_dir_all(&elsewhere).is_ok(), "setup");
    let target = elsewhere.join("linked-case.sacm.xmi");
    let revision = desktop.core_mut().revision();
    let saved = desktop.save_to(&target, revision, true);
    let relinked = |from: &str| Relinked {
        from: from.to_owned(),
        to: format!("../../src/{from}"),
    };
    assert_eq!(
        saved,
        SaveResult::Saved {
            revision: revision + 1,
            name: "linked-case.sacm.xmi".to_owned(),
            relinked: Some(vec![
                relinked("linked-steering.sacm.xmi"),
                relinked("linked-absent.sacm.xmi"),
            ]),
            review: None,
        }
    );
    // Each reference written names, from the new folder, the very file it
    // named from the old one.
    let parts = hrefs_in(&target);
    assert_eq!(
        parts,
        [
            "../../src/linked-steering.sacm.xmi",
            "../../src/linked-absent.sacm.xmi"
        ]
    );
    for (part, file) in parts
        .iter()
        .zip(["linked-steering.sacm.xmi", "linked-absent.sacm.xmi"])
    {
        let named =
            af_api::linked_path(&elsewhere, part).and_then(|path| std::fs::canonicalize(path).ok());
        assert_eq!(named, std::fs::canonicalize(src.join(file)).ok(), "{part}");
    }
    // The old file is as it was; the case is saved, and its linked file
    // stays read under its new name.
    assert_eq!(
        hrefs_in(&src.join("linked-case.sacm.xmi")),
        ["linked-steering.sacm.xmi", "linked-absent.sacm.xmi"]
    );
    assert!(!desktop.is_modified());
    let listed = desktop.linked_files();
    assert_eq!(listed[0].document, "../../src/linked-steering.sacm.xmi");
    assert_eq!(listed[0].state, LinkedState::Read);
    // The proposal made with it names it so too, and is still current.
    let review = desktop.core_mut().review().expect("a review");
    let proposal = &review.proposals[0];
    assert_eq!(
        (proposal.state, proposal.held.clone()),
        (af_api::contract::ProposalState::Current, None)
    );
    // The rewrite is one step, which undo takes back.
    assert!(matches!(
        desktop.core_mut().undo(),
        af_api::contract::EditResult::Applied { .. }
    ));
    assert_eq!(
        desktop.linked_files()[0].document,
        "linked-steering.sacm.xmi"
    );
    // The file read, and the proposal made with it, are named as before.
    assert_eq!(desktop.linked_files()[0].state, LinkedState::Read);
    let review = desktop.core_mut().review().expect("a review");
    assert_eq!(
        (review.proposals[0].state, review.proposals[0].held.clone()),
        (af_api::contract::ProposalState::Current, None)
    );
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn sf8_a_save_elsewhere_that_cannot_name_a_linked_file_writes_nothing() {
    use af_api::contract::SaveResult;
    let folder = scratch("unreachable");
    let src = folder.join("src");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(
        desktop.open_path(&src.join("linked-case.sacm.xmi")).is_ok(),
        "setup"
    );
    // Gone since the case was opened: the save cannot tell what to name.
    assert!(std::fs::remove_file(src.join("linked-absent.sacm.xmi")).is_ok());
    let elsewhere = folder.join("dst");
    assert!(std::fs::create_dir_all(&elsewhere).is_ok(), "setup");
    let target = elsewhere.join("linked-case.sacm.xmi");
    let revision = desktop.core_mut().revision();
    assert_eq!(
        desktop.save_to(&target, revision, true),
        SaveResult::Refused {
            code: "AF-SAVE-008".to_owned(),
            document: Some("linked-absent.sacm.xmi".to_owned()),
        }
    );
    assert!(!target.exists(), "nothing written");
    assert_eq!(
        desktop.core_mut().revision(),
        revision,
        "the case unchanged"
    );
    assert_eq!(
        desktop.save_path(),
        Some(src.join("linked-case.sacm.xmi").as_path())
    );
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn sf5_a_linked_file_is_never_written_over() {
    use af_api::contract::SaveResult;
    let folder = scratch("over");
    let src = folder.join("src");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(
        desktop.open_path(&src.join("linked-case.sacm.xmi")).is_ok(),
        "setup"
    );
    let linked = src.join("linked-steering.sacm.xmi");
    let before = std::fs::read(&linked).unwrap_or_default();
    let revision = desktop.core_mut().revision();
    assert_eq!(
        desktop.save_to(&linked, revision, true),
        SaveResult::Refused {
            code: "AF-SAVE-010".to_owned(),
            document: Some("linked-steering.sacm.xmi".to_owned()),
        }
    );
    assert_eq!(std::fs::read(&linked).unwrap_or_default(), before);
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_cases_own_file_is_never_read_as_a_linked_file() {
    // #970: a case citing its own elements by `href` with its own name.
    let folder = scratch("own");
    let own = folder.join("src").join("own.sacm.xmi");
    let text = std::fs::read_to_string(samples().join("linked-case.sacm.xmi"))
        .unwrap_or_default()
        .replace("linked-steering.sacm.xmi#SG1", "own.sacm.xmi#G1");
    assert!(std::fs::write(&own, text).is_ok(), "setup");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&own).is_ok(), "setup");
    assert_eq!(
        desktop.read_linked_file("own.sacm.xmi"),
        LinkResult::Refused {
            code: "AF-LINKED-008".to_owned(),
            cause: None
        }
    );
    let listed = desktop.linked_files();
    let file = listed
        .iter()
        .find(|file| file.document == "own.sacm.xmi")
        .expect("listed");
    assert_eq!(file.state, LinkedState::Failed);
    // Nor taken for a linked file when Save As chooses it (SF5).
    let revision = desktop.core_mut().revision();
    assert!(
        matches!(
            desktop.save_to(&own, revision, true),
            af_api::contract::SaveResult::Saved { .. }
        ),
        "saved over its own file"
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
