//! A link to another computer is refused before anything past it is asked for
//! (MC16), on every path af-mcp opens or writes. Every link made here leads to
//! a folder of the test's own; that one leads to another computer is said by a
//! stand-in for the disk, so nothing is asked of any. Each test has one of the
//! same ways that makes the links in truth, in CI alone, in `tests/paths.rs`,
//! `tests/cited_file.rs` and this crate's `tests`.

use crate::Server;
use crate::tried::tried;
use af_files::paths::{Disk, System};
use serde_json::{Value, json};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const AT: f64 = 1_764_000_000_000.0;
const CASE: &str = "prechecks.sacm.xmi";
const REPORT: &str = "prechecks.review.json";
const NOT_ALLOWED: &str = "AF-MCP-002";

/// The other computer, and a folder on it.
const HOST: &str = "another-host";
const AWAY: &str = if cfg!(windows) {
    r"\\another-host\share"
} else {
    "/net/another-host/share"
};

/// The disk, where what is at some paths is a link to another computer. In
/// truth a folder or a file is there, so what is done through it would show.
#[derive(Default)]
struct StandIn {
    /// Each by its end, from the test's own folder on.
    links: Mutex<Vec<PathBuf>>,
    /// How many links were found.
    met: Mutex<usize>,
    /// What was asked for past one, or on the other computer.
    past: Mutex<Vec<PathBuf>>,
}

impl StandIn {
    fn is_away(&self, path: &Path) -> bool {
        let links = self.links.lock().expect("links");
        links.iter().any(|link| path.ends_with(link))
    }

    /// Refuses what is past a link away, by the words of `path` and by where
    /// the links of this computer on the way lead; `followed`: `path` itself
    /// is followed too.
    fn ask(&self, path: &Path, followed: bool) -> io::Result<()> {
        let through = |path: &Path| {
            let on_the_way = path.ancestors().skip(usize::from(!followed));
            on_the_way.into_iter().any(|at| self.is_away(at))
        };
        let there = || {
            if followed {
                return std::fs::canonicalize(path).ok();
            }
            let (folder, name) = path.parent().zip(path.file_name())?;
            Some(std::fs::canonicalize(folder).ok()?.join(name))
        };
        if path.to_string_lossy().contains(HOST)
            || through(path)
            || there().is_some_and(|there| through(&there))
        {
            self.past.lock().expect("past").push(path.to_owned());
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Ok(())
    }
}

impl Disk for StandIn {
    fn is_link(&self, path: &Path) -> io::Result<bool> {
        self.ask(path, false)?;
        let is_link = self.is_away(path) || System.is_link(path)?;
        *self.met.lock().expect("met") += usize::from(is_link);
        Ok(is_link)
    }

    fn read_link(&self, path: &Path) -> io::Result<PathBuf> {
        self.ask(path, false)?;
        if self.is_away(path) {
            return Ok(PathBuf::from(AWAY));
        }
        System.read_link(path)
    }

    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        self.ask(path, true)?;
        System.canonicalize(path)
    }

    fn read_dir(&self, path: &Path) -> io::Result<std::fs::ReadDir> {
        self.ask(path, true)?;
        System.read_dir(path)
    }
}

/// `allowed`, the one folder af-mcp is allowed, with the case in
/// `allowed/brake`; beside it `there`, which a link of this computer leads to.
struct Scratch {
    root: PathBuf,
    allowed: PathBuf,
    disk: &'static StandIn,
}

impl Scratch {
    fn new(test: &str) -> Self {
        let root = std::env::temp_dir().join(format!("af-mcp-away-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let scratch = Self {
            allowed: root.join("allowed"),
            root,
            disk: Box::leak(Box::default()),
        };
        scratch.copy("testdata/sacm", CASE, &scratch.allowed.join("brake"));
        scratch
    }

    fn copy(&self, from: &str, name: &str, folder: &Path) {
        let from = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(from);
        std::fs::create_dir_all(folder).expect("setup");
        std::fs::copy(from.join(name), folder.join(name)).expect("setup");
    }

    /// A folder with the case in it at `path`, in the test's own.
    fn folder(&self, path: &str) -> PathBuf {
        let folder = self.root.join(path);
        self.copy("testdata/sacm", CASE, &folder);
        folder
    }

    /// Has what is at `path` be a link to another computer.
    fn away(&self, path: &Path) {
        let folder = self.root.parent().expect("a folder");
        let end = path.strip_prefix(folder).expect("in it").to_owned();
        self.disk.links.lock().expect("links").push(end);
    }

    fn server(&self) -> Server {
        let mut server = Server::new(std::slice::from_ref(&self.allowed), "away");
        assert_eq!(server.allowed.len(), 1, "setup");
        server.disk = self.disk;
        server
    }

    /// That a link was found since this was last asked, and nothing asked for
    /// past one.
    #[track_caller]
    fn nothing_past(&self, way: &str) {
        let past = std::mem::take(&mut *self.disk.past.lock().expect("past"));
        assert!(past.is_empty(), "{way}: asked for {past:?}");
        let met = std::mem::take(&mut *self.disk.met.lock().expect("met"));
        assert!(met > 0, "{way}: no link was found");
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// A link at `link` to the folder `target` of this computer: on Windows a
/// junction, which needs no right.
fn link_folder(target: &Path, link: &Path) -> bool {
    #[cfg(unix)]
    let linked = std::os::unix::fs::symlink(target, link).is_ok();
    #[cfg(windows)]
    let linked = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .output()
        .is_ok_and(|made| made.status.success());
    tried(linked, "a link to a folder")
}

fn link_file(target: &Path, link: &Path) -> bool {
    #[cfg(unix)]
    let linked = std::os::unix::fs::symlink(target, link).is_ok();
    #[cfg(windows)]
    let linked = std::os::windows::fs::symlink_file(target, link).is_ok();
    tried(linked, "a link to a file")
}

#[track_caller]
fn answered(server: &mut Server, tool: &str, arguments: Value) -> Value {
    server
        .call(tool, Some(&arguments), None, AT)
        .unwrap_or_else(|refusal| panic!("{tool} {arguments}: {refusal:?}"))
}

/// What `tool` is refused with: its code and arguments.
#[track_caller]
fn refused(server: &mut Server, tool: &str, arguments: Value) -> (String, Vec<String>) {
    match server.call(tool, Some(&arguments), None, AT) {
        Ok(answer) => panic!("{tool} {arguments}: answered {answer}"),
        Err(refusal) => (refusal.code, refusal.arguments),
    }
}

/// `open_case_refuses_a_link_to_another_computer_before_following_it`.
#[test]
fn open_case_and_the_listings_ask_nothing_past_a_link_away() {
    let scratch = Scratch::new("open");
    let there = scratch.folder("there");
    let mut paths = Vec::new();
    let remote = scratch.allowed.join("remote.sacm.xmi");
    if link_file(&there.join(CASE), &remote) {
        scratch.away(&remote);
        paths.push("remote.sacm.xmi".to_owned());
    }
    // The link itself; a link of this computer to it; and one to a folder
    // that holds it.
    let onward = scratch.folder("onward");
    let held = scratch.folder("hop/share");
    for (name, target, away) in [
        ("share", &there, scratch.allowed.join("share")),
        ("onward", &onward, onward.clone()),
        ("hop", &scratch.root.join("hop"), held),
    ] {
        if link_folder(target, &scratch.allowed.join(name)) {
            scratch.away(&away);
            let within = if name == "hop" { "hop/share" } else { name };
            paths.push(format!("{within}/{CASE}"));
        }
    }
    let mut server = scratch.server();
    for path in &paths {
        let (code, _) = refused(&mut server, "open_case", json!({ "path": path }));
        assert_eq!(code, NOT_ALLOWED, "{path}");
        scratch.nothing_past(path);
    }
    if paths.is_empty() {
        return;
    }
    for tool in ["cases", "patterns"] {
        let listed = answered(&mut server, tool, json!({}));
        scratch.nothing_past(tool);
        if tool == "cases" {
            let cases = listed["cases"].as_array().expect("cases");
            assert_eq!(cases.len(), 1, "{listed}");
            assert!(listed.to_string().contains("brake"), "{listed}");
        } else {
            for name in ["remote.sacm.xmi", "onward", "hop"] {
                assert!(!listed.to_string().contains(name), "{listed}");
            }
        }
    }
}

/// An allowed folder, or one above it, made a link away since af-mcp started
/// is not listed by `tool`, whose answer has its files in `field`.
fn an_allowed_folder_linked_away_is_not_listed(tool: &str, field: &str) {
    let scratch = Scratch::new(tool);
    scratch.copy(
        "testdata/sacm",
        "pattern-use.sacm.xmi",
        &scratch.allowed.join("patterns"),
    );
    let mut server = scratch.server();
    let mut listed = || {
        let listed = answered(&mut server, tool, json!({}));
        listed[field].as_array().expect("a list").len()
    };
    assert!(listed() > 0, "setup");
    for (way, link) in [
        ("the folder allowed", &scratch.allowed),
        ("one above it", &scratch.root),
    ] {
        scratch.disk.links.lock().expect("links").clear();
        scratch.away(link);
        let count = listed();
        scratch.nothing_past(way);
        assert_eq!(count, 0, "{way}");
    }
}

#[test]
fn cases_lists_no_allowed_folder_linked_away_since() {
    an_allowed_folder_linked_away_is_not_listed("cases", "cases");
}

#[test]
fn patterns_lists_no_allowed_folder_linked_away_since() {
    an_allowed_folder_linked_away_is_not_listed("patterns", "files");
}

/// `the_report_read_refuses_a_link_to_another_computer_before_following_it`.
#[test]
fn the_report_read_asks_nothing_past_a_link_away() {
    let scratch = Scratch::new("report-read");
    let report = scratch.allowed.join("brake").join(REPORT);
    let open = json!({ "path": format!("brake/{CASE}") });
    // A report that is read where no link is there.
    let mut server = scratch.server();
    answered(&mut server, "open_case", open.clone());
    answered(&mut server, "save_review", json!({}));
    assert!(report.is_file(), "setup");
    answered(&mut scratch.server(), "open_case", open.clone());
    scratch.away(&report);
    let (code, _) = refused(&mut scratch.server(), "open_case", open.clone());
    assert_eq!(code, NOT_ALLOWED);
    scratch.nothing_past("a link");
    // A link of this computer to that one.
    scratch.disk.links.lock().expect("links").clear();
    std::fs::remove_file(&report).expect("setup");
    let onward = scratch.folder("remote.review.json");
    if link_folder(&onward, &report) {
        scratch.away(&onward);
        let (code, _) = refused(&mut scratch.server(), "open_case", open);
        assert_eq!(code, NOT_ALLOWED);
        scratch.nothing_past("a link to a link");
    }
}

/// The folder of the open case made a link away since, and then a link of
/// this computer to one: `asks` is refused each time, and the folder those
/// lead to in truth is not written to.
fn after_the_folder_is_a_link_away(
    test: &str,
    opens: impl Fn(&mut Server),
    asks: impl Fn(&mut Server, &Path) -> String,
) {
    let scratch = Scratch::new(test);
    let brake = scratch.allowed.join("brake");
    let report = brake.join(REPORT);
    let mut server = scratch.server();
    opens(&mut server);
    std::fs::rename(&brake, scratch.allowed.join("moved")).expect("setup");
    let there = scratch.folder("there");
    if !link_folder(&there, &brake) {
        return;
    }
    for (way, away) in [("a link", &brake), ("a link to a link", &there)] {
        scratch.disk.links.lock().expect("links").clear();
        scratch.away(away);
        assert_eq!(asks(&mut server, &report), NOT_ALLOWED, "{way}");
        scratch.nothing_past(way);
        assert!(!there.join(REPORT).exists(), "{way}: written");
    }
    assert!(!scratch.allowed.join("moved").join(REPORT).exists());
}

fn open_the_case(server: &mut Server) {
    answered(
        server,
        "open_case",
        json!({ "path": format!("brake/{CASE}") }),
    );
}

/// `save_review_refuses_a_folder_linked_to_another_computer_before_following_it`.
#[test]
fn save_review_asks_nothing_past_a_folder_linked_away() {
    after_the_folder_is_a_link_away("save-review", open_the_case, |server, _| {
        refused(server, "save_review", json!({})).0
    });
}

/// `save_refuses_a_folder_linked_to_another_computer_before_following_it`.
#[test]
fn save_asks_nothing_past_a_folder_linked_away() {
    let with_a_finding = |server: &mut Server| {
        open_the_case(server);
        let packet = answered(server, "review_packet", json!({ "node": "G3" }));
        let pass = &packet["packet"]["passes"][0];
        answered(
            server,
            "file_finding",
            json!({
                "packet": packet["packet_ref"],
                "pass": pass["id"],
                "guideline": pass["guideline_ids"][0],
                "problem": "Vague."
            }),
        );
    };
    after_the_folder_is_a_link_away("save", with_a_finding, |server, _| {
        refused(server, "save", json!({})).0
    });
}

/// `a_reports_folder_linked_to_another_computer_is_refused_before_it_is_followed`.
#[test]
fn a_reports_folder_linked_away_is_asked_nothing_past() {
    after_the_folder_is_a_link_away(
        "report-folder",
        |_| (),
        |server, report| {
            let refused = server.report_at(report).err();
            refused.map(|refusal| refusal.code).unwrap_or_default()
        },
    );
}

/// `a_link_to_another_computers_share_is_refused_before_it_is_followed`.
#[test]
fn a_cited_file_is_asked_nothing_past_a_link_away() {
    const CITED: &str = "cited.sacm.xmi";
    let scratch = Scratch::new("cited");
    let there = scratch.folder("there");
    let held = scratch.folder("hop/share");
    for folder in [&there, &held] {
        std::fs::write(folder.join("report.txt"), b"read\n").expect("setup");
    }
    let evidence = scratch.allowed.join("evidence");
    std::fs::create_dir_all(&evidence).expect("setup");
    scratch.copy("testdata/cited", CITED, &scratch.allowed);
    let case = scratch.allowed.join(CITED);
    let text = std::fs::read_to_string(&case).expect("setup");
    assert!(text.contains("../outside/secret.txt"), "setup");

    let mut locations = Vec::new();
    for (name, location) in [
        ("share", "evidence/share/report.txt"),
        ("dotted", "evidence/./dotted/report.txt"),
    ] {
        if link_folder(&there, &evidence.join(name)) {
            scratch.away(&evidence.join(name));
            locations.push(location);
        }
    }
    let remote = evidence.join("remote.txt");
    if link_file(&there.join("report.txt"), &remote) {
        scratch.away(&remote);
        locations.push("evidence/remote.txt");
    }
    if link_folder(&scratch.root.join("hop"), &scratch.allowed.join("hop")) {
        scratch.away(&held);
        locations.push("hop/share/report.txt");
    }
    for location in locations {
        std::fs::write(&case, text.replace("../outside/secret.txt", location)).expect("setup");
        let mut server = scratch.server();
        answered(&mut server, "open_case", json!({ "path": CITED }));
        let (code, arguments) = refused(&mut server, "cited_file", json!({ "node": "Sn5" }));
        assert_eq!(code, NOT_ALLOWED, "{location}");
        assert_eq!(arguments, ["Sn5", "RES_out"], "{location}");
        scratch.nothing_past(location);
    }
}
