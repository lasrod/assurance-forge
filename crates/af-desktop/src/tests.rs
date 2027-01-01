//! The desktop without its window, on real files in a folder of the test's own.

mod agents;
mod beside;
mod copies;
mod limits;
mod live;
pub(crate) mod named;
mod opened_files;
#[cfg(windows)]
mod refused_for_a_moment;
mod reviews;
pub(crate) mod saving;

use crate::Args;
use crate::Desktop;
use crate::saving::SavedThenReview;
use af_api::contract::SaveResult;
use std::path::{Path, PathBuf};

fn testdata(path: &str) -> PathBuf {
    PathBuf::from(format!(
        "{}/../../testdata/{path}",
        env!("CARGO_MANIFEST_DIR")
    ))
}

/// A folder of its own for one test, with a copy of the core sample.
fn scratch(test: &str) -> (PathBuf, PathBuf) {
    let directory = std::env::temp_dir().join(format!("af-desktop-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    assert!(std::fs::create_dir_all(&directory).is_ok());
    let copy = directory.join("case.sacm.xmi");
    assert!(std::fs::copy(testdata("sacm/sacm_example_core_argument.sacm.xmi"), &copy).is_ok());
    (directory, copy)
}

/// Adds a top-level Goal: a change to save.
fn change(desktop: &mut Desktop) {
    let revision = desktop.core.revision();
    assert!(matches!(
        desktop
            .core
            .add(None, af_api::contract::ElementKind::Goal, revision),
        af_api::contract::EditResult::Applied { .. }
    ));
}

/// Files a finding on the core sample's top claim: a change to the review.
fn review_change(desktop: &mut Desktop) {
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let guideline = catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .map(|profile| profile.review_passes[0].guideline_ids[0].clone())
        .unwrap_or_else(|| panic!("setup"));
    assert!(matches!(
        desktop
            .core
            .file_finding("cl_top", &[guideline], "Vague.", None, None, 1.0),
        af_api::contract::ReviewResult::Done { .. }
    ));
}

fn strict(bytes: &[u8]) -> Option<sacm::model::Document> {
    let options = sacm::xmi::ReadOptions::default().with_mode(sacm::xmi::Mode::Strict);
    sacm::xmi::read(bytes, &options)
        .ok()
        .map(|output| output.into_document())
}

/// File ▸ Save of the case as it is now to the file it was opened from,
/// and of the review on screen (SG5 of the agent save plan).
fn save_both(desktop: &mut Desktop, path: &Path, chosen: bool) -> SavedThenReview {
    let revision = desktop.core.revision();
    let review_revision = desktop.core.review_revision();
    desktop.save_with_review(path, revision, chosen, review_revision)
}

/// How the review's save after the case's fared, of a save done.
fn review_of(then: &SavedThenReview) -> Option<&SaveResult> {
    match then {
        SavedThenReview::Done(SaveResult::Saved { review, .. }) => review.as_deref(),
        _ => None,
    }
}

/// A desktop with the file at `path` opened, as the open dialog or a
/// recent file opens it.
fn opened(path: &Path) -> Desktop {
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(path).is_ok());
    desktop
}

#[path = "../../af-files/tests/common/tried.rs"]
mod tried;
