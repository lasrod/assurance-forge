//! The files a case names through a link on disk (#1823): each link is read
//! where it is, and one to another computer is not followed. The link made here
//! leads to a folder of the test's own; where a test needs one to another
//! computer, a stand-in says so of that link, and nothing is asked of any.

use crate::Desktop;
use crate::tests::tried::tried;
use crate::tests::{opened, testdata};
use af_api::contract::{ImportOpened, ImportResult, LinkResult, SaveResult};
use std::path::{Path, PathBuf};
#[cfg(windows)]
use {
    crate::Args,
    crate::named::Look,
    af_api::contract::{EditResult, ElementKind, LinkedState},
};

const CITED: &str = "modules/linked-steering.sacm.xmi";

/// The linked case in `src`, citing [`CITED`] and nothing else, where
/// `modules` is a link to `there`, a folder beside `src`; `None` where no link
/// can be made.
fn scratch(test: &str) -> Option<PathBuf> {
    let root = std::env::temp_dir().join(format!("af-named-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let (src, there) = (root.join("src"), root.join("there"));
    for folder in [&src, &there, &root.join("dst")] {
        assert!(std::fs::create_dir_all(folder).is_ok(), "setup");
    }
    let text = std::fs::read_to_string(testdata("sacm/linked-case.sacm.xmi")).unwrap_or_default();
    let text = text
        .replace("\"linked-steering", "\"modules/linked-steering")
        .replace(
            "linked-absent.sacm.xmi#AG1",
            "modules/linked-steering.sacm.xmi#SG1",
        );
    assert!(std::fs::write(src.join("case.sacm"), text).is_ok(), "setup");
    let steering = testdata("sacm/linked-steering.sacm.xmi");
    let copy = there.join("linked-steering.sacm.xmi");
    assert!(std::fs::copy(steering, copy).is_ok(), "setup");
    link_folder(&there, &src.join("modules")).then_some(root)
}

/// A link at `link` to the folder `target`: on Windows a junction, which
/// needs no right.
pub(crate) fn link_folder(target: &Path, link: &Path) -> bool {
    #[cfg(unix)]
    let linked = std::os::unix::fs::symlink(target, link).is_ok();
    #[cfg(windows)]
    let linked = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .output()
        .is_ok_and(|made| made.status.success());
    tried(linked, "a link")
}

fn case(root: &Path) -> PathBuf {
    root.join("src").join("case.sacm")
}

#[track_caller]
fn saved(result: &SaveResult) {
    assert!(matches!(result, SaveResult::Saved { .. }), "{result:?}");
}

/// Save As… to `path`.
fn save_as(desktop: &mut Desktop, path: &Path) -> SaveResult {
    let revision = desktop.core.revision();
    desktop.save_to(path, revision, true)
}

#[cfg(windows)]
#[track_caller]
fn edit(desktop: &mut Desktop, run: impl FnOnce(&mut af_api::Core, u32) -> EditResult) {
    let revision = desktop.core.revision();
    let made = run(&mut desktop.core, revision);
    assert!(matches!(made, EditResult::Applied { .. }), "{made:?}");
}

fn refused(code: &str, document: Option<&str>) -> SaveResult {
    SaveResult::Refused {
        code: code.to_owned(),
        document: document.map(str::to_owned),
    }
}

/// A link that stays on this computer is followed: the file is read, named
/// from another folder, and not written over by the path it leads to.
#[test]
fn a_file_through_a_link_on_this_computer_is_read_named_and_kept() {
    let Some(root) = scratch("here") else { return };
    let mut desktop = opened(&case(&root));
    let read = desktop.read_linked_file(CITED);
    assert!(matches!(read, LinkResult::Read { .. }), "{read:?}");
    let file = root.join("there").join("linked-steering.sacm.xmi");
    let revision = desktop.core.revision();
    let over = desktop.export_to(&file, revision, b"x");
    assert_eq!(over, refused("AF-REPORT-018", None));
    let over = save_as(&mut desktop, &file);
    assert_eq!(over, refused("AF-SAVE-010", Some(CITED)));
    let moved = root.join("dst").join("case.sacm");
    saved(&save_as(&mut desktop, &moved));
    let text = std::fs::read_to_string(&moved).unwrap_or_default();
    assert_eq!(
        af_api::href_documents(&text),
        ["../there/linked-steering.sacm.xmi"]
    );
    // A case opened through the link names what is beside it.
    let beside = root.join("there").join("case.sacm");
    let text = std::fs::read_to_string(case(&root)).unwrap_or_default();
    assert!(std::fs::write(&beside, text.replace("modules/", "")).is_ok());
    let mut desktop = opened(&root.join("src").join("modules").join("case.sacm"));
    let read = desktop.read_linked_file("linked-steering.sacm.xmi");
    assert!(matches!(read, LinkResult::Read { .. }), "{read:?}");
    saved(&save_as(&mut desktop, &moved));
    let _ = std::fs::remove_dir_all(&root);
}

/// A file cited with `\`, which is read from the folder its name says on every
/// system, is written over by no save, export, report or import.
#[test]
fn a_file_cited_with_a_backslash_is_not_written_over() {
    let root = std::env::temp_dir().join(format!("af-named-slash-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    assert!(std::fs::create_dir_all(root.join("sub")).is_ok(), "setup");
    let theirs = std::fs::read(testdata("sacm/linked-steering.sacm.xmi")).unwrap_or_default();
    let cited = root.join("sub").join("linked-steering.sacm.xmi");
    assert!(std::fs::write(&cited, &theirs).is_ok(), "setup");
    let document = r"sub\linked-steering.sacm.xmi";
    let text = std::fs::read_to_string(testdata("sacm/linked-case.sacm.xmi")).unwrap_or_default();
    let text = text
        .replace("\"linked-steering.sacm.xmi", &format!("\"{document}"))
        .replace("linked-absent.sacm.xmi#AG1", &format!("{document}#SG1"));
    let case = root.join("case.sacm");
    assert!(std::fs::write(&case, text).is_ok(), "setup");

    let mut desktop = opened(&case);
    let read = desktop.read_linked_file(document);
    assert!(matches!(read, LinkResult::Read { .. }), "{read:?}");
    let over = save_as(&mut desktop, &cited);
    let kept = || std::fs::read(&cited).unwrap_or_default() == theirs;
    assert!(kept(), "Save As…");
    assert_eq!(over, refused("AF-SAVE-010", Some(document)));
    let revision = desktop.core.revision();
    let over = desktop.export_to(&cited, revision, b"x");
    assert_eq!(over, refused("AF-REPORT-018", None));
    let shown = desktop.core.review_revision().unwrap_or_default();
    let over = desktop.save_review_to(&cited, revision, shown, 1.0, true);
    assert_eq!(over, refused("AF-REPORT-018", None));
    assert!(kept(), "an export or the report");

    // An import is written beside its own file alone, so what it cites is there.
    let cited = root.join("theirs.sacm");
    assert!(std::fs::write(&cited, &theirs).is_ok(), "setup");
    let document = r".\theirs.sacm";
    let text = std::fs::read_to_string(testdata("sacm/gsn-metamodel-import.xmi"))
        .unwrap_or_default()
        .replace(
            r#"source="G1" target="A1">"#,
            &format!(r#"source="G1"><target href="{document}#G9"/>"#),
        );
    let file = root.join("argument.xmi");
    assert!(std::fs::write(&file, text).is_ok(), "setup");
    let mut desktop = opened(&file);
    let ImportResult::Written { xmi } = desktop.core.import_gsn_metamodel() else {
        panic!("setup");
    };
    assert!(xmi.contains(document), "setup");
    let over = desktop.import_to(&cited, &xmi, &mut af_api::Unwatched);
    assert!(
        matches!(&over, Ok(ImportOpened::Refused { refusals }) if refusals[0].code == "AF-SAVE-010"),
        "{over:?}"
    );
    let kept = std::fs::read(&cited).unwrap_or_default() == theirs;
    assert!(kept, "an import");
    let _ = std::fs::remove_dir_all(&root);
}

/// The desktop with the stand-in of [`away`] and the case at `path` open.
#[cfg(windows)]
fn opened_away(path: &Path) -> Desktop {
    let mut desktop = opened(path);
    let look: Look = &away::StandIn;
    desktop.look = look;
    away::asked();
    desktop
}

/// A stand-in for the system by which the link `modules` leads to another
/// computer.
#[cfg(windows)]
mod away {
    use af_files::paths::{Disk, System};
    use std::cell::Cell;
    use std::path::{Path, PathBuf};

    thread_local! {
        static LINKS: Cell<usize> = const { Cell::new(0) };
        static BEYOND: Cell<usize> = const { Cell::new(0) };
    }

    pub struct StandIn;

    /// Whether `path` is at the link or past it; it is counted if so.
    fn beyond(path: &Path) -> std::io::Result<()> {
        let text = path.to_string_lossy().to_lowercase();
        if text.contains("host") || text.contains("there") || text.contains(r"modules\") {
            BEYOND.set(BEYOND.get() + 1);
            return Err(std::io::ErrorKind::PermissionDenied.into());
        }
        Ok(())
    }

    impl Disk for StandIn {
        fn is_link(&self, path: &Path) -> std::io::Result<bool> {
            beyond(path)?;
            System.is_link(path)
        }

        fn read_link(&self, path: &Path) -> std::io::Result<PathBuf> {
            beyond(path)?;
            if path.ends_with("modules") {
                LINKS.set(LINKS.get() + 1);
                return Ok(PathBuf::from(r"\\host\share"));
            }
            System.read_link(path)
        }

        fn canonicalize(&self, path: &Path) -> std::io::Result<PathBuf> {
            beyond(path)?;
            System.canonicalize(path)
        }
    }

    /// How often the link was read since this was last asked, and that
    /// nothing was asked past it.
    #[track_caller]
    pub fn asked() -> usize {
        assert_eq!(BEYOND.take(), 0, "asked past the link");
        LINKS.take()
    }
}

/// A link to another computer is not followed by any save: Save As… elsewhere
/// is refused and says so, and the rest goes on.
#[cfg(windows)]
#[test]
fn no_save_follows_a_link_to_another_computer() {
    let Some(root) = scratch("saves") else { return };
    let mut desktop = opened_away(&case(&root));
    let moved = root.join("dst").join("case.sacm");
    let elsewhere = save_as(&mut desktop, &moved);
    assert_eq!(elsewhere, refused("AF-SAVE-017", Some(CITED)));
    assert!(!moved.exists());
    assert!(away::asked() > 0, "Save As…");

    // The file itself, chosen by the path the case names it by.
    let named = root.join("src").join("modules");
    let named = named.join("linked-steering.sacm.xmi");
    let revision = desktop.core.revision();
    let over = desktop.export_to(&named, revision, b"x");
    assert_eq!(over, refused("AF-REPORT-018", None));
    let over = save_as(&mut desktop, &named);
    assert_eq!(over, refused("AF-SAVE-010", Some(CITED)));
    assert!(away::asked() > 0);

    let other = root.join("src").join("other");
    saved(&desktop.export_to(&other, revision, b"x"));
    assert!(away::asked() > 0, "an export");
    assert!(matches!(
        desktop.core.start_proposal(None, None, 1.0),
        EditResult::Shown { .. }
    ));
    edit(&mut desktop, |core, at| {
        core.add(Some("G1"), ElementKind::Goal, at)
    });
    let _ = desktop.core.close_proposal(2.0);
    let revision = desktop.core.revision();
    let shown = desktop.core.review_revision().unwrap_or_default();
    let report = root.join("src").join("report.json");
    saved(&desktop.save_review_to(&report, revision, shown, 1.0, true));
    assert!(away::asked() > 0, "Save Review As…");
    saved(&desktop.save_review_to(&report, revision, shown, 1.0, false));
    assert!(away::asked() > 0, "Save Review");
    saved(&save_as(&mut desktop, &case(&root)));
    saved(&save_as(&mut desktop, &other));
    assert!(away::asked() > 0, "Save As… in the same folder");
    let _ = std::fs::remove_dir_all(&root);
}

/// A link that leads round is not one to another computer: its file cannot be
/// read.
#[test]
fn a_link_that_leads_round_is_a_file_that_cannot_be_read() {
    let Some(root) = scratch("round") else { return };
    let modules = root.join("src").join("modules");
    let removed = std::fs::remove_dir(&modules).or_else(|_| std::fs::remove_file(&modules));
    assert!(removed.is_ok(), "setup");
    let other = root.join("src").join("other");
    assert!(std::fs::create_dir(&other).is_ok(), "setup");
    assert!(link_folder(&other, &modules), "setup");
    assert!(std::fs::remove_dir(&other).is_ok(), "setup");
    assert!(link_folder(&modules, &other), "setup");
    let mut desktop = opened(&case(&root));
    let elsewhere = save_as(&mut desktop, &root.join("dst").join("case.sacm"));
    assert_eq!(elsewhere, refused("AF-SAVE-008", Some(CITED)));
    let _ = std::fs::remove_dir_all(&root);
}

/// An agent's save does not follow it either, and saves.
#[cfg(windows)]
#[test]
fn an_agents_save_follows_no_link_to_another_computer() {
    let Some(root) = scratch("agent") else { return };
    let mut desktop = opened_away(&case(&root));
    assert!(matches!(
        desktop.core.start_proposal(None, None, 1.0),
        EditResult::Shown { .. }
    ));
    edit(&mut desktop, |core, at| {
        core.add(Some("G1"), ElementKind::Goal, at)
    });
    let _ = desktop.core.close_proposal(2.0);
    let written = desktop.agent_save(false);
    assert!(written.refused.is_none(), "{written:?}");
    assert!(written.review.is_some(), "{written:?}");
    assert!(away::asked() > 0);
    let _ = std::fs::remove_dir_all(&root);
}

/// What only a state of Undo names through it is forgotten by a save
/// elsewhere, as one that cannot be named from there is.
#[cfg(windows)]
#[test]
fn a_state_of_undo_that_names_a_link_to_another_computer_is_forgotten() {
    let Some(root) = scratch("undo") else { return };
    let mut desktop = opened_away(&case(&root));
    for id in [
        "away_SG1",
        "away_SG2",
        "away_SA1",
        "away_SSn1",
        "away_SC1",
        "cites_no_element",
        "cites_no_file",
    ] {
        edit(&mut desktop, |core, at| core.remove(id, at));
    }
    assert_eq!(desktop.core.cited_documents(), Vec::<String>::new());
    assert!(desktop.core.history().can_undo, "setup");
    saved(&save_as(&mut desktop, &root.join("dst").join("case.sacm")));
    assert!(away::asked() > 0);
    assert!(!desktop.core.history().can_undo);
    let _ = std::fs::remove_dir_all(&root);
}

/// Reading the linked file is refused as for one that cannot be read.
#[cfg(windows)]
#[test]
fn a_linked_file_through_a_link_to_another_computer_is_not_read() {
    let Some(root) = scratch("read") else { return };
    let mut desktop = opened_away(&case(&root));
    assert_eq!(
        desktop.read_linked_file(CITED),
        LinkResult::Refused {
            code: "AF-LINKED-003".to_owned(),
            cause: None,
        }
    );
    assert!(away::asked() > 0);
    let listed = desktop.linked_files();
    assert_eq!(listed[0].state, LinkedState::Failed);
    let _ = std::fs::remove_dir_all(&root);
}

/// An import beside its file goes ahead with the reference as it is.
#[cfg(windows)]
#[test]
fn an_import_follows_no_link_to_another_computer() {
    let Some(root) = scratch("import") else {
        return;
    };
    let text = std::fs::read_to_string(testdata("sacm/gsn-metamodel-import.xmi"))
        .unwrap_or_default()
        .replace(
            r#"source="G1" target="A1">"#,
            r#"source="G1"><target href="modules/x.xmi#G9"/>"#,
        );
    let file = root.join("src").join("argument.xmi");
    assert!(std::fs::write(&file, text).is_ok(), "setup");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&file).is_ok(), "setup");
    desktop.look = &away::StandIn;
    let ImportResult::Written { xmi } = desktop.core.import_gsn_metamodel() else {
        panic!("setup");
    };
    assert!(xmi.contains("modules/x.xmi#G9"), "setup");
    let path = root.join("src").join("argument.sacm");
    let imported = desktop.import_to(&path, &xmi, &mut af_api::Unwatched);
    assert!(
        matches!(imported, Ok(ImportOpened::Imported { .. })),
        "{imported:?}"
    );
    assert!(away::asked() > 0);
    assert!(
        std::fs::read_to_string(&path)
            .unwrap_or_default()
            .contains("modules/x.xmi#G9")
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// Where a link leads is known without going there: the file chosen by that
/// path is the one the case names.
#[cfg(windows)]
#[test]
fn a_file_is_known_by_the_path_a_link_to_it_leads_to() {
    use crate::named::Place;
    let Some(root) = scratch("words") else { return };
    let src = root.join("src");
    let named = |document: &str| Place::named(&src, document, &away::StandIn).expect("a file");
    let through = named(CITED);
    assert!(through.is(&named("//HOST/share/linked-steering.sacm.xmi")));
    assert!(!through.is(&named("//host/share/other.sacm.xmi")));
    assert!(away::asked() > 0);
    let _ = std::fs::remove_dir_all(&root);
}

/// An `href` whose path turns into another computer's only as it is read is
/// told by its words, and nothing is asked of that computer: written in the
/// case itself, or where a link leads.
#[cfg(windows)]
#[test]
fn an_href_that_turns_into_another_computers_path_is_not_asked_of() {
    use crate::named::{Place, leads_to};
    use af_files::paths::{Disk, System};
    use std::cell::RefCell;

    thread_local! {
        static ASKED: RefCell<Vec<PathBuf>> = const { RefCell::new(Vec::new()) };
    }
    struct Heard;
    fn heard(path: &Path) -> std::io::Result<()> {
        ASKED.with_borrow_mut(|asked| asked.push(path.to_owned()));
        if path.to_string_lossy().to_lowercase().contains("host") {
            return Err(std::io::ErrorKind::PermissionDenied.into());
        }
        Ok(())
    }
    impl Disk for Heard {
        fn is_link(&self, path: &Path) -> std::io::Result<bool> {
            heard(path)?;
            System.is_link(path)
        }
        fn read_link(&self, path: &Path) -> std::io::Result<PathBuf> {
            heard(path)?;
            System.read_link(path)
        }
        fn canonicalize(&self, path: &Path) -> std::io::Result<PathBuf> {
            heard(path)?;
            System.canonicalize(path)
        }
    }
    let (directory, _) = crate::tests::scratch("href-turns");
    for document in [
        r"\\?\C:\//host/share/x.sacm",
        r"\\?\C:\%2F%2Fhost%2Fshare%2Fx.sacm",
        "//%3F/C:/%2F%2Fhost/share/x.sacm",
        "//?/C:/../UNC/host/share/x.txt",
        "//%3F/C:/../UNC/host/share/x.txt",
        "file:////?/C:/../UNC/host/share/x.txt",
        "x/..//..//../../../../../../../..//host/share/x.txt",
    ] {
        let _ = Place::named(&directory, document, &Heard);
        if let Some(path) = af_api::local_path(&directory, document) {
            let _ = leads_to(&path, &directory, &Heard);
        }
        for asked in ASKED.take() {
            let text = asked.to_string_lossy().to_lowercase();
            let plain = text.strip_prefix(r"\\?\").unwrap_or(&text);
            assert!(
                plain.as_bytes().get(1) == Some(&b':') && !plain.contains("//"),
                "{document}: asked of {text}"
            );
        }
    }
    let _ = std::fs::remove_dir_all(&directory);
}
