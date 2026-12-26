//! The recovery copy, against the plan's "Done when" 1 and 2: a copy of every
//! sample, edited, restores to the document copied, and undo takes the
//! restore back; a copy of a saved document is not made; a copy that cannot
//! be read, or one of other content, is told apart and leaves the document
//! as it was.

use af_api::contract::{EditResult, ElementKind, OpenResult, TextField, WriteResult};
use af_api::{Core, FoundRecovery, RECOVER_TOO_LARGE, RECOVERY_BYTES_MAX, RecoveryCopy};
use af_layout::Style;

const WRITTEN_AT: f64 = 1_764_000_000_000.0;

fn testdata(name: &str) -> Vec<u8> {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

/// The repository's own samples.
fn samples() -> Vec<(String, Vec<u8>)> {
    let folder = format!("{}/../../testdata/sacm", env!("CARGO_MANIFEST_DIR"));
    let mut found: Vec<_> = std::fs::read_dir(&folder)
        .unwrap_or_else(|error| panic!("setup: {folder}: {error}"))
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.to_string_lossy().ends_with(".xmi"))
        .map(|path| {
            let name = path.to_string_lossy().into_owned();
            let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{name}: {error}"));
            (name, bytes)
        })
        .collect();
    found.sort();
    found
}

fn opened(bytes: &[u8]) -> Option<Core> {
    let mut core = Core::without_fonts(Style::default(), "en");
    matches!(core.open(bytes), OpenResult::Opened { .. }).then_some(core)
}

fn core_sample() -> (Vec<u8>, Core) {
    let bytes = testdata("sacm_example_core_argument.sacm.xmi");
    let core = opened(&bytes).unwrap_or_else(|| panic!("setup: the core sample opens"));
    (bytes, core)
}

/// The document as the checked write gives it: what tells two documents
/// apart here, since libSACM writes deterministically.
fn xmi(core: &mut Core) -> String {
    match core.write() {
        WriteResult::Written { xmi, .. } => xmi,
        WriteResult::Refused { code } => panic!("refused {code}"),
    }
}

/// Adds a top-level Goal and names it. `false` when the file has nowhere to
/// add one.
fn edit(core: &mut Core) -> bool {
    let EditResult::Applied {
        element: Some(goal),
        ..
    } = core.add(None, ElementKind::Goal, core.revision())
    else {
        return false;
    };
    matches!(
        core.set_text(&goal, TextField::Name, "復元 & <restored>"),
        EditResult::Applied { .. }
    )
}

fn copy(core: &Core) -> String {
    match core.recovery_copy("case.sacm.xmi", WRITTEN_AT) {
        RecoveryCopy::Keep { copy, revision } => {
            assert_eq!(revision, core.revision());
            copy
        }
        other => panic!("no copy: {other:?}"),
    }
}

#[test]
fn a_copy_of_every_sample_edited_restores_to_the_document_copied() {
    let mut restored = 0;
    for (name, bytes) in samples() {
        let Some(mut core) = opened(&bytes) else {
            continue;
        };
        if !edit(&mut core) {
            continue;
        }
        let kept = copy(&core);
        let edited = xmi(&mut core);

        // The application ended; the file is opened again.
        let Some(mut again) = opened(&bytes) else {
            panic!("{name}: opened once, refused the second time");
        };
        let unedited = xmi(&mut again);
        assert_eq!(
            again.read_recovery(kept.as_bytes()),
            FoundRecovery::Found {
                name: "case.sacm.xmi".to_owned(),
                written_at: WRITTEN_AT,
                base_matches: true,
                findings: 0,
                proposals: 0,
                marks: 0,
                requests: 0,
                decisions: 0,
                suggestions: 0,
                review_of_other_file: false,
            },
            "{name}"
        );
        let revision = again.revision();
        assert!(
            matches!(again.restore(kept.as_bytes()), EditResult::Applied { revision: r, .. } if r == revision + 1),
            "{name}: not restored"
        );
        assert_eq!(
            xmi(&mut again),
            edited,
            "{name}: restored to another document"
        );
        assert!(again.history().modified, "{name}");

        // Undo shows the file as it was saved.
        assert!(matches!(again.undo(), EditResult::Applied { .. }), "{name}");
        assert_eq!(xmi(&mut again), unedited, "{name}");
        assert!(!again.history().modified, "{name}");
        restored += 1;
    }
    assert!(restored >= 11, "setup: only {restored} samples restored");
}

#[test]
fn a_document_in_its_saved_state_has_no_copy() {
    let (_, mut core) = core_sample();
    assert!(matches!(
        core.recovery_copy("a", WRITTEN_AT),
        RecoveryCopy::Remove { .. }
    ));
    assert!(edit(&mut core));
    copy(&core);
    // Undo back to the saved state.
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert!(matches!(
        core.recovery_copy("a", WRITTEN_AT),
        RecoveryCopy::Remove { .. }
    ));
    // Saved.
    assert!(matches!(core.redo(), EditResult::Applied { .. }));
    let WriteResult::Written { revision, .. } = core.write() else {
        panic!("not written");
    };
    assert!(core.mark_saved(revision, 0.0));
    assert_eq!(
        core.recovery_copy("a", WRITTEN_AT),
        RecoveryCopy::Remove {
            revision: core.revision()
        }
    );
}

#[test]
fn a_copy_made_after_a_save_is_of_what_the_save_wrote() {
    let (bytes, mut core) = core_sample();
    assert!(edit(&mut core));
    let WriteResult::Written { revision, xmi } = core.write() else {
        panic!("not written");
    };
    assert!(core.mark_saved(revision, 0.0));
    assert!(edit(&mut core));
    let kept = copy(&core);

    // The file as saved: the copy is of its content.
    let Some(saved) = opened(xmi.as_bytes()) else {
        panic!("the saved file opens");
    };
    assert!(matches!(
        saved.read_recovery(kept.as_bytes()),
        FoundRecovery::Found {
            base_matches: true,
            ..
        }
    ));
    // The file as it was before the save is other content (R6).
    let Some(before) = opened(&bytes) else {
        panic!("the sample opens");
    };
    assert!(matches!(
        before.read_recovery(kept.as_bytes()),
        FoundRecovery::Found {
            base_matches: false,
            ..
        }
    ));
}

#[test]
fn a_write_not_saved_does_not_change_the_base() {
    let (bytes, mut core) = core_sample();
    assert!(edit(&mut core));
    // Written, but the shell did not save it (a refused or cancelled save).
    xmi(&mut core);
    let kept = copy(&core);
    let Some(file) = opened(&bytes) else {
        panic!("the sample opens");
    };
    assert!(matches!(
        file.read_recovery(kept.as_bytes()),
        FoundRecovery::Found {
            base_matches: true,
            ..
        }
    ));
}

#[test]
fn a_copy_that_cannot_be_read_is_told_apart_and_changes_nothing() {
    let (_, mut source) = core_sample();
    assert!(edit(&mut source));
    let kept = copy(&source);
    let mut envelope: serde_json::Value =
        serde_json::from_str(&kept).unwrap_or_else(|error| panic!("setup: {error}"));

    let mut later = envelope.clone();
    later["version"] = serde_json::json!(99);
    envelope["xmi"] = serde_json::json!("<not-sacm/>");
    let cases = [
        ("not json".to_owned(), "AF-RECOVER-002"),
        ("{}".to_owned(), "AF-RECOVER-002"),
        (later.to_string(), "AF-RECOVER-002"),
        (envelope.to_string(), "AF-RECOVER-003"),
    ];
    for (bytes, code) in cases {
        let (_, mut core) = core_sample();
        let revision = core.revision();
        let before = xmi(&mut core);
        assert_eq!(
            core.read_recovery(bytes.as_bytes()),
            FoundRecovery::Unreadable {
                code: code.to_owned()
            },
            "{bytes:.40}"
        );
        assert_eq!(
            core.restore(bytes.as_bytes()),
            EditResult::Refused {
                code: code.to_owned()
            }
        );
        assert_eq!(core.revision(), revision);
        assert_eq!(xmi(&mut core), before);
        assert!(!core.history().modified);
    }
}

#[test]
fn a_copy_of_the_document_it_is_restores_nothing() {
    let (_, mut core) = core_sample();
    assert!(edit(&mut core));
    let kept = copy(&core);
    // Opened from what the copy holds: restoring it changes nothing.
    let edited = xmi(&mut core);
    let Some(mut again) = opened(edited.as_bytes()) else {
        panic!("the edited document opens");
    };
    assert_eq!(again.restore(kept.as_bytes()), EditResult::Unchanged);
    assert!(!again.history().can_undo);
}

#[test]
fn nothing_open_has_no_copy_and_nothing_to_restore_into() {
    let (_, mut source) = core_sample();
    assert!(edit(&mut source));
    let kept = copy(&source);
    let mut core = Core::without_fonts(Style::default(), "en");
    let nothing = "AF-RECOVER-001".to_owned();
    assert_eq!(
        core.recovery_copy("a", WRITTEN_AT),
        RecoveryCopy::Refused {
            code: nothing.clone()
        }
    );
    assert_eq!(
        core.read_recovery(kept.as_bytes()),
        FoundRecovery::Unreadable {
            code: nothing.clone()
        }
    );
    assert_eq!(
        core.restore(kept.as_bytes()),
        EditResult::Refused { code: nothing }
    );
}

#[test]
fn a_copy_of_other_content_restored_is_still_flagged_after_another_crash() {
    // The copy's changes began from the core sample.
    let (_, mut source) = core_sample();
    assert!(edit(&mut source));
    let kept = copy(&source);
    // Another program saved the file since: it holds other content.
    let theirs = testdata("sample.sacm.xmi");
    let Some(mut core) = opened(&theirs) else {
        panic!("setup: the sample opens");
    };
    assert!(matches!(
        core.read_recovery(kept.as_bytes()),
        FoundRecovery::Found {
            base_matches: false,
            ..
        }
    ));
    assert!(matches!(
        core.restore(kept.as_bytes()),
        EditResult::Applied { .. }
    ));
    // Edited again, and the application ends again: the next copy still
    // says its changes did not begin from what the file holds.
    assert!(edit(&mut core));
    let again = copy(&core);
    let Some(file) = opened(&theirs) else {
        panic!("setup: the sample opens");
    };
    assert!(matches!(
        file.read_recovery(again.as_bytes()),
        FoundRecovery::Found {
            base_matches: false,
            ..
        }
    ));
}

#[test]
fn a_copy_over_its_cap_is_refused_and_one_at_it_read() {
    // SD14: a copy the cap long, padded with the spaces JSON allows after
    // it, reads; one byte more is refused unread, by read and by restore,
    // and changes nothing.
    let (_, mut source) = core_sample();
    assert!(edit(&mut source));
    let mut kept = copy(&source).into_bytes();
    let cap = usize::try_from(RECOVERY_BYTES_MAX).unwrap_or(usize::MAX);
    kept.resize(cap, b' ');
    let (_, mut core) = core_sample();
    assert!(matches!(
        core.read_recovery(&kept),
        FoundRecovery::Found { .. }
    ));
    kept.push(b' ');
    let revision = core.revision();
    let before = xmi(&mut core);
    let refused = RECOVER_TOO_LARGE.to_owned();
    assert_eq!(
        core.read_recovery(&kept),
        FoundRecovery::Unreadable {
            code: refused.clone()
        }
    );
    assert_eq!(core.restore(&kept), EditResult::Refused { code: refused });
    assert_eq!(core.revision(), revision);
    assert_eq!(xmi(&mut core), before);
}

#[test]
fn a_copy_that_would_be_over_its_cap_is_not_kept() {
    // SD14: one that would be set aside when it is found is not written.
    let mut core = opened(&testdata("prechecks.sacm.xmi"))
        .unwrap_or_else(|| panic!("setup: the sample opens"));
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let Some(guideline) = catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .map(|profile| profile.review_passes[0].guideline_ids[0].clone())
    else {
        panic!("setup: claim_review")
    };
    let problem = "x".repeat(usize::try_from(RECOVERY_BYTES_MAX).unwrap_or(usize::MAX));
    let filed = core.file_finding("G3", &[guideline], &problem, None, None, WRITTEN_AT);
    assert!(
        matches!(filed, af_api::contract::ReviewResult::Done { .. }),
        "setup: {filed:?}"
    );
    assert_eq!(
        core.recovery_copy("case.sacm.xmi", WRITTEN_AT),
        RecoveryCopy::Refused {
            code: RECOVER_TOO_LARGE.to_owned()
        }
    );
}

/// A copy whose review is numbered near the largest number, or holds an id
/// twice, is not one this build wrote: it is told apart as any other it
/// cannot read, as such a report is refused, and nothing is restored.
#[test]
fn a_copy_whose_review_would_give_an_id_twice_is_not_read() {
    let (_, mut core) = core_sample();
    let node = core.outline().expect("open").rows[0].id.clone();
    for at in [1.0, 2.0] {
        let nodes = vec![node.clone()];
        core.ask_review(af_api::contract::ReviewScope::Element, nodes, None, at);
    }
    let kept = copy(&core);
    assert!(
        matches!(
            core.read_recovery(kept.as_bytes()),
            FoundRecovery::Found { requests: 2, .. }
        ),
        "setup: a copy with two requests is read"
    );
    let with = |change: &dyn Fn(&mut serde_json::Value)| {
        let mut json: serde_json::Value =
            serde_json::from_str(&kept).unwrap_or_else(|error| panic!("setup: {error}"));
        change(&mut json["review"]);
        json.to_string()
    };
    let largest = u32::MAX;
    for refused in [
        with(&|review| review["last"] = largest.into()),
        with(&|review| review["lastProposal"] = largest.into()),
        with(&|review| review["lastRequest"] = largest.into()),
        with(&|review| review["requests"][1]["id"] = format!("R{largest}").into()),
        with(&|review| review["requests"][1]["id"] = "R1".into()),
    ] {
        assert!(matches!(
            core.read_recovery(refused.as_bytes()),
            FoundRecovery::Unreadable { .. }
        ));
        let before = core.revision();
        assert!(matches!(
            core.restore(refused.as_bytes()),
            EditResult::Refused { .. }
        ));
        assert_eq!(core.revision(), before);
    }
}
