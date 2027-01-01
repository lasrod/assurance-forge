//! The desktop's way to read a file the open case cites by `href`
//! (`docs/roadmap/modular-files.md`, SF2): the path it names from the
//! case's folder, shown before the user chooses; read only once they do;
//! only a file the case itself cites, never a path the page names (TM2);
//! and a case with no folder, which the user picks the file for instead.

use af_api::contract::{LinkResult, LinkedState};
use af_desktop::{Args, Desktop};
use std::path::{Path, PathBuf};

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
                None,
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
        // As it was then, in a folder as deep: this window is at work on its
        // own copy still, which is not offered in another (#1828).
        let crashed = folder.join("dst").join("crashed");
        let name = target.file_name().unwrap_or_default();
        let working = Path::new(name).with_extension("xmi.af");
        assert!(std::fs::create_dir_all(crashed.join(&working)).is_ok());
        let beside = target.with_file_name("");
        for each in [PathBuf::from(name), working.join("recovery.json")] {
            let copied = std::fs::copy(beside.join(&each), crashed.join(&each));
            assert!(copied.is_ok(), "setup: {}", each.display());
        }
        let (mut after, _) = Desktop::start(&Args::default());
        assert!(after.open_path(&crashed.join(name)).is_ok(), "setup");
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
            None,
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
            None,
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
        core.add_away("G1", ElementKind::Goal, cites, false, None, at)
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

/// #1843: the same of a dropped case, whose folder is the one first saved to.
#[test]
fn sf8_a_first_save_over_a_file_only_undo_names_forgets_those_states() {
    let folder = scratch("first-over-kept");
    let src = folder.join("src");
    let bytes = std::fs::read(src.join("linked-case.sacm.xmi")).expect("case");
    let (mut desktop, _) = Desktop::start(&Args::default());
    let _ = desktop.open_unplaced_named(&bytes, Some("dropped.sacm.xmi".to_owned()));
    edited(&mut desktop, |core, at| core.remove("cites_no_file", at));
    edited(&mut desktop, |core, at| {
        core.add(Some("G1"), af_api::contract::ElementKind::Goal, at)
    });
    let revision = desktop.core_mut().revision();
    let saved = desktop.save_to(&src.join("linked-absent.sacm.xmi"), revision, true);
    assert!(
        matches!(saved, af_api::contract::SaveResult::Saved { .. }),
        "{saved:?}"
    );
    edited(&mut desktop, |core, _| core.undo());
    assert!(!desktop.core_mut().history().can_undo);
    assert_eq!(hrefs_now(&mut desktop).len(), 1);
    // What it cites is read from its folder now.
    let read = desktop.read_linked_file("linked-steering.sacm.xmi");
    assert!(matches!(read, LinkResult::Read { .. }), "{read:?}");
    let _ = std::fs::remove_dir_all(&folder);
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
        assert_eq!(
            desktop.export_to(&chosen, revision, b"# Review"),
            refused,
            "{name}"
        );
        assert_eq!(std::fs::read(&chosen).unwrap_or_default(), before);
    }
    assert_eq!(desktop.review_path(), None);
    // A report may replace its own file, but an export must leave it intact (#1843).
    let other = src.join("other.json");
    for _ in 0..2 {
        assert!(matches!(
            desktop.save_review_to(&other, revision, shown, 1.0, true),
            SaveResult::Saved { .. }
        ));
        let report = std::fs::read(&other).unwrap_or_default();
        let json: serde_json::Value = serde_json::from_slice(&report).unwrap_or_default();
        assert_eq!(json["case"]["file"], "linked-case.sacm.xmi", "{json}");
        for path in [&other, &src.join("../src/other.json")] {
            assert_eq!(desktop.export_to(path, revision, b"# Review"), refused);
        }
        assert_eq!(std::fs::read(&other).unwrap_or_default(), report);
    }
    let export = src.join("other.md");
    assert!(matches!(
        desktop.export_to(&export, revision, b"# Review"),
        SaveResult::Saved { .. }
    ));
    assert_eq!(std::fs::read(export).unwrap_or_default(), b"# Review");
    let _ = std::fs::remove_dir_all(&folder);
}

/// #1823: `path`, there, written over by no report, export or save of the case.
#[track_caller]
fn never_written_over(desktop: &mut Desktop, path: &std::path::Path, document: Option<&str>) {
    use af_api::contract::SaveResult;
    let before = std::fs::read(path).unwrap_or_default();
    assert!(!before.is_empty(), "setup");
    let refused = |code: &str, document: Option<&str>| SaveResult::Refused {
        code: code.to_owned(),
        document: document.map(str::to_owned),
    };
    let core = desktop.core_mut();
    let (revision, shown) = (core.revision(), core.review_revision().unwrap_or_default());
    let report = refused("AF-REPORT-018", None);
    assert_eq!(desktop.export_to(path, revision, b"x"), report);
    assert_eq!(
        desktop.save_review_to(path, revision, shown, 1.0, true),
        report
    );
    if document.is_some() {
        assert_eq!(
            desktop.save_to(path, revision, true),
            refused("AF-SAVE-010", document)
        );
    }
    assert_eq!(std::fs::read(path).unwrap_or_default(), before);
}

/// #1823: a file cited by a reference that Assurance Forge does not read is
/// written over no more than one it reads: an absolute path, a `file:` URL,
/// and a name that is no path here.
#[test]
fn sf5_a_file_cited_by_a_reference_that_is_not_read_is_never_written_over() {
    let folder = scratch("over-not-read");
    let evidence = folder.join("evidence");
    assert!(std::fs::create_dir_all(&evidence).is_ok(), "setup");
    let file = evidence.join("a b.sacm");
    assert!(std::fs::write(&file, "theirs").is_ok(), "setup");
    let path = file.display().to_string().replace('\\', "/");
    let path = path.replace(' ', "%20");
    let rooted = path.trim_start_matches('/');
    let mut cited = vec![
        path.clone(),
        format!("file:///{rooted}"),
        format!("FILE://localhost/{rooted}?v=1"),
        "../evidence%2Fa%20b.sacm".to_owned(),
    ];
    if cfg!(windows) {
        cited.push(path.replace('/', "\\"));
    }
    for document in &cited {
        let mut desktop = case_citing(&folder, document);
        never_written_over(&mut desktop, &file, Some(document));
        let case = folder.join("src").join("linked-case.sacm.xmi");
        let source = samples().join("linked-case.sacm.xmi");
        assert!(std::fs::copy(source, case).is_ok(), "setup");
    }
    // A web address names no file here.
    let mut desktop = case_citing(&folder, "https://example.com/evidence/x.sacm");
    let revision = desktop.core_mut().revision();
    assert!(matches!(
        desktop.export_to(&file, revision, b"x"),
        af_api::contract::SaveResult::Saved { .. }
    ));
    let _ = std::fs::remove_dir_all(&folder);
}

/// #1823: with no folder, a case still names a file by an absolute path.
#[test]
fn sf5_a_dropped_case_is_not_saved_over_a_file_it_cites() {
    let folder = scratch("over-dropped");
    let file = folder.join("src").join("linked-absent.sacm.xmi");
    let path = file.display().to_string().replace('\\', "/");
    let cited = format!("file:///{}", path.trim_start_matches('/'));
    let text = std::fs::read_to_string(samples().join("linked-case.sacm.xmi"))
        .unwrap_or_default()
        .replace("linked-absent.sacm.xmi", &cited);
    let (mut desktop, _) = Desktop::start(&Args::default());
    let _ = desktop.open_unplaced_named(text.as_bytes(), Some("linked-case.sacm.xmi".to_owned()));
    never_written_over(&mut desktop, &file, Some(&cited));
    let _ = std::fs::remove_dir_all(&folder);
}

/// #1843: the first save gives relative references their folder.
#[test]
fn sf5_the_first_save_leaves_a_relative_reference_intact() {
    use af_api::contract::SaveResult;
    let folder = scratch("first-relative");
    let src = folder.join("src");
    let document = "linked-steering.sacm.xmi";
    let cited = src.join(document);
    let before = std::fs::read(&cited).expect("cited file");
    let bytes = std::fs::read(src.join("linked-case.sacm.xmi")).expect("case");
    let (mut desktop, _) = Desktop::start(&Args::default());
    let _ = desktop.open_unplaced_named(&bytes, Some("dropped.sacm.xmi".to_owned()));
    let revision = desktop.core_mut().revision();
    assert_eq!(
        desktop.save_to(&cited, revision, true),
        SaveResult::Refused {
            code: "AF-SAVE-010".to_owned(),
            document: Some(document.to_owned()),
        }
    );
    assert_eq!(std::fs::read(cited).expect("still there"), before);
    assert!(matches!(
        desktop.save_to(&src.join("dropped.sacm.xmi"), revision, true),
        SaveResult::Saved { .. }
    ));
    let _ = std::fs::remove_dir_all(&folder);
}

/// #1843: a case dropped by the name its own references give is itself, and
/// is saved under that name; under the same name as another it cites, not.
#[test]
fn a_dropped_case_that_names_itself_is_saved_under_its_name() {
    use af_api::contract::SaveResult;
    let folder = scratch("first-own");
    let own = folder.join("src").join("own.sacm.xmi");
    let text = std::fs::read_to_string(samples().join("linked-case.sacm.xmi"))
        .unwrap_or_default()
        .replace("linked-steering.sacm.xmi#SG1", "own.sacm.xmi#G1");
    let (mut desktop, _) = Desktop::start(&Args::default());
    let _ = desktop.open_unplaced_named(text.as_bytes(), Some("own.sacm.xmi".to_owned()));
    let revision = desktop.core_mut().revision();
    let saved = desktop.save_to(&own, revision, true);
    assert!(matches!(saved, SaveResult::Saved { .. }), "{saved:?}");
    let _ = desktop.open_unplaced_named(text.as_bytes(), Some("another.sacm.xmi".to_owned()));
    let revision = desktop.core_mut().revision();
    assert!(matches!(
        desktop.save_to(&own, revision, true),
        SaveResult::Refused { ref code, .. } if code == "AF-SAVE-010"
    ));
    let _ = std::fs::remove_dir_all(&folder);
}

/// #1823: a file only a state Undo returns to names, and one only a proposal
/// names, are the case's too: neither a report nor an export replaces it.
#[test]
fn sf5_a_file_that_undo_or_a_proposal_cites_is_not_written_over() {
    use af_api::contract::{EditResult, ElementKind, ReviewOpened, SaveResult};
    let folder = scratch("over-undo");
    let src = folder.join("src");
    let mut desktop = linked_case(&folder);
    edited(&mut desktop, |core, at| core.remove("cites_no_file", at));
    assert_eq!(hrefs_now(&mut desktop), ["linked-steering.sacm.xmi"]);
    never_written_over(&mut desktop, &src.join("linked-absent.sacm.xmi"), None);

    // The proposal alone, in the report of a case opened again.
    let steering = "linked-steering.sacm.xmi";
    assert!(matches!(
        desktop.read_linked_file(steering),
        LinkResult::Read { .. }
    ));
    let core = desktop.core_mut();
    assert!(matches!(
        core.start_proposal(None, None, 1.0),
        EditResult::Shown { .. }
    ));
    edited(&mut desktop, |core, at| {
        core.add_away(
            "G1",
            ElementKind::Goal,
            "linked-steering.sacm.xmi#SG2",
            false,
            None,
            at,
        )
    });
    let closed = desktop.core_mut().close_proposal(2.0);
    assert!(matches!(closed, EditResult::Shown { .. }), "{closed:?}");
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
    let case = src.join("linked-case.sacm.xmi");
    let report = folder.join("report.json");
    let core = desktop.core_mut();
    let (revision, shown) = (core.revision(), core.review_revision().unwrap_or_default());
    for saved in [
        desktop.save_to(&case, revision, false),
        desktop.save_review_to(&report, revision, shown, 1.0, true),
    ] {
        assert!(matches!(saved, SaveResult::Saved { .. }), "{saved:?}");
    }
    let mut desktop = linked_case(&folder);
    assert!(matches!(
        desktop.open_review_from(&report, 3.0),
        Ok(ReviewOpened::Opened { .. })
    ));
    assert_eq!(hrefs_now(&mut desktop), Vec::<String>::new());
    assert!(!desktop.core_mut().history().can_undo, "setup");
    never_written_over(&mut desktop, &src.join(steering), None);
    let _ = std::fs::remove_dir_all(&folder);
}

/// #1823: a report saved with no dialog, by Save Review or by an agent, is not
/// written over a file the case links to either, nor made under its name.
#[test]
fn sf5_a_report_saved_unasked_is_never_written_over_a_file_the_case_cites() {
    use af_api::contract::{EditResult, ElementKind, SaveResult};
    const REPORT: &str = "linked-case.sacm.review.json";
    let folder = scratch("report-unasked");
    let (mut desktop, _) = Desktop::start(&Args::default());
    let case = folder.join("src").join("linked-case.sacm.xmi");
    assert!(desktop.open_path(&case).is_ok(), "setup");
    let beside = desktop.beside("json").expect("a file");
    let named = beside
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(REPORT)
        .to_owned();
    let mut desktop = case_citing(&folder, &named);
    let core = desktop.core_mut();
    assert!(matches!(
        core.start_proposal(None, None, 1.0),
        EditResult::Shown { .. }
    ));
    edited(&mut desktop, |core, at| {
        core.add(Some("G1"), ElementKind::Goal, at)
    });
    let _ = desktop.core_mut().close_proposal(2.0);
    let core = desktop.core_mut();
    let (revision, shown) = (core.revision(), core.review_revision().unwrap_or_default());
    // Not there yet, and then a report opened.
    let refused = |desktop: &mut Desktop| {
        assert_eq!(
            desktop.save_review_to(&beside, revision, shown, 1.0, false),
            SaveResult::Refused {
                code: "AF-REPORT-018".to_owned(),
                document: None,
            }
        );
        let agent = desktop.agent_save(true);
        assert_eq!(
            agent.refused.map(|refusal| refusal.code).as_deref(),
            Some("AF-REPORT-018")
        );
    };
    refused(&mut desktop);
    assert!(!beside.exists(), "nothing written");
    let other = folder.join("other.json");
    assert!(matches!(
        desktop.save_review_to(&other, revision, shown, 1.0, true),
        SaveResult::Saved { .. }
    ));
    let report = std::fs::read(&other).unwrap_or_default();
    assert!(std::fs::write(&beside, &report).is_ok(), "setup");
    let mut desktop = linked_case(&folder);
    assert!(desktop.open_review_from(&beside, 2.0).is_ok(), "setup");
    let core = desktop.core_mut();
    let (revision, shown) = (core.revision(), core.review_revision().unwrap_or_default());
    assert_eq!(
        desktop.save_review_to(&beside, revision, shown, 3.0, false),
        SaveResult::Refused {
            code: "AF-REPORT-018".to_owned(),
            document: None,
        }
    );
    assert_eq!(std::fs::read(&beside).unwrap_or_default(), report);
    let _ = std::fs::remove_dir_all(&folder);
}

/// #1823: what was made of one case is not written once another is open,
/// whose files alone it would be held against; nor once the case is edited.
#[test]
fn an_export_of_a_case_no_longer_open_is_not_written() {
    use af_api::contract::{ElementKind, SaveResult};
    let folder = scratch("export-other");
    let mut desktop = linked_case(&folder);
    let made_at = desktop.core_mut().revision();
    let case = folder.join("src").join("linked-case.sacm.xmi");
    let before = std::fs::read(&case).unwrap_or_default();
    assert!(
        desktop
            .open_path(&samples().join("sample.sacm.xmi"))
            .is_ok(),
        "setup"
    );
    let refused = SaveResult::Refused {
        code: "AF-SAVE-006".to_owned(),
        document: None,
    };
    assert_eq!(desktop.export_to(&case, made_at, b"<svg/>"), refused);
    assert_eq!(std::fs::read(&case).unwrap_or_default(), before);
    let made_at = desktop.core_mut().revision();
    edited(&mut desktop, |core, at| {
        core.add(None, ElementKind::Goal, at)
    });
    let other = folder.join("other.svg");
    assert_eq!(desktop.export_to(&other, made_at, b"<svg/>"), refused);
    assert!(!other.exists());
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
    assert_eq!(recorded(&mut desktop), Vec::<String>::new());
    read(&mut desktop, STEERING);
    assert_eq!(states(&desktop), [(STEERING.to_owned(), LinkedState::Read)]);
    assert_eq!(recorded(&mut desktop), [STEERING]);
    let _ = std::fs::remove_dir_all(&folder);

    // Two readings alike, and one that failed beside one read, are one file
    // read: it stays read, with its digest.
    for failed in [false, true] {
        let folder = scratch("two-readings-alike");
        assert!(
            std::fs::create_dir_all(folder.join("src").join("z")).is_ok(),
            "setup"
        );
        let mut desktop = case_citing(&folder, other);
        read(&mut desktop, "linked-steering.sacm.xmi");
        if failed {
            assert!(desktop.core_mut().link_failed(other, "AF-LINKED-001"));
        } else {
            read(&mut desktop, other);
        }
        let _ = saved_in(&mut desktop, &folder.join("dst").join("deeper"));
        assert_eq!(
            states(&desktop),
            [(STEERING.to_owned(), LinkedState::Read)],
            "{failed}"
        );
        assert_eq!(recorded(&mut desktop), [STEERING], "{failed}");
        let _ = std::fs::remove_dir_all(&folder);
    }
}

/// The linked files whose digests the review's report would record.
fn recorded(desktop: &mut Desktop) -> Vec<String> {
    let af_api::contract::ReviewWrite::Written { json, .. } =
        desktop.core_mut().write_review("x", 1.0)
    else {
        panic!("not written");
    };
    let report: serde_json::Value = serde_json::from_str(&json).unwrap_or_default();
    let linked = report["case"]["linked"].as_array().cloned();
    linked
        .unwrap_or_default()
        .iter()
        .filter_map(|each| each["document"].as_str().map(str::to_owned))
        .collect()
}

/// #1823: a proposal made with a file whose readings are both let go waits,
/// as one whose file is not read, until the file is read as it was then.
#[test]
fn sf8_a_proposal_made_with_a_reading_let_go_is_stale() {
    use af_api::contract::{EditResult, ElementKind, ProposalState};
    let folder = scratch("two-readings-proposal");
    let src = folder.join("src");
    assert!(std::fs::create_dir_all(src.join("z")).is_ok(), "setup");
    let other = "z/../linked-steering.sacm.xmi";
    let steering = src.join("linked-steering.sacm.xmi");
    let as_it_was = std::fs::read_to_string(&steering).unwrap_or_default();
    let mut desktop = case_citing(&folder, other);
    let _ = desktop.read_linked_file("linked-steering.sacm.xmi");
    let core = desktop.core_mut();
    assert!(matches!(
        core.start_proposal(None, None, 1.0),
        EditResult::Shown { .. }
    ));
    edited(&mut desktop, |core, at| {
        core.add(Some("G1"), ElementKind::Goal, at)
    });
    let _ = desktop.core_mut().close_proposal(2.0);
    let changed = format!("{as_it_was}\n");
    assert!(std::fs::write(&steering, changed).is_ok(), "setup");
    let _ = desktop.read_linked_file(other);
    let state = |desktop: &mut Desktop| {
        let review = desktop.core_mut().review().expect("a review");
        review.proposals[0].state
    };
    assert_eq!(state(&mut desktop), ProposalState::Current);
    let _ = saved_in(&mut desktop, &folder.join("dst").join("deeper"));
    assert_eq!(state(&mut desktop), ProposalState::Stale);
    assert!(std::fs::write(&steering, as_it_was).is_ok(), "setup");
    let _ = desktop.read_linked_file(STEERING);
    assert_eq!(state(&mut desktop), ProposalState::Current);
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
    let text = std::fs::read_to_string(&saved).unwrap_or_default();
    let whole = format!("<citedElement href=\"{STEERING}?version=2&amp;a=%20#AG1\"");
    assert!(text.contains(&whole), "{text}");
    let (mut again, _) = Desktop::start(&Args::default());
    assert!(again.open_path(&saved).is_ok());
    let read = again.read_linked_file(&format!("{STEERING}?version=2&a=%20"));
    assert!(matches!(read, LinkResult::Read { .. }), "{read:?}");
    let _ = std::fs::remove_dir_all(&folder);
}

/// #1823: a reference that is nothing but a query names the case itself, in
/// any folder.
#[test]
fn sf8_a_save_elsewhere_keeps_a_reference_to_the_case_itself() {
    let folder = scratch("query-only");
    let mut desktop = case_citing(&folder, "?version=2");
    edited(&mut desktop, |core, at| {
        core.add(None, af_api::contract::ElementKind::Goal, at)
    });
    let saved = saved_in(&mut desktop, &folder.join("dst").join("deeper"));
    assert_eq!(hrefs_in(&saved), [STEERING, "?version=2"]);
    assert!(desktop.core_mut().history().can_undo, "Undo is kept");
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

    // One the system does not resolve, for another reason than that it is not
    // there: on Windows no name holds a `<`.
    let folder = scratch("not-resolved");
    let mut desktop = case_citing(&folder, "a%3Cb.sacm.xmi");
    refused_elsewhere(&mut desktop, &folder, "AF-SAVE-008", "a%3Cb.sacm.xmi");
    let _ = std::fs::remove_dir_all(&folder);
}

/// The linked case in `folder` open, its steering file read, and P1 closed,
/// which cites `SG2` of that file.
fn proposed_citation(folder: &std::path::Path) -> Desktop {
    use af_api::contract::{EditResult, ElementKind};
    let mut desktop = linked_case(folder);
    let read = desktop.read_linked_file("linked-steering.sacm.xmi");
    assert!(matches!(read, LinkResult::Read { .. }), "{read:?}");
    let started = desktop.core_mut().start_proposal(None, None, 1.0);
    assert!(matches!(started, EditResult::Shown { .. }), "{started:?}");
    edited(&mut desktop, |core, at| {
        let cites = "linked-steering.sacm.xmi#SG2";
        core.add_away("G1", ElementKind::Goal, cites, false, None, at)
    });
    let closed = desktop.core_mut().close_proposal(2.0);
    assert!(matches!(closed, EditResult::Shown { .. }), "{closed:?}");
    desktop
}

/// P1's state, and why it is stale.
fn p1(desktop: &mut Desktop) -> (af_api::contract::ProposalState, Option<String>) {
    let review = desktop.core_mut().review().expect("a review");
    let held = review.proposals[0].held.as_ref();
    let why = held.map(|held| format!("{} {}", held.code, held.arguments.join(" ")));
    (review.proposals[0].state, why)
}

/// #1823: a proposal that cites a file with no name from the folder the case
/// is saved to is not made again, there or once its report is opened again,
/// though another file of that name is cited and read there by then.
#[test]
fn sf8_a_proposal_whose_cited_file_has_no_name_from_the_new_folder_is_not_made_again() {
    use af_api::contract::{ProposalState, ReviewOpened, ReviewResult, SaveResult};
    let steering = "linked-steering.sacm.xmi";
    let folder = scratch("cited-unnamed");
    let mut desktop = proposed_citation(&folder);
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
    let gone = folder.join("src").join(steering);
    let bytes = std::fs::read(&gone).unwrap_or_default();
    assert!(std::fs::remove_file(&gone).is_ok(), "setup");
    let there = folder.join("dst").join("deeper");
    let case = saved_in(&mut desktop, &there);
    let why = Some(format!("AF-REVIEW-077 P1 {steering}"));
    let not_again = |desktop: &mut Desktop| {
        assert_eq!(p1(desktop), (ProposalState::Stale, why.clone()));
        let again = desktop.core_mut().remake_proposal("P1", 3.0);
        let ReviewResult::Refused { code, arguments } = again else {
            panic!("{again:?}");
        };
        assert_eq!(
            (code.as_str(), arguments),
            ("AF-REVIEW-077", vec!["P1".to_owned(), steering.to_owned()])
        );
        assert_eq!(p1(desktop), (ProposalState::Stale, why.clone()));
    };
    not_again(&mut desktop);
    let report = folder.join("report.json");
    let core = desktop.core_mut();
    let (revision, shown) = (core.revision(), core.review_revision().unwrap_or_default());
    let saved = desktop.save_review_to(&report, revision, shown, 4.0, true);
    assert!(matches!(saved, SaveResult::Saved { .. }), "{saved:?}");

    // Another file of the name, which the case cites from there.
    assert!(std::fs::write(there.join(steering), bytes).is_ok(), "setup");
    let cited = std::fs::read_to_string(&case)
        .unwrap_or_default()
        .replace(ABSENT, steering);
    assert!(std::fs::write(&case, cited).is_ok(), "setup");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&case).is_ok(), "setup");
    let opened = desktop.open_review_from(&report, 5.0);
    assert!(
        matches!(opened, Ok(ReviewOpened::Opened { .. })),
        "{opened:?}"
    );
    let read = desktop.read_linked_file(steering);
    assert!(matches!(read, LinkResult::Read { .. }), "{read:?}");
    not_again(&mut desktop);
    // Nor is its citation taken for one of that file by another save.
    let _ = saved_in(&mut desktop, &folder.join("other"));
    assert_eq!(
        hrefs_now(&mut desktop),
        [format!("../dst/deeper/{steering}")]
    );
    let af_api::contract::ReviewWrite::Written { json, .. } =
        desktop.core_mut().write_review("x", 6.0)
    else {
        panic!("not written");
    };
    let kept: serde_json::Value = serde_json::from_str(&json).unwrap_or_default();
    assert_eq!(
        kept["proposals"][0]["commands"][0]["cites"],
        format!("{steering}#SG2"),
        "{json}"
    );
    not_again(&mut desktop);
    let _ = std::fs::remove_dir_all(&folder);
}

/// #1823: one whose cited file has a name from there is made again, also
/// once that file has changed.
#[test]
fn sf8_a_proposal_whose_cited_file_kept_a_name_is_made_again() {
    use af_api::contract::{ProposalState, ReviewResult};
    let folder = scratch("cited-named");
    let mut desktop = proposed_citation(&folder);
    let _ = saved_in(&mut desktop, &folder.join("dst").join("deeper"));
    let file = folder.join("src").join("linked-steering.sacm.xmi");
    let changed = std::fs::read_to_string(&file).unwrap_or_default() + "\n";
    assert!(std::fs::write(&file, changed).is_ok(), "setup");
    let read = desktop.read_linked_file(STEERING);
    assert!(matches!(read, LinkResult::Read { .. }), "{read:?}");
    assert_eq!(p1(&mut desktop).0, ProposalState::Stale);
    let again = desktop.core_mut().remake_proposal("P1", 3.0);
    assert!(matches!(again, ReviewResult::Done { .. }), "{again:?}");
    assert_eq!(p1(&mut desktop), (ProposalState::Current, None));
    let _ = std::fs::remove_dir_all(&folder);
}
