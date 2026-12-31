//! What an agent saves or files, an import, and saving when a proposal is
//! accepted.

use crate::tests::copies::crash_after_a_change;
use crate::tests::{change, opened, scratch, testdata};
use crate::{Args, Desktop};
use af_api::Unwatched;
use af_api::contract::{EditResult, ImportOpened, ImportResult, OpenResult, SaveResult};
use af_files::write_whole;
use std::path::Path;

/// #1027 (4): Save As… on a GSN Metamodel file, open read-only, is
/// refused before its dialog opens, whatever the page has read of the
/// history; a file that can be edited asks where.
#[test]
fn a_read_only_file_is_refused_before_the_save_dialog() {
    let read_only = opened(&testdata("sacm/gsn-metamodel.xmi"));
    assert_eq!(
        read_only.refused_before_asking(),
        Some(SaveResult::Refused {
            code: "AF-SAVE-013".to_owned(),
            document: None,
        })
    );
    let editable = opened(&testdata("sacm/sacm_example_core_argument.sacm.xmi"));
    assert_eq!(editable.refused_before_asking(), None);
}

/// A finding on `node` under the claim review's first guideline: a
/// change to the review.
fn finding_on(desktop: &mut Desktop, node: &str) {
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
            .file_finding(node, &[guideline], "Vague.", None, None, 1.0),
        af_api::contract::ReviewResult::Done { .. }
    ));
}

pub(crate) fn refusal(written: &af_api::agents::SaveWritten) -> Option<&str> {
    written
        .refused
        .as_ref()
        .map(|refused| refused.code.as_str())
}

/// An agent's save (SG6) writes the case only where File ▸ Save does: a
/// recovery copy restored over a file another program changed is saved
/// with Save As… alone (R6), so it is refused, and the file is kept.
#[test]
fn an_agents_save_never_writes_a_restored_copy_over_a_newer_file() {
    let (directory, file) = scratch("agent-save-restored");
    crash_after_a_change(&file);
    let theirs = std::fs::read(testdata("sacm/sample.sacm.xmi")).unwrap_or_default();
    assert!(write_whole(&file, &theirs).is_ok());
    let mut desktop = opened(&file);
    assert!(matches!(
        desktop.restore_recovery(),
        EditResult::Applied { .. }
    ));
    assert_eq!(desktop.save_path(), None);
    let written = desktop.agent_save(false);
    assert_eq!(refusal(&written), Some("AF-MCP-033"), "{written:?}");
    assert_eq!(written.case, None);
    assert_eq!(std::fs::read(&file).ok(), Some(theirs));
    let _ = std::fs::remove_dir_all(&directory);
}

/// A GSN Metamodel file open read-only is never saved over, but its
/// review is, as File ▸ Save Review writes it.
#[test]
fn an_agent_saves_the_review_of_a_read_only_file() {
    let (directory, _) = scratch("agent-save-read-only");
    let file = directory.join("gsn-metamodel.xmi");
    assert!(std::fs::copy(testdata("sacm/gsn-metamodel.xmi"), &file).is_ok());
    let original = std::fs::read(&file).unwrap_or_default();
    let mut desktop = opened(&file);
    finding_on(&mut desktop, "G1");
    let written = desktop.agent_save(false);
    assert_eq!(refusal(&written), None, "{written:?}");
    assert_eq!(written.case, None);
    assert!(written.review.is_some(), "{written:?}");
    assert!(directory.join("gsn-metamodel.review.json").is_file());
    assert_eq!(std::fs::read(&file).ok(), Some(original));
    let _ = std::fs::remove_dir_all(&directory);
}

/// What the import of the GSN Metamodel file open read-only makes, as
/// XMI (GF-2).
pub(crate) fn made(desktop: &Desktop) -> String {
    match desktop.core.import_gsn_metamodel() {
        ImportResult::Written { xmi } => xmi,
        ImportResult::Refused { refusals } => panic!("{refusals:?}"),
    }
}

fn import_refusal(opened: &Result<ImportOpened, String>) -> Option<&str> {
    match opened {
        Ok(ImportOpened::Refused { refusals }) => Some(refusals[0].code.as_str()),
        _ => None,
    }
}

/// GF-2: the save dialog of an import starts beside the file imported,
/// with its name as `.sacm`, or `-imported.sacm` when that is its own.
#[test]
fn an_import_is_offered_beside_the_file_with_another_name() {
    let (directory, _) = scratch("import-name");
    let file = directory.join("argument.xmi");
    assert!(std::fs::copy(testdata("sacm/gsn-metamodel-import.xmi"), &file).is_ok());
    assert_eq!(
        opened(&file).import_start(),
        Some(directory.join("argument.sacm"))
    );
    let own = directory.join("argument.sacm");
    assert!(std::fs::copy(testdata("sacm/gsn-metamodel-import.xmi"), &own).is_ok());
    assert_eq!(
        opened(&own).import_start(),
        Some(directory.join("argument-imported.sacm"))
    );
    let _ = std::fs::remove_dir_all(&directory);
}

/// GF-2: the case imported is written to the file chosen and opened in
/// place of the file read-only, which is left as it was; Save writes
/// the new file from then on.
#[test]
fn an_import_writes_a_new_file_and_opens_it() {
    let (directory, _) = scratch("import-writes");
    let file = directory.join("argument.xmi");
    assert!(std::fs::copy(testdata("sacm/gsn-metamodel-import.xmi"), &file).is_ok());
    let original = std::fs::read(&file).unwrap_or_default();
    let mut desktop = opened(&file);
    let made = made(&desktop);
    let path = directory.join("argument.sacm");
    let imported = desktop.import_to(&path, &made, &mut Unwatched);
    let Ok(ImportOpened::Imported { file: opened }) = imported else {
        panic!("{imported:?}");
    };
    assert_eq!(opened.name, "argument.sacm");
    assert!(matches!(opened.result, OpenResult::Opened { .. }));
    assert_eq!(desktop.core.history().read_only, None);
    assert_eq!(desktop.save_path(), Some(path.as_path()));
    assert_eq!(std::fs::read_to_string(&path).ok(), Some(made));
    assert_eq!(std::fs::read(&file).ok(), Some(original));
    let _ = std::fs::remove_dir_all(&directory);
}

/// #1904: a file another program makes at the free name chosen, before the
/// import is written there, is kept, and the file imported stays open.
#[test]
fn an_import_never_replaces_a_file_made_since_the_name_was_chosen() {
    let (directory, _) = scratch("import-made-since");
    let file = directory.join("argument.xmi");
    assert!(std::fs::copy(testdata("sacm/gsn-metamodel-import.xmi"), &file).is_ok());
    let mut desktop = opened(&file);
    let made = made(&desktop);
    let path = directory.join("argument.sacm");
    crate::saving::between::between_tries(|at| assert!(std::fs::write(at, b"theirs").is_ok()));
    let refused = desktop.import_to(&path, &made, &mut Unwatched);
    assert_eq!(import_refusal(&refused), Some("AF-SAVE-018"), "{refused:?}");
    assert_eq!(std::fs::read(&path).ok(), Some(b"theirs".to_vec()));
    assert!(desktop.core.history().read_only.is_some());
    crate::saving::between::between_tries(|_| ());
    // Chosen again, the file there is one the save dialog asks about.
    let imported = desktop.import_to(&path, &made, &mut Unwatched);
    assert!(
        matches!(imported, Ok(ImportOpened::Imported { .. })),
        "{imported:?}"
    );
    assert_eq!(std::fs::read_to_string(&path).ok(), Some(made));
    let _ = std::fs::remove_dir_all(&directory);
}

/// #1904: the same of an export.
#[test]
fn an_export_never_replaces_a_file_made_since_the_name_was_chosen() {
    let (directory, copy) = scratch("export-made-since");
    let desktop = opened(&copy);
    let revision = desktop.core.revision();
    let path = directory.join("review.md");
    crate::saving::between::between_tries(|at| assert!(std::fs::write(at, b"theirs").is_ok()));
    let refused = desktop.export_to(&path, revision, b"ours");
    assert!(
        matches!(&refused, SaveResult::Refused { code, .. } if code == "AF-SAVE-018"),
        "{refused:?}"
    );
    assert_eq!(std::fs::read(&path).ok(), Some(b"theirs".to_vec()));
    crate::saving::between::between_tries(|_| ());
    // Chosen again, the file there is one the save dialog asks about.
    let saved = desktop.export_to(&path, revision, b"ours");
    assert!(matches!(saved, SaveResult::Saved { .. }), "{saved:?}");
    assert_eq!(std::fs::read(&path).ok(), Some(b"ours".to_vec()));
    let _ = std::fs::remove_dir_all(&directory);
}

/// #1904: where the system did not say whether the name chosen was free, the
/// file found there when it is written is not replaced.
#[test]
fn a_place_that_could_not_be_looked_at_is_not_written() {
    let (directory, _) = scratch("place-not-told");
    let path = directory.join("review.md");
    assert!(std::fs::write(&path, b"theirs").is_ok());
    let not_told = Err(std::io::ErrorKind::TimedOut.into());
    assert_eq!(
        crate::saving::write_chosen(&path, b"ours", &not_told),
        Err("AF-SAVE-005")
    );
    assert_eq!(std::fs::read(&path).ok(), Some(b"theirs".to_vec()));
    let _ = std::fs::remove_dir_all(&directory);
}

/// GF-2, GM5: the import never writes over the file it is read from,
/// and writes nothing when the file open no longer makes what was
/// asked to be written.
#[test]
fn an_import_over_its_own_file_or_of_another_is_refused() {
    let (directory, _) = scratch("import-refused");
    let file = directory.join("argument.xmi");
    assert!(std::fs::copy(testdata("sacm/gsn-metamodel-import.xmi"), &file).is_ok());
    let original = std::fs::read(&file).unwrap_or_default();
    let mut desktop = opened(&file);
    let made = made(&desktop);
    let over = desktop.import_to(&file, &made, &mut Unwatched);
    assert_eq!(import_refusal(&over), Some("AF-IMPORT-009"), "{over:?}");
    assert_eq!(std::fs::read(&file).ok(), Some(original));
    let path = directory.join("argument.sacm");
    let other = desktop.import_to(&path, "<other/>", &mut Unwatched);
    assert_eq!(import_refusal(&other), Some("AF-SAVE-006"), "{other:?}");
    assert!(!path.exists());
    assert!(desktop.core.history().read_only.is_some());
    let _ = std::fs::remove_dir_all(&directory);
}

/// SF8, #1823: a reference that is neither absolute nor read as a path names
/// another file from another folder too: the import is written beside it only.
#[test]
fn an_import_with_a_reference_not_read_as_a_path_stays_in_its_folder() {
    let (directory, _) = scratch("import-colon");
    let file = directory.join("argument.xmi");
    let text = std::fs::read_to_string(testdata("sacm/gsn-metamodel-import.xmi"))
        .unwrap_or_default()
        .replace(
            r#"source="G1" target="A1">"#,
            r#"source="G1"><target href="a%3Ab.xmi#G9"/>"#,
        );
    assert!(std::fs::write(&file, text).is_ok());
    let mut desktop = opened(&file);
    let made = made(&desktop);
    assert!(made.contains("a%3Ab.xmi#G9"), "setup");
    let elsewhere = directory.join("dst");
    assert!(std::fs::create_dir_all(&elsewhere).is_ok());
    let path = elsewhere.join("argument.sacm");
    let refused = desktop.import_to(&path, &made, &mut Unwatched);
    assert_eq!(
        import_refusal(&refused),
        Some("AF-IMPORT-010"),
        "{refused:?}"
    );
    assert!(!path.exists());
    let _ = std::fs::remove_dir_all(&directory);

    // Nor is a file the import cites by a `file:` URL written over (SF5),
    // though such a reference names the same from any folder.
    let (directory, _) = scratch("import-over-cited");
    let cited = directory.join("theirs.sacm");
    assert!(std::fs::write(&cited, "theirs").is_ok());
    let url = cited.display().to_string().replace('\\', "/");
    let url = format!("file:///{}", url.trim_start_matches('/'));
    let text = std::fs::read_to_string(testdata("sacm/gsn-metamodel-import.xmi"))
        .unwrap_or_default()
        .replace(
            r#"source="G1" target="A1">"#,
            &format!(r#"source="G1"><target href="{url}#G9"/>"#),
        );
    assert!(std::fs::write(directory.join("argument.xmi"), text).is_ok());
    let mut desktop = opened(&directory.join("argument.xmi"));
    let made = self::made(&desktop);
    let refused = desktop.import_to(&cited, &made, &mut Unwatched);
    assert_eq!(import_refusal(&refused), Some("AF-SAVE-010"), "{refused:?}");
    assert_eq!(std::fs::read(&cited).ok(), Some(b"theirs".to_vec()));
    let _ = std::fs::remove_dir_all(&directory);
}

/// #1823: where the system resolves neither of two paths, they are held
/// against each other as given.
#[test]
fn two_paths_the_system_does_not_resolve_are_told_apart_as_given() {
    use crate::named::Place;
    use crate::saving::resolved;
    let gone = std::env::temp_dir().join("af-not-there");
    let file = gone.join("x.sacm");
    assert_eq!(resolved(&file), None, "setup");
    let same = |other: &Path| Place::of(other).is(&Place::of(&file));
    assert!(same(&gone.join("a").join("..").join("x.sacm")));
    assert!(!same(&gone.join("y.sacm")));
    #[cfg(windows)]
    assert!(same(&gone.join("X.SACM")));
}

/// #1823: a reference to another computer is compared by its words and never
/// looked up, however it is written. The disk here is a stand-in that notes
/// what it is asked: nothing is asked of any computer.
#[test]
fn a_reference_to_another_computer_is_never_looked_up() {
    use crate::named::Place;
    use af_files::paths::Disk;
    use std::cell::RefCell;
    use std::path::PathBuf;

    #[derive(Default)]
    struct Noted(RefCell<Vec<PathBuf>>);
    impl Disk for Noted {
        fn is_link(&self, path: &Path) -> std::io::Result<bool> {
            self.0.borrow_mut().push(path.to_owned());
            Ok(false)
        }
        fn read_link(&self, path: &Path) -> std::io::Result<PathBuf> {
            self.0.borrow_mut().push(path.to_owned());
            Err(std::io::ErrorKind::NotFound.into())
        }
        fn canonicalize(&self, path: &Path) -> std::io::Result<PathBuf> {
            self.0.borrow_mut().push(path.to_owned());
            Ok(path.to_owned())
        }
    }
    // What was asked of the file named: of one not looked up, nothing but where
    // the case's own folder is.
    let asked = |folder: &str, document: &str| {
        let plain = |path: &Path| {
            let text = path.to_string_lossy().into_owned();
            match text.strip_prefix(r"\\?\UNC\") {
                Some(share) => format!(r"\\{share}"),
                None => text.strip_prefix(r"\\?\").unwrap_or(&text).to_owned(),
            }
        };
        let disk = Noted::default();
        let place = Place::named(Path::new(folder), document, &disk);
        let own = plain(Path::new(folder));
        let mut asked = disk.0.take();
        asked.retain(|path| plain(path) != own);
        (place, asked)
    };
    let named = |folder: &str, document: &str| {
        let (place, asked) = asked(folder, document);
        (place, !asked.is_empty())
    };
    // Where `\` is a letter of a name as any other, what is written with it
    // names a file of this computer: this one, from the case's folder.
    let here = |document: &str| {
        let path = match document {
            _ if cfg!(windows) => return None,
            r"\\host\share\x.sacm"
            | r"\/host\share/x.sacm"
            | r"\\.\UNC\host\share\x.sacm"
            | r"\\.\pipe\x"
            | r"\\?\UNC\host\share\x.sacm"
            | r"\\?\GLOBALROOT\Device\Mup\host\share\x.sacm" => document,
            "%5C%5Chost%5Cshare%5Cx.sacm" | r"file:\\host\share\x.sacm" => r"\\host\share\x.sacm",
            "file:%5C%5Chost/share/x.sacm" => r"\\host/share/x.sacm",
            "%5C/host/share/x.sacm" => r"\/host/share/x.sacm",
            r"/\host/share/x.sacm" | "/%5Chost/share/x.sacm" | "file:///%5Chost/share/x.sacm" => {
                r"/\host/share/x.sacm"
            }
            r"file:///\host\share\x.sacm" => r"/\host\share\x.sacm",
            _ => return None,
        };
        Some(path.to_owned())
    };
    let folders: &[&str] = if cfg!(windows) {
        &[r"C:\cases", r"\\?\C:\cases", r"\\nas\safety\cases", ""]
    } else {
        &["/cases", ""]
    };
    for folder in folders {
        for document in [
            "file://host/share/x.sacm",
            "file://host/share/x.sacm?v=1",
            "FILE://host/share/x.sacm",
            "file://ho%73t/share/x.sacm",
            "file://host",
            "//host/share/x.sacm",
            r"\\host\share\x.sacm",
            r"/\host/share/x.sacm",
            r"\/host\share/x.sacm",
            "%2F%2Fhost/share/x.sacm",
            "%5C%5Chost%5Cshare%5Cx.sacm",
            "/%5Chost/share/x.sacm",
            "%5C/host/share/x.sacm",
            r"\\?\UNC\host\share\x.sacm",
            "//?/UNC/host/share/x.sacm",
            "//%3F/UNC/host/share/x.sacm",
            r"\\.\UNC\host\share\x.sacm",
            r"\\.\pipe\x",
            r"\\?\GLOBALROOT\Device\Mup\host\share\x.sacm",
            "//?/GLOBALROOT/Device/Mup/host/share/x.sacm",
            "file:////host/share/x.sacm",
            "file://///host/share/x.sacm",
            r"file:///\host\share\x.sacm",
            r"file:\\host\share\x.sacm",
            "file:%5C%5Chost/share/x.sacm",
            "file:///%5Chost/share/x.sacm",
            "file://localhost//host/share/x.sacm",
            "file://localhost/%2Fhost/share/x.sacm",
            "file://host/C:/x.sacm",
            "file://nas@SSL/safety/x.sacm",
            "//nas/other/x.sacm",
        ] {
            let (_, asked) = asked(folder, document);
            let Some(file) = here(document) else {
                assert!(asked.is_empty(), "{folder} {document}: {asked:?}");
                continue;
            };
            let from = std::env::current_dir().unwrap_or_default().join(folder);
            let file = from.join(file);
            assert!(asked.contains(&file), "{folder} {document}: {asked:?}");
            // And no other but what is on the way to it.
            assert!(
                asked.iter().all(|path| file.starts_with(path)),
                "{folder} {document}: {asked:?}"
            );
        }
    }

    // What names this computer, or the share the case is on, is looked up.
    for document in ["x.sacm", "../y/x%2Fy.sacm", "/x.sacm", "file:///x.sacm"] {
        for folder in folders.iter().filter(|folder| !folder.is_empty()) {
            assert!(named(folder, document).1, "{folder} {document}");
        }
    }
    #[cfg(windows)]
    {
        for folder in folders {
            for document in ["Z:/x.sacm", "file:///C:/x.sacm", r"c:\x.sacm"] {
                assert!(named(folder, document).1, "{folder} {document}");
            }
        }
        assert!(named(r"\\nas\safety\cases", "//NAS/Safety/x.sacm").1);
        // By its words: the same file as the user chose, or another.
        let host = named(r"C:\cases", r"\\host\share\x.sacm").0;
        let host = host.expect("a file");
        for (document, same) in [
            ("file://HOST/share/a/../X.sacm", true),
            ("//?/UNC/host/share/x.sacm?v=1", true),
            ("//%3F/UNC/host/share/x.sacm", true),
            ("/%5Chost/share/x.sacm", true),
            ("file:////host/share/x.sacm", true),
            ("file://localhost//host/share/x.sacm", true),
            ("//host/share/y.sacm", false),
            ("//other/share/x.sacm", false),
        ] {
            let other = named(r"C:\cases", document).0.expect("a file");
            assert_eq!(other.is(&host), same, "{document}");
        }
    }
}

/// #1795: a file that cites others is not imported through a link to a file
/// in another folder either, where they would be other files.
#[test]
fn issue_1795_an_import_with_references_is_not_written_through_a_link_to_another_folder() {
    let (directory, _) = scratch("import-link");
    let sample = std::fs::read_to_string(testdata("sacm/gsn-metamodel-import.xmi"));
    let sample = sample.unwrap_or_default();
    let cited = sample.replacen(
        "  </argumentPackage>\n  <argumentPackage",
        "    <argumentElement xsi:type=\"sacm:Claim\" href=\"other.xmi#G9\"/>\n  </argumentPackage>\n  <argumentPackage",
        1,
    );
    assert_ne!(cited, sample, "setup");
    let file = directory.join("argument.xmi");
    assert!(std::fs::write(&file, cited).is_ok());
    let real = directory.join("real");
    assert!(std::fs::create_dir_all(&real).is_ok());
    let target = real.join("target.sacm");
    assert!(std::fs::write(&target, b"another case").is_ok());
    let link = directory.join("link.sacm");
    if crate::tests::saving::link_file(&target, &link) {
        let mut desktop = opened(&file);
        let made = made(&desktop);
        let through = desktop.import_to(&link, &made, &mut Unwatched);
        assert_eq!(
            import_refusal(&through),
            Some("AF-IMPORT-010"),
            "{through:?}"
        );
        assert_eq!(std::fs::read(&target).ok(), Some(b"another case".to_vec()));
    }
    let _ = std::fs::remove_dir_all(&directory);
}

/// A case with no file whose review was saved to a report: the review
/// is saved there, and the case refused in the same answer.
#[test]
fn an_agent_saves_the_review_of_a_case_with_no_file_to_its_report() {
    let (directory, _) = scratch("agent-save-no-file");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(matches!(
        desktop.new_case("New case.sacm".to_owned(), "Case", "Package"),
        OpenResult::Opened { .. }
    ));
    let revision = desktop.core.revision();
    let goal = match desktop
        .core
        .add(None, af_api::contract::ElementKind::Goal, revision)
    {
        af_api::contract::EditResult::Applied {
            element: Some(goal),
            ..
        } => goal,
        other => panic!("setup: {other:?}"),
    };
    finding_on(&mut desktop, &goal);
    let report = directory.join("chosen.review.json");
    let review_revision = desktop.core.review_revision().unwrap_or_default();
    assert!(matches!(
        desktop.save_review_to(
            &report,
            desktop.core.revision(),
            review_revision,
            1.0,
            false
        ),
        SaveResult::Saved { .. }
    ));
    let before = std::fs::read(&report).unwrap_or_default();
    finding_on(&mut desktop, &goal);
    let written = desktop.agent_save(false);
    assert_eq!(refusal(&written), Some("AF-MCP-033"), "{written:?}");
    assert_eq!(written.case, None);
    assert_eq!(written.review.as_deref(), Some("chosen.review.json"));
    assert_ne!(std::fs::read(&report).unwrap_or_default(), before);
    assert!(!desktop.is_review_modified());
    let _ = std::fs::remove_dir_all(&directory);
}

/// P1, proposed and closed: a top-level Goal added, for the user to accept.
pub(crate) fn proposed(desktop: &mut Desktop) {
    assert!(matches!(
        desktop.core.start_proposal(None, Some("Claude"), 1.0),
        EditResult::Shown { .. }
    ));
    change(desktop);
    assert!(matches!(
        desktop.core.close_proposal(2.0),
        EditResult::Shown { .. }
    ));
}

/// Save on accept (SG9): accepts P1, then saves as the page's setting asks.
pub(crate) fn accept_saving(desktop: &mut Desktop) -> (EditResult, Option<SaveResult>) {
    let edit = desktop.core.accept_proposal("P1", None, Some("Ana"), 3.0);
    let save = desktop.save_after_accept(&edit);
    (edit, save)
}

/// SG9: an accept with the setting on saves the case and its review,
/// as File ▸ Save does after SG5, with no dialog: both files hold what
/// was accepted, and nothing is left unsaved.
#[test]
fn saving_on_accept_writes_the_case_and_its_review() {
    let (directory, file) = scratch("accept-saving");
    let before = std::fs::read(&file).unwrap_or_default();
    let mut desktop = opened(&file);
    proposed(&mut desktop);
    let (edit, save) = accept_saving(&mut desktop);
    assert!(matches!(edit, EditResult::Applied { .. }), "{edit:?}");
    match save {
        Some(SaveResult::Saved {
            ref name,
            review: Some(ref review),
            ..
        }) => {
            assert_eq!(name, "case.sacm.xmi");
            assert!(
                matches!(review.as_ref(), SaveResult::Saved { name, .. } if name == "case.review.json"),
                "{review:?}"
            );
        }
        other => panic!("not saved with its review: {other:?}"),
    }
    assert_ne!(std::fs::read(&file).unwrap_or_default(), before);
    let report = std::fs::read_to_string(directory.join("case.review.json")).unwrap_or_default();
    assert!(report.contains("\"accepted\""), "{report}");
    assert!(!desktop.is_modified());
    assert!(!desktop.is_review_modified());
    let _ = std::fs::remove_dir_all(&directory);
}

/// SG9: an accept the core refuses saves nothing.
#[test]
fn an_accept_refused_saves_nothing() {
    let (directory, file) = scratch("accept-refused");
    let before = std::fs::read(&file).unwrap_or_default();
    let mut desktop = opened(&file);
    let edit = desktop.core.accept_proposal("P9", None, None, 3.0);
    assert!(matches!(edit, EditResult::Refused { .. }), "{edit:?}");
    assert_eq!(desktop.save_after_accept(&edit), None);
    assert_eq!(std::fs::read(&file).unwrap_or_default(), before);
    assert!(!directory.join("case.review.json").exists());
    let _ = std::fs::remove_dir_all(&directory);
}

/// SG9: a case with no file is not saved, as Save would ask where; the
/// accept stays made, and the case and review stay unsaved.
#[test]
fn saving_on_accept_of_a_case_with_no_file_keeps_the_accept() {
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(matches!(
        desktop.new_case("New case.sacm".to_owned(), "Case", "Package"),
        OpenResult::Opened { .. }
    ));
    proposed(&mut desktop);
    let revision = desktop.core.revision();
    let (edit, save) = accept_saving(&mut desktop);
    assert!(
        matches!(edit, EditResult::Applied { revision: made, .. } if made > revision),
        "{edit:?}"
    );
    assert_eq!(
        save,
        Some(SaveResult::Refused {
            code: "AF-SAVE-014".to_owned(),
            document: None,
        })
    );
    assert!(desktop.is_modified());
    assert!(desktop.is_review_modified());
}

/// SG9: a recovery copy restored over a file another program changed
/// (R6) is saved only by Save As…: refused as a file changed on disk,
/// not as a case with no file, and the file is kept.
#[test]
fn saving_on_accept_of_a_copy_restored_over_a_newer_file_says_it_changed() {
    let (directory, file) = scratch("accept-restored");
    crash_after_a_change(&file);
    let theirs = std::fs::read(testdata("sacm/sample.sacm.xmi")).unwrap_or_default();
    assert!(write_whole(&file, &theirs).is_ok());
    let mut desktop = opened(&file);
    assert!(matches!(
        desktop.restore_recovery(),
        EditResult::Applied { .. }
    ));
    assert_eq!(desktop.save_path(), None);
    proposed(&mut desktop);
    let (edit, save) = accept_saving(&mut desktop);
    assert!(matches!(edit, EditResult::Applied { .. }), "{edit:?}");
    assert!(
        matches!(save, Some(SaveResult::Refused { ref code, .. }) if code == "AF-SAVE-004"),
        "{save:?}"
    );
    assert_eq!(std::fs::read(&file).ok(), Some(theirs));
    let _ = std::fs::remove_dir_all(&directory);
}

/// SG9: a file changed on disk is not written over, and the accept
/// stays made: the status says both.
#[test]
fn saving_on_accept_never_writes_over_a_file_changed_on_disk() {
    let (directory, file) = scratch("accept-changed");
    let mut desktop = opened(&file);
    proposed(&mut desktop);
    let theirs = std::fs::read(testdata("sacm/sample.sacm.xmi")).unwrap_or_default();
    assert!(write_whole(&file, &theirs).is_ok());
    let (edit, save) = accept_saving(&mut desktop);
    assert!(matches!(edit, EditResult::Applied { .. }), "{edit:?}");
    assert!(
        matches!(save, Some(SaveResult::Refused { ref code, .. }) if code == "AF-SAVE-004"),
        "{save:?}"
    );
    assert_eq!(std::fs::read(&file).ok(), Some(theirs));
    assert!(desktop.is_modified());
    assert!(!directory.join("case.review.json").exists());
    let _ = std::fs::remove_dir_all(&directory);
}

/// SG9: where Save would ask where the review goes (another file beside
/// the case), nothing is asked: the case is saved and the review not
/// (AF-REPORT-015), and the other file is left as it was.
#[test]
fn saving_on_accept_asks_nothing_where_the_report_goes() {
    let (directory, file) = scratch("accept-report-taken");
    let other = directory.join("case.review.json");
    assert!(std::fs::write(&other, b"not this review").is_ok());
    let mut desktop = opened(&file);
    proposed(&mut desktop);
    let (_, save) = accept_saving(&mut desktop);
    match save {
        Some(SaveResult::Saved {
            review: Some(ref review),
            ..
        }) => assert!(
            matches!(review.as_ref(), SaveResult::Refused { code, .. } if code == "AF-REPORT-015"),
            "{review:?}"
        ),
        other => panic!("the case not saved alone: {other:?}"),
    }
    assert!(!desktop.is_modified());
    assert!(desktop.is_review_modified());
    assert_eq!(
        std::fs::read(&other).ok(),
        Some(b"not this review".to_vec())
    );
    let _ = std::fs::remove_dir_all(&directory);
}

/// What af-mcp sends over the link for a client named `client`, or for
/// a call that names none.
fn link_call(tool: &str, arguments: serde_json::Value, client: Option<&str>) -> af_link::Call {
    af_link::Call {
        tool: tool.to_owned(),
        arguments: Some(arguments),
        client: client.map(str::to_owned),
        title: None,
        session: Some("s1".to_owned()),
        at: 1_764_000_000_000.0,
    }
}

/// `tool`'s answer over the link, once the user let the client do what
/// it asks.
fn link_answer(
    (desktop, instance): (&mut Desktop, &str),
    tool: &str,
    arguments: &serde_json::Value,
    client: Option<&str>,
) -> serde_json::Value {
    let mut asked = false;
    loop {
        match desktop.link_reply(instance, link_call(tool, arguments.clone(), client)) {
            af_link::Reply::Answer { answer } => return answer,
            af_link::Reply::Refused { code, arguments }
                if !asked && (code == "AF-MCP-004" || code == "AF-MCP-009") =>
            {
                asked = true;
                assert!(
                    desktop
                        .answer_ask(&arguments[0], af_agent::grants::Answer::Once, false)
                        .is_ok()
                );
            }
            refused => panic!("{tool}: {refused:?}"),
        }
    }
}

#[test]
fn over_the_link_a_client_with_no_name_files_as_an_agent() {
    // #965: a client with an empty name, and a call naming no client,
    // file a finding, a mark and a proposal as an agent's, and its why
    // stays its own.
    for client in [Some(""), None] {
        let mut desktop = opened(&testdata("sacm/prechecks.sacm.xmi"));
        // The test calls in the link's place.
        let dir = std::env::temp_dir().join(format!("af-desktop-no-name-{}", std::process::id()));
        let mut instance = String::new();
        desktop.set_agents(true, Vec::new(), || {
            let server = af_link::Server::start(
                &dir,
                "0.0.0-test",
                std::sync::Arc::new(|_: &str, _: af_link::Call| panic!("not called")),
            )?;
            instance.clone_from(&server.record().instance);
            Ok(server)
        });
        let packet = link_answer(
            (&mut desktop, &instance),
            "review_packet",
            &serde_json::json!({ "node": "G3" }),
            client,
        );
        let passes = packet["packet"]["passes"].clone();
        link_answer(
            (&mut desktop, &instance),
            "file_finding",
            &serde_json::json!({
                "packet": packet["packet_ref"],
                "pass": passes[0]["id"],
                "guideline": passes[0]["guideline_ids"][0],
                "problem": "Vague."
            }),
            client,
        );
        link_answer(
            (&mut desktop, &instance),
            "mark_nothing_found",
            &serde_json::json!({ "packet": packet["packet_ref"], "pass": passes[1]["id"] }),
            client,
        );
        let overview = link_answer(
            (&mut desktop, &instance),
            "case_overview",
            &serde_json::json!({}),
            client,
        );
        link_answer(
            (&mut desktop, &instance),
            "propose",
            &serde_json::json!({
                "commands": [{ "command": "setText", "element": "G3", "field": "Statement",
                               "text": "Changed.", "language": "en" }],
                "state": overview["of"]["state"],
                "why": "The agent's reason."
            }),
            client,
        );
        let review = desktop.core.review().unwrap_or_else(|| panic!("review"));
        let unnamed = Some(af_review::UNNAMED_CLIENT.to_owned());
        assert_eq!(review.findings[0].client, unnamed, "{client:?}");
        assert_eq!(review.marks[0].client, unnamed, "{client:?}");
        assert_eq!(review.proposals[0].client, unnamed, "{client:?}");
        let id = review.proposals[0].id.clone();
        assert!(matches!(
            desktop.core.set_proposal_why(&id, Some("Mine.")),
            af_api::contract::ReviewResult::Refused { ref code, .. } if code == "AF-REVIEW-043"
        ));
    }
}
