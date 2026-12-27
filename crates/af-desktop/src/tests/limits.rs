//! Files over their size limit.

use crate::tests::saving::save;
use crate::tests::{change, opened, scratch};
use crate::{Args, Desktop, STORE_BYTES_MAX, library, read_store, recovery};
use af_api::contract::{FoundRecovery, OpenResult, ReviewOpened, SaveResult};
use std::path::Path;

/// Makes `path` `length` bytes long, of zeros, without writing them.
fn sized(path: &Path, length: u64) {
    let file = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
        .unwrap_or_else(|error| panic!("setup: {error}"));
    file.set_len(length)
        .unwrap_or_else(|error| panic!("setup: {error}"));
}

/// The refusal of a case of `length` bytes, as libSACM gives it.
fn too_large(length: u64) -> Option<(String, Vec<af_api::contract::ArgumentValue>)> {
    Some((
        "SACM-SEC-003/input-bytes".to_owned(),
        vec![
            af_api::contract::ArgumentValue::Count(length),
            af_api::contract::ArgumentValue::Count(af_api::case_bytes_max()),
        ],
    ))
}

pub(crate) fn refused(
    result: &OpenResult,
) -> Option<(String, Vec<af_api::contract::ArgumentValue>)> {
    match result {
        OpenResult::Refused(refusal) => Some((
            refusal.template.clone(),
            refusal
                .arguments
                .iter()
                .map(|argument| argument.value.clone())
                .collect(),
        )),
        OpenResult::Opened { .. } => None,
    }
}

#[test]
fn a_case_over_the_size_limit_is_refused_by_its_length_and_nothing_is_open() {
    // SD14, GP2: refused as libSACM refuses it, with the file's length,
    // from the dialog, the recent files and the command line; what was
    // open is closed, as by any refused file, and Save has no file.
    let (directory, file) = scratch("case-too-large");
    let huge = directory.join("huge.sacm.xmi");
    let length = af_api::case_bytes_max() + 1024;
    sized(&huge, length);
    let mut desktop = opened(&file);
    let Ok(opened) = desktop.open_path(&huge) else {
        panic!("not read");
    };
    assert_eq!(refused(&opened.result), too_large(length));
    assert!(desktop.core.counts().is_none(), "nothing open");
    assert_eq!(desktop.save_path(), None);
    // A recent file grown past the limit since it was listed.
    let id = desktop.recent_files()[0].id.clone();
    sized(&file, length);
    let Ok(Some(again)) = desktop.open_recent(&id) else {
        panic!("not on the list");
    };
    assert_eq!(refused(&again.result), too_large(length));
    let (desktop, line) = Desktop::start(&Args {
        file: Some(huge),
        smoke: true,
    });
    assert!(!desktop.initial_opened());
    assert!(
        line.unwrap_or_default().contains("code=SACM-SEC-003"),
        "logged with its code"
    );
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_file_grown_past_the_size_limit_on_disk_is_changed_and_not_written_over() {
    // SD14: not read to compare; a file larger than a case is read is
    // not what the document was read from.
    let (directory, file) = scratch("grown-on-disk");
    let mut desktop = opened(&file);
    change(&mut desktop);
    sized(&file, af_api::case_bytes_max() + 1);
    assert_eq!(
        save(&mut desktop, &file),
        SaveResult::Refused {
            code: "AF-SAVE-004".to_owned(),
            document: None
        }
    );
    assert_eq!(
        std::fs::metadata(&file).map(|found| found.len()).ok(),
        Some(af_api::case_bytes_max() + 1)
    );
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_report_over_its_cap_is_refused_unread() {
    // SD14, GP2: AF-REPORT-012, with its length and the cap.
    let (directory, file) = scratch("report-too-large");
    let report = directory.join("case.review.json");
    let length = af_review::report::BYTES_MAX + 1;
    sized(&report, length);
    let mut desktop = opened(&file);
    assert_eq!(
        desktop.open_review_from(&report, 1.0),
        Ok(ReviewOpened::Refused {
            code: "AF-REPORT-012".to_owned(),
            arguments: vec![length.to_string(), af_review::report::BYTES_MAX.to_string()],
        })
    );
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_copy_over_its_cap_is_set_aside_unread_and_said_once() {
    // SD14, GP2: AF-RECOVER-005.
    let (directory, file) = scratch("recovery-too-large");
    let folder = directory.join("case.sacm.xmi.af");
    assert!(recovery::keep_new(&af_files::paths::System, &file, b"{}", 0, |_| true).is_ok());
    sized(
        &folder.join("recovery.json"),
        af_api::RECOVERY_BYTES_MAX + 1,
    );
    let mut desktop = opened(&file);
    assert_eq!(
        desktop.recovery_found(),
        Some(FoundRecovery::Unreadable {
            code: "AF-RECOVER-005".to_owned()
        })
    );
    assert_eq!(desktop.recovery_found(), None, "said once");
    assert!(!folder.join("recovery.json").exists(), "set aside");
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_pattern_chosen_or_listed_over_its_cap_is_no_pattern() {
    // SD14: the library's 4 MiB, the length read first and the read
    // stopped there.
    let (directory, _) = scratch("pattern-too-large");
    let pattern = directory.join("pattern.sacm.xmi");
    sized(&pattern, library::MAX_BYTES + 1);
    let folders = vec![directory.to_string_lossy().into_owned()];
    assert_eq!(
        library::text(
            &folders,
            &pattern.to_string_lossy(),
            &af_files::paths::System
        ),
        Some(String::new())
    );
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn the_pages_caps_are_the_cores() {
    // #910: the page refuses a file it is given by its size before
    // reading it, against these caps, written in `ui/src/shell/fileCaps.ts`
    // as a product of integers.
    let source = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ui/src/shell/fileCaps.ts"),
    )
    .unwrap_or_default();
    let cap = |name: &str| -> Option<u64> {
        let line = source
            .lines()
            .find(|line| line.starts_with(&format!("export const {name} = ")))?;
        let product = line.split(" = ").nth(1)?.trim_end_matches(';');
        product
            .split(" * ")
            .map(|factor| factor.trim().parse::<u64>().ok())
            .product()
    };
    assert_eq!(cap("CASE_BYTES_MAX"), Some(af_api::case_bytes_max()));
    assert_eq!(cap("REPORT_BYTES_MAX"), Some(af_review::report::BYTES_MAX));
    assert_eq!(cap("PATTERN_BYTES_MAX"), Some(library::MAX_BYTES));
    assert_eq!(
        cap("CHANGES_BYTES_MAX"),
        Some(af_api::changes::changes_bytes_max())
    );
}

#[test]
fn a_list_kept_over_its_cap_is_read_as_none() {
    // SD14: the recent files and the library's folders, as when they
    // cannot be read.
    let (directory, _) = scratch("store-too-large");
    let store = directory.join("recent.json");
    let mut list = b"[]".to_vec();
    list.resize(usize::try_from(STORE_BYTES_MAX).unwrap_or(usize::MAX), b' ');
    assert!(std::fs::write(&store, &list).is_ok());
    assert_eq!(
        read_store(&store).map(|bytes| bytes.len()),
        Some(list.len())
    );
    list.push(b' ');
    assert!(std::fs::write(&store, &list).is_ok());
    assert_eq!(read_store(&store), None);
    let _ = std::fs::remove_dir_all(&directory);
}
