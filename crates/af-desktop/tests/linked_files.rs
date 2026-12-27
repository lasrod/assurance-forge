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
    // The rewrite is no step of its own: with nothing edited, there is
    // nothing for undo to take back (#1765).
    assert!(!desktop.core_mut().history().can_undo);
    assert!(matches!(
        desktop.core_mut().undo(),
        af_api::contract::EditResult::Refused { .. }
    ));
    assert_eq!(
        desktop.linked_files()[0].document,
        "../../src/linked-steering.sacm.xmi"
    );
    let _ = std::fs::remove_dir_all(&folder);
}

/// The document part of every `href` the case has now, as a save writes it.
fn hrefs_now(desktop: &mut Desktop) -> Vec<String> {
    match desktop.core_mut().write() {
        af_api::contract::WriteResult::Written { xmi, .. } => af_api::href_documents(&xmi),
        refused => panic!("not written: {refused:?}"),
    }
}

/// The linked case in `folder`'s `src`, open.
fn linked_case(folder: &std::path::Path) -> Desktop {
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(
        desktop
            .open_path(&folder.join("src").join("linked-case.sacm.xmi"))
            .is_ok(),
        "setup"
    );
    desktop
}

/// An edit of the case open, applied.
#[track_caller]
fn edited(
    desktop: &mut Desktop,
    edit: impl FnOnce(&mut af_api::Core, u32) -> af_api::contract::EditResult,
) {
    let core = desktop.core_mut();
    let revision = core.revision();
    let result = edit(core, revision);
    assert!(
        matches!(result, af_api::contract::EditResult::Applied { .. }),
        "{result:?}"
    );
}

/// Saves the case open as `linked-case.sacm.xmi` in `folder`, made if it is
/// not there, as Save As… does.
#[track_caller]
fn saved_in(desktop: &mut Desktop, folder: &std::path::Path) -> std::path::PathBuf {
    assert!(std::fs::create_dir_all(folder).is_ok(), "setup");
    let target = folder.join("linked-case.sacm.xmi");
    let revision = desktop.core_mut().revision();
    let saved = desktop.save_to(&target, revision, true);
    assert!(
        matches!(saved, af_api::contract::SaveResult::Saved { .. }),
        "{saved:?}"
    );
    target
}

/// The case open, as a save writes it.
#[track_caller]
fn written(desktop: &mut Desktop) -> String {
    match desktop.core_mut().write() {
        af_api::contract::WriteResult::Written { xmi, .. } => xmi,
        refused => panic!("{refused:?}"),
    }
}

const STEERING: &str = "../../src/linked-steering.sacm.xmi";
const ABSENT: &str = "../../src/linked-absent.sacm.xmi";

/// #1765: after a save to another folder, undo takes back the user's last
/// edit, and every state undo and redo give names the files from there.
#[test]
fn sf8_undo_after_a_save_elsewhere_takes_back_the_last_edit_and_keeps_the_links() {
    let folder = scratch("undo");
    let mut desktop = linked_case(&folder);
    // The first takes away the case's one citation of linked-absent, so
    // that only undo gives it back; the second has nothing of a link.
    edited(&mut desktop, |core, at| core.remove("cites_no_file", at));
    edited(&mut desktop, |core, at| {
        core.add(Some("G1"), af_api::contract::ElementKind::Goal, at)
    });
    let target = saved_in(&mut desktop, &folder.join("dst").join("deeper"));
    assert_eq!(hrefs_in(&target), [STEERING]);
    assert!(!desktop.is_modified());

    edited(&mut desktop, |core, _| core.undo());
    assert!(desktop.is_modified(), "the edit is taken back");
    assert_eq!(hrefs_now(&mut desktop), [STEERING]);
    edited(&mut desktop, |core, _| core.undo());
    assert_eq!(hrefs_now(&mut desktop), [STEERING, ABSENT]);
    assert!(!desktop.core_mut().history().can_undo);
    // Back to what was saved is saved again.
    edited(&mut desktop, |core, _| core.redo());
    assert_eq!(hrefs_now(&mut desktop), [STEERING]);
    edited(&mut desktop, |core, _| core.redo());
    assert!(!desktop.is_modified());
    assert_eq!(hrefs_now(&mut desktop), [STEERING]);

    // The recovery copy of what undo gave, restored after a crash.
    edited(&mut desktop, |core, _| core.undo());
    edited(&mut desktop, |core, _| core.undo());
    let revision = desktop.core_mut().revision();
    assert_eq!(
        desktop.keep_recovery(revision),
        af_api::contract::KeepResult::Kept
    );
    {
        let (mut after, _) = Desktop::start(&Args::default());
        assert!(after.open_path(&target).is_ok(), "setup");
        assert_eq!(hrefs_now(&mut after), [STEERING]);
        assert!(after.recovery_found().is_some(), "setup");
        let restored = after.restore_recovery();
        assert!(
            matches!(restored, af_api::contract::EditResult::Applied { .. }),
            "{restored:?}"
        );
        assert_eq!(hrefs_now(&mut after), [STEERING, ABSENT]);
    }

    // Saved, and then to a third folder.
    let revision = desktop.core_mut().revision();
    assert!(matches!(
        desktop.save_to(&target, revision, false),
        af_api::contract::SaveResult::Saved { .. }
    ));
    assert_eq!(hrefs_in(&target), [STEERING, ABSENT]);
    let third = saved_in(&mut desktop, &folder.join("third"));
    let beside = [
        "../src/linked-steering.sacm.xmi",
        "../src/linked-absent.sacm.xmi",
    ];
    assert_eq!(hrefs_in(&third), beside);
    // What was undone before it can still be made again, named from there.
    edited(&mut desktop, |core, _| core.redo());
    edited(&mut desktop, |core, _| core.redo());
    assert_eq!(hrefs_now(&mut desktop), beside[..1]);
    let _ = std::fs::remove_dir_all(&folder);
}

/// #1765: a link the user edits after the save is undone as any edit is.
#[test]
fn sf8_a_link_added_after_a_save_elsewhere_is_undone_to_the_links_saved() {
    use af_api::contract::ElementKind;
    let folder = scratch("edited-link");
    let mut desktop = linked_case(&folder);
    assert!(matches!(
        desktop.read_linked_file("linked-steering.sacm.xmi"),
        LinkResult::Read { .. }
    ));
    let target = saved_in(&mut desktop, &folder.join("dst").join("deeper"));
    let saved = std::fs::read_to_string(&target).unwrap_or_default();
    edited(&mut desktop, |core, at| {
        core.add_away(
            "G1",
            ElementKind::Goal,
            &format!("{STEERING}#SG2"),
            false,
            at,
        )
    });
    let added = written(&mut desktop);
    assert_ne!(added, saved);
    edited(&mut desktop, |core, _| core.undo());
    assert!(!desktop.is_modified());
    assert_eq!(written(&mut desktop), saved);
    edited(&mut desktop, |core, _| core.redo());
    assert_eq!(written(&mut desktop), added);
    let _ = std::fs::remove_dir_all(&folder);
}

/// #1765: a state undo would return to that names a file no path from the
/// new folder can be told for (its file is gone) is given up, with those
/// before it, so that undo never brings back a link to another file. The
/// edits after it can still be undone, and the save is not refused for it.
#[test]
fn sf8_undo_stops_at_a_state_whose_links_cannot_follow() {
    let folder = scratch("undo-gone");
    let mut desktop = linked_case(&folder);
    edited(&mut desktop, |core, at| {
        core.add(Some("G1"), af_api::contract::ElementKind::Goal, at)
    });
    edited(&mut desktop, |core, at| core.remove("cites_no_file", at));
    edited(&mut desktop, |core, at| {
        core.add(Some("G1"), af_api::contract::ElementKind::Goal, at)
    });
    assert!(
        std::fs::remove_file(folder.join("src").join("linked-absent.sacm.xmi")).is_ok(),
        "setup"
    );
    let _ = saved_in(&mut desktop, &folder.join("dst").join("deeper"));
    edited(&mut desktop, |core, _| core.undo());
    assert_eq!(hrefs_now(&mut desktop), [STEERING]);
    assert!(!desktop.core_mut().history().can_undo);
    edited(&mut desktop, |core, _| core.redo());
    assert!(!desktop.is_modified());
    let _ = std::fs::remove_dir_all(&folder);
}

/// #1765: a proposal made before the save is still current after it, and
/// after an undo, with its citation and its linked file named from the new
/// folder.
#[test]
fn sf8_a_proposal_follows_the_case_through_a_save_elsewhere_and_an_undo() {
    use af_api::contract::{EditResult, ElementKind, ProposalState};
    let folder = scratch("undo-proposal");
    let mut desktop = linked_case(&folder);
    assert!(matches!(
        desktop.read_linked_file("linked-steering.sacm.xmi"),
        LinkResult::Read { .. }
    ));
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
    // Every citation of the file is taken out of the case, so that only the
    // proposal and undo name it.
    for id in [
        "away_SG1",
        "away_SG2",
        "away_SA1",
        "away_SSn1",
        "away_SC1",
        "cites_no_element",
    ] {
        edited(&mut desktop, |core, at| core.remove(id, at));
    }
    assert_eq!(hrefs_now(&mut desktop), ["linked-absent.sacm.xmi"]);
    let _ = saved_in(&mut desktop, &folder.join("dst").join("deeper"));
    let state = |desktop: &mut Desktop| {
        let review = desktop.core_mut().review().expect("a review");
        (review.proposals[0].state, review.proposals[0].held.clone())
    };
    assert_eq!(state(&mut desktop), (ProposalState::Current, None));
    edited(&mut desktop, |core, _| core.undo());
    assert_eq!(state(&mut desktop), (ProposalState::Current, None));
    assert_eq!(desktop.linked_files()[0].document, STEERING);
    assert_eq!(desktop.linked_files()[0].state, LinkedState::Read);
    let _ = std::fs::remove_dir_all(&folder);
}

/// #1765: a proposal made before the save, accepted after it and an undo,
/// adds the citation with the name its file has from the new folder.
#[test]
fn sf8_a_proposal_accepted_after_a_save_elsewhere_cites_the_file_from_there() {
    use af_api::contract::{EditResult, ElementKind};
    let folder = scratch("accepted");
    let mut desktop = linked_case(&folder);
    assert!(matches!(
        desktop.read_linked_file("linked-steering.sacm.xmi"),
        LinkResult::Read { .. }
    ));
    let core = desktop.core_mut();
    assert!(matches!(
        core.start_proposal(None, None, 1.0),
        EditResult::Shown { .. }
    ));
    edited(&mut desktop, |core, at| {
        let cites = "linked-steering.sacm.xmi#SG2";
        core.add_away("G1", ElementKind::Goal, cites, false, at)
    });
    assert!(matches!(
        desktop.core_mut().close_proposal(2.0),
        EditResult::Shown { .. }
    ));
    // Nothing the proposal names: undo takes it back.
    edited(&mut desktop, |core, at| {
        core.add(None, ElementKind::Goal, at)
    });
    let _ = saved_in(&mut desktop, &folder.join("dst").join("deeper"));
    edited(&mut desktop, |core, _| core.undo());
    let cited = format!("<citedElement href=\"{STEERING}#SG2\" />");
    assert_eq!(written(&mut desktop).matches(&cited).count(), 0);
    edited(&mut desktop, |core, _| {
        core.accept_proposal("P1", None, None, 3.0)
    });
    let accepted = written(&mut desktop);
    assert_eq!(accepted.matches(&cited).count(), 1);
    // Saved and opened again, it reads through to the file.
    let target = saved_in(&mut desktop, &folder.join("dst").join("deeper"));
    let (mut again, _) = Desktop::start(&Args::default());
    assert!(again.open_path(&target).is_ok());
    assert_eq!(written(&mut again), accepted);
    let read = again.read_linked_file(STEERING);
    assert!(matches!(read, LinkResult::Read { .. }), "{read:?}");
    let _ = std::fs::remove_dir_all(&folder);
}

/// #1765: the case saved over a file that only undo or a proposal names: no
/// state naming it is kept, whichever folder it is in, and none names the
/// case itself instead. The save is not refused for it.
#[test]
fn sf8_a_save_over_a_file_only_undo_names_forgets_those_states() {
    for elsewhere in [false, true] {
        let folder = scratch("over-kept");
        let src = folder.join("src");
        let there = folder.join("dst");
        assert!(std::fs::create_dir_all(&there).is_ok(), "setup");
        let mut target = src.join("linked-absent.sacm.xmi");
        if elsewhere {
            target = there.join("linked-absent.sacm.xmi");
            let case = src.join("linked-case.sacm.xmi");
            let text = std::fs::read_to_string(&case).unwrap_or_default();
            let text = text.replace("linked-absent.sacm.xmi#", "../dst/linked-absent.sacm.xmi#");
            assert!(std::fs::write(&case, text).is_ok(), "setup");
            assert!(std::fs::copy(src.join("linked-absent.sacm.xmi"), &target).is_ok());
        }
        let mut desktop = linked_case(&folder);
        edited(&mut desktop, |core, at| core.remove("cites_no_file", at));
        edited(&mut desktop, |core, at| {
            core.add(Some("G1"), af_api::contract::ElementKind::Goal, at)
        });
        let revision = desktop.core_mut().revision();
        let saved = desktop.save_to(&target, revision, true);
        assert!(
            matches!(saved, af_api::contract::SaveResult::Saved { .. }),
            "{saved:?}"
        );
        edited(&mut desktop, |core, _| core.undo());
        assert!(!desktop.core_mut().history().can_undo, "{elsewhere}");
        assert_eq!(hrefs_now(&mut desktop).len(), 1, "{elsewhere}");
        let _ = std::fs::remove_dir_all(&folder);
    }
}

/// #1765: saved to another folder and back to the first, the case and each
/// state undo gives are as they were before.
#[test]
fn sf8_saved_elsewhere_and_back_every_state_is_as_it_was() {
    let folder = scratch("back");
    let mut desktop = linked_case(&folder);
    let first = written(&mut desktop);
    edited(&mut desktop, |core, at| core.remove("cites_no_file", at));
    let second = written(&mut desktop);
    let _ = saved_in(&mut desktop, &folder.join("dst").join("deeper"));
    assert_ne!(written(&mut desktop), second);
    let _ = saved_in(&mut desktop, &folder.join("src"));
    assert_eq!(written(&mut desktop), second);
    edited(&mut desktop, |core, _| core.undo());
    assert_eq!(written(&mut desktop), first);
    let _ = std::fs::remove_dir_all(&folder);
}

/// #1765: two files whose old and new names cross, `m.sacm` beside the case
/// and one of the same name where it is saved: each reference follows its own.
#[test]
fn sf8_two_files_whose_names_cross_each_keep_their_references() {
    let folder = scratch("crossed");
    let (a, b) = (folder.join("a"), folder.join("b"));
    for each in [&a, &b] {
        assert!(std::fs::create_dir_all(each).is_ok(), "setup");
        let from = samples().join("linked-steering.sacm.xmi");
        assert!(std::fs::copy(from, each.join("m.sacm")).is_ok(), "setup");
    }
    let text = std::fs::read_to_string(samples().join("linked-case.sacm.xmi"));
    // From `a`, the module is beside the case and the other one level over;
    // from `b`, the other way round.
    let case = text
        .unwrap_or_default()
        .replace("linked-steering.sacm.xmi#", "m.sacm#")
        .replace("linked-absent.sacm.xmi#", "../b/m.sacm#");
    assert!(std::fs::write(a.join("linked-case.sacm.xmi"), case).is_ok());
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&a.join("linked-case.sacm.xmi")).is_ok());
    let first = written(&mut desktop);
    edited(&mut desktop, |core, at| {
        core.add(Some("G1"), af_api::contract::ElementKind::Goal, at)
    });
    let _ = saved_in(&mut desktop, &b);
    let crossed = |text: &str| {
        text.replace("\"m.sacm#", "\"../a/m.sacm#")
            .replace("\"../b/m.sacm#", "\"m.sacm#")
    };
    edited(&mut desktop, |core, _| core.undo());
    assert_eq!(written(&mut desktop), crossed(&first));
    let _ = std::fs::remove_dir_all(&folder);
}

/// #1765: a save elsewhere that rewrites only what undo gives back waits
/// for the proposal open to be closed, as one that rewrites the case does.
#[test]
fn sf8_a_save_elsewhere_with_a_proposal_open_waits_for_links_undo_gives_back_too() {
    use af_api::contract::{EditResult, SaveResult};
    let folder = scratch("undo-open-proposal");
    let case = folder.join("src").join("linked-case.sacm.xmi");
    let text = std::fs::read_to_string(&case).unwrap_or_default();
    // A case with the one citation.
    let text = text.replace("linked-steering.sacm.xmi#", "https://example.com/s.sacm#");
    assert!(std::fs::write(&case, text).is_ok(), "setup");
    let mut desktop = linked_case(&folder);
    edited(&mut desktop, |core, at| core.remove("cites_no_file", at));
    assert!(matches!(
        desktop.core_mut().start_proposal(None, None, 1.0),
        EditResult::Shown { .. }
    ));
    let elsewhere = folder.join("dst").join("deeper");
    assert!(std::fs::create_dir_all(&elsewhere).is_ok(), "setup");
    let target = elsewhere.join("linked-case.sacm.xmi");
    let revision = desktop.core_mut().revision();
    assert_eq!(
        desktop.save_to(&target, revision, true),
        SaveResult::Refused {
            code: "AF-SAVE-011".to_owned(),
            document: None,
        }
    );
    assert!(!target.exists(), "nothing written");
    assert!(matches!(
        desktop.core_mut().close_proposal(2.0),
        EditResult::Shown { .. }
    ));
    let _ = saved_in(&mut desktop, &elsewhere);
    edited(&mut desktop, |core, _| core.undo());
    assert!(
        hrefs_now(&mut desktop).contains(&ABSENT.to_owned()),
        "{:?}",
        hrefs_now(&mut desktop)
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

/// The linked case in `folder`'s `src`, with what cites its second file
/// citing `document` instead, open.
fn case_citing(folder: &std::path::Path, document: &str) -> Desktop {
    let case = folder.join("src").join("linked-case.sacm.xmi");
    let text = std::fs::read_to_string(&case)
        .unwrap_or_default()
        .replace("linked-absent.sacm.xmi", document);
    assert!(std::fs::write(&case, text).is_ok(), "setup");
    linked_case(folder)
}

/// Save As… of the case open to another folder, refused with `code` for
/// `document`, and nothing written.
#[track_caller]
fn refused_elsewhere(desktop: &mut Desktop, folder: &std::path::Path, code: &str, document: &str) {
    let elsewhere = folder.join("dst");
    assert!(std::fs::create_dir_all(&elsewhere).is_ok(), "setup");
    let target = elsewhere.join("linked-case.sacm.xmi");
    let revision = desktop.core_mut().revision();
    assert_eq!(
        desktop.save_to(&target, revision, true),
        af_api::contract::SaveResult::Refused {
            code: code.to_owned(),
            document: Some(document.to_owned()),
        }
    );
    assert!(!target.exists(), "nothing written");
}

/// #1823: what is made of the case is written neither over it nor over a file
/// it cites, whichever spelling the dialog gave.
#[test]
fn sf5_a_report_or_an_export_is_never_written_over_the_case_or_a_file_it_cites() {
    use af_api::contract::SaveResult;
    let folder = scratch("report-over");
    let src = folder.join("src");
    let mut desktop = linked_case(&folder);
    let refused = SaveResult::Refused {
        code: "AF-REPORT-018".to_owned(),
        document: None,
    };
    let (revision, shown) = {
        let core = desktop.core_mut();
        (core.revision(), core.review_revision().unwrap_or_default())
    };
    for name in [
        "linked-case.sacm.xmi",
        "linked-steering.sacm.xmi",
        "../src/linked-case.sacm.xmi",
        "../src/linked-absent.sacm.xmi",
    ] {
        let chosen = src.join(name);
        let before = std::fs::read(&chosen).unwrap_or_default();
        assert_eq!(
            desktop.save_review_to(&chosen, revision, shown, 1.0, true),
            refused,
            "{name}"
        );
        assert_eq!(desktop.export_to(&chosen, b"# Review"), refused, "{name}");
        assert_eq!(std::fs::read(&chosen).unwrap_or_default(), before);
    }
    assert_eq!(desktop.review_path(), None);
    // Any other file, there or not, is written.
    let other = src.join("other.json");
    for _ in 0..2 {
        assert!(matches!(
            desktop.save_review_to(&other, revision, shown, 1.0, true),
            SaveResult::Saved { .. }
        ));
        assert!(matches!(
            desktop.export_to(&other, b"# Review"),
            SaveResult::Saved { .. }
        ));
    }
    assert_eq!(std::fs::read(&other).unwrap_or_default(), b"# Review");
    let _ = std::fs::remove_dir_all(&folder);
}

/// #1823: one file read twice under two spellings, changed between, comes to
/// one name in another folder: neither reading is shown for it.
#[test]
fn sf8_two_readings_of_one_file_that_differ_are_both_let_go() {
    let folder = scratch("two-readings");
    let src = folder.join("src");
    assert!(std::fs::create_dir_all(src.join("z")).is_ok(), "setup");
    let other = "z/../linked-steering.sacm.xmi";
    let mut desktop = case_citing(&folder, other);
    let steering = src.join("linked-steering.sacm.xmi");
    let read = |desktop: &mut Desktop, document: &str| {
        let read = desktop.read_linked_file(document);
        assert!(matches!(read, LinkResult::Read { .. }), "{read:?}");
    };
    read(&mut desktop, other);
    let changed = std::fs::read_to_string(&steering).unwrap_or_default() + "\n";
    assert!(std::fs::write(&steering, changed).is_ok(), "setup");
    read(&mut desktop, "linked-steering.sacm.xmi");

    let _ = saved_in(&mut desktop, &folder.join("dst").join("deeper"));
    let states = |desktop: &Desktop| {
        desktop
            .linked_files()
            .into_iter()
            .map(|file| (file.document, file.state))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        states(&desktop),
        [(STEERING.to_owned(), LinkedState::Unread)]
    );
    read(&mut desktop, STEERING);
    assert_eq!(states(&desktop), [(STEERING.to_owned(), LinkedState::Read)]);
    let _ = std::fs::remove_dir_all(&folder);
}

/// #1823: a reference that is not absolute and not read as a path names
/// another file from another folder: the case is not saved there with it.
#[test]
fn sf8_a_reference_not_read_as_a_path_refuses_a_save_elsewhere() {
    const COLON: &str = "modules/a%3Ab.sacm.xmi";
    let folder = scratch("colon");
    let mut desktop = case_citing(&folder, COLON);
    refused_elsewhere(&mut desktop, &folder, "AF-SAVE-009", COLON);

    // One that only Undo returns to refuses nothing, and is given up.
    edited(&mut desktop, |core, at| core.remove("cites_no_file", at));
    let _ = saved_in(&mut desktop, &folder.join("dst"));
    assert!(!desktop.core_mut().history().can_undo);
    let _ = std::fs::remove_dir_all(&folder);

    // An absolute one is kept as it is.
    let folder = scratch("scheme");
    let mut desktop = case_citing(&folder, "https://example.com/a%3Ab.sacm");
    let saved = saved_in(&mut desktop, &folder.join("dst"));
    assert!(hrefs_in(&saved).contains(&"https://example.com/a%3Ab.sacm".to_owned()));
    let _ = std::fs::remove_dir_all(&folder);
}

/// #1823: the query of a reference is written after its new path.
#[test]
fn sf8_a_save_elsewhere_keeps_the_query_of_a_reference() {
    let folder = scratch("query");
    let mut desktop = case_citing(&folder, "linked-steering.sacm.xmi?version=2&amp;a=%20");
    let saved = saved_in(&mut desktop, &folder.join("dst").join("deeper"));
    assert_eq!(
        hrefs_in(&saved),
        [STEERING.to_owned(), format!("{STEERING}?version=2&a=%20")]
    );
    let _ = std::fs::remove_dir_all(&folder);
}

/// #1823: a cited file that is there and cannot be read refuses the save, as
/// one that is not there does (SF8).
#[test]
fn sf8_a_cited_file_that_cannot_be_read_refuses_a_save_elsewhere() {
    const CITED: &str = "linked-absent.sacm.xmi";
    let folder = scratch("not-readable");
    let mut desktop = linked_case(&folder);
    let cited = folder.join("src").join(CITED);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt as _;
        // Held by another program, which lets nobody read it.
        let held = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&cited);
        assert!(held.is_ok(), "setup");
        refused_elsewhere(&mut desktop, &folder, "AF-SAVE-008", CITED);
    }
    // A folder under the file's name.
    assert!(std::fs::remove_file(&cited).is_ok(), "setup");
    assert!(std::fs::create_dir(&cited).is_ok(), "setup");
    refused_elsewhere(&mut desktop, &folder, "AF-SAVE-008", CITED);
    let _ = std::fs::remove_dir_all(&folder);
}
