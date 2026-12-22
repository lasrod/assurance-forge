//! Files opened: at start, from a list, and refused.

use crate::tests::saving::save;
use crate::tests::{change, scratch, strict, testdata};
use crate::{Args, CASE_EXTENSIONS, Desktop, log_line, unpack_fonts};
use af_api::Unwatched;
use af_api::contract::{DiagnosticCounts, OpenResult, OpenedFile as Opened, SaveResult};
use std::path::{Path, PathBuf};

#[test]
fn the_first_argument_that_is_not_a_flag_is_the_file() {
    let args = |list: &[&str]| Args::parse(list.iter().map(|arg| (*arg).to_owned()));
    assert_eq!(args(&[]), Args::default());
    assert_eq!(
        args(&["--smoke", "a.xmi", "b.xmi"]),
        Args {
            file: Some(PathBuf::from("a.xmi")),
            smoke: true
        }
    );
    assert_eq!(
        args(&["--unknown", "a.xmi"]),
        Args {
            file: Some(PathBuf::from("a.xmi")),
            smoke: false
        }
    );
}

#[test]
fn a_file_named_at_start_opens_before_the_fonts_and_is_logged() {
    let path = testdata("sacm/sacm_example_core_argument.sacm.xmi");
    let (mut desktop, line) = Desktop::start(&Args {
        file: Some(path.clone()),
        smoke: false,
    });
    assert!(desktop.initial_opened());
    let line = line.unwrap_or_default();
    assert!(line.starts_with("af-desktop opened file="), "{line}");
    assert!(
        line.ends_with("revision=1 nodes=8 edges=7 errors=1 warnings=1"),
        "{line}"
    );
    let initial = desktop.initial.take();
    assert_eq!(
        initial.map(|opened| opened.name),
        Some("sacm_example_core_argument.sacm.xmi".to_owned())
    );
    // Once the list is loaded, the file is its most recent one.
    assert!(desktop.recent_files().is_empty());
    let store = std::env::temp_dir().join(format!(
        "af-desktop-initial-{}/recent.json",
        std::process::id()
    ));
    desktop.load_recent(store.clone());
    let names: Vec<&str> = desktop
        .recent_files()
        .iter()
        .map(|file| file.name.as_str())
        .collect();
    assert_eq!(names, ["sacm_example_core_argument.sacm.xmi"]);
    assert_eq!(desktop.recent_files()[0].nodes, 8);
    if let Some(directory) = store.parent() {
        let _ = std::fs::remove_dir_all(directory);
    }
}

#[test]
fn the_dialogs_offer_sacm_first_and_still_open_the_older_names() {
    // The save dialog's default extension is the first one (NC6).
    assert_eq!(CASE_EXTENSIONS[0], "sacm");
    for older in ["xmi", "xml"] {
        assert!(CASE_EXTENSIONS.contains(&older), "{older}");
    }
}

#[test]
fn a_sacm_file_named_at_start_opens_saves_under_its_name_and_has_its_review_beside() {
    // As the system starts the application for a file associated with it.
    let directory = std::env::temp_dir().join(format!("af-desktop-sacm-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    assert!(std::fs::create_dir_all(&directory).is_ok());
    let case = directory.join("brake.sacm");
    assert!(std::fs::copy(testdata("sacm/sacm_example_core_argument.sacm.xmi"), &case).is_ok());
    let args = Args::parse([case.to_string_lossy().into_owned()]);
    assert_eq!(args.file.as_deref(), Some(case.as_path()));
    let (mut desktop, line) = Desktop::start(&args);
    assert!(desktop.initial_opened(), "{line:?}");
    let initial = desktop.initial.take();
    assert_eq!(
        initial.map(|opened| opened.name),
        Some("brake.sacm".to_owned())
    );
    assert_eq!(desktop.save_path(), Some(case.as_path()));
    assert_eq!(
        desktop.beside("json"),
        Some(directory.join("brake.review.json"))
    );
    assert_eq!(
        desktop.beside("md"),
        Some(directory.join("brake.review.md"))
    );
    change(&mut desktop);
    let saved = save(&mut desktop, &case);
    assert!(
        matches!(saved, SaveResult::Saved { ref name, .. } if name == "brake.sacm"),
        "{saved:?}"
    );
    assert!(strict(&std::fs::read(&case).unwrap_or_default()).is_some());
    let left: Vec<_> = std::fs::read_dir(&directory)
        .map(|entries| entries.flatten().map(|entry| entry.file_name()).collect())
        .unwrap_or_default();
    assert_eq!(left, ["brake.sacm"]);
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_recent_file_opens_again_and_one_that_is_gone_leaves_the_list() {
    let directory = std::env::temp_dir().join(format!("af-desktop-reopen-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&directory);
    let copy = directory.join("copy.sacm.xmi");
    let sample = testdata("sacm/sacm_example_core_argument.sacm.xmi");
    assert!(std::fs::copy(&sample, &copy).is_ok());

    let (mut desktop, _) = Desktop::start(&Args::default());
    assert_eq!(
        desktop
            .open_path(&directory.join("missing.xmi"))
            .err()
            .as_deref(),
        Some("file-unreadable")
    );
    assert!(desktop.recent_files().is_empty());
    assert!(desktop.open_path(&copy).is_ok());
    let id = desktop.recent_files()[0].id.clone();

    desktop.core.close();
    let again = desktop.open_recent(&id).ok().flatten();
    assert!(
        matches!(
            again,
            Some(Opened {
                result: OpenResult::Opened { nodes: 8, .. },
                ..
            })
        ),
        "{again:?}"
    );
    // An id that is not on the list opens nothing, whatever file it names.
    assert_eq!(desktop.open_recent(&sample.display().to_string()), Ok(None));

    assert!(std::fs::remove_file(&copy).is_ok());
    assert_eq!(desktop.open_recent(&id), Ok(None));
    assert!(desktop.recent_files().is_empty());
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_library_file_opens_only_from_a_folder_kept() {
    let (directory, _) = scratch("library");
    let folder = directory.join("patterns");
    assert!(std::fs::create_dir_all(&folder).is_ok());
    let pattern = folder.join("pattern-use.sacm");
    assert!(std::fs::copy(testdata("sacm/pattern-use.sacm.xmi"), &pattern).is_ok());
    let id = pattern.display().to_string();

    let (mut desktop, _) = Desktop::start(&Args::default());
    // No folder kept: nothing opens, whatever file the page names.
    assert_eq!(
        desktop.open_library_file_watched(&id, &mut Unwatched),
        Ok(None)
    );
    assert!(desktop.save_path().is_none());
    desktop.pattern_folders().add(&folder);
    let opened = desktop
        .open_library_file_watched(&id, &mut Unwatched)
        .ok()
        .flatten();
    assert!(
        matches!(
            opened,
            Some(Opened {
                result: OpenResult::Opened {
                    pattern: Some(_),
                    ..
                },
                ..
            })
        ),
        "{opened:?}"
    );
    // It opened as a file chosen in the open dialog does: Save writes it.
    assert_eq!(
        desktop.save_path().map(|path| path.file_name()),
        Some(pattern.file_name())
    );
    // A file beside the folder, or gone, opens nothing.
    let case = directory.join("case.sacm.xmi").display().to_string();
    assert_eq!(
        desktop.open_library_file_watched(&case, &mut Unwatched),
        Ok(None)
    );
    assert!(std::fs::remove_file(&pattern).is_ok());
    assert_eq!(
        desktop.open_library_file_watched(&id, &mut Unwatched),
        Ok(None)
    );
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_recent_file_that_is_there_but_cannot_be_read_stays_on_the_list() {
    // A directory is there, and reading it as a file fails, as a locked
    // file or one on a drive that is not connected does.
    let directory =
        std::env::temp_dir().join(format!("af-desktop-unreadable-{}", std::process::id()));
    assert!(std::fs::create_dir_all(&directory).is_ok());
    let (mut desktop, _) = Desktop::start(&Args::default());
    let opened = OpenResult::Opened {
        revision: 1,
        nodes: 1,
        edges: 0,
        view_codes: 0,
        pattern: None,
        read_only: None,
    };
    desktop.recent.record(&directory, &opened, 1);
    let id = desktop.recent_files()[0].id.clone();

    assert_eq!(desktop.open_recent(&id), Err("file-unreadable".to_owned()));
    assert_eq!(desktop.recent_files().len(), 1);
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_refused_or_missing_file_is_logged_with_its_code() {
    let refused = OpenResult::Refused(af_api::contract::Refusal {
        code: "SACM-XMI-001".to_owned(),
        template: String::new(),
        arguments: Vec::new(),
        line: Some(3),
        column: None,
    });
    assert_eq!(
        log_line(Path::new("x.xmi"), &refused, DiagnosticCounts::default()),
        "af-desktop refused file=x.xmi code=SACM-XMI-001 line=3 column=-"
    );
    let (desktop, line) = Desktop::start(&Args {
        file: Some(testdata("sacm/no-such-file.xmi")),
        smoke: true,
    });
    assert!(!desktop.initial_opened());
    assert!(
        line.unwrap_or_default()
            .starts_with("af-desktop unreadable file=")
    );
}

#[test]
fn a_dropped_file_has_no_path_to_save_to_and_close_forgets_the_path() {
    let (directory, copy) = scratch("unplaced");
    let (mut desktop, _) = Desktop::start(&Args::default());
    let bytes = std::fs::read(&copy).unwrap_or_default();
    assert!(matches!(
        desktop.open_unplaced(&bytes),
        OpenResult::Opened { .. }
    ));
    assert_eq!(desktop.save_path(), None, "Save is Save As…");
    assert!(desktop.open_path(&copy).is_ok());
    assert_eq!(desktop.save_path(), Some(copy.as_path()));
    desktop.close();
    assert_eq!(desktop.save_path(), None);
    assert_eq!(
        save(&mut desktop, &copy),
        SaveResult::Refused {
            code: "AF-SAVE-001".to_owned(),
            document: None
        }
    );
    assert_eq!(std::fs::read(&copy).unwrap_or_default(), bytes);
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn the_fonts_arrive_as_one_body_with_their_lengths() {
    let read = |name: &str| std::fs::read(testdata(&format!("fonts/{name}"))).unwrap_or_default();
    let faces = [
        read("IBMPlexSans-Regular.ttf"),
        read("IBMPlexSans-SemiBold.ttf"),
        read("AFTestSansJP-Regular.ttf"),
        read("AFTestSansJP-SemiBold.ttf"),
        read("IBMPlexMono-Regular.ttf"),
    ];
    let body = faces.concat();
    let lengths: Vec<String> = faces.iter().map(|face| face.len().to_string()).collect();
    assert!(unpack_fonts(&body, &lengths.join(",")).is_ok());
    assert_eq!(
        unpack_fonts(&body, "1,2,3").err().as_deref(),
        Some("font-lengths")
    );
    // The Mono face replaced by bytes that are not a font: named.
    let mut broken = faces[..4].concat();
    broken.extend_from_slice(b"not a font");
    let mut lengths = lengths[..4].to_vec();
    lengths.push("10".to_owned());
    assert_eq!(
        unpack_fonts(&broken, &lengths.join(",")).err().as_deref(),
        Some("font-unreadable:MonoRegular")
    );
}
